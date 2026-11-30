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

use std::{collections::HashMap, fmt};

use crate::{
    BarcodeFormat, MetadataDictionary, Point, RXingResultMetadataType, RXingResultMetadataValue,
    common::cpp_essentials::DecoderResult,
};

/// The metadata of an [`RXingResult`], by kind.
pub type RXingResultMetaDataDictionary = HashMap<RXingResultMetadataType, RXingResultMetadataValue>;

#[cfg(feature = "serde")]
use serde::{Deserialize, Serialize};

/// Encapsulates the result of decoding a barcode within an image.
///
/// Author: Sean Owen
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RXingResult {
    text: String,
    rawBytes: Vec<u8>,
    numBits: usize,
    resultPoints: Vec<Point>,
    format: BarcodeFormat,
    resultMetadata: RXingResultMetaDataDictionary,
    timestamp: u128,
    line_count: usize,
}
/// Milliseconds since the Unix epoch, for a result's timestamp.
///
/// Uses the standard library's clock, so that `chrono` is only needed by the
/// features that parse dates (`client_support`). `std::time::SystemTime` is
/// not available on `wasm32-unknown-unknown`, so `wasm_support` keeps using
/// chrono's JavaScript-backed clock there.
pub(crate) fn timestamp_now_millis() -> u128 {
    #[cfg(all(feature = "wasm_support", target_arch = "wasm32"))]
    {
        chrono::Utc::now().timestamp_millis().max(0) as u128
    }
    #[cfg(not(all(feature = "wasm_support", target_arch = "wasm32")))]
    {
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_millis())
            .unwrap_or_default()
    }
}

impl RXingResult {
    /// Creates a result with the current time as its timestamp and `8 * raw_bytes.len()` valid
    /// bits. Readers create results; you only need this to build one yourself.
    pub fn new(
        text: &str,
        rawBytes: Vec<u8>,
        resultPoints: Vec<Point>,
        format: BarcodeFormat,
    ) -> Self {
        Self::new_timestamp(text, rawBytes, resultPoints, format, timestamp_now_millis())
    }

    /// Like [`new`](Self::new), with an explicit timestamp in milliseconds since the Unix epoch.
    pub fn new_timestamp(
        text: &str,
        rawBytes: Vec<u8>,
        resultPoints: Vec<Point>,
        format: BarcodeFormat,
        timestamp: u128,
    ) -> Self {
        let l = rawBytes.len();
        Self::new_complex(text, rawBytes, 8 * l, resultPoints, format, timestamp)
    }

    /// Like [`new_timestamp`](Self::new_timestamp), with the number of valid bits in `rawBytes`
    /// given explicitly, for formats whose data does not end on a byte boundary.
    pub fn new_complex(
        text: &str,
        rawBytes: Vec<u8>,
        numBits: usize,
        resultPoints: Vec<Point>,
        format: BarcodeFormat,
        timestamp: u128,
    ) -> Self {
        Self {
            text: text.to_owned(),
            rawBytes,
            numBits,
            resultPoints,
            format,
            resultMetadata: HashMap::new(),
            timestamp,
            line_count: 0,
        }
    }

    /// Returns this result with its points replaced by `points`.
    pub fn with_point(self, points: Vec<Point>) -> Self {
        Self {
            text: self.text,
            rawBytes: self.rawBytes,
            numBits: self.numBits,
            resultPoints: points,
            format: self.format,
            resultMetadata: self.resultMetadata,
            timestamp: self.timestamp,
            line_count: self.line_count,
        }
    }

    /// Builds a result from a zxing-cpp style [`DecoderResult`], adding its error correction
    /// level, symbology identifier and any structured append information as metadata.
    pub fn with_decoder_result<T>(
        res: DecoderResult<T>,
        resultPoints: &[Point],
        format: BarcodeFormat,
    ) -> Self
    where
        T: Copy + Clone + Default + Eq + PartialEq,
    {
        let mut new_res = Self::new(
            &res.text(),
            res.content().bytes().to_vec(),
            resultPoints.to_vec(),
            format,
        );

        let mut meta_data = MetadataDictionary::new();
        meta_data.insert(
            RXingResultMetadataType::ERROR_CORRECTION_LEVEL,
            RXingResultMetadataValue::ErrorCorrectionLevel(res.ecLevel().to_owned()),
        );
        // Only for a symbol with a Structured Append header, and as QRCodeReader stores them:
        // the symbol sequence indicator, position - 1 in the high nibble and total - 1 in the
        // low nibble, and the parity byte (ISO/IEC 18004:2015 8.2 and 8.3).
        let sai = res.structuredAppend();
        if sai.index >= 0
            && sai.count > 0
            && let Ok(parity) = sai.id.parse()
        {
            meta_data.insert(
                RXingResultMetadataType::STRUCTURED_APPEND_SEQUENCE,
                RXingResultMetadataValue::StructuredAppendSequence(
                    (sai.index << 4) | (sai.count - 1),
                ),
            );
            meta_data.insert(
                RXingResultMetadataType::STRUCTURED_APPEND_PARITY,
                RXingResultMetadataValue::StructuredAppendParity(parity),
            );
        }
        meta_data.insert(
            RXingResultMetadataType::SYMBOLOGY_IDENTIFIER,
            RXingResultMetadataValue::SymbologyIdentifier(res.symbologyIdentifier()),
        );

        new_res.putAllMetadata(meta_data);

        new_res
    }

    /// Returns raw text encoded by the barcode.
    pub fn getText(&self) -> &str {
        &self.text
    }

    /// Returns the raw bytes encoded by the barcode, or an empty slice if the format does not
    /// provide them.
    pub fn getRawBytes(&self) -> &[u8] {
        &self.rawBytes
    }

    /// Since: 3.3.0
    ///
    /// Returns how many bits of `getRawBytes()` are valid; typically 8 times its length.
    pub fn getNumBits(&self) -> usize {
        self.numBits
    }

    /// Returns points related to the barcode in the image. These are typically points identifying
    /// finder patterns or the corners of the barcode. The exact meaning is specific to the type of
    /// barcode that was decoded.
    pub fn getPoints(&self) -> &[Point] {
        &self.resultPoints
    }

    /// Mutable access to the points, for example to move them into another coordinate system.
    pub fn getPointsMut(&mut self) -> &mut [Point] {
        &mut self.resultPoints
    }

    /// Currently necessary because the external OneDReader proc macro uses it.
    pub fn getRXingResultPoints(&self) -> &[Point] {
        &self.resultPoints
    }

    /// Currently necessary because the external OneDReader proc macro uses it.
    pub fn getRXingResultPointsMut(&mut self) -> &mut [Point] {
        &mut self.resultPoints
    }

    /// Returns `BarcodeFormat` representing the format of the barcode that was decoded.
    pub fn getBarcodeFormat(&self) -> &BarcodeFormat {
        &self.format
    }

    /// Returns the metadata the reader found about the barcode, such as its orientation or error
    /// correction level. Empty if there is none; see [`RXingResultMetadataType`] for the kinds.
    pub fn getRXingResultMetadata(&self) -> &RXingResultMetaDataDictionary {
        &self.resultMetadata
    }

    /// Adds one piece of metadata, replacing any earlier value of the same kind.
    pub fn putMetadata(
        &mut self,
        md_type: RXingResultMetadataType,
        value: RXingResultMetadataValue,
    ) {
        self.resultMetadata.insert(md_type, value);
    }

    /// Adds every entry of `metadata`, replacing earlier values of the same kinds.
    pub fn putAllMetadata(&mut self, metadata: RXingResultMetaDataDictionary) {
        if self.resultMetadata.is_empty() {
            let _ = std::mem::replace(&mut self.resultMetadata, metadata);
        } else {
            for (key, value) in metadata.into_iter() {
                self.resultMetadata.insert(key, value);
            }
        }
    }

    /// Appends `newPoints` to this result's points, leaving `newPoints` empty.
    pub fn addPoints(&mut self, newPoints: &mut Vec<Point>) {
        if !newPoints.is_empty() {
            self.resultPoints.append(newPoints);
        }
    }

    /// Returns when the result was created, in milliseconds since the Unix epoch.
    pub fn getTimestamp(&self) -> u128 {
        self.timestamp
    }

    /// For 1D barcodes read by the zxing-cpp style readers, how many scan lines agreed on this
    /// result; 0 otherwise.
    pub fn line_count(&self) -> usize {
        self.line_count
    }

    /// Sets the value [`line_count`](Self::line_count) returns.
    pub fn set_line_count(&mut self, lc: usize) {
        self.line_count = lc
    }

    /// Replaces this result's points with `points`.
    pub fn replace_points(&mut self, points: Vec<Point>) {
        self.resultPoints = points
    }
}

impl fmt::Display for RXingResult {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.text)
    }
}
