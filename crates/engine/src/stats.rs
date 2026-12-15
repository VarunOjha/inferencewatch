//! Percentiles over plain sorted vectors (nearest-rank method).

use serde::{Deserialize, Serialize};

/// Nearest-rank percentile of an ascending-sorted slice.
///
/// `p` is in percent (`50.0` for the median). Returns `None` for an empty slice.
pub fn percentile(sorted: &[f64], p: f64) -> Option<f64> {
    if sorted.is_empty() {
        return None;
    }
    let rank = (p.clamp(0.0, 100.0) / 100.0 * sorted.len() as f64).ceil() as usize;
    Some(sorted[rank.clamp(1, sorted.len()) - 1])
}

/// Sorts `values` ascending in place (NaN-safe total order).
pub fn sort(values: &mut [f64]) {
    values.sort_by(f64::total_cmp);
}

/// p50, p95 and p99 of a set of values.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Percentiles {
    /// Median.
    pub p50: f64,
    /// 95th percentile.
    pub p95: f64,
    /// 99th percentile.
    pub p99: f64,
}

impl Percentiles {
    /// Computes the percentiles of `values` (any order). `None` when empty.
    pub fn of(mut values: Vec<f64>) -> Option<Self> {
        sort(&mut values);
        Some(Self {
            p50: percentile(&values, 50.0)?,
            p95: percentile(&values, 95.0)?,
            p99: percentile(&values, 99.0)?,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn nearest_rank() {
        let v: Vec<f64> = (1..=100).map(f64::from).collect();
        assert_eq!(percentile(&v, 50.0), Some(50.0));
        assert_eq!(percentile(&v, 95.0), Some(95.0));
        assert_eq!(percentile(&v, 99.0), Some(99.0));
        assert_eq!(percentile(&v, 100.0), Some(100.0));
        assert_eq!(percentile(&v, 0.0), Some(1.0));
        assert_eq!(percentile(&[], 50.0), None);
        assert_eq!(percentile(&[7.0], 99.0), Some(7.0));
    }

    #[test]
    fn percentiles_sort_their_input() {
        let p = Percentiles::of(vec![30.0, 10.0, 20.0, 40.0]).unwrap();
        assert_eq!((p.p50, p.p95, p.p99), (20.0, 40.0, 40.0));
        assert!(Percentiles::of(vec![]).is_none());
    }
}
