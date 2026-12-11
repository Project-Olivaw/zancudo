//! The machine itself.

use crate::{ArmRefused, Fault, Limits, SERVOS, State, Verdict};

/// Servo status bits that are errors (voltage, angle sensor, overheat, over-current, overload).
const STATUS_ERRORS: u8 = 0x01 | 0x02 | 0x04 | 0x08 | 0x20;

/// One servo's feedback for one cycle. `None` in [`Safety::tick`] means it did not answer.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Health {
    /// Present load, per mille of full PWM, signed.
    pub load_permille: i16,
    /// Present temperature.
    pub temperature_c: u8,
    /// Present supply voltage, 0.1 V.
    pub voltage_dv: u8,
    /// The servo's status byte.
    pub status: u8,
}

/// The safety state machine.
#[derive(Debug, Clone)]
pub struct Safety {
    limits: Limits,
    state: State,
    last_command_ms: Option<u32>,
    last_tick_ms: u32,
    over_ms: [u32; SERVOS],
    missed: [u8; SERVOS],
    low_ms: u32,
    cutoff_ms: u32,
    high_ms: u32,
}

impl Safety {
    /// A machine in its boot state: torque off.
    #[must_use]
    pub fn new(limits: Limits) -> Self {
        Self {
            limits,
            state: State::Off,
            last_command_ms: None,
            last_tick_ms: 0,
            over_ms: [0; SERVOS],
            // Nothing has answered yet: every servo starts as missing.
            missed: [u8::MAX; SERVOS],
            low_ms: 0,
            cutoff_ms: 0,
            high_ms: 0,
        }
    }

    /// Where the machine is.
    #[must_use]
    pub fn state(&self) -> State {
        self.state
    }

    /// The latched fault, if any.
    #[must_use]
    pub fn fault(&self) -> Option<Fault> {
        match self.state {
            State::Faulted(f) => Some(f),
            State::Sitting { cause, .. } => cause,
            _ => None,
        }
    }

    /// What the firmware must do now.
    #[must_use]
    pub fn verdict(&self, now_ms: u32) -> Verdict {
        match self.state {
            State::Off | State::Faulted(_) => Verdict::SAFE,
            State::Sitting { .. } => Verdict {
                torque: true,
                may_walk: false,
                sit: true,
            },
            State::Armed => {
                let fresh = self
                    .last_command_ms
                    .is_some_and(|t| now_ms.wrapping_sub(t) <= self.limits.command_timeout_ms);
                Verdict {
                    torque: true,
                    may_walk: fresh,
                    sit: false,
                }
            }
        }
    }

    /// The operator sent something (any valid command line counts).
    pub fn command_seen(&mut self, now_ms: u32) {
        self.last_command_ms = Some(now_ms);
    }

    /// Stop: torque off, now, from any state. Keeps a latched fault so the cause is not lost.
    pub fn stop(&mut self) {
        self.state = match self.state {
            State::Faulted(f) | State::Sitting { cause: Some(f), .. } => State::Faulted(f),
            _ => State::Off,
        };
    }

    /// Sit down gently, then torque off. The operator's polite way to end a session.
    pub fn sit(&mut self, now_ms: u32) {
        if self.state == State::Armed {
            self.state = State::Sitting {
                cause: None,
                since_ms: now_ms,
            };
        }
    }

    /// Forget a latched fault. The machine goes to `Off`; it does not arm.
    pub fn clear(&mut self) {
        if let State::Faulted(_) = self.state {
            self.state = State::Off;
            self.over_ms = [0; SERVOS];
            self.low_ms = 0;
            self.cutoff_ms = 0;
            self.high_ms = 0;
        }
    }

    /// Ask for torque.
    ///
    /// # Errors
    ///
    /// [`ArmRefused`] with the reason; the state does not change.
    pub fn arm(
        &mut self,
        now_ms: u32,
        servos: &[Option<Health>; SERVOS],
        tilt_ddeg: Option<i16>,
    ) -> Result<(), ArmRefused> {
        match self.state {
            State::Off => {}
            State::Faulted(f) => return Err(ArmRefused::FaultLatched(f)),
            _ => return Err(ArmRefused::NotOff),
        }
        for (i, s) in servos.iter().enumerate() {
            let Some(h) = s else {
                return Err(ArmRefused::ServoMissing { servo: i as u8 });
            };
            if let Some(f) = self.instant_fault(i, *h) {
                return Err(ArmRefused::Unsafe(f));
            }
            if h.voltage_dv <= self.limits.voltage_low_dv {
                return Err(ArmRefused::Unsafe(Fault::BatteryLow));
            }
        }
        if tilt_ddeg.is_some_and(|t| t.abs() >= self.limits.tilt_limit_ddeg) {
            return Err(ArmRefused::Unsafe(Fault::Tilt));
        }
        self.missed = [0; SERVOS];
        self.over_ms = [0; SERVOS];
        self.last_command_ms = Some(now_ms);
        self.state = State::Armed;
        Ok(())
    }

    /// Faults that need no timer.
    fn instant_fault(&self, i: usize, h: Health) -> Option<Fault> {
        let servo = i as u8;
        if h.status & STATUS_ERRORS != 0 {
            return Some(Fault::ServoStatus {
                servo,
                bits: h.status,
            });
        }
        if h.temperature_c >= self.limits.temperature_limit_c {
            return Some(Fault::Overheat { servo });
        }
        None
    }

    fn trip(&mut self, fault: Fault) {
        self.state = State::Faulted(fault);
    }

    /// Feed one control cycle: the feedback of every servo (or `None` if it was silent) and the
    /// tilt from level in tenths of a degree, if there is an IMU. Returns the verdict.
    pub fn tick(
        &mut self,
        now_ms: u32,
        servos: &[Option<Health>; SERVOS],
        tilt_ddeg: Option<i16>,
    ) -> Verdict {
        let dt = now_ms.wrapping_sub(self.last_tick_ms).min(1000);
        self.last_tick_ms = now_ms;
        // Missed-answer counters run in every state: arming needs them, and so does the report.
        for (i, s) in servos.iter().enumerate() {
            self.missed[i] = if s.is_some() {
                0
            } else {
                self.missed[i].saturating_add(1)
            };
        }
        if matches!(self.state, State::Off | State::Faulted(_)) {
            return Verdict::SAFE;
        }
        // The lowest and highest supply any servo reports.
        let (mut v_min, mut v_max) = (u8::MAX, 0u8);
        for (i, s) in servos.iter().enumerate() {
            let Some(h) = s else {
                if self.missed[i] >= self.limits.missed_feedback_cycles {
                    self.trip(Fault::Lost { servo: i as u8 });
                    return Verdict::SAFE;
                }
                continue;
            };
            if let Some(f) = self.instant_fault(i, *h) {
                self.trip(f);
                return Verdict::SAFE;
            }
            self.over_ms[i] = if h.load_permille.abs() > self.limits.load_limit_permille {
                self.over_ms[i] + dt
            } else {
                0
            };
            if self.over_ms[i] >= self.limits.load_time_ms {
                self.trip(Fault::Overload { servo: i as u8 });
                return Verdict::SAFE;
            }
            v_min = v_min.min(h.voltage_dv);
            v_max = v_max.max(h.voltage_dv);
        }
        if v_max > 0 {
            self.cutoff_ms = if v_min <= self.limits.voltage_cutoff_dv {
                self.cutoff_ms + dt
            } else {
                0
            };
            self.low_ms = if v_min <= self.limits.voltage_low_dv {
                self.low_ms + dt
            } else {
                0
            };
            self.high_ms = if v_max >= self.limits.voltage_high_dv {
                self.high_ms + dt
            } else {
                0
            };
            if self.cutoff_ms >= self.limits.voltage_time_ms {
                self.trip(Fault::BrownOut);
                return Verdict::SAFE;
            }
            if self.high_ms >= self.limits.voltage_time_ms {
                self.trip(Fault::OverVoltage);
                return Verdict::SAFE;
            }
        }
        if tilt_ddeg.is_some_and(|t| t.abs() >= self.limits.tilt_limit_ddeg) {
            self.trip(Fault::Tilt);
            return Verdict::SAFE;
        }
        match self.state {
            State::Armed => {
                let silent = self.last_command_ms.map_or(u32::MAX, |t| now_ms.wrapping_sub(t));
                if self.low_ms >= self.limits.voltage_time_ms {
                    self.state = State::Sitting {
                        cause: Some(Fault::BatteryLow),
                        since_ms: now_ms,
                    };
                } else if silent >= self.limits.link_timeout_ms {
                    self.state = State::Sitting {
                        cause: Some(Fault::LinkLost),
                        since_ms: now_ms,
                    };
                }
            }
            State::Sitting { cause, since_ms } => {
                if now_ms.wrapping_sub(since_ms) >= self.limits.sit_ms {
                    self.state = cause.map_or(State::Off, State::Faulted);
                }
            }
            State::Off | State::Faulted(_) => {}
        }
        self.verdict(now_ms)
    }
}
