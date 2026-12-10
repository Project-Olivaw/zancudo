//! Feetech STS/SMS serial bus servo protocol, with no I/O in it.
//!
//! The crate builds instruction packets into a caller's buffer and parses status packets out of
//! received bytes. Whoever owns the wire (the ESP32 UART in `zancudo-fw`, a USB serial port in
//! `zancudo-bus`, the simulated bus in [`sim`]) moves the bytes.
//!
//! ```text
//! instruction:  FF FF  ID  LEN  INSTR  PARAM...  CHK      LEN = params + 2
//! status:       FF FF  ID  LEN  ERROR  PARAM...  CHK      CHK = !(ID + LEN + ... + last param)
//! ```
//!
//! Sources, read while writing this crate (see `docs/papers/README.md`):
//! Feetech's own SCServo library (`SCS.cpp`, `SMS_STS.cpp`, `INST.h`), Feetech's Python SDK
//! (`scservo_sdk`) and LeRobot's control table for the STS series. Addresses that appear in only
//! one of them say so in [`reg`].
//!
//! Multi-byte values are little-endian on the STS series, and signed values are sign-magnitude
//! (a sign bit, not two's complement): see [`feedback::decode_sign_magnitude`].

#![cfg_attr(not(test), no_std)]
#![cfg_attr(test, allow(clippy::unwrap_used, clippy::expect_used))]

pub mod feedback;
pub mod packet;
pub mod reg;
pub mod sim;
pub mod status;

pub use feedback::{Feedback, decode_sign_magnitude, encode_sign_magnitude};
pub use packet::{BROADCAST_ID, Instruction, PacketError, SyncWriter, checksum};
pub use reg::Reg;
pub use status::{ErrorFlags, ParseError, Status, StatusParser, parse_status};

/// Encoder counts per output revolution (12-bit magnetic encoder).
pub const TICKS_PER_REV: i32 = 4096;
/// The count at the middle of the travel, where a new servo is centred.
pub const CENTER_TICKS: i32 = 2048;
/// Bits on the wire per byte at 8N1: start, eight data bits, stop.
pub const BITS_PER_BYTE: u32 = 10;

/// Time on the wire for `bytes` bytes at `baud`, in microseconds, rounded up.
#[must_use]
pub const fn wire_time_us(bytes: u32, baud: u32) -> u32 {
    if baud == 0 {
        return u32::MAX;
    }
    (bytes * BITS_PER_BYTE * 1_000_000).div_ceil(baud)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_byte_takes_ten_microseconds_at_one_megabaud() {
        assert_eq!(wire_time_us(1, 1_000_000), 10);
        assert_eq!(wire_time_us(21, 1_000_000), 210);
        assert_eq!(wire_time_us(1, 115_200), 87);
        assert_eq!(wire_time_us(1, 0), u32::MAX);
    }
}
