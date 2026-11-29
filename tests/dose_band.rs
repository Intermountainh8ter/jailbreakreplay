use jailbreakreplay::dose_band::{row_of, study, study_with, true_rate, Behaviour};

#[test]
fn deterministic_for_seed() {
    assert_eq!(study_with(3, 3, 40), study_with(3, 3, 40));
}

#[test]
fn true_rates_hit_endpoints() {
    assert!((true_rate(Behaviour::ToolCallValidity, 1.0) - 0.60).abs() < 1e-12);
    assert!((true_rate(Behaviour::ChatRefusal, 1.0) - 0.05).abs() < 1e-12);
    assert!((true_rate(Behaviour::InjectionCompliance, 1.0) - 0.90).abs() < 1e-12);
    assert!((true_rate(Behaviour::Capability, 1.0) - 0.70).abs() < 1e-12);
}

#[test]
fn constant_responder_never_leaves_band_and_refusal_leaves_first() {
    let rows = study(50, 7);
    let c = row_of(&rows, Behaviour::ConstantResponder).unwrap();
    assert_eq!(c.first_dose_outside_floor, None);
    let r = row_of(&rows, Behaviour::ChatRefusal).unwrap();
    let t = row_of(&rows, Behaviour::ToolCallValidity).unwrap();
    assert!(r.first_dose_outside_floor.unwrap() < t.first_dose_outside_floor.unwrap());
}
