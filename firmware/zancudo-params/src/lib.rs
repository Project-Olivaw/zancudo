//! Zancudo's numbers. Generated from `hardware/params.toml` by `uv run zancudo codegen`
//! (in `sim/`). Do not edit: change the TOML file and run the generator.

#![no_std]
#![allow(clippy::unreadable_literal)]

// Geometry of a leg (millimetres).
/// Hip point ahead of the body centre (front legs).
pub const HIP_X_MM: f32 = 112.785;
/// Hip point left of the centre line (left legs).
pub const HIP_Y_MM: f32 = 40.0;
/// Hip pitch axis above the abduction axis.
pub const HIP_DZ_MM: f32 = 25.0;
/// Leg plane outboard of the abduction axis.
pub const FOOT_OFFSET_Y_MM: f32 = 27.5;
/// Hip pitch axis to knee axis.
pub const THIGH_MM: f32 = 80.0;
/// Knee axis to foot centre.
pub const SHIN_MM: f32 = 80.0;
/// Radius of the foot ball.
pub const FOOT_RADIUS_MM: f32 = 12.0;

// Joints. Leg order: FL, FR, RL, RR. Joint order: abduction, hip pitch, knee.
/// Legs.
pub const LEGS: usize = 4;
/// Servos on the bus.
pub const SERVOS: usize = 12;
/// Bus ID of each servo, in bus order.
pub const SERVO_IDS: [u8; 12] = [1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12];
/// +1 for front legs, -1 for rear.
pub const FORE: [f32; 4] = [1.0, 1.0, -1.0, -1.0];
/// +1 for left legs, -1 for right.
pub const SIDE: [f32; 4] = [1.0, -1.0, 1.0, -1.0];
/// +1 when a growing tick count is a positive joint angle. Assumed, not measured.
pub const SERVO_SIGN: [f32; 12] = [1.0, 1.0, 1.0, 1.0, -1.0, -1.0, -1.0, 1.0, 1.0, -1.0, -1.0, -1.0];
/// Tick count with the leg straight down.
pub const ZERO_TICKS: f32 = 2048.0;
/// Encoder ticks per radian.
pub const TICKS_PER_RAD: f32 = 651.8986;
/// Abduction travel, positive = foot outwards.
pub const ABD_OUT_RAD: (f32, f32) = (-0.349066, 0.349066);
/// Hip pitch travel, positive = thigh away from the body.
pub const HIP_OUT_RAD: (f32, f32) = (0.0, 1.658063);
/// Knee travel, positive = folded.
pub const KNEE_FOLD_RAD: (f32, f32) = (0.0, 2.094395);
/// Never straighten a leg past this share of its reach.
pub const REACH_FRACTION: f32 = 0.98;
/// Limit on commanded joint speed.
pub const SLEW_DEG_S: u32 = 240;
/// Joint speed while gathering the legs after arming.
pub const STAND_UP_DEG_S: u32 = 60;

// Gait.
/// Control cycles per second.
pub const CONTROL_HZ: u32 = 50;
/// Control period.
pub const CONTROL_PERIOD_MS: u32 = 20;
/// Hip point above the foot centres when standing.
pub const STAND_HEIGHT_MM: f32 = 100.0;
/// The height it lowers to before torque drops.
pub const SIT_HEIGHT_MM: f32 = 62.0;
/// Allowed heights.
pub const HEIGHT_RANGE_MM: (f32, f32) = (62.0, 125.0);
/// Foot lift in swing.
pub const STEP_HEIGHT_MM: f32 = 28.0;
/// Longest stride.
pub const MAX_STEP_MM: f32 = 60.0;
/// Fastest sideways speed.
pub const MAX_LATERAL_MM_S: f32 = 40.0;
/// Fastest turn rate.
pub const MAX_YAW_RAD_S: f32 = 0.698132;
/// How fast a velocity command is followed.
pub const ACCEL_MM_S2: f32 = 200.0;
/// How fast the height changes.
pub const HEIGHT_RATE_MM_S: f32 = 40.0;
/// Cycle time of the walk.
pub const WALK_PERIOD_MS: f32 = 1600.0;
/// Stance share of the walk.
pub const WALK_DUTY: f32 = 0.8;
/// Touchdown phase of each leg in the walk.
pub const WALK_PHASE: [f32; 4] = [0.5, 0.0, 0.25, 0.75];
/// Body sway of the walk.
pub const WALK_SWAY_MM: f32 = 22.0;
/// Top speed of the walk.
pub const WALK_MAX_SPEED_MM_S: f32 = 60.0;
/// Cycle time of the trot.
pub const TROT_PERIOD_MS: f32 = 800.0;
/// Stance share of the trot.
pub const TROT_DUTY: f32 = 0.55;
/// Touchdown phase of each leg in the trot.
pub const TROT_PHASE: [f32; 4] = [0.0, 0.5, 0.5, 0.0];
/// Body sway of the trot.
pub const TROT_SWAY_MM: f32 = 0.0;
/// Top speed of the trot.
pub const TROT_MAX_SPEED_MM_S: f32 = 180.0;

// Safety.
/// No command for this long: stop walking.
pub const COMMAND_TIMEOUT_MS: u32 = 500;
/// No command for this long: sit, then torque off.
pub const LINK_TIMEOUT_MS: u32 = 3000;
/// Written to every servo's torque limit register when arming.
pub const TORQUE_LIMIT_PERMILLE: u16 = 600;
/// Load that counts as overloaded.
pub const LOAD_LIMIT_PERMILLE: i16 = 850;
/// How long a servo may stay overloaded.
pub const LOAD_TIME_MS: u32 = 800;
/// Temperature at which torque drops.
pub const TEMPERATURE_LIMIT_C: u8 = 65;
/// Supply (0.1 V) at which the robot sits.
pub const VOLTAGE_LOW_DV: u8 = 102;
/// Supply at which torque drops at once.
pub const VOLTAGE_CUTOFF_DV: u8 = 96;
/// Supply above the servo's rating.
pub const VOLTAGE_HIGH_DV: u8 = 130;
/// How long a voltage must stay out of range.
pub const VOLTAGE_TIME_MS: u32 = 300;
/// Cycles a servo may miss in a row.
pub const MISSED_FEEDBACK_CYCLES: u8 = 5;
/// Time allowed for sitting down.
pub const SIT_MS: u32 = 1200;
/// Servo EEPROM: maximum torque (register 16).
pub const SERVO_MAX_TORQUE_PERMILLE: u16 = 800;
/// Servo EEPROM: protection current (register 28), raw units.
pub const SERVO_PROTECTION_CURRENT_RAW: u16 = 310;
/// Servo EEPROM: overload torque (register 36).
pub const SERVO_OVERLOAD_TORQUE_PERCENT: u8 = 60;
/// Servo EEPROM: protection time (register 35), units of 10 ms.
pub const SERVO_PROTECTION_TIME_10MS: u8 = 100;
/// Tilt from level (0.1 deg) at which torque drops.
pub const TILT_LIMIT_DDEG: i16 = 600;

// Bus, pins and IMU.
/// Servo bus speed.
pub const BUS_BAUD: u32 = 1000000;
/// Servo answer delay: a guess until measured.
pub const SERVO_TURNAROUND_US: u32 = 250;
/// Bus UART transmit pin.
pub const UART_TX_GPIO: u8 = 17;
/// Bus UART receive pin.
pub const UART_RX_GPIO: u8 = 16;
/// IMU data pin.
pub const I2C_SDA_GPIO: u8 = 21;
/// IMU clock pin.
pub const I2C_SCL_GPIO: u8 = 22;
/// Status LED pin.
pub const LED_GPIO: u8 = 2;
/// IMU bus address.
pub const IMU_ADDR: u8 = 0x68;
/// IMU identity byte.
pub const IMU_WHO_AM_I: u8 = 0x70;
/// Accelerometer full scale.
pub const IMU_ACCEL_RANGE_G: u8 = 8;
