use crate::experiment::Experiment;
use sycamore::prelude::*;

#[component]
pub fn Skeleton() -> View {
    let running = create_signal(false);
    let on_toggle = move |_| running.set(!running.get_untracked());

    view! {
        style { (include_str!("styles.css")) }
        div(class="shell") {
            header(class="topbar") {
                h1 { "Makmal Bandul" }
                button(class="lang", aria-label="Language") { "🌐" }
            }
            Experiment(running=running)
            footer(class="bottom") {
                div(class="actions") {
                    button { "⚙ Setup" }
                    button(disabled=true) { "Results" }
                    button { "Reset" }
                }
                div(class="primary") {
                    button(on:click=on_toggle) { (if running.get() { "Stop" } else { "Start" }) }
                }
            }
        }
    }
}
