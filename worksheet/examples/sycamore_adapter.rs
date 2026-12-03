#[cfg(target_arch = "wasm32")]
mod app {
    use std::rc::Rc;

    use sycamore::prelude::*;
    use wasm_bindgen::JsCast;
    use web_sys::{Event, HtmlSelectElement, MouseEvent, WheelEvent};
    use worksheet::{Graph, GraphingAdapter, SycamoreAdapter};

    #[component]
    pub fn RuvizChart() -> View {
        let graphing = Rc::new(GraphingAdapter::new(
            Graph::builder()
                .title("Interactive SVG plot")
                .xlabel("x")
                .ylabel("y")
                .size(800, 450)
                .xlim(0.0, 10.0)
                .ylim(-1.5, 1.5)
                .grid(true)
                .samples(200)
                .build(),
        ));

        let node = graphing.node();

        let mount_adapter = graphing.clone();
        on_mount(move || mount_adapter.draw());

        view! {
            div(style="max-width: 840px; margin: 32px auto; font-family: system-ui, sans-serif;") {
                div(style="display: flex; align-items: center; gap: 8px; margin-bottom: 8px;") {
                    label(r#for="function-select") { "Function" }
                    select(
                        id="function-select",
                        on:change={
                            let select_adapter = graphing.clone();
                            move |ev: Event| {
                                let Some(target) = ev.target() else { return };
                                let Ok(select) = target.dyn_into::<HtmlSelectElement>() else { return };
                                select_adapter.set_line(line(&select.value()));
                            }
                        },
                    ) {
                        option(value="") { "None" }
                        option(value="sin") { "sin(x)" }
                        option(value="cos") { "cos(x)" }
                        option(value="sum") { "sin(x) + cos(x)" }
                    }
                    button(on:click={
                        let reset_adapter = graphing.clone();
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
    fn line(value: &str) -> Option<Box<dyn Fn(f64) -> f64>> {
        match value {
            "sin" => Some(Box::new(|x| x.sin())),
            "cos" => Some(Box::new(|x| x.cos())),
            "sum" => Some(Box::new(|x| x.sin() + x.cos())),
            _ => None,
        }
    }
}

#[cfg(target_arch = "wasm32")]
#[wasm_bindgen::prelude::wasm_bindgen(start)]
fn worksheet_start() {
    sycamore::render(app::RuvizChart)
}

fn main() {}
