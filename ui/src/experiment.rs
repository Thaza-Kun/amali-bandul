pub mod model;
pub mod variable;
pub mod variables;

pub use model::{Observables, Params, Readings};

use engine::device::free_observer::FreeObserver;
use engine::device::stopwatch::Stopwatch as DeviceStopwatch;
use engine::device::{Device, Probe};
use engine::pendulum::{PendulumParams, PendulumSim, PendulumState};
use engine::Simulation as _;
use std::cell::{Cell, RefCell};
use std::rc::Rc;
use sycamore::prelude::*;
use uom::si::acceleration::meter_per_second_squared;
use uom::si::angle::degree;
use uom::si::f64::{Acceleration, Angle, Length as ULength, Mass, Time};
use uom::si::length::meter;
use uom::si::mass::kilogram;
use uom::si::time::second;
use wasm_bindgen::closure::Closure;
use wasm_bindgen::JsCast;
use web_sys::{window, HtmlDialogElement};

pub fn show_dialog(dialog_ref: NodeRef) {
    if let Some(node) = dialog_ref.try_get() {
        let dialog: &HtmlDialogElement = node.unchecked_ref();
        let _ = dialog.show_modal();
    }
}

fn format_time(seconds: f32) -> String {
    let hundredths = (seconds * 100.0).round().max(0.0) as u32;
    format!(
        "{:02}:{:02}.{:02}",
        hundredths / 6000,
        (hundredths / 100) % 60,
        hundredths % 100
    )
}

// Physics metres to wireframe pixels: the 0.5 m string maps to the 120 px rod.
fn svg_x(x: f32) -> f32 {
    100.0 + x * 240.0
}

fn svg_y(y: f32) -> f32 {
    20.0 - y * 240.0
}

const FIXED_DT: f32 = 1.0 / 60.0;
const MAX_CATCH_UP_S: f32 = 0.25;

fn sim_from_params(params: &Params) -> PendulumSim {
    let p = params.clone().sanitized();
    PendulumSim::new(PendulumParams {
        length: ULength::new::<meter>(p.length_m as f64),
        bob_mass: Mass::new::<kilogram>(p.bob.mass as f64),
        gravity: Acceleration::new::<meter_per_second_squared>(9.81),
        initial_angle: Angle::new::<degree>(p.release_angle_deg as f64),
        duration: Time::new::<second>(3600.0),
    })
}

fn make_sim(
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

fn refresh(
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

fn read_stopwatch(dev: &Rc<RefCell<DeviceStopwatch>>) -> f32 {
    dev.borrow()
        .reading()
        .map(|t| t.get::<second>() as f32)
        .unwrap_or(0.0)
}

fn read_count(dev: &Rc<RefCell<FreeObserver<u32>>>) -> u32 {
    dev.borrow().reading().unwrap_or(0)
}

fn advance(sim: &mut PendulumSim, dt: f32, accumulator: &mut f32) -> bool {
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

#[derive(Clone)]
struct Frame {
    running: Signal<bool>,
    paused: Signal<bool>,
    stop_requested: Signal<bool>,
    frozen: Signal<Option<(f32, u32)>>,
    params: Signal<Params>,
    tick: Signal<u64>,
    bob_x: Signal<String>,
    bob_y: Signal<String>,
    sim: Rc<RefCell<PendulumSim>>,
    sim_len: Rc<Cell<f32>>,
    accum: Rc<Cell<f32>>,
    stopwatch_dev: Rc<RefCell<DeviceStopwatch>>,
    count_dev: Rc<RefCell<FreeObserver<u32>>>,
    last: Rc<Cell<Option<f64>>>,
    previous_running: Rc<Cell<bool>>,
    stop_dialog: NodeRef,
    win: web_sys::Window,
    handle: Rc<RefCell<Option<Closure<dyn FnMut(f64)>>>>,
    handle_id: Rc<Cell<Option<i32>>>,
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
                *self.sim.borrow_mut() = make_sim(&p, &self.stopwatch_dev, &self.count_dev);
            }
        }
        if is_running && !self.paused.get_untracked() && self.stop_requested.get_untracked() {
            self.stop_requested.set(false);
            self.paused.set(true);
            let t = read_stopwatch(&self.stopwatch_dev);
            let n = read_count(&self.count_dev);
            self.frozen.set(Some((t, n)));
            show_dialog(self.stop_dialog);
        }
        if is_running && !self.paused.get_untracked() {
            if let Some(prev) = self.last.replace(Some(now)) {
                let mut sim = self.sim.borrow_mut();
                let mut a = self.accum.get();
                advance(&mut sim, ((now - prev) / 1000.0) as f32, &mut a);
                self.accum.set(a);
            }
            refresh(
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

    fn start(&self) {
        let this = self.clone();
        *self.handle.borrow_mut() = Some(Closure::wrap(Box::new(move |now: f64| {
            this.step(now);
            this.schedule();
        }) as Box<dyn FnMut(f64)>));
        self.schedule();
    }
}

#[component(inline_props)]
pub fn Experiment(
    running: Signal<bool>,
    stop_requested: Signal<bool>,
    readings: Signal<Vec<Readings>>,
    params: Signal<Params>,
) -> View {
    let paused = create_signal(false);
    let frozen = create_signal(None::<(f32, u32)>);
    let tick = create_signal(0u64);
    let stop_dialog = create_node_ref();

    let initial = params.get_clone().sanitized();
    let stopwatch_dev = Rc::new(RefCell::new(DeviceStopwatch::new()));
    let count_dev = Rc::new(RefCell::new(FreeObserver::<u32>::new()));
    let sim = Rc::new(RefCell::new(make_sim(&initial, &stopwatch_dev, &count_dev)));
    let sim_len = Rc::new(Cell::new(initial.length_m));
    let accum = Rc::new(Cell::new(0.0f32));

    let angle0 = initial.release_angle_deg.to_radians();
    let bob_x = create_signal(svg_x(initial.length_m * angle0.sin()).to_string());
    let bob_y = create_signal(svg_y(-initial.length_m * angle0.cos()).to_string());
    let last = Rc::new(Cell::new(None::<f64>));

    let frame = Frame {
        running,
        paused,
        stop_requested,
        frozen,
        params,
        tick,
        bob_x,
        bob_y,
        sim: Rc::clone(&sim),
        sim_len: Rc::clone(&sim_len),
        accum: Rc::clone(&accum),
        stopwatch_dev: Rc::clone(&stopwatch_dev),
        count_dev: Rc::clone(&count_dev),
        last: Rc::clone(&last),
        previous_running: Rc::new(Cell::new(false)),
        stop_dialog,
        win: window().expect("window"),
        handle: Rc::new(RefCell::new(None)),
        handle_id: Rc::new(Cell::new(None)),
    };
    frame.start();
    on_cleanup({
        let frame = frame.clone();
        move || {
            if let Some(id) = frame.handle_id.take() {
                let _ = frame.win.cancel_animation_frame(id);
            }
            frame.handle.borrow_mut().take();
        }
    });

    let reset_after_stop = {
        let sim = Rc::clone(&sim);
        let sim_len = Rc::clone(&sim_len);
        let accum = Rc::clone(&accum);
        let stopwatch_dev = Rc::clone(&stopwatch_dev);
        let count_dev = Rc::clone(&count_dev);
        let last = Rc::clone(&last);
        move || {
            let p = params.get_clone().sanitized();
            frozen.set(None);
            sim_len.set(p.length_m);
            accum.set(0.0);
            *stopwatch_dev.borrow_mut() = DeviceStopwatch::new();
            *count_dev.borrow_mut() = FreeObserver::new();
            *sim.borrow_mut() = make_sim(&p, &stopwatch_dev, &count_dev);
            refresh(&sim.borrow(), sim_len.get(), bob_x, bob_y, tick);
            last.set(None);
            paused.set(false);
            running.set(false);
        }
    };
    let reset_after_stop = Rc::new(reset_after_stop);
    let reset_on_submit = Rc::clone(&reset_after_stop);
    let reset_on_close = Rc::clone(&reset_after_stop);
    let on_confirm = move |_| {
        if let Some((time_s, swings)) = frozen.get_untracked() {
            let id = readings.with_untracked(|rows| rows.len()) as u32 + 1;
            if let Some(row) = Readings::new(id, &params.get_clone(), time_s, swings) {
                readings.update(|rows| rows.push(row));
            }
        }
    };

    view! {
        main(class="main") {
            div(class="values") {
                div(class="value") {
                    span(class="label") { "Stopwatch" }
                    strong { (move || { let _ = tick.get(); format_time(read_stopwatch(&stopwatch_dev)) }) }
                }
                div(class="value") {
                    span(class="label") { "Count" }
                    strong { (move || { let _ = tick.get(); read_count(&count_dev).to_string() }) }
                }
            }
            svg(class="pendulum", viewBox="0 0 200 190", "role"="img", aria-label="Pendulum") {
                g(transform="translate(100 20) scale(0.4) translate(-210 -70)") {
                    rect(x="36", y="452", width="190", height="14", rx="5", fill="#2b2d42", stroke="#8d99ae")
                    line(x1="60", y1="452", x2="60", y2="64", stroke="#8d99ae", stroke-width="9", stroke-linecap="round")
                    line(x1="60", y1="70", x2="210", y2="70", stroke="#8d99ae", stroke-width="7", stroke-linecap="round")
                    rect(x="198", y="62", width="24", height="16", rx="4", fill="#2b2d42", stroke="#edf2f4")
                }
                line(class="threshold", x1="100", y1="20", x2="100", y2="150")
                line(class="rod", x1="100", y1="20", x2=bob_x, y2=bob_y)
                circle(class="bob", cx=bob_x, cy=bob_y, r="16")
            }
            div(class="readouts") {
                span { (move || format!("Length: {:.0} cm", params.get_clone().length_m * 100.0)) }
                span { (move || format!("Release Angle: {:.0}°", params.get_clone().release_angle_deg)) }
            }
        }
        dialog(
            ref=stop_dialog,
            class="stop-dialog",
            aria-labelledby="stop-title",
            on:close=move |_| reset_on_close(),
        ) {
            h1(id="stop-title") { "Reading" }
            div(class="values") {
                div(class="value") {
                    span(class="label") { "Stopwatch" }
                    strong {
                        (move || {
                            frozen
                                .get()
                                .map_or("00:00.00".to_string(), |(time_s, _)| format_time(time_s))
                        })
                    }
                }
                div(class="value") {
                    span(class="label") { "Count" }
                    strong {
                        (move || {
                            frozen
                                .get()
                                .map_or("0".to_string(), |(_, swings)| swings.to_string())
                        })
                    }
                }
            }
            (move || {
                frozen
                    .get()
                    .map_or(false, |(_, swings)| swings == 0)
                    .then(|| view! { p(class="warning") { "No complete oscillation." } })
            })
            form(method="dialog", class="actions", on:submit=move |_| reset_on_submit()) {
                button { "Discard" }
                button(
                    disabled=move || frozen.get().map_or(true, |(_, swings)| swings == 0),
                    on:click=on_confirm,
                ) { "Confirm" }
            }
        }
    }
}
