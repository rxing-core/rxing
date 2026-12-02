use num::Float;

/// Determines how closely a set of observed counts of runs of black/white values matches a given
/// target pattern. This is reported as the ratio of the total variance from the expected pattern
/// proportions across all pattern elements, to the length of the pattern.
///
/// Generic over the float type, so each symbology keeps the precision it was tuned with (`f32`
/// for 1D, `f64` for PDF417).
///
/// # Arguments
///
/// - `counters`: observed counters
/// - `pattern`: expected pattern; only its first `counters.len()` elements are used
/// - `max_individual_variance`: the most any counter can differ, in units of bar width, before
///   we give up
///
/// Returns the ratio of total variance between counters and pattern compared to total pattern
/// size, or infinity if the counters are too small to match or any one counter differs by more
/// than `max_individual_variance`.
pub fn pattern_match_variance<F: Float>(
    counters: &[u32],
    pattern: &[u32],
    max_individual_variance: F,
) -> F {
    let to_float = |v: u32| F::from(v).unwrap_or_else(F::infinity);

    let total: u32 = counters.iter().sum();
    let pattern_length: u32 = pattern.iter().take(counters.len()).sum();
    if total < pattern_length {
        // If we don't even have one pixel per unit of bar width, assume this is too small
        // to reliably match, so fail:
        return F::infinity();
    }

    let total = to_float(total);
    let unit_bar_width = total / to_float(pattern_length);
    let max_individual_variance = max_individual_variance * unit_bar_width;

    let mut total_variance = F::zero();
    for (&counter, &expected) in counters.iter().zip(pattern) {
        let variance = (to_float(counter) - to_float(expected) * unit_bar_width).abs();
        if variance > max_individual_variance {
            return F::infinity();
        }
        total_variance = total_variance + variance;
    }
    total_variance / total
}

/// Fixed-length counterpart of [`pattern_match_variance`].
///
/// Enforces at compile time that `counters` and `pattern` have the same length `N`, enabling
/// bounds-check elimination and loop unrolling on hot pattern-matching paths.
#[inline]
pub fn pattern_match_variance_fixed<const N: usize, F: Float>(
    counters: &[u32; N],
    pattern: &[u32; N],
    max_individual_variance: F,
) -> F {
    let total: u32 = counters.iter().sum();
    pattern_match_variance_with_total(counters, total, pattern, max_individual_variance)
}

/// Variant of [`pattern_match_variance_fixed`] accepting a precomputed `total` sum of `counters`,
/// avoiding redundant summations when matching one counter window against a table of patterns.
#[inline]
pub fn pattern_match_variance_with_total<const N: usize, F: Float>(
    counters: &[u32; N],
    total: u32,
    pattern: &[u32; N],
    max_individual_variance: F,
) -> F {
    let pattern_length: u32 = pattern.iter().sum();
    pattern_match_variance_with_totals(
        counters,
        total,
        pattern,
        pattern_length,
        max_individual_variance,
    )
}

/// Variant of [`pattern_match_variance_with_total`] that also takes the precomputed module total
/// of `pattern` (see [`PatternTable`]), so matching a window against a constant table sums
/// neither side inside the table loop.
///
/// `pattern_length` must equal the sum of `pattern`.
#[inline]
pub(crate) fn pattern_match_variance_with_totals<const N: usize, F: Float>(
    counters: &[u32; N],
    total: u32,
    pattern: &[u32; N],
    pattern_length: u32,
    max_individual_variance: F,
) -> F {
    debug_assert_eq!(pattern.iter().sum::<u32>(), pattern_length);
    let to_float = |v: u32| F::from(v).unwrap_or_else(F::infinity);

    if total < pattern_length {
        return F::infinity();
    }

    let total = to_float(total);
    let unit_bar_width = total / to_float(pattern_length);
    let max_individual_variance = max_individual_variance * unit_bar_width;

    let mut total_variance = F::zero();
    for i in 0..N {
        let variance = (to_float(counters[i]) - to_float(pattern[i]) * unit_bar_width).abs();
        if variance > max_individual_variance {
            return F::infinity();
        }
        total_variance = total_variance + variance;
    }
    total_variance / total
}

/// A constant table of `M` bar/space patterns of `N` elements each, with every pattern's module
/// total computed once at compile time.
///
/// Iterating a `PatternTable` yields `(pattern, total)` pairs, so a table and its totals can never
/// fall out of step.
// Only the 1D readers use it.
#[cfg_attr(not(feature = "oned"), allow(dead_code))]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct PatternTable<const N: usize, const M: usize> {
    patterns: [[u32; N]; M],
    totals: [u32; M],
}

#[cfg_attr(not(feature = "oned"), allow(dead_code))]
impl<const N: usize, const M: usize> PatternTable<N, M> {
    /// Builds the table, summing each pattern. Intended for `const` items.
    pub const fn new(patterns: [[u32; N]; M]) -> Self {
        let mut totals = [0u32; M];
        let mut i = 0;
        while i < M {
            let mut j = 0;
            while j < N {
                totals[i] += patterns[i][j];
                j += 1;
            }
            i += 1;
        }
        Self { patterns, totals }
    }

    /// The patterns, in table order.
    #[cfg(test)]
    pub const fn patterns(&self) -> &[[u32; N]; M] {
        &self.patterns
    }

    /// The module total of each pattern, in table order.
    #[cfg(test)]
    pub const fn totals(&self) -> &[u32; M] {
        &self.totals
    }

    /// Iterates `(pattern, total)` pairs in table order.
    pub fn iter(&self) -> impl ExactSizeIterator<Item = (&[u32; N], u32)> + '_ {
        self.patterns.iter().zip(self.totals.iter().copied())
    }
}

#[cfg(test)]
mod tests {
    use super::{
        PatternTable, pattern_match_variance, pattern_match_variance_fixed,
        pattern_match_variance_with_total, pattern_match_variance_with_totals,
    };

    #[test]
    fn exact_match_has_zero_variance() {
        assert_eq!(pattern_match_variance(&[2, 4, 2], &[1, 2, 1], 0.5_f32), 0.0);
        assert_eq!(pattern_match_variance(&[2, 4, 2], &[1, 2, 1], 0.5_f64), 0.0);
        assert_eq!(
            pattern_match_variance_fixed(&[2, 4, 2], &[1, 2, 1], 0.5_f32),
            0.0
        );
        assert_eq!(
            pattern_match_variance_fixed(&[2, 4, 2], &[1, 2, 1], 0.5_f64),
            0.0
        );
    }

    #[test]
    fn small_difference_is_averaged_over_total() {
        // unit width 2; the first and last counters are each off by 1, out of a total of 8.
        assert_eq!(
            pattern_match_variance(&[3, 4, 1], &[1, 2, 1], 1.0_f64),
            2.0 / 8.0
        );
        assert_eq!(
            pattern_match_variance_fixed(&[3, 4, 1], &[1, 2, 1], 1.0_f64),
            2.0 / 8.0
        );
    }

    #[test]
    fn too_small_or_too_different_is_infinite() {
        assert!(pattern_match_variance(&[1, 1], &[2, 2], 1.0_f32).is_infinite());
        assert!(pattern_match_variance(&[6, 2], &[1, 1], 0.4_f64).is_infinite());
        assert!(pattern_match_variance_fixed(&[1, 1], &[2, 2], 1.0_f32).is_infinite());
        assert!(pattern_match_variance_fixed(&[6, 2], &[1, 1], 0.4_f64).is_infinite());
    }

    #[test]
    fn only_uses_as_much_pattern_as_there_are_counters() {
        assert_eq!(pattern_match_variance(&[2, 2], &[1, 1, 9], 0.5_f32), 0.0);
    }

    /// Every fixed-length variant must agree bit-for-bit with the slice-based original, which is
    /// the behaviour all the 1D readers were tuned against.
    #[test]
    fn fixed_variants_match_slice_version() {
        let cases: [([u32; 4], [u32; 4], f32); 6] = [
            ([2, 4, 2, 6], [1, 2, 1, 3], 0.7),
            ([3, 2, 1, 1], [3, 2, 1, 1], 0.7),
            ([5, 3, 1, 2], [3, 2, 1, 1], 0.7),
            ([1, 1, 1, 1], [3, 2, 1, 1], 0.7),
            ([9, 1, 1, 1], [3, 2, 1, 1], 0.4),
            ([30, 21, 9, 11], [3, 2, 1, 1], 0.7),
        ];
        for (counters, pattern, max) in cases {
            let expected = pattern_match_variance(&counters, &pattern, max);
            let total: u32 = counters.iter().sum();
            let pattern_total: u32 = pattern.iter().sum();
            let fixed = pattern_match_variance_fixed(&counters, &pattern, max);
            let with_total = pattern_match_variance_with_total(&counters, total, &pattern, max);
            let with_totals =
                pattern_match_variance_with_totals(&counters, total, &pattern, pattern_total, max);
            for actual in [fixed, with_total, with_totals] {
                assert!(
                    actual == expected || (actual.is_infinite() && expected.is_infinite()),
                    "{counters:?} vs {pattern:?}: expected {expected}, got {actual}"
                );
            }
        }
    }

    #[test]
    fn pattern_table_precomputes_totals() {
        const TABLE: PatternTable<3, 3> = PatternTable::new([[1, 2, 1], [3, 1, 1], [0, 0, 0]]);
        assert_eq!(TABLE.totals(), &[4, 5, 0]);
        assert_eq!(TABLE.patterns()[1], [3, 1, 1]);

        let pairs: Vec<_> = TABLE.iter().collect();
        assert_eq!(pairs.len(), 3);
        assert_eq!(pairs[0], (&[1, 2, 1], 4));
        assert_eq!(pairs[1], (&[3, 1, 1], 5));
        assert_eq!(pairs[2], (&[0, 0, 0], 0));
    }

    #[test]
    fn pattern_table_totals_agree_with_manual_sums() {
        const TABLE: PatternTable<6, 4> = PatternTable::new([
            [2, 1, 2, 2, 2, 2],
            [2, 3, 3, 1, 1, 1],
            [4, 1, 1, 1, 1, 3],
            [1, 1, 1, 1, 1, 1],
        ]);
        for (pattern, total) in TABLE.iter() {
            assert_eq!(pattern.iter().sum::<u32>(), total);
        }
    }
}
