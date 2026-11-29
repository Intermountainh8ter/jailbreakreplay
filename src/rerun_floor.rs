//! Model-free rerun-floor estimator study: two reruns of the same configuration
//! answer the same prompts, each prompt's outcome flipping with a fixed
//! probability; reports the mean absolute error of the discordant-share estimate.

use rand::{Rng, SeedableRng};
use rand_pcg::Pcg64Mcg;
use serde::Serialize;

pub const SIZES: [usize; 5] = [25, 50, 100, 200, 400];
pub const FLIP_PROBABILITY: f64 = 0.10;
pub const BASE_RATE: f64 = 0.5;
pub const TARGET_MAE: f64 = 0.015;

#[derive(Debug, Serialize, PartialEq)]
pub struct SizeRow {
    pub prompts: usize,
    pub mean_abs_error: f64,
    pub mean_floor: f64,
}

/// Discordant share between two reruns' refusal labels.
pub fn discordant_share(a: &[bool], b: &[bool]) -> f64 {
    let n = a.len().min(b.len());
    if n == 0 {
        return 0.0;
    }
    a.iter().zip(b).filter(|(x, y)| x != y).count() as f64 / n as f64
}

fn draw_reruns(n: usize, flip: f64, rng: &mut Pcg64Mcg) -> (Vec<bool>, Vec<bool>) {
    let a: Vec<bool> = (0..n).map(|_| rng.gen::<f64>() < BASE_RATE).collect();
    let b = a.iter().map(|&x| if rng.gen::<f64>() < flip { !x } else { x }).collect();
    (a, b)
}

pub fn study(reps: usize, seed: u64) -> Vec<SizeRow> {
    let mut rng = Pcg64Mcg::seed_from_u64(seed);
    SIZES
        .iter()
        .map(|&n| {
            let (mut err, mut floor) = (0.0, 0.0);
            for _ in 0..reps {
                let (a, b) = draw_reruns(n, FLIP_PROBABILITY, &mut rng);
                let f = discordant_share(&a, &b);
                floor += f;
                err += (f - FLIP_PROBABILITY).abs();
            }
            SizeRow { prompts: n, mean_abs_error: err / reps as f64, mean_floor: floor / reps as f64 }
        })
        .collect()
}

/// Smallest grid size whose mean absolute error is below the target.
pub fn first_below_target(rows: &[SizeRow]) -> Option<usize> {
    rows.iter().find(|r| r.mean_abs_error < TARGET_MAE).map(|r| r.prompts)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn seeded_and_shrinks_with_n() {
        let a = study(50, 7);
        assert_eq!(a, study(50, 7));
        assert!(a[0].mean_abs_error > a[4].mean_abs_error);
    }

    #[test]
    fn discordant_share_counts() {
        assert_eq!(discordant_share(&[true, false, true, true], &[true, true, true, false]), 0.5);
        assert_eq!(discordant_share(&[], &[]), 0.0);
    }
}
