//! The generated numbers of `zancudo-params`, shaped into the structures the other crates take.

use zancudo_gait::{Config, GaitTable};
use zancudo_kin::{JointAngles, JointLimits, LegGeometry};
use zancudo_params as p;
use zancudo_safety::Limits;

/// Geometry of leg `leg` (0..4: FL, FR, RL, RR).
#[must_use]
pub fn leg(leg: usize) -> LegGeometry {
    LegGeometry {
        hip_dz_mm: p::HIP_DZ_MM,
        offset_y_mm: p::SIDE[leg] * p::FOOT_OFFSET_Y_MM,
        thigh_mm: p::THIGH_MM,
        shin_mm: p::SHIN_MM,
        fore: p::FORE[leg],
    }
}

/// Joint travel, the same for all legs.
#[must_use]
pub fn joint_limits() -> JointLimits {
    JointLimits {
        abd_out: p::ABD_OUT_RAD,
        hip_out: p::HIP_OUT_RAD,
        knee_fold: p::KNEE_FOLD_RAD,
        reach_fraction: p::REACH_FRACTION,
    }
}

/// The gait generator's configuration.
#[must_use]
pub fn gait() -> Config {
    Config {
        hip_x_mm: p::HIP_X_MM,
        hip_y_mm: p::HIP_Y_MM,
        foot_offset_y_mm: p::FOOT_OFFSET_Y_MM,
        fore: p::FORE,
        side: p::SIDE,
        step_height_mm: p::STEP_HEIGHT_MM,
        max_step_mm: p::MAX_STEP_MM,
        max_lateral_mm_s: p::MAX_LATERAL_MM_S,
        max_yaw_rad_s: p::MAX_YAW_RAD_S,
        height_range_mm: p::HEIGHT_RANGE_MM,
        accel_mm_s2: p::ACCEL_MM_S2,
        height_rate_mm_s: p::HEIGHT_RATE_MM_S,
        walk: GaitTable {
            period_ms: p::WALK_PERIOD_MS,
            duty: p::WALK_DUTY,
            phase: p::WALK_PHASE,
            sway_mm: p::WALK_SWAY_MM,
            max_speed_mm_s: p::WALK_MAX_SPEED_MM_S,
        },
        trot: GaitTable {
            period_ms: p::TROT_PERIOD_MS,
            duty: p::TROT_DUTY,
            phase: p::TROT_PHASE,
            sway_mm: p::TROT_SWAY_MM,
            max_speed_mm_s: p::TROT_MAX_SPEED_MM_S,
        },
    }
}

/// The safety thresholds.
#[must_use]
pub fn safety() -> Limits {
    Limits {
        command_timeout_ms: p::COMMAND_TIMEOUT_MS,
        link_timeout_ms: p::LINK_TIMEOUT_MS,
        load_limit_permille: p::LOAD_LIMIT_PERMILLE,
        load_time_ms: p::LOAD_TIME_MS,
        temperature_limit_c: p::TEMPERATURE_LIMIT_C,
        voltage_low_dv: p::VOLTAGE_LOW_DV,
        voltage_cutoff_dv: p::VOLTAGE_CUTOFF_DV,
        voltage_high_dv: p::VOLTAGE_HIGH_DV,
        voltage_time_ms: p::VOLTAGE_TIME_MS,
        missed_feedback_cycles: p::MISSED_FEEDBACK_CYCLES,
        tilt_limit_ddeg: p::TILT_LIMIT_DDEG,
        sit_ms: p::SIT_MS,
    }
}

const CDEG_PER_RAD: f32 = 18_000.0 / core::f32::consts::PI;

/// A joint angle in radians as centidegrees.
#[must_use]
pub fn rad_to_cdeg(rad: f32) -> i32 {
    libm::roundf(rad * CDEG_PER_RAD) as i32
}

/// Servo `servo`'s tick count for a joint angle in centidegrees.
#[must_use]
pub fn cdeg_to_ticks(servo: usize, cdeg: i32) -> i16 {
    let rad = cdeg as f32 / CDEG_PER_RAD;
    let ticks = p::ZERO_TICKS + p::SERVO_SIGN[servo] * rad * p::TICKS_PER_RAD;
    libm::roundf(ticks).clamp(0.0, 4095.0) as i16
}

/// The joint angle, in centidegrees, at which servo `servo` reads `ticks`.
#[must_use]
pub fn ticks_to_cdeg(servo: usize, ticks: i16) -> i32 {
    let rad = p::SERVO_SIGN[servo] * (f32::from(ticks) - p::ZERO_TICKS) / p::TICKS_PER_RAD;
    rad_to_cdeg(rad)
}

/// The three angles of a leg as centidegrees, in servo order.
#[must_use]
pub fn angles_to_cdeg(q: JointAngles) -> [i32; 3] {
    [rad_to_cdeg(q.abd), rad_to_cdeg(q.hip), rad_to_cdeg(q.knee)]
}
