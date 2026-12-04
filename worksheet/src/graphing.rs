//! Framework-agnostic graphing model.
//!
//! [`Graphing`] owns the viewport, the plot configuration and the sampled
//! function. It renders through `ruviz-web` but does not know about Sycamore or
//! DOM events; [`crate::GraphingAdapter`] supplies that glue.

use ruviz::core::Plot;
use sycamore::web::console_log;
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
    pub fn new(xmin: f64, xmax: f64, ymin: f64, ymax: f64) -> Self {
        if xmin == xmax || ymin == ymax {
            if ymax != ymin && xmin == xmax {
                return Self::centered(xmin, (ymin + ymax) / 2.0);
            }
            if ymax == ymin && xmin != xmax {
                return Self::centered((xmin + xmax) / 2.0, ymin);
            }
            return Self::centered(xmin, ymin);
        }
        Self {
            xmin,
            xmax,
            ymin,
            ymax,
        }
    }

    /// Creates a Viewport centered at (x, y) with default size (10x10).
    pub fn centered(x: f64, y: f64) -> Self {
        let half_x = (DEFAULT_X.1 - DEFAULT_X.0) / 2.0;
        let half_y = (DEFAULT_Y.1 - DEFAULT_Y.0) / 2.0;
        Self {
            xmin: x - half_x,
            xmax: x + half_x,
            ymin: y - half_y,
            ymax: y + half_y,
        }
    }

    pub fn fit_data(&self, x: &Vec<f64>, y: &Vec<f64>) -> Self {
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

        console_log!("Old {:?}", self);
        console_log!(
            "New {:?} for {:?} and {:?}",
            Self::new(xmin, xmax, ymin, ymax),
            x,
            y
        );
        Self::new(xmin, xmax, ymin, ymax)
    }

    /// Moves the view opposite to a pixel drag, keeping content under the cursor.
    pub fn panned(&self, dx: f64, dy: f64, size: (u32, u32)) -> Self {
        let width = f64::from(size.0.max(1));
        let height = f64::from(size.1.max(1));
        let sx = (self.xmax - self.xmin) / width;
        let sy = (self.ymax - self.ymin) / height;
        Self::new(
            self.xmin - dx * sx,
            self.xmax - dx * sx,
            self.ymin + dy * sy,
            self.ymax + dy * sy,
        )
    }

    /// Scales around a pixel anchor.
    pub fn zoomed(&self, factor: f64, px: f64, py: f64, size: (u32, u32)) -> Self {
        let (cx, cy) = self.data_at(px, py, size);
        Self::new(
            cx + (self.xmin - cx) * factor,
            cx + (self.xmax - cx) * factor,
            cy + (self.ymin - cy) * factor,
            cy + (self.ymax - cy) * factor,
        )
    }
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
}

/// Mode of the plotted trace.
#[derive(Clone, Debug, PartialEq)]
pub enum GraphDType {
    /// Scatter of (x, y) points.
    Points(Vec<f64>, Vec<f64>),
    /// Infinite straight line: y = slope * (x - anchor.x) + anchor.y.
    Straight { anchor: (f64, f64), slope: f64 },
}

/// A single line plot with an interactive viewport.
pub struct Graph {
    viewport: Viewport,
    // Data for viewport resetting
    home: Viewport,
    size: (u32, u32),
    line: GraphDType,
}

impl Graph {
    pub fn new() -> Graph {
        Self::with_viewport(DEFAULT_X, DEFAULT_Y)
    }

    /// Creates a new Graph with a custom viewport.
    pub fn with_viewport(xlim: (f64, f64), ylim: (f64, f64)) -> Graph {
        let size = (800, 450);
        let viewport = Viewport::new(xlim.0, xlim.1, ylim.0, ylim.1);

        Graph {
            viewport,
            home: viewport,
            size,
            line: GraphDType::Points(vec![], vec![]),
        }
    }

    pub fn set_points(&mut self, x: Vec<f64>, y: Vec<f64>) {
        self.line = GraphDType::Points(x, y);
        self.viewport = self.viewport.fit_data(&self.data_x(), &self.data_y());
    }

    /// Switch to a straight line `y = slope * (x - anchor.x) + anchor.y`.
    pub fn set_straight_line(&mut self, anchor: (f64, f64), slope: f64) {
        self.line = GraphDType::Straight { anchor, slope };
    }

    /// Moves the anchor of the straight line.
    pub fn set_anchor(&mut self, anchor: (f64, f64)) {
        match &mut self.line {
            GraphDType::Straight { anchor: a, .. } => *a = anchor,
            _ => {}
        }
    }

    /// Sets the slope of the straight line.
    pub fn set_slope(&mut self, slope: f64) {
        match &mut self.line {
            GraphDType::Straight { slope: s, .. } => *s = slope,
            _ => {}
        }
    }

    /// Anchor of the straight line, if in straight-line mode.
    pub fn line_anchor(&self) -> Option<(f64, f64)> {
        match self.line {
            GraphDType::Straight { anchor, .. } => Some(anchor),
            _ => None,
        }
    }

    /// Slope of the straight line, if in straight-line mode.
    pub fn line_slope(&self) -> Option<f64> {
        match self.line {
            GraphDType::Straight { slope, .. } => Some(slope),
            _ => None,
        }
    }

    /// X values of the current trace (for scatter mode).
    fn data_x(&self) -> Vec<f64> {
        match self.line {
            GraphDType::Points(ref x, _) => x.clone(),
            _ => vec![],
        }
    }

    /// Y values of the current trace (for scatter mode).
    fn data_y(&self) -> Vec<f64> {
        match self.line {
            GraphDType::Points(_, ref y) => y.clone(),
            _ => vec![],
        }
    }

    pub fn size(&self) -> (u32, u32) {
        self.size
    }

    pub fn viewport(&self) -> Viewport {
        self.viewport
    }

    pub fn line(&self) -> &GraphDType {
        &self.line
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

    pub fn render_svg(&mut self) -> Result<String, JsValue> {
        console_log!("current {:?}", self.viewport);
        console_log!("home {:?}", self.home);
        let mut plot = Plot::new()
            .size_px(self.size.0, self.size.1)
            .xlim(self.viewport.xmin, self.viewport.xmax)
            .ylim(self.viewport.ymin, self.viewport.ymax)
            .grid(true);

        match self.line {
            GraphDType::Points(ref x, ref y) => {
                plot = plot.scatter(x, y).into();
            }
            GraphDType::Straight { anchor, slope } => {
                let x0 = self.viewport.xmin;
                let x1 = self.viewport.xmax;
                let y0 = slope * (x0 - anchor.0) + anchor.1;
                let y1 = slope * (x1 - anchor.0) + anchor.1;
                plot = plot.line(&vec![x0, x1], &vec![y0, y1]).into();
                self.viewport = self.viewport.fit_data(&vec![x0, x1], &vec![y0, y1])
            }
        }

        plot.render_to_svg()
            .map_err(|e| JsValue::from_str(&e.to_string()))
    }
}
