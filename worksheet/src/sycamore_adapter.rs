//! Sycamore/DOM binding for [`Graph`].

use std::cell::{Cell, RefCell};

use sycamore::prelude::*;
use wasm_bindgen::JsCast;
use web_sys::{Element, MouseEvent, WheelEvent};

use crate::graphing::Graph;

const HINT: &str = "Hover the plot to read x/y";
/// Data units within which a cursor counts as grabbing a handle.
const HIT_RADIUS: f64 = 0.35;
/// Data-unit offset from the anchor at which the slope handle sits.
const SLOPE_HANDLE_DX: f64 = 1.0;

/// Operations the Sycamore view needs from a graph adapter.
pub trait SycamoreAdapter {
    /// Element the SVG is mounted into.
    fn node(&self) -> NodeRef;
    /// Renders the current viewport into the node.
    fn draw(&self);
    /// Restores the initial viewport.
    fn reset(&self);
    /// Reactive hover readout.
    fn hover(&self) -> Signal<String>;
    /// Switches the trace to a draggable straight line.
    fn set_straight_line(&self, anchor: (f64, f64), slope: f64);
    fn pointer_down(&self, ev: &MouseEvent);
    fn pointer_move(&self, ev: &MouseEvent);
    fn pointer_up(&self);
    fn wheel(&self, ev: &WheelEvent);
}

/// Which handle is being dragged.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum DragHandle {
    Anchor,
    Slope,
    Pan,
}

/// Default [`SycamoreAdapter`] over a [`Graph`].
pub struct GraphingAdapter {
    graph: RefCell<Graph>,
    node: NodeRef,
    drag: Cell<Option<(DragHandle, (f64, f64))>>,
    hover: Signal<String>,
}

impl GraphingAdapter {
    /// Must be called inside a component/reactive root.
    pub fn new(graph: Graph) -> Self {
        Self {
            graph: RefCell::new(graph),
            node: create_node_ref(),
            drag: Cell::new(None),
            hover: create_signal(HINT.to_string()),
        }
    }

    /// Replaces the plotted points (scatter mode) and redraws.
    pub fn set_points(&self, x: Vec<f64>, y: Vec<f64>) {
        self.graph.borrow_mut().set_points(x, y);
        self.render();
    }

    /// Switches to a straight line and redraws.
    pub fn set_straight_line(&self, anchor: (f64, f64), slope: f64) {
        self.graph.borrow_mut().set_straight_line(anchor, slope);
        self.render();
    }

    fn element(&self) -> Option<Element> {
        self.node.try_get()?.dyn_into().ok()
    }

    /// Maps client coordinates to plot pixels using the rendered node's size.
    fn local_px(&self, client_x: i32, client_y: i32) -> Option<(f64, f64)> {
        let rect = self.element()?.get_bounding_client_rect();
        let (width, height) = self.graph.borrow().size();
        let scale_x = f64::from(width) / rect.width().max(1.0);
        let scale_y = f64::from(height) / rect.height().max(1.0);
        Some((
            (f64::from(client_x) - rect.left()) * scale_x,
            (f64::from(client_y) - rect.top()) * scale_y,
        ))
    }

    /// Maps plot pixels to data coordinates.
    fn px_to_data(&self, px: f64, py: f64) -> Option<(f64, f64)> {
        let graph = self.graph.borrow();
        Some(graph.data_at(px, py))
    }

    /// Squared distance between two points.
    fn dist2(a: (f64, f64), b: (f64, f64)) -> f64 {
        let dx = a.0 - b.0;
        let dy = a.1 - b.1;
        dx * dx + dy * dy
    }

    /// The slope-handle data position for the current straight line.
    fn slope_handle_point(&self) -> Option<(f64, f64)> {
        let graph = self.graph.borrow();
        match (graph.line_anchor(), graph.line_slope()) {
            (Some((ax, ay)), Some(slope)) => {
                Some((ax + SLOPE_HANDLE_DX, ay + slope * SLOPE_HANDLE_DX))
            }
            _ => None,
        }
    }

    fn read_hover(&self, px: f64, py: f64) {
        let (x, y) = self.graph.borrow().data_at(px, py);
        self.hover.set(format!("x = {x:.3}, y = {y:.3}"));
    }

    fn render(&self) {
        let Some(element) = self.element() else {
            return;
        };
        let svg = match self.graph.borrow_mut().render_svg() {
            Ok(svg) => svg,
            Err(e) => {
                console_log!("{:?}", e);
                return;
            }
        };
        element.set_inner_html(&svg);

        // The SVG ships a fixed pixel size; add a viewBox so CSS can scale it.
        let (width, height) = self.graph.borrow().size();
        if let Some(svg) = element.first_element_child() {
            let _ = svg.set_attribute("viewBox", &format!("0 0 {width} {height}"));
            let _ = svg.set_attribute("preserveAspectRatio", "xMidYMid meet");
            let _ = svg.set_attribute("style", "display: block; width: 100%; height: auto;");
        }
    }
}

impl SycamoreAdapter for GraphingAdapter {
    fn node(&self) -> NodeRef {
        self.node
    }

    fn draw(&self) {
        self.render();
    }

    fn reset(&self) {
        self.graph.borrow_mut().reset();
        self.render();
        self.hover.set(HINT.to_string());
    }

    fn hover(&self) -> Signal<String> {
        self.hover
    }

    fn set_straight_line(&self, anchor: (f64, f64), slope: f64) {
        self.graph.borrow_mut().set_straight_line(anchor, slope);
        self.render();
    }

    fn pointer_down(&self, ev: &MouseEvent) {
        ev.prevent_default();
        let Some((px, py)) = self.local_px(ev.client_x(), ev.client_y()) else {
            return;
        };
        let data = self.px_to_data(px, py);

        // If in straight-line mode, check for a handle grab before falling back to pan.
        if let Some((mx, my)) = data {
            if let Some((ax, ay)) = self.graph.borrow().line_anchor() {
                if Self::dist2((mx, my), (ax, ay)) <= HIT_RADIUS * HIT_RADIUS {
                    self.drag.set(Some((DragHandle::Anchor, (mx, my))));
                    return;
                }
            }
            if let Some((hx, hy)) = self.slope_handle_point() {
                if Self::dist2((mx, my), (hx, hy)) <= HIT_RADIUS * HIT_RADIUS {
                    self.drag.set(Some((DragHandle::Slope, (mx, my))));
                    return;
                }
            }
        }

        // Otherwise pan; store pixel coords as the drag reference.
        self.drag.set(Some((DragHandle::Pan, (px, py))));
    }

    fn pointer_move(&self, ev: &MouseEvent) {
        let Some((px, py)) = self.local_px(ev.client_x(), ev.client_y()) else {
            return;
        };
        let data = self.px_to_data(px, py);

        match self.drag.get() {
            Some((DragHandle::Anchor, _)) => {
                if let Some((mx, my)) = data {
                    self.graph.borrow_mut().set_anchor((mx, my));
                    self.render();
                }
            }
            Some((DragHandle::Slope, _)) => {
                if let Some((mx, my)) = data {
                    if let Some((ax, ay)) = self.graph.borrow().line_anchor() {
                        let dx = mx - ax;
                        if dx.abs() > 1e-6 {
                            let slope = (my - ay) / dx;
                            self.graph.borrow_mut().set_slope(slope);
                            self.render();
                        }
                    }
                }
            }
            Some((DragHandle::Pan, (last_px, last_py))) => {
                self.graph.borrow_mut().pan(px - last_px, py - last_py);
                self.drag.set(Some((DragHandle::Pan, (px, py))));
                self.render();
            }
            None => {
                self.read_hover(px, py);
                return;
            }
        }

        self.read_hover(px, py);
    }

    fn pointer_up(&self) {
        self.drag.set(None);
    }

    fn wheel(&self, ev: &WheelEvent) {
        ev.prevent_default();
        let Some((px, py)) = self.local_px(ev.client_x(), ev.client_y()) else {
            return;
        };

        let steps = (ev.delta_y() / 120.0).clamp(-10.0, 10.0);
        self.graph.borrow_mut().zoom(1.1_f64.powf(steps), px, py);
        self.render();
        self.read_hover(px, py);
    }
}
