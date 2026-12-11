//! The bytes of one control cycle. Building and parsing only: someone else owns the wire.
//!
//! One cycle on the bus:
//!
//! 1. sync read of the feedback block from all twelve servos (one request, twelve answers);
//! 2. either a sync write of twelve goal positions, or a broadcast "torque off".
//!
//! The timing of those bytes is worked out in `docs/derivations/04-bus-timing.md`.

use zancudo_params::{SERVO_IDS, SERVOS, TORQUE_LIMIT_PERMILLE};
use zancudo_sts::packet::{self, PacketError, SyncWriter};
use zancudo_sts::status::Step;
use zancudo_sts::{BROADCAST_ID, Feedback, StatusParser, reg};

/// Big enough for any frame built here (the three arming frames together are 120 bytes).
pub const TX_MAX: usize = 128;
/// Bytes of one servo's feedback answer on the wire.
pub const FEEDBACK_REPLY_LEN: usize = packet::OVERHEAD + Feedback::LEN as usize;
/// Bytes of a full cycle's answers.
pub const RX_MAX: usize = FEEDBACK_REPLY_LEN * SERVOS;

/// The request for every servo's feedback block.
///
/// # Errors
///
/// [`PacketError`] if `out` is too small.
pub fn read_request(out: &mut [u8]) -> Result<usize, PacketError> {
    packet::sync_read(Feedback::ADDR, Feedback::LEN, &SERVO_IDS, out)
}

/// Twelve goal positions in one frame.
///
/// # Errors
///
/// [`PacketError`] if `out` is too small.
pub fn write_goals(ticks: &[i16; SERVOS], out: &mut [u8]) -> Result<usize, PacketError> {
    packet::sync_write_positions(&SERVO_IDS, ticks, out)
}

/// Torque off for every servo on the bus, whatever its ID. No answer comes back.
///
/// # Errors
///
/// [`PacketError`] if `out` is too small.
pub fn torque_off(out: &mut [u8]) -> Result<usize, PacketError> {
    packet::write_u8(BROADCAST_ID, reg::TORQUE_ENABLE, 0, out)
}

/// The three frames sent when arming, back to back in `out`: the torque limit of every servo,
/// the goal positions, then torque on. Returns the three lengths.
///
/// The goal is written before torque is switched on, so a servo never holds torque towards a
/// stale goal. (Some STS firmware switches torque on by itself when a goal arrives; the explicit
/// third frame makes the result the same either way.)
///
/// # Errors
///
/// [`PacketError`] if `out` is too small.
pub fn arm(ticks: &[i16; SERVOS], out: &mut [u8]) -> Result<[usize; 3], PacketError> {
    let mut w = SyncWriter::begin(out, reg::TORQUE_LIMIT.addr, 2, SERVOS)?;
    for id in SERVO_IDS {
        w.push(id, &TORQUE_LIMIT_PERMILLE.to_le_bytes())?;
    }
    let first = w.finish()?;
    let second = write_goals(ticks, &mut out[first..])?;
    let mut w = SyncWriter::begin(&mut out[first + second..], reg::TORQUE_ENABLE.addr, 1, SERVOS)?;
    for id in SERVO_IDS {
        w.push(id, &[1])?;
    }
    let third = w.finish()?;
    Ok([first, second, third])
}

/// Collects the feedback answers of one cycle from received bytes, in any chunking.
#[derive(Debug)]
pub struct Collector {
    parser: StatusParser,
    got: [Option<Feedback>; SERVOS],
    corrupt: u8,
}

impl Default for Collector {
    fn default() -> Self {
        Self::new()
    }
}

impl Collector {
    /// An empty collector.
    #[must_use]
    pub const fn new() -> Self {
        Self {
            parser: StatusParser::new(),
            got: [None; SERVOS],
            corrupt: 0,
        }
    }

    /// Feed received bytes. Bytes that are not part of a valid answer are skipped: this makes
    /// the collector indifferent to an adapter that echoes what was transmitted.
    pub fn push(&mut self, bytes: &[u8]) {
        for b in bytes {
            match self.parser.push(*b) {
                Step::Pending => {}
                Step::Corrupt => self.corrupt = self.corrupt.saturating_add(1),
                Step::Ready => {
                    if let Some(st) = self.parser.status()
                        && let Some(index) = SERVO_IDS.iter().position(|id| *id == st.id)
                        && st.params.len() == usize::from(Feedback::LEN)
                        && let Some(mut f) = Feedback::decode(st.params)
                    {
                        // The answer's own error byte carries the same bits as register 65.
                        f.status.0 |= st.error.0;
                        self.got[index] = Some(f);
                    }
                    self.parser.reset();
                }
            }
        }
    }

    /// How many servos have answered so far.
    #[must_use]
    pub fn count(&self) -> usize {
        self.got.iter().filter(|f| f.is_some()).count()
    }

    /// Checksum failures seen since the last [`Self::take`].
    #[must_use]
    pub fn corrupt(&self) -> u8 {
        self.corrupt
    }

    /// The cycle's feedback, in bus order; the collector is ready for the next cycle.
    pub fn take(&mut self) -> [Option<Feedback>; SERVOS] {
        self.parser.reset();
        self.corrupt = 0;
        core::mem::replace(&mut self.got, [None; SERVOS])
    }
}
