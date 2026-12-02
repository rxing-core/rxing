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

use crate::{Binarizer, BinaryBitmap, DecodeHints, RXingResult, common::Result};

/// Implementations of this interface can decode an image of a barcode in some format into
/// the String it encodes. For example, `QRCodeReader` can
/// decode a QR code. The decoder may optionally receive hints from the caller which may help
/// it decode more quickly or accurately.
///
/// See `MultiFormatReader`, which attempts to determine what barcode
/// format is present within the image as well, and then decodes it accordingly.
///
/// Authors: Sean Owen, dswitkin@google.com (Daniel Switkin)
pub trait Reader {
    /// Locates and decodes a barcode in some format within an image.
    ///
    /// # Arguments
    ///
    /// - `image`: image of barcode to decode
    ///
    /// Returns string which the barcode encodes.
    ///
    /// # Errors
    ///
    /// - `Exceptions::NOT_FOUND` if no potential barcode is found
    /// - `Exceptions::CHECKSUM` if a potential barcode is found but does not pass its checksum
    /// - `Exceptions::FORMAT` if a potential barcode is found but format is invalid
    ///
    /// The default implementation calls [`Reader::decode_with_hints`] with default hints.
    fn decode<B: Binarizer>(&mut self, image: &mut BinaryBitmap<B>) -> Result<RXingResult> {
        self.decode_with_hints(image, &DecodeHints::default())
    }

    /// Locates and decodes a barcode in some format within an image. This method also accepts
    /// hints, each possibly associated to some data, which may help the implementation decode.
    ///
    /// # Arguments
    ///
    /// - `image`: image of barcode to decode
    /// - `hints`: passed as a `Map` from `DecodeHintType` to arbitrary data. The meaning of the
    ///   data depends upon the hint type. The implementation may or may not do anything with these
    ///   hints.
    ///
    /// Returns string which the barcode encodes.
    ///
    /// # Errors
    ///
    /// - `Exceptions::NOT_FOUND` if no potential barcode is found
    /// - `Exceptions::CHECKSUM` if a potential barcode is found but does not pass its checksum
    /// - `Exceptions::FORMAT` if a potential barcode is found but format is invalid
    fn decode_with_hints<B: Binarizer>(
        &mut self,
        image: &mut BinaryBitmap<B>,
        hints: &DecodeHints,
    ) -> Result<RXingResult>;

    /// Resets any internal state the implementation has after a decode, to prepare it
    /// for reuse.
    fn reset(&mut self) { /* do nothing */
    }
}
/// A [`Reader`] that can decode through a shared reference, because decoding does not change its
/// state. Useful for sharing one reader between threads.
pub trait ImmutableReader {
    /// Like [`Reader::decode`], through a shared reference.
    fn immutable_decode<B: Binarizer>(&self, image: &mut BinaryBitmap<B>) -> Result<RXingResult> {
        self.immutable_decode_with_hints(image, &DecodeHints::default())
    }

    /// Like [`Reader::decode_with_hints`], through a shared reference.
    fn immutable_decode_with_hints<B: Binarizer>(
        &self,
        image: &mut BinaryBitmap<B>,
        hints: &DecodeHints,
    ) -> Result<RXingResult>;
}
