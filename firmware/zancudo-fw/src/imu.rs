//! The MPU-6500 over I2C: probe it, set the range, read the accelerometer. The numbers and the
//! maths are in `zancudo_core::imu`.

use esp_hal::Async;
use esp_hal::i2c::master::I2c;
use zancudo_core::imu::{
    REG_ACCEL_CONFIG, REG_ACCEL_XOUT_H, REG_PWR_MGMT_1, REG_WHO_AM_I, WAKE, accel_config, accel_raw,
    tilt_ddeg,
};
use zancudo_core::params::{IMU_ACCEL_RANGE_G, IMU_ADDR, IMU_WHO_AM_I};

/// A configured IMU.
pub struct Imu {
    i2c: I2c<'static, Async>,
}

impl Imu {
    /// Find and configure the IMU. `None` if it does not answer with the expected identity.
    pub async fn probe(mut i2c: I2c<'static, Async>) -> Option<Self> {
        let mut who = [0u8; 1];
        i2c.write_read_async(IMU_ADDR, &[REG_WHO_AM_I], &mut who)
            .await
            .ok()?;
        if who[0] != IMU_WHO_AM_I {
            esp_println::println!("# imu: identity {:#04x}, expected {IMU_WHO_AM_I:#04x}", who[0]);
            return None;
        }
        i2c.write_async(IMU_ADDR, &[REG_PWR_MGMT_1, WAKE]).await.ok()?;
        i2c.write_async(IMU_ADDR, &[REG_ACCEL_CONFIG, accel_config(IMU_ACCEL_RANGE_G)])
            .await
            .ok()?;
        Some(Self { i2c })
    }

    /// Tilt from level in tenths of a degree, or `None` if the read failed.
    pub async fn tilt_ddeg(&mut self) -> Option<i16> {
        let mut b = [0u8; 6];
        self.i2c
            .write_read_async(IMU_ADDR, &[REG_ACCEL_XOUT_H], &mut b)
            .await
            .ok()?;
        tilt_ddeg(accel_raw(b))
    }
}
