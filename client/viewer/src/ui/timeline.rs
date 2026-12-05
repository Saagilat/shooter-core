//! Snapshot timeline coordinate conversion.

pub(crate) fn index_from_fraction(fraction: f32, count: usize) -> usize {
    if count <= 1 {
        return 0;
    }
    let fraction = fraction.clamp(0.0, 1.0);
    ((fraction * (count - 1) as f32).round() as usize).min(count - 1)
}

pub(crate) fn fraction_from_index(index: usize, count: usize) -> f32 {
    if count <= 1 {
        0.0
    } else {
        index.min(count - 1) as f32 / (count - 1) as f32
    }
}

#[cfg(test)]
mod tests {
    use super::{fraction_from_index, index_from_fraction};

    #[test]
    fn timeline_index_handles_bounds() {
        assert_eq!(index_from_fraction(0.0, 10), 0);
        assert_eq!(index_from_fraction(1.0, 10), 9);
        assert_eq!(index_from_fraction(-2.0, 10), 0);
        assert_eq!(index_from_fraction(2.0, 10), 9);
        assert_eq!(index_from_fraction(0.5, 1), 0);
        assert_eq!(index_from_fraction(0.5, 0), 0);
    }

    #[test]
    fn timeline_fraction_handles_bounds() {
        assert_eq!(fraction_from_index(0, 10), 0.0);
        assert_eq!(fraction_from_index(9, 10), 1.0);
        assert_eq!(fraction_from_index(99, 10), 1.0);
        assert_eq!(fraction_from_index(3, 0), 0.0);
        assert!((fraction_from_index(5, 11) - 0.5).abs() < 1e-6);
    }
}
