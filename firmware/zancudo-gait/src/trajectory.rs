//! The path of one foot over one gait cycle, as pure functions of the leg's phase.
//! Derived in `docs/derivations/02-foot-trajectory.md`.

use core::f32::consts::PI;

use libm::sinf;

/// Where a foot is in its cycle.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CyclePoint {
    /// Position along the stride, in strides: +0.5 at touchdown, -0.5 at lift-off.
    pub along: f32,
    /// Height above the ground as a fraction of the step height, 0 to 1.
    pub lift: f32,
    /// Whether the foot is on the ground.
    pub stance: bool,
}

/// Fractional part, in 0..1, also for negative numbers.
#[must_use]
pub fn frac(x: f32) -> f32 {
    let f = x - libm::floorf(x);
    if f >= 1.0 { 0.0 } else { f }
}

/// Phase of a leg that touches down when the cycle is at `offset`.
#[must_use]
pub fn leg_phase(cycle: f32, offset: f32) -> f32 {
    frac(cycle - offset)
}

/// The foot's place in its cycle. `phase` runs 0..1 from touchdown; the foot is on the ground
/// for the first `duty` of it.
///
/// Stance: a straight line backwards at constant speed. Swing: a cubic that leaves and arrives
/// with the stance velocity, so the foot does not scrub the ground, and a sine-squared lift that
/// leaves and lands with zero vertical speed.
#[must_use]
pub fn cycle_point(phase: f32, duty: f32) -> CyclePoint {
    let duty = duty.clamp(0.05, 0.95);
    if phase < duty {
        return CyclePoint {
            along: 0.5 - phase / duty,
            lift: 0.0,
            stance: true,
        };
    }
    let s = ((phase - duty) / (1.0 - duty)).clamp(0.0, 1.0);
    // Stance velocity in strides per unit of s: the foot keeps it at both ends of the swing.
    let m = -(1.0 - duty) / duty;
    let (s2, s3) = (s * s, s * s * s);
    let h00 = 2.0 * s3 - 3.0 * s2 + 1.0;
    let h10 = s3 - 2.0 * s2 + s;
    let h01 = -2.0 * s3 + 3.0 * s2;
    let h11 = s3 - s2;
    let along = -0.5 * h00 + m * h10 + 0.5 * h01 + m * h11;
    let sn = sinf(PI * s);
    CyclePoint {
        along,
        lift: sn * sn,
        stance: false,
    }
}

/// Middle of a leg's swing, as a cycle phase, for a leg that touches down at `offset`.
#[must_use]
pub fn swing_mid(offset: f32, duty: f32) -> f32 {
    frac(offset - (1.0 - duty) / 2.0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stance_runs_front_to_back_in_a_straight_line() {
        let a = cycle_point(0.0, 0.8);
        let b = cycle_point(0.4, 0.8);
        let c = cycle_point(0.7999, 0.8);
        assert!(a.stance && (a.along - 0.5).abs() < 1e-6 && a.lift == 0.0);
        assert!(b.along.abs() < 1e-6);
        assert!((c.along + 0.5).abs() < 1e-3);
    }

    #[test]
    fn swing_joins_stance_in_position_and_velocity() {
        for duty in [0.55f32, 0.8] {
            let h = 1e-4;
            let stance_speed = -1.0 / duty;
            let before = (cycle_point(duty - h, duty).along - cycle_point(duty - 2.0 * h, duty).along) / h;
            let after = (cycle_point(duty + 2.0 * h, duty).along - cycle_point(duty + h, duty).along) / h;
            assert!((before - stance_speed).abs() < 2e-2);
            assert!(
                (after - stance_speed).abs() < 0.15,
                "duty {duty}: {after} vs {stance_speed}"
            );
            let landing = (cycle_point(1.0 - h, duty).along - cycle_point(1.0 - 2.0 * h, duty).along) / h;
            assert!((landing - stance_speed).abs() < 0.15, "duty {duty}: {landing}");
            assert!((cycle_point(duty, duty).along + 0.5).abs() < 1e-5);
            assert!((cycle_point(0.999_999, duty).along - 0.5).abs() < 1e-3);
        }
    }

    /// Worked numbers from the derivation: mid-swing is over the middle of the stride at full
    /// height, and the lift has no vertical speed at either end.
    #[test]
    fn mid_swing_matches_the_derivation() {
        let mid = cycle_point(0.775, 0.55);
        assert!(!mid.stance && mid.along.abs() < 1e-5 && (mid.lift - 1.0).abs() < 1e-5);
        assert!(cycle_point(0.5501, 0.55).lift < 1e-5);
        assert!(cycle_point(0.9999, 0.55).lift < 1e-5);
        // Trot, duty 0.55: the overshoot behind lift-off is the 0.5324 worked out on the page.
        let low = (0..1000)
            .map(|k| cycle_point(0.55 + 0.45 * k as f32 / 1000.0, 0.55).along)
            .fold(0.0, f32::min);
        assert!((low + 0.5324).abs() < 1e-3, "{low}");
    }

    #[test]
    fn phases_wrap() {
        assert!((leg_phase(0.1, 0.5) - 0.6).abs() < 1e-6);
        assert!((frac(-0.25) - 0.75).abs() < 1e-6);
        assert!((swing_mid(0.5, 0.8) - 0.4).abs() < 1e-6);
        assert!((swing_mid(0.0, 0.8) - 0.9).abs() < 1e-6);
    }
}
