/*
 * Copyright 2008 ZXing authors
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
    BarcodeFormat, Binarizer, Exceptions, RXingResult, RXingResultMetadataType,
    RXingResultMetadataValue, Reader,
    common::{BitArray, PatternTable, Result},
    oned::{
        oned_constants::upc_ean_shared::{L_AND_G_PATTERNS, L_PATTERNS, START_END_PATTERN},
        upcean_common::checkStandardUPCEANChecksum,
    },
    point,
};

use super::{EANManufacturerOrgSupport, OneDReader, UPCEANExtensionSupport, one_d_reader};

use std::sync::LazyLock;

/// [`L_PATTERNS`] with module totals precomputed for digit matching.
pub(crate) const L_PATTERN_TABLE: PatternTable<4, 10> = PatternTable::new(L_PATTERNS);
/// [`L_AND_G_PATTERNS`] with module totals precomputed for digit matching.
pub(crate) const L_AND_G_PATTERN_TABLE: PatternTable<4, 20> = PatternTable::new(L_AND_G_PATTERNS);

/// Records the run lengths at `row_offset` and returns the index of the best-matching digit
/// pattern in `table` (see [`UPCEANReader::decodeDigit`]).
///
/// # Errors
///
/// - `Exceptions::NOT_FOUND` if the runs cannot be recorded or no pattern matches
#[inline]
pub(crate) fn decode_digit<const M: usize>(
    row: &BitArray,
    counters: &mut [u32; 4],
    row_offset: usize,
    table: &PatternTable<4, M>,
) -> Result<usize> {
    one_d_reader::record_pattern(row, row_offset, counters)?;
    one_d_reader::best_pattern_match::<4, false>(
        counters,
        table.iter(),
        MAX_AVG_VARIANCE,
        MAX_INDIVIDUAL_VARIANCE,
    )
    .ok_or(Exceptions::NOT_FOUND)
}

pub static EAN_MANUFACTURER_SUPPORT: LazyLock<EANManufacturerOrgSupport> =
    LazyLock::new(EANManufacturerOrgSupport::default);
pub static UPC_EAN_EXTENSION_SUPPORT: LazyLock<UPCEANExtensionSupport> =
    LazyLock::new(UPCEANExtensionSupport::default);

// These two values are critical for determining how permissive the decoding will be.
// We've arrived at these values through a lot of trial and error. Setting them any higher
// lets false positives creep in quickly.
pub const MAX_AVG_VARIANCE: f32 = 0.48;
pub const MAX_INDIVIDUAL_VARIANCE: f32 = 0.7;

/// Encapsulates functionality and implementation that is common to UPC and EAN families
/// of one-dimensional barcodes.
///
/// Authors: dswitkin@google.com (Daniel Switkin), Sean Owen, alasdair@google.com (Alasdair
/// Mackintosh)
pub trait UPCEANReader: OneDReader {
    fn find_start_guard_pattern(&self, row: &BitArray) -> Result<[usize; 2]> {
        let mut foundStart = false;
        let mut startRange = [0; 2];
        let mut nextStart = 0;
        let mut counters = [0_u32; 3];
        while !foundStart {
            counters.fill(0);

            startRange = self.findGuardPatternWithCounters(
                row,
                nextStart,
                false,
                &START_END_PATTERN,
                &mut counters,
            )?;
            let start = startRange[0];
            nextStart = startRange[1];

            // Make sure there is a quiet zone at least as big as the start pattern before the barcode.
            // If this check would run off the left edge of the image, do not accept this barcode,
            // as it is very likely to be a false positive.
            let quietStart = start as isize - (nextStart as isize - start as isize);
            if quietStart >= 0 {
                foundStart = row.isRange(quietStart as usize, start, false)?;
            }
        }

        Ok(startRange)
    }

    /// Like `decodeRow(int, BitArray, Map)`, but
    /// allows caller to inform method about where the UPC/EAN start pattern is
    /// found. This allows this to be computed once and reused across many implementations.
    ///
    /// # Arguments
    ///
    /// - `rowNumber`: row index into the image
    /// - `row`: encoding of the row of the barcode image
    /// - `startGuardRange`: start/end column where the opening start pattern was found
    /// - `hints`: optional hints that influence decoding
    ///
    /// Returns `RXingResult` encapsulating the result of decoding a barcode in the row.
    ///
    /// # Errors
    ///
    /// - `Exceptions::NOT_FOUND` if no potential barcode is found
    /// - `Exceptions::CHECKSUM` if a potential barcode is found but does not pass its checksum
    /// - `Exceptions::FORMAT` if a potential barcode is found but format is invalid
    fn decodeRowWithGuardRange(
        &self,
        rowNumber: u32,
        row: &BitArray,
        startGuardRange: &[usize; 2],
        hints: &crate::DecodeHints,
    ) -> Result<RXingResult> {
        let resultPointCallback = &hints.NeedResultPointCallback;
        let mut symbologyIdentifier = 0;

        if let Some(cb) = resultPointCallback {
            cb(point(
                (startGuardRange[0] + startGuardRange[1]) as f32 / 2.0,
                rowNumber as f32,
            ));
        }

        let mut result = String::new();
        let endStart = self.decodeMiddle(row, startGuardRange, &mut result)?;

        if let Some(cb) = resultPointCallback {
            cb(point(endStart as f32, rowNumber as f32));
        }

        let endRange = self.decodeEnd(row, endStart)?;

        if let Some(cb) = resultPointCallback {
            cb(point(
                (endRange[0] + endRange[1]) as f32 / 2.0,
                rowNumber as f32,
            ));
        }

        // Make sure there is a quiet zone at least as big as the end pattern after the barcode. The
        // spec might want more whitespace, but in practice this is the maximum we can count on.
        let end = endRange[1];
        let quietEnd = end + (end - endRange[0]);
        if quietEnd >= row.get_size() || !row.isRange(end, quietEnd, false)? {
            return Err(Exceptions::NOT_FOUND);
        }

        let resultString = result;

        // UPC/EAN should never be less than 8 chars anyway
        if resultString.chars().count() < 8 {
            return Err(Exceptions::FORMAT);
        }

        if !self.checkChecksum(&resultString)? {
            return Err(Exceptions::CHECKSUM);
        }

        let left = (startGuardRange[1] + startGuardRange[0]) as f32 / 2.0;
        let right: f32 = (endRange[1] + endRange[0]) as f32 / 2.0;
        let format = self.getBarcodeFormat();
        let mut decodeRXingResult = RXingResult::new(
            &resultString,
            Vec::new(), // no natural byte representation for these barcodes
            vec![
                point(left, rowNumber as f32),
                point(right, rowNumber as f32),
            ],
            format,
        );

        let mut extensionLength = 0;

        let mut attempt = || -> Result<()> {
            let extensionRXingResult =
                UPC_EAN_EXTENSION_SUPPORT.decodeRow(rowNumber, row, endRange[1])?;

            decodeRXingResult.putMetadata(
                RXingResultMetadataType::UPC_EAN_EXTENSION,
                RXingResultMetadataValue::UpcEanExtension(
                    extensionRXingResult.getText().to_owned(),
                ),
            );
            decodeRXingResult.putAllMetadata(extensionRXingResult.getRXingResultMetadata().clone());
            decodeRXingResult.addPoints(&mut extensionRXingResult.getPoints().to_vec());
            extensionLength = extensionRXingResult.getText().chars().count();
            Ok(())
        };

        let _try_result = attempt();

        if let Some(allowedExtensions) = &hints.AllowedEanExtensions {
            let mut valid = false;
            for length in allowedExtensions {
                if extensionLength == *length as usize {
                    valid = true;
                    break;
                }
            }
            if !valid {
                return Err(Exceptions::NOT_FOUND);
            }
        }

        if format == BarcodeFormat::EAN_13 || format == BarcodeFormat::UPC_A {
            let countryID = EAN_MANUFACTURER_SUPPORT.lookupCountryIdentifier(&resultString);
            if let Some(cid) = countryID {
                decodeRXingResult.putMetadata(
                    RXingResultMetadataType::POSSIBLE_COUNTRY,
                    RXingResultMetadataValue::PossibleCountry(cid.to_owned()),
                );
            }
        }

        if format == BarcodeFormat::EAN_8 {
            symbologyIdentifier = 4;
        }

        decodeRXingResult.putMetadata(
            RXingResultMetadataType::SYMBOLOGY_IDENTIFIER,
            RXingResultMetadataValue::SymbologyIdentifier(format!("]E{symbologyIdentifier}")),
        );

        Ok(decodeRXingResult)
    }

    /// # Arguments
    ///
    /// - `s`: string of digits to check
    ///
    /// Returns `checkStandardUPCEANChecksum(CharSequence)`.
    ///
    /// # Errors
    ///
    /// - `Exceptions::FORMAT` if the string does not contain only digits
    fn checkChecksum(&self, s: &str) -> Result<bool> {
        checkStandardUPCEANChecksum(s)
    }

    fn decodeEnd(&self, row: &BitArray, endStart: usize) -> Result<[usize; 2]> {
        self.findGuardPattern(row, endStart, false, &START_END_PATTERN)
    }

    fn findGuardPattern<const N: usize>(
        &self,
        row: &BitArray,
        rowOffset: usize,
        whiteFirst: bool,
        pattern: &[u32; N],
    ) -> Result<[usize; 2]> {
        self.findGuardPatternWithCounters(row, rowOffset, whiteFirst, pattern, &mut [0u32; N])
    }

    /// # Arguments
    ///
    /// - `row`: row of black/white values to search
    /// - `rowOffset`: position to start search
    /// - `whiteFirst`: if true, indicates that the pattern specifies white/black/white/... pixel
    ///   counts, otherwise, it is interpreted as black/white/black/...
    /// - `pattern`: pattern of counts of number of black and white pixels that are being searched
    ///   for as a pattern
    /// - `counters`: array of counters, as long as pattern, to re-use
    ///
    /// Returns start/end horizontal offset of guard pattern, as an array of two ints.
    ///
    /// # Errors
    ///
    /// - `Exceptions::NOT_FOUND` if pattern is not found
    fn findGuardPatternWithCounters<const N: usize>(
        &self,
        row: &BitArray,
        rowOffset: usize,
        whiteFirst: bool,
        pattern: &[u32; N],
        counters: &mut [u32; N],
    ) -> Result<[usize; 2]> {
        let rowOffset = if whiteFirst {
            row.getNextUnset(rowOffset)
        } else {
            row.getNextSet(rowOffset)
        };
        one_d_reader::find_pattern_in_row(
            row,
            rowOffset,
            whiteFirst,
            counters,
            |counters, start, end| {
                if one_d_reader::pattern_match_variance_fixed(
                    counters,
                    pattern,
                    MAX_INDIVIDUAL_VARIANCE,
                ) < MAX_AVG_VARIANCE
                {
                    Some([start, end])
                } else {
                    None
                }
            },
        )
    }

    /// Attempts to decode a single UPC/EAN-encoded digit.
    ///
    /// # Arguments
    ///
    /// - `row`: row of black/white values to decode
    /// - `counters`: the counts of runs of observed black/white/black/... values
    /// - `rowOffset`: horizontal offset to start decoding from
    /// - `patterns`: the set of patterns to use to decode -- sometimes different encodings for the
    ///   digits 0-9 are used, and this indicates the encodings for 0 to 9 that should be used
    ///
    /// Returns horizontal offset of first pixel beyond the decoded digit.
    ///
    /// # Errors
    ///
    /// - `Exceptions::NOT_FOUND` if digit cannot be decoded
    fn decodeDigit(
        &self,
        row: &BitArray,
        counters: &mut [u32; 4],
        rowOffset: usize,
        patterns: &[[u32; 4]],
    ) -> Result<usize> {
        // Arbitrary caller-supplied tables have no precomputed totals; the crate's own readers use
        // `decode_digit` with a `PatternTable` instead.
        one_d_reader::record_pattern(row, rowOffset, counters)?;
        one_d_reader::best_pattern_match::<4, false>(
            counters,
            patterns.iter().map(|p| (p, p.iter().sum())),
            MAX_AVG_VARIANCE,
            MAX_INDIVIDUAL_VARIANCE,
        )
        .ok_or(Exceptions::NOT_FOUND)
    }

    /// Get the format of this decoder.
    ///
    /// Returns the 1D format.
    fn getBarcodeFormat(&self) -> BarcodeFormat;

    /// Subclasses override this to decode the portion of a barcode between the start
    /// and end guard patterns.
    ///
    /// # Arguments
    ///
    /// - `row`: row of black/white values to search
    /// - `startRange`: start/end offset of start guard pattern
    /// - `resultString`: `StringBuilder` to append decoded chars to
    ///
    /// Returns horizontal offset of first pixel after the "middle" that was decoded.
    ///
    /// # Errors
    ///
    /// - `Exceptions::NOT_FOUND` if decoding could not complete successfully
    fn decodeMiddle(
        &self,
        row: &BitArray,
        startRange: &[usize; 2],
        resultString: &mut String,
    ) -> Result<usize>;
}

pub(crate) struct StandInStruct;
impl UPCEANReader for StandInStruct {
    fn getBarcodeFormat(&self) -> BarcodeFormat {
        unimplemented!()
    }

    fn decodeMiddle(
        &self,
        _row: &BitArray,
        _startRange: &[usize; 2],
        _resultString: &mut String,
    ) -> Result<usize> {
        unimplemented!()
    }
}
impl OneDReader for StandInStruct {
    fn decode_row(
        &mut self,
        _rowNumber: u32,
        _row: &BitArray,
        _hints: &crate::DecodeHints,
    ) -> Result<RXingResult> {
        unimplemented!()
    }
}

impl Reader for StandInStruct {
    fn decode<B: Binarizer>(&mut self, _image: &mut crate::BinaryBitmap<B>) -> Result<RXingResult> {
        unimplemented!()
    }

    fn decode_with_hints<B: Binarizer>(
        &mut self,
        _image: &mut crate::BinaryBitmap<B>,
        _hints: &crate::DecodeHints,
    ) -> Result<RXingResult> {
        unimplemented!()
    }
}

pub(crate) const STAND_IN: StandInStruct = StandInStruct {};

#[cfg(test)]
mod table_tests {
    use super::*;
    use crate::oned::one_d_reader::tests::row_from_runs;

    fn decode_with_both_paths<const M: usize>(
        table: &PatternTable<4, M>,
        runs: &[u32],
    ) -> Result<usize> {
        let row = row_from_runs(runs, true);
        let mut counters = [0u32; 4];
        let via_table = decode_digit(&row, &mut counters, 0, table);
        // The public trait method takes a plain slice and sums each pattern itself; both paths
        // must agree.
        let via_trait = STAND_IN.decodeDigit(&row, &mut counters, 0, table.patterns());
        assert_eq!(via_table, via_trait, "runs {runs:?}");
        via_table
    }

    #[test]
    fn every_digit_is_seven_modules() {
        assert!(L_PATTERN_TABLE.totals().iter().all(|&t| t == 7));
        assert!(L_AND_G_PATTERN_TABLE.totals().iter().all(|&t| t == 7));
    }

    #[test]
    fn every_l_and_g_pattern_decodes_to_its_index() {
        for scale in 1..=3 {
            for (index, pattern) in L_AND_G_PATTERN_TABLE.patterns().iter().enumerate() {
                // Digits start on a space; a trailing space terminates the final bar.
                let mut runs: Vec<u32> = pattern.iter().map(|w| w * scale).collect();
                runs.push(scale);
                assert_eq!(
                    decode_with_both_paths(&L_AND_G_PATTERN_TABLE, &runs),
                    Ok(index),
                    "pattern {index} at scale {scale}"
                );
            }
            for (index, pattern) in L_PATTERN_TABLE.patterns().iter().enumerate() {
                let mut runs: Vec<u32> = pattern.iter().map(|w| w * scale).collect();
                runs.push(scale);
                assert_eq!(decode_with_both_paths(&L_PATTERN_TABLE, &runs), Ok(index));
            }
        }
    }

    #[test]
    fn noise_and_failures_agree_between_paths() {
        for runs in [
            [4, 3, 2, 1, 2],
            [1, 1, 1, 9, 1],
            [2, 2, 2, 2, 2],
            [9, 1, 1, 1, 1],
        ] {
            let _ = decode_with_both_paths(&L_AND_G_PATTERN_TABLE, &runs);
        }
    }
}
