//! The safety contract, one test per line of the list in the crate documentation.
#![allow(clippy::unwrap_used, clippy::expect_used, missing_docs)]

use zancudo_safety::{ArmRefused, Fault, Health, Limits, SERVOS, Safety, State, Verdict};

const LIMITS: Limits = Limits {
    command_timeout_ms: 500,
    link_timeout_ms: 3000,
    load_limit_permille: 850,
    load_time_ms: 800,
    temperature_limit_c: 65,
    voltage_low_dv: 102,
    voltage_cutoff_dv: 96,
    voltage_high_dv: 130,
    voltage_time_ms: 300,
    missed_feedback_cycles: 5,
    tilt_limit_ddeg: 600,
    sit_ms: 1200,
};
const OK: Health = Health {
    load_permille: 120,
    temperature_c: 31,
    voltage_dv: 118,
    status: 0,
};
const ALL_OK: [Option<Health>; SERVOS] = [Some(OK); SERVOS];
const DT: u32 = 20;

fn armed() -> (Safety, u32) {
    let mut s = Safety::new(LIMITS);
    s.tick(DT, &ALL_OK, Some(0));
    s.arm(DT, &ALL_OK, Some(0)).unwrap();
    (s, DT)
}

/// Run `ms` of cycles with the same inputs, sending a command every cycle if `talking`.
fn run(s: &mut Safety, now: &mut u32, ms: u32, servos: &[Option<Health>; SERVOS], talking: bool) -> Verdict {
    let mut v = s.verdict(*now);
    for _ in 0..ms / DT {
        *now = now.wrapping_add(DT);
        if talking {
            s.command_seen(*now);
        }
        v = s.tick(*now, servos, Some(0));
    }
    v
}

fn with(i: usize, h: Health) -> [Option<Health>; SERVOS] {
    let mut a = ALL_OK;
    a[i] = Some(h);
    a
}

#[test]
fn c1_boots_with_torque_off_and_stays_there() {
    let mut s = Safety::new(LIMITS);
    assert_eq!(s.state(), State::Off);
    let mut now = 0;
    let v = run(&mut s, &mut now, 10_000, &ALL_OK, true);
    assert_eq!(v, Verdict::SAFE, "commands alone must never produce torque");
}

#[test]
fn c2_arming_needs_every_servo_and_nothing_out_of_range() {
    let mut s = Safety::new(LIMITS);
    let mut missing = ALL_OK;
    missing[7] = None;
    assert_eq!(
        s.arm(0, &missing, None),
        Err(ArmRefused::ServoMissing { servo: 7 })
    );
    let hot = with(
        3,
        Health {
            temperature_c: 66,
            ..OK
        },
    );
    assert_eq!(
        s.arm(0, &hot, None),
        Err(ArmRefused::Unsafe(Fault::Overheat { servo: 3 }))
    );
    let flat = with(
        0,
        Health {
            voltage_dv: 101,
            ..OK
        },
    );
    assert_eq!(s.arm(0, &flat, None), Err(ArmRefused::Unsafe(Fault::BatteryLow)));
    assert_eq!(s.arm(0, &ALL_OK, Some(700)), Err(ArmRefused::Unsafe(Fault::Tilt)));
    assert_eq!(s.state(), State::Off);
    assert_eq!(s.arm(0, &ALL_OK, Some(20)), Ok(()));
    assert_eq!(s.arm(0, &ALL_OK, Some(20)), Err(ArmRefused::NotOff));
}

#[test]
fn c3_stop_drops_torque_from_every_state() {
    let (mut s, now) = armed();
    s.stop();
    assert_eq!(s.verdict(now), Verdict::SAFE);
    let (mut s, now) = armed();
    s.sit(now);
    assert!(s.verdict(now).torque && s.verdict(now).sit);
    s.stop();
    assert_eq!(s.state(), State::Off);
    // Stop during a fault keeps the fault.
    let (mut s, mut now) = armed();
    run(
        &mut s,
        &mut now,
        40,
        &with(
            2,
            Health {
                temperature_c: 90,
                ..OK
            },
        ),
        true,
    );
    s.stop();
    assert_eq!(s.state(), State::Faulted(Fault::Overheat { servo: 2 }));
}

#[test]
fn c4_a_silent_operator_stops_the_walk_but_not_the_stand() {
    let (mut s, mut now) = armed();
    assert!(run(&mut s, &mut now, 400, &ALL_OK, true).may_walk);
    let v = run(&mut s, &mut now, 480, &ALL_OK, false);
    assert!(v.may_walk, "480 ms of silence is inside the timeout");
    let v = run(&mut s, &mut now, 60, &ALL_OK, false);
    assert_eq!(
        v,
        Verdict {
            torque: true,
            may_walk: false,
            sit: false
        }
    );
    assert!(
        run(&mut s, &mut now, 20, &ALL_OK, true).may_walk,
        "a new command resumes"
    );
}

#[test]
fn c5_a_lost_link_sits_then_drops_torque() {
    let (mut s, mut now) = armed();
    let v = run(&mut s, &mut now, 2980, &ALL_OK, false);
    assert!(v.torque && !v.sit);
    let v = run(&mut s, &mut now, 40, &ALL_OK, false);
    assert_eq!(
        v,
        Verdict {
            torque: true,
            may_walk: false,
            sit: true
        }
    );
    let v = run(&mut s, &mut now, 1200, &ALL_OK, false);
    assert_eq!(v, Verdict::SAFE);
    assert_eq!(s.state(), State::Faulted(Fault::LinkLost));
}

#[test]
fn c6_overload_needs_time_and_the_other_servo_faults_do_not() {
    let stalled = with(
        5,
        Health {
            load_permille: -900,
            ..OK
        },
    );
    let (mut s, mut now) = armed();
    assert!(
        run(&mut s, &mut now, 780, &stalled, true).torque,
        "a short peak is allowed"
    );
    assert!(run(&mut s, &mut now, 100, &ALL_OK, true).torque);
    assert!(
        run(&mut s, &mut now, 780, &stalled, true).torque,
        "the timer restarted"
    );
    assert_eq!(run(&mut s, &mut now, 20, &stalled, true), Verdict::SAFE);
    assert_eq!(s.fault(), Some(Fault::Overload { servo: 5 }));

    let (mut s, mut now) = armed();
    run(
        &mut s,
        &mut now,
        20,
        &with(
            9,
            Health {
                temperature_c: 65,
                ..OK
            },
        ),
        true,
    );
    assert_eq!(s.fault(), Some(Fault::Overheat { servo: 9 }));

    let (mut s, mut now) = armed();
    run(
        &mut s,
        &mut now,
        20,
        &with(1, Health { status: 0x20, ..OK }),
        true,
    );
    assert_eq!(s.fault(), Some(Fault::ServoStatus { servo: 1, bits: 0x20 }));

    let (mut s, mut now) = armed();
    let mut gone = ALL_OK;
    gone[11] = None;
    assert!(
        run(&mut s, &mut now, 80, &gone, true).torque,
        "four misses are tolerated"
    );
    assert_eq!(run(&mut s, &mut now, 20, &gone, true), Verdict::SAFE);
    assert_eq!(s.fault(), Some(Fault::Lost { servo: 11 }));
}

#[test]
fn c7_battery_low_sits_and_the_cut_off_does_not_wait() {
    let low = [Some(Health {
        voltage_dv: 101,
        ..OK
    }); SERVOS];
    let (mut s, mut now) = armed();
    assert!(
        !run(&mut s, &mut now, 280, &low, true).sit,
        "a sag shorter than the window is ignored"
    );
    let v = run(&mut s, &mut now, 20, &low, true);
    assert_eq!(
        v,
        Verdict {
            torque: true,
            may_walk: false,
            sit: true
        }
    );
    assert_eq!(run(&mut s, &mut now, 1200, &low, true), Verdict::SAFE);
    assert_eq!(s.state(), State::Faulted(Fault::BatteryLow));

    // One servo at the end of a long cable seeing the cut-off is enough.
    let (mut s, mut now) = armed();
    let sag = with(10, Health { voltage_dv: 95, ..OK });
    assert_eq!(run(&mut s, &mut now, 300, &sag, true), Verdict::SAFE);
    assert_eq!(s.fault(), Some(Fault::BrownOut));

    let (mut s, mut now) = armed();
    run(
        &mut s,
        &mut now,
        300,
        &with(
            0,
            Health {
                voltage_dv: 131,
                ..OK
            },
        ),
        true,
    );
    assert_eq!(s.fault(), Some(Fault::OverVoltage));
}

#[test]
fn c8_tilt_drops_torque() {
    let (mut s, now) = armed();
    assert!(s.tick(now + DT, &ALL_OK, Some(-590)).torque);
    assert_eq!(s.tick(now + 2 * DT, &ALL_OK, Some(-600)), Verdict::SAFE);
    assert_eq!(s.fault(), Some(Fault::Tilt));
    // Without an IMU the check is skipped, not failed.
    let (mut s, now) = armed();
    s.command_seen(now + DT);
    assert!(s.tick(now + DT, &ALL_OK, None).torque);
}

#[test]
fn c9_a_fault_latches_and_clearing_does_not_arm() {
    let (mut s, mut now) = armed();
    run(
        &mut s,
        &mut now,
        20,
        &with(
            4,
            Health {
                temperature_c: 80,
                ..OK
            },
        ),
        true,
    );
    let v = run(&mut s, &mut now, 5000, &ALL_OK, true);
    assert_eq!(v, Verdict::SAFE, "the fault outlives its cause");
    assert_eq!(
        s.arm(now, &ALL_OK, Some(0)),
        Err(ArmRefused::FaultLatched(Fault::Overheat { servo: 4 }))
    );
    s.clear();
    assert_eq!(s.state(), State::Off);
    assert_eq!(s.verdict(now), Verdict::SAFE);
    assert_eq!(s.arm(now, &ALL_OK, Some(0)), Ok(()));
}

#[test]
fn the_millisecond_counter_may_wrap() {
    let mut s = Safety::new(LIMITS);
    let start = u32::MAX - 100;
    s.tick(start, &ALL_OK, None);
    s.arm(start, &ALL_OK, None).unwrap();
    let mut now = start;
    assert!(run(&mut s, &mut now, 400, &ALL_OK, true).may_walk);
    assert!(now < 1000, "the counter wrapped during the run");
}
