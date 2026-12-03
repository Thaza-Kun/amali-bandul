//! Framework-agnostic graphing model.
//!
//! [`Graphing`] owns the viewport, the plot configuration and the sampled
//! function. It renders through `ruviz-web` but does not know about Sycamore or
//! DOM events; [`crate::GraphingAdapter`] supplies that glue.

use ruviz_web::JsPlot;
use wasm_bindgen::JsValue;

const DEFAULT_X: (f64, f64) = (0.0, 10.0);
const DEFAULT_Y: (f64, f64) = (0.0, 10.0);

/// Visible data rectangle.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Viewport {
    pub xmin: f64,
    pub xmax: f64,
    pub ymin: f64,
    pub ymax: f64,
}

impl Viewport {
    /// Maps a pixel in a `size`-pixel plot to data coordinates.
    // shortcut: whole-image mapping ignores ruviz margins, upgrade if hover must match tick labels exactly.
    pub fn data_at(&self, px: f64, py: f64, size: (u32, u32)) -> (f64, f64) {
        let width = f64::from(size.0.max(1));
        let height = f64::from(size.1.max(1));
        (
            self.xmin + px / width * (self.xmax - self.xmin),
            self.ymax - py / height * (self.ymax - self.ymin),
        )
    }

    pub fn fit_data(&self, x: &Vec<f64>, y: &Vec<f64>, size: (u32, u32)) -> Self {
        let xmin = x
            .iter()
            .fold(f64::MAX, |acc, x| if x <= &acc { *x } else { acc });
        let xmax = x
            .iter()
            .fold(f64::MIN, |acc, x| if x >= &acc { *x } else { acc });
        let ymin = y
            .iter()
            .fold(f64::MAX, |acc, y| if y <= &acc { *y } else { acc });
        let ymax = y
            .iter()
            .fold(f64::MIN, |acc, y| if y >= &acc { *y } else { acc });

        let (xmin, ymin) = self.data_at(xmin, ymin, size);
        let (xmax, ymax) = self.data_at(xmax, ymax, size);
        Self {
            xmin,
            xmax,
            ymin,
            ymax,
        }
    }

    /// Moves the view opposite to a pixel drag, keeping content under the cursor.
    pub fn panned(&self, dx: f64, dy: f64, size: (u32, u32)) -> Self {
        let width = f64::from(size.0.max(1));
        let height = f64::from(size.1.max(1));
        let sx = (self.xmax - self.xmin) / width;
        let sy = (self.ymax - self.ymin) / height;
        Self {
            xmin: self.xmin - dx * sx,
            xmax: self.xmax - dx * sx,
            ymin: self.ymin + dy * sy,
            ymax: self.ymax + dy * sy,
        }
    }

    /// Scales around a pixel anchor.
    pub fn zoomed(&self, factor: f64, px: f64, py: f64, size: (u32, u32)) -> Self {
        let (cx, cy) = self.data_at(px, py, size);
        Self {
            xmin: cx + (self.xmin - cx) * factor,
            xmax: cx + (self.xmax - cx) * factor,
            ymin: cy + (self.ymin - cy) * factor,
            ymax: cy + (self.ymax - cy) * factor,
        }
    }
}

/// A single line plot with an interactive viewport.
pub struct Graph {
    viewport: Viewport,
    // Data for viewport resetting
    home: Viewport,
    size: (u32, u32),
    data: (Vec<f64>, Vec<f64>),
}

impl Graph {
    pub fn new() -> Graph {
        let size = (800, 450);
        let xlim = DEFAULT_X;
        let ylim = DEFAULT_Y;
        let viewport = Viewport {
            xmin: xlim.0,
            xmax: xlim.1,
            ymin: ylim.0,
            ymax: ylim.1,
        };

        Graph {
            viewport,
            home: viewport,
            size,
            data: (vec![], vec![]),
        }
    }
    pub fn set_points(&mut self, x: Vec<f64>, y: Vec<f64>) {
        self.data = (x, y);
        self.viewport = self
            .viewport
            .fit_data(&self.data.0, &self.data.1, self.size);
    }

    pub fn size(&self) -> (u32, u32) {
        self.size
    }

    pub fn data_at(&self, px: f64, py: f64) -> (f64, f64) {
        self.viewport.data_at(px, py, self.size)
    }

    pub fn pan(&mut self, dx: f64, dy: f64) {
        self.viewport = self.viewport.panned(dx, dy, self.size);
    }

    pub fn zoom(&mut self, factor: f64, px: f64, py: f64) {
        let factor = if factor.is_finite() {
            factor.clamp(0.05, 20.0)
        } else {
            1.0
        };
        self.viewport = self.viewport.zoomed(factor, px, py, self.size);
    }

    /// Restores the viewport captured at build time.
    pub fn reset(&mut self) {
        self.viewport = self.home;
    }

    pub fn render_svg(&self) -> Result<String, JsValue> {
        let mut plot = JsPlot::new();
        plot.size_px(self.size.0, self.size.1);
        plot.xlim(self.viewport.xmin, self.viewport.xmax);
        plot.ylim(self.viewport.ymin, self.viewport.ymax);
        plot.grid(true);
        plot.scatter(self.data.0.clone(), self.data.1.clone(), None)?;
        plot.render_svg()
    }
}
