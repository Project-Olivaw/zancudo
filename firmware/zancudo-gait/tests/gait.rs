//! The gait as a whole: what the four feet do over many cycles.
#![allow(clippy::unwrap_used, clippy::expect_used, missing_docs)]

use zancudo_gait::{Command, Config, GaitKind, GaitTable, Generator};

fn config() -> Config {
    Config {
        hip_x_mm: 112.785,
        hip_y_mm: 40.0,
        foot_offset_y_mm: 27.5,
        fore: [1.0, 1.0, -1.0, -1.0],
        side: [1.0, -1.0, 1.0, -1.0],
        step_height_mm: 28.0,
        max_step_mm: 60.0,
        max_lateral_mm_s: 40.0,
        max_yaw_rad_s: 0.6,
        height_range_mm: (70.0, 125.0),
        accel_mm_s2: 200.0,
        height_rate_mm_s: 40.0,
        walk: GaitTable {
            period_ms: 1600.0,
            duty: 0.8,
            phase: [0.5, 0.0, 0.25, 0.75],
            sway_mm: 22.0,
            max_speed_mm_s: 60.0,
        },
        trot: GaitTable {
            period_ms: 600.0,
            duty: 0.55,
            phase: [0.0, 0.5, 0.5, 0.0],
            sway_mm: 0.0,
            max_speed_mm_s: 180.0,
        },
    }
}

const DT: f32 = 20.0;

#[test]
fn standing_still_keeps_all_feet_planted_under_the_hips() {
    let mut g = Generator::new(config(), GaitKind::Walk, 100.0);
    for _ in 0..200 {
        let feet = g.tick(DT);
        for (leg, f) in feet.iter().enumerate() {
            let side = if leg % 2 == 0 { 1.0 } else { -1.0 };
            assert!(f.stance);
            let want = [0.0, side * 27.5, -100.0];
            assert!((0..3).all(|k| (f.pos_mm[k] - want[k]).abs() < 1e-5));
        }
    }
    assert!(!g.stepping());
}

#[test]
fn a_walk_never_has_more_than_one_foot_in_the_air() {
    let mut g = Generator::new(config(), GaitKind::Walk, 100.0);
    g.set_command(Command {
        vx_mm_s: 40.0,
        ..Command::default()
    });
    let mut swings = [0u32; 4];
    for _ in 0..800 {
        let feet = g.tick(DT);
        let up = feet.iter().filter(|f| !f.stance).count();
        assert!(up <= 1, "{up} feet in the air in a walk");
        for (leg, f) in feet.iter().enumerate() {
            swings[leg] += u32::from(!f.stance);
        }
    }
    assert!(
        swings.iter().all(|n| *n > 50),
        "every leg must take steps: {swings:?}"
    );
}

#[test]
fn a_trot_moves_diagonal_pairs_together() {
    let mut g = Generator::new(config(), GaitKind::Trot, 100.0);
    g.set_command(Command {
        vx_mm_s: 120.0,
        ..Command::default()
    });
    for _ in 0..600 {
        let f = g.tick(DT);
        assert_eq!(f[0].stance, f[3].stance, "front left and rear right");
        assert_eq!(f[1].stance, f[2].stance, "front right and rear left");
        assert!(f[0].stance || f[1].stance, "one diagonal is always down");
        // No sway in a trot: stance feet stay on their line.
        assert!((f[0].pos_mm[1] - 27.5).abs() < 1e-4);
    }
}

#[test]
fn stance_feet_move_back_at_the_commanded_speed() {
    let mut g = Generator::new(config(), GaitKind::Trot, 100.0);
    g.set_command(Command {
        vx_mm_s: 100.0,
        ..Command::default()
    });
    for _ in 0..200 {
        g.tick(DT);
    }
    let mut last = g.tick(DT);
    let mut checked = 0;
    for _ in 0..300 {
        let now = g.tick(DT);
        for leg in 0..4 {
            if now[leg].stance && last[leg].stance && now[leg].pos_mm[0] < last[leg].pos_mm[0] {
                let v = (last[leg].pos_mm[0] - now[leg].pos_mm[0]) / (DT / 1000.0);
                // 100 mm/s would need a 33 mm stride; inside the 60 mm limit, so no scaling.
                assert!((v - 100.0).abs() < 1.0, "stance speed {v}");
                assert!((now[leg].pos_mm[2] + 100.0).abs() < 1e-3);
                checked += 1;
            }
        }
        last = now;
    }
    assert!(checked > 300);
}

#[test]
fn feet_stay_inside_the_stride_and_lift_limits() {
    for (kind, vx) in [(GaitKind::Walk, 1000.0), (GaitKind::Trot, 1000.0)] {
        let mut g = Generator::new(config(), kind, 100.0);
        g.set_command(Command {
            vx_mm_s: vx,
            vy_mm_s: 500.0,
            wz_rad_s: 9.0,
        });
        for _ in 0..1000 {
            for f in g.tick(DT) {
                assert!(f.pos_mm[0].abs() <= 60.0 * 0.57, "x {}", f.pos_mm[0]);
                assert!(f.pos_mm[2] <= -100.0 + 28.0 + 1e-3 && f.pos_mm[2] >= -100.0 - 1e-3);
                assert!(f.pos_mm.iter().all(|v| v.is_finite()));
            }
        }
        let c = g.command();
        let top = if kind == GaitKind::Walk { 60.0 } else { 180.0 };
        assert!(c.vx_mm_s <= top && c.vy_mm_s <= 40.0 && c.wz_rad_s <= 0.6);
    }
}

#[test]
fn the_walk_leans_away_from_the_leg_in_the_air() {
    let mut g = Generator::new(config(), GaitKind::Walk, 100.0);
    g.set_command(Command {
        vx_mm_s: 40.0,
        ..Command::default()
    });
    for _ in 0..200 {
        g.tick(DT);
    }
    for _ in 0..400 {
        let f = g.tick(DT);
        // Body shift to the left = every foot moves right in its leg frame, by the same amount.
        let shift = -(f[1].pos_mm[1] + 27.5);
        if !f[0].stance || !f[2].stance {
            assert!(shift < -3.0, "a left foot is up, body must lean right: {shift}");
        }
        if !f[1].stance || !f[3].stance {
            assert!(shift > 3.0, "a right foot is up, body must lean left: {shift}");
        }
        assert!(shift.abs() <= 22.0 + 1e-3);
    }
}

#[test]
fn stopping_plants_all_feet_and_changing_gait_waits_for_it() {
    let mut g = Generator::new(config(), GaitKind::Walk, 100.0);
    g.set_command(Command {
        vx_mm_s: 50.0,
        ..Command::default()
    });
    for _ in 0..150 {
        g.tick(DT);
    }
    g.set_kind(GaitKind::Trot);
    assert_eq!(g.kind(), GaitKind::Walk, "no gait change while moving");
    g.set_command(Command::default());
    let mut feet = g.tick(DT);
    for _ in 0..300 {
        feet = g.tick(DT);
    }
    assert!(!g.stepping());
    assert_eq!(g.kind(), GaitKind::Trot);
    assert!(
        feet.iter()
            .all(|f| f.stance && (f.pos_mm[2] + 100.0).abs() < 1e-3)
    );
}

#[test]
fn height_ramps_and_is_clamped() {
    let mut g = Generator::new(config(), GaitKind::Walk, 100.0);
    g.set_height(500.0);
    let a = g.tick(DT)[0].pos_mm[2];
    assert!((a + 100.8).abs() < 1e-3, "40 mm/s for 20 ms is 0.8 mm: {a}");
    for _ in 0..100 {
        g.tick(DT);
    }
    assert!((g.height_mm() - 125.0).abs() < 1e-3);
    g.set_height(f32::NAN);
    g.tick(DT);
    assert!(g.height_mm().is_finite());
}

#[test]
fn turning_in_place_moves_left_and_right_feet_in_opposite_directions() {
    let mut g = Generator::new(config(), GaitKind::Trot, 100.0);
    g.set_command(Command {
        wz_rad_s: 0.5,
        ..Command::default()
    });
    let (mut left, mut right) = (0.0f32, 0.0f32);
    let mut last = g.tick(DT);
    for _ in 0..400 {
        let now = g.tick(DT);
        if now[0].stance && last[0].stance {
            left += now[0].pos_mm[0] - last[0].pos_mm[0];
        }
        if now[1].stance && last[1].stance {
            right += now[1].pos_mm[0] - last[1].pos_mm[0];
        }
        last = now;
    }
    assert!(left > 20.0 && right < -20.0, "left {left}, right {right}");
}
