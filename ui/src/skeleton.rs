use crate::experiment::variables::VariablesView;
use crate::experiment::{show_dialog, Experiment};
use engine::experiment::Params;
use sycamore::prelude::*;

#[component]
pub fn Skeleton() -> View {
    let running = create_signal(false);
    let params = create_signal(Params::default());
    let on_toggle = move |_| running.set(!running.get_untracked());
    let dialog_ref = create_node_ref();
    let on_setup = move |_| {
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
            Experiment(running=running, params=params)
            footer(class="bottom") {
                div(class="actions") {
                    button(on:click=on_setup) { "⚙ Setup" }
                    button(disabled=true) { "Results" }
                    button { "Reset" }
                }
                div(class="primary") {
                    button(on:click=on_toggle) { (if running.get() { "Stop" } else { "Start" }) }
                }
            }
        }
        VariablesView(dialog_ref=dialog_ref, params=params)
    }
}
