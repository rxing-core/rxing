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

/// This class hierarchy provides a set of methods to convert luminance data to 1 bit data.
/// It allows the algorithm to vary polymorphically, for example allowing a very expensive
/// thresholding technique for servers and a fast one for mobile. It also permits the implementation
/// to vary, e.g. a JNI version for Android and a Java fallback version for other platforms.
///
/// Author: dswitkin@google.com (Daniel Switkin)
pub trait Binarizer {
    //private final LuminanceSource source;
    //fn new(source:dyn LuminanceSource) -> Self;

    type Source: LuminanceSource;

    fn get_luminance_source(&self) -> &Self::Source;

    /// Converts one row of luminance data to 1 bit data. May actually do the conversion, or return
    /// cached data. Callers should assume this method is expensive and call it as seldom as
    /// possible. This method is intended for decoding 1D barcodes and may choose to apply
    /// sharpening. For callers which only examine one row of pixels at a time, the same BitArray
    /// should be reused and passed in with each call for performance. However it is legal to keep
    /// more than one row at a time if needed.
    ///
    /// # Arguments
    ///
    /// - `y`: The row to fetch, which must be in \[0, bitmap height)
    /// - `row`: An optional preallocated array. If null or too small, it will be ignored. If used,
    ///   the Binarizer will call BitArray.clear(). Always use the returned object.
    ///
    /// Returns the array of bits for this row (true means black).
    ///
    /// # Errors
    ///
    /// - `Exceptions::NOT_FOUND` if row can't be binarized
    fn get_black_row(&self, y: usize) -> Result<Cow<'_, BitArray>>;

    // An alternate version of get_black_row that fetches the line from the matrix if
    // it has already been generated, falling back to get_black_row if it hasn't.
    fn get_black_row_from_matrix(&self, y: usize) -> Result<Cow<'_, BitArray>>;

    /// Converts a 2D array of luminance data to 1 bit data. As above, assume this method is
    /// expensive and do not call it repeatedly. This method is intended for decoding 2D barcodes
    /// and may or may not apply sharpening. Therefore, a row from this matrix may not be identical
    /// to one fetched using getBlackRow(), so don't mix and match between them.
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
    /// cache of 1 bit data. See Effective Java for why we can't use Java's clone() method.
    ///
    /// # Arguments
    ///
    /// - `source`: The LuminanceSource this Binarizer will operate on.
    ///
    /// Returns a new concrete Binarizer implementation object.
    fn create_binarizer(&self, source: Self::Source) -> Self
    where
        Self: Sized;

    fn get_width(&self) -> usize;

    fn get_height(&self) -> usize;
}
