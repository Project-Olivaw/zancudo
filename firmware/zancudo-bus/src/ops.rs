//! Setting a servo up before it goes into the robot: find it, give it its ID, centre it, write
//! the protection limits.

use std::time::Duration;

use zancudo_core::params as p;
use zancudo_sts::{Feedback, reg};

use crate::{Error, Port, Result, ping, read, read_reg, write_reg};

/// What `scan` learns about one servo.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Found {
    /// Its ID.
    pub id: u8,
    /// Model number (register 3); an STS3215 reads 777.
    pub model: u16,
    /// Firmware version, major and minor.
    pub firmware: (u8, u8),
    /// Its feedback block.
    pub feedback: Feedback,
}

/// Ping every ID in `ids` and describe the servos that answer.
///
/// # Errors
///
/// [`Error`] on a port failure or a servo that answers a ping but not a read.
pub fn scan(port: &mut dyn Port, ids: std::ops::RangeInclusive<u8>) -> Result<Vec<Found>> {
    let mut found = Vec::new();
    for id in ids {
        match ping(port, id) {
            Ok(true) => found.push(describe(port, id)?),
            Ok(false) => {}
            // A broken answer is information: report it with the ID it happened on.
            Err(e) => return Err(e),
        }
    }
    Ok(found)
}

/// Read one servo's identity and feedback.
///
/// # Errors
///
/// [`Error`] if the servo does not answer properly.
pub fn describe(port: &mut dyn Port, id: u8) -> Result<Found> {
    let model = read_reg(port, id, reg::MODEL)?;
    let major = read_reg(port, id, reg::FIRMWARE_MAJOR)? as u8;
    let minor = read_reg(port, id, reg::FIRMWARE_MINOR)? as u8;
    let block = read(port, id, Feedback::ADDR, Feedback::LEN)?;
    let feedback =
        Feedback::decode(&block).ok_or_else(|| Error::Check(format!("servo {id}: short feedback block")))?;
    Ok(Found {
        id,
        model,
        firmware: (major, minor),
        feedback,
    })
}

/// Run `body` with the servo's EEPROM unlocked, and lock it again whatever happens.
fn unlocked(port: &mut dyn Port, id: u8, body: impl FnOnce(&mut dyn Port) -> Result<u8>) -> Result<()> {
    write_reg(port, id, reg::LOCK, 0)?;
    let result = body(port);
    // The body returns the ID the servo answers on afterwards (set-id changes it).
    let now = *result.as_ref().unwrap_or(&id);
    port.wait(Duration::from_millis(20));
    write_reg(port, now, reg::LOCK, 1)?;
    result.map(|_| ())
}

/// Change a servo's ID. Refuses unless `old` answers and `new` is free, so an ID is never
/// duplicated by this tool.
///
/// # Errors
///
/// [`Error::Check`] when a precondition fails; other errors from the bus.
pub fn set_id(port: &mut dyn Port, old: u8, new: u8) -> Result<()> {
    if new == 0 || new > 253 {
        return Err(Error::Check(format!("{new} is not a usable ID (1 to 253)")));
    }
    if old == new {
        return Err(Error::Check(format!("the servo already has ID {new}")));
    }
    if !ping(port, old)? {
        return Err(Error::NoAnswer(old));
    }
    if ping(port, new).unwrap_or(true) {
        return Err(Error::Check(format!(
            "a servo already answers on ID {new}: connect only the servo you are setting, or pick another ID"
        )));
    }
    write_reg(port, old, reg::TORQUE_ENABLE, 0)?;
    unlocked(port, old, |port| {
        // The acknowledgement of this write may come from the old or the new ID: do not wait on it.
        let mut tx = [0u8; 8];
        let n = zancudo_sts::packet::write_u8(old, reg::ID, new, &mut tx)?;
        crate::exchange(port, &tx[..n], 6)?;
        port.wait(Duration::from_millis(20));
        Ok(new)
    })?;
    if !ping(port, new)? {
        return Err(Error::Check(format!("wrote ID {new} but nothing answers on it")));
    }
    if ping(port, old).unwrap_or(true) {
        return Err(Error::Check(format!(
            "ID {old} still answers: is a second servo connected?"
        )));
    }
    Ok(())
}

/// Make the servo's present position its centre (2048). Torque must be off and the horn must
/// be where "leg straight down" will be: see `docs/06-calibrate.md`.
///
/// # Errors
///
/// [`Error`] from the bus, or [`Error::Check`] if the servo does not read 2048 afterwards.
pub fn centre(port: &mut dyn Port, id: u8) -> Result<i16> {
    write_reg(port, id, reg::TORQUE_ENABLE, 0)?;
    // 128 in the torque switch: "store the present position as the middle" (Feetech SDK, CalibrationOfs).
    write_reg(port, id, reg::TORQUE_ENABLE, 128)?;
    port.wait(Duration::from_millis(50));
    let now = zancudo_sts::decode_sign_magnitude(read_reg(port, id, reg::PRESENT_POSITION)?, 15);
    if (now - 2048).abs() > 8 {
        return Err(Error::Check(format!(
            "servo {id} reads {now} after centring, expected 2048"
        )));
    }
    Ok(now)
}

/// The EEPROM values `configure` writes: the second safety layer, inside the servo.
#[must_use]
pub fn protection() -> [(zancudo_sts::Reg, u16, &'static str); 5] {
    [
        (reg::RETURN_DELAY, 0, "answer delay"),
        (
            reg::MAX_TORQUE,
            p::SERVO_MAX_TORQUE_PERMILLE,
            "maximum torque, per mille",
        ),
        (
            reg::PROTECTION_CURRENT,
            p::SERVO_PROTECTION_CURRENT_RAW,
            "protection current, raw",
        ),
        (
            reg::OVERLOAD_TORQUE,
            u16::from(p::SERVO_OVERLOAD_TORQUE_PERCENT),
            "overload torque, percent",
        ),
        (
            reg::PROTECTION_TIME,
            u16::from(p::SERVO_PROTECTION_TIME_10MS),
            "protection time, 10 ms",
        ),
    ]
}

/// Write the protection limits to a servo's EEPROM and read them back.
///
/// # Errors
///
/// [`Error`] from the bus, or [`Error::Check`] if a value does not read back.
pub fn configure(port: &mut dyn Port, id: u8) -> Result<Vec<(&'static str, u16, u16)>> {
    let mut changed = Vec::new();
    for (r, want, name) in protection() {
        let before = read_reg(port, id, r)?;
        if before != want {
            changed.push((name, before, want));
        }
    }
    if changed.is_empty() {
        return Ok(changed);
    }
    write_reg(port, id, reg::TORQUE_ENABLE, 0)?;
    unlocked(port, id, |port| {
        for (r, want, _) in protection() {
            write_reg(port, id, r, want)?;
        }
        Ok(id)
    })?;
    for (r, want, name) in protection() {
        let got = read_reg(port, id, r)?;
        if got != want {
            return Err(Error::Check(format!(
                "servo {id}: {name} reads {got} after writing {want}"
            )));
        }
    }
    Ok(changed)
}
