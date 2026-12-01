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

use crate::common::Result;
use crate::{Exceptions, LuminanceSource};

/// This class is used to help decode images from files which arrive as RGB data from
/// an ARGB pixel array. It does not support rotation.
///
/// Authors: dswitkin@google.com (Daniel Switkin), Betaminos
#[derive(Debug, Clone)]
pub struct RGBLuminanceSource {
    luminances: Box<[u8]>,
    dataWidth: usize,
    width: usize,
    height: usize,
    invert: bool,
}

impl LuminanceSource for RGBLuminanceSource {
    const SUPPORTS_CROP: bool = true;

    /// gets a row, returns an empty row if we are out of bounds.
    fn get_row(&self, y: usize) -> Option<Cow<'_, [u8]>> {
        if y >= self.get_height() {
            return None;
        }
        let width = self.get_width();

        let offset = (y) * self.dataWidth;

        if self.invert {
            Some(Cow::Owned(self.invert_block_of_bytes(
                self.luminances[offset..offset + width].to_vec(),
            )))
        } else {
            Some(Cow::Borrowed(&self.luminances[offset..offset + width]))
        }
    }

    fn get_column(&self, x: usize) -> Cow<'_, [u8]> {
        if x >= self.width {
            return Cow::Owned(Vec::new());
        }
        let mut col = Vec::with_capacity(self.height);
        for y in 0..self.height {
            let val = self.luminances[y * self.dataWidth + x];
            col.push(if self.invert { 255 - val } else { val });
        }
        Cow::Owned(col)
    }

    fn get_matrix(&self) -> Cow<'_, [u8]> {
        if self.invert {
            Cow::Owned(self.invert_block_of_bytes(self.luminances.to_vec()))
        } else {
            Cow::Borrowed(&self.luminances)
        }
    }

    fn get_width(&self) -> usize {
        self.width
    }

    fn get_height(&self) -> usize {
        self.height
    }

    fn crop(&self, left: usize, top: usize, width: usize, height: usize) -> Result<Self> {
        let right = left.checked_add(width).ok_or_else(|| {
            Exceptions::illegal_argument_with("Crop rectangle does not fit within image data.")
        })?;
        let bottom = top.checked_add(height).ok_or_else(|| {
            Exceptions::illegal_argument_with("Crop rectangle does not fit within image data.")
        })?;
        if right > self.width || bottom > self.height {
            return Err(Exceptions::illegal_argument_with(
                "Crop rectangle does not fit within image data.",
            ));
        }
        let cropped: Box<[u8]> = if self.dataWidth == 0 || width == 0 || height == 0 {
            Box::new([])
        } else {
            self.luminances
                .chunks_exact(self.dataWidth)
                .skip(top)
                .take(height)
                .flat_map(|row| row.iter().skip(left).take(width))
                .copied()
                .collect()
        };
        let mut src = RGBLuminanceSource::new_complex(cropped, width, height, width, height)?;
        src.invert = self.invert;
        Ok(src)
    }

    fn invert(&mut self) {
        self.invert = !self.invert;
    }

    fn get_luma8_point(&self, x: usize, y: usize) -> u8 {
        let row_offset = y * self.dataWidth;
        let val = self.luminances[row_offset + x];
        if self.invert { 255 - val } else { val }
    }
}

impl RGBLuminanceSource {
    /// Creates a source from packed `0xAARRGGBB` pixels in row-major order, one `u32` per pixel.
    /// The alpha channel is ignored. Returns `Exceptions::ILLEGAL_ARGUMENT` if `pixels.len()` is not
    /// `width * height`.
    pub fn new_with_width_height_pixels(
        width: usize,
        height: usize,
        pixels: &[u32],
    ) -> Result<Self> {
        let dataWidth = width;

        // In order to measure pure decoding speed, we convert the entire image to a greyscale array
        // up front, which is the same as the Y channel of the YUVLuminanceSource in the real app.
        //
        // Total number of pixels suffices, can ignore shape
        let size = width
            .checked_mul(height)
            .ok_or_else(|| Exceptions::illegal_argument_with("Dimensions overflow buffer size."))?;

        if size != pixels.len() {
            return Err(Exceptions::illegal_argument_with(
                "Dimensions do not match the data length.",
            ));
        }

        let mut luminances: Vec<u8> = vec![0; size];
        for offset in 0..size {
            let pixel = pixels[offset];
            let r = (pixel >> 16) & 0xff; // red
            let g2 = (pixel >> 7) & 0x1fe; // 2 * green
            let b = pixel & 0xff; // blue
            // Calculate green-favouring average cheaply
            luminances[offset] = ((r + g2 + b) / 4) as u8;
        }
        Ok(Self {
            luminances: luminances.into_boxed_slice(),
            dataWidth,
            width,
            height,
            invert: false,
        })
    }

    fn new_complex(
        pixels: Box<[u8]>,
        data_width: usize,
        data_height: usize,
        width: usize,
        height: usize,
    ) -> Result<Self> {
        if width > data_width || height > data_height {
            return Err(Exceptions::illegal_argument_with(
                "Crop rectangle does not fit within image data.",
            ));
        }
        Ok(Self {
            luminances: pixels,
            dataWidth: data_width,
            width,
            height,
            invert: false,
        })
    }
}
