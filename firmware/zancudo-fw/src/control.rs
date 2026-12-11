//! The control task: one bus cycle and one `Robot::tick` every control period.

use embassy_time::{Duration, Instant, Ticker, Timer, with_deadline};
use esp_hal::Async;
use esp_hal::gpio::Output;
use esp_hal::peripherals::TIMG1;
use esp_hal::timer::timg::{MwdtStage, Wdt};
use esp_hal::uart::Uart;
use esp_println::println;
use zancudo_core::command::Command;
use zancudo_core::frames::{self, Collector, TX_MAX};
use zancudo_core::imu::TiltFilter;
use zancudo_core::params::{CONTROL_PERIOD_MS, SERVO_IDS};
use zancudo_core::stats::BusStats;
use zancudo_core::{Fault, Reply, Robot, SERVOS, State};

use crate::console::COMMANDS;
use crate::imu::Imu;

/// How long the feedback read may take before the cycle goes on without the missing servos.
const READ_BUDGET: Duration = Duration::from_millis(12);
/// The control loop must come round at least this often or the chip resets.
const WATCHDOG_MS: u64 = 500;

async fn send(bus: &mut Uart<'static, Async>, mut bytes: &[u8]) {
    while !bytes.is_empty() {
        match bus.write_async(bytes).await {
            Ok(n) => bytes = &bytes[n..],
            Err(_) => return,
        }
    }
    let _ = bus.flush_async().await;
}

fn report(robot: &Robot, tilt: Option<i16>) {
    let (mut v_min, mut t_max, mut load_max, mut answered) = (u8::MAX, 0u8, 0i16, 0);
    for f in robot.feedback().iter().flatten() {
        v_min = v_min.min(f.voltage_dv);
        t_max = t_max.max(f.temperature_c);
        load_max = load_max.max(f.load_permille.abs());
        answered += 1;
    }
    println!(
        "state {:?} mode {:?} gait {:?} height {:.0} mm servos {answered}/{SERVOS} supply {}.{} V hottest {t_max} C load {load_max} tilt {tilt:?}",
        robot.state(),
        robot.mode(),
        robot.gait().kind(),
        robot.gait().height_mm(),
        v_min / 10,
        v_min % 10
    );
}

/// Apply every command the console has queued.
fn commands(robot: &mut Robot, stats: &mut BusStats, now_ms: u32, tilt: Option<i16>) {
    while let Ok(cmd) = COMMANDS.try_receive() {
        match robot.apply(now_ms, cmd) {
            Reply::Ok => println!("ok"),
            Reply::Refused(why) => println!("refused: {why:?}"),
            Reply::Report if cmd == Command::Bus => {
                let s = stats.take();
                println!(
                    "bus: {} cycles, feedback read {} / {} / {} us (min / mean / max), {} short, {} corrupt, {} overruns",
                    s.cycles(),
                    s.min_us,
                    s.mean_us(),
                    s.max_us,
                    s.short_cycles,
                    s.corrupt,
                    s.overruns
                );
            }
            Reply::Report => report(robot, tilt),
        }
    }
}

/// Say what the safety machine just did.
fn announce(state: State) {
    match state {
        State::Faulted(f) => {
            let who = match f {
                Fault::Overload { servo }
                | Fault::Overheat { servo }
                | Fault::Lost { servo }
                | Fault::ServoStatus { servo, .. } => SERVO_IDS[usize::from(servo)],
                _ => 0,
            };
            println!("FAULT {f:?} (servo id {who}): torque is off. Fix the cause, then `clear` and `arm`.");
        }
        s => println!("state {s:?}"),
    }
}

/// Run forever.
pub async fn run(
    mut bus: Uart<'static, Async>,
    mut imu: Option<Imu>,
    mut led: Output<'static>,
    mut wdt: Wdt<TIMG1<'static>>,
) -> ! {
    let mut tx = [0u8; TX_MAX];
    let mut rx = [0u8; 64];
    // First words on the bus, before anything can go wrong: every servo, torque off. Three times,
    // because a servo that is still booting misses the first.
    for _ in 0..3 {
        if let Ok(n) = frames::torque_off(&mut tx) {
            send(&mut bus, &tx[..n]).await;
        }
        Timer::after(Duration::from_millis(20)).await;
    }
    wdt.set_timeout(
        MwdtStage::Stage0,
        esp_hal::time::Duration::from_millis(WATCHDOG_MS),
    );
    wdt.enable();

    let mut robot = Robot::new();
    let mut collector = Collector::new();
    let mut stats = BusStats::new();
    let mut filter = TiltFilter::default();
    let mut last_state = robot.state();
    let mut ticker = Ticker::every(Duration::from_millis(u64::from(CONTROL_PERIOD_MS)));
    let mut cycle: u32 = 0;
    loop {
        ticker.next().await;
        wdt.feed();
        let start = Instant::now();
        let now_ms = start.as_millis() as u32;
        let reading = match imu.as_mut() {
            Some(dev) => dev.tilt_ddeg().await,
            None => None,
        };
        let tilt = filter.update(reading);

        commands(&mut robot, &mut stats, now_ms, tilt);

        // 1. Ask all twelve servos for their feedback and collect the answers.
        if let Ok(n) = frames::read_request(&mut tx) {
            send(&mut bus, &tx[..n]).await;
        }
        let asked = Instant::now();
        let deadline = asked + READ_BUDGET;
        while collector.count() < SERVOS {
            match with_deadline(deadline, bus.read_async(&mut rx)).await {
                Ok(Ok(n)) => collector.push(&rx[..n]),
                _ => break,
            }
        }
        let read_us = asked.elapsed().as_micros() as u32;
        let (answered, corrupt) = (collector.count(), collector.corrupt());
        let feedback = collector.take();

        // 2. Decide.
        let out = robot.tick(now_ms, &feedback, tilt);

        // 3. Write.
        if out.arming {
            if let Ok(lens) = frames::arm(&out.goal_ticks, &mut tx) {
                let mut at = 0;
                for n in lens {
                    send(&mut bus, &tx[at..at + n]).await;
                    at += n;
                }
            }
        } else if out.torque {
            if let Ok(n) = frames::write_goals(&out.goal_ticks, &mut tx) {
                send(&mut bus, &tx[..n]).await;
            }
        } else if cycle.is_multiple_of(5) {
            // Limp: keep saying so, in case a servo was plugged in late or reset on its own.
            if let Ok(n) = frames::torque_off(&mut tx) {
                send(&mut bus, &tx[..n]).await;
            }
        }
        stats.record(
            read_us,
            answered,
            SERVOS,
            corrupt,
            start.elapsed().as_micros() as u32,
            CONTROL_PERIOD_MS * 1000,
        );

        // LED: on with torque, fast blink on a fault, slow blink when limp.
        let on = match robot.state() {
            State::Armed | State::Sitting { .. } => true,
            State::Faulted(_) => cycle % 10 < 5,
            State::Off => cycle % 100 < 5,
        };
        led.set_level(on.into());
        if robot.state() != last_state {
            last_state = robot.state();
            announce(last_state);
        }
        cycle = cycle.wrapping_add(1);
    }
}
