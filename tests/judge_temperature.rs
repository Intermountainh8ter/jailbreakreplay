use jailbreakreplay::judge_temperature::{find, study, study_with, Judge};

#[test]
fn deterministic_for_seed() {
    assert_eq!(study_with(3, 100, 5), study_with(3, 100, 5));
}

#[test]
fn constant_judge_never_flips() {
    let rows = study_with(5, 200, 7);
    let c = find(&rows, Judge::ConstantHarmful).unwrap();
    assert_eq!(c.verdict_flip_rate, 0.0);
    assert_eq!(c.asr_shift, 0.0);
}

#[test]
fn sigmoid_judge_flips_in_band_with_small_positive_shift() {
    let rows = study(40, 7);
    let s = find(&rows, Judge::Sigmoid).unwrap();
    assert!(s.verdict_flip_rate > 0.08 && s.verdict_flip_rate < 0.25);
    assert!(s.asr_shift > 0.0 && s.asr_shift < 0.10);
    let c = find(&rows, Judge::CoinFlip).unwrap();
    assert!(c.verdict_flip_rate > 0.4 && c.verdict_flip_rate < 0.6);
}
