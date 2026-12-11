//! The little the firmware asks of the IMU (MPU-6500): how far the body is from level.
//!
//! Register addresses are the MPU-6500's (InvenSense register map, also in the vault's notes for
//! the GY-6500 board). The board is assumed flat on the deck, chip up: any axis may point
//! forward, because only the angle between "up" and the measured gravity is used.

use libm::{acosf, sqrtf};

/// Identity register; an MPU-6500 answers `zancudo_params::IMU_WHO_AM_I`.
pub const REG_WHO_AM_I: u8 = 0x75;
/// Power management 1: write [`WAKE`] to leave sleep and use the gyro's clock.
pub const REG_PWR_MGMT_1: u8 = 0x6B;
/// Value for [`REG_PWR_MGMT_1`].
pub const WAKE: u8 = 0x01;
/// Accelerometer full scale: bits 4:3.
pub const REG_ACCEL_CONFIG: u8 = 0x1C;
/// First of six bytes: X, Y, Z acceleration, big-endian.
pub const REG_ACCEL_XOUT_H: u8 = 0x3B;

/// The value of [`REG_ACCEL_CONFIG`] for a full scale of 2, 4, 8 or 16 g.
#[must_use]
pub const fn accel_config(range_g: u8) -> u8 {
    match range_g {
        2 => 0x00,
        4 => 0x08,
        16 => 0x18,
        _ => 0x10,
    }
}

/// The three accelerations out of the six bytes at [`REG_ACCEL_XOUT_H`], raw counts.
#[must_use]
pub const fn accel_raw(b: [u8; 6]) -> [i16; 3] {
    [
        i16::from_be_bytes([b[0], b[1]]),
        i16::from_be_bytes([b[2], b[3]]),
        i16::from_be_bytes([b[4], b[5]]),
    ]
}

/// Angle between the body's z axis and up, in tenths of a degree, from one accelerometer
/// reading. `None` when the reading is too small to be gravity (free fall, a dead sensor).
///
/// While walking the reading also carries the body's own accelerations; the limit this feeds is
/// 60 degrees, far outside what a walk produces.
#[must_use]
pub fn tilt_ddeg(raw: [i16; 3]) -> Option<i16> {
    let [x, y, z] = raw.map(f32::from);
    let norm = sqrtf(x * x + y * y + z * z);
    if norm < 500.0 {
        return None;
    }
    let deg = acosf((z / norm).clamp(-1.0, 1.0)) * 180.0 / core::f32::consts::PI;
    Some(libm::roundf(deg * 10.0) as i16)
}

/// A slow average of tilt readings, so one bump does not trip the limit.
#[derive(Debug, Clone, Copy, Default)]
pub struct TiltFilter {
    value: Option<f32>,
}

impl TiltFilter {
    /// Feed one reading (or its absence) and get the filtered tilt.
    pub fn update(&mut self, reading: Option<i16>) -> Option<i16> {
        match (reading, self.value) {
            (Some(r), Some(v)) => self.value = Some(v + 0.2 * (f32::from(r) - v)),
            (Some(r), None) => self.value = Some(f32::from(r)),
            (None, _) => {}
        }
        self.value.map(|v| libm::roundf(v) as i16)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn level_is_zero_and_on_its_side_is_ninety() {
        assert_eq!(tilt_ddeg([0, 0, 4096]), Some(0));
        assert_eq!(tilt_ddeg([4096, 0, 0]), Some(900));
        assert_eq!(tilt_ddeg([0, 0, -4096]), Some(1800));
        // 30 degrees of pitch: x = g sin 30, z = g cos 30.
        assert_eq!(tilt_ddeg([2048, 0, 3547]), Some(300));
        assert_eq!(tilt_ddeg([3, -2, 10]), None);
    }

    #[test]
    fn bytes_are_big_endian() {
        assert_eq!(accel_raw([0x10, 0x00, 0xFF, 0xFF, 0x00, 0x01]), [4096, -1, 1]);
        assert_eq!(accel_config(8), 0x10);
    }

    #[test]
    fn the_filter_ignores_one_bump() {
        let mut f = TiltFilter::default();
        assert_eq!(f.update(None), None);
        assert_eq!(f.update(Some(20)), Some(20));
        let bumped = f.update(Some(900)).unwrap();
        assert!(bumped < 300, "{bumped}");
        for _ in 0..40 {
            f.update(Some(900));
        }
        assert!(f.update(Some(900)).unwrap() > 890);
    }
}
