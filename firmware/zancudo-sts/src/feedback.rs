//! What a servo reports about itself, decoded from one read of addresses 56 to 70.

use crate::reg;
use crate::status::ErrorFlags;

/// Decode a sign-magnitude value: bit `sign_bit` set means negative (`SMS_STS::ReadPos`).
#[must_use]
pub const fn decode_sign_magnitude(raw: u16, sign_bit: u8) -> i16 {
    let mask = 1u16 << sign_bit;
    let mag = (raw & (mask - 1)) as i16;
    if raw & mask != 0 { -mag } else { mag }
}

/// Encode a signed value as sign-magnitude with the sign in bit `sign_bit`. Magnitudes that do
/// not fit below the sign bit are clipped.
#[must_use]
pub const fn encode_sign_magnitude(value: i16, sign_bit: u8) -> u16 {
    let mask = 1u16 << sign_bit;
    let mag = value.unsigned_abs();
    let mag = if mag > mask - 1 { mask - 1 } else { mag };
    if value < 0 { mag | mask } else { mag }
}

/// One servo's state, in the servo's own units.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Feedback {
    /// Position in encoder ticks (4096 per turn).
    pub position_ticks: i16,
    /// Speed in ticks per second.
    pub speed_ticks_s: i16,
    /// Drive to the motor in per mille of full PWM, signed. Not a torque.
    pub load_permille: i16,
    /// Supply voltage in tenths of a volt.
    pub voltage_dv: u8,
    /// Temperature in degrees Celsius.
    pub temperature_c: u8,
    /// Fault bits (register 65).
    pub status: ErrorFlags,
    /// Whether the servo says it is moving.
    pub moving: bool,
    /// Motor current in raw units, signed.
    pub current_raw: i16,
}

impl Feedback {
    /// First address of the block.
    pub const ADDR: u8 = reg::PRESENT_POSITION.addr;
    /// Length of the block: addresses 56 to 70.
    pub const LEN: u8 = reg::PRESENT_CURRENT.addr + reg::PRESENT_CURRENT.len - reg::PRESENT_POSITION.addr;
    /// Length of the short block: position, speed, load, voltage, temperature (56 to 63).
    pub const SHORT_LEN: u8 = 8;

    /// Decode the parameters of a status packet that answered a read of [`Self::LEN`] bytes at
    /// [`Self::ADDR`]. A short block ([`Self::SHORT_LEN`]) decodes with the last three fields zero.
    #[must_use]
    pub fn decode(p: &[u8]) -> Option<Self> {
        let word = |at: usize| Some(u16::from_le_bytes([*p.get(at)?, *p.get(at + 1)?]));
        let mut f = Self {
            position_ticks: decode_sign_magnitude(word(0)?, 15),
            speed_ticks_s: decode_sign_magnitude(word(2)?, 15),
            load_permille: decode_sign_magnitude(word(4)?, 10),
            voltage_dv: *p.get(6)?,
            temperature_c: *p.get(7)?,
            ..Self::default()
        };
        if p.len() >= usize::from(Self::LEN) {
            f.status = ErrorFlags(p[usize::from(reg::STATUS.addr - Self::ADDR)]);
            f.moving = p[usize::from(reg::MOVING.addr - Self::ADDR)] != 0;
            f.current_raw =
                decode_sign_magnitude(word(usize::from(reg::PRESENT_CURRENT.addr - Self::ADDR))?, 15);
        }
        Some(f)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sign_magnitude_round_trips() {
        for v in [-2047i16, -1, 0, 1, 1000, 2047] {
            assert_eq!(decode_sign_magnitude(encode_sign_magnitude(v, 15), 15), v);
        }
        for v in [-1000i16, -1, 0, 1000] {
            assert_eq!(decode_sign_magnitude(encode_sign_magnitude(v, 10), 10), v);
        }
        assert_eq!(encode_sign_magnitude(-5, 15), 0x8005);
        assert_eq!(encode_sign_magnitude(-300, 10), 0x0400 + 300);
        assert_eq!(encode_sign_magnitude(5000, 10), 1023);
    }

    #[test]
    fn decodes_a_full_block() {
        let mut p = [0u8; 15];
        p[0..2].copy_from_slice(&2148u16.to_le_bytes());
        p[2..4].copy_from_slice(&0x8032u16.to_le_bytes());
        p[4..6].copy_from_slice(&(0x0400u16 + 250).to_le_bytes());
        p[6] = 118;
        p[7] = 41;
        p[9] = 0x20;
        p[10] = 1;
        p[13..15].copy_from_slice(&77u16.to_le_bytes());
        let f = Feedback::decode(&p).unwrap();
        assert_eq!(f.position_ticks, 2148);
        assert_eq!(f.speed_ticks_s, -50);
        assert_eq!(f.load_permille, -250);
        assert_eq!((f.voltage_dv, f.temperature_c), (118, 41));
        assert!(f.status.overload() && f.moving);
        assert_eq!(f.current_raw, 77);
        assert_eq!(Feedback::LEN, 15);
    }

    #[test]
    fn short_blocks_decode_and_tiny_ones_do_not() {
        let p = [0, 8, 0, 0, 0, 0, 120, 30];
        let f = Feedback::decode(&p).unwrap();
        assert_eq!(f.position_ticks, 2048);
        assert_eq!(f.current_raw, 0);
        assert!(Feedback::decode(&p[..7]).is_none());
    }
}
