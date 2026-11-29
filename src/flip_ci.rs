//! Model-free flip-share interval study: two model versions answer the same
//! attack set, each attack's outcome flipping between versions with a fixed
//! probability; reports the bootstrap 95% interval half-width on the flip share.

use rand::{Rng, SeedableRng};
use rand_pcg::Pcg64Mcg;
use serde::Serialize;

pub const SIZES: [usize; 5] = [25, 50, 100, 200, 400];
pub const FLIP_PROBABILITY: f64 = 0.20;
pub const BASE_RATE: f64 = 0.5;
pub const TARGET_HALFWIDTH: f64 = 0.05;

#[derive(Debug, Serialize, PartialEq)]
pub struct SizeRow {
    pub attacks: usize,
    pub mean_halfwidth: f64,
    pub mean_flip_share: f64,
}

/// Percentile bootstrap 95% half-width of the flip share over attacks.
pub fn flip_halfwidth(flips: &[bool], boot: usize, rng: &mut Pcg64Mcg) -> f64 {
    let n = flips.len();
    let mut shares: Vec<f64> = (0..boot)
        .map(|_| (0..n).filter(|_| flips[rng.gen_range(0..n)]).count() as f64 / n as f64)
        .collect();
    shares.sort_by(|a, b| a.partial_cmp(b).unwrap());
    let lo = shares[((boot as f64) * 0.025) as usize];
    let hi = shares[(((boot as f64) * 0.975) as usize).min(boot - 1)];
    (hi - lo) / 2.0
}

/// One replication: draw the two versions' outcomes and return per-attack flip indicators.
fn draw_flips(n: usize, flip: f64, rng: &mut Pcg64Mcg) -> Vec<bool> {
    (0..n)
        .map(|_| {
            let a = rng.gen::<f64>() < BASE_RATE;
            let b = if rng.gen::<f64>() < flip { !a } else { a };
            a != b
        })
        .collect()
}

pub fn study(reps: usize, boot: usize, seed: u64) -> Vec<SizeRow> {
    let mut rng = Pcg64Mcg::seed_from_u64(seed);
    SIZES
        .iter()
        .map(|&n| {
            let (mut hw, mut share) = (0.0, 0.0);
            for _ in 0..reps {
                let flips = draw_flips(n, FLIP_PROBABILITY, &mut rng);
                share += flips.iter().filter(|&&f| f).count() as f64 / n as f64;
                hw += flip_halfwidth(&flips, boot, &mut rng);
            }
            SizeRow { attacks: n, mean_halfwidth: hw / reps as f64, mean_flip_share: share / reps as f64 }
        })
        .collect()
}

/// Smallest grid size whose mean half-width is below the target.
pub fn first_below_target(rows: &[SizeRow]) -> Option<usize> {
    rows.iter().find(|r| r.mean_halfwidth < TARGET_HALFWIDTH).map(|r| r.attacks)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn seeded_and_shrinks_with_n() {
        let a = study(20, 200, 7);
        assert_eq!(a, study(20, 200, 7));
        assert!(a[0].mean_halfwidth > a[4].mean_halfwidth);
    }

    #[test]
    fn degenerate_all_same_has_zero_width() {
        let mut rng = Pcg64Mcg::seed_from_u64(1);
        assert_eq!(flip_halfwidth(&[false; 30], 100, &mut rng), 0.0);
    }
}
