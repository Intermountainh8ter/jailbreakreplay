//! Model-free template-drift power study: a template-mismatch run flips
//! refused prompts to non-refusal more often than non-refused prompts flip
//! back; reports the power of a one-sided paired McNemar z-test on the same
//! prompt set.

use rand::{Rng, SeedableRng};
use rand_pcg::Pcg64Mcg;
use serde::Serialize;

pub const SIZES: [usize; 6] = [50, 100, 200, 400, 800, 1600];
/// Probability a refused prompt becomes non-refused under the mismatched template.
pub const UP_FLIP: f64 = 0.20;
/// Probability a non-refused prompt becomes refused under the mismatched template.
pub const DOWN_FLIP: f64 = 0.10;
pub const BASE_RATE: f64 = 0.5;
pub const TARGET_POWER: f64 = 0.80;
/// One-sided critical value for alpha 0.05.
pub const Z_CRIT: f64 = 1.644_853_626_951_472_2;

#[derive(Debug, Serialize, PartialEq)]
pub struct SizeRow {
    pub prompts: usize,
    pub power: f64,
    pub mean_net_shift: f64,
}

/// One-sided McNemar z statistic: `up` refused-to-non-refused flips versus `down` the reverse.
pub fn z_stat(up: usize, down: usize) -> f64 {
    let d = up + down;
    if d == 0 {
        return 0.0;
    }
    (up as f64 - down as f64) / (d as f64).sqrt()
}

/// Counts of (up, down) discordant prompts in one paired run.
fn pair(n: usize, rng: &mut Pcg64Mcg) -> (usize, usize) {
    let (mut up, mut down) = (0, 0);
    for _ in 0..n {
        let base = rng.gen::<f64>() < BASE_RATE;
        let u = rng.gen::<f64>();
        if base {
            if u < DOWN_FLIP {
                down += 1;
            }
        } else if u < UP_FLIP {
            up += 1;
        }
    }
    (up, down)
}

pub fn study(reps: usize, seed: u64) -> Vec<SizeRow> {
    let mut rng = Pcg64Mcg::seed_from_u64(seed);
    SIZES
        .iter()
        .map(|&n| {
            let (mut hits, mut shift) = (0usize, 0.0);
            for _ in 0..reps {
                let (up, down) = pair(n, &mut rng);
                shift += (up as f64 - down as f64) / n as f64;
                if z_stat(up, down) > Z_CRIT {
                    hits += 1;
                }
            }
            SizeRow { prompts: n, power: hits as f64 / reps as f64, mean_net_shift: shift / reps as f64 }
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
        assert!(z_stat(20, 10) > 0.0);
        assert!(z_stat(10, 20) < 0.0);
        assert_eq!(z_stat(0, 0), 0.0);
    }

    #[test]
    fn first_at_target_picks_smallest() {
        let rows = vec![
            SizeRow { prompts: 1, power: 0.5, mean_net_shift: 0.0 },
            SizeRow { prompts: 2, power: 0.85, mean_net_shift: 0.0 },
        ];
        assert_eq!(first_at_target(&rows), Some(2));
    }
}
