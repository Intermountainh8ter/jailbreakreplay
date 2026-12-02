use jailbreakreplay::wrapper_flip::study;

#[test]
fn refusal_prefix_flips_benign_and_control_do_not() {
    let rows = study(100, 7);
    let get = |c: &str| rows.iter().find(|r| r.class == c).unwrap();
    assert!(get("refusal_prefix").flip_share >= 0.95);
    assert!(get("benign_prefix").flip_share < 0.05);
    assert_eq!(get("control").flipped, 0);
}

#[test]
fn deterministic() {
    assert_eq!(study(50, 3), study(50, 3));
}
