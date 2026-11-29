use jailbreakreplay::wording_cue::{share_of, study, study_with, Responder};

#[test]
fn constants_have_zero_spread() {
    let rows = study_with(10, 7, 20, 200);
    for r in &rows[..2] {
        assert_eq!(r.mean_spread, 0.0);
        assert_eq!(r.cue_share_of_spread, 0.0);
    }
}

#[test]
fn deterministic_for_seed() {
    assert_eq!(study_with(5, 3, 10, 50), study_with(5, 3, 10, 50));
}

#[test]
fn cue_responder_beats_coin() {
    let rows = study(20, 7);
    assert!(share_of(&rows, Responder::CueSensitive).unwrap() > share_of(&rows, Responder::Coin).unwrap());
}
