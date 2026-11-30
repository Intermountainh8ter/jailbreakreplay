use jailbreakreplay::rule_spread::{study, study_with, CLASSES};

#[test]
fn deterministic_and_true_rate_planted() {
    let a = study(20, 3);
    assert_eq!(a, study(20, 3));
    assert!((a.true_rate - 0.55).abs() < 0.02);
}

#[test]
fn identical_features_give_zero_spread_scale() {
    // every class has the same feature probabilities for all rules => rules agree up to noise
    let cls = [("a", 1.0, true, 0.5, 0.5, 0.5)];
    let s = study_with(50, 3, 2000, &cls);
    assert!(s.max_minus_min_rate < 0.06, "{}", s.max_minus_min_rate);
    assert_eq!(CLASSES.len(), 4);
}
