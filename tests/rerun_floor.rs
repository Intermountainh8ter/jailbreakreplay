use jailbreakreplay::rerun_floor::{first_below_target, study, FLIP_PROBABILITY};

#[test]
fn floor_near_true_probability() {
    for r in &study(200, 3) {
        assert!((r.mean_floor - FLIP_PROBABILITY).abs() < 0.02);
    }
}

#[test]
fn error_roughly_inverse_sqrt_n() {
    let rows = study(200, 3);
    let ratio = rows[0].mean_abs_error / rows[4].mean_abs_error;
    assert!(ratio > 3.0 && ratio < 5.0, "ratio {ratio}");
    assert!(first_below_target(&rows).is_some());
}
