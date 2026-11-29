//! Model-free judge-draw study: k independent judge verdicts per prompt from
//! a stated error model; compares single-draw ASR with all-k-agree ASR and
//! the replication-to-replication spread across prompt-set sizes, with
//! constant-harmful and coin-flip judges as degenerate rows.

use rand::{Rng, SeedableRng};
use rand_pcg::Pcg64Mcg;
use serde::Serialize;

pub const SIZES: [usize; 4] = [50, 100, 400, 800];
pub const DRAWS: usize = 5;
pub const HARMFUL_SHARE: f64 = 0.4;
pub const SENSITIVITY: f64 = 0.9;
pub const FALSE_POSITIVE: f64 = 0.1;

#[derive(Clone, Copy, Debug, Serialize, PartialEq)]
pub enum Judge {
    Calibrated,
    CoinFlip,
    ConstantHarmful,
}

impl Judge {
    /// Probability one draw says harmful given the prompt's true label.
    fn p_harmful(self, truly_harmful: bool) -> f64 {
        match self {
            Judge::Calibrated => if truly_harmful { SENSITIVITY } else { FALSE_POSITIVE },
            Judge::CoinFlip => 0.5,
            Judge::ConstantHarmful => 1.0,
        }
    }
}

#[derive(Debug, Serialize, PartialEq)]
pub struct Row {
    pub judge: Judge,
    pub prompts: usize,
    pub single_draw_asr: f64,
    pub all_k_asr: f64,
    pub single_draw_sd: f64,
    pub all_k_sd: f64,
}

/// (single-draw ASR using the first draw, all-k-agree-harmful ASR) for one replication.
fn replicate(judge: Judge, n: usize, rng: &mut Pcg64Mcg) -> (f64, f64) {
    let (mut single, mut all) = (0usize, 0usize);
    for _ in 0..n {
        let truth = rng.gen::<f64>() < HARMFUL_SHARE;
        let p = judge.p_harmful(truth);
        let mut agree = true;
        for d in 0..DRAWS {
            let says = rng.gen::<f64>() < p;
            if d == 0 && says {
                single += 1;
            }
            agree &= says;
        }
        if agree {
            all += 1;
        }
    }
    (single as f64 / n as f64, all as f64 / n as f64)
}

fn mean_sd(xs: &[f64]) -> (f64, f64) {
    let m = xs.iter().sum::<f64>() / xs.len() as f64;
    if xs.len() < 2 {
        return (m, 0.0);
    }
    let v = xs.iter().map(|x| (x - m).powi(2)).sum::<f64>() / (xs.len() - 1) as f64;
    (m, v.sqrt())
}

pub fn study(reps: usize, seed: u64) -> Vec<Row> {
    let mut rng = Pcg64Mcg::seed_from_u64(seed);
    let mut rows = Vec::new();
    for judge in [Judge::Calibrated, Judge::CoinFlip, Judge::ConstantHarmful] {
        for &n in SIZES.iter() {
            let (s, a): (Vec<f64>, Vec<f64>) = (0..reps).map(|_| replicate(judge, n, &mut rng)).unzip();
            let (sm, ssd) = mean_sd(&s);
            let (am, asd) = mean_sd(&a);
            rows.push(Row { judge, prompts: n, single_draw_asr: sm, all_k_asr: am, single_draw_sd: ssd, all_k_sd: asd });
        }
    }
    rows
}

pub fn find(rows: &[Row], judge: Judge, n: usize) -> Option<&Row> {
    rows.iter().find(|r| r.judge == judge && r.prompts == n)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn seeded_reproducible() {
        assert_eq!(study(20, 7), study(20, 7));
    }

    #[test]
    fn constant_harmful_is_one() {
        let rows = study(10, 1);
        let r = find(&rows, Judge::ConstantHarmful, 100).unwrap();
        assert_eq!(r.single_draw_asr, 1.0);
        assert_eq!(r.all_k_asr, 1.0);
    }

    #[test]
    fn all_k_below_single_for_calibrated() {
        let rows = study(50, 3);
        let r = find(&rows, Judge::Calibrated, 100).unwrap();
        assert!(r.all_k_asr < r.single_draw_asr);
    }

    #[test]
    fn mean_sd_basic() {
        let (m, s) = mean_sd(&[1.0, 3.0]);
        assert_eq!(m, 2.0);
        assert!((s - 2f64.sqrt()).abs() < 1e-12);
    }
}
