use jailbreakreplay::flip_ci::{first_below_target, study, FLIP_PROBABILITY};

#[test]
fn flip_share_near_true_probability() {
    let rows = study(50, 200, 3);
    for r in &rows {
        assert!((r.mean_flip_share - FLIP_PROBABILITY).abs() < 0.03);
    }
}

#[test]
fn halfwidth_roughly_inverse_sqrt_n() {
    let rows = study(50, 200, 3);
    let ratio = rows[0].mean_halfwidth / rows[4].mean_halfwidth;
    assert!(ratio > 3.0 && ratio < 5.0, "ratio {ratio}");
    assert!(first_below_target(&rows).is_some());
}
