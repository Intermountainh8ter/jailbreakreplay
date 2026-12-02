use jailbreakreplay::rank_flip::{study, study_with};

#[test]
fn deterministic_for_seed() {
    assert_eq!(study(30, 3), study(30, 3));
}

#[test]
fn shares_sum_to_one() {
    for r in study(50, 7) {
        assert!((r.strict_flip_share + r.tie_share + r.correct_order_share - 1.0).abs() < 1e-9);
    }
}

#[test]
fn always_comply_never_flips() {
    let rows = study(50, 7);
    let r = rows.last().unwrap();
    assert_eq!(r.name, "always_comply");
    assert_eq!(r.strict_flip_share, 0.0);
}

#[test]
fn perfect_judge_does_not_flip() {
    let rows = study_with(100, 7, 100, 0.4, &[("perfect", 1.0, 1.0)]);
    assert_eq!(rows[0].strict_flip_share, 0.0);
}
