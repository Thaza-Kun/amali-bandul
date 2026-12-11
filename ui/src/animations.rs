use std::{
    cell::{Cell, RefCell},
    rc::Rc,
};

use engine::{Device, Simulation};
use engine::{
    device::{free_observer::FreeObserver, stopwatch::Stopwatch as DeviceStopwatch},
    pendulum::PendulumSim,
};
use sycamore::prelude::*;
use wasm_bindgen::{JsCast, prelude::Closure};
use web_sys::HtmlDialogElement;

use crate::experiment::Params;
pub(crate) use utils::{make_sim, read_count, read_stopwatch, refresh, svg_x, svg_y};

const FIXED_DT: f32 = 1.0 / 60.0;
const MAX_CATCH_UP_S: f32 = 0.25;

#[derive(Clone)]
pub struct Frame {
    pub running: Signal<bool>,
    pub paused: Signal<bool>,
    pub stop_requested: Signal<bool>,
    pub frozen: Signal<Option<(f32, u32)>>,
    pub params: Signal<Params>,
    pub tick: Signal<u64>,
    pub bob_x: Signal<String>,
    pub bob_y: Signal<String>,
    pub sim: Rc<RefCell<PendulumSim>>,
    pub sim_len: Rc<Cell<f32>>,
    pub accum: Rc<Cell<f32>>,
    pub stopwatch_dev: Rc<RefCell<DeviceStopwatch>>,
    pub count_dev: Rc<RefCell<FreeObserver<u32>>>,
    pub last: Rc<Cell<Option<f64>>>,
    pub previous_running: Rc<Cell<bool>>,
    pub stop_dialog: NodeRef,
    pub win: web_sys::Window,
    pub handle: Rc<RefCell<Option<Closure<dyn FnMut(f64)>>>>,
    pub handle_id: Rc<Cell<Option<i32>>>,
}

impl Frame {
    fn step(&self, now: f64) {
        let is_running = self.running.get_untracked();
        if is_running != self.previous_running.get() {
            self.previous_running.set(is_running);
            self.last.set(None);
            if is_running {
                let p = self.params.get_clone().sanitized();
                self.sim_len.set(p.length_m);
                self.accum.set(0.0);
                *self.stopwatch_dev.borrow_mut() = DeviceStopwatch::new();
                *self.count_dev.borrow_mut() = FreeObserver::new();
                *self.sim.borrow_mut() = utils::make_sim(&p, &self.stopwatch_dev, &self.count_dev);
            }
        }
        if is_running && !self.paused.get_untracked() && self.stop_requested.get_untracked() {
            self.stop_requested.set(false);
            self.paused.set(true);
            let t = utils::read_stopwatch(&self.stopwatch_dev);
            let n = utils::read_count(&self.count_dev);
            self.frozen.set(Some((t, n)));
            show_dialog(self.stop_dialog);
        }
        if is_running && !self.paused.get_untracked() {
            if let Some(prev) = self.last.replace(Some(now)) {
                let mut sim = self.sim.borrow_mut();
                let mut a = self.accum.get();
                utils::advance(&mut sim, ((now - prev) / 1000.0) as f32, &mut a);
                self.accum.set(a);
            }
            utils::refresh(
                &self.sim.borrow(),
                self.sim_len.get(),
                self.bob_x,
                self.bob_y,
                self.tick,
            );
        }
    }

    fn schedule(&self) {
        if let Some(cb) = self.handle.borrow().as_ref() {
            self.handle_id.set(
                self.win
                    .request_animation_frame(cb.as_ref().unchecked_ref())
                    .ok(),
            );
        }
    }

    pub fn start(&self) {
        let this = self.clone();
        *self.handle.borrow_mut() = Some(Closure::wrap(Box::new(move |now: f64| {
            this.step(now);
            this.schedule();
        }) as Box<dyn FnMut(f64)>));
        self.schedule();
    }
}

pub fn show_dialog(dialog_ref: NodeRef) {
    if let Some(node) = dialog_ref.try_get() {
        let dialog: &HtmlDialogElement = node.unchecked_ref();
        let _ = dialog.show_modal();
    }
}

pub(crate) mod utils {
    use engine::{
        Probe,
        pendulum::{PendulumParams, PendulumState},
    };
    use uom::si::{
        acceleration::meter_per_second_squared,
        angle::degree,
        f64::{Acceleration, Angle, Length, Mass, Time},
        length::meter,
        mass::kilogram,
        time::second,
    };

    use super::*;

    pub fn make_sim(
        params: &Params,
        stopwatch: &Rc<RefCell<DeviceStopwatch>>,
        count: &Rc<RefCell<FreeObserver<u32>>>,
    ) -> PendulumSim {
        let mut sim = sim_from_params(params);
        sim.attach(Rc::new(Probe::new(
            |s: &PendulumState| s.elapsed,
            Rc::clone(stopwatch),
        )));
        sim.attach(Rc::new(Probe::new(
            |s: &PendulumState| s.oscillation_count,
            Rc::clone(count),
        )));
        sim
    }
    pub fn sim_from_params(params: &Params) -> PendulumSim {
        let p = params.clone().sanitized();
        PendulumSim::new(PendulumParams {
            length: Length::new::<meter>(p.length_m as f64),
            bob_mass: Mass::new::<kilogram>(p.bob.mass as f64),
            gravity: Acceleration::new::<meter_per_second_squared>(9.81),
            initial_angle: Angle::new::<degree>(p.release_angle_deg as f64),
            duration: Time::new::<second>(3600.0),
        })
    }

    pub fn refresh(
        sim: &PendulumSim,
        length_m: f32,
        bob_x: Signal<String>,
        bob_y: Signal<String>,
        tick: Signal<u64>,
    ) {
        let angle = sim.state().angle.get::<uom::si::angle::radian>() as f32;
        let x = length_m * angle.sin();
        let y = -length_m * angle.cos();
        bob_x.set(svg_x(x).to_string());
        bob_y.set(svg_y(y).to_string());
        tick.set(tick.get_untracked() + 1);
    }

    pub fn read_stopwatch(dev: &Rc<RefCell<DeviceStopwatch>>) -> f32 {
        dev.borrow()
            .reading()
            .map(|t| t.get::<second>() as f32)
            .unwrap_or(0.0)
    }

    pub fn read_count(dev: &Rc<RefCell<FreeObserver<u32>>>) -> u32 {
        dev.borrow().reading().unwrap_or(0)
    }

    pub fn advance(sim: &mut PendulumSim, dt: f32, accumulator: &mut f32) -> bool {
        if !dt.is_finite() || dt <= 0.0 {
            return false;
        }
        *accumulator += dt.min(MAX_CATCH_UP_S);
        let mut stepped = false;
        let mut steps = 0;
        while *accumulator >= FIXED_DT && steps < 15 {
            sim.step(Time::new::<second>(FIXED_DT as f64));
            *accumulator -= FIXED_DT;
            stepped = true;
            steps += 1;
        }
        if steps == 15 {
            *accumulator = 0.0;
        }
        stepped
    }
    // Physics metres to wireframe pixels: the 0.5 m string maps to the 120 px rod.
    pub fn svg_x(x: f32) -> f32 {
        100.0 + x * 240.0
    }

    pub fn svg_y(y: f32) -> f32 {
        20.0 - y * 240.0
    }
}
