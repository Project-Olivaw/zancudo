//! Gait generation: from a velocity command to four foot positions, fifty times a second.
//!
//! ```text
//! Command (vx, vy, yaw rate, height) -> limits and ramps -> cycle phase -> per leg:
//!     phase offset -> stance or swing point -> stride vector -> foot position in the leg frame
//! ```
//!
//! No keyframes: every foot position is computed from the phase and the command. The foot paths
//! are in [`trajectory`]; the reasoning is in `docs/derivations/02-foot-trajectory.md`.
//! Lengths in millimetres, speeds in mm/s and rad/s, `f32` (the ESP32 has an FPU).

#![cfg_attr(not(test), no_std)]
#![cfg_attr(test, allow(clippy::unwrap_used, clippy::expect_used))]

mod generator;
pub mod trajectory;

pub use generator::{FootTarget, Generator};

/// Leg order used everywhere: front left, front right, rear left, rear right.
pub const LEGS: usize = 4;

/// Which gait.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GaitKind {
    /// One foot in the air at a time, lateral sequence. Statically stable with the body sway.
    Walk,
    /// Diagonal pairs together.
    Trot,
}

/// The numbers that define one gait.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct GaitTable {
    /// Duration of one cycle.
    pub period_ms: f32,
    /// Fraction of the cycle a foot is on the ground.
    pub duty: f32,
    /// Cycle phase at which each leg touches down.
    pub phase: [f32; LEGS],
    /// How far the body leans away from the leg in the air.
    pub sway_mm: f32,
    /// Fastest forward speed this gait accepts.
    pub max_speed_mm_s: f32,
}

/// What the operator asks for.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Command {
    /// Forward speed.
    pub vx_mm_s: f32,
    /// Speed to the left.
    pub vy_mm_s: f32,
    /// Turn rate, positive to the left.
    pub wz_rad_s: f32,
}

/// Geometry and limits that do not change with the gait.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Config {
    /// Hip point ahead of the body centre (front legs).
    pub hip_x_mm: f32,
    /// Hip point left of the centre line (left legs).
    pub hip_y_mm: f32,
    /// Leg plane outboard of the hip point.
    pub foot_offset_y_mm: f32,
    /// +1 for front legs, -1 for rear.
    pub fore: [f32; LEGS],
    /// +1 for left legs, -1 for right.
    pub side: [f32; LEGS],
    /// How high a foot lifts in swing.
    pub step_height_mm: f32,
    /// Longest stride any foot may take.
    pub max_step_mm: f32,
    /// Fastest sideways speed.
    pub max_lateral_mm_s: f32,
    /// Fastest turn rate.
    pub max_yaw_rad_s: f32,
    /// Lowest and highest hip height above the foot centres.
    pub height_range_mm: (f32, f32),
    /// How fast a command may change, mm/s per second (yaw scales with it).
    pub accel_mm_s2: f32,
    /// How fast the height may change, mm/s.
    pub height_rate_mm_s: f32,
    /// The walk.
    pub walk: GaitTable,
    /// The trot.
    pub trot: GaitTable,
}

impl Config {
    /// The table of a gait.
    #[must_use]
    pub fn table(&self, kind: GaitKind) -> &GaitTable {
        match kind {
            GaitKind::Walk => &self.walk,
            GaitKind::Trot => &self.trot,
        }
    }
}
