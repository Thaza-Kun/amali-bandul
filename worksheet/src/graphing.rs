//! Framework-agnostic graphing model.
//!
//! [`Graphing`] owns the viewport, the plot configuration and the sampled
//! function. It renders through `ruviz-web` but does not know about Sycamore or
//! DOM events; [`crate::GraphingAdapter`] supplies that glue.

use ruviz_web::JsPlot;
use wasm_bindgen::JsValue;

const DEFAULT_X: (f64, f64) = (0.0, 10.0);
const DEFAULT_Y: (f64, f64) = (-1.5, 1.5);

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
pub struct Graphing {
    viewport: Viewport,
    home: Viewport,
    title: String,
    xlabel: String,
    ylabel: String,
    size: (u32, u32),
    grid: bool,
    samples: usize,
    line: Option<Box<dyn Fn(f64) -> f64>>,
}

impl Graphing {
    pub fn builder() -> GraphingBuilder {
        GraphingBuilder::default()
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

    /// Replaces the plotted function; `None` clears the line.
    pub fn set_line(&mut self, line: Option<Box<dyn Fn(f64) -> f64>>) {
        self.line = line;
    }

    /// Builds a fresh plot for the current viewport.
    pub fn plot(&self) -> JsPlot {
        let mut plot = JsPlot::new();
        plot.size_px(self.size.0, self.size.1);
        if !self.title.is_empty() {
            plot.title(&self.title);
        }
        if !self.xlabel.is_empty() {
            plot.xlabel(&self.xlabel);
        }
        if !self.ylabel.is_empty() {
            plot.ylabel(&self.ylabel);
        }
        plot.xlim(self.viewport.xmin, self.viewport.xmax);
        plot.ylim(self.viewport.ymin, self.viewport.ymax);
        plot.grid(self.grid);

        if let Some(f) = &self.line {
            let span = self.viewport.xmax - self.viewport.xmin;
            let step = span / (self.samples - 1) as f64;
            let x: Vec<f64> = (0..self.samples)
                .map(|i| self.viewport.xmin + i as f64 * step)
                .collect();
            let y: Vec<f64> = x.iter().map(|v| f(*v)).collect();
            let _ = plot.line(x, y, None);
        }

        plot
    }

    pub fn render_svg(&self) -> Result<String, JsValue> {
        self.plot().render_svg()
    }
}

/// Builder for [`Graphing`].
pub struct GraphingBuilder {
    title: String,
    xlabel: String,
    ylabel: String,
    size: (u32, u32),
    grid: bool,
    samples: usize,
    xlim: (f64, f64),
    ylim: (f64, f64),
    line: Option<Box<dyn Fn(f64) -> f64>>,
}

impl Default for GraphingBuilder {
    fn default() -> Self {
        Self {
            title: String::new(),
            xlabel: String::new(),
            ylabel: String::new(),
            size: (800, 450),
            grid: true,
            samples: 200,
            xlim: DEFAULT_X,
            ylim: DEFAULT_Y,
            line: None,
        }
    }
}

impl GraphingBuilder {
    pub fn title(mut self, title: impl Into<String>) -> Self {
        self.title = title.into();
        self
    }

    pub fn xlabel(mut self, xlabel: impl Into<String>) -> Self {
        self.xlabel = xlabel.into();
        self
    }

    pub fn ylabel(mut self, ylabel: impl Into<String>) -> Self {
        self.ylabel = ylabel.into();
        self
    }

    pub fn size(mut self, width: u32, height: u32) -> Self {
        self.size = (width, height);
        self
    }

    pub fn grid(mut self, enabled: bool) -> Self {
        self.grid = enabled;
        self
    }

    pub fn samples(mut self, samples: usize) -> Self {
        self.samples = samples;
        self
    }

    pub fn xlim(mut self, min: f64, max: f64) -> Self {
        self.xlim = (min, max);
        self
    }

    pub fn ylim(mut self, min: f64, max: f64) -> Self {
        self.ylim = (min, max);
        self
    }

    /// Samples `f` across the visible x range on every render.
    pub fn line(mut self, f: impl Fn(f64) -> f64 + 'static) -> Self {
        self.line = Some(Box::new(f));
        self
    }

    pub fn build(self) -> Graphing {
        let size = (self.size.0.max(1), self.size.1.max(1));
        let xlim = finite_range(self.xlim, DEFAULT_X);
        let ylim = finite_range(self.ylim, DEFAULT_Y);
        let viewport = Viewport {
            xmin: xlim.0,
            xmax: xlim.1,
            ymin: ylim.0,
            ymax: ylim.1,
        };

        Graphing {
            viewport,
            home: viewport,
            title: self.title,
            xlabel: self.xlabel,
            ylabel: self.ylabel,
            size,
            grid: self.grid,
            samples: self.samples.max(2),
            line: self.line,
        }
    }
}

/// Keeps a range only when it is finite and increasing.
fn finite_range(range: (f64, f64), fallback: (f64, f64)) -> (f64, f64) {
    if range.0.is_finite() && range.1.is_finite() && range.0 < range.1 {
        range
    } else {
        fallback
    }
}
