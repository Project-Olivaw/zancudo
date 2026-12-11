//! The bench tool's operations, separate from the serial port so they can be tested against a
//! simulated bus (`tests/ops.rs`). `main.rs` is the command line.
//!
//! Everything here talks to servos one instruction at a time and checks every answer: on the
//! bench, a clear error beats speed.

#![cfg_attr(test, allow(clippy::unwrap_used, clippy::expect_used))]

pub mod bench;
pub mod ops;

use std::fmt;
use std::time::Duration;

use zancudo_sts::status::ParseError;
use zancudo_sts::{PacketError, Reg, packet, parse_status};

/// Something that carries packets: a serial port, or the simulated bus in the tests.
pub trait Port {
    /// Send `tx`, then collect up to `expect` bytes of answer (fewer if the time runs out).
    ///
    /// # Errors
    ///
    /// An I/O error from the port.
    fn transact(&mut self, tx: &[u8], expect: usize) -> std::io::Result<Vec<u8>>;

    /// Collect up to `n` more bytes of the same answer. Only a port that can come up short
    /// (a real one) needs to implement this.
    ///
    /// # Errors
    ///
    /// An I/O error from the port.
    fn more(&mut self, _n: usize) -> std::io::Result<Vec<u8>> {
        Ok(Vec::new())
    }

    /// Let time pass (the simulated bus moves its servos; a real port just sleeps).
    fn wait(&mut self, time: Duration) {
        std::thread::sleep(time);
    }
}

/// What can go wrong on the bench.
#[derive(Debug)]
pub enum Error {
    /// The port failed.
    Io(std::io::Error),
    /// A packet could not be built.
    Packet(PacketError),
    /// Servo `id` did not answer.
    NoAnswer(u8),
    /// Servo `id` answered with garbage: usually two servos on the same ID.
    Garbled(u8, ParseError),
    /// A check before or after an operation failed; the text says which.
    Check(String),
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Io(e) => write!(f, "serial port: {e}"),
            Self::Packet(e) => write!(f, "packet: {e:?}"),
            Self::NoAnswer(id) => write!(
                f,
                "servo {id} did not answer (power on? cable seated? right ID? try `scan`)"
            ),
            Self::Garbled(id, e) => {
                write!(
                    f,
                    "servo {id} answered with a broken packet ({e:?}): two servos on the same ID talk over each other"
                )
            }
            Self::Check(text) => f.write_str(text),
        }
    }
}

impl From<std::io::Error> for Error {
    fn from(e: std::io::Error) -> Self {
        Self::Io(e)
    }
}

impl From<PacketError> for Error {
    fn from(e: PacketError) -> Self {
        Self::Packet(e)
    }
}

/// Shorthand.
pub type Result<T> = std::result::Result<T, Error>;

/// Send `tx` and return the answer without the echo of `tx`, if the adapter echoes.
///
/// An instruction packet has the same framing as a status packet, so an echo left in place
/// would be read as an answer from a servo that may not exist.
///
/// # Errors
///
/// An I/O error from the port.
pub fn exchange(port: &mut dyn Port, tx: &[u8], expect: usize) -> std::io::Result<Vec<u8>> {
    let mut rx = port.transact(tx, expect)?;
    if !tx.is_empty() && rx.starts_with(tx) {
        rx.drain(..tx.len());
        if rx.len() < expect {
            let need = expect - rx.len();
            rx.extend(port.more(need)?);
        }
    }
    Ok(rx)
}

/// Find the first valid status packet in `rx` (an adapter may echo what was sent).
fn first_status(id: u8, rx: &[u8]) -> Result<(u8, Vec<u8>)> {
    let mut last = ParseError::Incomplete;
    for start in 0..rx.len() {
        match parse_status(&rx[start..]) {
            Ok((st, _)) if st.id == id => return Ok((st.error.0, st.params.to_vec())),
            Ok(_) => {}
            Err(e) => last = e,
        }
    }
    if rx.is_empty() {
        Err(Error::NoAnswer(id))
    } else {
        Err(Error::Garbled(id, last))
    }
}

/// Ping a servo: `Ok(true)` if it answers.
///
/// # Errors
///
/// [`Error`] on a port failure or a broken answer.
pub fn ping(port: &mut dyn Port, id: u8) -> Result<bool> {
    let mut tx = [0u8; 8];
    let n = packet::ping(id, &mut tx)?;
    let rx = exchange(port, &tx[..n], 6)?;
    match first_status(id, &rx) {
        Ok(_) => Ok(true),
        Err(Error::NoAnswer(_)) => Ok(false),
        Err(e) => Err(e),
    }
}

/// Read `len` bytes at `addr`.
///
/// # Errors
///
/// [`Error`] if the servo does not answer properly.
pub fn read(port: &mut dyn Port, id: u8, addr: u8, len: u8) -> Result<Vec<u8>> {
    let mut tx = [0u8; 8];
    let n = packet::read(id, addr, len, &mut tx)?;
    let rx = exchange(port, &tx[..n], 6 + usize::from(len))?;
    let (_, params) = first_status(id, &rx)?;
    if params.len() == usize::from(len) {
        Ok(params)
    } else {
        Err(Error::Garbled(id, ParseError::BadLength))
    }
}

/// Read a one- or two-byte register.
///
/// # Errors
///
/// [`Error`] if the servo does not answer properly.
pub fn read_reg(port: &mut dyn Port, id: u8, reg: Reg) -> Result<u16> {
    let b = read(port, id, reg.addr, reg.len)?;
    Ok(if reg.len == 1 {
        u16::from(b[0])
    } else {
        u16::from_le_bytes([b[0], b[1]])
    })
}

/// Write a one- or two-byte register and wait for the acknowledgement.
///
/// # Errors
///
/// [`Error`] if the servo does not acknowledge.
pub fn write_reg(port: &mut dyn Port, id: u8, reg: Reg, value: u16) -> Result<()> {
    let mut tx = [0u8; 16];
    let n = if reg.len == 1 {
        packet::write_u8(id, reg, value as u8, &mut tx)?
    } else {
        packet::write_u16(id, reg, value, &mut tx)?
    };
    let rx = exchange(port, &tx[..n], 6)?;
    first_status(id, &rx).map(|_| ())
}
