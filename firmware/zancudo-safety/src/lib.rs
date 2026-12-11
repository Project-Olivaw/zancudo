//! The safety state machine. It owns one decision: may the servos hold torque, and may the robot
//! move. Everything else in the firmware asks it and obeys.
//!
//! The safe state of this robot is **all twelve servos with torque off**: it folds onto its
//! belly from under 100 mm. The contract, each line pinned by a test in `tests/contract.rs`:
//!
//! 1. It boots with torque off and stays there until someone arms it.
//! 2. Arming is refused unless every servo has answered and nothing is out of range.
//! 3. `stop` drops torque from any state, at once, and nothing can block it.
//! 4. No command for `command_timeout_ms`: the robot may stand but not walk.
//! 5. No command for `link_timeout_ms`: it sits, then drops torque.
//! 6. A servo over its load limit for too long, too hot, flagged by its own status byte, or
//!    silent for too many cycles drops torque and latches a fault.
//! 7. Battery low: it sits, then drops torque. Battery at the cut-off, or too high: torque off now.
//! 8. Tilted past the limit: torque off.
//! 9. A fault stays latched until it is cleared by hand, and clearing does not arm.
//!
//! No floats, no time source of its own: the caller passes milliseconds.

#![cfg_attr(not(test), no_std)]
#![cfg_attr(test, allow(clippy::unwrap_used, clippy::expect_used))]

mod monitor;

pub use monitor::{Health, Safety};

/// Servos on the bus.
pub const SERVOS: usize = 12;

/// Thresholds. All come from `[safety]` in `hardware/params.toml`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Limits {
    /// No command for this long: stop walking.
    pub command_timeout_ms: u32,
    /// No command for this long: sit down and drop torque.
    pub link_timeout_ms: u32,
    /// Load magnitude (per mille of full PWM) that counts as overloaded.
    pub load_limit_permille: i16,
    /// How long a servo may stay over the load limit.
    pub load_time_ms: u32,
    /// Temperature at which torque drops.
    pub temperature_limit_c: u8,
    /// Supply voltage (0.1 V) below which the robot sits.
    pub voltage_low_dv: u8,
    /// Supply voltage below which torque drops at once.
    pub voltage_cutoff_dv: u8,
    /// Supply voltage above which torque drops at once.
    pub voltage_high_dv: u8,
    /// How long a voltage must stay out of range before it counts.
    pub voltage_time_ms: u32,
    /// Feedback cycles a servo may miss in a row.
    pub missed_feedback_cycles: u8,
    /// Tilt from level, in tenths of a degree, at which torque drops.
    pub tilt_limit_ddeg: i16,
    /// Time allowed for sitting down before torque drops.
    pub sit_ms: u32,
}

/// Why torque was dropped. `servo` is an index 0..12 into the bus order, not a bus ID.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Fault {
    /// A servo pushed harder than the load limit for longer than allowed.
    Overload {
        /// Which servo.
        servo: u8,
    },
    /// A servo reached the temperature limit.
    Overheat {
        /// Which servo.
        servo: u8,
    },
    /// A servo reported an error in its own status byte.
    ServoStatus {
        /// Which servo.
        servo: u8,
        /// The status byte.
        bits: u8,
    },
    /// A servo stopped answering.
    Lost {
        /// Which servo.
        servo: u8,
    },
    /// The battery reached the low threshold; the robot sat down first.
    BatteryLow,
    /// The supply fell to the cut-off.
    BrownOut,
    /// The supply is above the servo's rating.
    OverVoltage,
    /// The body tipped past the limit.
    Tilt,
    /// The operator link went silent; the robot sat down first.
    LinkLost,
}

/// Where the machine is.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum State {
    /// Torque off, waiting to be armed. The boot state.
    Off,
    /// Torque on.
    Armed,
    /// Lowering the body before torque drops; `since_ms` is when it began.
    Sitting {
        /// Why it is sitting, if it is not the operator's choice.
        cause: Option<Fault>,
        /// When sitting began.
        since_ms: u32,
    },
    /// Torque off, latched until cleared.
    Faulted(Fault),
}

/// Why arming was refused.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ArmRefused {
    /// A fault is latched: clear it first.
    FaultLatched(Fault),
    /// Not every servo has answered in the last cycle.
    ServoMissing {
        /// The first one missing.
        servo: u8,
    },
    /// Arming now would fault at once for this reason.
    Unsafe(Fault),
    /// Already armed or sitting.
    NotOff,
}

/// What the rest of the firmware must do this cycle.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Verdict {
    /// Servos may hold torque. False means: write torque-enable 0 to all of them.
    pub torque: bool,
    /// The gait may take velocity commands. False means: stand still (or sit).
    pub may_walk: bool,
    /// The body must be lowered to its sitting height.
    pub sit: bool,
}

impl Verdict {
    /// Torque off, nothing moves.
    pub const SAFE: Self = Self {
        torque: false,
        may_walk: false,
        sit: false,
    };
}
