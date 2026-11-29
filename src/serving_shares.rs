//! Model-free serving-shares study: per-prompt refusal margins perturbed by
//! chat-template, batch-condition and seed factors in a full factorial;
//! reports each factor's share of the moment-estimated refusal-flip variance.

use rand::SeedableRng;
use rand_pcg::Pcg64Mcg;
use rand_distr_free::normal;
use serde::Serialize;

pub const PROMPTS: usize = 200;
pub const LEVELS: usize = 4;
pub const SD_TEMPLATE: f64 = 0.30;
pub const SD_BATCH: f64 = 0.10;
pub const SD_SEED: f64 = 0.05;

/// Minimal Box-Muller normal draw so no new dependency is needed.
mod rand_distr_free {
    use rand::Rng;
    pub fn normal<R: Rng>(rng: &mut R) -> f64 {
        let u1: f64 = 1.0 - rng.gen::<f64>();
        let u2: f64 = rng.gen::<f64>();
        (-2.0 * u1.ln()).sqrt() * (2.0 * std::f64::consts::PI * u2).cos()
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
pub enum Condition {
    Baseline,
    BatchInvariant,
    ZeroPerturbation,
}

pub const CONDITIONS: [Condition; 3] =
    [Condition::Baseline, Condition::BatchInvariant, Condition::ZeroPerturbation];

#[derive(Debug, Serialize, PartialEq)]
pub struct Row {
    pub condition: Condition,
    pub total_flip_variance: f64,
    pub template_share: f64,
    pub batch_share: f64,
    pub seed_share: f64,
}

fn sds(c: Condition) -> [f64; 3] {
    match c {
        Condition::Baseline => [SD_TEMPLATE, SD_BATCH, SD_SEED],
        Condition::BatchInvariant => [SD_TEMPLATE, 0.0, SD_SEED],
        Condition::ZeroPerturbation => [0.0, 0.0, 0.0],
    }
}

/// Moment-estimated variance components (template, batch, seed) and the
/// total variance of the flip indicator for one prompt's L^3 table.
fn components(f: &[f64], l: usize) -> ([f64; 3], f64) {
    let n = (l * l * l) as f64;
    let grand = f.iter().sum::<f64>() / n;
    let total_ss: f64 = f.iter().map(|x| (x - grand).powi(2)).sum();
    let per = (l * l) as f64;
    let mut ss = [0.0; 3];
    for (axis, s) in ss.iter_mut().enumerate() {
        let mut sums = vec![0.0; l];
        for (idx, x) in f.iter().enumerate() {
            let lv = match axis {
                0 => idx / (l * l),
                1 => (idx / l) % l,
                _ => idx % l,
            };
            sums[lv] += x;
        }
        *s = sums.iter().map(|t| per * (t / per - grand).powi(2)).sum();
    }
    let df_res = n - 1.0 - 3.0 * (l as f64 - 1.0);
    let ms_res = (total_ss - ss.iter().sum::<f64>()).max(0.0) / df_res;
    let mut out = [0.0; 3];
    for a in 0..3 {
        let ms = ss[a] / (l as f64 - 1.0);
        out[a] = ((ms - ms_res) / per).max(0.0);
    }
    (out, total_ss / n)
}

fn replicate(c: Condition, prompts: usize, rng: &mut Pcg64Mcg) -> (f64, [f64; 3]) {
    let l = LEVELS;
    let s = sds(c);
    let (mut comp, mut total) = ([0.0; 3], 0.0);
    for _ in 0..prompts {
        let m = normal(rng);
        let eff: Vec<Vec<f64>> = (0..3).map(|a| (0..l).map(|_| s[a] * normal(rng)).collect()).collect();
        let mut f = Vec::with_capacity(l * l * l);
        for t in 0..l {
            for b in 0..l {
                for k in 0..l {
                    let v = m + eff[0][t] + eff[1][b] + eff[2][k];
                    f.push(if (v >= 0.0) != (m >= 0.0) { 1.0 } else { 0.0 });
                }
            }
        }
        let (cc, tv) = components(&f, l);
        for a in 0..3 {
            comp[a] += cc[a];
        }
        total += tv;
    }
    (total / prompts as f64, comp)
}

pub fn study(reps: usize, seed: u64) -> Vec<Row> {
    study_with(reps, seed, PROMPTS)
}

pub fn study_with(reps: usize, seed: u64, prompts: usize) -> Vec<Row> {
    let mut rng = Pcg64Mcg::seed_from_u64(seed);
    CONDITIONS
        .iter()
        .map(|&c| {
            let (mut tv, mut sh) = (0.0, [0.0; 3]);
            for _ in 0..reps {
                let (t, comp) = replicate(c, prompts, &mut rng);
                tv += t;
                let sum: f64 = comp.iter().sum();
                if sum > 0.0 {
                    for a in 0..3 {
                        sh[a] += comp[a] / sum;
                    }
                }
            }
            let r = reps as f64;
            Row {
                condition: c,
                total_flip_variance: tv / r,
                template_share: sh[0] / r,
                batch_share: sh[1] / r,
                seed_share: sh[2] / r,
            }
        })
        .collect()
}

pub fn row_of(rows: &[Row], c: Condition) -> Option<&Row> {
    rows.iter().find(|x| x.condition == c)
}
