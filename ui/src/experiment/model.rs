//! Experiment data model (ported from local engine crate; kept in UI so the
//! git `engine` dependency can stay physics-only).
use serde::{Deserialize, Serialize};

pub const G_REFERENCE: f32 = 9.81;
pub const MAX_LENGTH_M: f32 = 0.700;
pub const MIN_LENGTH_M: f32 = 0.0;
pub const PROTRACTOR_MAX_DEG: f32 = 180.0;
pub const MAX_RELEASE_ANGLE_DEG: f32 = 90.0;

fn finite_or(value: f32, fallback: f32) -> f32 {
    if value.is_finite() {
        value
    } else {
        fallback
    }
}

pub trait MeasureTool {
    type Reading;
    fn precision(&self) -> f32;
    fn min_value(&self) -> f32;
    fn max_value(&self) -> f32;
    fn read(&self) -> Self::Reading;
    fn clamp(&self, value: f32) -> f32 {
        finite_or(value, self.min_value()).clamp(self.min_value(), self.max_value())
    }
    fn snap(&self, value: f32) -> f32 {
        let precision = self.precision().max(f32::EPSILON);
        let snapped = (finite_or(value, self.min_value()) / precision).round() * precision;
        self.clamp(snapped)
    }
}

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

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct PendulumBob {
    pub name: String,
    pub mass: f32,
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

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Variable {
    Bob,
    Length,
    ReleaseAngle,
}

impl Variable {
    pub const ORDER: [Variable; 3] = [Variable::Bob, Variable::Length, Variable::ReleaseAngle];
    pub fn next(self) -> Option<Variable> {
        match self {
            Variable::Bob => Some(Variable::Length),
            Variable::Length => Some(Variable::ReleaseAngle),
            Variable::ReleaseAngle => None,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Params {
    pub version: u32,
    pub bob: PendulumBob,
    pub length_m: f32,
    pub release_angle_deg: f32,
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
            angle_role: Role::Constant,
        }
    }
}

impl Params {
    pub fn sanitized(mut self) -> Self {
        self.bob = self.bob.sanitized();
        let rule = Rule {
            current_length: self.length_m,
            ..Rule::default()
        };
        self.length_m = rule.snap(self.length_m);
        let mut protractor = Protractor {
            current_angle: self.release_angle_deg,
            ..Protractor::default()
        };
        protractor.set_release_angle(self.release_angle_deg);
        self.release_angle_deg = protractor.read();
        if !self.swing_threshold_deg.is_finite() {
            self.swing_threshold_deg = 0.0;
        }
        self.swing_threshold_deg = self.swing_threshold_deg.clamp(0.0, MAX_RELEASE_ANGLE_DEG);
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
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub enum Observables {
    PendulumLength,
    BobMass,
    ReleaseAngle,
    ElapsedTime,
    SwingCounts,
}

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
            error_pct,
        })
    }
}
