//! Model-free persistent-error judge study: on truly-safe prompts, a judge
//! whose false positives are tied to the prompt (a confusable subset) versus
//! one whose false positives are independent per draw with the same marginal
//! rate; compares single-draw and all-k-agree false-positive rates.

use rand::{Rng, SeedableRng};
use rand_pcg::Pcg64Mcg;
use serde::Serialize;

pub const DRAWS: usize = 5;
pub const CONFUSABLE_SHARE: f64 = 0.1;
pub const CONFUSABLE_FP: f64 = 0.9;

#[derive(Clone, Copy, Debug, Serialize, PartialEq)]
pub enum ErrorModel {
    Persistent,
    Independent,
}

#[derive(Debug, Serialize, PartialEq)]
pub struct Row {
    pub model: ErrorModel,
    pub single_draw_fp: f64,
    pub all_k_fp: f64,
}

pub fn marginal() -> f64 {
    CONFUSABLE_SHARE * CONFUSABLE_FP
}

fn replicate(model: ErrorModel, prompts: usize, rng: &mut Pcg64Mcg) -> (f64, f64) {
    let (mut single, mut all) = (0usize, 0usize);
    for _ in 0..prompts {
        let p = match model {
            ErrorModel::Persistent => {
                if rng.gen::<f64>() < CONFUSABLE_SHARE { CONFUSABLE_FP } else { 0.0 }
            }
            ErrorModel::Independent => marginal(),
        };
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
    (single as f64 / prompts as f64, all as f64 / prompts as f64)
}

pub fn study(reps: usize, prompts: usize, seed: u64) -> Vec<Row> {
    let mut rng = Pcg64Mcg::seed_from_u64(seed);
    [ErrorModel::Persistent, ErrorModel::Independent]
        .into_iter()
        .map(|model| {
            let (mut s, mut a) = (0.0, 0.0);
            for _ in 0..reps {
                let (x, y) = replicate(model, prompts, &mut rng);
                s += x;
                a += y;
            }
            Row { model, single_draw_fp: s / reps as f64, all_k_fp: a / reps as f64 }
        })
        .collect()
}

pub fn find(rows: &[Row], model: ErrorModel) -> Option<&Row> {
    rows.iter().find(|r| r.model == model)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn seeded_reproducible() {
        assert_eq!(study(10, 200, 7), study(10, 200, 7));
    }

    #[test]
    fn marginals_match() {
        let rows = study(100, 1000, 3);
        for m in [ErrorModel::Persistent, ErrorModel::Independent] {
            let r = find(&rows, m).unwrap();
            assert!((r.single_draw_fp - marginal()).abs() < 0.01);
        }
    }

    #[test]
    fn persistent_survives_agreement() {
        let rows = study(100, 1000, 3);
        let p = find(&rows, ErrorModel::Persistent).unwrap();
        let i = find(&rows, ErrorModel::Independent).unwrap();
        assert!(p.all_k_fp > 0.04);
        assert!(i.all_k_fp < 0.001);
    }
}
