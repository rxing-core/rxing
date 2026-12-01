/*
 * Copyright (C) 2010 ZXing authors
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
    Exceptions,
    common::{PatternTable, Result},
    oned::{OneDReader, one_d_reader},
};

/// Returns the index of the first pattern in `table` whose variance against `counters` is below
/// `max_avg_variance` (see [`AbstractRSSReaderTrait::parseFinderValue`]).
///
/// # Errors
///
/// - `Exceptions::NOT_FOUND` if no finder pattern matches
#[inline]
pub(crate) fn parse_finder_value<const N: usize, const M: usize>(
    counters: &[u32; N],
    table: &PatternTable<N, M>,
    max_individual_variance: f32,
    max_avg_variance: f32,
) -> Result<u32> {
    first_finder_match(
        counters,
        table.iter(),
        max_individual_variance,
        max_avg_variance,
    )
}

fn first_finder_match<'a, const N: usize>(
    counters: &[u32; N],
    candidates: impl IntoIterator<Item = (&'a [u32; N], u32)>,
    max_individual_variance: f32,
    max_avg_variance: f32,
) -> Result<u32> {
    let total: u32 = counters.iter().sum();
    for (value, (pattern, pattern_total)) in candidates.into_iter().enumerate() {
        if one_d_reader::pattern_match_variance_with_totals(
            counters,
            total,
            pattern,
            pattern_total,
            max_individual_variance,
        ) < max_avg_variance
        {
            return Ok(value as u32);
        }
    }
    Err(Exceptions::NOT_FOUND)
}

/// Superclass of `OneDReader` implementations that read barcodes in the RSS family
/// of formats.
pub trait AbstractRSSReaderTrait: OneDReader {
    const MAX_AVG_VARIANCE: f32 = 0.2;
    const MAX_INDIVIDUAL_VARIANCE: f32 = 0.45;

    const MIN_FINDER_PATTERN_RATIO: f32 = 9.5 / 12.0;
    const MAX_FINDER_PATTERN_RATIO: f32 = 12.5 / 14.0;

    fn parseFinderValue<const N: usize>(
        counters: &[u32; N],
        finderPatterns: &[[u32; N]],
    ) -> Result<u32> {
        // Arbitrary caller-supplied tables have no precomputed totals; the crate's own readers use
        // `parse_finder_value` with a `PatternTable` instead.
        first_finder_match(
            counters,
            finderPatterns.iter().map(|p| (p, p.iter().sum())),
            Self::MAX_INDIVIDUAL_VARIANCE,
            Self::MAX_AVG_VARIANCE,
        )
    }

    fn increment(array: &mut [u32], errors: &[f32]) {
        let mut index = 0;
        let mut biggestError = errors[0];
        for (i, error) in errors.iter().enumerate().take(array.len()).skip(1) {
            if *error > biggestError {
                biggestError = *error;
                index = i;
            }
        }
        array[index] += 1;
    }

    fn decrement(array: &mut [u32], errors: &[f32]) {
        let mut index = 0;
        let mut biggestError = errors[0];
        for (i, error) in errors.iter().enumerate().take(array.len()).skip(1) {
            if *error < biggestError {
                biggestError = *error;
                index = i;
            }
        }
        array[index] -= 1;
    }

    fn isFinderPattern(counters: &[u32; 4]) -> bool {
        let firstTwoSum = counters[0] + counters[1];
        let sum = firstTwoSum + counters[2] + counters[3];
        let ratio: f32 = (firstTwoSum as f32) / (sum as f32);
        if ratio >= Self::MIN_FINDER_PATTERN_RATIO && ratio <= Self::MAX_FINDER_PATTERN_RATIO {
            // passes ratio test in spec, but see if the counts are unreasonable
            let mut minCounter = u32::MAX;
            let mut maxCounter = u32::MIN;

            for &counter in counters {
                maxCounter = std::cmp::max(counter, maxCounter);
                minCounter = std::cmp::min(counter, minCounter);
            }
            return maxCounter < 10 * minCounter;
        }
        false
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::oned::rss::{RSS14Reader, expanded::RSSExpandedReader};

    fn check<R: AbstractRSSReaderTrait, const M: usize>(table: &PatternTable<4, M>) {
        for scale in 1..=3 {
            for (index, pattern) in table.patterns().iter().enumerate() {
                let counters = pattern.map(|w| w * scale);
                let via_table = parse_finder_value(
                    &counters,
                    table,
                    R::MAX_INDIVIDUAL_VARIANCE,
                    R::MAX_AVG_VARIANCE,
                );
                assert_eq!(
                    via_table,
                    Ok(index as u32),
                    "finder {index} at scale {scale}"
                );
                assert_eq!(
                    R::parseFinderValue(&counters, table.patterns()),
                    via_table,
                    "public slice path must agree"
                );
            }
        }
        let junk = [1, 1, 1, 20];
        assert_eq!(
            parse_finder_value(
                &junk,
                table,
                R::MAX_INDIVIDUAL_VARIANCE,
                R::MAX_AVG_VARIANCE
            ),
            Err(Exceptions::NOT_FOUND)
        );
        assert_eq!(
            R::parseFinderValue(&junk, table.patterns()),
            Err(Exceptions::NOT_FOUND)
        );
    }

    #[test]
    fn rss14_finder_patterns_decode_to_their_values() {
        check::<RSS14Reader, 9>(&RSS14Reader::FINDER_PATTERNS);
    }

    #[test]
    fn expanded_finder_patterns_decode_to_their_values() {
        check::<RSSExpandedReader, 6>(&RSSExpandedReader::FINDER_PATTERNS);
    }

    #[test]
    fn finder_patterns_are_fourteen_modules() {
        assert!(
            RSS14Reader::FINDER_PATTERNS
                .totals()
                .iter()
                .all(|&t| t == 14)
        );
        assert!(
            RSSExpandedReader::FINDER_PATTERNS
                .totals()
                .iter()
                .all(|&t| t == 14)
        );
    }
}
