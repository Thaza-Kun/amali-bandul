//! Measure tools, experiment data, results and export.
//!
//! This module is browser-independent. All values are stored as `f32`; rounding is applied only
//! when formatting or exporting.

use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

/// Reference gravitational acceleration used for the experiment (m/s²).
pub const G_REFERENCE: f32 = 9.81;
/// Longest reading the supplied rule can take (m).
pub const MAX_LENGTH_M: f32 = 0.700;
/// The physical ruler is unlimited below this range, but a pendulum needs some length.
pub const MIN_LENGTH_M: f32 = 0.0;
/// Instrument range of the protractor (degrees).
pub const PROTRACTOR_MAX_DEG: f32 = 180.0;
/// Accepted release-angle range (degrees).
pub const MAX_RELEASE_ANGLE_DEG: f32 = 90.0;

fn finite_or(value: f32, fallback: f32) -> f32 {
    if value.is_finite() {
        value
    } else {
        fallback
    }
}

/// A real-world measuring instrument: a precision, a range and a reading.
pub trait MeasureTool {
    type Reading;

    fn precision(&self) -> f32;
    fn min_value(&self) -> f32;
    fn max_value(&self) -> f32;
    fn read(&self) -> Self::Reading;

    fn clamp(&self, value: f32) -> f32 {
        finite_or(value, self.min_value()).clamp(self.min_value(), self.max_value())
    }

    /// Round a value to the instrument's smallest division, then clamp it to its range.
    fn snap(&self, value: f32) -> f32 {
        let precision = self.precision().max(f32::EPSILON);
        let snapped = (finite_or(value, self.min_value()) / precision).round() * precision;
        self.clamp(snapped)
    }
}

/// One-metre-class ruler, clamped to the implemented 0.70 m range.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Rule {
    pub precision: f32,
    pub min_length: f32,
    pub max_length: f32,
    pub current_length: f32,
}

impl Default for Rule {
    fn default() -> Self {
        Self {
            precision: 0.01,
            min_length: MIN_LENGTH_M,
            max_length: MAX_LENGTH_M,
            current_length: 0.5,
        }
    }
}

impl MeasureTool for Rule {
    type Reading = f32;

    fn precision(&self) -> f32 {
        finite_or(self.precision, 0.01)
    }
    fn min_value(&self) -> f32 {
        finite_or(self.min_length, MIN_LENGTH_M)
    }
    fn max_value(&self) -> f32 {
        finite_or(self.max_length, MAX_LENGTH_M).max(self.min_value())
    }
    fn read(&self) -> f32 {
        finite_or(self.current_length, self.min_value())
    }
}

/// Stopwatch with a one-hour maximum. Time below a hundredth is stored at full precision.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Stopwatch {
    pub precision: f32,
    pub min_time: f32,
    pub max_time: f32,
    pub elapsed: f32,
    pub running: bool,
}

impl Default for Stopwatch {
    fn default() -> Self {
        Self {
            precision: 0.01,
            min_time: 0.0,
            max_time: 3600.0,
            elapsed: 0.0,
            running: false,
        }
    }
}

impl Stopwatch {
    /// Start counting from zero. The app never starts the stopwatch manually; physics does.
    pub fn start(&mut self) {
        self.elapsed = 0.0;
        self.running = true;
    }

    /// Freeze the reading without discarding it.
    pub fn stop(&mut self) {
        self.running = false;
    }

    /// Add a fixed timestep, saturating at the instrument maximum.
    pub fn tick(&mut self, dt: f32) {
        if !self.running || !dt.is_finite() || dt <= 0.0 {
            return;
        }
        let max = self.max_value();
        self.elapsed = (finite_or(self.elapsed, self.min_value()) + dt).min(max);
        if self.elapsed >= max {
            self.running = false;
        }
    }

    /// Zero the reading and stop.
    pub fn reset(&mut self) {
        self.elapsed = 0.0;
        self.running = false;
    }
}

impl MeasureTool for Stopwatch {
    type Reading = f32;

    fn precision(&self) -> f32 {
        finite_or(self.precision, 0.01)
    }
    fn min_value(&self) -> f32 {
        finite_or(self.min_time, 0.0)
    }
    fn max_value(&self) -> f32 {
        finite_or(self.max_time, 3600.0).max(self.min_value())
    }
    fn read(&self) -> f32 {
        finite_or(self.elapsed, self.min_value())
    }
}

/// Inverted protractor: 0–180° instrument, 0–90° usable release angles.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Protractor {
    pub precision: f32,
    pub min_angle: f32,
    pub max_angle: f32,
    pub current_angle: f32,
}

impl Default for Protractor {
    fn default() -> Self {
        Self {
            precision: 1.0,
            min_angle: 0.0,
            max_angle: PROTRACTOR_MAX_DEG,
            current_angle: 30.0,
        }
    }
}

impl Protractor {
    /// Snap and clamp a release angle to the accepted 0–90° range.
    pub fn set_release_angle(&mut self, angle: f32) {
        self.current_angle = self
            .snap(angle)
            .clamp(self.min_value(), MAX_RELEASE_ANGLE_DEG);
    }
}

impl MeasureTool for Protractor {
    type Reading = f32;

    fn precision(&self) -> f32 {
        finite_or(self.precision, 1.0)
    }
    fn min_value(&self) -> f32 {
        finite_or(self.min_angle, 0.0)
    }
    fn max_value(&self) -> f32 {
        finite_or(self.max_angle, PROTRACTOR_MAX_DEG).max(self.min_value())
    }
    fn read(&self) -> f32 {
        finite_or(self.current_angle, self.min_value())
    }
}

/// A bob with owned data so saved JSON can be deserialized.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct PendulumBob {
    pub name: String,
    /// Mass in kilograms.
    pub mass: f32,
    /// Radius in metres.
    pub radius: f32,
}

impl Default for PendulumBob {
    fn default() -> Self {
        Self {
            name: "100g".into(),
            mass: 0.1,
            radius: 0.0125,
        }
    }
}

impl PendulumBob {
    /// The three supplied preset bobs, in canonical display order.
    pub fn presets() -> [PendulumBob; 3] {
        [
            Self {
                name: "100g".into(),
                mass: 0.1,
                radius: 0.0125,
            },
            Self {
                name: "30g".into(),
                mass: 0.03,
                radius: 0.015,
            },
            Self {
                name: "20g".into(),
                mass: 0.02,
                radius: 0.015,
            },
        ]
    }

    /// Replace corrupt saved values with safe physical values, keeping known preset names as-is.
    pub fn sanitized(mut self) -> Self {
        if !self.mass.is_finite() || self.mass <= 0.0 {
            self = Self::default();
        }
        if !self.radius.is_finite() || self.radius <= 0.0 {
            self.radius = Self::default().radius;
        }
        if self.name.trim().is_empty() {
            self.name = Self::default().name;
        }
        self
    }
}

/// Whether a variable is held constant or deliberately manipulated in a trial.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Role {
    Constant,
    Manipulated,
}

impl Default for Role {
    fn default() -> Self {
        Self::Constant
    }
}

/// The three variables a student can manipulate.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Variable {
    Bob,
    Length,
    ReleaseAngle,
}

impl Variable {
    /// Canonical display/table order.
    pub const ORDER: [Variable; 3] = [Variable::Bob, Variable::Length, Variable::ReleaseAngle];

    pub fn next(self) -> Option<Variable> {
        match self {
            Variable::Bob => Some(Variable::Length),
            Variable::Length => Some(Variable::ReleaseAngle),
            Variable::ReleaseAngle => None,
        }
    }
}

/// Persisted experiment parameters. Missing or unknown JSON fields are tolerated.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Params {
    pub version: u32,
    pub bob: PendulumBob,
    pub length_m: f32,
    pub release_angle_deg: f32,
    /// Vertical (0°); no UI control, changeable only through data/code.
    pub swing_threshold_deg: f32,
    pub bob_role: Role,
    pub length_role: Role,
    pub angle_role: Role,
}

impl Default for Params {
    fn default() -> Self {
        Self {
            version: 1,
            bob: PendulumBob::default(),
            length_m: 0.5,
            release_angle_deg: 30.0,
            swing_threshold_deg: 0.0,
            bob_role: Role::Manipulated,
            length_role: Role::Constant,
            angle_role: Role::Manipulated,
        }
    }
}

impl Params {
    /// Clamp all persisted values to their accepted ranges without touching unrelated fields.
    pub fn sanitized(mut self) -> Self {
        self.version = if self.version == 0 { 1 } else { self.version };
        self.bob = self.bob.sanitized();
        self.length_m =
            finite_or(self.length_m, Self::default().length_m).clamp(MIN_LENGTH_M, MAX_LENGTH_M);
        self.release_angle_deg =
            finite_or(self.release_angle_deg, Self::default().release_angle_deg)
                .clamp(0.0, MAX_RELEASE_ANGLE_DEG)
                .round();
        self.swing_threshold_deg =
            finite_or(self.swing_threshold_deg, 0.0).clamp(0.0, MAX_RELEASE_ANGLE_DEG);
        self
    }

    pub fn role(&self, variable: Variable) -> Role {
        match variable {
            Variable::Bob => self.bob_role,
            Variable::Length => self.length_role,
            Variable::ReleaseAngle => self.angle_role,
        }
    }

    pub fn set_role(&mut self, variable: Variable, role: Role) {
        match variable {
            Variable::Bob => self.bob_role = role,
            Variable::Length => self.length_role = role,
            Variable::ReleaseAngle => self.angle_role = role,
        }
    }

    /// First manipulated variable in canonical order, or `None` if all are constant.
    pub fn first_manipulated(&self) -> Option<Variable> {
        Variable::ORDER
            .iter()
            .copied()
            .find(|variable| self.role(*variable) == Role::Manipulated)
    }

    /// Values in canonical variable order for export/analysis.
    pub fn value(&self, variable: Variable) -> f32 {
        match variable {
            Variable::Bob => self.bob.mass,
            Variable::Length => self.length_m,
            Variable::ReleaseAngle => self.release_angle_deg,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub enum Observables {
    PendulumLength,
    BobMass,
    ReleaseAngle,
    ElapsedTime,
    SwingCounts,
}

/// One row of the readings table.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Readings {
    pub id: u32,
    pub bob: PendulumBob,
    pub length_m: f32,
    pub angle_deg: f32,
    pub time_s: f32,
    pub swings: u32,
    pub period_s: f32,
    pub g_ms2: f32,
    pub error_pct: f32,
}

impl Readings {
    /// Build a valid reading. Zero swings (or a non-finite time) yields no row at all.
    pub fn new(id: u32, params: &Params, time_s: f32, swings: u32) -> Option<Self> {
        if swings == 0 || !time_s.is_finite() || time_s <= 0.0 {
            return None;
        }
        let period_s = time_s / swings as f32;
        if !period_s.is_finite() || period_s <= 0.0 {
            return None;
        }
        let omega_sq = 4.0 * std::f32::consts::PI * std::f32::consts::PI;
        let g_ms2 = omega_sq * params.length_m / (period_s * period_s);
        if !g_ms2.is_finite() {
            return None;
        }
        let error_pct = (g_ms2 - G_REFERENCE).abs() / G_REFERENCE * 100.0;
        Some(Self {
            id,
            bob: params.bob.clone(),
            length_m: params.length_m,
            angle_deg: params.release_angle_deg,
            time_s,
            swings,
            period_s,
            g_ms2,
            error_pct: finite_or(error_pct, 0.0),
        })
    }
}

/// Summary computed over valid trials. It is available to exports; the wireframe has no widget.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Results {
    pub mean_period_s: f32,
    pub g_ms2: f32,
    pub error_pct: f32,
    pub trials_analysed: u32,
}

impl Default for Results {
    fn default() -> Self {
        Self {
            mean_period_s: 0.0,
            g_ms2: 0.0,
            error_pct: 0.0,
            trials_analysed: 0,
        }
    }
}

impl Results {
    /// Mean period and mean per-trial g; error is derived from that mean g.
    pub fn from_rows(rows: &[Readings]) -> Self {
        let valid: Vec<&Readings> = rows
            .iter()
            .filter(|row| {
                row.swings >= 1
                    && row.period_s.is_finite()
                    && row.g_ms2.is_finite()
                    && row.error_pct.is_finite()
            })
            .collect();
        if valid.is_empty() {
            return Self::default();
        }
        let count = valid.len() as f32;
        let mean_period_s = valid.iter().map(|row| row.period_s).sum::<f32>() / count;
        let g_ms2 = valid.iter().map(|row| row.g_ms2).sum::<f32>() / count;
        let error_pct = (g_ms2 - G_REFERENCE).abs() / G_REFERENCE * 100.0;
        Self {
            mean_period_s,
            g_ms2,
            error_pct,
            trials_analysed: valid.len() as u32,
        }
    }
}

/// Round to `decimals` places for display/export; full-precision values stay in the structs.
pub fn rounded(value: f32, decimals: u32) -> f32 {
    if !value.is_finite() {
        return 0.0;
    }
    let scale = 10_f32.powi(decimals as i32);
    (value * scale).round() / scale
}

fn json_row(row: &Readings) -> BTreeMap<&'static str, f32> {
    let mut map = BTreeMap::new();
    map.insert("length_m", rounded(row.length_m, 3));
    map.insert("angle_deg", rounded(row.angle_deg, 0));
    map.insert("time_s", rounded(row.time_s, 2));
    map.insert("period_s", rounded(row.period_s, 2));
    map.insert("g_ms2", rounded(row.g_ms2, 2));
    map.insert("error_pct", rounded(row.error_pct, 1));
    map
}

/// JSON export: `{ version, params, trials[], results }`.
pub fn to_json(params: &Params, rows: &[Readings], results: &Results) -> String {
    let trials: Vec<serde_json::Value> = rows
        .iter()
        .map(|row| {
            let mut values = json_row(row);
            serde_json::json!({
                "id": row.id,
                "bob": row.bob,
                "swings": row.swings,
                "length_m": values.remove("length_m"),
                "angle_deg": values.remove("angle_deg"),
                "time_s": values.remove("time_s"),
                "period_s": values.remove("period_s"),
                "g_ms2": values.remove("g_ms2"),
                "error_pct": values.remove("error_pct"),
            })
        })
        .collect();
    serde_json::json!({
        "version": params.version,
        "params": params,
        "trials": trials,
        "results": {
            "mean_period_s": rounded(results.mean_period_s, 2),
            "g_ms2": rounded(results.g_ms2, 2),
            "error_pct": rounded(results.error_pct, 1),
            "trials_analysed": results.trials_analysed,
        }
    })
    .to_string()
}

fn csv_field(value: &str) -> String {
    if value.contains([',', '"', '\n', '\r']) {
        format!("\"{}\"", value.replace('"', "\"\""))
    } else {
        value.to_string()
    }
}

/// CSV export with one row per valid trial, rounded per the canonical rounding rules.
pub fn to_csv(rows: &[Readings]) -> String {
    let mut out =
        String::from("trial,length_m,angle_deg,bob,time_s,swings,period_s,g_ms2,error_pct\n");
    for row in rows.iter().filter(|row| row.swings >= 1) {
        out.push_str(&format!(
            "{},{},{},{},{},{},{},{},{}\n",
            row.id,
            rounded(row.length_m, 3),
            rounded(row.angle_deg, 0),
            csv_field(&row.bob.name),
            rounded(row.time_s, 2),
            row.swings,
            rounded(row.period_s, 2),
            rounded(row.g_ms2, 2),
            rounded(row.error_pct, 1),
        ));
    }
    out
}
