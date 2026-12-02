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

//package com.google.zxing;

use crate::{
    BarcodeFormat, EncodeHints,
    common::{BitMatrix, Result},
};

/// Encodes text as a barcode image, returned as a [`BitMatrix`].
///
/// Each format has its own writer, such as `QRCodeWriter`;
/// [`MultiFormatWriter`](crate::MultiFormatWriter) picks the right one for a [`BarcodeFormat`].
/// `width` and `height` are the preferred size in pixels. Writers scale the symbol up to fill it
/// and center it, except PDF417, which keeps its aspect ratio and can come out smaller. No writer
/// goes below the size the symbol needs, so `0` gives the smallest output: one pixel per module,
/// and one pixel high for 1D formats.
///
/// Author: dswitkin@google.com (Daniel Switkin)
pub trait Writer {
    /// Encode a barcode using the default settings.
    ///
    /// # Arguments
    ///
    /// - `contents`: The contents to encode in the barcode
    /// - `format`: The barcode format to generate
    /// - `width`: The preferred width in pixels
    /// - `height`: The preferred height in pixels
    ///
    /// Returns `BitMatrix` representing encoded barcode image.
    ///
    /// # Errors
    ///
    /// - `Exceptions::WRITER` if contents cannot be encoded legally in a format
    ///
    /// The default implementation calls [`Writer::encode_with_hints`] with default hints.
    fn encode(
        &self,
        contents: &str,
        format: &BarcodeFormat,
        width: i32,
        height: i32,
    ) -> Result<BitMatrix> {
        self.encode_with_hints(contents, format, width, height, &EncodeHints::default())
    }

    /// # Arguments
    ///
    /// - `contents`: The contents to encode in the barcode
    /// - `format`: The barcode format to generate
    /// - `width`: The preferred width in pixels
    /// - `height`: The preferred height in pixels
    /// - `hints`: Additional parameters to supply to the encoder
    ///
    /// Returns `BitMatrix` representing encoded barcode image.
    ///
    /// # Errors
    ///
    /// - `Exceptions::WRITER` if contents cannot be encoded legally in a format
    fn encode_with_hints(
        &self,
        contents: &str,
        format: &BarcodeFormat,
        width: i32,
        height: i32,
        hints: &EncodeHints,
    ) -> Result<BitMatrix>;
}
