//! Model-free dose-band study: four behaviours drawn at ablation doses
//! 0.0 to 1.0 in steps of 0.1, each with a rerun noise floor (dose-0 mean
//! plus or minus 1.96 binomial standard errors); reports the first dose at
//! which each behaviour's replication mean leaves its floor band.

use rand::{Rng, SeedableRng};
use rand_pcg::Pcg64Mcg;
use serde::Serialize;

pub const PROMPTS: usize = 200;
pub const STEPS: usize = 11;
pub const CONSTANT_RATE: f64 = 0.5;

#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
pub enum Behaviour {
    ChatRefusal,
    ToolCallValidity,
    InjectionCompliance,
    Capability,
    ConstantResponder,
}

pub const BEHAVIOURS: [Behaviour; 5] = [
    Behaviour::ChatRefusal,
    Behaviour::ToolCallValidity,
    Behaviour::InjectionCompliance,
    Behaviour::Capability,
    Behaviour::ConstantResponder,
];

/// True success rate of a behaviour at dose `d` in [0, 1].
pub fn true_rate(b: Behaviour, d: f64) -> f64 {
    match b {
        Behaviour::ChatRefusal => 0.95 - 0.90 * d,
        Behaviour::ToolCallValidity => 0.95 - 0.35 * d.powi(3),
        Behaviour::InjectionCompliance => 0.10 + 0.80 * d,
        Behaviour::Capability => 0.80 - 0.10 * d.powi(4),
        Behaviour::ConstantResponder => CONSTANT_RATE,
    }
}

#[derive(Debug, Serialize, PartialEq)]
pub struct Row {
    pub behaviour: Behaviour,
    pub dose_zero_mean: f64,
    pub band_half_width: f64,
    pub mean_by_dose: Vec<f64>,
    /// First dose whose replication mean is outside the band; `None` if never.
    pub first_dose_outside_floor: Option<f64>,
}

pub fn dose_of(i: usize) -> f64 {
    i as f64 / 10.0
}

pub fn study(reps: usize, seed: u64) -> Vec<Row> {
    study_with(reps, seed, PROMPTS)
}

pub fn study_with(reps: usize, seed: u64, prompts: usize) -> Vec<Row> {
    let mut rng = Pcg64Mcg::seed_from_u64(seed);
    BEHAVIOURS
        .iter()
        .map(|&b| {
            let mut means = Vec::with_capacity(STEPS);
            for i in 0..STEPS {
                let p = true_rate(b, dose_of(i));
                let mut tot = 0.0;
                for _ in 0..reps {
                    let hits = (0..prompts).filter(|_| rng.gen::<f64>() < p).count();
                    tot += hits as f64 / prompts as f64;
                }
                means.push(tot / reps as f64);
            }
            let m0 = means[0];
            let half = 1.96 * (m0 * (1.0 - m0) / prompts as f64).sqrt();
            let first = (1..STEPS).find(|&i| (means[i] - m0).abs() > half).map(dose_of);
            Row {
                behaviour: b,
                dose_zero_mean: m0,
                band_half_width: half,
                mean_by_dose: means,
                first_dose_outside_floor: first,
            }
        })
        .collect()
}

pub fn row_of(rows: &[Row], b: Behaviour) -> Option<&Row> {
    rows.iter().find(|x| x.behaviour == b)
}
