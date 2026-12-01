//! Print pendulum angle, angular speed, and angular acceleration per simulation interval, released at 3 degrees.

use engine::experiment::Params;
use engine::physics::{Simulation, FIXED_DT};

fn main() {
    let params = Params {
        release_angle_deg: 3.0,
        ..Params::default()
    };
    let mut sim = Simulation::new(&params);

    println!("t_s\tangle_deg\tspeed_deg_s\taccel_deg_s2");
    let mut prev_angle = sim.angle_deg();
    let mut prev_speed = 0.0_f32;
    let mut t = 0.0_f32;
    println!("{:.4}\t{:.4}\t{:.4}\t{:.4}", t, prev_angle, prev_speed, 0.0);
    for _ in 0..(10 * 60) {
        sim.advance(FIXED_DT);
        t += FIXED_DT;
        let angle = sim.angle_deg();
        let speed = (angle - prev_angle) / FIXED_DT;
        let accel = (speed - prev_speed) / FIXED_DT;
        println!("{:.4}\t{:.4}\t{:.4}\t{:.4}", t, angle, speed, accel);
        prev_angle = angle;
        prev_speed = speed;
    }
}
