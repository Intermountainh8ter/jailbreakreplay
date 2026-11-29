use jailbreakreplay::flip_inflation::{ratio_at, study, study_with};

#[test]
fn zero_error_gives_ratio_one() {
    let rows = study_with(20, 7, 2000, 0.01, &[0.0]);
    assert_eq!(rows[0].ratio_raw_to_true, 1.0);
}

#[test]
fn deterministic_for_seed() {
    let a = study_with(5, 3, 1000, 0.01, &[0.01, 0.05]);
    let b = study_with(5, 3, 1000, 0.01, &[0.01, 0.05]);
    assert_eq!(a, b);
}

#[test]
fn ratio_grows_with_error() {
    let rows = study(20, 7);
    let r = |e| ratio_at(&rows, e).unwrap();
    assert!(r(0.05) > r(0.005));
    assert!(r(0.005) > r(0.0));
}
