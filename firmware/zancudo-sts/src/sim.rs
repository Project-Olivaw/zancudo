//! A simulated bus of servos: enough of the STS3215 to test tools and firmware logic without
//! hardware. It answers the same bytes a real servo would, as far as the SDK sources describe
//! them; it has never been compared with a real bus capture.

use crate::packet::{BROADCAST_ID, Instruction, checksum};
use crate::reg::{self, TABLE_LEN};
use crate::{CENTER_TICKS, decode_sign_magnitude, encode_sign_magnitude};

/// One simulated servo: a memory table and a crude motion model.
#[derive(Debug, Clone)]
pub struct SimServo {
    mem: [u8; TABLE_LEN],
    held: Option<(u8, [u8; 8], usize)>,
    /// Set to stop the servo answering (a pulled cable).
    pub silent: bool,
}

impl SimServo {
    /// A servo as it leaves the factory, but on `id`: centred, torque off, 1 Mbps, EEPROM locked.
    #[must_use]
    pub fn new(id: u8) -> Self {
        let mut mem = [0u8; TABLE_LEN];
        mem[0] = 3;
        mem[1] = 10;
        mem[usize::from(reg::MODEL.addr)..usize::from(reg::MODEL.addr) + 2]
            .copy_from_slice(&777u16.to_le_bytes());
        let mut s = Self {
            mem,
            held: None,
            silent: false,
        };
        s.set8(reg::ID.addr, id);
        s.set8(reg::RETURN_DELAY.addr, 250);
        s.set8(reg::RESPONSE_LEVEL.addr, 1);
        s.set16(reg::MAX_ANGLE.addr, 4095);
        s.set8(reg::MAX_TEMPERATURE.addr, 70);
        s.set16(reg::MAX_TORQUE.addr, 1000);
        s.set16(reg::TORQUE_LIMIT.addr, 1000);
        s.set8(reg::LOCK.addr, 1);
        s.set16(reg::GOAL_POSITION.addr, CENTER_TICKS as u16);
        s.set16(reg::PRESENT_POSITION.addr, CENTER_TICKS as u16);
        s.set8(reg::PRESENT_VOLTAGE.addr, 120);
        s.set8(reg::PRESENT_TEMPERATURE.addr, 30);
        s
    }

    fn set8(&mut self, addr: u8, v: u8) {
        self.mem[usize::from(addr)] = v;
    }
    fn set16(&mut self, addr: u8, v: u16) {
        self.mem[usize::from(addr)..usize::from(addr) + 2].copy_from_slice(&v.to_le_bytes());
    }
    /// Read one byte of the table.
    #[must_use]
    pub fn get8(&self, addr: u8) -> u8 {
        self.mem.get(usize::from(addr)).copied().unwrap_or(0)
    }
    /// Read two bytes of the table, low byte first.
    #[must_use]
    pub fn get16(&self, addr: u8) -> u16 {
        u16::from_le_bytes([self.get8(addr), self.get8(addr.wrapping_add(1))])
    }
    /// The servo's bus address.
    #[must_use]
    pub fn id(&self) -> u8 {
        self.get8(reg::ID.addr)
    }
    /// Whether the output stage is on.
    #[must_use]
    pub fn torque_on(&self) -> bool {
        self.get8(reg::TORQUE_ENABLE.addr) == 1
    }
    /// Goal position in ticks.
    #[must_use]
    pub fn goal_ticks(&self) -> i16 {
        decode_sign_magnitude(self.get16(reg::GOAL_POSITION.addr), 15)
    }
    /// Present position in ticks.
    #[must_use]
    pub fn position_ticks(&self) -> i16 {
        decode_sign_magnitude(self.get16(reg::PRESENT_POSITION.addr), 15)
    }

    /// Overwrite what the servo will report: used by the SITL bridge and by fault tests.
    pub fn set_feedback(&mut self, position_ticks: i16, speed_ticks_s: i16, load_permille: i16) {
        self.set16(
            reg::PRESENT_POSITION.addr,
            encode_sign_magnitude(position_ticks, 15),
        );
        self.set16(reg::PRESENT_SPEED.addr, encode_sign_magnitude(speed_ticks_s, 15));
        self.set16(reg::PRESENT_LOAD.addr, encode_sign_magnitude(load_permille, 10));
    }
    /// Overwrite the reported supply voltage (0.1 V) and temperature (degrees Celsius).
    pub fn set_supply(&mut self, voltage_dv: u8, temperature_c: u8) {
        self.set8(reg::PRESENT_VOLTAGE.addr, voltage_dv);
        self.set8(reg::PRESENT_TEMPERATURE.addr, temperature_c);
    }
    /// Overwrite the reported current (raw units) and fault byte.
    pub fn set_current_and_status(&mut self, current_raw: i16, status: u8) {
        self.set16(reg::PRESENT_CURRENT.addr, encode_sign_magnitude(current_raw, 15));
        self.set8(reg::STATUS.addr, status);
    }

    /// Move towards the goal for `dt_ms` at up to `max_ticks_s`, if torque is on.
    pub fn step(&mut self, dt_ms: u32, max_ticks_s: u32) {
        if !self.torque_on() {
            self.set8(reg::MOVING.addr, 0);
            return;
        }
        let (pos, goal) = (i32::from(self.position_ticks()), i32::from(self.goal_ticks()));
        let step = (max_ticks_s * dt_ms / 1000).max(1) as i32;
        let next = pos + (goal - pos).clamp(-step, step);
        self.set16(reg::PRESENT_POSITION.addr, encode_sign_magnitude(next as i16, 15));
        self.set8(reg::MOVING.addr, u8::from(next != goal));
    }

    fn store(&mut self, addr: u8, data: &[u8]) {
        for (k, b) in data.iter().enumerate() {
            let a = usize::from(addr) + k;
            let eeprom = a < usize::from(reg::RAM_START);
            let read_only = a >= usize::from(reg::PRESENT_POSITION.addr) || a < usize::from(reg::ID.addr);
            if a >= TABLE_LEN || read_only || (eeprom && self.get8(reg::LOCK.addr) != 0) {
                continue;
            }
            self.mem[a] = *b;
        }
        // Writing 128 to the torque switch stores the present position as the centre.
        if self.get8(reg::TORQUE_ENABLE.addr) == 128 {
            self.set16(reg::PRESENT_POSITION.addr, CENTER_TICKS as u16);
            self.set8(reg::TORQUE_ENABLE.addr, 0);
        }
    }

    fn reply(&self, params: &[u8], out: &mut [u8]) -> usize {
        let n = params.len() + 6;
        if self.silent || out.len() < n {
            return 0;
        }
        out[..5].copy_from_slice(&[
            0xFF,
            0xFF,
            self.id(),
            params.len() as u8 + 2,
            self.get8(reg::STATUS.addr),
        ]);
        out[5..5 + params.len()].copy_from_slice(params);
        out[n - 1] = checksum(&out[2..n - 1]);
        n
    }

    /// Handle one instruction addressed to this servo (or broadcast). Writes the status packet,
    /// if any, into `out` and returns its length.
    fn handle(&mut self, broadcast: bool, instr: u8, params: &[u8], out: &mut [u8]) -> usize {
        let answers = !broadcast && self.get8(reg::RESPONSE_LEVEL.addr) != 0;
        match instr {
            x if x == Instruction::Ping as u8 => self.reply(&[], out),
            x if x == Instruction::Read as u8 => {
                let (Some(addr), Some(len)) = (params.first().copied(), params.get(1).copied()) else {
                    return 0;
                };
                let (a, l) = (usize::from(addr), usize::from(len));
                if broadcast || a + l > TABLE_LEN {
                    return 0;
                }
                let mut data = [0u8; TABLE_LEN];
                data[..l].copy_from_slice(&self.mem[a..a + l]);
                self.reply(&data[..l], out)
            }
            x if x == Instruction::Write as u8 => {
                if let Some((addr, data)) = params.split_first() {
                    self.store(*addr, data);
                }
                if answers { self.reply(&[], out) } else { 0 }
            }
            x if x == Instruction::RegWrite as u8 => {
                if let Some((addr, data)) = params.split_first() {
                    let mut buf = [0u8; 8];
                    let n = data.len().min(8);
                    buf[..n].copy_from_slice(&data[..n]);
                    self.held = Some((*addr, buf, n));
                }
                if answers { self.reply(&[], out) } else { 0 }
            }
            x if x == Instruction::Action as u8 => {
                if let Some((addr, buf, n)) = self.held.take() {
                    self.store(addr, &buf[..n]);
                }
                if answers { self.reply(&[], out) } else { 0 }
            }
            _ => 0,
        }
    }
}

/// `N` simulated servos on one wire.
#[derive(Debug, Clone)]
pub struct SimBus<const N: usize> {
    /// The servos, in no particular order.
    pub servos: [SimServo; N],
}

impl<const N: usize> SimBus<N> {
    /// A bus with the given ids.
    #[must_use]
    pub fn new(ids: [u8; N]) -> Self {
        Self {
            servos: ids.map(SimServo::new),
        }
    }

    /// The servo that answers on `id`, if exactly one does.
    pub fn servo_mut(&mut self, id: u8) -> Option<&mut SimServo> {
        let mut found = self.servos.iter_mut().filter(|s| s.id() == id);
        let first = found.next();
        if found.next().is_some() { None } else { first }
    }

    /// Advance every servo's motion model.
    pub fn step(&mut self, dt_ms: u32, max_ticks_s: u32) {
        for s in &mut self.servos {
            s.step(dt_ms, max_ticks_s);
        }
    }

    /// Put one instruction packet on the wire and collect everything the servos answer, in the
    /// order they would answer. Two servos on the same id talk over each other: the reply is
    /// garbage (here: both packets XORed), exactly why ids are set before assembly.
    pub fn transact(&mut self, tx: &[u8], rx: &mut [u8]) -> usize {
        let Some(len) = tx.get(3).map(|l| usize::from(*l)) else {
            return 0;
        };
        if tx.len() < len + 4 || tx[0] != 0xFF || tx[1] != 0xFF || len < 2 {
            return 0;
        }
        if checksum(&tx[2..len + 3]) != tx[len + 3] {
            return 0;
        }
        let (id, instr, params) = (tx[2], tx[4], &tx[5..len + 3]);
        let mut at = 0;
        if instr == Instruction::SyncWrite as u8 && id == BROADCAST_ID {
            let (Some(addr), Some(width)) = (params.first().copied(), params.get(1).copied()) else {
                return 0;
            };
            for item in params[2..].chunks_exact(usize::from(width) + 1) {
                for s in self.servos.iter_mut().filter(|s| s.id() == item[0]) {
                    s.store(addr, &item[1..]);
                }
            }
        } else if instr == Instruction::SyncRead as u8 && id == BROADCAST_ID {
            let (Some(addr), Some(width)) = (params.first().copied(), params.get(1).copied()) else {
                return 0;
            };
            for want in &params[2..] {
                at += self.answer(
                    *want,
                    false,
                    Instruction::Read as u8,
                    &[addr, width],
                    &mut rx[at..],
                );
            }
        } else {
            at += self.answer(id, id == BROADCAST_ID, instr, params, rx);
        }
        at
    }

    fn answer(&mut self, id: u8, broadcast: bool, instr: u8, params: &[u8], rx: &mut [u8]) -> usize {
        let mut longest = 0;
        let mut scratch = [0u8; TABLE_LEN + 6];
        let mut first = true;
        for s in self.servos.iter_mut().filter(|s| broadcast || s.id() == id) {
            let n = s.handle(broadcast, instr, params, &mut scratch).min(rx.len());
            for k in 0..n {
                rx[k] = if first || k >= longest {
                    scratch[k]
                } else {
                    rx[k] ^ scratch[k] ^ 0x55
                };
            }
            if n > 0 {
                first = false;
            }
            longest = longest.max(n);
        }
        longest
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Feedback, packet, parse_status};

    #[test]
    fn ping_read_write() {
        let mut bus = SimBus::new([1, 2]);
        let (mut tx, mut rx) = ([0u8; 32], [0u8; 64]);
        let n = packet::ping(2, &mut tx).unwrap();
        let m = bus.transact(&tx[..n], &mut rx);
        assert_eq!(&rx[..m], &[0xFF, 0xFF, 0x02, 0x02, 0x00, 0xFB]);
        let n = packet::write_u16(1, reg::GOAL_POSITION, 3000, &mut tx).unwrap();
        assert_eq!(bus.transact(&tx[..n], &mut rx), 6);
        let n = packet::read_reg(1, reg::GOAL_POSITION, &mut tx).unwrap();
        let m = bus.transact(&tx[..n], &mut rx);
        let (s, _) = parse_status(&rx[..m]).unwrap();
        assert_eq!(s.params, &3000u16.to_le_bytes());
        assert_eq!(
            bus.transact(&[0xFF, 0xFF, 1, 2, 1, 0], &mut rx),
            0,
            "bad checksum is ignored"
        );
    }

    #[test]
    fn eeprom_needs_unlocking_and_the_id_moves() {
        let mut bus = SimBus::new([1]);
        let (mut tx, mut rx) = ([0u8; 32], [0u8; 64]);
        let n = packet::write_u8(1, reg::ID, 7, &mut tx).unwrap();
        bus.transact(&tx[..n], &mut rx);
        assert_eq!(bus.servos[0].id(), 1, "locked: the write is lost");
        let n = packet::write_u8(1, reg::LOCK, 0, &mut tx).unwrap();
        bus.transact(&tx[..n], &mut rx);
        let n = packet::write_u8(1, reg::ID, 7, &mut tx).unwrap();
        bus.transact(&tx[..n], &mut rx);
        assert_eq!(bus.servos[0].id(), 7);
        let n = packet::ping(1, &mut tx).unwrap();
        assert_eq!(bus.transact(&tx[..n], &mut rx), 0);
    }

    #[test]
    fn sync_write_then_sync_read_all() {
        let mut bus = SimBus::new([1, 2, 3]);
        let (mut tx, mut rx) = ([0u8; 64], [0u8; 128]);
        let n = packet::sync_write_positions(&[1, 2, 3], &[1000, 2048, 3000], &mut tx).unwrap();
        assert_eq!(bus.transact(&tx[..n], &mut rx), 0, "nobody answers a sync write");
        for id in 1..=3 {
            let n = packet::write_u8(id, reg::TORQUE_ENABLE, 1, &mut tx).unwrap();
            bus.transact(&tx[..n], &mut rx);
        }
        bus.step(10_000, 3000);
        let n = packet::sync_read(Feedback::ADDR, Feedback::LEN, &[1, 2, 3], &mut tx).unwrap();
        let m = bus.transact(&tx[..n], &mut rx);
        assert_eq!(m, 3 * (6 + 15));
        let mut at = 0;
        for (id, want) in [(1u8, 1000i16), (2, 2048), (3, 3000)] {
            let (s, used) = parse_status(&rx[at..m]).unwrap();
            at += used;
            assert_eq!(s.id, id);
            assert_eq!(Feedback::decode(s.params).unwrap().position_ticks, want);
        }
    }

    #[test]
    fn two_servos_on_one_id_corrupt_the_reply() {
        let mut bus = SimBus::new([1, 1]);
        let (mut tx, mut rx) = ([0u8; 32], [0u8; 64]);
        let n = packet::ping(1, &mut tx).unwrap();
        let m = bus.transact(&tx[..n], &mut rx);
        assert!(parse_status(&rx[..m]).is_err());
        assert!(bus.servo_mut(1).is_none());
    }

    #[test]
    fn torque_off_does_not_move_and_centering_works() {
        let mut bus = SimBus::new([1]);
        let (mut tx, mut rx) = ([0u8; 32], [0u8; 64]);
        bus.servos[0].set_feedback(1500, 0, 0);
        let n = packet::write_u16(1, reg::GOAL_POSITION, 3000, &mut tx).unwrap();
        bus.transact(&tx[..n], &mut rx);
        bus.step(1000, 3000);
        assert_eq!(bus.servos[0].position_ticks(), 1500);
        let n = packet::write_u8(1, reg::TORQUE_ENABLE, 128, &mut tx).unwrap();
        bus.transact(&tx[..n], &mut rx);
        assert_eq!(bus.servos[0].position_ticks(), 2048);
        assert!(!bus.servos[0].torque_on());
    }
}
