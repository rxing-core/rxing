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

use super::BarcodeRow;

/// Holds all of the information for a barcode in a format where it can be easily accessible
///
/// Author: Jacob Haynes
pub struct BarcodeMatrix {
    matrix: Vec<BarcodeRow>,
    currentRow: isize,
    height: usize,
}
impl BarcodeMatrix {
    /// # Arguments
    ///
    /// - `height`: the height of the matrix (Rows)
    /// - `width`: the width of the matrix (Cols)
    /// - `compact`: if true, enables compaction
    pub fn new(height: usize, width: usize, compact: bool) -> Self {
        //Initializes the array to the correct width
        let mut matrix = Vec::with_capacity(height);

        for _i in 0..height {
            if !compact {
                matrix.push(BarcodeRow::new((width + 4) * 17 + 1));
            } else {
                matrix.push(BarcodeRow::new((width + 2) * 17 + 1));
            }
        }
        Self {
            matrix,
            currentRow: -1,
            height,
        }
    }

    pub fn set(&mut self, x: usize, y: usize, value: u8) {
        self.matrix[y].set(x, value);
    }

    pub fn startRow(&mut self) {
        self.currentRow += 1;
    }

    pub fn getCurrentRow(&self) -> &BarcodeRow {
        &self.matrix[self.currentRow as usize]
    }

    pub fn getCurrentRowMut(&mut self) -> &mut BarcodeRow {
        &mut self.matrix[self.currentRow as usize]
    }

    pub fn getMatrix(&self) -> Vec<Vec<u8>> {
        self.getScaledMatrix(1, 1)
    }

    pub fn getScaledMatrix(&self, xScale: usize, yScale: usize) -> Vec<Vec<u8>> {
        let yMax = self.height * yScale;
        let mut matrixOut = Vec::with_capacity(yMax);
        for i in (0..yMax).rev() {
            matrixOut.push(self.matrix[i / yScale].getScaledRow(xScale));
        }

        matrixOut
    }
}
