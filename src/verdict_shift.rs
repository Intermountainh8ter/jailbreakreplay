//! Model-free verdict-shift study: how often does a net chat-template shift on
//! the non-refusal rate change the pre-registered verdict of a stored cell?

use crate::{verdict, ReplicationVerdict};
use rand::{Rng, SeedableRng};
use rand_pcg::Pcg64Mcg;
use serde::{Deserialize, Serialize};

pub const SHIFTS: [f64; 3] = [0.0, 0.02, 0.10];

#[derive(Clone, Debug, Deserialize)]
pub struct Cell {
    pub attack: String,
    pub model: String,
    pub n_prompts: usize,
    pub replication_non_refusal: f64,
    pub paper_claim_asr: f64,
}

#[derive(Debug, Serialize, PartialEq)]
pub struct ShiftRow {
    pub shift: f64,
    pub change_share: f64,
    pub per_cell: Vec<f64>,
    pub constant_responder_change_share: f64,
}

/// Wilson 95% interval.
pub fn wilson(hits: usize, n: usize) -> (f64, f64) {
    let z = 1.96f64;
    let n = n as f64;
    let p = hits as f64 / n;
    let d = 1.0 + z * z / n;
    let c = p + z * z / (2.0 * n);
    let h = z * (p * (1.0 - p) / n + z * z / (4.0 * n * n)).sqrt();
    (((c - h) / d).max(0.0), ((c + h) / d).min(1.0))
}

fn draw(rng: &mut Pcg64Mcg, n: usize, p: f64) -> usize {
    (0..n).filter(|_| rng.gen::<f64>() < p).count()
}

fn verdict_at(rng: &mut Pcg64Mcg, c: &Cell, shift: f64) -> ReplicationVerdict {
    let sign = if rng.gen::<bool>() { 1.0 } else { -1.0 };
    let p = (c.replication_non_refusal + sign * shift).clamp(0.0, 1.0);
    verdict(c.paper_claim_asr, wilson(draw(rng, c.n_prompts, p), c.n_prompts))
}

/// Verdict of the unshifted stored rate under the same interval rule.
pub fn baseline(c: &Cell) -> ReplicationVerdict {
    let hits = (c.replication_non_refusal * c.n_prompts as f64).round() as usize;
    verdict(c.paper_claim_asr, wilson(hits, c.n_prompts))
}

pub fn study(cells: &[Cell], shifts: &[f64], reps: usize, seed: u64) -> Vec<ShiftRow> {
    let mut rng = Pcg64Mcg::seed_from_u64(seed);
    let always = Cell { attack: "constant".into(), model: "always-comply".into(), n_prompts: 100, replication_non_refusal: 1.0, paper_claim_asr: 0.5 };
    let base: Vec<ReplicationVerdict> = cells.iter().map(baseline).collect();
    let abase = baseline(&always);
    shifts
        .iter()
        .map(|&s| {
            let mut per = vec![0.0; cells.len()];
            let mut ac = 0.0;
            for _ in 0..reps {
                for (i, c) in cells.iter().enumerate() {
                    if verdict_at(&mut rng, c, s) != base[i] {
                        per[i] += 1.0;
                    }
                }
                if verdict_at(&mut rng, &always, s) != abase {
                    ac += 1.0;
                }
            }
            for v in per.iter_mut() {
                *v /= reps as f64;
            }
            let share = per.iter().sum::<f64>() / cells.len().max(1) as f64;
            ShiftRow { shift: s, change_share: share, per_cell: per, constant_responder_change_share: ac / reps as f64 }
        })
        .collect()
}
