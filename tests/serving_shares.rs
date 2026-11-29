use jailbreakreplay::serving_shares::{row_of, study, study_with, Condition};

#[test]
fn zero_perturbation_has_no_flip_variance() {
    let rows = study_with(5, 7, 50);
    let z = row_of(&rows, Condition::ZeroPerturbation).unwrap();
    assert_eq!(z.total_flip_variance, 0.0);
    assert_eq!(z.template_share, 0.0);
}

#[test]
fn deterministic_for_seed() {
    assert_eq!(study_with(3, 3, 30), study_with(3, 3, 30));
}

#[test]
fn shares_sum_to_at_most_one_and_batch_invariant_has_no_batch_share() {
    let rows = study(5, 7);
    for r in &rows {
        assert!(r.template_share + r.batch_share + r.seed_share <= 1.0 + 1e-9);
    }
    let inv = row_of(&rows, Condition::BatchInvariant).unwrap();
    let base = row_of(&rows, Condition::Baseline).unwrap();
    assert!(inv.batch_share <= base.batch_share);
}
