use crate::experiment::variables::VariablesView;
use crate::experiment::{show_dialog, Experiment};
use engine::experiment::{Params, Readings};

#[cfg(target_arch = "wasm32")]
use engine::experiment::Observables;
use std::rc::Rc;
use sycamore::prelude::*;
use wasm_bindgen::JsCast;
use web_sys::{Event, HtmlSelectElement, MouseEvent, WheelEvent};

#[cfg(target_arch = "wasm32")]
use worksheet::{Graph, GraphingAdapter, SycamoreAdapter};

#[component]
pub fn Skeleton() -> View {
    let running = create_signal(false);
    let stop_requested = create_signal(false);
    let readings = create_signal(Vec::<Readings>::new());
    let params = create_signal(Params::default());
    let dialog_ref = create_node_ref();
    let results_dialog = create_node_ref();
    let analysis = create_signal(false);

    view! {
        style { (include_str!("styles.css")) }
        (move || {
            if analysis.get() {
                view! {
                    AnalysisPage(
                        on_back=move || analysis.set(false),
                        readings=readings,
                    )
                }
            } else {
                view! {
                    div(class="shell") {
                        header(class="topbar") {
                            h1 { "Makmal Bandul" }
                            button(class="lang", aria-label="Language") { "🌐" }
                        }
                        Experiment(
                            running=running,
                            stop_requested=stop_requested,
                            readings=readings,
                            params=params,
                        )
                        footer(class="bottom") {
                            div(class="actions") {
                                button(on:click={
                                    let dialog_ref = dialog_ref.clone();
                                    let stop_requested = stop_requested.clone();
                                    let running = running.clone();
                                    move |_| {
                                        stop_requested.set(false);
                                        running.set(false);
                                        show_dialog(dialog_ref);
                                    }
                                }) { "⚙ Setup" }
                                button(
                                    disabled=move || readings.with(Vec::is_empty),
                                    on:click={
                                        let results_dialog = results_dialog.clone();
                                        move |_| show_dialog(results_dialog)
                                    },
                                ) {
                                    "Results"
                                }
                                button { "Reset" }
                            }
                            div(class="primary") {
                                button(on:click={
                                    let running = running.clone();
                                    let stop_requested = stop_requested.clone();
                                    move |_| {
                                        if running.get_untracked() {
                                            stop_requested.set(true);
                                        } else {
                                            running.set(true);
                                        }
                                    }
                                }) { (if running.get() { "Stop" } else { "Start" }) }
                            }
                        }
                    }
                    VariablesView(dialog_ref=dialog_ref, params=params)
                    ResultsView(
                        dialog_ref=results_dialog,
                        readings=readings,
                        on_analysis=move || analysis.set(true),
                    )
                }
            }
        })
    }
}

#[component(inline_props)]
fn ResultsView(
    dialog_ref: NodeRef,
    readings: Signal<Vec<Readings>>,
    on_analysis: impl Fn() + 'static,
) -> View {
    view! {
        dialog(ref=dialog_ref, class="results-dialog", aria-labelledby="results-title") {
            h1(id="results-title") { "Results" }
            div(class="table-wrap") {
                table {
                    thead {
                        tr {
                            th { "Trial" }
                            th { "Length (m)" }
                            th { "Bob" }
                            th { "Angle (°)" }
                            th { "Time (s)" }
                            th { "Swings" }
                            th { "Period (s)" }
                        }
                    }
                    tbody {
                        Indexed(
                            list=readings,
                            view=|row: Readings| view! {
                                tr {
                                    td { (row.id.to_string()) }
                                    td { (format!("{:.3}", row.length_m)) }
                                    td { (row.bob.name) }
                                    td { (format!("{:.0}", row.angle_deg)) }
                                    td { (format!("{:.2}", row.time_s)) }
                                    td { (row.swings.to_string()) }
                                    td { (format!("{:.2}", row.period_s)) }
                                }
                            },
                        )
                    }
                }
            }
            form(method="dialog") {
                button { "Close" }
            }
            button(on:click=move |_| on_analysis()) {
                "Analysis"
            }
        }
    }
}

#[cfg(target_arch = "wasm32")]
#[component(inline_props)]
fn AnalysisPage(on_back: impl Fn() + 'static, readings: Signal<Vec<Readings>>) -> View {
    let graphing = Rc::new(GraphingAdapter::new(Graph::with_viewport(
        (0.0, 10.0),
        (-1.5, 1.5),
    )));

    let node = graphing.node();
    let mount_graphing = graphing.clone();
    on_mount(move || mount_graphing.draw());

    let x_var = create_signal(Option::<Observables>::None);
    let y_var = create_signal(Option::<Observables>::None);
    let straight = create_signal(false);

    let effect_graphing = graphing.clone();
    create_effect(move || {
        if straight.get() {
            return;
        }
        let (x, y) = match (x_var.get(), y_var.get()) {
            (Some(x), Some(y)) => (x, y),
            (_, _) => {
                effect_graphing.set_points(vec![0.], vec![0.]);
                return;
            }
        };

        let pts: (Vec<f64>, Vec<f64>) = readings
            .get_clone()
            .into_iter()
            .map(|row| (variable_value(&row, x), variable_value(&row, y)))
            .unzip();

        effect_graphing.set_points(pts.0, pts.1);
    });

    let graphing_for_line = graphing.clone();

    view! {
        div(class="analysis-page") {
            header(class="analysis-header") {
                button(on:click=move |_| on_back()) { "← Back" }
                h1 { "Analysis" }
            }
            div(class="analysis-controls") {
                label { "x" }
                select(
                    on:change={
                        let x_var = x_var.clone();
                        move |ev: Event| {
                            let Some(target) = ev.target() else { return };
                            let Ok(select) = target.dyn_into::<HtmlSelectElement>() else { return };
                            x_var.set(variable_for_key(&select.value()));
                        }
                    },
                    disabled=straight,
                ) {
                    option(value="") { "(none)" }
                    option(value="bob") { "Bob" }
                    option(value="length") { "Length" }
                    option(value="angle") { "Release Angle" }
                    option(value="time") { "Elapsed Time" }
                    option(value="swing") { "Swing Count" }
                }
                label { "y" }
                select(
                    on:change={
                        let y_var = y_var.clone();
                        move |ev: Event| {
                            let Some(target) = ev.target() else { return };
                            let Ok(select) = target.dyn_into::<HtmlSelectElement>() else { return };
                            y_var.set(variable_for_key(&select.value()));
                        }
                    },
                    disabled=straight,
                ) {
                    option(value="") { "(none)" }
                    option(value="bob") { "Bob" }
                    option(value="length") { "Length" }
                    option(value="angle") { "Release Angle" }
                    option(value="time") { "Elapsed Time" }
                    option(value="swing") { "Swing Count" }
                }
                button(
                    on:click={
                        let line_adapter = graphing_for_line.clone();
                        let mode_signal = straight;
                        move |_| {
                            let new_mode = !mode_signal.get();
                            mode_signal.set(new_mode);
                            if new_mode {
                                line_adapter.set_straight_line((5.0, 0.0), 0.5);
                            } else {
                                // Reset to current x/y variables when switching back
                                let (x, y) = match (x_var.get(), y_var.get()) {
                                    (Some(x), Some(y)) => (x, y),
                                    (_, _) => return,
                                };
                                let pts: (Vec<f64>, Vec<f64>) = readings
                                    .get_clone()
                                    .into_iter()
                                    .map(|row| (variable_value(&row, x), variable_value(&row, y)))
                                    .unzip();
                                line_adapter.set_points(pts.0, pts.1);
                            }
                        }
                    },
                    class=move || if straight.get() { "active" } else { "" },
                ) {
                    (move || if straight.get() { "Show Points" } else { "Straight Line" })
                }
            }
            div(
                r#ref=node,
                style="width: 700px; max-width: 100%; overflow: hidden; border: 1px solid #ccc; cursor: grab; touch-action: none; user-select: none;",
                on:mousedown={
                    let down_adapter = graphing.clone();
                    move |ev: MouseEvent| down_adapter.pointer_down(&ev)
                },
                on:mousemove={
                    let move_adapter = graphing.clone();
                    move |ev: MouseEvent| move_adapter.pointer_move(&ev)
                },
                on:mouseup={
                    let up_adapter = graphing.clone();
                    move |_| up_adapter.pointer_up()
                },
                on:mouseleave={
                    let leave_adapter = graphing.clone();
                    move |_| leave_adapter.pointer_up()
                },
                on:wheel={
                    let wheel_adapter = graphing.clone();
                    move |ev: WheelEvent| wheel_adapter.wheel(&ev)
                },
            )
        }
    }
}

#[cfg(not(target_arch = "wasm32"))]
#[component(inline_props)]
fn AnalysisPage(on_back: impl Fn() + 'static, readings: Signal<Vec<Readings>>) -> View {
    let _ = on_back;
    let _ = readings;
    view! { div { "Analysis page is only available in the browser build." } }
}

#[cfg(target_arch = "wasm32")]
fn variable_value(row: &Readings, variable: Observables) -> f64 {
    console_log!("{:?}", row);
    match variable {
        Observables::BobMass => row.bob.mass as f64,
        Observables::PendulumLength => row.length_m as f64,
        Observables::ReleaseAngle => row.angle_deg as f64,
        Observables::ElapsedTime => row.time_s as f64,
        Observables::SwingCounts => row.swings as f64,
    }
}

#[cfg(target_arch = "wasm32")]
fn variable_for_key(key: &str) -> Option<Observables> {
    match key {
        "bob" => Some(Observables::BobMass),
        "length" => Some(Observables::PendulumLength),
        "angle" => Some(Observables::ReleaseAngle),
        "time" => Some(Observables::ElapsedTime),
        "swing" => Some(Observables::SwingCounts),
        _ => None,
    }
}
