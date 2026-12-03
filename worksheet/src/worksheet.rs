use ruviz::core::{ImageTarget, IntoPlot, Plot, ViewportPoint};
use ruviz_web::{JsPlot, WebCanvasSession};
use web_sys::HtmlCanvasElement;

const MAX: f64 = 10.0;

pub type Point = (f64, f64);

/// An empty graph canvas that accumulates points as they are added.
pub struct Worksheet {
    session: WebCanvasSession,
    points: Vec<Point>,
    width: u32,
    height: u32,
}

impl Worksheet {
    pub fn new(canvas: HtmlCanvasElement) -> Result<Self, String> {
        let width = canvas.width();
        let height = canvas.height();
        let session = WebCanvasSession::new(canvas).map_err(|_| start_error())?;
        let mut worksheet = Self {
            session,
            points: Vec::new(),
            width,
            height,
        };
        worksheet.render()?;
        Ok(worksheet)
    }

    pub fn points(&self) -> &[Point] {
        &self.points
    }

    pub fn is_empty(&self) -> bool {
        self.points.is_empty()
    }

    /// Maps a backing-surface pixel to graph coordinates, or `None` outside the
    /// plotted area.
    pub fn data_at(&self, x: f64, y: f64) -> Option<Point> {
        let session = self.plot_core().prepare_interactive();
        session.resize((self.width, self.height), 1.0);
        session
            .render_to_image(ImageTarget {
                size_px: (self.width, self.height),
                ..ImageTarget::default()
            })
            .ok()?;
        session
            .screen_to_data(ViewportPoint::new(x, y))
            .ok()
            .flatten()
            .map(|data| (data.x, data.y))
    }

    pub fn add(&mut self, (x, y): Point) -> Result<(), String> {
        if !x.is_finite() || !y.is_finite() {
            return Err("point must be finite".to_string());
        }
        self.points.push((x.clamp(0.0, MAX), y.clamp(0.0, MAX)));
        self.render()
    }

    pub fn clear(&mut self) -> Result<(), String> {
        self.points.clear();
        self.render()
    }

    /// ruviz-web renders the plot but only exposes x through `data_x_at`, so
    /// [`Self::data_at`] prepares the same plot in core to get both axes. The
    /// extra frame is a demo-sized cost; a future ruviz-web bridge can expose
    /// the y half directly.
    fn render(&mut self) -> Result<(), String> {
        let plot = self.plot_js();
        self.session
            .set_plot(&plot)
            .map_err(|_| "ruviz could not render the worksheet".to_string())
    }

    fn plot_core(&self) -> Plot {
        let plot = Plot::new().xlim(0.0, MAX).ylim(0.0, MAX).grid(true);
        if self.points.is_empty() {
            return plot;
        }
        let (x, y): (Vec<f64>, Vec<f64>) = self.points.iter().copied().unzip();
        plot.scatter(&x, &y).into_plot()
    }

    fn plot_js(&self) -> JsPlot {
        let mut plot = JsPlot::new();
        plot.xlim(0.0, MAX);
        plot.ylim(0.0, MAX);
        plot.grid(true);
        if !self.points.is_empty() {
            let (x, y): (Vec<f64>, Vec<f64>) = self.points.iter().copied().unzip();
            let _ = plot.scatter(x, y, None);
        }
        plot
    }
}

fn start_error() -> String {
    "ruviz could not start the canvas".to_string()
}
