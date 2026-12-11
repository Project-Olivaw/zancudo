//! # zancudo-fw: Zancudo's firmware (ESP32 DevKit V1)
//!
//! A thin shell around [`zancudo_core::Robot`]: `main` brings up the board, releases the servos,
//! and spawns two tasks. Every decision (safety, gait, kinematics, the packets) lives in the
//! host-tested crates; this crate only moves bytes and keeps time.
//!
//! * `control`: every 20 ms, read the twelve servos, run the robot, write the goals.
//! * `console`: read operator lines from the USB serial port.
//!
//! Three things keep a stuck program from leaving the servos powered: boot always sends "torque
//! off" before anything else, a panic resets the chip, and a watchdog resets it if the control
//! loop stops.

#![no_std]
#![no_main]

mod console;
mod control;
mod imu;

use embassy_executor::Spawner;
use embassy_time::{Duration, Timer};
use esp_hal::clock::CpuClock;
use esp_hal::timer::timg::TimerGroup;
use esp_println::println;
use zancudo_board::{BOARD_NAME, Board};

esp_bootloader_esp_idf::esp_app_desc!();

#[panic_handler]
fn panic(info: &core::panic::PanicInfo<'_>) -> ! {
    // The servos hold their last goal with torque on: do not sit here. Reset; boot releases them.
    println!("# PANIC: {info}");
    zancudo_board::reboot()
}

#[esp_rtos::main]
async fn main(spawner: Spawner) -> ! {
    let peripherals = esp_hal::init(esp_hal::Config::default().with_cpu_clock(CpuClock::max()));
    println!(
        "# zancudo {} on {BOARD_NAME}, reset: {:?}",
        env!("CARGO_PKG_VERSION"),
        esp_hal::system::reset_reason()
    );
    let board = match Board::init(peripherals) {
        Ok(b) => b,
        Err(e) => {
            println!("# board init failed: {e:?}");
            loop {
                Timer::after(Duration::from_secs(1)).await;
            }
        }
    };
    let timg0 = TimerGroup::new(board.timg0);
    esp_rtos::start(timg0.timer0, board.sw_int0);
    let wdt = TimerGroup::new(board.timg1).wdt;

    let imu = imu::Imu::probe(board.i2c).await;
    if imu.is_none() {
        println!("# imu: not found on SDA 21 / SCL 22; the tilt check is off (docs/04-wiring-and-power.md)");
    }
    match console::run(board.console_rx) {
        Ok(token) => spawner.spawn(token),
        Err(e) => println!("# console task did not start: {e:?}"),
    }
    println!("# ready: torque is off. `help` lists the commands, `arm` stands it up, Enter stops it.");
    control::run(board.bus, imu, board.led, wdt).await
}
