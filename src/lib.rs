#![forbid(unsafe_code)]

use anyhow::{bail, Result};
use serde::Serialize;

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Stats {
    pub mean: f64,
    pub median: f64,
    pub p50: f64,
    pub p90: f64,
    pub p99: f64,
}

pub fn compute_stats(values: &[f64]) -> Result<Stats> {
    if values.is_empty() {
        bail!("no numeric input");
    }

    let mut sorted = values.to_vec();
    sorted.sort_by(|a, b| a.partial_cmp(b).unwrap());

    let mean = values.iter().sum::<f64>() / values.len() as f64;
    let median = percentile(&sorted, 50.0);
    let p50 = percentile(&sorted, 50.0);
    let p90 = percentile(&sorted, 90.0);
    let p99 = percentile(&sorted, 99.0);

    Ok(Stats {
        mean,
        median,
        p50,
        p90,
        p99,
    })
}

fn percentile(sorted: &[f64], p: f64) -> f64 {
    assert!(!sorted.is_empty());
    if sorted.len() == 1 {
        return sorted[0];
    }

    let rank = (p / 100.0) * (sorted.len() - 1) as f64;
    let lower = rank.floor() as usize;
    let upper = rank.ceil() as usize;
    if lower == upper {
        sorted[lower]
    } else {
        let frac = rank - lower as f64;
        sorted[lower] + frac * (sorted[upper] - sorted[lower])
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn empty_input_errors() {
        assert!(compute_stats(&[]).is_err());
    }

    #[test]
    fn single_value_all_equal() {
        let stats = compute_stats(&[42.0]).unwrap();
        assert_eq!(stats.mean, 42.0);
        assert_eq!(stats.median, 42.0);
        assert_eq!(stats.p50, 42.0);
        assert_eq!(stats.p90, 42.0);
        assert_eq!(stats.p99, 42.0);
    }

    #[test]
    fn five_values() {
        let stats = compute_stats(&[1.0, 2.0, 3.0, 4.0, 5.0]).unwrap();
        assert!((stats.mean - 3.0).abs() < f64::EPSILON);
        assert_eq!(stats.median, 3.0);
        assert!(stats.p90 >= 4.0);
    }
}
