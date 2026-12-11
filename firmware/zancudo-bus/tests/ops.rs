//! The bench operations against the simulated bus.
#![allow(clippy::unwrap_used, clippy::expect_used, missing_docs)]

use std::time::Duration;

use zancudo_bus::{Error, Port, bench, ops, ping, read_reg, write_reg};
use zancudo_core::params as p;
use zancudo_sts::reg;
use zancudo_sts::sim::SimBus;

struct SimPort<const N: usize> {
    bus: SimBus<N>,
    echo: bool,
}

impl<const N: usize> Port for SimPort<N> {
    fn transact(&mut self, tx: &[u8], _expect: usize) -> std::io::Result<Vec<u8>> {
        let mut rx = [0u8; 512];
        let n = self.bus.transact(tx, &mut rx);
        let mut out = if self.echo { tx.to_vec() } else { Vec::new() };
        out.extend_from_slice(&rx[..n]);
        Ok(out)
    }

    fn wait(&mut self, time: Duration) {
        self.bus.step(time.as_millis() as u32, 3072);
    }
}

fn port<const N: usize>(ids: [u8; N]) -> SimPort<N> {
    SimPort {
        bus: SimBus::new(ids),
        echo: false,
    }
}

#[test]
fn an_echoing_adapter_does_not_invent_servos() {
    let mut port = port([2]);
    port.echo = true;
    assert!(
        !ping(&mut port, 1).unwrap(),
        "the echo of a ping is not an answer"
    );
    assert!(ping(&mut port, 2).unwrap());
    assert_eq!(ops::scan(&mut port, 1..=5).unwrap().len(), 1);
}

#[test]
fn scan_finds_what_is_there() {
    let mut port = port([1, 5, 12]);
    let found = ops::scan(&mut port, 1..=20).unwrap();
    assert_eq!(found.iter().map(|f| f.id).collect::<Vec<_>>(), vec![1, 5, 12]);
    assert_eq!(found[0].model, 777);
}

#[test]
fn set_id_moves_one_servo_and_relocks_its_eeprom() {
    let mut port = port([1]);
    ops::set_id(&mut port, 1, 7).unwrap();
    assert!(ping(&mut port, 7).unwrap());
    assert!(!ping(&mut port, 1).unwrap());
    assert_eq!(
        read_reg(&mut port, 7, reg::LOCK).unwrap(),
        1,
        "the EEPROM is locked again"
    );
    // Locked: a stray write to the ID register does nothing.
    write_reg(&mut port, 7, reg::ID, 9).unwrap();
    assert!(ping(&mut port, 7).unwrap());
}

#[test]
fn set_id_refuses_to_make_a_duplicate() {
    let mut port = port([1, 4]);
    let err = ops::set_id(&mut port, 1, 4).unwrap_err();
    assert!(
        matches!(err, Error::Check(ref t) if t.contains("already answers")),
        "{err}"
    );
    assert!(matches!(
        ops::set_id(&mut port, 9, 3).unwrap_err(),
        Error::NoAnswer(9)
    ));
    assert!(matches!(
        ops::set_id(&mut port, 1, 0).unwrap_err(),
        Error::Check(_)
    ));
    assert!(ping(&mut port, 1).unwrap() && ping(&mut port, 4).unwrap());
}

#[test]
fn two_servos_on_one_id_are_reported_not_hidden() {
    let mut port = port([1, 1]);
    port.bus.servos[0].set_feedback(1000, 0, 0);
    port.bus.servos[1].set_feedback(3000, 0, 0);
    let err = ops::scan(&mut port, 1..=3).unwrap_err();
    assert!(matches!(err, Error::Garbled(1, _)), "{err}");
    assert!(err.to_string().contains("same ID"));
}

#[test]
fn centre_makes_the_present_position_2048() {
    let mut port = port([3]);
    port.bus.servo_mut(3).unwrap().set_feedback(1711, 0, 0);
    assert_eq!(ops::centre(&mut port, 3).unwrap(), 2048);
    assert!(!port.bus.servo_mut(3).unwrap().torque_on());
}

#[test]
fn configure_writes_the_second_safety_layer_once() {
    let mut port = port([2]);
    let changed = ops::configure(&mut port, 2).unwrap();
    assert!(
        changed
            .iter()
            .any(|(name, _, after)| name.contains("answer delay") && *after == 0)
    );
    assert_eq!(
        read_reg(&mut port, 2, reg::MAX_TORQUE).unwrap(),
        p::SERVO_MAX_TORQUE_PERMILLE
    );
    assert_eq!(
        read_reg(&mut port, 2, reg::PROTECTION_CURRENT).unwrap(),
        p::SERVO_PROTECTION_CURRENT_RAW
    );
    assert_eq!(read_reg(&mut port, 2, reg::LOCK).unwrap(), 1);
    assert!(
        ops::configure(&mut port, 2).unwrap().is_empty(),
        "the second run changes nothing"
    );
}

#[test]
fn jog_turns_the_servo_and_releases_it() {
    let mut port = port([6]);
    let (before, after) = bench::jog(&mut port, 6, 10.0).unwrap();
    assert_eq!(before, 2048);
    assert!(
        (after - before - 114).abs() <= 1,
        "10 degrees is 114 ticks: {after}"
    );
    assert!(!port.bus.servo_mut(6).unwrap().torque_on());
    assert_eq!(
        port.bus.servo_mut(6).unwrap().get16(reg::TORQUE_LIMIT.addr),
        bench::BENCH_TORQUE_PERMILLE
    );
    assert!(bench::jog(&mut port, 6, 45.0).is_err());
    port.bus.servo_mut(6).unwrap().set_feedback(3850, 0, 0);
    assert!(
        bench::jog(&mut port, 6, 20.0).is_err(),
        "refuses to run off the end of the scale"
    );
}

#[test]
fn the_leg_test_follows_the_foot_path_and_ends_limp() {
    let mut port = port([1, 2, 3]);
    let samples = bench::leg_test(&mut port, 0, 2, 40.0, 1.0).unwrap();
    assert_eq!(samples.len(), 101);
    let knee: Vec<i16> = samples.iter().map(|s| s.feedback[2].position_ticks).collect();
    let hip: Vec<i16> = samples.iter().map(|s| s.feedback[1].position_ticks).collect();
    assert!(
        knee.iter().max().unwrap() - knee.iter().min().unwrap() > 100,
        "the knee moves"
    );
    assert!(
        hip.iter().max().unwrap() - hip.iter().min().unwrap() > 100,
        "the hip moves"
    );
    for id in [1, 2, 3] {
        assert!(!port.bus.servo_mut(id).unwrap().torque_on());
    }
}

#[test]
fn the_leg_test_releases_the_leg_when_a_servo_faults() {
    let mut port = port([4, 5, 6]);
    port.bus.servo_mut(5).unwrap().set_current_and_status(0, 0x20);
    let err = bench::leg_test(&mut port, 1, 1, 40.0, 1.0).unwrap_err();
    assert!(err.to_string().contains("status"), "{err}");
    for id in [4, 5, 6] {
        assert!(!port.bus.servo_mut(id).unwrap().torque_on());
    }
}

#[test]
fn cycle_time_counts_complete_and_short_cycles_and_survives_an_echo() {
    let mut port = port(p::SERVO_IDS);
    port.echo = true;
    let t = bench::cycle_time(&mut port, &p::SERVO_IDS, 50).unwrap();
    assert_eq!((t.servos, t.complete, t.short), (12, 50, 0));
    assert_eq!(t.wire, Duration::from_micros(2720));
    port.bus.servo_mut(8).unwrap().silent = true;
    assert!(bench::cycle_time(&mut port, &p::SERVO_IDS, 5).is_err());
}
