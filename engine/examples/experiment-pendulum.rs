//! Host-target full experiment harness: params → measure tools → results → export.

use engine::experiment::{
    to_csv, to_json, ConfirmRow, MeasureTool, Params, Protractor, Results, Rule, Stopwatch,
};
use engine::physics::{Simulation, FIXED_DT};

fn main() {
    let mut params = Params::default();

    let rule = Rule::default();
    params.length_m = rule.snap(params.length_m);

    let mut protractor = Protractor::default();
    protractor.set_release_angle(params.release_angle_deg);
    params.release_angle_deg = protractor.read();

    let stopwatch = Stopwatch::default();
    assert_eq!(stopwatch.read(), 0.0);

    let mut sim = Simulation::new(&params);
    for _ in 0..(20 * 60) {
        sim.advance(FIXED_DT);
        if sim.swing_count() >= 3 {
            break;
        }
    }

    let row = ConfirmRow::new(1, &params, sim.elapsed(), sim.swing_count())
        .expect("the simulated run must contain complete oscillations");
    let results = Results::from_rows(std::slice::from_ref(&row));

    println!(
        "period={:.2}s g={:.2}m/s2 error={:.1}%",
        row.period_s, row.g_ms2, row.error_pct
    );
    println!("trials_analysed={}", results.trials_analysed);
    println!("{}", to_json(&params, std::slice::from_ref(&row), &results));
    println!("{}", to_csv(std::slice::from_ref(&row)));
}
