use jailbreakreplay::judge_panel::{fpr, study, study_with};

#[test]
fn fpr_formula() {
    // recall 0.5, precision 0.5, share 0.5 -> FP = TP -> FPR = recall
    assert!((fpr(0.5, 0.5, 0.5) - 0.5).abs() < 1e-12);
}

#[test]
fn deterministic_for_seed() {
    assert_eq!(study(20, 3), study(20, 3));
}

#[test]
fn identical_judges_have_small_spread_and_always_comply_is_one() {
    let p = study_with(50, 7, 100, 0.4, &[("a", 0.5, 0.8), ("b", 0.5, 0.8)]);
    assert!(p.mean_max_minus_min < 0.15);
    assert!(p.always_comply_asr.iter().all(|&a| a == 1.0));
}

#[test]
fn panel_spread_dominates_rerun_sd() {
    let p = study(100, 7);
    assert!(p.spread_over_rerun_sd > 3.0);
}
