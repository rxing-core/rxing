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

use super::CodaBarReader;
use super::Code39Reader;
use super::Code93Reader;
use super::Code128Reader;
use super::ITFReader;
use super::MultiFormatUPCEANReader;
use super::OneDReader;
use super::TelepenReader;
use super::rss::RSS14Reader;
use super::rss::expanded::RSSExpandedReader;
use crate::DecodeHints;
use crate::Exceptions;
use crate::common::Result;
use crate::{BarcodeFormat, Binarizer, RXingResult};

/// Authors: dswitkin@google.com (Daniel Switkin), Sean Owen
#[derive(Default)]
pub struct MultiFormatOneDReader {
    possible_formats: HashSet<BarcodeFormat>,
    use_code_39_check_digit: bool,
    upcean_reader: MultiFormatUPCEANReader,
    rss_14_reader: RSS14Reader,
    rss_expanded_reader: RSSExpandedReader,
}
impl OneDReader for MultiFormatOneDReader {
    fn decode_row(
        &mut self,
        row_number: u32,
        row: &crate::common::BitArray,
        hints: &DecodeHints,
    ) -> Result<RXingResult> {
        let Self {
            possible_formats,
            use_code_39_check_digit,
            upcean_reader,
            rss_14_reader,
            rss_expanded_reader,
        } = self;

        let possible_formats = hints
            .PossibleFormats
            .as_ref()
            .filter(|f| !f.is_empty())
            .unwrap_or(possible_formats);
        let use_code_39_check_digit = hints
            .AssumeCode39CheckDigit
            .unwrap_or(*use_code_39_check_digit);

        if !possible_formats.is_empty() {
            if (possible_formats.contains(&BarcodeFormat::EAN_13)
                || possible_formats.contains(&BarcodeFormat::UPC_A)
                || possible_formats.contains(&BarcodeFormat::EAN_8)
                || possible_formats.contains(&BarcodeFormat::UPC_E))
                && let Ok(res) = upcean_reader.decode_row(row_number, row, hints)
            {
                return Ok(res);
            }
            if possible_formats.contains(&BarcodeFormat::CODE_39)
                && let Ok(res) = Code39Reader::with_use_check_digit(use_code_39_check_digit)
                    .decode_row(row_number, row, hints)
            {
                return Ok(res);
            }
            if possible_formats.contains(&BarcodeFormat::CODE_93)
                && let Ok(res) = Code93Reader::default().decode_row(row_number, row, hints)
            {
                return Ok(res);
            }
            if possible_formats.contains(&BarcodeFormat::CODE_128)
                && let Ok(res) = Code128Reader.decode_row(row_number, row, hints)
            {
                return Ok(res);
            }
            if possible_formats.contains(&BarcodeFormat::ITF)
                && let Ok(res) = ITFReader::default().decode_row(row_number, row, hints)
            {
                return Ok(res);
            }
            if possible_formats.contains(&BarcodeFormat::CODABAR)
                && let Ok(res) = CodaBarReader::default().decode_row(row_number, row, hints)
            {
                return Ok(res);
            }
            if possible_formats.contains(&BarcodeFormat::RSS_14)
                && let Ok(res) = rss_14_reader.decode_row(row_number, row, hints)
            {
                return Ok(res);
            }
            if possible_formats.contains(&BarcodeFormat::RSS_EXPANDED)
                && let Ok(res) = rss_expanded_reader.decode_row(row_number, row, hints)
            {
                return Ok(res);
            }
            if possible_formats.contains(&BarcodeFormat::TELEPEN)
                && let Ok(res) = TelepenReader::default().decode_row(row_number, row, hints)
            {
                return Ok(res);
            }
        } else {
            if let Ok(res) = upcean_reader.decode_row(row_number, row, hints) {
                return Ok(res);
            }
            if let Ok(res) = Code39Reader::with_use_check_digit(use_code_39_check_digit)
                .decode_row(row_number, row, hints)
            {
                return Ok(res);
            }
            if let Ok(res) = CodaBarReader::default().decode_row(row_number, row, hints) {
                return Ok(res);
            }
            if let Ok(res) = Code93Reader::default().decode_row(row_number, row, hints) {
                return Ok(res);
            }
            if let Ok(res) = Code128Reader.decode_row(row_number, row, hints) {
                return Ok(res);
            }
            if let Ok(res) = ITFReader::default().decode_row(row_number, row, hints) {
                return Ok(res);
            }
            if let Ok(res) = rss_14_reader.decode_row(row_number, row, hints) {
                return Ok(res);
            }
            if let Ok(res) = rss_expanded_reader.decode_row(row_number, row, hints) {
                return Ok(res);
            }
            if let Ok(res) = TelepenReader::default().decode_row(row_number, row, hints) {
                return Ok(res);
            }
        }

        Err(Exceptions::NOT_FOUND)
    }
}
impl MultiFormatOneDReader {
    pub fn new(hints: &DecodeHints) -> Self {
        let use_code_39_check_digit = matches!(hints.AssumeCode39CheckDigit, Some(true));
        let possible_formats = if let Some(p) = &hints.PossibleFormats {
            p.clone()
        } else {
            HashSet::new()
        };

        Self {
            possible_formats,
            use_code_39_check_digit,
            upcean_reader: MultiFormatUPCEANReader::new(hints),
            rss_14_reader: RSS14Reader::default(),
            rss_expanded_reader: RSSExpandedReader::default(),
        }
    }
}

use crate::Reader;
use std::collections::HashSet;

impl Reader for MultiFormatOneDReader {
    fn decode_with_hints<B: Binarizer>(
        &mut self,
        image: &mut crate::BinaryBitmap<B>,
        hints: &DecodeHints,
    ) -> Result<RXingResult> {
        crate::oned::decode_with_rotation(self, image, hints)
    }

    fn reset(&mut self) {
        self.rss_14_reader.reset();
        self.rss_expanded_reader.reset();
    }
}
