/*
 * Copyright (C) 2012 ZXing authors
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

/// See also: `UPCEANExtension5Support`
#[derive(Default)]
pub struct UPCEANExtension2Support;

impl UPCEANExtension2Support {
    pub fn decodeRow(
        &self,
        rowNumber: u32,
        row: &BitArray,
        extensionStartRange: &[u32; 3],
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
        extensionRXingResult.putAllMetadata(extensionData);

        Ok(extensionRXingResult)
    }

    fn decodeMiddle(row: &BitArray, startRange: &[u32; 3]) -> Result<([u8; 2], u32)> {
        let (digits, checkParity, rowOffset) =
            decode_extension_digits::<2>(row, startRange[1] as usize)?;

        let value = digits[0] as usize * 10 + digits[1] as usize;
        if value % 4 != checkParity {
            return Err(Exceptions::NOT_FOUND);
        }

        Ok((digits, rowOffset as u32))
    }

    /// Formats the 2-digit extension as issue-number metadata directly from decoded digits.
    fn parseExtensionDigits(
        digits: &[u8; 2],
    ) -> HashMap<RXingResultMetadataType, RXingResultMetadataValue> {
        let mut result = HashMap::with_capacity(1);
        let issue = digits[0] as i32 * 10 + digits[1] as i32;
        result.insert(
            RXingResultMetadataType::ISSUE_NUMBER,
            RXingResultMetadataValue::IssueNumber(issue),
        );
        result
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn issue_number_for_every_two_digit_value() {
        for n in 0..100u8 {
            let md = UPCEANExtension2Support::parseExtensionDigits(&[n / 10, n % 10]);
            assert_eq!(md.len(), 1);
            assert_eq!(
                md.get(&RXingResultMetadataType::ISSUE_NUMBER),
                Some(&RXingResultMetadataValue::IssueNumber(n as i32)),
            );
        }
    }
}
