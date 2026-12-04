#[cfg(target_arch = "wasm32")]
mod app {
    use ruviz::core::Plot;
    use sycamore::prelude::*;
    use wasm_bindgen::JsCast;
    use web_sys::{Element, MouseEvent, WheelEvent};

    const WIDTH: f64 = 800.0;
    const HEIGHT: f64 = 450.0;
    const HINT: &str = "Hover the plot to read x/y";

    #[derive(Clone, Copy)]
    struct Viewport {
        xmin: f64,
        xmax: f64,
        ymin: f64,
        ymax: f64,
    }

    impl Viewport {
        fn new(xmin: f64, xmax: f64, ymin: f64, ymax: f64) -> Option<Self> {
            if xmin == xmax || ymin == ymax {
                return None;
            }
            Some(Self {
                xmin,
                xmax,
                ymin,
                ymax,
            })
        }
    }

    impl Default for Viewport {
        fn default() -> Self {
            Self::new(0.0, 10.0, -1.5, 1.5).unwrap()
        }
    }

    impl Viewport {
        fn data_at(self, px: f64, py: f64) -> (f64, f64) {
            (
                self.xmin + px / WIDTH * (self.xmax - self.xmin),
                self.ymax - py / HEIGHT * (self.ymax - self.ymin),
            )
        }

        /// Moves the view opposite to a pixel drag, keeping content under the cursor.
        fn panned(self, dx: f64, dy: f64) -> Self {
            let sx = (self.xmax - self.xmin) / WIDTH;
            let sy = (self.ymax - self.ymin) / HEIGHT;
            Self {
                xmin: self.xmin - dx * sx,
                xmax: self.xmax - dx * sx,
                ymin: self.ymin + dy * sy,
                ymax: self.ymax + dy * sy,
            }
        }

        fn zoomed(self, factor: f64, px: f64, py: f64) -> Self {
            let (cx, cy) = self.data_at(px, py);
            Self {
                xmin: cx + (self.xmin - cx) * factor,
                xmax: cx + (self.xmax - cx) * factor,
                ymin: cy + (self.ymin - cy) * factor,
                ymax: cy + (self.ymax - cy) * factor,
            }
        }
    }

    #[component]
    pub fn RuvizChart() -> View {
        let plot_ref = create_node_ref();
        let viewport = create_signal(Viewport::default());
        let drag = create_signal(None::<(f64, f64)>);
        let hover = create_signal(HINT.to_string());

        on_mount(move || draw(plot_ref, viewport.get_untracked()));

        view! {
            div(style="max-width: 840px; margin: 32px auto; font-family: system-ui, sans-serif;") {
                div(style="display: flex; gap: 8px; margin-bottom: 8px;") {
                    button(on:click=move |_| {
                        viewport.set(Viewport::default());
                        draw(plot_ref, viewport.get_untracked());
                        hover.set(HINT.to_string());
                    }) {
                        "Reset View"
                    }
                }

                div(
                    r#ref=plot_ref,
                    style="width: 800px; max-width: 100%; overflow: hidden; border: 1px solid #ccc; cursor: grab; touch-action: none; user-select: none;",
                    on:mousedown=move |ev: MouseEvent| {
                        ev.prevent_default();
                        if let Some(plot) = element(plot_ref) {
                            drag.set(Some(local_px(&plot, &ev)));
                        }
                    },
                    on:mousemove=move |ev: MouseEvent| {
                        let Some(plot) = element(plot_ref) else { return };
                        let (px, py) = local_px(&plot, &ev);

                        if let Some((last_x, last_y)) = drag.get() {
                            viewport.set(viewport.get_untracked().panned(px - last_x, py - last_y));
                            drag.set(Some((px, py)));
                            draw(plot_ref, viewport.get_untracked());
                        }

                        let (x, y) = viewport.get_untracked().data_at(px, py);
                        hover.set(format!("x = {x:.3}, y = {y:.3}"));
                    },
                    on:mouseup=move |_| drag.set(None),
                    on:mouseleave=move |_| drag.set(None),
                    on:wheel=move |ev: WheelEvent| {
                        ev.prevent_default();
                        let Some(plot) = element(plot_ref) else { return };
                        let (px, py) = local_px(&plot, &ev);
                        let steps = (ev.delta_y() / 120.0).clamp(-10.0, 10.0);
                        viewport.set(viewport.get_untracked().zoomed(1.1_f64.powf(steps), px, py));
                        draw(plot_ref, viewport.get_untracked());

                        let (x, y) = viewport.get_untracked().data_at(px, py);
                        hover.set(format!("x = {x:.3}, y = {y:.3}"));
                    },
                )

                p(style="min-height: 1.4em; font-size: 0.9rem; color: #333;") {
                    (move || hover.get_clone())
                }
                p(style="font-size: 0.85rem; color: #666;") {
                    "Drag to pan · Scroll to zoom"
                }
            }
        }
    }

    /// Renders the current viewport to SVG and replaces the plot's DOM nodes.
    fn draw(plot_ref: NodeRef, viewport: Viewport) {
        let Some(plot) = element(plot_ref) else {
            return;
        };
        let Ok(svg) = build_plot(viewport).render_to_svg() else {
            return;
        };
        plot.set_inner_html(&svg);
        // The SVG ships a fixed pixel size; add a viewBox so CSS can scale it.
        if let Some(svg) = plot.first_element_child() {
            let _ = svg.set_attribute("viewBox", "0 0 800 450");
            let _ = svg.set_attribute("preserveAspectRatio", "xMidYMid meet");
            let _ = svg.set_attribute("style", "display: block; width: 100%; height: auto;");
        }
    }

    fn build_plot(viewport: Viewport) -> Plot {
        let count = 200;
        let x: Vec<f64> = (0..count)
            .map(|i| {
                viewport.xmin + i as f64 * (viewport.xmax - viewport.xmin) / (count - 1) as f64
            })
            .collect();
        let y: Vec<f64> = x.iter().map(|v| v.sin()).collect();

        Plot::new()
            .size_px(WIDTH as u32, HEIGHT as u32)
            .xlim(viewport.xmin, viewport.xmax)
            .ylim(viewport.ymin, viewport.ymax)
            .grid(true)
            .line(&x, &y)
            .into()
    }

    fn element(plot_ref: NodeRef) -> Option<Element> {
        plot_ref.try_get()?.dyn_into().ok()
    }

    /// Maps a DOM pointer position to the fixed-size SVG coordinate space.
    fn local_px(plot: &Element, ev: &MouseEvent) -> (f64, f64) {
        let rect = plot.get_bounding_client_rect();
        let scale_x = WIDTH / rect.width().max(1.0);
        let scale_y = HEIGHT / rect.height().max(1.0);
        (
            (f64::from(ev.client_x()) - rect.left()) * scale_x,
            (f64::from(ev.client_y()) - rect.top()) * scale_y,
        )
    }
}

#[cfg(target_arch = "wasm32")]
#[wasm_bindgen::prelude::wasm_bindgen(start)]
fn worksheet_start() {
    sycamore::render(app::RuvizChart)
}

fn main() {}
