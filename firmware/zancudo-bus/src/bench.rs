//! Moving things on the bench: jog one servo, run one leg through the gait's foot path in the
//! air, and measure how long a feedback cycle takes.

use std::time::{Duration, Instant};

use zancudo_core::config;
use zancudo_core::frames::FEEDBACK_REPLY_LEN;
use zancudo_core::params as p;
use zancudo_gait::trajectory::cycle_point;
use zancudo_kin::solve;
use zancudo_sts::{Feedback, decode_sign_magnitude, packet, reg};

use crate::{Error, Port, Result, read, read_reg, write_reg};

/// Torque limit for bench moves: enough to move a leg in the air, little enough to stall
/// harmlessly against a finger.
pub const BENCH_TORQUE_PERMILLE: u16 = 300;
/// Bench moves are slow: degrees per second.
pub const BENCH_DEG_S: f32 = 45.0;

fn position(port: &mut dyn Port, id: u8) -> Result<i16> {
    Ok(decode_sign_magnitude(
        read_reg(port, id, reg::PRESENT_POSITION)?,
        15,
    ))
}

/// Move one servo to `goal` ticks at the bench speed and torque, in small steps, and return
/// where it ended. Torque is left on: the caller turns it off.
fn glide(port: &mut dyn Port, id: u8, goal: i16) -> Result<i16> {
    let step = (BENCH_DEG_S.to_radians() * p::TICKS_PER_RAD * 0.02).max(1.0) as i16;
    let mut at = position(port, id)?;
    write_reg(port, id, reg::TORQUE_LIMIT, BENCH_TORQUE_PERMILLE)?;
    write_reg(port, id, reg::GOAL_POSITION, at as u16)?;
    write_reg(port, id, reg::TORQUE_ENABLE, 1)?;
    while at != goal {
        at += (goal - at).clamp(-step, step);
        write_reg(port, id, reg::GOAL_POSITION, at as u16)?;
        port.wait(Duration::from_millis(20));
    }
    port.wait(Duration::from_millis(300));
    position(port, id)
}

/// Turn one servo by `delta_deg` from where it is, slowly, then release it. Returns the ticks
/// before and after: a positive delta must make the tick count grow, and the page
/// `docs/03-one-leg-on-the-bench.md` says which way the horn must turn for that.
///
/// # Errors
///
/// [`Error::Check`] if the move would leave 200..3900 ticks; bus errors otherwise.
pub fn jog(port: &mut dyn Port, id: u8, delta_deg: f32) -> Result<(i16, i16)> {
    if delta_deg.abs() > 30.0 {
        return Err(Error::Check("jog moves at most 30 degrees at a time".into()));
    }
    let before = position(port, id)?;
    let goal = before + (delta_deg.to_radians() * p::TICKS_PER_RAD).round() as i16;
    if !(200..=3900).contains(&goal) {
        return Err(Error::Check(format!(
            "servo {id} is at {before}: that move would reach {goal}, too near the end of the scale"
        )));
    }
    let result = glide(port, id, goal);
    write_reg(port, id, reg::TORQUE_ENABLE, 0)?;
    result.map(|after| (before, after))
}

/// One sample of the one-leg test.
#[derive(Debug, Clone, Copy)]
pub struct LegSample {
    /// Phase of the gait cycle, 0..1.
    pub phase: f32,
    /// The three servos' feedback.
    pub feedback: [Feedback; 3],
}

/// Run leg `leg` (0..4) through `cycles` trot foot paths in the air: stride `stride_mm`, at the
/// standing height, slowly (`period_s` per cycle). The leg hangs from the bench stand. Torque is
/// off when this returns, also on an error.
///
/// # Errors
///
/// Bus errors, or [`Error::Check`] if a servo reports a fault or the loads pass the bench limit.
pub fn leg_test(
    port: &mut dyn Port,
    leg: usize,
    cycles: u32,
    stride_mm: f32,
    period_s: f32,
) -> Result<Vec<LegSample>> {
    let ids = [
        p::SERVO_IDS[leg * 3],
        p::SERVO_IDS[leg * 3 + 1],
        p::SERVO_IDS[leg * 3 + 2],
    ];
    let run = (|| {
        let (geometry, limits) = (config::leg(leg), config::joint_limits());
        let foot = |phase: f32| {
            let c = cycle_point(phase, p::TROT_DUTY);
            [
                stride_mm * c.along,
                p::SIDE[leg] * p::FOOT_OFFSET_Y_MM,
                -p::STAND_HEIGHT_MM + p::STEP_HEIGHT_MM * c.lift,
            ]
        };
        let ticks = |phase: f32| -> Result<[i16; 3]> {
            let s = solve(&geometry, &limits, p::SIDE[leg], foot(phase))
                .map_err(|e| Error::Check(format!("foot out of reach: {e:?}")))?;
            let q = config::angles_to_cdeg(s.angles);
            Ok([0, 1, 2].map(|j| config::cdeg_to_ticks(leg * 3 + j, q[j])))
        };
        // Gather: each joint glides from wherever it hangs to the start of the path.
        let start = ticks(0.0)?;
        for j in [2, 1, 0] {
            glide(port, ids[j], start[j])?;
        }
        let steps = (period_s / 0.02).round().max(10.0) as u32;
        let mut samples = Vec::new();
        for k in 0..=cycles * steps {
            let phase = (k % steps) as f32 / steps as f32;
            let goal = ticks(phase)?;
            let mut tx = [0u8; 32];
            let n = packet::sync_write_positions(&ids, &goal, &mut tx)?;
            port.transact(&tx[..n], 0)?;
            port.wait(Duration::from_millis(20));
            let mut feedback = [Feedback::default(); 3];
            for j in 0..3 {
                let block = read(port, ids[j], Feedback::ADDR, Feedback::LEN)?;
                feedback[j] =
                    Feedback::decode(&block).ok_or_else(|| Error::Check("short feedback".into()))?;
                if !feedback[j].status.is_ok() {
                    return Err(Error::Check(format!(
                        "servo {} reports status {:#04x}",
                        ids[j], feedback[j].status.0
                    )));
                }
                if feedback[j].temperature_c >= p::TEMPERATURE_LIMIT_C {
                    return Err(Error::Check(format!(
                        "servo {} is at {} C",
                        ids[j], feedback[j].temperature_c
                    )));
                }
            }
            samples.push(LegSample { phase, feedback });
        }
        Ok(samples)
    })();
    for id in ids {
        // Release every servo of the leg, whatever happened above.
        let _ = write_reg(port, id, reg::TORQUE_ENABLE, 0);
    }
    run
}

/// The result of a cycle-time measurement.
#[derive(Debug, Clone, PartialEq)]
pub struct CycleTiming {
    /// Servos asked.
    pub servos: usize,
    /// Cycles in which all answered.
    pub complete: u32,
    /// Cycles in which at least one did not.
    pub short: u32,
    /// Shortest, mean and longest complete cycle.
    pub min_mean_max: (Duration, Duration, Duration),
    /// Time the bytes alone take on the wire.
    pub wire: Duration,
}

impl CycleTiming {
    /// What is left of the mean cycle after the bytes, per servo: an upper bound on the servo's
    /// turnaround. Through USB it also contains the adapter's and the host's latency.
    #[must_use]
    pub fn overhead_per_servo(&self) -> Duration {
        self.min_mean_max.1.saturating_sub(self.wire) / self.servos.max(1) as u32
    }
}

/// Time `cycles` sync reads of the feedback block from `ids`.
///
/// # Errors
///
/// Bus errors, or [`Error::Check`] if no cycle completes.
pub fn cycle_time(port: &mut dyn Port, ids: &[u8], cycles: u32) -> Result<CycleTiming> {
    let mut tx = [0u8; 64];
    let n = packet::sync_read(Feedback::ADDR, Feedback::LEN, ids, &mut tx)?;
    let expect = ids.len() * FEEDBACK_REPLY_LEN;
    let (mut complete, mut short) = (0u32, 0u32);
    let (mut min, mut max, mut sum) = (Duration::MAX, Duration::ZERO, Duration::ZERO);
    for _ in 0..cycles {
        let t0 = Instant::now();
        let rx = crate::exchange(port, &tx[..n], expect)?;
        let took = t0.elapsed();
        let answers = count_statuses(&rx);
        if answers == ids.len() {
            complete += 1;
            min = min.min(took);
            max = max.max(took);
            sum += took;
        } else {
            short += 1;
        }
    }
    if complete == 0 {
        return Err(Error::Check(format!(
            "no complete cycle out of {cycles}: run `scan` and check the IDs"
        )));
    }
    let wire = Duration::from_micros(u64::from(zancudo_sts::wire_time_us(
        (n + expect) as u32,
        p::BUS_BAUD,
    )));
    Ok(CycleTiming {
        servos: ids.len(),
        complete,
        short,
        min_mean_max: (min, sum / complete, max),
        wire,
    })
}

fn count_statuses(rx: &[u8]) -> usize {
    let (mut at, mut found) = (0, 0);
    while at < rx.len() {
        match zancudo_sts::parse_status(&rx[at..]) {
            Ok((_, used)) => {
                found += 1;
                at += used;
            }
            Err(_) => at += 1,
        }
    }
    found
}
