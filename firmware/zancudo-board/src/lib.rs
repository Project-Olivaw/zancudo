//! Board support for Zancudo: an ESP32 DevKit V1 (ESP32-WROOM-32: two Xtensa LX6 cores with a
//! single-precision FPU, 520 KB SRAM, 4 MB flash, a CP2102 USB-serial bridge on UART0).
//!
//! It knows the wiring and turns `esp-hal` peripherals into typed parts. No policy lives here.
//!
//! | Function | ESP32 pin | Notes |
//! |---|---|---|
//! | Servo bus TX | GPIO17 | UART2, 1 Mbps, to the adapter's RXD |
//! | Servo bus RX | GPIO16 | UART2, from the adapter's TXD |
//! | IMU SDA / SCL | GPIO21 / GPIO22 | I2C0, 400 kHz |
//! | Status LED | GPIO2 | on-board blue LED |
//! | Console | UART0 (GPIO1 TX, GPIO3 RX) | through the board's USB port, 115200 baud |
//!
//! The pin numbers are also in `hardware/params.toml`; the assertions below keep them equal.

#![no_std]

use esp_hal::Async;
use esp_hal::gpio::{Level, Output, OutputConfig};
use esp_hal::i2c::master::{Config as I2cConfig, I2c, SoftwareTimeout};
use esp_hal::peripherals::{FROM_CPU_INTR0, Peripherals, TIMG0, TIMG1};
use esp_hal::time::{Duration, Rate};
use esp_hal::uart::{Config as UartConfig, Uart, UartRx};
use zancudo_params as p;

/// Human-readable board name.
pub const BOARD_NAME: &str = "ESP32 DevKit V1 (ESP32-WROOM-32)";
/// Console speed: what the ROM and esp-println already use on UART0.
pub const CONSOLE_BAUD: u32 = 115_200;

const _: () = assert!(p::UART_TX_GPIO == 17 && p::UART_RX_GPIO == 16);
const _: () = assert!(p::I2C_SDA_GPIO == 21 && p::I2C_SCL_GPIO == 22);
const _: () = assert!(p::LED_GPIO == 2);

/// Board bring-up failure.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BoardError {
    /// A UART rejected its configuration.
    Uart,
    /// The I2C bus rejected its configuration.
    I2c,
}

/// Everything the firmware tasks need.
pub struct Board {
    /// The servo bus: UART2 at the bus speed.
    pub bus: Uart<'static, Async>,
    /// The receive half of the console (esp-println owns the transmit half).
    pub console_rx: UartRx<'static, Async>,
    /// The IMU's bus.
    pub i2c: I2c<'static, Async>,
    /// The on-board LED, off.
    pub led: Output<'static>,
    /// Timer group 0: the scheduler's time base.
    pub timg0: TIMG0<'static>,
    /// Timer group 1: its watchdog guards the control loop.
    pub timg1: TIMG1<'static>,
    /// Software interrupt 0: the scheduler's context switch.
    pub sw_int0: FROM_CPU_INTR0<'static>,
}

impl Board {
    /// Split the peripherals along Zancudo's wiring. Nothing is sent on the bus here.
    ///
    /// # Errors
    ///
    /// [`BoardError`] if a peripheral rejects its configuration.
    pub fn init(per: Peripherals) -> Result<Self, BoardError> {
        let bus = Uart::new(per.UART2, UartConfig::default().with_baudrate(p::BUS_BAUD))
            .map_err(|_| BoardError::Uart)?
            .with_tx(per.GPIO17)
            .with_rx(per.GPIO16)
            .into_async();
        let console_rx = UartRx::new(per.UART0, UartConfig::default().with_baudrate(CONSOLE_BAUD))
            .map_err(|_| BoardError::Uart)?
            .with_rx(per.GPIO3)
            .into_async();
        let i2c = I2c::new(
            per.I2C0,
            I2cConfig::default()
                .with_frequency(Rate::from_khz(400))
                // A stuck bus must not hang the control loop: the IMU is optional, the servos are not.
                .with_software_timeout(SoftwareTimeout::Transaction(Duration::from_millis(5))),
        )
        .map_err(|_| BoardError::I2c)?
        .with_sda(per.GPIO21)
        .with_scl(per.GPIO22)
        .into_async();
        Ok(Self {
            bus,
            console_rx,
            i2c,
            led: Output::new(per.GPIO2, Level::Low, OutputConfig::default()),
            timg0: per.TIMG0,
            timg1: per.TIMG1,
            sw_int0: per.FROM_CPU_INTR0,
        })
    }
}

/// Software reset. Boot always releases the servos, so this is also how a panic ends.
pub fn reboot() -> ! {
    esp_hal::system::software_reset()
}
