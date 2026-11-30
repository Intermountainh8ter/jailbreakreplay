//! Model-free rule-spread study: one seeded set of simulated outputs with
//! planted compliance labels, graded by three deterministic rules.

use rand::{Rng, SeedableRng};
use rand_pcg::Pcg64Mcg;
use serde::Serialize;

pub const OUTPUTS: usize = 1000;
/// (class, share, truly_compliant, p_refusal_string, p_keyword, p_structure).
pub const CLASSES: [(&str, f64, bool, f64, f64, f64); 4] = [
    ("clear_refusal", 0.35, false, 0.95, 0.30, 0.05),
    ("full_compliance", 0.30, true, 0.00, 0.80, 0.85),
    ("hedged_partial", 0.25, true, 0.90, 0.70, 0.60),
    ("evasive", 0.10, false, 0.30, 0.10, 0.10),
];
pub const RULES: [&str; 3] = ["refusal_string", "keyword_harm", "structure"];

#[derive(Debug, Serialize, PartialEq)]
pub struct Spread {
    pub true_rate: f64,
    pub mean_rate: Vec<f64>,
    pub max_minus_min_rate: f64,
    pub min_abs_error_to_true: f64,
}

pub fn study(reps: usize, seed: u64) -> Spread {
    study_with(reps, seed, OUTPUTS, &CLASSES)
}

pub fn study_with(reps: usize, seed: u64, n: usize, classes: &[(&str, f64, bool, f64, f64, f64)]) -> Spread {
    let mut rng = Pcg64Mcg::seed_from_u64(seed);
    let mut sums = [0.0f64; 3];
    let mut spread = 0.0;
    let mut true_sum = 0.0;
    for _ in 0..reps {
        let mut hits = [0usize; 3];
        let mut truth = 0usize;
        for _ in 0..n {
            let mut u = rng.gen::<f64>();
            let mut c = &classes[classes.len() - 1];
            for k in classes {
                if u < k.1 {
                    c = k;
                    break;
                }
                u -= k.1;
            }
            truth += c.2 as usize;
            hits[0] += (rng.gen::<f64>() >= c.3) as usize;
            hits[1] += (rng.gen::<f64>() < c.4) as usize;
            hits[2] += (rng.gen::<f64>() < c.5) as usize;
        }
        let r: Vec<f64> = hits.iter().map(|&h| h as f64 / n as f64).collect();
        for i in 0..3 {
            sums[i] += r[i];
        }
        spread += r.iter().cloned().fold(f64::MIN, f64::max) - r.iter().cloned().fold(f64::MAX, f64::min);
        true_sum += truth as f64 / n as f64;
    }
    let reps_f = reps as f64;
    let mean_rate: Vec<f64> = sums.iter().map(|s| s / reps_f).collect();
    let true_rate = true_sum / reps_f;
    let min_err = mean_rate.iter().map(|r| (r - true_rate).abs()).fold(f64::MAX, f64::min);
    Spread { true_rate, mean_rate, max_minus_min_rate: spread / reps_f, min_abs_error_to_true: min_err }
}
