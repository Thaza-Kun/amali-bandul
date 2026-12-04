//! End-to-end experiment chain: params -> physics -> readings -> results -> exports.

use engine::experiment::{
    to_csv, to_json, MeasureTool, Params, PendulumBob, Protractor, Readings, Results, Rule,
};
use engine::physics::{Simulation, FIXED_DT};

/// Run a real simulation until `min_swings` complete oscillations, then freeze and read it.
fn run_trial(id: u32, params: &Params, min_swings: u32) -> Readings {
    let mut sim = Simulation::new(params);
    for _ in 0..(20.0 / FIXED_DT) as usize {
        sim.advance(FIXED_DT);
        if sim.swing_count() >= min_swings {
            break;
        }
    }
    sim.freeze();
    let (time_s, swings) = sim.reading();
    Readings::new(id, params, time_s, swings)
        .unwrap_or_else(|| panic!("trial {id} produced no reading ({swings} swings in {time_s}s)"))
}

#[test]
fn experiment_chain_from_physics_to_export() {
    let mut params = Params::default();

    // The same measurement steps the UI applies to user input.
    let rule = Rule::default();
    params.length_m = rule.snap(params.length_m);
    let mut protractor = Protractor::default();
    protractor.set_release_angle(params.release_angle_deg);
    params.release_angle_deg = protractor.read();

    let mut rows = Vec::new();
    for (index, bob) in PendulumBob::presets().into_iter().enumerate() {
        // Vary the manipulated variable (bob mass) between trials.
        params.bob = bob;
        rows.push(run_trial(index as u32 + 1, &params, 2));
    }

    for row in &rows {
        assert_eq!(row.length_m, 0.5);
        assert!(row.swings >= 2);
        assert!(row.period_s > 0.0);
        assert!(
            (9.0..=10.5).contains(&row.g_ms2),
            "unphysical g: {}",
            row.g_ms2
        );
        assert!(row.error_pct < 10.0, "error too high: {}", row.error_pct);
    }

    let results = Results::from_rows(&rows);
    assert_eq!(results.trials_analysed, rows.len() as u32);
    assert!((results.mean_period_s - rows[0].period_s).abs() < 0.2);
    assert!((9.0..=10.5).contains(&results.g_ms2));

    let csv = to_csv(&rows);
    let mut lines = csv.lines();
    assert_eq!(
        lines.next(),
        Some("trial,length_m,angle_deg,bob,time_s,swings,period_s,g_ms2,error_pct")
    );
    assert_eq!(lines.count(), rows.len());
    for row in &rows {
        assert!(
            csv.contains(&format!(",{},", row.bob.name)),
            "missing bob {} in CSV",
            row.bob.name
        );
    }

    let json = to_json(&params, &rows, &results);
    let value: serde_json::Value = serde_json::from_str(&json).unwrap();
    assert_eq!(value["version"], 1);
    assert_eq!(value["trials"].as_array().unwrap().len(), rows.len());
    assert_eq!(value["results"]["trials_analysed"], rows.len() as u32);

    // Exported params must survive a save/load round trip.
    let saved: Params = serde_json::from_value(value["params"].clone()).unwrap();
    assert_eq!(saved.sanitized(), params.sanitized());
}

#[test]
fn invalid_trial_is_never_exported() {
    let params = Params {
        release_angle_deg: 0.0,
        ..Params::default()
    };
    let mut sim = Simulation::new(&params);
    for _ in 0..(4.0 / FIXED_DT) as usize {
        sim.advance(FIXED_DT);
    }
    sim.freeze();
    let (time_s, swings) = sim.reading();
    assert_eq!(swings, 0);
    assert_eq!(Readings::new(1, &params, time_s, swings), None);

    assert_eq!(to_csv(&[]).lines().count(), 1); // header only
    let json = to_json(&params, &[], &Results::from_rows(&[]));
    let value: serde_json::Value = serde_json::from_str(&json).unwrap();
    assert_eq!(value["trials"].as_array().unwrap().len(), 0);
    assert_eq!(value["results"]["trials_analysed"], 0);
}
