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

use crate::{
    Exceptions, RXingResult,
    common::{BitArray, Result},
};

use super::{
    STAND_IN, UPCEANExtension2Support, UPCEANExtension5Support, UPCEANReader,
    upc_ean_reader::{L_AND_G_PATTERN_TABLE, decode_digit},
};

/// Decodes `DIGITS` consecutive UPC/EAN add-on digits starting at `start_offset`, returning
/// `(digits, parity_bits, end_offset)` on the stack so failed add-on probes allocate nothing.
#[inline]
pub(super) fn decode_extension_digits<const DIGITS: usize>(
    row: &BitArray,
    start_offset: usize,
) -> Result<([u8; DIGITS], usize, usize)> {
    const {
        assert!(DIGITS > 0 && DIGITS <= usize::BITS as usize);
    }
    let mut counters = [0_u32; 4];
    let end = row.get_size();
    let mut row_offset = start_offset;
    let mut parity = 0_usize;
    let mut digits = [0_u8; DIGITS];

    for (x, digit) in digits.iter_mut().enumerate() {
        if row_offset >= end {
            return Err(Exceptions::NOT_FOUND);
        }
        let best_match = decode_digit(row, &mut counters, row_offset, &L_AND_G_PATTERN_TABLE)?;
        *digit = (best_match % 10) as u8;
        row_offset += counters.iter().sum::<u32>() as usize;
        if best_match >= 10 {
            parity |= 1 << (DIGITS - 1 - x);
        }
        if x != DIGITS - 1 {
            // Read off separator if not last
            row_offset = row.getNextSet(row_offset);
            row_offset = row.getNextUnset(row_offset);
        }
    }

    Ok((digits, parity, row_offset))
}

#[derive(Default)]
pub struct UPCEANExtensionSupport {
    twoSupport: UPCEANExtension2Support,
    fiveSupport: UPCEANExtension5Support,
}

impl UPCEANExtensionSupport {
    const EXTENSION_START_PATTERN: [u32; 3] = [1, 1, 2];

    pub fn decodeRow(
        &self,
        rowNumber: u32,
        row: &BitArray,
        rowOffset: usize,
    ) -> Result<RXingResult> {
        let extensionStartRange =
            STAND_IN.findGuardPattern(row, rowOffset, false, &Self::EXTENSION_START_PATTERN)?;
        // An add-on starts 7 to 12 modules after the main symbol. The start
        // pattern is 4 modules wide; allow a gap of up to 4 pattern widths so the
        // search does not pick up a neighbouring symbol further along the row.
        let [start, end] = extensionStartRange;
        if start.saturating_sub(rowOffset) > 4 * (end - start) {
            return Err(Exceptions::NOT_FOUND);
        }
        if let Ok(res_1) = self
            .fiveSupport
            .decodeRow(rowNumber, row, &extensionStartRange)
        {
            Ok(res_1)
        } else {
            // The two-digit helper takes the located range as [start, end, _].
            self.twoSupport
                .decodeRow(rowNumber, row, &[start as u32, end as u32, 0])
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        BarcodeFormat, RXingResultMetadataType, RXingResultMetadataValue,
        oned::{
            one_d_reader::tests::row_from_runs, oned_constants::upc_ean_shared::L_AND_G_PATTERNS,
        },
        point,
    };

    const SCALE: u32 = 2;
    const QUIET: u32 = 20;
    /// Where the main symbol would end: the add-on guard starts 7 modules later.
    const MAIN_END: usize = ((QUIET - 7) * SCALE) as usize;

    /// Builds a row holding an add-on: quiet zone, `1 1 2` start guard, then each digit as an L
    /// (`parity` bit clear) or G (bit set) pattern, with `1 1` separators, then a quiet zone.
    /// Bit `DIGITS - 1 - x` of `parity` selects the encoding of digit `x`.
    fn addon_row(digits: &[u8], parity: usize) -> (BitArray, usize) {
        let n = digits.len();
        let mut runs = vec![QUIET, 1, 1, 2];
        for (x, &d) in digits.iter().enumerate() {
            let g = parity & (1 << (n - 1 - x)) != 0;
            runs.extend(L_AND_G_PATTERNS[d as usize + if g { 10 } else { 0 }]);
            if x != n - 1 {
                runs.extend([1, 1]);
            }
        }
        runs.push(QUIET);
        let runs: Vec<u32> = runs.iter().map(|w| w * SCALE).collect();
        // Digits end where the trailing quiet zone starts.
        let end = runs[..runs.len() - 1].iter().sum::<u32>() as usize;
        (row_from_runs(&runs, true), end)
    }

    fn five_digit_parity(digits: &[u8; 5]) -> usize {
        let check = UPCEANExtension5Support::extensionChecksum(digits) as usize;
        UPCEANExtension5Support::CHECK_DIGIT_ENCODINGS[check]
    }

    #[test]
    fn decode_extension_digits_reports_digits_parity_and_end() {
        let digits = [4, 0, 7, 1, 9];
        for parity in [0, 0b10110, 0b11111] {
            let (row, end) = addon_row(&digits, parity);
            let start = ((QUIET + 4) * SCALE) as usize;
            assert_eq!(
                decode_extension_digits::<5>(&row, start),
                Ok((digits, parity, end)),
                "parity {parity:05b}"
            );
        }
    }

    #[test]
    fn decode_extension_digits_needs_every_digit() {
        let (row, _) = addon_row(&[1, 2, 3], 0);
        let start = ((QUIET + 4) * SCALE) as usize;
        assert!(decode_extension_digits::<3>(&row, start).is_ok());
        assert!(decode_extension_digits::<5>(&row, start).is_err());
        assert!(decode_extension_digits::<1>(&row, row.get_size()).is_err());
    }

    #[test]
    fn five_digit_addons_decode_with_price() {
        let support = UPCEANExtensionSupport::default();
        for (digits, price) in [
            ([5, 1, 2, 3, 4], Some("$12.34")),
            ([0, 0, 0, 9, 9], Some("£0.99")),
            ([9, 0, 0, 0, 0], None),
            ([9, 9, 9, 9, 0], Some("Used")),
        ] {
            let (row, end) = addon_row(&digits, five_digit_parity(&digits));
            let result = support
                .decodeRow(7, &row, MAIN_END)
                .expect("decode 5-digit add-on");
            let text: String = digits.iter().map(|d| char::from(b'0' + d)).collect();
            assert_eq!(result.getText(), text);
            assert_eq!(result.getBarcodeFormat(), &BarcodeFormat::UPC_EAN_EXTENSION);
            assert_eq!(result.getPoints()[1], point(end as f32, 7.0));
            assert_eq!(
                result
                    .getRXingResultMetadata()
                    .get(&RXingResultMetadataType::SUGGESTED_PRICE),
                price
                    .map(|p| RXingResultMetadataValue::SuggestedPrice(p.to_owned()))
                    .as_ref(),
                "{text}"
            );
        }
    }

    #[test]
    fn two_digit_addons_decode_with_issue_number() {
        let support = UPCEANExtensionSupport::default();
        for n in [0u8, 7, 42, 99] {
            let digits = [n / 10, n % 10];
            let (row, _) = addon_row(&digits, n as usize % 4);
            let result = support
                .decodeRow(0, &row, MAIN_END)
                .expect("decode 2-digit add-on");
            assert_eq!(result.getText(), format!("{n:02}"));
            assert_eq!(
                result
                    .getRXingResultMetadata()
                    .get(&RXingResultMetadataType::ISSUE_NUMBER),
                Some(&RXingResultMetadataValue::IssueNumber(n as i32))
            );
        }
    }

    #[test]
    fn addon_far_from_the_main_symbol_is_ignored() {
        let digits = [5, 1, 2, 3, 4];
        let (row, _) = addon_row(&digits, five_digit_parity(&digits));
        let support = UPCEANExtensionSupport::default();
        assert!(support.decodeRow(0, &row, MAIN_END).is_ok());
        // 20 modules of gap is more than four 4-module guard widths.
        assert!(support.decodeRow(0, &row, 0).is_err());
    }

    #[test]
    fn wrong_parity_is_rejected() {
        let support = UPCEANExtensionSupport::default();
        let digits = [5, 1, 2, 3, 4];
        let (row, _) = addon_row(&digits, five_digit_parity(&digits) ^ 0b00001);
        assert!(support.decodeRow(0, &row, MAIN_END).is_err());

        let (row, _) = addon_row(&[4, 2], (42 % 4) ^ 0b01);
        assert!(support.decodeRow(0, &row, MAIN_END).is_err());
    }
}
