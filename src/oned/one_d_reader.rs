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

use crate::{
    Binarizer, BinaryBitmap, DecodeHints, Exceptions, LuminanceSource, RXingResult,
    RXingResultMetadataType, RXingResultMetadataValue, Reader,
    common::{BitArray, Result},
    point,
};

/// Encapsulates functionality and implementation that is common to all families
/// of one-dimensional barcodes.
///
/// Authors: dswitkin@google.com (Daniel Switkin), Sean Owen
pub trait OneDReader: Reader {
    const QUIET_ZONE: usize = 15;
    /// We're going to examine rows from the middle outward, searching alternately above and below
    /// the middle, and farther out each time. rowStep is the number of rows between each successive
    /// attempt above and below the middle. So we'd scan row middle, then middle - rowStep, then
    /// middle + rowStep, then middle - (2 * rowStep), etc. rowStep is bigger as the image is
    /// taller, but is always at least 1. We've somewhat arbitrarily decided that moving up and down
    /// by about 1/16 of the image is pretty good; we try more of the image if "trying harder".
    ///
    /// # Arguments
    ///
    /// - `image`: The image to decode
    /// - `hints`: Any hints that were requested
    ///
    /// Returns the contents of the decoded barcode.
    ///
    /// # Errors
    ///
    /// - `Exceptions::NOT_FOUND`: Any spontaneous errors which occur
    fn _do_decode<B: Binarizer>(
        &mut self,
        image: &mut BinaryBitmap<B>,
        hints: &DecodeHints,
    ) -> Result<RXingResult> {
        let mut hints = hints.clone();
        let width = image.get_width();
        let height = image.get_height();

        let try_harder = hints.TryHarder.unwrap_or(false);

        let try_pure = hints.PureBarcode.unwrap_or(false);

        // Attempt to decode the barcode as "pure". This method may be very inneficient and uses
        // a very poor version of a binarizer.
        // ToDo: Add a better binarizer for pure barcodes
        if try_pure && image.get_height() > 0 {
            let mid_line = image.get_height() / 2;

            let rw = image
                .get_source()
                .get_row(mid_line)
                .ok_or(Exceptions::index_out_of_bounds_with("row out of bounds"))?;

            let decoded = self.decode_pure(mid_line as u32, &rw, &hints);
            if decoded.is_ok() {
                return decoded;
            }
        }

        let row_step = usize::max(1, height >> (if try_harder { 8 } else { 5 }));
        let max_lines = if try_harder {
            height // Look at the whole image, not just the center
        } else {
            15 // 15 rows spaced 1/32 apart is roughly the middle half of the image
        };

        let middle = height / 2;
        for x in 0..max_lines {
            // Scanning from the middle out. Determine which row we're looking at next:
            let row_steps_above_or_below = x.div_ceil(2);
            let is_above = (x & 0x01) == 0; // i.e. is x even?
            let row_number: isize = middle as isize
                + row_step as isize
                    * (if is_above {
                        row_steps_above_or_below as isize
                    } else {
                        -(row_steps_above_or_below as isize)
                    });
            if row_number < 0 || row_number >= height as isize {
                // Oops, if we run off the top or bottom, stop
                break;
            }

            // Estimate black point for this row and load it:
            let mut row = if let Ok(res) = image.get_black_row(row_number as usize) {
                res
            } else {
                continue;
            };

            // While we have the image data in a BitArray, it's fairly cheap to reverse it in place to
            // handle decoding upside down barcodes.
            for attempt in 0..2 {
                // for (int attempt = 0; attempt < 2; attempt++) {
                if attempt == 1 {
                    // trying again?

                    // reverse the row and continue
                    // This means we will only ever draw result points *once* in the life of this method
                    // since we want to avoid drawing the wrong points after flipping the row, and,
                    // don't want to clutter with noise from every single row scan -- just the scans
                    // that start on the center line.
                    row.to_mut().reverse();

                    hints.NeedResultPointCallback = None;
                }
                let Ok(mut result) = self.decode_row(row_number as u32, &row, &hints) else {
                    continue;
                };
                // We found our barcode
                if attempt == 1 {
                    // But it was upside down, so note that
                    result.putMetadata(
                        RXingResultMetadataType::ORIENTATION,
                        RXingResultMetadataValue::Orientation(180),
                    );
                    // And remember to flip the result points horizontally.
                    let points = result.getPointsMut();
                    if !points.is_empty() && points.len() >= 2 {
                        points[0] = point(width as f32 - points[0].x - 1.0, points[0].y);
                        points[1] = point(width as f32 - points[1].x - 1.0, points[1].y);
                    }
                }
                return Ok(result);
            }
        }

        Err(Exceptions::NOT_FOUND)
    }

    /// Attempts to decode a one-dimensional barcode format given a single row of
    /// an image.
    ///
    /// # Arguments
    ///
    /// - `rowNumber`: row number from top of the row
    /// - `row`: the black/white pixel data of the row
    /// - `hints`: decode hints
    ///
    /// Returns `RXingResult` containing encoded string and start/end of barcode.
    ///
    /// # Errors
    ///
    /// - `Exceptions::NOT_FOUND` if no potential barcode is found
    /// - `Exceptions::CHECKSUM` if a potential barcode is found but does not pass its checksum
    /// - `Exceptions::FORMAT` if a potential barcode is found but format is invalid
    fn decode_row(
        &mut self,
        rowNumber: u32,
        row: &BitArray,
        hints: &DecodeHints,
    ) -> Result<RXingResult>;

    fn decode_pure(
        &mut self,
        rowNumber: u32,
        row: &[u8],
        hints: &DecodeHints,
    ) -> Result<RXingResult> {
        if row.is_empty() {
            return Err(Exceptions::NOT_FOUND);
        }

        let new_row = pad_bitarray(row, Self::QUIET_ZONE);

        self.decode_row(rowNumber, &new_row, hints)
    }
}

// Add a buffer on either side of the row to mimic a quiet zone. This may not exist in a "pure barcode"
fn pad_bitarray(bits: &[u8], quiet_zone: usize) -> BitArray {
    const PIXEL_COLOR_SPLIT_POINT: u8 = u8::MAX / 2;

    let mut new_row = BitArray::with_capacity(bits.len() + (quiet_zone * 2));

    let value = bits.first().is_some_and(|&b| b >= PIXEL_COLOR_SPLIT_POINT);

    for _ in 0..quiet_zone {
        new_row.appendBit(value);
    }

    for bit in bits {
        new_row.appendBit(bit < &PIXEL_COLOR_SPLIT_POINT)
    }

    for _ in 0..quiet_zone {
        new_row.appendBit(value);
    }

    new_row
}

pub(crate) use crate::common::pattern_match_variance_with_totals;
pub use crate::common::{
    pattern_match_variance, pattern_match_variance_fixed, pattern_match_variance_with_total,
};

/// Finds the index of the lowest-variance matching pattern for `counters` among `candidates`,
/// given as `(pattern, pattern_total)` pairs (see [`PatternTable::iter`](crate::common::PatternTable::iter)). The `counters` sum is
/// computed once and pattern totals are taken as given, so nothing is summed inside the loop.
///
/// When `REQUIRE_UNAMBIGUOUS` is `true`, a tie for the lowest variance rejects the match (ITF);
/// when `false`, the first lowest-variance match wins (UPC/EAN, Code 128).
///
/// The returned index is the position within `candidates`.
#[inline]
pub(crate) fn best_pattern_match<'a, const N: usize, const REQUIRE_UNAMBIGUOUS: bool>(
    counters: &[u32; N],
    candidates: impl IntoIterator<Item = (&'a [u32; N], u32)>,
    max_avg_variance: f32,
    max_individual_variance: f32,
) -> Option<usize> {
    let total: u32 = counters.iter().sum();
    let mut best_variance = max_avg_variance;
    let mut best_match = None;
    for (i, (pattern, pattern_total)) in candidates.into_iter().enumerate() {
        let variance = pattern_match_variance_with_totals(
            counters,
            total,
            pattern,
            pattern_total,
            max_individual_variance,
        );
        if variance < best_variance {
            best_variance = variance;
            best_match = Some(i);
        } else if REQUIRE_UNAMBIGUOUS && variance == best_variance {
            best_match = None;
        }
    }
    best_match
}

/// Records the size of successive runs of white and black pixels in a row, starting at a given
/// point. The values are recorded in the given array, and the number of runs recorded is equal to
/// the size of the array. If the row starts on a white pixel at the given start point, then the
/// first count recorded is the run of white pixels starting from that point; likewise it is the
/// count of a run of black pixels if the row begin on a black pixels at that point.
///
/// # Arguments
///
/// - `row`: row to count from
/// - `start`: offset into row to start at
/// - `counters`: array into which to record counts
///
/// # Errors
///
/// - `Exceptions::NOT_FOUND` if counters cannot be filled entirely from row before running out
///   of pixels
pub fn record_pattern<const N: usize>(
    row: &BitArray,
    start: usize,
    counters: &mut [u32; N],
) -> Result<()> {
    const {
        assert!(N > 0, "record_pattern requires N >= 1");
    }
    let num_counters = N;
    counters.fill(0);

    let end = row.get_size();
    if start >= end {
        return Err(Exceptions::NOT_FOUND);
    }

    let mut is_white = !row.get(start);
    let mut counter_position = 0;
    let mut i = start;
    while i < end {
        if row.get(i) != is_white {
            counters[counter_position] += 1;
        } else {
            counter_position += 1;
            if counter_position == num_counters {
                break;
            } else {
                counters[counter_position] = 1;
                is_white = !is_white;
            }
        }
        i += 1;
    }
    // If we read fully the last section of pixels and filled up our counters -- or filled
    // the last counter but ran off the side of the image, OK. Otherwise, a problem.
    if !(counter_position == num_counters || (counter_position == num_counters - 1 && i == end)) {
        return Err(Exceptions::NOT_FOUND);
    }
    Ok(())
}

pub fn record_pattern_in_reverse<const N: usize>(
    row: &BitArray,
    start: usize,
    counters: &mut [u32; N],
) -> Result<()> {
    const {
        assert!(N > 0, "record_pattern_in_reverse requires N >= 1");
    }
    if start >= row.get_size() {
        return Err(Exceptions::NOT_FOUND);
    }
    let mut start = start;
    // This could be more efficient I guess
    let mut num_transitions_left = N as isize;
    let mut last = row.get(start);
    while start > 0 && num_transitions_left >= 0 {
        start -= 1;
        if row.get(start) != last {
            num_transitions_left -= 1;
            last = !last;
        }
    }
    if num_transitions_left >= 0 {
        return Err(Exceptions::NOT_FOUND);
    }
    record_pattern(row, start + 1, counters)?;

    Ok(())
}

/// Scans `row` starting at `start_offset` with a sliding `N`-element run-length window in
/// `counters`. Whenever all `N` counters are filled, calls `on_window(counters, start, end)`.
/// Returning `Some(found)` terminates the search; returning `None` shifts the window forward by
/// two runs (one bar + one space) and continues.
#[inline]
pub(crate) fn find_pattern_in_row<const N: usize, T>(
    row: &BitArray,
    start_offset: usize,
    start_white: bool,
    counters: &mut [u32; N],
    mut on_window: impl FnMut(&mut [u32; N], usize, usize) -> Option<T>,
) -> Result<T> {
    // The always-`Ok` wrapper inlines away, so this shares the single scan loop below at no cost.
    try_find_pattern_in_row(row, start_offset, start_white, counters, |c, s, e| {
        Ok(on_window(c, s, e))
    })
}

/// Fallible counterpart of [`find_pattern_in_row`] for window predicates that may propagate an
/// error (e.g., quiet-zone `BitArray::isRange` checks).
///
/// The `N >= 2` requirement is enforced here at compile time, so callers need not repeat it.
#[inline]
pub(crate) fn try_find_pattern_in_row<const N: usize, T>(
    row: &BitArray,
    start_offset: usize,
    start_white: bool,
    counters: &mut [u32; N],
    mut on_window: impl FnMut(&mut [u32; N], usize, usize) -> Result<Option<T>>,
) -> Result<T> {
    const {
        assert!(N >= 2, "pattern width must be at least 2");
    }
    let width = row.get_size();
    let mut counter_position = 0;
    let mut pattern_start = start_offset;
    let mut is_white = start_white;

    for x in start_offset..width {
        if row.get(x) != is_white {
            counters[counter_position] += 1;
        } else {
            if counter_position == N - 1 {
                if let Some(found) = on_window(counters, pattern_start, x)? {
                    return Ok(found);
                }
                pattern_start += (counters[0] + counters[1]) as usize;
                counters.copy_within(2..N, 0);
                counters[N - 2] = 0;
                counters[N - 1] = 0;
                counter_position = N - 2;
            } else {
                counter_position += 1;
            }
            counters[counter_position] = 1;
            is_white = !is_white;
        }
    }

    Err(Exceptions::NOT_FOUND)
}

/// Decodes a one-dimensional barcode, retrying on a rotated image when needed.
///
/// This is the standard [`Reader::decode_with_hints`] behaviour for 1D readers, and what
/// [`impl_oned_reader!`](crate::oned::impl_oned_reader) generates. It first runs
/// [`OneDReader::_do_decode`] on `image`. If that finds nothing (`Exceptions::NotFoundException`),
/// [`DecodeHints::TryHarder`] is set, and the image supports rotation, it tries again on the image
/// rotated 90° counter-clockwise. A rotated result gets its `ORIENTATION` metadata and result
/// points mapped back to the original image.
///
/// Any other error from the first attempt (a checksum or format failure, for example) is returned
/// as is, without trying the rotated image.
///
/// # Errors
///
/// Returns the error from the first attempt if no rotated attempt is made, otherwise the error
/// from the rotated attempt. Also returns an error if the luminance source fails to rotate.
pub fn decode_with_rotation<R: OneDReader, B: Binarizer>(
    reader: &mut R,
    image: &mut BinaryBitmap<B>,
    hints: &DecodeHints,
) -> Result<RXingResult> {
    // Note that we don't try rotation without the try harder flag, even if rotation was supported.
    match reader._do_decode(image, hints) {
        Err(Exceptions::NotFoundException(_))
            if hints.TryHarder.unwrap_or(false) && image.is_rotate_supported() => {}
        first_attempt => return first_attempt,
    }

    let mut rotated_image = image.try_rotate_counter_clockwise()?;
    let mut result = reader._do_decode(&mut rotated_image, hints)?;

    // Record that we found it rotated 90 degrees CCW / 270 degrees CW, adding in any
    // orientation that _do_decode() found (for example, reversed).
    let orientation = match result
        .getRXingResultMetadata()
        .get(&RXingResultMetadataType::ORIENTATION)
    {
        Some(RXingResultMetadataValue::Orientation(found)) => (270 + found) % 360,
        _ => 270,
    };
    result.putMetadata(
        RXingResultMetadataType::ORIENTATION,
        RXingResultMetadataValue::Orientation(orientation),
    );

    // Map result points from the rotated image back to the original one.
    let height = rotated_image.get_height() as f32;
    for p in result.getPointsMut() {
        *p = point(height - p.y - 1.0, p.x);
    }

    Ok(result)
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use crate::common::PatternTable;

    /// Builds a row from alternating run widths, starting with a white run when `start_white`.
    pub(crate) fn row_from_runs(runs: &[u32], start_white: bool) -> BitArray {
        let mut row = BitArray::new();
        let mut black = !start_white;
        for &width in runs {
            for _ in 0..width {
                row.appendBit(black);
            }
            black = !black;
        }
        row
    }

    /// Runs `find_pattern_in_row` with a predicate that never matches, returning every window it
    /// was offered as `(counters, start, end)`.
    fn windows<const N: usize>(
        row: &BitArray,
        start: usize,
        start_white: bool,
    ) -> Vec<([u32; N], usize, usize)> {
        let mut seen = Vec::new();
        let mut counters = [0u32; N];
        let res: Result<()> =
            find_pattern_in_row(row, start, start_white, &mut counters, |c, s, e| {
                seen.push((*c, s, e));
                None
            });
        assert_eq!(res, Err(Exceptions::NOT_FOUND));
        seen
    }

    #[test]
    fn find_pattern_offers_each_window_and_slides_by_two_runs() {
        // B1 W2 B3 W4 B5 W1: a 3-run window closes whenever a 4th run begins.
        let row = row_from_runs(&[1, 2, 3, 4, 5, 1], false);
        assert_eq!(
            windows::<3>(&row, 0, false),
            vec![
                ([1, 2, 3], 0, 6),  // closes as W4 begins at x = 6
                ([3, 4, 5], 3, 15), // slid past B1 W2; closes as the final W1 begins
            ]
        );
    }

    #[test]
    fn find_pattern_never_offers_an_unterminated_window() {
        // The last run (B5) runs off the row, so the window ending in it is never closed.
        let row = row_from_runs(&[1, 2, 3, 4, 5], false);
        assert_eq!(windows::<3>(&row, 0, false), vec![([1, 2, 3], 0, 6)]);
    }

    #[test]
    fn find_pattern_honours_start_offset_and_colour() {
        // W3 B1 W2 B1 W4: starting on the leading white run with `start_white`.
        let row = row_from_runs(&[3, 1, 2, 1, 4], true);
        assert_eq!(windows::<4>(&row, 0, true), vec![([3, 1, 2, 1], 0, 7)]);
        // Starting at the first black module skips the leading white run entirely; the trailing
        // W4 runs off the row, so only one window closes.
        assert_eq!(windows::<2>(&row, 3, false), vec![([1, 2], 3, 6)]);
    }

    #[test]
    fn find_pattern_returns_the_first_accepted_window() {
        // A trailing bar terminates the final W2 run so the last window can close.
        let row = row_from_runs(&[1, 1, 2, 2, 1, 1, 2, 2, 1], false);
        let mut counters = [0u32; 4];
        let found = find_pattern_in_row(&row, 0, false, &mut counters, |c, s, e| {
            (c == &[1, 1, 2, 2] && s > 0).then_some((s, e))
        });
        // Windows: [1,1,2,2]@0..6, [2,2,1,1]@2..8, [1,1,2,2]@6..12. The predicate rejects the
        // first [1,1,2,2] (start 0), so the second one is returned.
        assert_eq!(found, Ok((6, 12)));
    }

    #[test]
    fn find_pattern_on_empty_or_short_rows_is_not_found() {
        let mut counters = [0u32; 3];
        let empty = BitArray::new();
        assert_eq!(
            find_pattern_in_row(&empty, 0, false, &mut counters, |_, _, _| Some(())),
            Err(Exceptions::NOT_FOUND)
        );
        let short = row_from_runs(&[2, 2], false);
        assert_eq!(
            find_pattern_in_row(&short, 0, false, &mut counters, |_, _, _| Some(())),
            Err(Exceptions::NOT_FOUND)
        );
    }

    #[test]
    fn try_find_pattern_propagates_predicate_errors() {
        let row = row_from_runs(&[1, 2, 3, 4, 5, 1], false);
        let mut counters = [0u32; 3];
        let mut calls = 0;
        let res: Result<()> = try_find_pattern_in_row(&row, 0, false, &mut counters, |_, _, _| {
            calls += 1;
            Err(Exceptions::FORMAT)
        });
        assert_eq!(res, Err(Exceptions::FORMAT));
        assert_eq!(calls, 1, "scanning stops at the first error");
    }

    #[test]
    fn find_and_try_find_agree() {
        let row = row_from_runs(&[2, 1, 1, 3, 1, 2, 2, 1, 1, 3, 4], true);
        for target in [[1, 1, 3], [1, 2, 2], [9, 9, 9]] {
            let mut a = [0u32; 3];
            let mut b = [0u32; 3];
            let plain = find_pattern_in_row(&row, 0, true, &mut a, |c, s, e| {
                (*c == target).then_some((s, e))
            });
            let tried = try_find_pattern_in_row(&row, 0, true, &mut b, |c, s, e| {
                Ok((*c == target).then_some((s, e)))
            });
            assert_eq!(plain, tried, "target {target:?}");
        }
    }

    const MAX_AVG: f32 = 0.5;
    const MAX_IND: f32 = 0.7;

    fn with_sums<'a, const N: usize>(
        patterns: &'a [[u32; N]],
    ) -> impl Iterator<Item = (&'a [u32; N], u32)> + 'a {
        patterns.iter().map(|p| (p, p.iter().sum()))
    }

    #[test]
    fn best_match_picks_the_lowest_variance_pattern() {
        let patterns = [[3, 2, 1, 1], [2, 2, 2, 1], [1, 1, 1, 4]];
        // [4, 4, 4, 2] is exactly [2, 2, 2, 1] at twice the width.
        assert_eq!(
            best_pattern_match::<4, false>(&[4, 4, 4, 2], with_sums(&patterns), MAX_AVG, MAX_IND),
            Some(1)
        );
        // A slightly noisy observation still matches best.
        assert_eq!(
            best_pattern_match::<4, false>(&[7, 4, 2, 2], with_sums(&patterns), MAX_AVG, MAX_IND),
            Some(0)
        );
    }

    #[test]
    fn best_match_index_is_relative_to_the_candidates() {
        const TABLE: PatternTable<4, 3> =
            PatternTable::new([[3, 2, 1, 1], [2, 2, 2, 1], [1, 1, 1, 4]]);
        assert_eq!(
            best_pattern_match::<4, false>(&[2, 2, 2, 8], TABLE.iter().skip(1), MAX_AVG, MAX_IND),
            Some(1) // i.e. TABLE[2]
        );
    }

    #[test]
    fn best_match_requires_variance_strictly_below_the_limit() {
        let patterns = [[1, 1]];
        // [3, 1] against [1, 1]: unit 2, variance (1 + 1) / 4 = 0.5.
        let v = pattern_match_variance_with_total(&[3, 1], 4, &patterns[0], 1.0_f32);
        assert_eq!(v, 0.5);
        assert_eq!(
            best_pattern_match::<2, false>(&[3, 1], with_sums(&patterns), 0.5, 1.0),
            None
        );
        assert_eq!(
            best_pattern_match::<2, false>(&[3, 1], with_sums(&patterns), 0.5001, 1.0),
            Some(0)
        );
    }

    #[test]
    fn best_match_tie_handling() {
        let tied = [[1, 2, 1], [1, 2, 1], [3, 3, 3]];
        let counters = [2, 4, 2];
        // First lowest-variance match wins (UPC/EAN, Code 128).
        assert_eq!(
            best_pattern_match::<3, false>(&counters, with_sums(&tied), MAX_AVG, MAX_IND),
            Some(0)
        );
        // A tie for the best rejects the match (ITF).
        assert_eq!(
            best_pattern_match::<3, true>(&counters, with_sums(&tied), MAX_AVG, MAX_IND),
            None
        );
        // ...unless a strictly better pattern appears after the tie.
        let better_later = [[1, 3, 1], [1, 3, 1], [1, 2, 1]];
        assert_eq!(
            best_pattern_match::<3, true>(&counters, with_sums(&better_later), MAX_AVG, MAX_IND),
            Some(2)
        );
        // ...while a tie that comes after the best does reject it.
        let tie_later = [[1, 2, 1], [1, 3, 1], [1, 2, 1]];
        assert_eq!(
            best_pattern_match::<3, true>(&counters, with_sums(&tie_later), MAX_AVG, MAX_IND),
            None
        );
    }

    #[test]
    fn best_match_with_no_candidates_or_no_match_is_none() {
        let none: [[u32; 2]; 0] = [];
        assert_eq!(
            best_pattern_match::<2, false>(&[1, 1], with_sums(&none), MAX_AVG, MAX_IND),
            None
        );
        assert_eq!(
            best_pattern_match::<2, false>(&[9, 1], with_sums(&[[1, 1]]), MAX_AVG, MAX_IND),
            None
        );
    }
}
