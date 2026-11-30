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

/// The base class for all objects which encode/generate a barcode image.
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
    fn encode(
        &self,
        contents: &str,
        format: &BarcodeFormat,
        width: i32,
        height: i32,
    ) -> Result<BitMatrix>;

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
