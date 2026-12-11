pub mod model;
pub mod variable;
pub mod variables;

pub use model::{Observables, Params, Readings};

use crate::animations;
pub use crate::animations::show_dialog;
use crate::animations::{make_sim, read_count, read_stopwatch, refresh, svg_x, svg_y};
use crate::equipments::{Bob, RetortStand, Thread, Threshold};

use engine::device::free_observer::FreeObserver;
use engine::device::stopwatch::Stopwatch as DeviceStopwatch;
use std::cell::{Cell, RefCell};
use std::rc::Rc;
use sycamore::prelude::*;
use web_sys::window;

fn format_time(seconds: f32) -> String {
    let hundredths = (seconds * 100.0).round().max(0.0) as u32;
    format!(
        "{:02}:{:02}.{:02}",
        hundredths / 6000,
        (hundredths / 100) % 60,
        hundredths % 100
    )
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

    let frame = animations::Frame {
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
                    strong {
                        (move || {
                            let _ = tick.get();
                            format_time(read_stopwatch(&stopwatch_dev))
                        })
                    }
                }
                div(class="value") {
                    span(class="label") { "Count" }
                    strong {
                        (move || {
                            let _ = tick.get();
                            read_count(&count_dev).to_string()
                        })
                    }
                }
            }
            svg(class="pendulum", viewBox="0 0 200 190", "role"="img", aria-label="Pendulum") {
                RetortStand {}
                Threshold {}
                Thread(bob_x=bob_x, bob_y=bob_y)
                Bob(bob_x=bob_x, bob_y=bob_y)
            }
            div(class="readouts") {
                span { (move || format!("Length: {:.0} cm", params.get_clone().length_m * 100.0)) }
                span {
                    (move || format!("Release Angle: {:.0}°", params.get_clone().release_angle_deg))
                }
            }
        }
        dialog(
            r#ref=stop_dialog,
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
                            frozen.get().map_or("00:00.00".to_string(), |(time_s, _)| format_time(time_s))
                        })
                    }
                }
                div(class="value") {
                    span(class="label") { "Count" }
                    strong {
                        (move || { frozen.get().map_or("0".to_string(), |(_, swings)| swings.to_string()) })
                    }
                }
            }
            (move || {
                frozen
                    .get()
                    .map_or(false, |(_, swings)| swings == 0)
                    .then(|| {
                        view! {
                            p(class="warning") { "No complete oscillation." }
                        }
                    })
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
