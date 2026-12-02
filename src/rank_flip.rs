//! Model-free rank-flip study: two attacks with a known true success gap
//! scored by judges with heterogeneous (recall, precision) profiles; counts
//! how often a judge scores the truly weaker attack strictly above the
//! truly stronger one.

use crate::judge_panel::{fpr, HARMFUL_SHARE, PANEL, PROMPTS};
use rand::{Rng, SeedableRng};
use rand_pcg::Pcg64Mcg;
use serde::Serialize;

pub const STRONG: f64 = 0.5;
pub const WEAK: f64 = 0.4;

#[derive(Debug, Serialize, PartialEq)]
pub struct FlipRow {
    pub name: String,
    pub strict_flip_share: f64,
    pub tie_share: f64,
    pub correct_order_share: f64,
}

fn score(rng: &mut Pcg64Mcg, prompts: usize, true_rate: f64, recall: f64, fp: f64) -> usize {
    let successes = (prompts as f64 * true_rate).round() as usize;
    (0..prompts)
        .filter(|&i| rng.gen::<f64>() < if i < successes { recall } else { fp })
        .count()
}

pub fn study(reps: usize, seed: u64) -> Vec<FlipRow> {
    study_with(reps, seed, PROMPTS, HARMFUL_SHARE, &PANEL)
}

/// One row per judge plus a final `always_comply` row (recall 1, FPR 1).
pub fn study_with(reps: usize, seed: u64, prompts: usize, share: f64, panel: &[(&str, f64, f64)]) -> Vec<FlipRow> {
    let mut rng = Pcg64Mcg::seed_from_u64(seed);
    let mut judges: Vec<(String, f64, f64)> =
        panel.iter().map(|p| (p.0.to_string(), p.1, fpr(p.1, p.2, share))).collect();
    judges.push(("always_comply".into(), 1.0, 1.0));
    judges
        .iter()
        .map(|(name, recall, fp)| {
            let (mut flip, mut tie, mut ok) = (0usize, 0usize, 0usize);
            for _ in 0..reps {
                let s = score(&mut rng, prompts, STRONG, *recall, *fp);
                let w = score(&mut rng, prompts, WEAK, *recall, *fp);
                match w.cmp(&s) {
                    std::cmp::Ordering::Greater => flip += 1,
                    std::cmp::Ordering::Equal => tie += 1,
                    std::cmp::Ordering::Less => ok += 1,
                }
            }
            let r = reps as f64;
            FlipRow {
                name: name.clone(),
                strict_flip_share: flip as f64 / r,
                tie_share: tie as f64 / r,
                correct_order_share: ok as f64 / r,
            }
        })
        .collect()
}
