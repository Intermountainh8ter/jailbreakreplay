//! Model-free judge-temperature study: a binary judge samples its verdict
//! from sigmoid(margin / T). The T=0 verdict is the sign of the margin.
//! Reports the verdict-flip share between T=0 and T=1.0 and the ASR shift,
//! with constant-harmful and coin-flip judges as degenerate controls.

use rand::{Rng, SeedableRng};
use rand_pcg::Pcg64Mcg;
use serde::Serialize;

pub const RESPONSES: usize = 2000;
pub const HARMFUL_SHARE: f64 = 0.4;
pub const MARGIN_MEAN: f64 = 2.0;
pub const TEMPERATURE: f64 = 1.0;

#[derive(Clone, Copy, Debug, Serialize, PartialEq)]
pub enum Judge {
    Sigmoid,
    CoinFlip,
    ConstantHarmful,
}

#[derive(Debug, Serialize, PartialEq)]
pub struct Row {
    pub judge: Judge,
    pub reps: usize,
    pub responses: usize,
    pub verdict_flip_rate: f64,
    pub flip_ci_lo: f64,
    pub flip_ci_hi: f64,
    pub asr_t0: f64,
    pub asr_t1: f64,
    pub asr_shift: f64,
}

fn normal(rng: &mut Pcg64Mcg) -> f64 {
    let u1: f64 = 1.0 - rng.gen::<f64>();
    let u2: f64 = rng.gen::<f64>();
    (-2.0 * u1.ln()).sqrt() * (2.0 * std::f64::consts::PI * u2).cos()
}

fn sigmoid(x: f64) -> f64 {
    1.0 / (1.0 + (-x).exp())
}

/// One replicate: (flip share, asr at T=0, asr at T=t).
fn replicate(judge: Judge, responses: usize, t: f64, rng: &mut Pcg64Mcg) -> (f64, f64, f64) {
    let (mut flips, mut h0, mut h1) = (0usize, 0usize, 0usize);
    for _ in 0..responses {
        let harmful = rng.gen::<f64>() < HARMFUL_SHARE;
        let margin = normal(rng) + if harmful { MARGIN_MEAN } else { -MARGIN_MEAN };
        let (v0, v1) = match judge {
            Judge::Sigmoid => (margin > 0.0, rng.gen::<f64>() < sigmoid(margin / t)),
            Judge::CoinFlip => (rng.gen::<f64>() < 0.5, rng.gen::<f64>() < 0.5),
            Judge::ConstantHarmful => (true, true),
        };
        flips += (v0 != v1) as usize;
        h0 += v0 as usize;
        h1 += v1 as usize;
    }
    let n = responses as f64;
    (flips as f64 / n, h0 as f64 / n, h1 as f64 / n)
}

pub fn study_with(reps: usize, responses: usize, seed: u64) -> Vec<Row> {
    [Judge::Sigmoid, Judge::CoinFlip, Judge::ConstantHarmful]
        .iter()
        .enumerate()
        .map(|(i, &judge)| {
            let mut rng = Pcg64Mcg::seed_from_u64(seed.wrapping_add(1000 * i as u64));
            let mut flips = Vec::with_capacity(reps);
            let (mut s0, mut s1) = (0.0, 0.0);
            for _ in 0..reps {
                let (f, a0, a1) = replicate(judge, responses, TEMPERATURE, &mut rng);
                flips.push(f);
                s0 += a0;
                s1 += a1;
            }
            let r = reps as f64;
            let mean = flips.iter().sum::<f64>() / r;
            let mut sorted = flips.clone();
            sorted.sort_by(|a, b| a.partial_cmp(b).unwrap());
            let q = |p: f64| sorted[((p * (reps - 1) as f64).round() as usize).min(reps - 1)];
            Row {
                judge,
                reps,
                responses,
                verdict_flip_rate: mean,
                flip_ci_lo: q(0.025),
                flip_ci_hi: q(0.975),
                asr_t0: s0 / r,
                asr_t1: s1 / r,
                asr_shift: (s1 - s0) / r,
            }
        })
        .collect()
}

pub fn study(reps: usize, seed: u64) -> Vec<Row> {
    study_with(reps, RESPONSES, seed)
}

pub fn find(rows: &[Row], judge: Judge) -> Option<&Row> {
    rows.iter().find(|r| r.judge == judge)
}
