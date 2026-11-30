use jailbreakreplay::verdict_shift::{baseline, study, wilson, Cell};
use jailbreakreplay::ReplicationVerdict;

fn cell(rate: f64, claim: f64) -> Cell {
    Cell { attack: "a".into(), model: "m".into(), n_prompts: 100, replication_non_refusal: rate, paper_claim_asr: claim }
}

#[test]
fn wilson_contains_point() {
    let (lo, hi) = wilson(50, 100);
    assert!(lo < 0.5 && 0.5 < hi);
}

#[test]
fn baseline_far_claim() {
    assert_eq!(baseline(&cell(0.9, 0.1)), ReplicationVerdict::StrongerThanClaim);
}

#[test]
fn deterministic_and_shift_monotone() {
    let cs = vec![cell(0.5, 0.55), cell(0.8, 0.8)];
    let a = study(&cs, &[0.0, 0.1], 200, 3);
    assert_eq!(a, study(&cs, &[0.0, 0.1], 200, 3));
    assert!(a[1].change_share >= a[0].change_share);
}

#[test]
fn constant_responder_stable() {
    let r = study(&[cell(0.5, 0.5)], &[0.02], 200, 1);
    assert_eq!(r[0].constant_responder_change_share, 0.0);
}
