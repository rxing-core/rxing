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

//package com.google.zxing;

use crate::Point;

/// A point of interest in an image, such as a finder pattern or a corner, that can be reported in
/// a result.
pub trait ResultPoint {
    /// The horizontal coordinate, in pixels.
    fn get_x(&self) -> f32;
    /// The vertical coordinate, in pixels.
    fn get_y(&self) -> f32;
    /// Converts to the plain [`Point`] stored in results.
    fn to_rxing_result_point(&self) -> Point;
}
