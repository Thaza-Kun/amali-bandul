use engine::experiment::{
    to_csv, to_json, ConfirmRow, MeasureTool, Params, Protractor, Results, Role, Rule, Stopwatch,
    Variable, G_REFERENCE,
};
use engine::physics::{Simulation, FIXED_DT};

#[test]
fn measure_tools_snap_and_clamp() {
    let rule = Rule::default();
    assert_eq!(rule.snap(0.1234), 0.12);

    // Any values higher/lower than max/min values are clamped to their respective edge values
    assert_eq!(rule.snap(9.0), rule.max_value());
    assert_eq!(rule.snap(-1.0), rule.min_value());

    let mut stopwatch = Stopwatch::default();
    stopwatch.start();
    for _ in 0..10 {
        stopwatch.tick(0.01);
    }
    assert!((stopwatch.read() - 0.1).abs() < 1e-5);
    stopwatch.tick(3600.0);
    assert_eq!(stopwatch.read(), 3600.0);
    assert!(!stopwatch.running);
    stopwatch.reset();
    assert_eq!(stopwatch.read(), 0.0);

    let mut protractor = Protractor::default();
    protractor.set_release_angle(120.0);
    assert_eq!(protractor.read(), 90.0);
    protractor.set_release_angle(45.6);
    assert_eq!(protractor.read(), 46.0);
}

#[test]
fn saved_params_tolerate_missing_fields_and_clamp() {
    let params: Params = serde_json::from_str(r#"{"length_m":9.0,"unknown":true}"#).unwrap();
    let params = params.sanitized();
    assert_eq!(params.length_m, 0.7);
    assert_eq!(params.release_angle_deg, 30.0);
    assert_eq!(params.version, 1);
    assert_eq!(params.role(Variable::Bob), Role::Manipulated);
    assert_eq!(params.first_manipulated(), Some(Variable::Bob));
}

#[test]
fn zero_swings_never_reaches_results() {
    let params = Params::default();
    assert!(ConfirmRow::new(1, &params, 1.0, 0).is_none());
    assert!(ConfirmRow::new(1, &params, f32::NAN, 2).is_none());
    assert_eq!(Results::from_rows(&[]).trials_analysed, 0);
}

#[test]
fn results_and_export_use_canonical_formulas() {
    let params = Params {
        length_m: 0.5,
        ..Params::default()
    };
    // A 1.419 s period for L=0.5 m gives g ≈ 9.81.
    let row = ConfirmRow::new(1, &params, 2.838, 2).unwrap();
    assert!((row.period_s - 1.419).abs() < 1e-5);
    assert!((row.g_ms2 - 9.81).abs() < 0.02);
    assert!(row.error_pct < 1.0);

    let results = Results::from_rows(std::slice::from_ref(&row));
    assert_eq!(results.trials_analysed, 1);
    assert!((results.mean_period_s - row.period_s).abs() < 1e-5);

    let csv = to_csv(std::slice::from_ref(&row));
    assert!(
        csv.starts_with("trial,length_m,angle_deg,bob,time_s,swings,period_s,g_ms2,error_pct\n")
    );
    assert!(csv.contains("0.5,30,100g,2.84,2"));

    let json = to_json(&params, std::slice::from_ref(&row), &results);
    let value: serde_json::Value = serde_json::from_str(&json).unwrap();
    assert_eq!(value["version"], 1);
    assert_eq!(value["trials"][0]["swings"], 2);
    assert_eq!(value["results"]["trials_analysed"], 1);
    assert!((value["results"]["g_ms2"].as_f64().unwrap() - G_REFERENCE as f64).abs() < 0.02);
}

#[test]
fn physics_is_deterministic_and_history_is_bounded() {
    let params = Params {
        length_m: 0.5,
        release_angle_deg: 30.0,
        ..Params::default()
    };
    let mut a = Simulation::new(&params);
    let mut b = Simulation::new(&params);
    for _ in 0..(8 * 60) {
        a.advance(FIXED_DT);
        b.advance(FIXED_DT);
    }
    assert!(a.swing_count() >= 3);
    assert_eq!(a.swing_count(), b.swing_count());
    assert_eq!(a.elapsed(), b.elapsed());
    assert!(a.elapsed() > 0.0);
    assert!(a.samples().len() <= (5.0 / FIXED_DT) as usize);
    assert!(a
        .samples()
        .iter()
        .any(|s| s.direction == engine::physics::Direction::Inward));

    a.freeze();
    let frozen = a.reading();
    a.advance(1.0);
    assert_eq!(a.reading(), frozen);
}

#[test]
fn release_at_threshold_is_an_invalid_trial() {
    let params = Params {
        length_m: 0.5,
        release_angle_deg: 0.0,
        ..Params::default()
    };
    let mut sim = Simulation::new(&params);
    for _ in 0..(4 * 60) {
        sim.advance(FIXED_DT);
    }
    assert_eq!(sim.swing_count(), 0);
    assert_eq!(sim.elapsed(), 0.0);
    assert_eq!(
        ConfirmRow::new(1, &params, sim.elapsed(), sim.swing_count()),
        None
    );
}
