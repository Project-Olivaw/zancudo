//! Inverse kinematics that always answers: targets out of reach are pulled in, angles outside
//! the joint limits are clamped, and the caller is told which happened.

use libm::sqrtf;

use crate::{JointAngles, LegGeometry, Unreachable};

/// Joint travel, radians, in each leg's "outward" sense so one set serves all four legs.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct JointLimits {
    /// Abduction, positive = foot away from the centre line.
    pub abd_out: (f32, f32),
    /// Hip pitch, positive = thigh away from the body (forward on front legs).
    pub hip_out: (f32, f32),
    /// Knee, positive = folded.
    pub knee_fold: (f32, f32),
    /// Keep the leg this far from fully straight, as a fraction of the reach (0.98 = 2 %).
    pub reach_fraction: f32,
}

/// The answer of [`solve`].
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Solved {
    /// Angles inside the limits.
    pub angles: JointAngles,
    /// The target was out of reach and was pulled towards the hip.
    pub reach_clamped: bool,
    /// At least one angle hit a joint limit.
    pub limit_clamped: bool,
}

fn clamp(v: f32, (lo, hi): (f32, f32)) -> (f32, bool) {
    if v < lo {
        (lo, true)
    } else if v > hi {
        (hi, true)
    } else {
        (v, false)
    }
}

/// Angles for `foot`, as close as the leg can get. `side` is +1 for left legs, -1 for right.
///
/// A target beyond the reach is moved along the line to the hip pitch axis until it is at
/// `reach_fraction` of the full reach; a target above or inside the hip is refused.
///
/// # Errors
///
/// [`Unreachable::InsideHip`] and [`Unreachable::NotFinite`]: there is no sensible nearest point,
/// and the caller should hold its last good angles.
pub fn solve(
    leg: &LegGeometry,
    limits: &JointLimits,
    side: f32,
    foot: [f32; 3],
) -> Result<Solved, Unreachable> {
    let mut reach_clamped = false;
    let angles = match leg.inverse(foot) {
        Ok(q) if in_reach(leg, limits, foot) => q,
        Ok(_) | Err(Unreachable::TooFar | Unreachable::TooClose) => {
            reach_clamped = true;
            leg.inverse(pull_in(leg, limits, foot)?)?
        }
        Err(e) => return Err(e),
    };
    let (abd_out, c1) = clamp(side * angles.abd, limits.abd_out);
    let (hip_out, c2) = clamp(-leg.fore * angles.hip, limits.hip_out);
    let (fold, c3) = clamp(leg.fore * angles.knee, limits.knee_fold);
    let angles = JointAngles {
        abd: side * abd_out,
        hip: -leg.fore * hip_out,
        knee: leg.fore * fold,
    };
    Ok(Solved {
        angles,
        reach_clamped,
        limit_clamped: c1 || c2 || c3,
    })
}

/// Distance from the hip pitch axis to the foot, in the leg plane, and the plane coordinates.
fn planar(leg: &LegGeometry, foot: [f32; 3]) -> Result<(f32, f32, f32), Unreachable> {
    let [x, y, z] = foot;
    let w2 = y * y + z * z - leg.offset_y_mm * leg.offset_y_mm;
    if !w2.is_finite() || !x.is_finite() {
        return Err(Unreachable::NotFinite);
    }
    if w2 <= 0.0 {
        return Err(Unreachable::InsideHip);
    }
    let zs = -sqrtf(w2) - leg.hip_dz_mm;
    Ok((sqrtf(x * x + zs * zs), x, zs))
}

fn in_reach(leg: &LegGeometry, limits: &JointLimits, foot: [f32; 3]) -> bool {
    planar(leg, foot).is_ok_and(|(dist, _, _)| dist <= limits.reach_fraction * leg.max_reach_mm())
}

/// Move the target along the line through the hip pitch axis so the leg can reach it.
fn pull_in(leg: &LegGeometry, limits: &JointLimits, foot: [f32; 3]) -> Result<[f32; 3], Unreachable> {
    let (dist, x, zs) = planar(leg, foot)?;
    let far = limits.reach_fraction * leg.max_reach_mm();
    let near = (leg.thigh_mm - leg.shin_mm).abs() + 1.0;
    let want = dist.clamp(near, far);
    let k = if dist > 1e-3 { want / dist } else { 1.0 };
    let (x2, zs2) = if dist > 1e-3 {
        (x * k, zs * k)
    } else {
        (0.0, -want)
    };
    // Back to the leg frame: keep the abduction angle the target asked for.
    let v_old = zs + leg.hip_dz_mm;
    let v_new = zs2 + leg.hip_dz_mm;
    if v_new >= 0.0 {
        return Err(Unreachable::InsideHip);
    }
    let d = leg.offset_y_mm;
    let abd = libm::atan2f(foot[2], foot[1]) - libm::atan2f(v_old, d);
    let (s, c) = (libm::sinf(abd), libm::cosf(abd));
    Ok([x2, d * c - v_new * s, d * s + v_new * c])
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tests::FL;

    const DEG: f32 = core::f32::consts::PI / 180.0;
    const LIMITS: JointLimits = JointLimits {
        abd_out: (-20.0 * DEG, 20.0 * DEG),
        hip_out: (0.0, 95.0 * DEG),
        knee_fold: (0.0, 120.0 * DEG),
        reach_fraction: 0.98,
    };

    #[test]
    fn a_reachable_target_is_untouched() {
        let s = solve(&FL, &LIMITS, 1.0, [10.0, 27.5, -100.0]).unwrap();
        assert!(!s.reach_clamped && !s.limit_clamped);
        let p = FL.forward(s.angles);
        assert!((p[0] - 10.0).abs() < 0.01 && (p[2] + 100.0).abs() < 0.01);
    }

    #[test]
    fn a_target_too_far_is_pulled_to_the_reach() {
        let s = solve(&FL, &LIMITS, 1.0, [0.0, 27.5, -200.0]).unwrap();
        assert!(s.reach_clamped);
        let p = FL.forward(s.angles);
        assert!((p[2] - (25.0 - 0.98 * 160.0)).abs() < 0.05, "{p:?}");
        assert!(p[0].abs() < 0.05 && (p[1] - 27.5).abs() < 0.05);
    }

    #[test]
    fn angles_never_leave_the_limits() {
        for xi in -20..=20 {
            for yi in -8..=8 {
                for zi in 0..=12 {
                    let foot = [
                        xi as f32 * 10.0,
                        27.5 + yi as f32 * 10.0,
                        -40.0 - zi as f32 * 12.0,
                    ];
                    let Ok(s) = solve(&FL, &LIMITS, 1.0, foot) else {
                        continue;
                    };
                    let q = s.angles;
                    assert!(q.abd.is_finite() && q.hip.is_finite() && q.knee.is_finite());
                    assert!((-20.01 * DEG..=20.01 * DEG).contains(&q.abd), "{foot:?} {q:?}");
                    assert!((-95.01 * DEG..=0.01).contains(&q.hip), "{foot:?} {q:?}");
                    assert!((-0.01..=120.01 * DEG).contains(&q.knee), "{foot:?} {q:?}");
                }
            }
        }
    }

    #[test]
    fn right_and_rear_legs_use_the_same_limits() {
        let rr = LegGeometry {
            offset_y_mm: -27.5,
            fore: -1.0,
            ..FL
        };
        let s = solve(&rr, &LIMITS, -1.0, [-150.0, -27.5, -60.0]).unwrap();
        assert!(s.angles.hip >= 0.0 && s.angles.knee <= 0.0, "{:?}", s.angles);
        let out = solve(&rr, &LIMITS, -1.0, [0.0, -120.0, -80.0]).unwrap();
        assert!(
            out.limit_clamped && (out.angles.abd + 20.0 * DEG).abs() < 1e-4,
            "{:?}",
            out.angles
        );
    }

    #[test]
    fn nonsense_is_refused() {
        assert_eq!(
            solve(&FL, &LIMITS, 1.0, [0.0, 5.0, -5.0]),
            Err(Unreachable::InsideHip)
        );
        assert_eq!(
            solve(&FL, &LIMITS, 1.0, [0.0, f32::NAN, -5.0]),
            Err(Unreachable::NotFinite)
        );
    }
}
