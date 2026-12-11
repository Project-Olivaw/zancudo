//! Kinematics of one leg: hip abduction, hip pitch, knee.
//!
//! The maths is derived by hand in `docs/derivations/01-leg-kinematics.md`; the tests at the
//! bottom check the code against the numbers worked out on that page.
//!
//! Leg frame: x forward, y left, z up, origin at the hip point (where the abduction axis meets
//! the plane of the hip pitch axis). Angles are right-hand rotations in radians: abduction about
//! +x, hip pitch and knee about +y, all zero with the leg straight down. Lengths in millimetres.
//! `f32` throughout: the ESP32 has a single-precision FPU.

#![cfg_attr(not(test), no_std)]
#![cfg_attr(test, allow(clippy::unwrap_used, clippy::expect_used))]

mod limits;

pub use limits::{JointLimits, Solved, solve};

use libm::{acosf, atan2f, cosf, sinf, sqrtf};

/// Fixed dimensions of one leg.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct LegGeometry {
    /// Hip pitch axis above the abduction axis.
    pub hip_dz_mm: f32,
    /// Leg plane left of the abduction axis: positive on left legs, negative on right legs.
    pub offset_y_mm: f32,
    /// Hip pitch axis to knee axis.
    pub thigh_mm: f32,
    /// Knee axis to foot centre.
    pub shin_mm: f32,
    /// +1 on front legs (thigh leans forward, knee folds back), -1 on rear legs (the mirror image).
    pub fore: f32,
}

/// The three joint angles of a leg, radians.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct JointAngles {
    /// Hip abduction, about +x.
    pub abd: f32,
    /// Hip pitch, about +y.
    pub hip: f32,
    /// Knee, about +y, relative to the thigh.
    pub knee: f32,
}

/// Why a foot position has no exact solution.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Unreachable {
    /// Closer to the abduction axis than the leg plane's offset, or not below it.
    InsideHip,
    /// Further from the hip pitch axis than thigh plus shin.
    TooFar,
    /// Closer to the hip pitch axis than the folded leg can reach.
    TooClose,
    /// A coordinate was not a finite number.
    NotFinite,
}

impl LegGeometry {
    /// Longest distance from the hip pitch axis to the foot.
    #[must_use]
    pub fn max_reach_mm(&self) -> f32 {
        self.thigh_mm + self.shin_mm
    }

    /// Foot position in the leg frame for the given joint angles.
    #[must_use]
    pub fn forward(&self, q: JointAngles) -> [f32; 3] {
        let a = q.hip + q.knee;
        let x = -self.thigh_mm * sinf(q.hip) - self.shin_mm * sinf(a);
        let v = self.hip_dz_mm - self.thigh_mm * cosf(q.hip) - self.shin_mm * cosf(a);
        let (s1, c1) = (sinf(q.abd), cosf(q.abd));
        [x, self.offset_y_mm * c1 - v * s1, self.offset_y_mm * s1 + v * c1]
    }

    /// Knee position in the leg frame (for drawing and for collision checks).
    #[must_use]
    pub fn knee(&self, q: JointAngles) -> [f32; 3] {
        let x = -self.thigh_mm * sinf(q.hip);
        let v = self.hip_dz_mm - self.thigh_mm * cosf(q.hip);
        let (s1, c1) = (sinf(q.abd), cosf(q.abd));
        [x, self.offset_y_mm * c1 - v * s1, self.offset_y_mm * s1 + v * c1]
    }

    /// Joint angles that put the foot at `foot`, with the knee on this leg's side.
    ///
    /// # Errors
    ///
    /// [`Unreachable`] when no such angles exist. Nothing is clamped here: see [`solve`].
    pub fn inverse(&self, foot: [f32; 3]) -> Result<JointAngles, Unreachable> {
        let [x, y, z] = foot;
        if !(x.is_finite() && y.is_finite() && z.is_finite()) {
            return Err(Unreachable::NotFinite);
        }
        // Abduction: seen from the front, the foot is at distance r from the axis; the leg plane
        // is offset d from it, so the foot hangs w below the axis in the leg's own plane.
        let d = self.offset_y_mm;
        let w2 = y * y + z * z - d * d;
        if w2 <= 0.0 {
            return Err(Unreachable::InsideHip);
        }
        let v = -sqrtf(w2);
        let abd = atan2f(z, y) - atan2f(v, d);
        let abd = wrap_pi(abd);
        // Hip pitch and knee: a two-link arm in the leg plane, from the hip pitch axis.
        let zs = v - self.hip_dz_mm;
        let (l1, l2) = (self.thigh_mm, self.shin_mm);
        let dist2 = x * x + zs * zs;
        let c = (dist2 - l1 * l1 - l2 * l2) / (2.0 * l1 * l2);
        if c > 1.0 {
            return Err(Unreachable::TooFar);
        }
        if c < -1.0 {
            return Err(Unreachable::TooClose);
        }
        let knee = self.fore * acosf(c);
        let hip = atan2f(-x, -zs) - atan2f(l2 * sinf(knee), l1 + l2 * cosf(knee));
        Ok(JointAngles {
            abd,
            hip: wrap_pi(hip),
            knee,
        })
    }
}

/// Wrap an angle into (-pi, pi].
#[must_use]
pub fn wrap_pi(a: f32) -> f32 {
    use core::f32::consts::PI;
    let mut a = a;
    while a > PI {
        a -= 2.0 * PI;
    }
    while a <= -PI {
        a += 2.0 * PI;
    }
    a
}

#[cfg(test)]
mod tests {
    use super::*;

    pub(crate) const FL: LegGeometry = LegGeometry {
        hip_dz_mm: 25.0,
        offset_y_mm: 27.5,
        thigh_mm: 80.0,
        shin_mm: 80.0,
        fore: 1.0,
    };
    const DEG: f32 = core::f32::consts::PI / 180.0;

    fn close(a: f32, b: f32, tol: f32) -> bool {
        (a - b).abs() <= tol
    }

    #[test]
    fn straight_down_is_the_zero_pose() {
        let p = FL.forward(JointAngles::default());
        assert!(close(p[0], 0.0, 1e-4) && close(p[1], 27.5, 1e-4) && close(p[2], 25.0 - 160.0, 1e-4));
    }

    /// Worked example 1 of the derivation: standing, foot 100 mm under the hip point.
    #[test]
    fn standing_pose_matches_the_derivation() {
        let q = FL.inverse([0.0, 27.5, -100.0]).unwrap();
        assert!(close(q.abd, 0.0, 1e-4), "{q:?}");
        assert!(close(q.hip / DEG, -38.62, 0.01), "{q:?}");
        assert!(close(q.knee / DEG, 77.25, 0.01), "{q:?}");
    }

    /// Worked example 2: foot 30 mm ahead, 20 mm further out, 90 mm down.
    #[test]
    fn offset_foot_matches_the_derivation() {
        let q = FL.inverse([30.0, 47.5, -90.0]).unwrap();
        assert!(close(q.abd / DEG, 12.15, 0.01), "{q:?}");
        assert!(close(q.hip / DEG, -51.41, 0.01), "{q:?}");
        assert!(close(q.knee / DEG, 75.41, 0.01), "{q:?}");
    }

    #[test]
    fn rear_legs_are_the_mirror_image() {
        let rear = LegGeometry { fore: -1.0, ..FL };
        let (f, r) = (
            FL.inverse([20.0, 27.5, -100.0]).unwrap(),
            rear.inverse([-20.0, 27.5, -100.0]).unwrap(),
        );
        assert!(close(f.hip, -r.hip, 1e-4) && close(f.knee, -r.knee, 1e-4) && close(f.abd, r.abd, 1e-4));
        assert!(f.knee > 0.0 && r.knee < 0.0);
    }

    #[test]
    fn forward_of_inverse_is_the_identity_over_the_workspace() {
        let mut worst = 0.0f32;
        for side in [1.0f32, -1.0] {
            for fore in [1.0f32, -1.0] {
                let leg = LegGeometry {
                    offset_y_mm: 27.5 * side,
                    fore,
                    ..FL
                };
                for xi in -6..=6 {
                    for yi in -4..=4 {
                        for zi in 0..=6 {
                            let foot = [
                                xi as f32 * 10.0,
                                side * 27.5 + yi as f32 * 10.0,
                                -70.0 - zi as f32 * 9.0,
                            ];
                            let Ok(q) = leg.inverse(foot) else { continue };
                            let p = leg.forward(q);
                            let e = (0..3).map(|k| (p[k] - foot[k]).abs()).fold(0.0, f32::max);
                            worst = worst.max(e);
                        }
                    }
                }
            }
        }
        assert!(worst < 0.01, "worst round-trip error {worst} mm");
    }

    #[test]
    fn unreachable_points_say_why() {
        assert_eq!(FL.inverse([0.0, 27.5, -140.0]), Err(Unreachable::TooFar));
        assert_eq!(FL.inverse([0.0, 10.0, -10.0]), Err(Unreachable::InsideHip));
        assert_eq!(FL.inverse([f32::NAN, 0.0, -100.0]), Err(Unreachable::NotFinite));
        let odd = LegGeometry { shin_mm: 40.0, ..FL };
        assert_eq!(odd.inverse([0.0, 27.5, 15.0 - 27.5]), Err(Unreachable::TooClose));
    }
}
