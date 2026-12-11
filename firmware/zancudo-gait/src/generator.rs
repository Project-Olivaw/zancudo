//! The gait generator: owns the cycle phase and the ramped command.

use core::f32::consts::TAU;

use libm::{cosf, fabsf, sinf, sqrtf};

use crate::trajectory::{cycle_point, leg_phase, swing_mid};
use crate::{Command, Config, GaitKind, LEGS};

/// Below this the robot counts as standing still (mm/s, and mm/s at the feet for yaw).
const STILL_MM_S: f32 = 1.0;
/// Time for the lift and the sway to fade in or out.
const FADE_S: f32 = 0.35;

/// Where one foot should be.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct FootTarget {
    /// Foot centre in the leg frame (origin at the hip point).
    pub pos_mm: [f32; 3],
    /// Whether the generator expects the foot on the ground.
    pub stance: bool,
}

/// The gait generator.
#[derive(Debug, Clone)]
pub struct Generator {
    cfg: Config,
    kind: GaitKind,
    wanted_kind: GaitKind,
    phase: f32,
    wanted: Command,
    cmd: Command,
    height_mm: f32,
    wanted_height_mm: f32,
    fade: f32,
    stepping: bool,
}

fn approach(now: f32, target: f32, step: f32) -> f32 {
    now + (target - now).clamp(-step, step)
}

impl Generator {
    /// A generator standing still at `height_mm`.
    #[must_use]
    pub fn new(cfg: Config, kind: GaitKind, height_mm: f32) -> Self {
        let h = height_mm.clamp(cfg.height_range_mm.0, cfg.height_range_mm.1);
        Self {
            cfg,
            kind,
            wanted_kind: kind,
            phase: 0.0,
            wanted: Command::default(),
            cmd: Command::default(),
            height_mm: h,
            wanted_height_mm: h,
            fade: 0.0,
            stepping: false,
        }
    }

    /// Ask for a velocity. It is clamped to the gait's limits and reached at the configured
    /// acceleration.
    pub fn set_command(&mut self, c: Command) {
        let t = self.cfg.table(self.wanted_kind);
        self.wanted = Command {
            vx_mm_s: finite(c.vx_mm_s).clamp(-t.max_speed_mm_s, t.max_speed_mm_s),
            vy_mm_s: finite(c.vy_mm_s).clamp(-self.cfg.max_lateral_mm_s, self.cfg.max_lateral_mm_s),
            wz_rad_s: finite(c.wz_rad_s).clamp(-self.cfg.max_yaw_rad_s, self.cfg.max_yaw_rad_s),
        };
    }

    /// Ask for a gait. It changes the next time all four feet are down and the robot is still.
    pub fn set_kind(&mut self, kind: GaitKind) {
        self.wanted_kind = kind;
        let c = self.wanted;
        self.set_command(c);
    }

    /// Ask for a hip height above the foot centres.
    pub fn set_height(&mut self, height_mm: f32) {
        self.wanted_height_mm =
            finite(height_mm).clamp(self.cfg.height_range_mm.0, self.cfg.height_range_mm.1);
    }

    /// Jump straight to a height (used once, when the legs are first powered).
    pub fn reset_height(&mut self, height_mm: f32) {
        self.set_height(height_mm);
        self.height_mm = self.wanted_height_mm;
    }

    /// The gait in use.
    #[must_use]
    pub fn kind(&self) -> GaitKind {
        self.kind
    }
    /// The ramped command the feet are following now.
    #[must_use]
    pub fn command(&self) -> Command {
        self.cmd
    }
    /// The present hip height above the foot centres.
    #[must_use]
    pub fn height_mm(&self) -> f32 {
        self.height_mm
    }
    /// Cycle phase, 0..1.
    #[must_use]
    pub fn phase(&self) -> f32 {
        self.phase
    }
    /// Whether the feet are stepping (false = all four planted).
    #[must_use]
    pub fn stepping(&self) -> bool {
        self.stepping
    }

    fn all_down(&self) -> bool {
        let t = self.cfg.table(self.kind);
        t.phase.iter().all(|o| leg_phase(self.phase, *o) < t.duty)
    }

    /// Nominal foothold of a leg in the body frame (x, y).
    fn foothold(&self, leg: usize) -> (f32, f32) {
        let c = &self.cfg;
        (
            c.fore[leg] * c.hip_x_mm,
            c.side[leg] * (c.hip_y_mm + c.foot_offset_y_mm),
        )
    }

    /// Advance by `dt_ms` and return the four foot targets.
    pub fn tick(&mut self, dt_ms: f32) -> [FootTarget; LEGS] {
        let dt = (dt_ms / 1000.0).clamp(0.0, 0.1);
        let c = self.cfg;
        // Ramp the command and the height.
        let dv = c.accel_mm_s2 * dt;
        let lever = sqrtf(
            c.hip_x_mm * c.hip_x_mm + (c.hip_y_mm + c.foot_offset_y_mm) * (c.hip_y_mm + c.foot_offset_y_mm),
        );
        self.cmd.vx_mm_s = approach(self.cmd.vx_mm_s, self.wanted.vx_mm_s, dv);
        self.cmd.vy_mm_s = approach(self.cmd.vy_mm_s, self.wanted.vy_mm_s, dv);
        self.cmd.wz_rad_s = approach(self.cmd.wz_rad_s, self.wanted.wz_rad_s, dv / lever);
        self.height_mm = approach(self.height_mm, self.wanted_height_mm, c.height_rate_mm_s * dt);
        let speed = |k: &Command| fabsf(k.vx_mm_s) + fabsf(k.vy_mm_s) + fabsf(k.wz_rad_s) * lever;
        let moving = speed(&self.cmd) > STILL_MM_S || speed(&self.wanted) > STILL_MM_S;
        // Start stepping when asked to move; stop only once all four feet are down.
        if moving {
            self.stepping = true;
        } else if self.stepping && self.all_down() {
            self.stepping = false;
        }
        if !self.stepping && self.fade <= 0.0 && self.kind != self.wanted_kind {
            self.kind = self.wanted_kind;
            self.phase = 0.0;
        }
        let t = *c.table(self.kind);
        if self.stepping {
            self.phase = crate::trajectory::frac(self.phase + dt * 1000.0 / t.period_ms);
        }
        self.fade = approach(self.fade, if self.stepping { 1.0 } else { 0.0 }, dt / FADE_S);
        // Stride of each leg: what the ground does under it during one stance. Scale all four
        // together if any is longer than allowed.
        let stance_s = t.duty * t.period_ms / 1000.0;
        let mut stride = [(0.0f32, 0.0f32); LEGS];
        let mut longest = 0.0f32;
        for leg in 0..LEGS {
            let (rx, ry) = self.foothold(leg);
            let sx = (self.cmd.vx_mm_s - self.cmd.wz_rad_s * ry) * stance_s;
            let sy = (self.cmd.vy_mm_s + self.cmd.wz_rad_s * rx) * stance_s;
            stride[leg] = (sx, sy);
            longest = longest.max(sqrtf(sx * sx + sy * sy));
        }
        let scale = if longest > c.max_step_mm {
            c.max_step_mm / longest
        } else {
            1.0
        };
        // Body sway: lean away from the side whose legs are in the air (zero for a trot).
        let (mut cr, mut ci) = (0.0f32, 0.0f32);
        for leg in 0..LEGS {
            let m = TAU * swing_mid(t.phase[leg], t.duty);
            cr += c.side[leg] * cosf(m);
            ci += c.side[leg] * sinf(m);
        }
        let norm = sqrtf(cr * cr + ci * ci);
        let sway_y = if norm > 1e-3 {
            let a = TAU * self.phase;
            -t.sway_mm * self.fade * (cosf(a) * cr + sinf(a) * ci) / norm
        } else {
            0.0
        };
        let mut out = [FootTarget::default(); LEGS];
        for leg in 0..LEGS {
            let p = cycle_point(leg_phase(self.phase, t.phase[leg]), t.duty);
            let (sx, sy) = stride[leg];
            out[leg] = FootTarget {
                pos_mm: [
                    sx * scale * p.along,
                    c.side[leg] * c.foot_offset_y_mm + sy * scale * p.along - sway_y,
                    -self.height_mm + c.step_height_mm * p.lift * self.fade,
                ],
                stance: p.stance || self.fade <= 0.0,
            };
        }
        out
    }
}

fn finite(v: f32) -> f32 {
    if v.is_finite() { v } else { 0.0 }
}
