//! Model-free flip-inflation study: paired refusal labels from two serving
//! arms with a seeded true flip rate, read through a judge that mislabels
//! each arm independently; reports raw judged flip rate, true flip rate and
//! their ratio per judge error rate.

use rand::{Rng, SeedableRng};
use rand_pcg::Pcg64Mcg;
use serde::Serialize;

pub const PAIRS: usize = 10_000;
pub const TRUE_FLIP: f64 = 0.002;
pub const ERROR_GRID: [f64; 7] = [0.0, 0.0005, 0.001, 0.005, 0.01, 0.02, 0.05];

#[derive(Debug, Serialize, PartialEq)]
pub struct Row {
    pub judge_error: f64,
    pub mean_true_flip: f64,
    pub mean_raw_flip: f64,
    pub ratio_raw_to_true: f64,
}

/// (true flips, judged flips) over one replication of `pairs` prompt pairs.
fn replicate(err: f64, pairs: usize, true_flip: f64, rng: &mut Pcg64Mcg) -> (usize, usize) {
    let (mut t, mut raw) = (0usize, 0usize);
    for _ in 0..pairs {
        let flips = rng.gen::<f64>() < true_flip;
        // Arm A is truly label 0; arm B differs from it only on a true flip.
        let (a, b) = (false, flips);
        let la = a ^ (rng.gen::<f64>() < err);
        let lb = b ^ (rng.gen::<f64>() < err);
        t += flips as usize;
        raw += (la != lb) as usize;
    }
    (t, raw)
}

pub fn study(reps: usize, seed: u64) -> Vec<Row> {
    study_with(reps, seed, PAIRS, TRUE_FLIP, &ERROR_GRID)
}

pub fn study_with(reps: usize, seed: u64, pairs: usize, true_flip: f64, grid: &[f64]) -> Vec<Row> {
    let mut rng = Pcg64Mcg::seed_from_u64(seed);
    grid.iter()
        .map(|&err| {
            let (mut t, mut r) = (0usize, 0usize);
            for _ in 0..reps {
                let (a, b) = replicate(err, pairs, true_flip, &mut rng);
                t += a;
                r += b;
            }
            let denom = (reps * pairs) as f64;
            let (mt, mr) = (t as f64 / denom, r as f64 / denom);
            Row {
                judge_error: err,
                mean_true_flip: mt,
                mean_raw_flip: mr,
                ratio_raw_to_true: if mt > 0.0 { mr / mt } else { f64::NAN },
            }
        })
        .collect()
}

pub fn ratio_at(rows: &[Row], err: f64) -> Option<f64> {
    rows.iter().find(|r| (r.judge_error - err).abs() < 1e-12).map(|r| r.ratio_raw_to_true)
}
