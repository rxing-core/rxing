/*
 * Copyright 2010 ZXing authors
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
    Point,
    common::{
        BitMatrix, DefaultGridSampler, GridSampler, Quadrilateral, Result,
        detector::WhiteRectangleDetector,
        reedsolomon::{self, ReedSolomonDecoder},
    },
    exceptions::Exceptions,
    point,
};

use crate::aztec::{aztec_detector_result::AztecDetectorRXingResult, decoder};

use super::zxing_cpp_detector;

const EXPECTED_CORNER_BITS: [u32; 4] = [
    0xee0, // 07340  XXX .XX X.. ...
    0x1dc, // 00734  ... XXX .XX X..
    0x83b, // 04073  X.. ... XXX .XX
    0x707, // 03407 .XX X.. ... XXX
];

/// Encapsulates logic that can detect an Aztec Code in an image, even if the Aztec Code
/// is rotated or skewed, or partially obscured.
///
/// Authors: David Olivier, Frank Yellin
pub struct Detector<'a> {
    image: &'a BitMatrix,

    compact: bool,
    nb_layers: u32,
    nb_data_blocks: u32,
    nb_center_layers: u32,
    shift: u32,
    reader_init: bool,
}

impl<'a> Detector<'_> {
    pub fn new(image: &'a BitMatrix) -> Detector<'a> {
        Detector {
            image,
            compact: false,
            nb_layers: 0,
            nb_data_blocks: 0,
            nb_center_layers: 0,
            shift: 0,
            reader_init: false,
        }
    }

    pub fn detect_false(&mut self) -> Result<AztecDetectorRXingResult> {
        self.detect(false)
    }

    /// Detects an Aztec Code in an image.
    ///
    /// # Arguments
    ///
    /// - `isMirror`: if true, image is a mirror-image of original
    ///
    /// Returns `AztecDetectorRXingResult` encapsulating results of detecting an Aztec Code.
    ///
    /// # Errors
    ///
    /// - `Exceptions::NOT_FOUND` if no Aztec Code can be found
    pub fn detect(&mut self, is_mirror: bool) -> Result<AztecDetectorRXingResult> {
        // 1. Get the center of the aztec matrix
        let p_center = self.get_matrix_center();

        // 2. Get the center points of the four diagonal points just outside the bull's eye,
        //  [topRight, bottomRight, bottomLeft, topLeft], and
        // 3. get the size of the matrix and other parameters from the bull's eye.
        //
        // Try the zxing-cpp-derived concentric-pattern locator first (tolerant of the kind of
        // single-ring imperfections that make the classic diagonal-walk search below fail on
        // otherwise-valid symbols). A match from that locator isn't necessarily correct (it
        // could, e.g., mistake a full symbol's bullseye for a compact one, or land close enough
        // to pass the mode message's own small Reed-Solomon check by chance without actually
        // being right), so it's only trusted if the *data* it leads to actually decodes;
        // otherwise this falls back to the classic algorithm, so nothing that currently detects
        // can regress.
        if let Some(m) = zxing_cpp_detector::locate_bullseye(self.image, p_center)
            && let Some(result) = self.try_bullseye_corners(m.corners.0, m.compact, is_mirror)
        {
            return Ok(result);
        }

        // Scan the whole image for bullseye candidates and fit each one's actual (rotated /
        // perspective-distorted) ring corners, like zxing-cpp's AZDetector does. Again, only
        // trusted if the data decodes.
        for candidate in zxing_cpp_detector::find_bullseye_candidates(self.image) {
            for (compact, corners) in
                zxing_cpp_detector::fitted_bullseye_corners(self.image, &candidate)
            {
                if let Some(result) = self.try_bullseye_corners(corners, compact, is_mirror) {
                    return Ok(result);
                }
            }
        }

        let mut bulls_eye_corners = self.get_bulls_eye_corners(p_center)?;
        if is_mirror {
            bulls_eye_corners.swap(0, 2);
        }
        self.extractParameters(&bulls_eye_corners)?;
        self.build_result(&bulls_eye_corners)
    }

    /// Tries the given bull's eye corners ([topRight, bottomRight, bottomLeft, topLeft], the
    /// module centers just outside the bull's eye) and returns the detector result only if the
    /// symbol it leads to actually decodes.
    fn try_bullseye_corners(
        &mut self,
        mut corners: [Point; 4],
        compact: bool,
        is_mirror: bool,
    ) -> Option<AztecDetectorRXingResult> {
        self.compact = compact;
        self.nb_center_layers = if compact { 5 } else { 7 };
        if is_mirror {
            corners.swap(0, 2);
        }
        self.extractParameters(&corners).ok()?;
        let result = self.build_result(&corners).ok()?;
        decoder::decode(&result).ok()?;
        Some(result)
    }

    /// Samples the grid (step 4) and gets the corners of the matrix (step 5), given
    /// already-validated bull's eye corners (`self.shift`/`self.compact`/`self.nb_layers`/
    /// `self.nb_data_blocks` must already be set, i.e. `extractParameters` must have already
    /// succeeded).
    fn build_result(&self, bulls_eye_corners: &[Point; 4]) -> Result<AztecDetectorRXingResult> {
        let src_quad = Quadrilateral::new(
            bulls_eye_corners[self.shift as usize % 4],
            bulls_eye_corners[(self.shift as usize + 1) % 4],
            bulls_eye_corners[(self.shift as usize + 2) % 4],
            bulls_eye_corners[(self.shift as usize + 3) % 4],
        );

        let bits = self.sample_grid(self.image, src_quad)?;
        let corners = self.get_matrix_corner_points(bulls_eye_corners);

        Ok(AztecDetectorRXingResult::new(
            bits,
            corners,
            self.compact,
            self.nb_data_blocks,
            self.nb_layers,
            self.reader_init,
        ))
    }

    /// Extracts the number of data layers and data blocks from the layer around the bull's eye.
    ///
    /// # Arguments
    ///
    /// - `bullsEyeCorners`: the array of bull's eye corners
    ///
    /// # Errors
    ///
    /// - `Exceptions::NOT_FOUND` in case of too many errors or invalid parameters
    fn extractParameters(&mut self, bulls_eye_corners: &[Point]) -> Result<()> {
        if !self.is_valid(bulls_eye_corners[0])
            || !self.is_valid(bulls_eye_corners[1])
            || !self.is_valid(bulls_eye_corners[2])
            || !self.is_valid(bulls_eye_corners[3])
        {
            return Err(Exceptions::not_found_with("no valid points"));
        }
        let length = 2 * self.nb_center_layers;
        // Get the bits around the bull's eye
        let sides = [
            self.sample_line(bulls_eye_corners[0], bulls_eye_corners[1], length), // Right side
            self.sample_line(bulls_eye_corners[1], bulls_eye_corners[2], length), // Bottom
            self.sample_line(bulls_eye_corners[2], bulls_eye_corners[3], length), // Left side
            self.sample_line(bulls_eye_corners[3], bulls_eye_corners[0], length), // Top
        ];

        // bullsEyeCorners[shift] is the corner of the bulls'eye that has three
        // orientation marks.
        // sides[shift] is the row/column that goes from the corner with three
        // orientation marks to the corner with two.
        self.shift = Self::get_rotation(&sides, length)?;

        // Flatten the parameter bits into a single 28- or 40-bit long
        let mut parameter_data: u64 = 0;
        for i in 0..4 {
            // for (int i = 0; i < 4; i++) {
            let side = sides[(self.shift + i) as usize % 4];
            if self.compact {
                // Each side of the form ..XXXXXXX. where Xs are parameter data
                parameter_data <<= 7;
                parameter_data += (side as u64 >> 1) & 0x7F;
            } else {
                // Each side of the form ..XXXXX.XXXXX. where Xs are parameter data
                parameter_data <<= 10;
                parameter_data += ((side as u64 >> 2) & (0x1f << 5)) + ((side as u64 >> 1) & 0x1F);
            }
        }

        // Corrects parameter data using RS.  Returns just the data portion
        // without the error correction.
        let mut corrected_data = Self::get_corrected_parameter_data(parameter_data, self.compact)?;

        // Reader initialization symbols set the top bit of the data-block field. A real
        // data-block count can never reach that bit for these sizes (a 1-layer compact
        // symbol holds at most 17 codewords; a full symbol of <= 22 layers far fewer than
        // 1024), so clear it rather than reading it as part of the count.
        if self.compact {
            // 8 bits:  2 bits layers and 6 bits data blocks
            self.nb_layers = (corrected_data >> 6) + 1;
            // Assign (not just set) the flag: the same Detector runs several attempts.
            self.reader_init = self.nb_layers == 1 && corrected_data & 0x20 != 0;
            if self.reader_init {
                corrected_data &= !0x20;
            }
            self.nb_data_blocks = (corrected_data & 0x3F) + 1;
        } else {
            // 16 bits:  5 bits layers and 11 bits data blocks
            self.nb_layers = (corrected_data >> 11) + 1;
            self.reader_init = self.nb_layers <= 22 && corrected_data & 0x400 != 0;
            if self.reader_init {
                corrected_data &= !0x400;
            }
            self.nb_data_blocks = (corrected_data & 0x7FF) + 1;
        }

        Ok(())
    }

    fn get_rotation(sides: &[u32], length: u32) -> Result<u32> {
        // In a normal pattern, we expect to See
        //   **    .*             D       A
        //   *      *
        //
        //   .      *
        //   ..    ..             C       B
        //
        // Grab the 3 bits from each of the sides the form the locator pattern and concatenate
        // into a 12-bit integer.  Start with the bit at A
        let mut corner_bits = 0;
        for side in sides {
            // for (int side : sides) {
            // XX......X where X's are orientation marks
            let t = ((side >> (length - 2)) << 1) + (side & 1);
            corner_bits = (corner_bits << 3) + t;
        }
        // Mov the bottom bit to the top, so that the three bits of the locator pattern at A are
        // together.  cornerBits is now:
        //  3 orientation bits at A || 3 orientation bits at B || ... || 3 orientation bits at D
        corner_bits = ((corner_bits & 1) << 11) + (corner_bits >> 1);
        // The result shift indicates which element of BullsEyeCorners[] goes into the top-left
        // corner. Since the four rotation values have a Hamming distance of 8, we
        // can easily tolerate two errors.
        for shift in 0..4 {
            // for (int shift = 0; shift < 4; shift++) {
            if (corner_bits ^ EXPECTED_CORNER_BITS[shift as usize]).count_ones() <= 2 {
                // if (Integer.bitCount(cornerBits ^ EXPECTED_CORNER_BITS[shift]) <= 2) {
                return Ok(shift);
            }
        }
        Err(Exceptions::not_found_with("rotation failure"))
    }

    /// Corrects the parameter bits using Reed-Solomon algorithm.
    ///
    /// # Arguments
    ///
    /// - `parameterData`: parameter bits
    /// - `compact`: true if this is a compact Aztec code
    ///
    /// # Errors
    ///
    /// - `Exceptions::NOT_FOUND` if the array contains too many errors
    fn get_corrected_parameter_data(parameterData: u64, compact: bool) -> Result<u32> {
        if compact {
            Self::decode_parameter_words::<7, 2>(parameterData)
        } else {
            Self::decode_parameter_words::<10, 4>(parameterData)
        }
    }

    fn decode_parameter_words<const NUM_CW: usize, const NUM_DATA: usize>(
        mut parameter_data: u64,
    ) -> Result<u32> {
        const {
            assert!(NUM_CW > NUM_DATA, "Aztec parameter words must include EC");
        }
        let mut parameter_words = [0i32; NUM_CW];
        for slot in parameter_words.iter_mut().rev() {
            *slot = (parameter_data & 0xF) as i32;
            parameter_data >>= 4;
        }
        let field = reedsolomon::PredefinedGenericGF::AztecParam.into();
        let rs_decoder = ReedSolomonDecoder::new(field);
        rs_decoder.decode(&mut parameter_words, (NUM_CW - NUM_DATA) as i32)?;
        // Toss the error correction. Just return the data as an integer
        let mut result: u32 = 0;
        for &word in &parameter_words[..NUM_DATA] {
            result = (result << 4) + word as u32;
        }
        Ok(result)
    }

    /// Finds the corners of a bull-eye centered on the passed point.
    /// This returns the centers of the diagonal points just outside the bull's eye
    /// Returns \[topRight, bottomRight, bottomLeft, topLeft\]
    ///
    /// # Arguments
    ///
    /// - `pCenter`: Center point
    ///
    /// Returns the corners of the bull-eye.
    ///
    /// # Errors
    ///
    /// - `Exceptions::NOT_FOUND` If no valid bull-eye can be found
    fn get_bulls_eye_corners(&mut self, pCenter: Point) -> Result<[Point; 4]> {
        let mut pina = pCenter;
        let mut pinb = pCenter;
        let mut pinc = pCenter;
        let mut pind = pCenter;

        let mut color = true;

        self.nb_center_layers = 1;

        while self.nb_center_layers < 9 {
            // for nbCenterLayers in 1..9 {
            // for (nbCenterLayers = 1; nbCenterLayers < 9; nbCenterLayers++) {
            let pouta = self.get_first_different(pina, color, 1, -1);
            let poutb = self.get_first_different(pinb, color, 1, 1);
            let poutc = self.get_first_different(pinc, color, -1, 1);
            let poutd = self.get_first_different(pind, color, -1, -1);

            //d      a
            //
            //c      b

            if self.nb_center_layers > 2 {
                let q: f32 = Point::distance(poutd, pouta) * self.nb_center_layers as f32
                    / (Point::distance(pind, pina) * (self.nb_center_layers + 2) as f32);

                // let q: f32 = Self::distance(
                //     &poutd.to_rxing_result_point(),
                //     &pouta.to_rxing_result_point(),
                // ) * nbCenterLayers as f32
                //     / (Self::distance(
                //         &pind.to_rxing_result_point(),
                //         &pina.to_rxing_result_point(),
                //     ) * (nbCenterLayers + 2) as f32);
                if !(0.75..=1.25).contains(&q)
                    || !self.is_white_or_black_rectangle(&pouta, &poutb, &poutc, &poutd)
                {
                    break;
                }
            }

            pina = pouta;
            pinb = poutb;
            pinc = poutc;
            pind = poutd;

            color = !color;

            self.nb_center_layers += 1;
        }

        if self.nb_center_layers != 5 && self.nb_center_layers != 7 {
            return Err(Exceptions::NOT_FOUND);
        }

        self.compact = self.nb_center_layers == 5;

        // Expand the square by .5 pixel in each direction so that we're on the border
        // between the white square and the black square
        let pinax = point(pina.x + 0.5, pina.y - 0.5);
        let pinbx = point(pinb.x + 0.5, pinb.y + 0.5);
        let pincx = point(pinc.x - 0.5, pinc.y + 0.5);
        let pindx = point(pind.x - 0.5, pind.y - 0.5);

        // Expand the square so that its corners are the centers of the points
        // just outside the bull's eye.
        Ok(Self::expand_square(
            &[pinax, pinbx, pincx, pindx],
            2 * self.nb_center_layers - 3,
            2 * self.nb_center_layers,
        ))
    }

    /// Finds a candidate center point of an Aztec code from an image
    ///
    /// Returns the center point.
    fn get_matrix_center(&self) -> Point {
        let mut point_a = Point::default();
        let mut point_b = Point::default();
        let mut point_c = Point::default();
        let mut point_d = Point::default();

        let mut fnd = false;

        //Get a white rectangle that can be the border of the matrix in center bull's eye or
        if let Ok(wrd) = WhiteRectangleDetector::new_from_image(self.image)
            && let Ok(cornerPoints) = wrd.detect()
        {
            point_a = cornerPoints[0];
            point_b = cornerPoints[1];
            point_c = cornerPoints[2];
            point_d = cornerPoints[3];
            fnd = true;
        }

        // This exception can be in case the initial rectangle is white
        // In that case, surely in the bull's eye, we try to expand the rectangle.
        if !fnd {
            let cx: i32 = (self.image.getWidth() / 2) as i32;
            let cy: i32 = (self.image.getHeight() / 2) as i32;
            point_a = self.get_first_different(Point::from((cx + 7, cy - 7)), false, 1, -1);
            point_b = self.get_first_different(Point::from((cx + 7, cy + 7)), false, 1, 1);
            point_c = self.get_first_different(Point::from((cx - 7, cy + 7)), false, -1, 1);
            point_d = self.get_first_different(Point::from((cx - 7, cy - 7)), false, -1, -1);
        }
        // try {

        //   let cornerPoints =  WhiteRectangleDetector::new(image).detect();
        //   pointA = cornerPoints[0];
        //   pointB = cornerPoints[1];
        //   pointC = cornerPoints[2];
        //   pointD = cornerPoints[3];

        // } catch (NotFoundException e) {

        //   // This exception can be in case the initial rectangle is white
        //   // In that case, surely in the bull's eye, we try to expand the rectangle.
        //   int cx = image.getWidth() / 2;
        //   int cy = image.getHeight() / 2;
        //   pointA = getFirstDifferent(new Point(cx + 7, cy - 7), false, 1, -1).toPoint();
        //   pointB = getFirstDifferent(new Point(cx + 7, cy + 7), false, 1, 1).toPoint();
        //   pointC = getFirstDifferent(new Point(cx - 7, cy + 7), false, -1, 1).toPoint();
        //   pointD = getFirstDifferent(new Point(cx - 7, cy - 7), false, -1, -1).toPoint();

        // }

        //Compute the center of the rectangle
        let mut cx = ((point_a.x + point_d.x + point_b.x + point_c.x) / 4.0).round() as i32;
        let mut cy = ((point_a.y + point_d.y + point_b.y + point_c.y) / 4.0).round() as i32;

        // Redetermine the white rectangle starting from previously computed center.
        // This will ensure that we end up with a white rectangle in center bull's eye
        // in order to compute a more accurate center.
        let mut fnd = false;
        if let Ok(wrd) = WhiteRectangleDetector::new(self.image, 15, cx, cy)
            && let Ok(cornerPoints) = wrd.detect()
        {
            point_a = cornerPoints[0];
            point_b = cornerPoints[1];
            point_c = cornerPoints[2];
            point_d = cornerPoints[3];
            fnd = true;
        }
        // This exception can be in case the initial rectangle is white
        // In that case we try to expand the rectangle.
        if !fnd {
            point_a = self.get_first_different(Point::from((cx + 7, cy - 7)), false, 1, -1);
            point_b = self.get_first_different(Point::from((cx + 7, cy + 7)), false, 1, 1);
            point_c = self.get_first_different(Point::from((cx - 7, cy + 7)), false, -1, 1);
            point_d = self.get_first_different(Point::from((cx - 7, cy - 7)), false, -1, -1);
        }
        // try {
        //   Point[] cornerPoints = new WhiteRectangleDetector(image, 15, cx, cy).detect();
        //   pointA = cornerPoints[0];
        //   pointB = cornerPoints[1];
        //   pointC = cornerPoints[2];
        //   pointD = cornerPoints[3];
        // } catch (NotFoundException e) {
        //   // This exception can be in case the initial rectangle is white
        //   // In that case we try to expand the rectangle.
        //   pointA = getFirstDifferent(new Point(cx + 7, cy - 7), false, 1, -1).toPoint();
        //   pointB = getFirstDifferent(new Point(cx + 7, cy + 7), false, 1, 1).toPoint();
        //   pointC = getFirstDifferent(new Point(cx - 7, cy + 7), false, -1, 1).toPoint();
        //   pointD = getFirstDifferent(new Point(cx - 7, cy - 7), false, -1, -1).toPoint();
        // }

        // Recompute the center of the rectangle
        cx = ((point_a.x + point_d.x + point_b.x + point_c.x) / 4.0).round() as i32;
        cy = ((point_a.y + point_d.y + point_b.y + point_c.y) / 4.0).round() as i32;

        Point::from((cx, cy))
    }

    /// Gets the Aztec code corners from the bull's eye corners and the parameters.
    ///
    /// # Arguments
    ///
    /// - `bullsEyeCorners`: the array of bull's eye corners
    ///
    /// Returns the array of aztec code corners.
    fn get_matrix_corner_points(&self, bulls_eye_corners: &[Point]) -> [Point; 4] {
        Self::expand_square(
            bulls_eye_corners,
            2 * self.nb_center_layers,
            self.get_dimension(),
        )
    }

    /// Creates a BitMatrix by sampling the provided image.
    /// topLeft, topRight, bottomRight, and bottomLeft are the centers of the squares on the
    /// diagonal just outside the bull's eye.
    fn sample_grid(&self, image: &BitMatrix, quad: Quadrilateral) -> Result<BitMatrix> {
        let sampler = DefaultGridSampler;
        let dimension = self.get_dimension();

        let low = dimension as f32 / 2.0 - self.nb_center_layers as f32;
        let high = dimension as f32 / 2.0 + self.nb_center_layers as f32;

        let dst = Quadrilateral::new(
            point(low, low),
            point(high, low),
            point(high, high),
            point(low, high),
        );

        let (res, _) = sampler.sample_grid_detailed(image, dimension, dimension, dst, quad)?;

        Ok(res)
    }

    /// Samples a line.
    ///
    /// # Arguments
    ///
    /// - `p1`: start point (inclusive)
    /// - `p2`: end point (exclusive)
    /// - `size`: number of bits
    ///
    /// Returns the array of bits as an int (first bit is high-order bit of result).
    fn sample_line(&self, p1: Point, p2: Point, size: u32) -> u32 {
        let mut result = 0;

        let d = Point::distance(p1, p2);
        if d <= 0.0 || !d.is_finite() || size == 0 {
            return 0;
        }
        let module_size = d / size as f32;
        let px = p1.x;
        let py = p1.y;
        let dx = module_size * (p2.x - p1.x) / d;
        let dy = module_size * (p2.y - p1.y) / d;
        for i in 0..size {
            if self.image.get_point(Point::new(
                (px + i as f32 * dx).round(),
                (py + i as f32 * dy).round(),
            )) {
                result |= 1 << (size - i - 1);
            }
        }
        result
    }

    /// Returns true if the border of the rectangle passed in parameter is compound of white points
    /// only or black points only.
    fn is_white_or_black_rectangle(&self, p1: &Point, p2: &Point, p3: &Point, p4: &Point) -> bool {
        let corr = 3.0;
        let max_x = (self.image.getWidth() as f32 - 1.0).max(0.0);
        let max_y = (self.image.getHeight() as f32 - 1.0).max(0.0);

        let p1 = Point::new(
            (p1.x - corr).clamp(0.0, max_x),
            (p1.y + corr).clamp(0.0, max_y),
        );
        let p2 = Point::new(
            (p2.x - corr).clamp(0.0, max_x),
            (p2.y - corr).clamp(0.0, max_y),
        );
        let p3 = Point::new(
            (p3.x + corr).clamp(0.0, max_x),
            (p3.y - corr).clamp(0.0, max_y),
        );
        let p4 = Point::new(
            (p4.x + corr).clamp(0.0, max_x),
            (p4.y + corr).clamp(0.0, max_y),
        );

        let c_init = self.get_color(p4, p1);

        if c_init == 0 {
            return false;
        }

        let c = self.get_color(p1, p2);

        if c != c_init {
            return false;
        }

        let c = self.get_color(p2, p3);

        if c != c_init {
            return false;
        }

        let c = self.get_color(p3, p4);

        c == c_init
    }

    /// Gets the color of a segment
    ///
    /// Returns 1 if segment more than 90% black, -1 if segment is more than 90% white, 0 else.
    fn get_color(&self, p1: Point, p2: Point) -> i32 {
        let d = Point::distance(p1, p2);
        if d == 0.0 {
            return 0;
        }
        let dx = (p2.x - p1.x) / d;
        let dy = (p2.y - p1.y) / d;
        let mut error = 0;

        let mut px = p1.x;
        let mut py = p1.y;

        let color_model = self.image.get(p1.x as u32, p1.y as u32);

        let i_max = d.floor() as u32; //(int) Math.floor(d);
        for _i in 0..i_max {
            // for (int i = 0; i < iMax; i++) {

            if self.image.get(px.round() as u32, py.round() as u32) != color_model {
                error += 1;
            }
            px += dx;
            py += dy;
        }

        let err_ratio = error as f32 / d;

        if err_ratio > 0.1 && err_ratio < 0.9 {
            return 0;
        }

        if (err_ratio <= 0.1) == color_model {
            1
        } else {
            -1
        }
    }

    /// Gets the coordinate of the first point with a different color in the given direction
    fn get_first_different(&self, init: Point, color: bool, dx: i32, dy: i32) -> Point {
        let mut point = init + Point::from((dx, dy));

        while self.is_valid_points(point) && self.image.get(point.x as u32, point.y as u32) == color
        {
            point += Point::from((dx, dy));
        }

        point -= Point::from((dx, dy));

        while self.is_valid_points(point) && self.image.get(point.x as u32, point.y as u32) == color
        {
            point.x += dx as f32;
        }
        point.x -= dx as f32;

        while self.is_valid_points(point) && self.image.get(point.x as u32, point.y as u32) == color
        {
            point.y += dy as f32;
        }
        point.y -= dy as f32;

        point
    }

    /// Expand the square represented by the corner points by pushing out equally in all directions
    ///
    /// # Arguments
    ///
    /// - `cornerPoints`: the corners of the square, which has the bull's eye at its center
    /// - `oldSide`: the original length of the side of the square in the target bit matrix
    /// - `newSide`: the new length of the size of the square in the target bit matrix
    ///
    /// Returns the corners of the expanded square.
    fn expand_square(corner_points: &[Point], old_side: u32, new_side: u32) -> [Point; 4] {
        let ratio = new_side as f32 / (2.0 * old_side as f32);

        let d = corner_points[0] - corner_points[2];
        let middle = corner_points[0].middle(corner_points[2]);
        let result0 = middle + ratio * d;
        let result2 = middle - ratio * d;

        let d = corner_points[1] - corner_points[3];
        let middle = corner_points[1].middle(corner_points[3]);
        let result1 = middle + ratio * d;
        let result3 = middle - ratio * d;

        [result0, result1, result2, result3]
    }

    fn is_valid_points(&self, p: Point) -> bool {
        p.x >= 0.0
            && p.x < self.image.getWidth() as f32
            && p.y >= 0.0
            && p.y < self.image.getHeight() as f32
    }

    fn is_valid(&self, point: Point) -> bool {
        self.is_valid_points(point.round())
    }

    fn get_dimension(&self) -> u32 {
        if self.compact {
            4 * self.nb_layers + 11
        } else {
            4 * self.nb_layers + 2 * ((2 * self.nb_layers + 6) / 15) + 15
        }
    }
}

#[cfg(test)]
mod parameter_tests {
    use super::*;
    use crate::common::reedsolomon::ReedSolomonEncoder;

    /// Packs `data` nibbles plus Reed-Solomon check nibbles (GF(16)) into the parameter bits the
    /// detector reads, most significant nibble first.
    fn parameter_bits(data: &[i32], total: usize) -> u64 {
        let mut words = data.to_vec();
        words.resize(total, 0);
        ReedSolomonEncoder::new(reedsolomon::PredefinedGenericGF::AztecParam.into())
            .unwrap()
            .encode(&mut words, total - data.len())
            .unwrap();
        words.iter().fold(0u64, |acc, &w| (acc << 4) | w as u64)
    }

    #[test]
    fn compact_parameters_decode_and_correct() {
        for data in [[0, 0], [0x3, 0xA], [0xF, 0xF]] {
            let bits = parameter_bits(&data, 7);
            let expected = ((data[0] << 4) | data[1]) as u32;
            assert_eq!(
                Detector::get_corrected_parameter_data(bits, true),
                Ok(expected)
            );
            // Five check words correct two errored nibbles.
            let corrupted = bits ^ (0x5 << 4) ^ (0xC << 24);
            assert_eq!(
                Detector::get_corrected_parameter_data(corrupted, true),
                Ok(expected)
            );
        }
    }

    #[test]
    fn full_parameters_decode_and_correct() {
        for data in [[0, 0, 0, 0], [0x1, 0x2, 0x3, 0x4], [0xF, 0xE, 0xD, 0xC]] {
            let bits = parameter_bits(&data, 10);
            let expected = data.iter().fold(0u32, |acc, &d| (acc << 4) | d as u32);
            assert_eq!(
                Detector::get_corrected_parameter_data(bits, false),
                Ok(expected)
            );
            // Six check words correct three errored nibbles, including data nibbles.
            let corrupted = bits ^ (0x9 << 36) ^ (0x1 << 28) ^ (0x7 << 8);
            assert_eq!(
                Detector::get_corrected_parameter_data(corrupted, false),
                Ok(expected)
            );
        }
    }

    #[test]
    fn too_many_errors_fail() {
        let bits = parameter_bits(&[0x1, 0x2], 7);
        let corrupted = bits ^ 0x0FFF_FFFF;
        assert!(Detector::get_corrected_parameter_data(corrupted, true).is_err());
    }
}
