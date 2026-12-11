//! The control loop against the simulated bus: the bytes the ESP32 would send, answered by
//! twelve simulated servos.
#![allow(clippy::unwrap_used, clippy::expect_used, missing_docs)]

use zancudo_core::command::{Command, parse};
use zancudo_core::frames::{self, Collector, RX_MAX, TX_MAX};
use zancudo_core::params as p;
use zancudo_core::{ArmRefused, Fault, GaitKind, Mode, Reply, Robot, SERVOS, State};
use zancudo_kin::JointAngles;
use zancudo_sts::sim::SimBus;

const DT: u32 = p::CONTROL_PERIOD_MS;
/// The simulated servos' top speed: 45 rpm in ticks per second.
const MAX_TICKS_S: u32 = 3072;

struct Rig {
    bus: SimBus<12>,
    robot: Robot,
    rx: Collector,
    now: u32,
    tx_bytes: usize,
}

impl Rig {
    fn new() -> Self {
        let mut bus = SimBus::new(p::SERVO_IDS);
        for id in p::SERVO_IDS {
            let s = bus.servo_mut(id).unwrap();
            s.set_supply(118, 30);
            // Lying on its belly with the legs half folded, not at the zero pose.
            s.set_feedback(2048 + i16::from(id % 3) * 150 - 150, 0, 0);
        }
        Self {
            bus,
            robot: Robot::new(),
            rx: Collector::new(),
            now: 0,
            tx_bytes: 0,
        }
    }

    fn cycle(&mut self) -> zancudo_core::Output {
        self.now += DT;
        let (mut tx, mut rx) = ([0u8; TX_MAX], [0u8; RX_MAX + 32]);
        let n = frames::read_request(&mut tx).unwrap();
        let got = self.bus.transact(&tx[..n], &mut rx);
        self.rx.push(&rx[..got]);
        let feedback = self.rx.take();
        let out = self.robot.tick(self.now, &feedback, Some(0));
        let sent = if out.arming {
            let lens = frames::arm(&out.goal_ticks, &mut tx).unwrap();
            let mut at = 0;
            for n in lens {
                self.bus.transact(&tx[at..at + n], &mut rx);
                at += n;
            }
            at
        } else if out.torque {
            let n = frames::write_goals(&out.goal_ticks, &mut tx).unwrap();
            self.bus.transact(&tx[..n], &mut rx);
            n
        } else {
            let n = frames::torque_off(&mut tx).unwrap();
            self.bus.transact(&tx[..n], &mut rx);
            n
        };
        self.tx_bytes = sent;
        self.bus.step(DT, MAX_TICKS_S);
        out
    }

    fn run(&mut self, ms: u32, keep_alive: Option<&str>) {
        for _ in 0..ms / DT {
            if let Some(line) = keep_alive {
                self.say(line);
            }
            self.cycle();
        }
    }

    fn say(&mut self, line: &str) -> Reply {
        self.robot.apply(self.now, parse(line).unwrap())
    }

    fn torque_count(&mut self) -> usize {
        p::SERVO_IDS
            .iter()
            .filter(|id| self.bus.servo_mut(**id).unwrap().torque_on())
            .count()
    }

    /// Foot position of a leg from the servos' present positions.
    fn foot(&mut self, leg: usize) -> [f32; 3] {
        let mut q = [0.0f32; 3];
        for j in 0..3 {
            let i = leg * 3 + j;
            let ticks = self.bus.servo_mut(p::SERVO_IDS[i]).unwrap().position_ticks();
            q[j] = p::SERVO_SIGN[i] * (f32::from(ticks) - p::ZERO_TICKS) / p::TICKS_PER_RAD;
        }
        zancudo_core::config::leg(leg).forward(JointAngles {
            abd: q[0],
            hip: q[1],
            knee: q[2],
        })
    }
}

#[test]
fn boots_limp_and_tells_every_servo_so() {
    let mut rig = Rig::new();
    // Pretend a reset happened mid-walk: the servos still hold torque from before.
    let (mut tx, mut rx) = ([0u8; TX_MAX], [0u8; 64]);
    let lens = frames::arm(&[2048; SERVOS], &mut tx).unwrap();
    rig.bus
        .transact(&tx[lens[0] + lens[1]..lens[0] + lens[1] + lens[2]], &mut rx);
    assert_eq!(rig.torque_count(), 12);
    let out = rig.cycle();
    assert!(!out.torque);
    assert_eq!(
        rig.torque_count(),
        0,
        "the first cycle after boot releases every servo"
    );
    rig.run(2000, Some("v 100 0 0"));
    assert_eq!(rig.torque_count(), 0, "velocity commands do not arm");
    assert_eq!(rig.robot.mode(), Mode::Limp);
}

#[test]
fn arming_starts_from_where_the_legs_are_and_stands_up() {
    let mut rig = Rig::new();
    assert!(
        matches!(rig.say("arm"), Reply::Refused(ArmRefused::ServoMissing { .. })),
        "no feedback yet"
    );
    rig.cycle();
    let before: Vec<i16> = p::SERVO_IDS
        .iter()
        .map(|id| rig.bus.servo_mut(*id).unwrap().position_ticks())
        .collect();
    assert_eq!(rig.say("arm"), Reply::Ok);
    let out = rig.cycle();
    assert!(out.torque && out.arming);
    for (i, b) in before.iter().enumerate() {
        let step = (out.goal_ticks[i] - b).abs();
        assert!(
            step <= 14,
            "servo {i}: first goal is {step} ticks from the present position"
        );
    }
    assert_eq!(rig.torque_count(), 12);
    assert_eq!(rig.bus.servo_mut(1).unwrap().get16(48), p::TORQUE_LIMIT_PERMILLE);
    assert_eq!(rig.robot.mode(), Mode::Gathering);
    rig.run(4000, Some("v 0 0 0"));
    assert_eq!(rig.robot.mode(), Mode::Active);
    for leg in 0..4 {
        let f = rig.foot(leg);
        assert!(
            f[0].abs() < 1.5 && (f[2] + p::STAND_HEIGHT_MM).abs() < 1.5,
            "leg {leg} at {f:?}"
        );
        assert!((f[1] - p::SIDE[leg] * p::FOOT_OFFSET_Y_MM).abs() < 1.5);
    }
}

fn standing() -> Rig {
    let mut rig = Rig::new();
    rig.cycle();
    assert_eq!(rig.say("arm"), Reply::Ok);
    rig.run(4000, Some("v 0 0 0"));
    assert_eq!(rig.robot.mode(), Mode::Active);
    rig
}

#[test]
fn a_trot_moves_the_feet_and_stays_inside_the_joint_limits() {
    let mut rig = standing();
    rig.say("trot");
    rig.run(200, Some("v 0 0 0"));
    assert_eq!(rig.robot.gait().kind(), GaitKind::Trot);
    let (mut lo, mut hi) = ([f32::MAX; 4], [f32::MIN; 4]);
    for _ in 0..300 {
        rig.say("v 150 0 0");
        let out = rig.cycle();
        assert!(
            out.goal_ticks.iter().all(|t| (700..=3400).contains(t)),
            "{:?}",
            out.goal_ticks
        );
        for leg in 0..4 {
            let x = rig.foot(leg)[0];
            lo[leg] = lo[leg].min(x);
            hi[leg] = hi[leg].max(x);
        }
    }
    for leg in 0..4 {
        assert!(
            hi[leg] - lo[leg] > 30.0,
            "leg {leg} swept only {} mm",
            hi[leg] - lo[leg]
        );
    }
    assert!(!rig.robot.clamped(), "the nominal trot must not hit a limit");
}

#[test]
fn stop_drops_torque_within_one_cycle() {
    let mut rig = standing();
    rig.run(1000, Some("v 150 0 0"));
    assert_eq!(rig.say("stop"), Reply::Ok);
    let out = rig.cycle();
    assert!(!out.torque);
    assert_eq!(rig.torque_count(), 0);
    assert_eq!(rig.tx_bytes, 8, "one broadcast write");
    assert_eq!(rig.robot.state(), State::Off);
}

#[test]
fn silence_stops_the_walk_then_sits_then_drops_torque() {
    let mut rig = standing();
    rig.say("trot");
    rig.run(2000, Some("v 150 0 0"));
    assert!(rig.robot.gait().command().vx_mm_s > 100.0);
    rig.run(1500, None);
    assert!(
        rig.robot.gait().command().vx_mm_s.abs() < 1.0,
        "walk stopped after the command timeout"
    );
    assert_eq!(rig.torque_count(), 12, "still standing");
    rig.run(2000, None);
    assert!(matches!(rig.robot.state(), State::Sitting { .. }));
    assert!(rig.robot.gait().height_mm() < p::STAND_HEIGHT_MM - 5.0);
    rig.run(1500, None);
    assert_eq!(rig.robot.state(), State::Faulted(Fault::LinkLost));
    assert_eq!(rig.torque_count(), 0);
}

#[test]
fn a_hot_servo_and_a_sagging_battery_drop_torque() {
    let mut rig = standing();
    rig.bus.servo_mut(6).unwrap().set_supply(118, 66);
    rig.cycle();
    assert_eq!(rig.robot.fault(), Some(Fault::Overheat { servo: 5 }));
    assert_eq!(rig.torque_count(), 0);
    assert!(matches!(
        rig.say("arm"),
        Reply::Refused(ArmRefused::FaultLatched(_))
    ));

    let mut rig = standing();
    for id in p::SERVO_IDS {
        rig.bus.servo_mut(id).unwrap().set_supply(94, 30);
    }
    rig.run(400, Some("v 0 0 0"));
    assert_eq!(rig.robot.fault(), Some(Fault::BrownOut));
    assert_eq!(rig.torque_count(), 0);
}

#[test]
fn a_servo_that_goes_silent_is_a_fault() {
    let mut rig = standing();
    rig.bus.servo_mut(9).unwrap().silent = true;
    rig.run(80, Some("v 0 0 0"));
    assert_eq!(rig.torque_count(), 11 + 1, "four silent cycles are tolerated");
    rig.run(40, Some("v 0 0 0"));
    assert_eq!(rig.robot.fault(), Some(Fault::Lost { servo: 8 }));
}

#[test]
fn the_cycle_fits_the_bus() {
    let mut tx = [0u8; TX_MAX];
    let request = frames::read_request(&mut tx).unwrap();
    let goals = frames::write_goals(&[2048; SERVOS], &mut tx).unwrap();
    let arm = frames::arm(&[2048; SERVOS], &mut tx).unwrap();
    assert_eq!((request, goals, arm), (20, 44, [44, 44, 32]));
    assert_eq!(frames::FEEDBACK_REPLY_LEN, 21);
    // The derivation's budget: everything on the wire in one cycle, at 10 bits per byte.
    let bytes = (request + goals + 12 * frames::FEEDBACK_REPLY_LEN) as u32;
    assert_eq!(zancudo_sts::wire_time_us(bytes, p::BUS_BAUD), 3160);
}

#[test]
fn an_echoing_adapter_does_not_confuse_the_collector() {
    let mut bus = SimBus::new(p::SERVO_IDS);
    let (mut tx, mut rx) = ([0u8; TX_MAX], [0u8; RX_MAX]);
    let n = frames::read_request(&mut tx).unwrap();
    let got = bus.transact(&tx[..n], &mut rx);
    let mut c = Collector::new();
    c.push(&tx[..n]); // the echo of our own request
    for chunk in rx[..got].chunks(7) {
        c.push(chunk);
    }
    assert_eq!(c.count(), 12);
    assert!(c.take().iter().all(Option::is_some));
    let _ = Command::Help;
}
