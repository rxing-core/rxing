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

#[cfg(test)]
mod tests {
    use super::pattern_match_variance;

    #[test]
    fn exact_match_has_zero_variance() {
        assert_eq!(pattern_match_variance(&[2, 4, 2], &[1, 2, 1], 0.5_f32), 0.0);
        assert_eq!(pattern_match_variance(&[2, 4, 2], &[1, 2, 1], 0.5_f64), 0.0);
    }

    #[test]
    fn small_difference_is_averaged_over_total() {
        // unit width 2; the first and last counters are each off by 1, out of a total of 8.
        assert_eq!(
            pattern_match_variance(&[3, 4, 1], &[1, 2, 1], 1.0_f64),
            2.0 / 8.0
        );
    }

    #[test]
    fn too_small_or_too_different_is_infinite() {
        assert!(pattern_match_variance(&[1, 1], &[2, 2], 1.0_f32).is_infinite());
        assert!(pattern_match_variance(&[6, 2], &[1, 1], 0.4_f64).is_infinite());
    }

    #[test]
    fn only_uses_as_much_pattern_as_there_are_counters() {
        assert_eq!(pattern_match_variance(&[2, 2], &[1, 1, 9], 0.5_f32), 0.0);
    }
}
