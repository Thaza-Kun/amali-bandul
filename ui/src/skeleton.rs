use crate::components::header::Header;
use crate::experiment::variables::VariablesView;
use crate::experiment::{Experiment, show_dialog};
use crate::experiment::{Params, Readings};
use crate::views::results::ResultsView;
use sycamore::prelude::*;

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
        div(class="shell") {
            Header {}
            Experiment(
                running=running,
                stop_requested=stop_requested,
                readings=readings,
                params=params,
            )
            footer(class="bottom") {
                div(class="actions") {
                    button(
                        on:click={
                            let dialog_ref = dialog_ref.clone();
                            let stop_requested = stop_requested.clone();
                            let running = running.clone();
                            move |_| {
                                stop_requested.set(false);
                                running.set(false);
                                show_dialog(dialog_ref);
                            }
                        },
                    ) { "⚙ Setup" }
                    button(
                        disabled=move || readings.with(Vec::is_empty),
                        on:click={
                            let results_dialog = results_dialog.clone();
                            move |_| show_dialog(results_dialog)
                        },
                    ) { "Results" }
                    button { "Reset" }
                }
                div(class="primary") {
                    button(
                        on:click={
                            let running = running.clone();
                            let stop_requested = stop_requested.clone();
                            move |_| {
                                if running.get_untracked() {
                                    stop_requested.set(true);
                                } else {
                                    running.set(true);
                                }
                            }
                        },
                    ) { (if running.get() { "Stop" } else { "Start" }) }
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
