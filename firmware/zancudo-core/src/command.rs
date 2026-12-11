//! The operator's line protocol: one short text line per command, over the USB serial console.
//!
//! ```text
//! arm            torque on, gather the legs, stand up
//! stop           torque off, now (also: s, x, or an empty line... anything starting with "stop")
//! sit            lower the body, then torque off
//! clear          forget a latched fault (does not arm)
//! walk | trot    choose the gait (changes when the robot is standing still)
//! v VX VY WZ     velocity: mm/s forward, mm/s left, deg/s turning left; also keeps the link alive
//! h MM           hip height above the feet
//! status         one line of state
//! bus            bus timing of the last cycles
//! help           this list
//! ```

use zancudo_gait::GaitKind;

/// A parsed command.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Command {
    /// Torque on and stand up.
    Arm,
    /// Torque off, now.
    Stop,
    /// Sit down, then torque off.
    Sit,
    /// Forget a latched fault.
    Clear,
    /// Choose the gait.
    Gait(GaitKind),
    /// Velocity: mm/s, mm/s, rad/s.
    Velocity {
        /// Forward speed, mm/s.
        vx_mm_s: f32,
        /// Speed to the left, mm/s.
        vy_mm_s: f32,
        /// Turn rate, rad/s, positive to the left.
        wz_rad_s: f32,
    },
    /// Hip height above the foot centres, mm.
    Height(f32),
    /// Report state.
    Status,
    /// Report bus timing.
    Bus,
    /// Print the command list.
    Help,
}

/// Why a line was not understood.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ParseError {
    /// Not a command.
    Unknown,
    /// A number is missing or malformed.
    BadNumber,
}

/// The help text, one command per line.
pub const HELP: &str =
    "arm | stop | sit | clear | walk | trot | v VX VY WZ (mm/s, mm/s, deg/s) | h MM | status | bus | help";

/// A small decimal parser: sign, digits, optional fraction. No exponent, no infinities.
fn number(text: &str) -> Result<f32, ParseError> {
    let (neg, digits) = match text.as_bytes().first() {
        Some(b'-') => (true, &text[1..]),
        Some(b'+') => (false, &text[1..]),
        _ => (false, text),
    };
    if digits.is_empty() || digits.len() > 12 {
        return Err(ParseError::BadNumber);
    }
    let (mut value, mut scale, mut seen_dot, mut any) = (0.0f32, 1.0f32, false, false);
    for b in digits.bytes() {
        match b {
            b'0'..=b'9' => {
                any = true;
                value = value * 10.0 + f32::from(b - b'0');
                if seen_dot {
                    scale *= 10.0;
                }
            }
            b'.' if !seen_dot => seen_dot = true,
            _ => return Err(ParseError::BadNumber),
        }
    }
    if !any {
        return Err(ParseError::BadNumber);
    }
    let v = value / scale;
    Ok(if neg { -v } else { v })
}

/// Parse one line. Anything that starts with `stop`, a lone `s` or `x`, and the empty line all
/// mean stop: the command that must never be mistyped.
///
/// # Errors
///
/// [`ParseError`] for anything else that is not a command.
pub fn parse(line: &str) -> Result<Command, ParseError> {
    let line = line.trim();
    if line.is_empty() || line == "s" || line == "x" || line.starts_with("stop") || line.starts_with("STOP") {
        return Ok(Command::Stop);
    }
    let mut words = line.split_ascii_whitespace();
    let head = words.next().ok_or(ParseError::Unknown)?;
    let mut next = || words.next().ok_or(ParseError::BadNumber).and_then(number);
    Ok(match head {
        "arm" => Command::Arm,
        "sit" => Command::Sit,
        "clear" => Command::Clear,
        "walk" => Command::Gait(GaitKind::Walk),
        "trot" => Command::Gait(GaitKind::Trot),
        "v" => {
            let (vx, vy, wz) = (next()?, next()?, next()?);
            Command::Velocity {
                vx_mm_s: vx,
                vy_mm_s: vy,
                wz_rad_s: wz * core::f32::consts::PI / 180.0,
            }
        }
        "h" => Command::Height(next()?),
        "status" => Command::Status,
        "bus" => Command::Bus,
        "help" | "?" => Command::Help,
        _ => return Err(ParseError::Unknown),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stop_has_many_spellings() {
        for line in [
            "stop",
            "s",
            "x",
            "",
            "  \r\n",
            "stop!!",
            "STOP",
            "stop now please",
        ] {
            assert_eq!(parse(line), Ok(Command::Stop), "{line:?}");
        }
    }

    #[test]
    fn velocity_takes_three_numbers() {
        let Ok(Command::Velocity {
            vx_mm_s,
            vy_mm_s,
            wz_rad_s,
        }) = parse("v 120 -5.5 30")
        else {
            panic!("not a velocity");
        };
        assert!((vx_mm_s - 120.0).abs() < 1e-4 && (vy_mm_s + 5.5).abs() < 1e-4);
        assert!((wz_rad_s - core::f32::consts::FRAC_PI_6).abs() < 1e-4);
        assert_eq!(parse("v 1 2"), Err(ParseError::BadNumber));
        assert_eq!(parse("v 1 2 nan"), Err(ParseError::BadNumber));
        assert_eq!(parse("v 1e9 0 0"), Err(ParseError::BadNumber));
    }

    #[test]
    fn the_rest_of_the_list() {
        assert_eq!(parse("arm"), Ok(Command::Arm));
        assert_eq!(parse(" trot "), Ok(Command::Gait(GaitKind::Trot)));
        assert_eq!(parse("h 90"), Ok(Command::Height(90.0)));
        assert_eq!(parse("dance"), Err(ParseError::Unknown));
        assert_eq!(parse("armed"), Err(ParseError::Unknown));
    }
}
