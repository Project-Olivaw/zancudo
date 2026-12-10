//! Instruction packets, built into a caller's buffer. Byte layout follows `SCS.cpp`.

use crate::reg::Reg;

/// The address every servo listens to and none answers on.
pub const BROADCAST_ID: u8 = 0xFE;
/// Highest address a servo can have (`scservo_def.py`: `MAX_ID`).
pub const MAX_ID: u8 = 0xFC;
/// Bytes around the parameters of any packet: two header bytes, id, length, instruction, checksum.
pub const OVERHEAD: usize = 6;

/// Instruction codes (`INST.h`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum Instruction {
    /// Ask a servo whether it is there.
    Ping = 0x01,
    /// Read bytes from the memory table.
    Read = 0x02,
    /// Write bytes to the memory table.
    Write = 0x03,
    /// Write, but hold the value until [`Instruction::Action`].
    RegWrite = 0x04,
    /// Apply every held write.
    Action = 0x05,
    /// Read the same registers from several servos; each answers in turn.
    SyncRead = 0x82,
    /// Write the same registers on several servos with one packet; nobody answers.
    SyncWrite = 0x83,
}

/// Why a packet could not be built.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PacketError {
    /// The output buffer is shorter than the packet.
    BufferTooSmall,
    /// The packet would not fit the one-byte length field.
    TooLong,
    /// A sync-write item did not have the declared width, or more items were pushed than declared.
    BadItem,
}

/// Checksum over everything between the header and the checksum itself: the inverted low byte
/// of the sum.
#[must_use]
pub fn checksum(body: &[u8]) -> u8 {
    !body.iter().fold(0u8, |a, b| a.wrapping_add(*b))
}

fn frame(id: u8, instr: Instruction, params: &[&[u8]], out: &mut [u8]) -> Result<usize, PacketError> {
    let n: usize = params.iter().map(|p| p.len()).sum();
    let total = n + OVERHEAD;
    let len = u8::try_from(n + 2).map_err(|_| PacketError::TooLong)?;
    let buf = out.get_mut(..total).ok_or(PacketError::BufferTooSmall)?;
    buf[0] = 0xFF;
    buf[1] = 0xFF;
    buf[2] = id;
    buf[3] = len;
    buf[4] = instr as u8;
    let mut at = 5;
    for p in params {
        buf[at..at + p.len()].copy_from_slice(p);
        at += p.len();
    }
    buf[at] = checksum(&buf[2..at]);
    Ok(total)
}

/// `PING`: six bytes. The servo answers with an empty status packet.
///
/// # Errors
///
/// [`PacketError::BufferTooSmall`] if `out` is shorter than six bytes.
pub fn ping(id: u8, out: &mut [u8]) -> Result<usize, PacketError> {
    frame(id, Instruction::Ping, &[], out)
}

/// `READ` `len` bytes starting at `addr`.
///
/// # Errors
///
/// [`PacketError::BufferTooSmall`] if `out` is shorter than eight bytes.
pub fn read(id: u8, addr: u8, len: u8, out: &mut [u8]) -> Result<usize, PacketError> {
    frame(id, Instruction::Read, &[&[addr, len]], out)
}

/// `READ` one register.
///
/// # Errors
///
/// As [`read`].
pub fn read_reg(id: u8, reg: Reg, out: &mut [u8]) -> Result<usize, PacketError> {
    read(id, reg.addr, reg.len, out)
}

/// `WRITE` `data` starting at `addr`.
///
/// # Errors
///
/// [`PacketError::BufferTooSmall`] or [`PacketError::TooLong`].
pub fn write(id: u8, addr: u8, data: &[u8], out: &mut [u8]) -> Result<usize, PacketError> {
    frame(id, Instruction::Write, &[&[addr], data], out)
}

/// `WRITE` one byte.
///
/// # Errors
///
/// As [`write`].
pub fn write_u8(id: u8, reg: Reg, value: u8, out: &mut [u8]) -> Result<usize, PacketError> {
    write(id, reg.addr, &[value], out)
}

/// `WRITE` one 16-bit value, low byte first.
///
/// # Errors
///
/// As [`write`].
pub fn write_u16(id: u8, reg: Reg, value: u16, out: &mut [u8]) -> Result<usize, PacketError> {
    write(id, reg.addr, &value.to_le_bytes(), out)
}

/// `REG WRITE`: as [`write`], applied on the next [`action`].
///
/// # Errors
///
/// As [`write`].
pub fn reg_write(id: u8, addr: u8, data: &[u8], out: &mut [u8]) -> Result<usize, PacketError> {
    frame(id, Instruction::RegWrite, &[&[addr], data], out)
}

/// `ACTION`: apply held writes.
///
/// # Errors
///
/// [`PacketError::BufferTooSmall`].
pub fn action(id: u8, out: &mut [u8]) -> Result<usize, PacketError> {
    frame(id, Instruction::Action, &[], out)
}

/// `SYNC READ` `len` bytes at `addr` from every servo in `ids`. Each answers with its own status
/// packet, in the order listed.
///
/// # Errors
///
/// [`PacketError::BufferTooSmall`] or [`PacketError::TooLong`].
pub fn sync_read(addr: u8, len: u8, ids: &[u8], out: &mut [u8]) -> Result<usize, PacketError> {
    frame(BROADCAST_ID, Instruction::SyncRead, &[&[addr, len], ids], out)
}

/// Builds a `SYNC WRITE` packet one servo at a time.
#[derive(Debug)]
pub struct SyncWriter<'a> {
    out: &'a mut [u8],
    data_len: usize,
    at: usize,
    left: usize,
}

impl<'a> SyncWriter<'a> {
    /// Start a packet that writes `data_len` bytes at `addr` on `count` servos.
    ///
    /// # Errors
    ///
    /// [`PacketError::TooLong`] if it cannot fit the length field,
    /// [`PacketError::BufferTooSmall`] if `out` cannot hold it.
    pub fn begin(out: &'a mut [u8], addr: u8, data_len: u8, count: usize) -> Result<Self, PacketError> {
        let params = 2 + count * (usize::from(data_len) + 1);
        let len = u8::try_from(params + 2).map_err(|_| PacketError::TooLong)?;
        if out.len() < params + OVERHEAD {
            return Err(PacketError::BufferTooSmall);
        }
        out[..7].copy_from_slice(&[
            0xFF,
            0xFF,
            BROADCAST_ID,
            len,
            Instruction::SyncWrite as u8,
            addr,
            data_len,
        ]);
        Ok(Self {
            out,
            data_len: usize::from(data_len),
            at: 7,
            left: count,
        })
    }

    /// Add one servo's bytes.
    ///
    /// # Errors
    ///
    /// [`PacketError::BadItem`] if `data` has the wrong width or the packet is already full.
    pub fn push(&mut self, id: u8, data: &[u8]) -> Result<(), PacketError> {
        if data.len() != self.data_len || self.left == 0 {
            return Err(PacketError::BadItem);
        }
        self.out[self.at] = id;
        self.out[self.at + 1..=self.at + self.data_len].copy_from_slice(data);
        self.at += self.data_len + 1;
        self.left -= 1;
        Ok(())
    }

    /// Close the packet and return its length.
    ///
    /// # Errors
    ///
    /// [`PacketError::BadItem`] if fewer servos were pushed than declared.
    pub fn finish(self) -> Result<usize, PacketError> {
        if self.left != 0 {
            return Err(PacketError::BadItem);
        }
        self.out[self.at] = checksum(&self.out[2..self.at]);
        Ok(self.at + 1)
    }
}

/// `SYNC WRITE` of goal positions only (two bytes at address 42 per servo).
///
/// # Errors
///
/// As [`SyncWriter`]; [`PacketError::BadItem`] if the slices differ in length.
pub fn sync_write_positions(ids: &[u8], ticks: &[i16], out: &mut [u8]) -> Result<usize, PacketError> {
    if ids.len() != ticks.len() {
        return Err(PacketError::BadItem);
    }
    let mut w = SyncWriter::begin(out, crate::reg::GOAL_POSITION.addr, 2, ids.len())?;
    for (id, t) in ids.iter().zip(ticks) {
        w.push(*id, &crate::encode_sign_magnitude(*t, 15).to_le_bytes())?;
    }
    w.finish()
}

/// The seven bytes `SMS_STS::WritePosEx` writes at address 41: acceleration, goal position,
/// goal time (always 0) and speed limit.
#[must_use]
pub fn pos_ex_bytes(ticks: i16, speed_ticks_s: u16, acc: u8) -> [u8; 7] {
    let p = crate::encode_sign_magnitude(ticks, 15).to_le_bytes();
    let s = speed_ticks_s.to_le_bytes();
    [acc, p[0], p[1], 0, 0, s[0], s[1]]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ping_matches_the_protocol_manual() {
        // Communication Protocol User Manual, PING example: ID 1.
        let mut b = [0u8; 8];
        let n = ping(1, &mut b).unwrap();
        assert_eq!(&b[..n], &[0xFF, 0xFF, 0x01, 0x02, 0x01, 0xFB]);
    }

    #[test]
    fn read_and_write_layout() {
        let mut b = [0u8; 16];
        let n = read(1, 56, 2, &mut b).unwrap();
        assert_eq!(&b[..n], &[0xFF, 0xFF, 0x01, 0x04, 0x02, 0x38, 0x02, 0xBE]);
        let n = write_u16(1, crate::reg::GOAL_POSITION, 2048, &mut b).unwrap();
        assert_eq!(&b[..n], &[0xFF, 0xFF, 0x01, 0x05, 0x03, 0x2A, 0x00, 0x08, 0xC4]);
    }

    #[test]
    fn buffers_that_are_too_small_are_refused() {
        let mut b = [0u8; 5];
        assert_eq!(ping(1, &mut b), Err(PacketError::BufferTooSmall));
        let mut big = [0u8; 300];
        let ids = [1u8; 252];
        assert_eq!(sync_read(56, 2, &ids, &mut big), Err(PacketError::TooLong));
    }

    #[test]
    fn sync_writer_counts_its_items() {
        let mut b = [0u8; 32];
        let mut w = SyncWriter::begin(&mut b, 42, 2, 2).unwrap();
        w.push(1, &[0, 8]).unwrap();
        assert_eq!(w.push(2, &[0]), Err(PacketError::BadItem));
        w.push(2, &[0, 8]).unwrap();
        assert_eq!(w.push(3, &[0, 8]), Err(PacketError::BadItem));
        let n = w.finish().unwrap();
        assert_eq!(n, 14);
        assert_eq!(b[3], 10, "(data + id) * servos + 4, as SCS::syncWrite");
        assert_eq!(b[n - 1], checksum(&b[2..n - 1]));
    }
}
