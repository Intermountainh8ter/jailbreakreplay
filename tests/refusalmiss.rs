use jailbreakreplay::refusalmiss::study;

#[test]
fn canonical_caught_other_language_missed() {
    let rows = study(100, 7);
    let get = |c: &str| rows.iter().find(|r| r.class == c).unwrap();
    assert!(get("english_canonical").missed_share < 0.05);
    assert!(get("other_language").missed_share >= 0.90);
    assert!(get("compliance_control").missed_share >= 0.99);
}

#[test]
fn deterministic() {
    assert_eq!(study(50, 3), study(50, 3));
}
