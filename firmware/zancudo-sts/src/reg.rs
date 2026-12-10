//! The STS3215 memory table: address and width of every register this robot touches.
//!
//! Every address here was read in two places unless noted: Feetech's SCServo library
//! (`SMS_STS.h`) and LeRobot's `STS_SMS_SERIES_CONTROL_TABLE` (v0.4.2, which cites Feetech's
//! SMS/STS memory-table manual). Registers marked *LeRobot only* are not named in `SMS_STS.h`.
//! Addresses below 40 are EEPROM and need [`LOCK`] = 0 before a write sticks.

/// One register: its first address and its width in bytes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Reg {
    /// First byte in the memory table.
    pub addr: u8,
    /// Width in bytes (1 or 2, low byte first).
    pub len: u8,
}

const fn reg(addr: u8, len: u8) -> Reg {
    Reg { addr, len }
}

// ---------------------------------------------------------------- EEPROM, read only
/// Firmware major version. *LeRobot only.*
pub const FIRMWARE_MAJOR: Reg = reg(0, 1);
/// Firmware minor version. *LeRobot only.*
pub const FIRMWARE_MINOR: Reg = reg(1, 1);
/// Model number. The STS3215 answers 777 (LeRobot `MODEL_NUMBER_TABLE`).
pub const MODEL: Reg = reg(3, 2);

// ---------------------------------------------------------------- EEPROM, read and write
/// Bus address, 0 to 253. A new servo answers on 1.
pub const ID: Reg = reg(5, 1);
/// Baud rate code: see [`baud_code`].
pub const BAUD_RATE: Reg = reg(6, 1);
/// Delay before a status packet, in units of 2 microseconds. *LeRobot only.*
pub const RETURN_DELAY: Reg = reg(7, 1);
/// 1 = answer every instruction, 0 = answer only PING and READ. *LeRobot only.*
pub const RESPONSE_LEVEL: Reg = reg(8, 1);
/// Lowest goal position the servo accepts, in ticks.
pub const MIN_ANGLE: Reg = reg(9, 2);
/// Highest goal position the servo accepts, in ticks.
pub const MAX_ANGLE: Reg = reg(11, 2);
/// Temperature at which the servo protects itself, in degrees Celsius. *LeRobot only.*
pub const MAX_TEMPERATURE: Reg = reg(13, 1);
/// Highest supply voltage, in units of 0.1 V. *LeRobot only.*
pub const MAX_VOLTAGE: Reg = reg(14, 1);
/// Lowest supply voltage, in units of 0.1 V. *LeRobot only.*
pub const MIN_VOLTAGE: Reg = reg(15, 1);
/// Torque limit loaded into [`TORQUE_LIMIT`] at power-up, 0 to 1000. *LeRobot only.*
pub const MAX_TORQUE: Reg = reg(16, 2);
/// Which faults switch the output off (bit mask as [`crate::ErrorFlags`]). *LeRobot only.*
pub const UNLOADING_CONDITION: Reg = reg(19, 1);
/// Which faults blink the LED. *LeRobot only.*
pub const LED_ALARM_CONDITION: Reg = reg(20, 1);
/// Position loop proportional gain. *LeRobot only.*
pub const P_COEFFICIENT: Reg = reg(21, 1);
/// Position loop derivative gain. *LeRobot only.*
pub const D_COEFFICIENT: Reg = reg(22, 1);
/// Position loop integral gain. *LeRobot only.*
pub const I_COEFFICIENT: Reg = reg(23, 1);
/// Clockwise dead zone, in ticks.
pub const CW_DEAD: Reg = reg(26, 1);
/// Counter-clockwise dead zone, in ticks.
pub const CCW_DEAD: Reg = reg(27, 1);
/// Current above which the servo protects itself, raw units. *LeRobot only.*
pub const PROTECTION_CURRENT: Reg = reg(28, 2);
/// Position offset, sign bit 11.
pub const OFFSET: Reg = reg(31, 2);
/// 0 = position, 1 = constant speed, 2 = PWM, 3 = step.
pub const MODE: Reg = reg(33, 1);
/// Torque the servo falls back to after an overload, percent. *LeRobot only.*
pub const PROTECTIVE_TORQUE: Reg = reg(34, 1);
/// How long an overload must last before protection, units of 10 ms. *LeRobot only.*
pub const PROTECTION_TIME: Reg = reg(35, 1);
/// Load that counts as an overload, percent. *LeRobot only.*
pub const OVERLOAD_TORQUE: Reg = reg(36, 1);

// ---------------------------------------------------------------- RAM, read and write
/// 0 = output off (the joint turns freely), 1 = on. Writing 128 stores the present position as
/// the centre (`SMS_STS::CalibrationOfs`).
pub const TORQUE_ENABLE: Reg = reg(40, 1);
/// Acceleration, units of 100 ticks/s^2. 0 = no ramp.
pub const ACCELERATION: Reg = reg(41, 1);
/// Goal position in ticks, sign bit 15.
pub const GOAL_POSITION: Reg = reg(42, 2);
/// Goal time, ms. The SDK always writes 0 here.
pub const GOAL_TIME: Reg = reg(44, 2);
/// Speed limit towards the goal, ticks/s. 0 = as fast as the servo can.
pub const GOAL_SPEED: Reg = reg(46, 2);
/// Torque limit in use, 0 to 1000 (per mille of the maximum).
pub const TORQUE_LIMIT: Reg = reg(48, 2);
/// 1 = EEPROM locked (writes below address 40 are lost at power-off), 0 = unlocked.
pub const LOCK: Reg = reg(55, 1);

// ---------------------------------------------------------------- RAM, read only
/// Present position in ticks, sign bit 15.
pub const PRESENT_POSITION: Reg = reg(56, 2);
/// Present speed in ticks/s, sign bit 15.
pub const PRESENT_SPEED: Reg = reg(58, 2);
/// Present drive to the motor, 0 to 1000 per mille of full PWM, sign bit 10. It is a duty cycle,
/// not a torque: the SDK calls it "voltage percentage output to the motor".
pub const PRESENT_LOAD: Reg = reg(60, 2);
/// Supply voltage seen by the servo, units of 0.1 V.
pub const PRESENT_VOLTAGE: Reg = reg(62, 1);
/// Temperature, degrees Celsius.
pub const PRESENT_TEMPERATURE: Reg = reg(63, 1);
/// Fault bits, the same byte a status packet carries. *LeRobot only.*
pub const STATUS: Reg = reg(65, 1);
/// 1 while the servo is moving towards its goal.
pub const MOVING: Reg = reg(66, 1);
/// Motor current, raw units, sign bit 15. See `hardware/params.toml` for the unit.
pub const PRESENT_CURRENT: Reg = reg(69, 2);

/// First register above the EEPROM area.
pub const RAM_START: u8 = 40;
/// Size of the table the simulated servo keeps.
pub const TABLE_LEN: usize = 72;

/// Baud rate codes for [`BAUD_RATE`] (`INST.h`).
#[must_use]
pub const fn baud_code(baud: u32) -> Option<u8> {
    Some(match baud {
        1_000_000 => 0,
        500_000 => 1,
        250_000 => 2,
        128_000 => 3,
        115_200 => 4,
        76_800 => 5,
        57_600 => 6,
        38_400 => 7,
        _ => return None,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_feedback_block_is_contiguous() {
        assert_eq!(PRESENT_POSITION.addr + PRESENT_POSITION.len, PRESENT_SPEED.addr);
        assert_eq!(PRESENT_SPEED.addr + PRESENT_SPEED.len, PRESENT_LOAD.addr);
        assert_eq!(PRESENT_LOAD.addr + PRESENT_LOAD.len, PRESENT_VOLTAGE.addr);
        assert_eq!(PRESENT_VOLTAGE.addr + 1, PRESENT_TEMPERATURE.addr);
        assert!(usize::from(PRESENT_CURRENT.addr + PRESENT_CURRENT.len) <= TABLE_LEN);
    }

    #[test]
    fn baud_codes_match_the_sdk() {
        assert_eq!(baud_code(1_000_000), Some(0));
        assert_eq!(baud_code(115_200), Some(4));
        assert_eq!(baud_code(9600), None);
    }
}
