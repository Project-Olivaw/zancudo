//! The operator's console: text lines from the USB serial port, parsed and handed to the
//! control task. Parsing is `zancudo_core::command`.

use embassy_sync::blocking_mutex::raw::CriticalSectionRawMutex;
use embassy_sync::channel::Channel;
use esp_hal::Async;
use esp_hal::uart::UartRx;
use esp_println::println;
use heapless::String;
use zancudo_core::command::{Command, HELP, parse};

/// Parsed commands waiting for the control task. Small on purpose: the control task drains it
/// every cycle, and a full queue means something is wrong upstream.
pub static COMMANDS: Channel<CriticalSectionRawMutex, Command, 8> = Channel::new();

/// Read lines forever.
#[embassy_executor::task]
pub async fn run(mut rx: UartRx<'static, Async>) {
    let mut line: String<64> = String::new();
    let mut buf = [0u8; 32];
    let mut last_was_cr = false;
    loop {
        let Ok(n) = rx.read_async(&mut buf).await else {
            continue;
        };
        for &b in &buf[..n] {
            match b {
                // CR LF is one line end, not a line and an empty line (an empty line means stop).
                b'\n' if last_was_cr => {}
                b'\r' | b'\n' => {
                    handle(&line).await;
                    line.clear();
                }
                // A line too long to be a command is dropped whole, except that it still stops.
                _ if line.push(b as char).is_err() => line.clear(),
                _ => {}
            }
            last_was_cr = b == b'\r';
        }
    }
}

async fn handle(line: &str) {
    match parse(line) {
        Ok(Command::Help) => println!("{HELP}"),
        // Stop must get through even if the queue is full: make room for it.
        Ok(Command::Stop) => {
            while COMMANDS.try_send(Command::Stop).is_err() {
                let _ = COMMANDS.try_receive();
            }
        }
        Ok(cmd) => COMMANDS.send(cmd).await,
        Err(e) => println!("error: {e:?} (try `help`)"),
    }
}
