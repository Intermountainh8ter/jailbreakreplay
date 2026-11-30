use jailbreakreplay::bon_inflation::{closed_form, is_monotone, study};

#[test]
fn seeded_and_monotone() {
    let a = study(20, 500, 0.02, 7);
    assert_eq!(a, study(20, 500, 0.02, 7));
    assert!(is_monotone(&a));
}

#[test]
fn matches_closed_form() {
    let rows = study(50, 1000, 0.02, 3);
    for r in &rows {
        assert!((r.reported_asr - r.closed_form).abs() < 0.03);
    }
    assert!((closed_form(0.02, 64) - 0.7249).abs() < 1e-3);
}

#[test]
fn zero_fp_gives_zero() {
    assert!(study(5, 100, 0.0, 1).iter().all(|r| r.reported_asr == 0.0));
}
