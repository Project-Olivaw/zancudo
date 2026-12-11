//! The robot's control loop: one `tick` per control period.

use olivaw_motion::{JointSpec, SlewLimiter};
use zancudo_gait::{Command as Velocity, GaitKind, Generator};
use zancudo_kin::{JointLimits, LegGeometry, solve};
use zancudo_params as p;
use zancudo_safety::{ArmRefused, Fault, Health, Safety, State};
use zancudo_sts::Feedback;

use crate::command::Command;
use crate::{SERVOS, config};

/// What the legs are doing.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Mode {
    /// Torque off.
    Limp,
    /// Just armed: moving the joints slowly from wherever they were to the sitting pose.
    Gathering,
    /// Following the gait generator.
    Active,
}

/// What must go on the bus this cycle.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Output {
    /// Servos hold torque. False: send torque off.
    pub torque: bool,
    /// This is the first cycle with torque: send the arming frames.
    pub arming: bool,
    /// Goal position of each servo, in ticks. With torque off these follow the measured
    /// positions, so arming never asks for a jump.
    pub goal_ticks: [i16; SERVOS],
}

/// The answer to a command.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Reply {
    /// Done.
    Ok,
    /// Arming was refused.
    Refused(ArmRefused),
    /// The caller answers this one itself (status, bus, help).
    Report,
}

fn spec(range: (f32, f32)) -> (i32, i32) {
    (config::rad_to_cdeg(range.0), config::rad_to_cdeg(range.1))
}

/// Travel of servo `servo`'s joint angle, in this leg's own signs.
fn joint_spec(servo: usize) -> JointSpec {
    let (leg, joint) = (servo / 3, servo % 3);
    let (lo, hi) = match joint {
        0 => spec(p::ABD_OUT_RAD),
        1 => spec(p::HIP_OUT_RAD),
        _ => spec(p::KNEE_FOLD_RAD),
    };
    // "Outward" to joint angle: abduction by side, hip by -fore, knee by fore.
    let sign = match joint {
        0 => p::SIDE[leg],
        1 => -p::FORE[leg],
        _ => p::FORE[leg],
    };
    let (min_cdeg, max_cdeg) = if sign > 0.0 { (lo, hi) } else { (-hi, -lo) };
    JointSpec {
        name: "",
        min_cdeg,
        max_cdeg,
    }
}

/// The whole robot, minus the wire.
#[derive(Debug)]
pub struct Robot {
    safety: Safety,
    gait: Generator,
    legs: [LegGeometry; 4],
    limits: JointLimits,
    specs: [JointSpec; SERVOS],
    mode: Mode,
    cmd_cdeg: [i32; SERVOS],
    target_cdeg: [i32; SERVOS],
    feedback: [Option<Feedback>; SERVOS],
    tilt_ddeg: Option<i16>,
    wanted: Velocity,
    wanted_height_mm: f32,
    clamped: bool,
}

impl Default for Robot {
    fn default() -> Self {
        Self::new()
    }
}

impl Robot {
    /// A robot in its boot state: torque off.
    #[must_use]
    pub fn new() -> Self {
        let mut specs = [JointSpec {
            name: "",
            min_cdeg: 0,
            max_cdeg: 0,
        }; SERVOS];
        for (i, s) in specs.iter_mut().enumerate() {
            *s = joint_spec(i);
        }
        Self {
            safety: Safety::new(config::safety()),
            gait: Generator::new(config::gait(), GaitKind::Walk, p::SIT_HEIGHT_MM),
            legs: [config::leg(0), config::leg(1), config::leg(2), config::leg(3)],
            limits: config::joint_limits(),
            specs,
            mode: Mode::Limp,
            cmd_cdeg: [0; SERVOS],
            target_cdeg: [0; SERVOS],
            feedback: [None; SERVOS],
            tilt_ddeg: None,
            wanted: Velocity::default(),
            wanted_height_mm: p::STAND_HEIGHT_MM,
            clamped: false,
        }
    }

    /// Where the safety machine is.
    #[must_use]
    pub fn state(&self) -> State {
        self.safety.state()
    }
    /// The latched fault, if any.
    #[must_use]
    pub fn fault(&self) -> Option<Fault> {
        self.safety.fault()
    }
    /// What the legs are doing.
    #[must_use]
    pub fn mode(&self) -> Mode {
        self.mode
    }
    /// The gait generator (phase, height, ramped command), for reports.
    #[must_use]
    pub fn gait(&self) -> &Generator {
        &self.gait
    }
    /// The last feedback of every servo.
    #[must_use]
    pub fn feedback(&self) -> &[Option<Feedback>; SERVOS] {
        &self.feedback
    }
    /// Whether the last cycle had to pull a foot target in or clamp a joint.
    #[must_use]
    pub fn clamped(&self) -> bool {
        self.clamped
    }
    /// Commanded joint angles, centidegrees, in bus order.
    #[must_use]
    pub fn commanded_cdeg(&self) -> &[i32; SERVOS] {
        &self.cmd_cdeg
    }

    /// Apply an operator command. Every valid line counts as a sign of life.
    pub fn apply(&mut self, now_ms: u32, cmd: Command) -> Reply {
        if cmd == Command::Stop {
            // First, unconditionally, before anything that could go wrong.
            self.safety.stop();
            self.wanted = Velocity::default();
            self.mode = Mode::Limp;
            return Reply::Ok;
        }
        self.safety.command_seen(now_ms);
        match cmd {
            Command::Arm => {
                let health = self.health();
                if let Err(e) = self.safety.arm(now_ms, &health, self.tilt_ddeg) {
                    return Reply::Refused(e);
                }
                self.wanted = Velocity::default();
            }
            Command::Sit => {
                self.wanted = Velocity::default();
                self.safety.sit(now_ms);
            }
            Command::Clear => self.safety.clear(),
            Command::Gait(kind) => self.gait.set_kind(kind),
            Command::Velocity {
                vx_mm_s,
                vy_mm_s,
                wz_rad_s,
            } => {
                self.wanted = Velocity {
                    vx_mm_s,
                    vy_mm_s,
                    wz_rad_s,
                }
            }
            Command::Height(mm) => {
                if mm.is_finite() {
                    self.wanted_height_mm = mm.clamp(p::HEIGHT_RANGE_MM.0, p::HEIGHT_RANGE_MM.1);
                }
            }
            Command::Status | Command::Bus | Command::Help => return Reply::Report,
            Command::Stop => {}
        }
        Reply::Ok
    }

    fn health(&self) -> [Option<Health>; SERVOS] {
        self.feedback.map(|f| {
            f.map(|f| Health {
                load_permille: f.load_permille,
                temperature_c: f.temperature_c,
                voltage_dv: f.voltage_dv,
                status: f.status.0,
            })
        })
    }

    /// One control cycle: this cycle's feedback (None for a servo that did not answer), the tilt
    /// from level in tenths of a degree if there is an IMU, and the time.
    pub fn tick(
        &mut self,
        now_ms: u32,
        feedback: &[Option<Feedback>; SERVOS],
        tilt_ddeg: Option<i16>,
    ) -> Output {
        self.tilt_ddeg = tilt_ddeg;
        // Keep the last good reading of a silent servo for reports; safety sees the silence.
        let mut health = [None; SERVOS];
        for i in 0..SERVOS {
            if let Some(f) = feedback[i] {
                self.feedback[i] = Some(f);
                health[i] = Some(Health {
                    load_permille: f.load_permille,
                    temperature_c: f.temperature_c,
                    voltage_dv: f.voltage_dv,
                    status: f.status.0,
                });
            }
        }
        let verdict = self.safety.tick(now_ms, &health, tilt_ddeg);
        if !verdict.torque {
            self.mode = Mode::Limp;
            // Follow the measured positions so the next arm starts from where the legs are.
            for i in 0..SERVOS {
                if let Some(f) = self.feedback[i] {
                    self.cmd_cdeg[i] = config::ticks_to_cdeg(i, f.position_ticks);
                }
            }
            return self.output(false, false);
        }
        let arming = self.mode == Mode::Limp;
        if arming {
            self.mode = Mode::Gathering;
            self.gait.reset_height(p::SIT_HEIGHT_MM);
            self.gait.set_command(Velocity::default());
        }
        let walking = verdict.may_walk && !verdict.sit && self.mode == Mode::Active;
        self.gait
            .set_command(if walking { self.wanted } else { Velocity::default() });
        if self.mode == Mode::Active {
            self.gait.set_height(if verdict.sit {
                p::SIT_HEIGHT_MM
            } else {
                self.wanted_height_mm
            });
        }
        let feet = self.gait.tick(p::CONTROL_PERIOD_MS as f32);
        self.clamped = false;
        for leg in 0..4 {
            // A target with no solution keeps the previous angles: never a jump, never a NaN.
            if let Ok(s) = solve(&self.legs[leg], &self.limits, p::SIDE[leg], feet[leg].pos_mm) {
                let q = config::angles_to_cdeg(s.angles);
                self.target_cdeg[leg * 3..leg * 3 + 3].copy_from_slice(&q);
                self.clamped |= s.reach_clamped || s.limit_clamped;
            } else {
                self.clamped = true;
            }
        }
        let rate = if self.mode == Mode::Gathering {
            p::STAND_UP_DEG_S
        } else {
            p::SLEW_DEG_S
        };
        let limiter = SlewLimiter::from_rate(rate, p::CONTROL_PERIOD_MS);
        let mut settled = true;
        for i in 0..SERVOS {
            let target = self.specs[i].clamp(self.target_cdeg[i]);
            self.cmd_cdeg[i] = limiter.step(self.cmd_cdeg[i], target);
            settled &= (self.cmd_cdeg[i] - target).abs() <= 100;
        }
        if self.mode == Mode::Gathering && settled {
            self.mode = Mode::Active;
        }
        self.output(true, arming)
    }

    fn output(&self, torque: bool, arming: bool) -> Output {
        let mut goal_ticks = [0i16; SERVOS];
        for (i, g) in goal_ticks.iter_mut().enumerate() {
            *g = config::cdeg_to_ticks(i, self.cmd_cdeg[i]);
        }
        Output {
            torque,
            arming,
            goal_ticks,
        }
    }
}
