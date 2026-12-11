use sycamore::prelude::*;

use crate::experiment::Readings;

#[component(inline_props)]
pub fn ResultsView(
    dialog_ref: NodeRef,
    readings: Signal<Vec<Readings>>,
    on_analysis: impl Fn() + 'static,
) -> View {
    view! {
        dialog(r#ref=dialog_ref, class="results-dialog", aria-labelledby="results-title") {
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
                            view=|row: Readings| {
                                view! {
                                    tr {
                                        td { (row.id.to_string()) }
                                        td { (format!("{:.3}", row.length_m)) }
                                        td { (row.bob.name) }
                                        td { (format!("{:.0}", row.angle_deg)) }
                                        td { (format!("{:.2}", row.time_s)) }
                                        td { (row.swings.to_string()) }
                                        td { (format!("{:.2}", row.period_s)) }
                                    }
                                }
                            },
                        )
                    }
                }
            }
            form(method="dialog") { button { "Close" } }
            button(on:click=move |_| on_analysis()) { "Analysis" }
        }
    }
}
