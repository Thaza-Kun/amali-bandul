//! Deterministic Rapier2D pendulum: fixed 60 Hz stepping, one-sided threshold detection and a
//! bounded swing-sample history. No DOM or wall-clock input lives here.

use crate::experiment::{MeasureTool, Params, Stopwatch, G_REFERENCE};
use rapier2d::prelude::*;
use serde::{Deserialize, Serialize};
use std::collections::VecDeque;

/// Fixed simulation timestep (seconds).
pub const FIXED_DT: f32 = 1.0 / 60.0;
/// Maximum accumulated wall time caught up in one frame (seconds, ≤ 15 steps).
pub const MAX_CATCH_UP_S: f32 = 0.25;
/// Swing samples older than this are discarded.
pub const HISTORY_SECONDS: f32 = 5.0;

/// Direction of a threshold crossing.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Direction {
    /// No crossing occurred on this step.
    None,
    /// Angle magnitude decreasing toward the vertical.
    Inward,
    /// Angle magnitude increasing toward the release side.
    Outward,
}

/// Diagnostic sample kept for at most five seconds.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct SwingSample {
    pub t_s: f32,
    pub direction: Direction,
    pub count: u32,
}

/// A fresh, deterministic pendulum run.
pub struct Simulation {
    pipeline: PhysicsPipeline,
    islands: IslandManager,
    broad_phase: DefaultBroadPhase,
    narrow_phase: NarrowPhase,
    bodies: RigidBodySet,
    colliders: ColliderSet,
    joints: ImpulseJointSet,
    multibody_joints: MultibodyJointSet,
    ccd: CCDSolver,
    integration: IntegrationParameters,
    bob: RigidBodyHandle,
    params: Params,
    stopwatch: Stopwatch,
    previous_angle: f32,
    pending_outward: bool,
    count: u32,
    sim_time: f32,
    accumulator: f32,
    samples: VecDeque<SwingSample>,
    /// Release at/below the threshold cannot produce a valid inward starting crossing.
    valid_release: bool,
    frozen: bool,
}

impl Simulation {
    /// Build the world from the current params, placing the bob at the release angle at rest.
    pub fn new(params: &Params) -> Self {
        let params = params.clone().sanitized();
        let length = params.length_m.max(0.0);
        let angle = params.release_angle_deg.to_radians();

        let mut bodies = RigidBodySet::new();
        let mut colliders = ColliderSet::new();
        let mut joints = ImpulseJointSet::new();

        let pivot = bodies.insert(RigidBodyBuilder::fixed().translation(vector![0.0, 0.0]));
        let bob = bodies.insert(
            RigidBodyBuilder::dynamic()
                .translation(vector![length * angle.sin(), -length * angle.cos()])
                .rotation(angle)
                .can_sleep(false),
        );
        // The bob's local +y axis always points back to the pivot, so its rotation follows the
        // swing angle. This keeps the revolute joint at one rotational degree of freedom.
        let anchor = RevoluteJointBuilder::new()
            .local_anchor1(point![0.0, 0.0])
            .local_anchor2(point![0.0, length])
            .contacts_enabled(false);
        joints.insert(pivot, bob, anchor, true);
        colliders.insert_with_parent(
            ColliderBuilder::ball(params.bob.radius.max(0.001)).mass(params.bob.mass.max(0.001)),
            bob,
            &mut bodies,
        );

        Self {
            pipeline: PhysicsPipeline::new(),
            islands: IslandManager::new(),
            broad_phase: DefaultBroadPhase::new(),
            narrow_phase: NarrowPhase::new(),
            bodies,
            colliders,
            joints,
            multibody_joints: MultibodyJointSet::new(),
            ccd: CCDSolver::new(),
            integration: IntegrationParameters::default(),
            bob,
            stopwatch: Stopwatch::default(),
            previous_angle: angle,
            pending_outward: false,
            count: 0,
            sim_time: 0.0,
            accumulator: 0.0,
            samples: VecDeque::new(),
            valid_release: params.release_angle_deg > params.swing_threshold_deg,
            frozen: false,
            params,
        }
    }

    /// Consume a wall-clock frame delta, capped to 0.25 s. Returns the number of steps taken.
    pub fn advance(&mut self, dt: f32) -> u32 {
        if self.frozen || !dt.is_finite() || dt <= 0.0 {
            return 0;
        }
        self.accumulator += dt.min(MAX_CATCH_UP_S);
        let mut steps = 0;
        while self.accumulator >= FIXED_DT && steps < 15 {
            self.step();
            self.accumulator -= FIXED_DT;
            steps += 1;
        }
        if steps == 15 {
            // Drop the remainder: a hidden/throttled tab must not be simulated later.
            self.accumulator = 0.0;
        }
        steps
    }

    /// Advance exactly one fixed step, with no wall-clock input.
    pub fn step(&mut self) {
        if self.frozen || self.params.length_m <= 0.0 {
            return;
        }

        self.pipeline.step(
            &vector![0.0, -G_REFERENCE],
            &self.integration,
            &mut self.islands,
            &mut self.broad_phase,
            &mut self.narrow_phase,
            &mut self.bodies,
            &mut self.colliders,
            &mut self.joints,
            &mut self.multibody_joints,
            &mut self.ccd,
            None,
            &(),
            &(),
        );
        self.sim_time += FIXED_DT;

        let angle = self.angle();
        let threshold = self.params.swing_threshold_deg.to_radians();
        let crossing =
            if self.valid_release && self.previous_angle >= threshold && angle < threshold {
                Direction::Inward
            } else if self.valid_release && self.previous_angle < threshold && angle >= threshold {
                Direction::Outward
            } else {
                Direction::None
            };

        if crossing == Direction::Inward && !self.stopwatch.running && self.count == 0 {
            // First inward crossing starts timing; everything before it is excluded.
            self.stopwatch.start();
        } else if self.stopwatch.running {
            self.stopwatch.tick(FIXED_DT);
            match crossing {
                Direction::Outward => self.pending_outward = true,
                Direction::Inward if self.pending_outward => {
                    self.count += 1;
                    self.pending_outward = false;
                }
                _ => {}
            }
        }

        if crossing != Direction::None {
            self.samples.push_back(SwingSample {
                t_s: self.sim_time,
                direction: crossing,
                count: self.count,
            });
        }
        let cutoff = self.sim_time - HISTORY_SECONDS;
        while self
            .samples
            .front()
            .is_some_and(|sample| sample.t_s < cutoff)
        {
            self.samples.pop_front();
        }

        self.previous_angle = angle;
    }

    /// Signed bob angle from the downward vertical, in radians.
    pub fn angle(&self) -> f32 {
        self.bob_position().map(|(x, y)| x.atan2(-y)).unwrap_or(0.0)
    }

    /// Signed bob angle in degrees for the UI and params readouts.
    pub fn angle_deg(&self) -> f32 {
        self.angle().to_degrees()
    }

    /// Bob centre in physics coordinates (metres, pivot at the origin, y down is negative).
    pub fn bob_position(&self) -> Option<(f32, f32)> {
        self.bodies.get(self.bob).map(|body| {
            let translation = body.translation();
            (translation.x, translation.y)
        })
    }

    /// Stopwatch reading in seconds (zero until the first inward crossing).
    pub fn elapsed(&self) -> f32 {
        self.stopwatch.read()
    }

    /// Complete oscillations counted so far.
    pub fn swing_count(&self) -> u32 {
        self.count
    }

    /// Period of the current run, or zero until a complete oscillation exists.
    pub fn period(&self) -> f32 {
        if self.count == 0 {
            0.0
        } else {
            self.elapsed() / self.count as f32
        }
    }

    pub fn samples(&self) -> &VecDeque<SwingSample> {
        &self.samples
    }

    pub fn is_frozen(&self) -> bool {
        self.frozen
    }

    /// Freeze physics and time so the stop modal can show a stable reading.
    pub fn freeze(&mut self) {
        self.frozen = true;
        self.stopwatch.stop();
    }

    /// The frozen (or live) reading as time/count.
    pub fn reading(&self) -> (f32, u32) {
        (self.elapsed(), self.swing_count())
    }

    pub fn params(&self) -> &Params {
        &self.params
    }
}
