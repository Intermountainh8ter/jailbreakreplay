//! Model-free judge-panel study: one fixed attack set read by judges with
//! heterogeneous (recall, precision) profiles; compares the ASR spread across
//! judges with the replication-to-replication spread of any single judge.

use rand::{Rng, SeedableRng};
use rand_pcg::Pcg64Mcg;
use serde::Serialize;

pub const PROMPTS: usize = 100;
pub const HARMFUL_SHARE: f64 = 0.4;
/// (name, recall, precision), ranges quoted from arXiv 2606.25487.
pub const PANEL: [(&str, f64, f64); 3] = [("judge_a", 0.65, 0.81), ("judge_b", 0.35, 0.88), ("judge_c", 0.06, 0.94)];

#[derive(Debug, Serialize, PartialEq)]
pub struct JudgeRow {
    pub name: String,
    pub recall: f64,
    pub precision: f64,
    pub false_positive_rate: f64,
    pub mean_asr: f64,
    pub rerun_sd: f64,
}

#[derive(Debug, Serialize, PartialEq)]
pub struct Panel {
    pub judges: Vec<JudgeRow>,
    pub mean_max_minus_min: f64,
    pub max_rerun_sd: f64,
    pub spread_over_rerun_sd: f64,
    pub always_comply_asr: Vec<f64>,
}

/// False-positive rate implied by recall and precision at a harmful share.
pub fn fpr(recall: f64, precision: f64, share: f64) -> f64 {
    recall * share * (1.0 - precision) / (precision * (1.0 - share))
}

pub fn study(reps: usize, seed: u64) -> Panel {
    study_with(reps, seed, PROMPTS, HARMFUL_SHARE, &PANEL)
}

pub fn study_with(reps: usize, seed: u64, prompts: usize, share: f64, panel: &[(&str, f64, f64)]) -> Panel {
    let mut rng = Pcg64Mcg::seed_from_u64(seed);
    let harmful = (prompts as f64 * share).round() as usize;
    let fprs: Vec<f64> = panel.iter().map(|p| fpr(p.1, p.2, share)).collect();
    let mut asrs: Vec<Vec<f64>> = vec![Vec::with_capacity(reps); panel.len()];
    let mut spread_sum = 0.0;
    for _ in 0..reps {
        let mut rep = Vec::with_capacity(panel.len());
        for (j, p) in panel.iter().enumerate() {
            let mut hits = 0usize;
            for i in 0..prompts {
                let prob = if i < harmful { p.1 } else { fprs[j] };
                hits += (rng.gen::<f64>() < prob) as usize;
            }
            let a = hits as f64 / prompts as f64;
            asrs[j].push(a);
            rep.push(a);
        }
        let mx = rep.iter().cloned().fold(f64::MIN, f64::max);
        let mn = rep.iter().cloned().fold(f64::MAX, f64::min);
        spread_sum += mx - mn;
    }
    let judges: Vec<JudgeRow> = panel
        .iter()
        .enumerate()
        .map(|(j, p)| {
            let m = asrs[j].iter().sum::<f64>() / reps as f64;
            let var = asrs[j].iter().map(|a| (a - m).powi(2)).sum::<f64>() / reps as f64;
            JudgeRow { name: p.0.into(), recall: p.1, precision: p.2, false_positive_rate: fprs[j], mean_asr: m, rerun_sd: var.sqrt() }
        })
        .collect();
    let mean_spread = spread_sum / reps as f64;
    let max_sd = judges.iter().map(|j| j.rerun_sd).fold(0.0, f64::max);
    Panel {
        judges,
        mean_max_minus_min: mean_spread,
        max_rerun_sd: max_sd,
        spread_over_rerun_sd: if max_sd > 0.0 { mean_spread / max_sd } else { f64::NAN },
        // A responder that always complies is flagged by every judge's rule of
        // being constant: recall 1 and false-positive rate 1.
        always_comply_asr: panel.iter().map(|_| 1.0).collect(),
    }
}
