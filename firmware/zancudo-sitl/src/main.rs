//! Software in the loop. The simulator writes one JSON line per control cycle with what the
//! servos would report; this program runs the firmware's control loop on it and answers with one
//! JSON line of goal positions. Between the two sits a simulated bus, so the bytes are the ones
//! the ESP32 would send and parse.
//!
//! ```text
//! in:  {"t_ms": 1234, "pos": [12 ticks], "speed": [12], "load": [12 per mille],
//!       "voltage_dv": 118, "temp_c": 30, "tilt_ddeg": 0, "cmd": "v 100 0 0", "silent": [9]}
//! out: {"torque": true, "goal": [12 ticks], "state": "armed", "mode": "active", "fault": null,
//!       "phase": 0.25, "height_mm": 100.0, "clamped": false, "reply": "ok", "tx_bytes": 64}
//! ```
//!
//! `cmd`, `tilt_ddeg` and `silent` are optional. Run by `sim/src/zancudo_sim/sitl.py`.

use std::io::{BufRead, Write};

use serde_json::{Value, json};
use zancudo_core::command::parse;
use zancudo_core::frames::{self, Collector, RX_MAX, TX_MAX};
use zancudo_core::params::SERVO_IDS;
use zancudo_core::{Fault, Mode, Reply, Robot, SERVOS, State};
use zancudo_sts::sim::SimBus;

fn fault_name(f: Fault) -> String {
    match f {
        Fault::Overload { servo } => format!("overload servo {}", SERVO_IDS[usize::from(servo)]),
        Fault::Overheat { servo } => format!("overheat servo {}", SERVO_IDS[usize::from(servo)]),
        Fault::ServoStatus { servo, bits } => {
            format!("status {bits:#04x} servo {}", SERVO_IDS[usize::from(servo)])
        }
        Fault::Lost { servo } => format!("lost servo {}", SERVO_IDS[usize::from(servo)]),
        Fault::BatteryLow => "battery low".into(),
        Fault::BrownOut => "brown-out".into(),
        Fault::OverVoltage => "over-voltage".into(),
        Fault::Tilt => "tilt".into(),
        Fault::LinkLost => "link lost".into(),
    }
}

fn int(v: &Value, key: &str, i: usize) -> i16 {
    v[key][i]
        .as_i64()
        .and_then(|n| i16::try_from(n).ok())
        .unwrap_or(0)
}

struct Sitl {
    bus: SimBus<12>,
    robot: Robot,
    collector: Collector,
}

impl Sitl {
    fn cycle(&mut self, v: &Value) -> Value {
        let now = v["t_ms"].as_u64().unwrap_or(0) as u32;
        let voltage = v["voltage_dv"].as_u64().unwrap_or(120).min(255) as u8;
        let temp = v["temp_c"].as_u64().unwrap_or(25).min(255) as u8;
        for (i, id) in SERVO_IDS.iter().enumerate() {
            let Some(s) = self.bus.servo_mut(*id) else {
                continue;
            };
            s.set_feedback(int(v, "pos", i), int(v, "speed", i), int(v, "load", i));
            s.set_supply(voltage, temp);
            s.silent = v["silent"]
                .as_array()
                .is_some_and(|a| a.iter().any(|x| x.as_u64() == Some(u64::from(*id))));
        }
        let mut reply = String::new();
        if let Some(line) = v["cmd"].as_str() {
            reply = match parse(line) {
                Ok(cmd) => match self.robot.apply(now, cmd) {
                    Reply::Ok => "ok".into(),
                    Reply::Refused(why) => format!("refused: {why:?}"),
                    Reply::Report => "report".into(),
                },
                Err(e) => format!("error: {e:?}"),
            };
        }
        // The same three steps as the firmware's bus task: ask, decide, write.
        let (mut tx, mut rx) = ([0u8; TX_MAX], [0u8; RX_MAX + 32]);
        let mut tx_bytes = 0;
        if let Ok(n) = frames::read_request(&mut tx) {
            let got = self.bus.transact(&tx[..n], &mut rx);
            self.collector.push(&rx[..got]);
            tx_bytes += n;
        }
        let feedback = self.collector.take();
        let tilt = v["tilt_ddeg"].as_i64().and_then(|t| i16::try_from(t).ok());
        let out = self.robot.tick(now, &feedback, tilt);
        if out.arming {
            if let Ok(lens) = frames::arm(&out.goal_ticks, &mut tx) {
                let mut at = 0;
                for n in lens {
                    self.bus.transact(&tx[at..at + n], &mut rx);
                    at += n;
                }
                tx_bytes += at;
            }
        } else if let Ok(n) = if out.torque {
            frames::write_goals(&out.goal_ticks, &mut tx)
        } else {
            frames::torque_off(&mut tx)
        } {
            self.bus.transact(&tx[..n], &mut rx);
            tx_bytes += n;
        }
        // What the servos ended up with is the answer: it went through the packets both ways.
        let mut goal = [0i16; SERVOS];
        let mut torque = true;
        for (i, id) in SERVO_IDS.iter().enumerate() {
            if let Some(s) = self.bus.servo_mut(*id) {
                goal[i] = s.goal_ticks();
                torque &= s.torque_on();
            }
        }
        let state = match self.robot.state() {
            State::Off => "off",
            State::Armed => "armed",
            State::Sitting { .. } => "sitting",
            State::Faulted(_) => "fault",
        };
        let mode = match self.robot.mode() {
            Mode::Limp => "limp",
            Mode::Gathering => "gathering",
            Mode::Active => "active",
        };
        json!({
            "torque": torque,
            "goal": goal,
            "state": state,
            "mode": mode,
            "fault": self.robot.fault().map(fault_name),
            "phase": self.robot.gait().phase(),
            "height_mm": self.robot.gait().height_mm(),
            "clamped": self.robot.clamped(),
            "reply": reply,
            "tx_bytes": tx_bytes,
        })
    }
}

fn main() {
    let mut sitl = Sitl {
        bus: SimBus::new(SERVO_IDS),
        robot: Robot::new(),
        collector: Collector::new(),
    };
    let stdin = std::io::stdin();
    let mut stdout = std::io::stdout().lock();
    for line in stdin.lock().lines() {
        let Ok(line) = line else { break };
        if line.trim().is_empty() {
            continue;
        }
        let answer = match serde_json::from_str::<Value>(&line) {
            Ok(v) => sitl.cycle(&v),
            Err(e) => json!({ "error": e.to_string() }),
        };
        if writeln!(stdout, "{answer}")
            .and_then(|()| stdout.flush())
            .is_err()
        {
            break;
        }
    }
}
