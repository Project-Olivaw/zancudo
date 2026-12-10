//! Status packets: what a servo sends back.

use crate::packet::checksum;

/// Longest parameter block the parser keeps (a full feedback block is 15 bytes).
pub const MAX_PARAMS: usize = 32;

/// The fault byte of a status packet (`scservo_sdk`: `ERRBIT_*`). Zero means healthy.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct ErrorFlags(pub u8);

impl ErrorFlags {
    /// Supply voltage outside the servo's limits.
    pub const VOLTAGE: u8 = 1;
    /// Position sensor fault.
    pub const ANGLE: u8 = 2;
    /// Temperature above the servo's limit.
    pub const OVERHEAT: u8 = 4;
    /// Current above the servo's limit.
    pub const OVERCURRENT: u8 = 8;
    /// Overload: the servo pushed against a load for too long.
    pub const OVERLOAD: u8 = 32;

    /// No fault bits set.
    #[must_use]
    pub const fn is_ok(self) -> bool {
        self.0 == 0
    }
    /// Voltage fault.
    #[must_use]
    pub const fn voltage(self) -> bool {
        self.0 & Self::VOLTAGE != 0
    }
    /// Sensor fault.
    #[must_use]
    pub const fn angle(self) -> bool {
        self.0 & Self::ANGLE != 0
    }
    /// Overheat.
    #[must_use]
    pub const fn overheat(self) -> bool {
        self.0 & Self::OVERHEAT != 0
    }
    /// Over-current.
    #[must_use]
    pub const fn overcurrent(self) -> bool {
        self.0 & Self::OVERCURRENT != 0
    }
    /// Overload.
    #[must_use]
    pub const fn overload(self) -> bool {
        self.0 & Self::OVERLOAD != 0
    }
}

/// A parsed status packet. `params` borrows from the bytes it was parsed from.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Status<'a> {
    /// Who answered.
    pub id: u8,
    /// Its fault byte.
    pub error: ErrorFlags,
    /// The bytes it returned.
    pub params: &'a [u8],
}

/// Why bytes did not parse as a status packet.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ParseError {
    /// Not enough bytes yet.
    Incomplete,
    /// No `FF FF` header in the bytes.
    NoHeader,
    /// The length field is below 2 or above what the parser keeps.
    BadLength,
    /// The checksum does not match.
    BadChecksum,
}

/// Parse the first status packet in `buf`, skipping anything before its header. Returns the
/// packet and how many bytes of `buf` it used (garbage included), so the caller can continue
/// after it.
///
/// # Errors
///
/// [`ParseError`]. On [`ParseError::BadChecksum`] and [`ParseError::BadLength`] the caller should
/// drop at least one byte and try again.
pub fn parse_status(buf: &[u8]) -> Result<(Status<'_>, usize), ParseError> {
    let start = buf
        .windows(2)
        .position(|w| w == [0xFF, 0xFF])
        .ok_or(if buf.len() < 2 {
            ParseError::Incomplete
        } else {
            ParseError::NoHeader
        })?;
    let p = &buf[start..];
    // A third 0xFF is still header: ids stop at 0xFE.
    let p = if p.get(2) == Some(&0xFF) { &p[1..] } else { p };
    let skipped = buf.len() - p.len();
    let (id, len) = match (p.get(2), p.get(3)) {
        (Some(id), Some(len)) => (*id, usize::from(*len)),
        _ => return Err(ParseError::Incomplete),
    };
    if !(2..=MAX_PARAMS + 2).contains(&len) {
        return Err(ParseError::BadLength);
    }
    let total = len + 4;
    let pkt = p.get(..total).ok_or(ParseError::Incomplete)?;
    if checksum(&pkt[2..total - 1]) != pkt[total - 1] {
        return Err(ParseError::BadChecksum);
    }
    Ok((
        Status {
            id,
            error: ErrorFlags(pkt[4]),
            params: &pkt[5..total - 1],
        },
        skipped + total,
    ))
}

/// What [`StatusParser::push`] found after one more byte.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Step {
    /// Nothing complete yet.
    Pending,
    /// A whole packet with a good checksum: read it with [`StatusParser::status`].
    Ready,
    /// A whole packet with a bad checksum or length; the parser has resynchronised.
    Corrupt,
}

/// Byte-at-a-time parser for the firmware's UART task.
#[derive(Debug, Clone)]
pub struct StatusParser {
    buf: [u8; MAX_PARAMS + 6],
    len: usize,
    ready: bool,
}

impl Default for StatusParser {
    fn default() -> Self {
        Self::new()
    }
}

impl StatusParser {
    /// An empty parser.
    #[must_use]
    pub const fn new() -> Self {
        Self {
            buf: [0; MAX_PARAMS + 6],
            len: 0,
            ready: false,
        }
    }

    /// Forget everything received so far.
    pub fn reset(&mut self) {
        self.len = 0;
        self.ready = false;
    }

    /// Feed one received byte.
    pub fn push(&mut self, byte: u8) -> Step {
        if self.ready {
            self.reset();
        }
        // Header hunt: keep only `FF FF`, then anything.
        match self.len {
            0 if byte != 0xFF => return Step::Pending,
            1 if byte != 0xFF => {
                self.len = 0;
                return Step::Pending;
            }
            2 if byte == 0xFF => return Step::Pending,
            _ => {}
        }
        self.buf[self.len] = byte;
        self.len += 1;
        if self.len < 4 {
            return Step::Pending;
        }
        let len = usize::from(self.buf[3]);
        if !(2..=MAX_PARAMS + 2).contains(&len) {
            self.len = 0;
            return Step::Corrupt;
        }
        if self.len < len + 4 {
            return Step::Pending;
        }
        if checksum(&self.buf[2..self.len - 1]) == self.buf[self.len - 1] {
            self.ready = true;
            Step::Ready
        } else {
            self.len = 0;
            Step::Corrupt
        }
    }

    /// The packet completed by the last [`Step::Ready`].
    #[must_use]
    pub fn status(&self) -> Option<Status<'_>> {
        self.ready.then(|| Status {
            id: self.buf[2],
            error: ErrorFlags(self.buf[4]),
            params: &self.buf[5..self.len - 1],
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const PONG: [u8; 6] = [0xFF, 0xFF, 0x01, 0x02, 0x00, 0xFC];

    #[test]
    fn parses_the_manual_ping_reply() {
        let (s, used) = parse_status(&PONG).unwrap();
        assert_eq!((s.id, s.error.is_ok(), s.params.len(), used), (1, true, 0, 6));
    }

    #[test]
    fn skips_noise_and_reports_what_it_used() {
        let mut b = vec![0x00, 0x12, 0xFF];
        b.extend_from_slice(&PONG);
        b.extend_from_slice(&[0xFF, 0xFF, 0x02]);
        let (s, used) = parse_status(&b).unwrap();
        assert_eq!((s.id, used), (1, 9));
        assert_eq!(parse_status(&b[used..]), Err(ParseError::Incomplete));
    }

    #[test]
    fn rejects_bad_checksums_and_lengths() {
        let mut bad = PONG;
        bad[5] ^= 1;
        assert_eq!(parse_status(&bad), Err(ParseError::BadChecksum));
        assert_eq!(
            parse_status(&[0xFF, 0xFF, 1, 1, 0, 0]),
            Err(ParseError::BadLength)
        );
        assert_eq!(parse_status(&[1, 2, 3]), Err(ParseError::NoHeader));
        assert_eq!(parse_status(&[0xFF]), Err(ParseError::Incomplete));
    }

    #[test]
    fn streaming_parser_agrees_with_the_slice_parser() {
        let reply = [0xFF, 0xFF, 0x03, 0x04, 0x20, 0x00, 0x08, !(3u8 + 4 + 0x20 + 8)];
        let mut stream = vec![0x55, 0xFF];
        stream.extend_from_slice(&reply);
        stream.extend_from_slice(&PONG);
        let mut p = StatusParser::new();
        let mut seen = Vec::new();
        for b in stream {
            if p.push(b) == Step::Ready {
                let s = p.status().unwrap();
                seen.push((s.id, s.error.0, s.params.to_vec()));
            }
        }
        assert_eq!(seen, vec![(3, 0x20, vec![0x00, 0x08]), (1, 0, vec![])]);
    }

    #[test]
    fn streaming_parser_recovers_from_a_corrupt_packet() {
        let mut p = StatusParser::new();
        let mut bad = PONG;
        bad[5] = 0;
        let steps: Vec<Step> = bad.iter().chain(PONG.iter()).map(|b| p.push(*b)).collect();
        assert_eq!(steps[5], Step::Corrupt);
        assert_eq!(steps[11], Step::Ready);
        assert_eq!(p.status().unwrap().id, 1);
    }
}
