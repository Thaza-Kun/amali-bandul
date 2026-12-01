//! Host-target deterministic physics harness: no DOM, no WASM.

use engine::experiment::Params;
use engine::physics::{Direction, Simulation, FIXED_DT};

fn main() {
    let params = Params {
        length_m: 0.5,
        release_angle_deg: 30.0,
        ..Params::default()
    };
    let mut sim = Simulation::new(&params);

    for _ in 0..(10 * 60) {
        sim.advance(FIXED_DT);
    }

    println!("crossings (last 5 s):");
    for sample in sim.samples() {
        let direction = match sample.direction {
            Direction::Inward => "inward",
            Direction::Outward => "outward",
            Direction::None => "none",
        };
        println!(
            "t={:.2}s direction={} count={}",
            sample.t_s, direction, sample.count
        );
    }
    println!(
        "count={} time={:.2}s period={:.2}s history={}",
        sim.swing_count(),
        sim.elapsed(),
        sim.period(),
        sim.samples().len()
    );
}
