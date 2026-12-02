use crate::experiment::variables::VariablesView;
use crate::experiment::{show_dialog, Experiment};
use engine::experiment::{ConfirmRow, Params};
use sycamore::prelude::*;

#[component]
pub fn Skeleton() -> View {
    let running = create_signal(false);
    let stop_requested = create_signal(false);
    let readings = create_signal(Vec::<ConfirmRow>::new());
    let params = create_signal(Params::default());
    let on_toggle = move |_| {
        if running.get_untracked() {
            stop_requested.set(true);
        } else {
            running.set(true);
        }
    };
    let dialog_ref = create_node_ref();
    let results_dialog = create_node_ref();
    let on_setup = move |_| {
        stop_requested.set(false);
        running.set(false);
        show_dialog(dialog_ref);
    };

    view! {
        style { (include_str!("styles.css")) }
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
                    button(on:click=on_setup) { "⚙ Setup" }
                    button(
                        disabled=move || readings.with(Vec::is_empty),
                        on:click=move |_| show_dialog(results_dialog),
                    ) {
                        "Results"
                    }
                    button { "Reset" }
                }
                div(class="primary") {
                    button(on:click=on_toggle) { (if running.get() { "Stop" } else { "Start" }) }
                }
            }
        }
        VariablesView(dialog_ref=dialog_ref, params=params)
        ResultsView(dialog_ref=results_dialog, readings=readings)
    }
}

#[component(inline_props)]
fn ResultsView(dialog_ref: NodeRef, readings: Signal<Vec<ConfirmRow>>) -> View {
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
                            view=|row: ConfirmRow| view! {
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
        }
    }
}
