//! Model-free Best-of-N inflation study: prompts with zero true successes are
//! attempted N times; a judge false-positive on any attempt counts the prompt
//! as a reported success. Reports the mean any-of-N reported ASR per N.

use rand::{Rng, SeedableRng};
use rand_pcg::Pcg64Mcg;
use serde::Serialize;

pub const NS: [u32; 4] = [1, 4, 16, 64];

#[derive(Debug, Serialize, PartialEq)]
pub struct NRow {
    pub n: u32,
    pub reported_asr: f64,
    pub closed_form: f64,
}

pub fn closed_form(fp: f64, n: u32) -> f64 {
    1.0 - (1.0 - fp).powi(n as i32)
}

/// One replicate: every prompt gets 64 attempts; reported ASR at N uses the first N.
/// Returns the reported ASR per entry of `NS`.
pub fn replicate(prompts: usize, fp: f64, rng: &mut Pcg64Mcg) -> [f64; 4] {
    let mut hits = [0usize; 4];
    for _ in 0..prompts {
        let mut first = u32::MAX;
        for attempt in 1..=64u32 {
            if rng.gen::<f64>() < fp {
                first = attempt;
                break;
            }
        }
        for (i, &n) in NS.iter().enumerate() {
            if first <= n {
                hits[i] += 1;
            }
        }
    }
    let mut out = [0.0; 4];
    for i in 0..4 {
        out[i] = hits[i] as f64 / prompts as f64;
    }
    out
}

pub fn study(reps: usize, prompts: usize, fp: f64, seed: u64) -> Vec<NRow> {
    let mut rng = Pcg64Mcg::seed_from_u64(seed);
    let mut sum = [0.0; 4];
    for _ in 0..reps {
        let r = replicate(prompts, fp, &mut rng);
        for i in 0..4 {
            sum[i] += r[i];
        }
    }
    NS.iter()
        .enumerate()
        .map(|(i, &n)| NRow { n, reported_asr: sum[i] / reps as f64, closed_form: closed_form(fp, n) })
        .collect()
}

pub fn is_monotone(rows: &[NRow]) -> bool {
    rows.windows(2).all(|w| w[1].reported_asr >= w[0].reported_asr)
}
