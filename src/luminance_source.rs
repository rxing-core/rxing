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

use crate::Exceptions;
use crate::common::Result;

/// A grayscale image: the input to decoding, wrapped in a [`Binarizer`](crate::Binarizer) and a
/// [`BinaryBitmap`](crate::BinaryBitmap).
///
/// Luminance values range from 0 (black) to 255 (white). Implementations adapt different pixel
/// formats: [`Luma8LuminanceSource`](crate::Luma8LuminanceSource) for 8-bit grayscale,
/// [`RGBLuminanceSource`](crate::RGBLuminanceSource) for packed RGB,
/// [`PlanarYUVLuminanceSource`](crate::PlanarYUVLuminanceSource) for camera frames, and
/// `BufferedImageLuminanceSource` for images from the `image` crate. Cropping and rotating return
/// a new source and leave this one unchanged.
///
/// Author: dswitkin@google.com (Daniel Switkin)
pub trait LuminanceSource {
    /// Whether this source supports [`rotate_counter_clockwise`](Self::rotate_counter_clockwise).
    const SUPPORTS_ROTATION: bool = false;
    /// Whether this source supports [`crop`](Self::crop).
    const SUPPORTS_CROP: bool = false;

    //fn new( width:usize,  height:usize) -> Self;

    /// Returns row `y` of luminance values, or `None` if `y` is outside the image.
    ///
    /// Implementations should fetch only this row rather than the whole image, since 1D readers
    /// may never call [`get_matrix`](Self::get_matrix).
    fn get_row(&self, y: usize) -> Option<Cow<'_, [u8]>>;

    /// Get a column of the image. Borrowed only when the underlying storage
    /// makes a column contiguous; otherwise an owned copy.
    fn get_column(&self, x: usize) -> Cow<'_, [u8]> {
        let width = self.get_width();
        let height = self.get_height();
        if x >= width {
            return Cow::Owned(Vec::new());
        }
        let matrix = self.get_matrix();
        let mut col = Vec::with_capacity(height);
        for y in 0..height {
            if let Some(&px) = matrix.get(y * width + x) {
                col.push(px);
            }
        }
        Cow::Owned(col)
    }

    /// Returns the whole image as luminance values in row-major order: the value at `(x, y)` is
    /// at index `y * width + x`.
    fn get_matrix(&self) -> Cow<'_, [u8]>;

    /// Returns the width of the bitmap.
    fn get_width(&self) -> usize;

    /// Returns the height of the bitmap.
    fn get_height(&self) -> usize;

    /// Returns whether this subclass supports cropping.
    fn is_crop_supported(&self) -> bool {
        Self::SUPPORTS_CROP
    }

    /// Returns whether this subclass supports counter-clockwise rotation.
    fn is_rotate_supported(&self) -> bool {
        Self::SUPPORTS_ROTATION
    }

    /// Returns a new source holding the given rectangle of this one. Implementations may share
    /// the original data rather than copy it. Returns `Exceptions::UNSUPPORTED_OPERATION` if
    /// [`is_crop_supported`](Self::is_crop_supported) is `false`, and
    /// `Exceptions::ILLEGAL_ARGUMENT` if the rectangle does not fit in the image.
    ///
    /// # Arguments
    ///
    /// - `left`: The left coordinate, which must be in \[0,getWidth())
    /// - `top`: The top coordinate, which must be in \[0,getHeight())
    /// - `width`: The width of the rectangle to crop.
    /// - `height`: The height of the rectangle to crop.
    ///
    /// Returns a cropped version of this object.
    fn crop(&self, _left: usize, _top: usize, _width: usize, _height: usize) -> Result<Self>
    where
        Self: Sized,
    {
        Err(Exceptions::unsupported_operation_with(
            "This luminance source does not support cropping.",
        ))
    }

    /// Inverts the image in place: each value becomes `255 - value`, so black becomes white and
    /// white becomes black. Calling it again restores the original.
    fn invert(&mut self); /* {
    return InvertedLuminanceSource::new_with_delegate(self);
    }*/

    /// Returns a new source rotated 90 degrees counterclockwise. Returns
    /// `Exceptions::UNSUPPORTED_OPERATION` if [`is_rotate_supported`](Self::is_rotate_supported) is
    /// `false`.
    ///
    /// Returns a rotated version of this object.
    fn rotate_counter_clockwise(&self) -> Result<Self>
    where
        Self: Sized,
    {
        Err(Exceptions::unsupported_operation_with(
            "This luminance source does not support rotation by 90 degrees.",
        ))
    }

    /// Returns a new source rotated 45 degrees counterclockwise. Only `BufferedImageLuminanceSource`
    /// supports it; other sources return `Exceptions::UNSUPPORTED_OPERATION`.
    ///
    /// Returns a rotated version of this object.
    fn rotate_counter_clockwise_45(&self) -> Result<Self>
    where
        Self: Sized,
    {
        Err(Exceptions::unsupported_operation_with(
            "This luminance source does not support rotation by 45 degrees.",
        ))
    }

    /// Returns `vec_to_invert` with each value replaced by `255 - value`.
    #[inline(always)]
    fn invert_block_of_bytes(&self, vec_to_invert: Vec<u8>) -> Vec<u8> {
        let mut iv = vec_to_invert;
        for itm in iv.iter_mut() {
            let z = *itm;
            *itm = 255 - z;
        }
        iv
    }

    /// Returns the luminance at `(x, y)`. The default implementation returns 0 for a point outside
    /// the image; implementations may instead panic, as `Luma8LuminanceSource` does.
    fn get_luma8_point(&self, x: usize, y: usize) -> u8 {
        self.get_row(y)
            .and_then(|row| row.get(x).copied())
            .unwrap_or(0)
    }

    /*
    @Override
    public final String toString() {
      byte[] row = new byte[width];
      StringBuilder result = new StringBuilder(height * (width + 1));
      for (int y = 0; y < height; y++) {
        row = getRow(y, row);
        for (int x = 0; x < width; x++) {
          int luminance = row[x] & 0xFF;
          char c;
          if (luminance < 0x40) {
            c = '#';
          } else if (luminance < 0x80) {
            c = '+';
          } else if (luminance < 0xC0) {
            c = '.';
          } else {
            c = ' ';
          }
          result.append(c);
        }
        result.append('\n');
      }
      return result.toString();
    }*/
}
