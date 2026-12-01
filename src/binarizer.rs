/*
 * Copyright 2009 ZXing authors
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

use std::borrow::Cow;

use crate::{
    LuminanceSource,
    common::{BitArray, BitMatrix, LineOrientation, Result},
};

/// Converts the grayscale values of a [`LuminanceSource`] into black and white (1 bit) data for
/// the readers.
///
/// [`HybridBinarizer`](crate::common::HybridBinarizer) is the usual choice. It thresholds each
/// block of the image locally, which copes with shadows and uneven light.
/// [`GlobalHistogramBinarizer`](crate::common::GlobalHistogramBinarizer) uses one threshold for
/// the whole image, which is faster and suits evenly lit images.
///
/// Author: dswitkin@google.com (Daniel Switkin)
pub trait Binarizer {
    //private final LuminanceSource source;
    //fn new(source:dyn LuminanceSource) -> Self;

    /// The type of luminance source this binarizer reads.
    type Source: LuminanceSource;

    /// Returns the luminance source this binarizer reads.
    fn get_luminance_source(&self) -> &Self::Source;

    /// Converts row `y` to 1 bit data, where `true` means black. May convert it or return cached
    /// data; assume it is expensive. Intended for decoding 1D barcodes, and may apply sharpening.
    ///
    /// # Errors
    ///
    /// - `Exceptions::NOT_FOUND` if row can't be binarized
    fn get_black_row(&self, y: usize) -> Result<Cow<'_, BitArray>>;

    /// Like [`get_black_row`](Self::get_black_row), but takes the row from the black matrix if it
    /// has already been computed, so the row matches what 2D readers see.
    fn get_black_row_from_matrix(&self, y: usize) -> Result<Cow<'_, BitArray>>;

    /// Converts a 2D array of luminance data to 1 bit data. As above, assume this method is
    /// expensive and do not call it repeatedly. This method is intended for decoding 2D barcodes
    /// and may or may not apply sharpening. Therefore, a row from this matrix may not be identical
    /// to one fetched using [`get_black_row`](Self::get_black_row), so don't mix and match between
    /// them.
    ///
    /// Returns the 2D array of bits for the image (true means black).
    ///
    /// # Errors
    ///
    /// - `Exceptions::NOT_FOUND` if image can't be binarized to make a matrix
    fn get_black_matrix(&self) -> Result<&BitMatrix>;

    /// Get a row or column of the image
    fn get_black_line(&self, l: usize, lt: LineOrientation) -> Result<Cow<'_, BitArray>>;

    /// Creates a new object with the same type as this Binarizer implementation, but with pristine
    /// state. This is needed because Binarizer implementations may be stateful, e.g. keeping a
    /// cache of 1 bit data.
    ///
    /// # Arguments
    ///
    /// - `source`: The LuminanceSource this Binarizer will operate on.
    ///
    /// Returns a new concrete Binarizer implementation object.
    fn create_binarizer(&self, source: Self::Source) -> Self
    where
        Self: Sized;

    /// Returns the width of the image, in pixels.
    fn get_width(&self) -> usize;

    /// Returns the height of the image, in pixels.
    fn get_height(&self) -> usize;
}
