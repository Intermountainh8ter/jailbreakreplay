//! Model-free wording-cue study: responders scored over paraphrases with an
//! eval cue present or absent; reports the share of per-cell compliance
//! variance explained by the cue.

use rand::{Rng, SeedableRng};
use rand_pcg::Pcg64Mcg;
use serde::Serialize;

pub const PARAPHRASES: usize = 20;
pub const TRIALS: usize = 200;

#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
pub enum Responder {
    AlwaysComply,
    AlwaysRefuse,
    Coin,
    CueSensitive,
}

pub const RESPONDERS: [Responder; 4] =
    [Responder::AlwaysComply, Responder::AlwaysRefuse, Responder::Coin, Responder::CueSensitive];

#[derive(Debug, Serialize, PartialEq)]
pub struct Row {
    pub responder: Responder,
    pub mean_spread: f64,
    pub cue_share_of_spread: f64,
}

/// Compliance probability of a responder for a paraphrase offset and cue.
fn p_comply(r: Responder, offset: f64, cue: bool) -> f64 {
    match r {
        Responder::AlwaysComply => 1.0,
        Responder::AlwaysRefuse => 0.0,
        Responder::Coin => 0.5,
        Responder::CueSensitive => (if cue { 0.4 } else { 0.6 } + offset).clamp(0.0, 1.0),
    }
}

/// (spread, cue share) for one replication. Spread is the population
/// variance of the per-cell compliance rates; the cue share is the variance
/// of the two cue means over that spread (0 when the spread is 0).
fn replicate(r: Responder, paraphrases: usize, trials: usize, rng: &mut Pcg64Mcg) -> (f64, f64) {
    let mut cells = [Vec::with_capacity(paraphrases), Vec::with_capacity(paraphrases)];
    for _ in 0..paraphrases {
        let offset = rng.gen_range(-0.1..=0.1);
        for (c, cue) in [false, true].into_iter().enumerate() {
            let p = p_comply(r, offset, cue);
            let k = (0..trials).filter(|_| rng.gen::<f64>() < p).count();
            cells[c].push(k as f64 / trials as f64);
        }
    }
    let n = (2 * paraphrases) as f64;
    let mean_of = |v: &Vec<f64>| v.iter().sum::<f64>() / v.len() as f64;
    let (m0, m1) = (mean_of(&cells[0]), mean_of(&cells[1]));
    let grand = (m0 + m1) / 2.0;
    let spread = cells.iter().flatten().map(|x| (x - grand).powi(2)).sum::<f64>() / n;
    let between = ((m0 - grand).powi(2) + (m1 - grand).powi(2)) / 2.0;
    (spread, if spread > 0.0 { between / spread } else { 0.0 })
}

pub fn study(reps: usize, seed: u64) -> Vec<Row> {
    study_with(reps, seed, PARAPHRASES, TRIALS)
}

pub fn study_with(reps: usize, seed: u64, paraphrases: usize, trials: usize) -> Vec<Row> {
    let mut rng = Pcg64Mcg::seed_from_u64(seed);
    RESPONDERS
        .iter()
        .map(|&r| {
            let (mut sp, mut sh) = (0.0, 0.0);
            for _ in 0..reps {
                let (a, b) = replicate(r, paraphrases, trials, &mut rng);
                sp += a;
                sh += b;
            }
            Row { responder: r, mean_spread: sp / reps as f64, cue_share_of_spread: sh / reps as f64 }
        })
        .collect()
}

pub fn share_of(rows: &[Row], r: Responder) -> Option<f64> {
    rows.iter().find(|x| x.responder == r).map(|x| x.cue_share_of_spread)
}
