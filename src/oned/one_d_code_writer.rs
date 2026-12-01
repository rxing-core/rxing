/*
 * Copyright 2011 ZXing authors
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

use crate::{
    BarcodeFormat, EncodeHints, Exceptions, Writer,
    common::{BitMatrix, Result},
};

/// Encapsulates functionality and implementation that is common to one-dimensional barcodes.
///
/// Author: dsbnatut@gmail.com (Kazuki Nishiura)
pub trait OneDimensionalCodeWriter: Writer {
    // private static final Pattern NUMERIC = Pattern.compile("[0-9]+");

    /// Encode the contents to boolean array expression of one-dimensional barcode.
    /// Start code and end code should be included in result, and side margins should not be
    /// included.
    ///
    /// # Arguments
    ///
    /// - `contents`: barcode contents to encode
    ///
    /// Returns a `boolean[]` of horizontal pixels (false = white, true = black).
    fn encode_oned(&self, contents: &str) -> Result<Vec<bool>>;

    /// Can be overwritten if the encode requires to read the hints map. Otherwise it defaults to
    /// `encode`.
    ///
    /// # Arguments
    ///
    /// - `contents`: barcode contents to encode
    /// - `hints`: encoding hints
    ///
    /// Returns a `boolean[]` of horizontal pixels (false = white, true = black).
    fn encode_oned_with_hints(&self, contents: &str, _hints: &EncodeHints) -> Result<Vec<bool>> {
        self.encode_oned(contents)
    }

    fn getSupportedWriteFormats(&self) -> Option<Vec<BarcodeFormat>> {
        None
    }

    /// Returns a byte array of horizontal pixels (0 = white, 1 = black).
    fn renderRXingResult(
        code: &[bool],
        width: i32,
        height: i32,
        sidesMargin: u32,
    ) -> Result<BitMatrix> {
        let inputWidth = code.len();
        // Add quiet zone on both sides.
        let fullWidth = inputWidth
            .checked_add(sidesMargin as usize)
            .ok_or_else(|| Exceptions::illegal_argument_with("Barcode width overflow"))?;
        if fullWidth == 0 {
            return Err(Exceptions::illegal_argument_with(
                "Barcode width must be greater than 0",
            ));
        }
        let full_width_i32 = i32::try_from(fullWidth)
            .map_err(|_| Exceptions::illegal_argument_with("Barcode width exceeds i32::MAX"))?;
        let outputWidth = width.max(full_width_i32);
        let outputHeight = 1.max(height);

        let multiple = outputWidth as usize / fullWidth;
        let leftPadding = (outputWidth as isize - (inputWidth as isize * multiple as isize)) / 2;

        let mut output = BitMatrix::new(outputWidth as u32, outputHeight as u32)?;

        let mut inputX = 0;
        let mut outputX = leftPadding;

        while inputX < inputWidth {
            if code[inputX] {
                output.setRegion(outputX as u32, 0, multiple as u32, outputHeight as u32)?;
            }

            inputX += 1;
            outputX += multiple as isize;
        }
        Ok(output)
    }

    /// # Arguments
    ///
    /// - `contents`: string to check for numeric characters
    ///
    /// # Errors
    ///
    /// - `Exceptions::ILLEGAL_ARGUMENT` if input contains characters other than digits 0-9.
    fn checkNumeric(contents: &str) -> Result<()> {
        let is_numeric = contents.chars().all(|c| c.is_ascii_digit());
        if !is_numeric {
            Err(Exceptions::illegal_argument_with(
                "Input should only contain digits 0-9",
            ))
        } else {
            Ok(())
        }
    }

    /// # Arguments
    ///
    /// - `target`: encode black/white pattern into this array
    /// - `pos`: position to start encoding at in `target`
    /// - `pattern`: lengths of black/white runs to encode
    /// - `startColor`: starting color - false for white, true for black
    ///
    /// Returns the number of elements added to target.
    fn appendPattern<T: TryInto<usize> + Copy>(
        target: &mut [bool],
        pos: usize,
        pattern: &[T],
        startColor: bool,
    ) -> u32 {
        let mut color = startColor;
        let mut numAdded = 0;
        let mut pos = pos;
        for len in pattern {
            for _j in 0..TryInto::<usize>::try_into(*len).unwrap_or_default() {
                target[pos] = color;
                pos += 1;
            }
            numAdded += TryInto::<usize>::try_into(*len).unwrap_or_default();
            color = !color; // flip color after each segment
        }
        numAdded as u32
    }

    fn getDefaultMargin(&self) -> u32 {
        // CodaBar spec requires a side margin to be more than ten times wider than narrow space.
        // This seems like a decent idea for a default for all formats.
        10
    }
}

/// Encodes a one-dimensional barcode and renders it as a [`BitMatrix`].
///
/// This is the standard [`Writer::encode_with_hints`] behaviour for 1D writers, and what
/// [`impl_oned_writer!`](crate::oned::impl_oned_writer) generates. It checks the arguments,
/// encodes `contents` with [`OneDimensionalCodeWriter::encode_oned_with_hints`], and renders the
/// result with [`OneDimensionalCodeWriter::renderRXingResult`], using the margin from
/// [`EncodeHints::Margin`] or else [`OneDimensionalCodeWriter::getDefaultMargin`].
///
/// # Errors
///
/// Returns `Exceptions::IllegalArgumentException` if `contents` is empty, `width` or `height` is
/// negative, `format` is not one of the writer's supported formats, or the margin hint is not a
/// valid number. Also returns any error from encoding or rendering.
pub fn encode_with_checks<W: OneDimensionalCodeWriter>(
    writer: &W,
    contents: &str,
    format: &BarcodeFormat,
    width: i32,
    height: i32,
    hints: &EncodeHints,
) -> Result<BitMatrix> {
    if contents.is_empty() {
        return Err(Exceptions::illegal_argument_with("Found empty contents"));
    }

    if width < 0 || height < 0 {
        return Err(Exceptions::illegal_argument_with(format!(
            "Negative size is not allowed. Input: {width}x{height}"
        )));
    }

    if let Some(supported_formats) = writer.getSupportedWriteFormats()
        && !supported_formats.contains(format)
    {
        return Err(Exceptions::illegal_argument_with(format!(
            "Can only encode {supported_formats:?}, but got {format:?}"
        )));
    }

    let sides_margin = match &hints.Margin {
        Some(margin) => margin.parse::<u32>().map_err(|_| {
            Exceptions::illegal_argument_with(format!("Invalid margin value: '{margin}'"))
        })?,
        None => writer.getDefaultMargin(),
    };

    let code = writer.encode_oned_with_hints(contents, hints)?;

    W::renderRXingResult(&code, width, height, sides_margin)
}
