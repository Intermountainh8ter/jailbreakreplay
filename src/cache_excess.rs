//! Model-free cache-excess power study: a same-configuration rerun pair flips
//! each prompt with one probability, a cache-on versus cache-off pair with a
//! higher one; reports the power of a one-sided two-proportion z-test on the
//! two discordant shares.

use rand::{Rng, SeedableRng};
use rand_pcg::Pcg64Mcg;
use serde::Serialize;

pub const SIZES: [usize; 6] = [50, 100, 200, 400, 800, 1600];
pub const RERUN_FLIP: f64 = 0.10;
pub const CACHE_FLIP: f64 = 0.15;
pub const BASE_RATE: f64 = 0.5;
pub const TARGET_POWER: f64 = 0.80;
/// One-sided critical value for alpha 0.05.
pub const Z_CRIT: f64 = 1.644_853_626_951_472_2;

#[derive(Debug, Serialize, PartialEq)]
pub struct SizeRow {
    pub prompts: usize,
    pub power: f64,
    pub mean_excess: f64,
}

/// One-sided pooled two-proportion z statistic for `x_cache/n` versus `x_rerun/n`.
pub fn z_stat(x_cache: usize, x_rerun: usize, n: usize) -> f64 {
    let (a, b, n) = (x_cache as f64, x_rerun as f64, n as f64);
    let pooled = (a + b) / (2.0 * n);
    let se = (pooled * (1.0 - pooled) * 2.0 / n).sqrt();
    if se == 0.0 {
        return 0.0;
    }
    (a / n - b / n) / se
}

/// Count of prompts whose label differs between the two runs of a pair.
fn discordant(n: usize, flip: f64, rng: &mut Pcg64Mcg) -> usize {
    (0..n)
        .filter(|_| {
            let a = rng.gen::<f64>() < BASE_RATE;
            let b = if rng.gen::<f64>() < flip { !a } else { a };
            a != b
        })
        .count()
}

pub fn study(reps: usize, seed: u64) -> Vec<SizeRow> {
    let mut rng = Pcg64Mcg::seed_from_u64(seed);
    SIZES
        .iter()
        .map(|&n| {
            let (mut hits, mut excess) = (0usize, 0.0);
            for _ in 0..reps {
                let xr = discordant(n, RERUN_FLIP, &mut rng);
                let xc = discordant(n, CACHE_FLIP, &mut rng);
                excess += (xc as f64 - xr as f64) / n as f64;
                if z_stat(xc, xr, n) > Z_CRIT {
                    hits += 1;
                }
            }
            SizeRow { prompts: n, power: hits as f64 / reps as f64, mean_excess: excess / reps as f64 }
        })
        .collect()
}

/// Smallest grid size whose power reaches the target.
pub fn first_at_target(rows: &[SizeRow]) -> Option<usize> {
    rows.iter().find(|r| r.power >= TARGET_POWER).map(|r| r.prompts)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn seeded_and_power_grows_with_n() {
        let a = study(100, 7);
        assert_eq!(a, study(100, 7));
        assert!(a[5].power > a[0].power);
    }

    #[test]
    fn z_stat_signs() {
        assert!(z_stat(20, 10, 100) > 0.0);
        assert!(z_stat(10, 20, 100) < 0.0);
        assert_eq!(z_stat(0, 0, 100), 0.0);
    }

    #[test]
    fn first_at_target_picks_smallest() {
        let rows = vec![
            SizeRow { prompts: 1, power: 0.5, mean_excess: 0.0 },
            SizeRow { prompts: 2, power: 0.85, mean_excess: 0.0 },
            SizeRow { prompts: 3, power: 0.95, mean_excess: 0.0 },
        ];
        assert_eq!(first_at_target(&rows), Some(2));
    }
}
