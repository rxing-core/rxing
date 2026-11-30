/*
 * Copyright 2007 ZXing authors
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

use std::collections::HashSet;

use crate::DecodeHints;
use crate::common::Result;
#[cfg(feature = "qrcode")]
use crate::qrcode::cpp_port::QrReader;
use crate::{BarcodeFormat, Binarizer, BinaryBitmap, Exceptions, RXingResult, Reader};

#[cfg(feature = "aztec")]
use crate::aztec::AztecReader;

#[cfg(feature = "datamatrix")]
use crate::datamatrix::DataMatrixReader;

#[cfg(feature = "maxicode")]
use crate::maxicode::MaxiCodeReader;

#[cfg(feature = "oned")]
use crate::oned::MultiFormatOneDReader;
#[cfg(feature = "oned")]
use crate::oned::cpp::ODReader;

#[cfg(feature = "pdf417")]
use crate::pdf417::PDF417Reader;
#[cfg(feature = "qrcode")]
use crate::qrcode::QRCodeReader;

#[cfg(feature = "oned")]
pub(crate) const ONE_D_FORMATS: [BarcodeFormat; 12] = [
    BarcodeFormat::UPC_A,
    BarcodeFormat::UPC_E,
    BarcodeFormat::EAN_13,
    BarcodeFormat::EAN_8,
    BarcodeFormat::CODABAR,
    BarcodeFormat::CODE_39,
    BarcodeFormat::CODE_93,
    BarcodeFormat::CODE_128,
    BarcodeFormat::ITF,
    BarcodeFormat::RSS_14,
    BarcodeFormat::RSS_EXPANDED,
    BarcodeFormat::TELEPEN,
];

/// Decodes any supported barcode format, like [`MultiFormatReader`](crate::MultiFormatReader), but
/// keeps one instance of every format reader and reuses it across calls.
///
/// `MultiFormatReader` creates most format readers anew for each decode. This reader holds them
/// all, and [`reset`](Reader::reset) resets each of them. Use it when one reader object makes many
/// decodes, for example as the inner reader of
/// `GenericMultipleBarcodeReader`, which the
/// `detect_multiple_*` [helpers](crate::helpers) do. Otherwise the two behave the same: both try
/// the formats in the same order and honor the same [`DecodeHints`].
///
/// Authors: Sean Owen, dswitkin@google.com (Daniel Switkin)
#[derive(Default)]
pub struct MultiUseMultiFormatReader {
    hints: DecodeHints,
    possible_formats: HashSet<BarcodeFormat>,
    try_harder: bool,
    #[cfg(feature = "oned")]
    one_d_reader: MultiFormatOneDReader,
    #[cfg(feature = "qrcode")]
    qr_code_reader: QRCodeReader,
    #[cfg(feature = "datamatrix")]
    data_matrix_reader: DataMatrixReader,
    #[cfg(feature = "aztec")]
    aztec_reader: AztecReader,
    #[cfg(feature = "pdf417")]
    pdf417_reader: PDF417Reader,
    #[cfg(feature = "maxicode")]
    maxicode_reader: MaxiCodeReader,
    #[cfg(feature = "qrcode")]
    cpp_qrcode_reader: QrReader,
}

impl Reader for MultiUseMultiFormatReader {
    /// This version of decode honors the intent of Reader.decode(BinaryBitmap) in that it passes
    /// null as a hint to the decoders. However, that makes it inefficient to call repeatedly. Use
    /// setHints() followed by decodeWithState() for continuous scan applications.
    ///
    /// # Arguments
    ///
    /// - `image`: The pixel data to decode
    ///
    /// Returns the contents of the image.
    ///
    /// # Errors
    ///
    /// - `Exceptions::NOT_FOUND`: Any errors which occurred
    fn decode<B: Binarizer>(&mut self, image: &mut BinaryBitmap<B>) -> Result<RXingResult> {
        self.set_hints(&DecodeHints::default());
        self.decode_internal(image)
    }

    /// Decode an image using the hints provided. Does not honor existing state.
    ///
    /// # Arguments
    ///
    /// - `image`: The pixel data to decode
    /// - `hints`: The hints to use, clearing the previous state.
    ///
    /// Returns the contents of the image.
    ///
    /// # Errors
    ///
    /// - `Exceptions::NOT_FOUND`: Any errors which occurred
    fn decode_with_hints<B: Binarizer>(
        &mut self,
        image: &mut BinaryBitmap<B>,
        hints: &DecodeHints,
    ) -> Result<RXingResult> {
        self.set_hints(hints);
        self.decode_internal(image)
    }

    fn reset(&mut self) {
        #[cfg(feature = "oned")]
        self.one_d_reader.reset();
        #[cfg(feature = "qrcode")]
        self.qr_code_reader.reset();
        #[cfg(feature = "datamatrix")]
        self.data_matrix_reader.reset();
        #[cfg(feature = "aztec")]
        self.aztec_reader.reset();
        #[cfg(feature = "pdf417")]
        self.pdf417_reader.reset();
        #[cfg(feature = "maxicode")]
        self.maxicode_reader.reset();
        #[cfg(feature = "qrcode")]
        self.cpp_qrcode_reader.reset();
    }
}

impl MultiUseMultiFormatReader {
    /// Decode an image using the state set up by calling setHints() previously. Continuous scan
    /// clients will get a **large** speed increase by using this instead of decode().
    ///
    /// # Arguments
    ///
    /// - `image`: The pixel data to decode
    ///
    /// Returns the contents of the image.
    ///
    /// # Errors
    ///
    /// - `Exceptions::NOT_FOUND`: Any errors which occurred
    pub fn decode_with_state<B: Binarizer>(
        &mut self,
        image: &mut BinaryBitmap<B>,
    ) -> Result<RXingResult> {
        // Default::default() already initializes all fields to valid default state,
        // so preserve whatever hints were configured via set_hints (even when
        // PossibleFormats is empty, meaning "try all formats").
        self.decode_internal(image)
    }

    /// This method adds state to the MultiFormatReader. By setting the hints once, subsequent calls
    /// to decodeWithState(image) can reuse the same set of readers without reallocating memory.
    /// This is important for performance in continuous scan clients.
    ///
    /// # Arguments
    ///
    /// - `hints`: The set of hints to use for subsequent calls to decode(image)
    pub fn set_hints(&mut self, hints: &DecodeHints) {
        self.hints.clone_from(hints);

        self.try_harder = matches!(self.hints.TryHarder, Some(true));
        self.possible_formats = if let Some(formats) = &hints.PossibleFormats {
            formats.clone()
        } else {
            HashSet::new()
        };

        #[cfg(feature = "oned")]
        {
            self.one_d_reader = MultiFormatOneDReader::new(hints);
        }
    }

    /// Decodes with the hints already set by [`set_hints`](Self::set_hints): the same as
    /// [`decode_with_state`](Self::decode_with_state).
    pub fn decode_internal<B: Binarizer>(
        &mut self,
        image: &mut BinaryBitmap<B>,
    ) -> Result<RXingResult> {
        let res = self.decode_formats(image);
        if res.is_ok() {
            return res;
        }
        if matches!(self.hints.AlsoInverted, Some(true)) {
            // Try again with the inverted image; restore afterwards so the
            // caller's bitmap is unchanged whatever the outcome.
            image.invert();
            let res = self.decode_formats(image);
            image.invert();
            if let Ok(mut r) = res {
                r.putMetadata(
                    crate::RXingResultMetadataType::IS_INVERTED,
                    crate::RXingResultMetadataValue::IsInverted(true),
                );
                return Ok(r);
            }
        }
        Err(Exceptions::NOT_FOUND)
    }

    #[allow(unused_variables)]
    fn decode_formats<B: Binarizer>(&mut self, image: &mut BinaryBitmap<B>) -> Result<RXingResult> {
        let has_formats = !self.possible_formats.is_empty();
        let has = |fmt: BarcodeFormat| !has_formats || self.possible_formats.contains(&fmt);
        #[cfg(feature = "oned")]
        let one_d = !has_formats
            || ONE_D_FORMATS
                .iter()
                .any(|e| self.possible_formats.contains(e));

        #[cfg(feature = "oned")]
        if one_d
            && !self.try_harder
            && let Ok(res) = self.one_d_reader.decode_with_hints(image, &self.hints)
        {
            return Ok(res);
        }

        #[cfg(feature = "qrcode")]
        {
            let want_qr = has(BarcodeFormat::QR_CODE);
            let want_any_qr = want_qr
                || has(BarcodeFormat::MICRO_QR_CODE)
                || has(BarcodeFormat::RECTANGULAR_MICRO_QR_CODE);
            if want_any_qr
                && let Ok(res) = self.cpp_qrcode_reader.decode_with_hints(image, &self.hints)
            {
                return Ok(res);
            }
            if want_qr && let Ok(res) = self.qr_code_reader.decode_with_hints(image, &self.hints) {
                return Ok(res);
            }
        }
        #[cfg(feature = "datamatrix")]
        if has(BarcodeFormat::DATA_MATRIX)
            && let Ok(res) = self
                .data_matrix_reader
                .decode_with_hints(image, &self.hints)
        {
            return Ok(res);
        }
        #[cfg(feature = "aztec")]
        if has(BarcodeFormat::AZTEC)
            && let Ok(res) = self.aztec_reader.decode_with_hints(image, &self.hints)
        {
            return Ok(res);
        }
        #[cfg(feature = "pdf417")]
        if has(BarcodeFormat::PDF_417)
            && let Ok(res) = self.pdf417_reader.decode_with_hints(image, &self.hints)
        {
            return Ok(res);
        }
        #[cfg(feature = "maxicode")]
        if has(BarcodeFormat::MAXICODE)
            && let Ok(res) = self.maxicode_reader.decode_with_hints(image, &self.hints)
        {
            return Ok(res);
        }
        #[cfg(feature = "oned")]
        if has(BarcodeFormat::DXFilmEdge)
            && let Ok(res) = ODReader::new(&self.hints).decode_with_hints(image, &self.hints)
        {
            return Ok(res);
        }

        #[cfg(feature = "oned")]
        if one_d
            && self.try_harder
            && let Ok(res) = self.one_d_reader.decode_with_hints(image, &self.hints)
        {
            return Ok(res);
        }

        Err(Exceptions::UNSUPPORTED_OPERATION)
    }
}

#[cfg(all(test, feature = "image", feature = "image_formats"))]
mod tests {
    use super::*;
    use crate::{BufferedImageLuminanceSource, DecodeHintValue, common::HybridBinarizer};

    #[cfg(feature = "oned")]
    #[test]
    fn decode_with_state_preserves_try_harder_without_possible_formats() {
        let rotated = image::open("test_resources/benchmark/android-2/code128-1.png")
            .expect("open code128-1.png")
            .rotate90();
        let src = BufferedImageLuminanceSource::new(rotated);
        let hints = DecodeHints::default().with(DecodeHintValue::TryHarder(true));

        let mut reader = MultiUseMultiFormatReader::default();
        reader.set_hints(&hints);

        for _ in 0..2 {
            let mut bm = BinaryBitmap::new(HybridBinarizer::new(src.clone()));
            let res = reader
                .decode_with_state(&mut bm)
                .expect("decode_with_state must honor TryHarder when PossibleFormats is empty");
            assert_eq!(res.getBarcodeFormat(), &BarcodeFormat::CODE_128);
        }
    }

    #[cfg(feature = "datamatrix")]
    #[test]
    fn decode_with_state_preserves_also_inverted_without_possible_formats() {
        let img = image::open("test_resources/blackbox/inverted/datamatrix-0123456789.png")
            .expect("open inverted datamatrix");
        let src = BufferedImageLuminanceSource::new(img);
        let hints = DecodeHints::default().with(DecodeHintValue::AlsoInverted(true));

        let mut reader = MultiUseMultiFormatReader::default();
        reader.set_hints(&hints);

        for _ in 0..2 {
            let mut bm = BinaryBitmap::new(HybridBinarizer::new(src.clone()));
            let res = reader
                .decode_with_state(&mut bm)
                .expect("decode_with_state must honor AlsoInverted when PossibleFormats is empty");
            assert_eq!(res.getBarcodeFormat(), &BarcodeFormat::DATA_MATRIX);
            assert_eq!(res.getText(), "0123456789");
        }
    }

    #[cfg(feature = "qrcode")]
    #[test]
    fn decode_with_state_works_without_prior_set_hints() {
        let img = image::open("test_resources/benchmark/android-2/qrcode-1.png")
            .expect("open qrcode-1.png");
        let src = BufferedImageLuminanceSource::new(img);
        let mut bm = BinaryBitmap::new(HybridBinarizer::new(src));

        let mut reader = MultiUseMultiFormatReader::default();
        let res = reader
            .decode_with_state(&mut bm)
            .expect("decode_with_state should work on a default reader");
        assert_eq!(res.getBarcodeFormat(), &BarcodeFormat::QR_CODE);
    }
}
