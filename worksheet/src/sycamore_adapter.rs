//! Sycamore/DOM binding for [`Graphing`].

use std::cell::{Cell, RefCell};

use sycamore::prelude::*;
use wasm_bindgen::JsCast;
use web_sys::{Element, MouseEvent, WheelEvent};

use crate::graphing::Graph;

const HINT: &str = "Hover the plot to read x/y";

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
    fn pointer_down(&self, ev: &MouseEvent);
    fn pointer_move(&self, ev: &MouseEvent);
    fn pointer_up(&self);
    fn wheel(&self, ev: &WheelEvent);
}

/// Default [`SycamoreAdapter`] over a [`Graphing`].
pub struct GraphingAdapter {
    graph: RefCell<Graph>,
    node: NodeRef,
    drag: Cell<Option<(f64, f64)>>,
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

    /// Replaces the plotted function and redraws; `None` clears the line.
    pub fn set_points(&self, x: Vec<f64>, y: Vec<f64>) {
        self.graph.borrow_mut().set_points(x, y);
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

    fn read_hover(&self, px: f64, py: f64) {
        let (x, y) = self.graph.borrow().data_at(px, py);
        self.hover.set(format!("x = {x:.3}, y = {y:.3}"));
    }

    fn render(&self) {
        let Some(element) = self.element() else {
            return;
        };
        let svg = match self.graph.borrow().render_svg() {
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

    fn pointer_down(&self, ev: &MouseEvent) {
        ev.prevent_default();
        if let Some(point) = self.local_px(ev.client_x(), ev.client_y()) {
            self.drag.set(Some(point));
        }
    }

    fn pointer_move(&self, ev: &MouseEvent) {
        let Some((px, py)) = self.local_px(ev.client_x(), ev.client_y()) else {
            return;
        };

        if let Some((last_x, last_y)) = self.drag.get() {
            self.graph.borrow_mut().pan(px - last_x, py - last_y);
            self.drag.set(Some((px, py)));
            self.render();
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
