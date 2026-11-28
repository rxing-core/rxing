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

use crate::{BarcodeFormat, EncodeHints, Exceptions, Writer, common::Result};

#[cfg(feature = "oned")]
use crate::oned::{
    CodaBarWriter, Code39Writer, Code93Writer, Code128Writer, EAN8Writer, EAN13Writer, ITFWriter,
    TelepenWriter, UPCAWriter, UPCEWriter,
};

#[cfg(feature = "aztec")]
use crate::aztec::AztecWriter;

#[cfg(feature = "datamatrix")]
use crate::datamatrix::DataMatrixWriter;

#[cfg(feature = "pdf417")]
use crate::pdf417::PDF417Writer;

#[cfg(feature = "qrcode")]
use crate::qrcode::QRCodeWriter;

/**
 * This is a factory class which finds the appropriate Writer subclass for the BarcodeFormat
 * requested and encodes the barcode with the supplied contents.
 *
 * @author dswitkin@google.com (Daniel Switkin)
 */
#[derive(Default)]
pub struct MultiFormatWriter;

impl Writer for MultiFormatWriter {
    fn encode(
        &self,
        contents: &str,
        format: &crate::BarcodeFormat,
        width: i32,
        height: i32,
    ) -> Result<crate::common::BitMatrix> {
        self.encode_with_hints(contents, format, width, height, &EncodeHints::default())
    }

    fn encode_with_hints(
        &self,
        contents: &str,
        format: &crate::BarcodeFormat,
        width: i32,
        height: i32,
        hints: &EncodeHints,
    ) -> Result<crate::common::BitMatrix> {
        match format {
            #[cfg(feature = "oned")]
            BarcodeFormat::EAN_8 => {
                EAN8Writer.encode_with_hints(contents, format, width, height, hints)
            }
            #[cfg(feature = "oned")]
            BarcodeFormat::UPC_E => {
                UPCEWriter.encode_with_hints(contents, format, width, height, hints)
            }
            #[cfg(feature = "oned")]
            BarcodeFormat::EAN_13 => {
                EAN13Writer.encode_with_hints(contents, format, width, height, hints)
            }
            #[cfg(feature = "oned")]
            BarcodeFormat::UPC_A => {
                UPCAWriter::default().encode_with_hints(contents, format, width, height, hints)
            }
            #[cfg(feature = "qrcode")]
            BarcodeFormat::QR_CODE => {
                QRCodeWriter.encode_with_hints(contents, format, width, height, hints)
            }
            #[cfg(feature = "oned")]
            BarcodeFormat::CODE_39 => {
                Code39Writer.encode_with_hints(contents, format, width, height, hints)
            }
            #[cfg(feature = "oned")]
            BarcodeFormat::CODE_93 => {
                Code93Writer.encode_with_hints(contents, format, width, height, hints)
            }
            #[cfg(feature = "oned")]
            BarcodeFormat::CODE_128 => {
                Code128Writer.encode_with_hints(contents, format, width, height, hints)
            }
            #[cfg(feature = "oned")]
            BarcodeFormat::ITF => {
                ITFWriter.encode_with_hints(contents, format, width, height, hints)
            }
            #[cfg(feature = "pdf417")]
            BarcodeFormat::PDF_417 => {
                PDF417Writer.encode_with_hints(contents, format, width, height, hints)
            }
            #[cfg(feature = "oned")]
            BarcodeFormat::CODABAR => {
                CodaBarWriter.encode_with_hints(contents, format, width, height, hints)
            }
            #[cfg(feature = "datamatrix")]
            BarcodeFormat::DATA_MATRIX => {
                DataMatrixWriter.encode_with_hints(contents, format, width, height, hints)
            }
            #[cfg(feature = "oned")]
            BarcodeFormat::TELEPEN => {
                TelepenWriter.encode_with_hints(contents, format, width, height, hints)
            }
            #[cfg(feature = "aztec")]
            BarcodeFormat::AZTEC => {
                AztecWriter.encode_with_hints(contents, format, width, height, hints)
            }
            _ => Err(Exceptions::illegal_argument_with(format!(
                "No encoder available for format {format:?}"
            ))),
        }
    }
}
