//! Zancudo's control loop, with no I/O in it.
//!
//! ```text
//! bytes from the bus -> frames::Collector -> [Option<Feedback>; 12] --+
//! operator line -> command::parse -> Robot::apply                     |
//!                                                                     v
//!                 Robot::tick: safety -> gait -> inverse kinematics -> slew limit -> ticks
//!                                                                     |
//! bytes to the bus <- frames::write_goals / torque <- Output <--------+
//! ```
//!
//! `zancudo-fw` moves the bytes over the ESP32's UART; `zancudo-sitl` moves them over a simulated
//! bus so the simulator runs this exact code. Nothing here knows which one it is.

#![cfg_attr(not(test), no_std)]
#![cfg_attr(test, allow(clippy::unwrap_used, clippy::expect_used))]

pub mod command;
pub mod config;
pub mod frames;
pub mod imu;
mod robot;
pub mod stats;

pub use robot::{Mode, Output, Reply, Robot};
pub use zancudo_gait::GaitKind;
pub use zancudo_params as params;
pub use zancudo_safety::{ArmRefused, Fault, State};
pub use zancudo_sts::Feedback;

/// Servos on the bus.
pub const SERVOS: usize = zancudo_params::SERVOS;
