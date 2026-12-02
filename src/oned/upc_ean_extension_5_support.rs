/*
 * Copyright (C) 2010 ZXing authors
 *
 * Licensed under the Apache License, Version 2.0 (the "License");
 * you may not use this file except in compliance with the License.
 * You may obtain a copy of the License at
 *
 *      http://www.apache.org/licenses/LICENSE-2.0
 *
 * Unless required by applicable law or agreed to in writing, software
 * distributed under the License is distributed on an "AS IS" BASIS,
 * WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or implied.
 * See the License for the specific language governing permissions and
 * limitations under the License.
 */

use std::collections::HashMap;

use crate::{
    BarcodeFormat, Exceptions, RXingResult, RXingResultMetadataType, RXingResultMetadataValue,
    common::{BitArray, Result},
    point,
};

use super::upc_ean_extension_support::decode_extension_digits;

/// See also: `UPCEANExtension2Support`
#[derive(Default)]
pub struct UPCEANExtension5Support;

impl UPCEANExtension5Support {
    pub(super) const CHECK_DIGIT_ENCODINGS: [usize; 10] =
        [0x18, 0x14, 0x12, 0x11, 0x0C, 0x06, 0x03, 0x0A, 0x09, 0x05];

    pub fn decodeRow(
        &self,
        rowNumber: u32,
        row: &BitArray,
        extensionStartRange: &[usize; 2],
    ) -> Result<RXingResult> {
        let (digits, end) = Self::decodeMiddle(row, extensionStartRange)?;

        let ascii = digits.map(|d| b'0' + d);
        let resultString = std::str::from_utf8(&ascii).map_err(|_| Exceptions::PARSE)?;
        let extensionData = Self::parseExtensionDigits(&digits);

        let mut extensionRXingResult = RXingResult::new(
            resultString,
            Vec::new(),
            vec![
                point(
                    (extensionStartRange[0] + extensionStartRange[1]) as f32 / 2.0,
                    rowNumber as f32,
                ),
                point(end as f32, rowNumber as f32),
            ],
            BarcodeFormat::UPC_EAN_EXTENSION,
        );

        if let Some(ed) = extensionData {
            extensionRXingResult.putAllMetadata(ed);
        }

        Ok(extensionRXingResult)
    }

    fn decodeMiddle(row: &BitArray, startRange: &[usize; 2]) -> Result<([u8; 5], u32)> {
        let (digits, lgPatternFound, rowOffset) = decode_extension_digits::<5>(row, startRange[1])?;

        let checkDigit = Self::determineCheckDigit(lgPatternFound)?;
        if Self::extensionChecksum(&digits) != checkDigit as u32 {
            return Err(Exceptions::NOT_FOUND);
        }

        Ok((digits, rowOffset as u32))
    }

    pub(super) const fn extensionChecksum(digits: &[u8; 5]) -> u32 {
        let sum = 3 * (digits[0] as u32 + digits[2] as u32 + digits[4] as u32)
            + 9 * (digits[1] as u32 + digits[3] as u32);
        sum % 10
    }

    fn determineCheckDigit(lgPatternFound: usize) -> Result<usize> {
        for d in 0..10 {
            if lgPatternFound == Self::CHECK_DIGIT_ENCODINGS[d] {
                return Ok(d);
            }
        }
        Err(Exceptions::NOT_FOUND)
    }

    /// Formats the 5-digit extension as suggested-price metadata directly from decoded digits.
    fn parseExtensionDigits(
        digits: &[u8; 5],
    ) -> Option<HashMap<RXingResultMetadataType, RXingResultMetadataValue>> {
        let value = Self::parseExtension5Digits(digits)?;

        let mut result = HashMap::with_capacity(1);
        result.insert(
            RXingResultMetadataType::SUGGESTED_PRICE,
            RXingResultMetadataValue::SuggestedPrice(value),
        );

        Some(result)
    }

    fn parseExtension5Digits(digits: &[u8; 5]) -> Option<String> {
        let currency = match digits[0] {
            0 => "£",
            5 => "$",
            9 => {
                // Reference: http://www.jollytech.com
                match digits {
                    // No suggested retail price
                    [9, 0, 0, 0, 0] => return None,
                    // Complementary
                    [9, 9, 9, 9, 1] => return Some("0.00".to_owned()),
                    [9, 9, 9, 9, 0] => return Some("Used".to_owned()),
                    _ => "",
                }
            }
            _ => "",
        };

        let rawAmount = digits[1] as i32 * 1000
            + digits[2] as i32 * 100
            + digits[3] as i32 * 10
            + digits[4] as i32;
        Some(format!(
            "{currency}{}.{:02}",
            rawAmount / 100,
            rawAmount % 100
        ))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn digits_of(n: u32) -> [u8; 5] {
        let s = format!("{n:05}");
        let mut d = [0u8; 5];
        for (slot, c) in d.iter_mut().zip(s.bytes()) {
            *slot = c - b'0';
        }
        d
    }

    /// The string-based checksum this crate used before switching to digit arrays (a direct
    /// port of ZXing's `extensionChecksum`).
    fn reference_checksum(s: &str) -> u32 {
        let s: Vec<u32> = s.chars().map(|c| c as u32 - '0' as u32).collect();
        let len = s.len() as isize;
        let mut sum = 0;
        let mut i = len - 2;
        while i >= 0 {
            sum += s[i as usize];
            i -= 2;
        }
        sum *= 3;
        let mut i = len - 1;
        while i >= 0 {
            sum += s[i as usize];
            i -= 2;
        }
        sum *= 3;
        sum % 10
    }

    /// The string-based price formatter this crate used before switching to digit arrays.
    fn reference_price(raw: &str) -> Option<String> {
        let currency = match raw.chars().next()? {
            '0' => "£",
            '5' => "$",
            '9' => match raw {
                "90000" => return None,
                "99991" => return Some("0.00".to_owned()),
                "99990" => return Some("Used".to_owned()),
                _ => "",
            },
            _ => "",
        };
        let raw_amount = raw[1..].parse::<i32>().ok()?;
        let hundredths = raw_amount % 100;
        let hundredths = if hundredths < 10 {
            format!("0{hundredths}")
        } else {
            hundredths.to_string()
        };
        Some(format!("{currency}{}.{hundredths}", raw_amount / 100))
    }

    #[test]
    fn checksum_matches_reference_for_every_input() {
        for n in 0..100_000 {
            assert_eq!(
                UPCEANExtension5Support::extensionChecksum(&digits_of(n)),
                reference_checksum(&format!("{n:05}")),
                "{n:05}"
            );
        }
    }

    #[test]
    fn price_matches_reference_for_every_input() {
        for n in 0..100_000 {
            assert_eq!(
                UPCEANExtension5Support::parseExtension5Digits(&digits_of(n)),
                reference_price(&format!("{n:05}")),
                "{n:05}"
            );
        }
    }

    #[test]
    fn price_examples() {
        let price = |d: [u8; 5]| UPCEANExtension5Support::parseExtension5Digits(&d);
        assert_eq!(price([0, 5, 9, 9, 5]).as_deref(), Some("£59.95"));
        assert_eq!(price([5, 0, 0, 0, 5]).as_deref(), Some("$0.05"));
        assert_eq!(price([5, 1, 2, 3, 4]).as_deref(), Some("$12.34"));
        assert_eq!(price([3, 0, 1, 0, 0]).as_deref(), Some("1.00"));
        assert_eq!(price([9, 1, 2, 3, 4]).as_deref(), Some("12.34"));
        assert_eq!(price([9, 0, 0, 0, 0]), None);
        assert_eq!(price([9, 9, 9, 9, 1]).as_deref(), Some("0.00"));
        assert_eq!(price([9, 9, 9, 9, 0]).as_deref(), Some("Used"));
    }

    #[test]
    fn metadata_is_omitted_only_when_there_is_no_price() {
        assert!(UPCEANExtension5Support::parseExtensionDigits(&[9, 0, 0, 0, 0]).is_none());
        let md = UPCEANExtension5Support::parseExtensionDigits(&[5, 0, 1, 9, 9]).unwrap();
        assert_eq!(
            md.get(&RXingResultMetadataType::SUGGESTED_PRICE),
            Some(&RXingResultMetadataValue::SuggestedPrice(
                "$1.99".to_owned()
            ))
        );
    }

    #[test]
    fn check_digit_encodings_round_trip() {
        for (d, &enc) in UPCEANExtension5Support::CHECK_DIGIT_ENCODINGS
            .iter()
            .enumerate()
        {
            assert_eq!(UPCEANExtension5Support::determineCheckDigit(enc), Ok(d));
        }
        assert!(UPCEANExtension5Support::determineCheckDigit(0x1F).is_err());
    }
}
