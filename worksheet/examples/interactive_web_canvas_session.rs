#[cfg(target_arch = "wasm32")]
mod app {
    use std::cell::RefCell;
    use std::rc::Rc;

    use ruviz_web::{JsPlot, WebCanvasSession};
    use sycamore::prelude::*;
    use wasm_bindgen::JsCast;
    use web_sys::{HtmlCanvasElement, MouseEvent, WheelEvent};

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

    impl Default for Viewport {
        fn default() -> Self {
            Self {
                xmin: 0.0,
                xmax: 10.0,
                ymin: -1.5,
                ymax: 1.5,
            }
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
        let canvas_ref = create_node_ref();
        let viewport = create_signal(Viewport::default());
        let drag = create_signal(None::<(f64, f64)>);
        let hover = create_signal(HINT.to_string());

        // WebCanvasSession is !Send, so keep it in an Rc<RefCell<...>>.
        let session: Rc<RefCell<Option<WebCanvasSession>>> = Rc::new(RefCell::new(None));
        let session_for_mount = session.clone();
        let session_for_reset = session.clone();
        let session_for_move = session.clone();
        let session_for_wheel = session.clone();

        on_mount(move || {
            let Some(canvas) = element(canvas_ref) else {
                return;
            };
            let Ok(mut session) = WebCanvasSession::new(canvas) else {
                hover.set("Could not start the canvas".to_string());
                return;
            };
            let _ = session.set_plot(&build_plot(viewport.get_untracked()));
            *session_for_mount.borrow_mut() = Some(session);
        });

        view! {
            div(style="max-width: 840px; margin: 32px auto; font-family: system-ui, sans-serif;") {
                div(style="display: flex; gap: 8px; margin-bottom: 8px;") {
                    button(on:click=move |_| {
                        viewport.set(Viewport::default());
                        draw(&session_for_reset, viewport.get_untracked());
                        hover.set(HINT.to_string());
                    }) {
                        "Reset View"
                    }
                }

                canvas(
                    r#ref=canvas_ref,
                    width="800",
                    height="450",
                    style="display: block; width: 100%; height: auto; border: 1px solid #ccc; cursor: grab; touch-action: none; user-select: none;",
                    on:mousedown=move |ev: MouseEvent| {
                        ev.prevent_default();
                        if let Some(canvas) = element(canvas_ref) {
                            drag.set(Some(local_px(&canvas, &ev)));
                        }
                    },
                    on:mousemove=move |ev: MouseEvent| {
                        let Some(canvas) = element(canvas_ref) else { return };
                        let (px, py) = local_px(&canvas, &ev);

                        if let Some((last_x, last_y)) = drag.get() {
                            viewport.set(viewport.get_untracked().panned(px - last_x, py - last_y));
                            drag.set(Some((px, py)));
                            draw(&session_for_move, viewport.get_untracked());
                        }

                        let (x, y) = viewport.get_untracked().data_at(px, py);
                        hover.set(format!("x = {x:.3}, y = {y:.3}"));
                    },
                    on:mouseup=move |_| drag.set(None),
                    on:mouseleave=move |_| drag.set(None),
                    on:wheel=move |ev: WheelEvent| {
                        ev.prevent_default();
                        let Some(canvas) = element(canvas_ref) else { return };
                        let (px, py) = local_px(&canvas, &ev);
                        let steps = (ev.delta_y() / 120.0).clamp(-10.0, 10.0);
                        viewport.set(viewport.get_untracked().zoomed(1.1_f64.powf(steps), px, py));
                        draw(&session_for_wheel, viewport.get_untracked());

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

    /// Rebuilds and rasterizes the plot for the current viewport.
    fn draw(session: &Rc<RefCell<Option<WebCanvasSession>>>, viewport: Viewport) {
        if let Some(session) = session.borrow_mut().as_mut() {
            let _ = session.set_plot(&build_plot(viewport));
        }
    }

    fn build_plot(viewport: Viewport) -> JsPlot {
        let count = 200;
        let x: Vec<f64> = (0..count)
            .map(|i| {
                viewport.xmin + i as f64 * (viewport.xmax - viewport.xmin) / (count - 1) as f64
            })
            .collect();
        let y: Vec<f64> = x.iter().map(|v| v.sin()).collect();

        let mut plot = JsPlot::new();
        plot.size_px(WIDTH as u32, HEIGHT as u32);
        plot.title("Interactive canvas plot");
        plot.xlabel("x");
        plot.ylabel("sin(x)");
        plot.xlim(viewport.xmin, viewport.xmax);
        plot.ylim(viewport.ymin, viewport.ymax);
        plot.grid(true);
        let _ = plot.line(x, y, None);
        plot
    }

    fn element(canvas_ref: NodeRef) -> Option<HtmlCanvasElement> {
        canvas_ref.try_get()?.dyn_into().ok()
    }

    /// Maps a DOM pointer position to the canvas backing-surface pixels.
    fn local_px(canvas: &HtmlCanvasElement, ev: &MouseEvent) -> (f64, f64) {
        let rect = canvas.get_bounding_client_rect();
        let scale_x = f64::from(canvas.width()) / rect.width().max(1.0);
        let scale_y = f64::from(canvas.height()) / rect.height().max(1.0);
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
