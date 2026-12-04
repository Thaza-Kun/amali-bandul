#[cfg(target_arch = "wasm32")]
mod app {
    use std::rc::Rc;

    use sycamore::prelude::*;
    use wasm_bindgen::JsCast;
    use web_sys::{Event, HtmlSelectElement, MouseEvent, WheelEvent};
    use worksheet::{Graph, GraphingAdapter, SycamoreAdapter};

    #[component]
    pub fn RuvizChart() -> View {
        let graph = Graph::with_viewport((0.0, 10.0), (-1.5, 1.5));
        let graphing = Rc::new(GraphingAdapter::new(graph));

        let node = graphing.node();

        let mount_adapter = graphing.clone();
        on_mount(move || mount_adapter.draw());

        let graphing_for_line = graphing.clone();
        let graphing_for_func = graphing.clone();
        let graphing_for_reset = graphing.clone();

        // Track current mode for button label
        let is_line_mode = create_signal(false);

        view! {
            div(style="max-width: 840px; margin: 32px auto; font-family: system-ui, sans-serif;") {
                div(style="display: flex; align-items: center; gap: 8px; margin-bottom: 8px;") {
                    button(on:click={
                        let line_adapter = graphing_for_line.clone();
                        let mode_signal = is_line_mode;
                        move |_| {
                            let new_mode = !mode_signal.get();
                            mode_signal.set(new_mode);
                            if new_mode {
                                line_adapter.set_straight_line((5.0, 0.0), 0.0);
                            } else {
                                // Default to sin when switching to points
                                let func = line("sin");
                                let count = 200;
                                let x: Vec<f64> = (0..count)
                                    .map(|i| i as f64 * 10.0 / (count - 1) as f64)
                                    .collect();
                                let y: Vec<f64> = x.iter().map(|v| func(*v)).collect();
                                line_adapter.set_points(x, y);
                            }
                        }
                    }) {
                        (move || if is_line_mode.get() { "Show Points" } else { "Show Line" })
                    }

                    label(r#for="function-select") { "Function" }
                    select(
                        id="function-select",
                        on:change={
                            let func_select_adapter = graphing_for_func.clone();
                            move |ev: Event| {
                                let Some(target) = ev.target() else { return };
                                let Ok(select) = target.dyn_into::<HtmlSelectElement>() else { return };
                                let func = line(&select.value());
                                let count = 200;
                                let x: Vec<f64> = (0..count)
                                    .map(|i| i as f64 * 10.0 / (count - 1) as f64)
                                    .collect();
                                let y: Vec<f64> = x.iter().map(|v| func(*v)).collect();
                                func_select_adapter.set_points(x, y);
                            }
                        },
                    ) {
                        option(value="") { "None" }
                        option(value="sin") { "sin(x)" }
                        option(value="cos") { "cos(x)" }
                        option(value="sum") { "sin(x) + cos(x)" }
                    }
                    button(on:click={
                        let reset_adapter = graphing_for_reset.clone();
                        move |_| reset_adapter.reset()
                    }) {
                        "Reset View"
                    }
                }

                div(
                    r#ref=node,
                    style="width: 800px; max-width: 100%; overflow: hidden; border: 1px solid #ccc; cursor: grab; touch-action: none; user-select: none;",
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

                p(style="min-height: 1.4em; font-size: 0.9rem; color: #333;") {
                    (move || {
                        let hover_adapter = graphing.clone();
                        hover_adapter.hover().get_clone()
                    })
                }
                p(style="font-size: 0.85rem; color: #666;") {
                    "Drag to pan · Scroll to zoom"
                }
            }
        }
    }

    /// Maps the dropdown value to a plotted function.
    fn line(value: &str) -> Box<dyn Fn(f64) -> f64> {
        match value {
            "sin" => Box::new(|x: f64| x.sin()),
            "cos" => Box::new(|x: f64| x.cos()),
            "sum" => Box::new(|x: f64| x.sin() + x.cos()),
            _ => Box::new(|_: f64| 0.0),
        }
    }
}

#[cfg(target_arch = "wasm32")]
#[wasm_bindgen::prelude::wasm_bindgen(start)]
fn worksheet_start() {
    sycamore::render(app::RuvizChart)
}

fn main() {}
