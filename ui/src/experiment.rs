use engine::experiment::{Params, Readings};
use engine::physics::Simulation;
use std::cell::{Cell, RefCell};
use std::rc::Rc;
use sycamore::prelude::*;
use wasm_bindgen::closure::Closure;
use wasm_bindgen::JsCast;
use web_sys::{window, HtmlDialogElement};

pub mod variable;
pub mod variables;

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

fn refresh(
    sim: &Simulation,
    stopwatch: Signal<String>,
    count: Signal<String>,
    bob_x: Signal<String>,
    bob_y: Signal<String>,
) {
    let (x, y) = sim.bob_position().unwrap_or((0.0, 0.0));
    stopwatch.set(format_time(sim.elapsed()));
    count.set(sim.swing_count().to_string());
    bob_x.set(svg_x(x).to_string());
    bob_y.set(svg_y(y).to_string());
}

#[component(inline_props)]
pub fn Experiment(
    running: Signal<bool>,
    stop_requested: Signal<bool>,
    readings: Signal<Vec<Readings>>,
    params: Signal<Params>,
) -> View {
    let stopwatch = create_signal("00:00.00".to_string());
    let count = create_signal("0".to_string());
    let paused = create_signal(false);
    let frozen = create_signal(None::<(f32, u32)>);
    let stop_dialog = create_node_ref();

    let sim = Rc::new(RefCell::new(Simulation::new(&params.get_clone())));
    let (x, y) = sim.borrow().bob_position().unwrap_or((0.0, 0.0));
    let bob_x = create_signal(svg_x(x).to_string());
    let bob_y = create_signal(svg_y(y).to_string());
    let last = Rc::new(Cell::new(None::<f64>));
    let previous_running = Cell::new(false);

    let win = window().expect("window");
    let frame: Rc<RefCell<Option<Closure<dyn FnMut(f64)>>>> = Rc::new(RefCell::new(None));
    let frame_id = Rc::new(Cell::new(None::<i32>));
    let next = Rc::clone(&frame);
    let next_id = Rc::clone(&frame_id);
    let frame_win = win.clone();
    let frame_sim = Rc::clone(&sim);
    let frame_bob_x = bob_x;
    let frame_bob_y = bob_y;
    let frame_last = Rc::clone(&last);
    *frame.borrow_mut() = Some(Closure::wrap(Box::new(move |now: f64| {
        let is_running = running.get_untracked();
        if is_running != previous_running.get() {
            previous_running.set(is_running);
            frame_last.set(None);
            if is_running {
                *frame_sim.borrow_mut() = Simulation::new(&params.get_clone());
            }
        }
        if is_running && !paused.get_untracked() && stop_requested.get_untracked() {
            stop_requested.set(false);
            paused.set(true);
            let sim = frame_sim.borrow();
            frozen.set(Some((sim.elapsed(), sim.swing_count())));
            show_dialog(stop_dialog);
        }
        if is_running && !paused.get_untracked() {
            if let Some(prev) = frame_last.replace(Some(now)) {
                frame_sim
                    .borrow_mut()
                    .advance(((now - prev) / 1000.0) as f32);
            }
            refresh(
                &frame_sim.borrow(),
                stopwatch,
                count,
                frame_bob_x,
                frame_bob_y,
            );
        }
        if let Some(cb) = next.borrow().as_ref() {
            next_id.set(
                frame_win
                    .request_animation_frame(cb.as_ref().unchecked_ref())
                    .ok(),
            );
        }
    }) as Box<dyn FnMut(f64)>));
    {
        let cb = frame.borrow();
        frame_id.set(
            win.request_animation_frame(cb.as_ref().unwrap().as_ref().unchecked_ref())
                .ok(),
        );
    }
    // The loop self-schedules through an Rc cycle; stop it before Sycamore disposes the signals.
    on_cleanup({
        let win = win.clone();
        let frame = Rc::clone(&frame);
        let frame_id = Rc::clone(&frame_id);
        move || {
            if let Some(id) = frame_id.take() {
                let _ = win.cancel_animation_frame(id);
            }
            frame.borrow_mut().take();
        }
    });

    let reset_after_stop = {
        let sim = Rc::clone(&sim);
        let last = Rc::clone(&last);
        move || {
            frozen.set(None);
            *sim.borrow_mut() = Simulation::new(&params.get_clone());
            refresh(&sim.borrow(), stopwatch, count, bob_x, bob_y);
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
                    strong { (stopwatch.get_clone()) }
                }
                div(class="value") {
                    span(class="label") { "Count" }
                    strong { (count.get_clone()) }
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
            // Some browsers close a `method="dialog"` form without firing `close`, so reset here too.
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
