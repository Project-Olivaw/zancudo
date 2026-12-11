"""Writes firmware/zancudo-params/src/lib.rs from hardware/params.toml, so the firmware never
carries a number of its own. `zancudo codegen` writes it; `zancudo codegen --check` fails if the
file on disk is stale (scripts/verify.sh runs that)."""

from __future__ import annotations

import math

from .params import REPO, params

TARGET = REPO / "firmware" / "zancudo-params" / "src" / "lib.rs"


def _f(v: float) -> str:
    text = repr(float(v))
    return text if ("." in text or "e" in text) else text + ".0"


def _arr(values, fmt=_f) -> str:
    return "[" + ", ".join(fmt(v) for v in values) + "]"


def _rad(deg: float) -> str:
    return _f(round(math.radians(deg), 6))


def render() -> str:
    p = params()
    leg, j, g, s, bus, servo, pins, imu = (p[k] for k in ("leg", "joints", "gait", "safety", "bus", "servo", "pins", "imu"))
    out: list[str] = []
    add = out.append
    add("//! Zancudo's numbers. Generated from `hardware/params.toml` by `uv run zancudo codegen`")
    add("//! (in `sim/`). Do not edit: change the TOML file and run the generator.")
    add("")
    add("#![no_std]")
    add("#![allow(clippy::unreadable_literal)]")
    add("")

    def const(name: str, ty: str, value: str, doc: str) -> None:
        add(f"/// {doc}")
        add(f"pub const {name}: {ty} = {value};")

    add("// Geometry of a leg (millimetres).")
    const("HIP_X_MM", "f32", _f(leg["hip_x_mm"]), "Hip point ahead of the body centre (front legs).")
    const("HIP_Y_MM", "f32", _f(leg["hip_y_mm"]), "Hip point left of the centre line (left legs).")
    const("HIP_DZ_MM", "f32", _f(leg["hip_dz_mm"]), "Hip pitch axis above the abduction axis.")
    const("FOOT_OFFSET_Y_MM", "f32", _f(leg["foot_offset_y_mm"]), "Leg plane outboard of the abduction axis.")
    const("THIGH_MM", "f32", _f(leg["thigh_mm"]), "Hip pitch axis to knee axis.")
    const("SHIN_MM", "f32", _f(leg["shin_mm"]), "Knee axis to foot centre.")
    const("FOOT_RADIUS_MM", "f32", _f(leg["foot_radius_mm"]), "Radius of the foot ball.")
    add("")
    add("// Joints. Leg order: FL, FR, RL, RR. Joint order: abduction, hip pitch, knee.")
    const("LEGS", "usize", "4", "Legs.")
    const("SERVOS", "usize", "12", "Servos on the bus.")
    const("SERVO_IDS", "[u8; 12]", _arr(leg["ids"], str), "Bus ID of each servo, in bus order.")
    const("FORE", "[f32; 4]", _arr(j["fore"]), "+1 for front legs, -1 for rear.")
    const("SIDE", "[f32; 4]", _arr(j["side"]), "+1 for left legs, -1 for right.")
    signs = [j[k][i] for i in range(4) for k in ("abduction_sign", "hip_sign", "knee_sign")]
    const("SERVO_SIGN", "[f32; 12]", _arr(signs), "+1 when a growing tick count is a positive joint angle. Assumed, not measured.")
    const("ZERO_TICKS", "f32", _f(j["zero_ticks"]), "Tick count with the leg straight down.")
    const("TICKS_PER_RAD", "f32", _f(round(servo["ticks_per_rev"] / (2 * math.pi), 4)), "Encoder ticks per radian.")
    const("ABD_OUT_RAD", "(f32, f32)", f"({_rad(leg['abduction_range_deg'][0])}, {_rad(leg['abduction_range_deg'][1])})",
          "Abduction travel, positive = foot outwards.")
    const("HIP_OUT_RAD", "(f32, f32)", f"({_rad(leg['hip_out_range_deg'][0])}, {_rad(leg['hip_out_range_deg'][1])})",
          "Hip pitch travel, positive = thigh away from the body.")
    const("KNEE_FOLD_RAD", "(f32, f32)", f"({_rad(leg['knee_range_deg'][0])}, {_rad(leg['knee_range_deg'][1])})",
          "Knee travel, positive = folded.")
    const("REACH_FRACTION", "f32", _f(g["reach_fraction"]), "Never straighten a leg past this share of its reach.")
    const("SLEW_DEG_S", "u32", str(round(j["slew_deg_s"])), "Limit on commanded joint speed.")
    const("STAND_UP_DEG_S", "u32", str(round(g["stand_up_deg_s"])), "Joint speed while gathering the legs after arming.")
    add("")
    add("// Gait.")
    const("CONTROL_HZ", "u32", str(bus["control_hz"]), "Control cycles per second.")
    const("CONTROL_PERIOD_MS", "u32", str(1000 // bus["control_hz"]), "Control period.")
    const("STAND_HEIGHT_MM", "f32", _f(g["stand_height_mm"]), "Hip point above the foot centres when standing.")
    const("SIT_HEIGHT_MM", "f32", _f(g["sit_height_mm"]), "The height it lowers to before torque drops.")
    const("HEIGHT_RANGE_MM", "(f32, f32)", f"({_f(g['height_range_mm'][0])}, {_f(g['height_range_mm'][1])})", "Allowed heights.")
    const("STEP_HEIGHT_MM", "f32", _f(g["step_height_mm"]), "Foot lift in swing.")
    const("MAX_STEP_MM", "f32", _f(g["max_step_mm"]), "Longest stride.")
    const("MAX_LATERAL_MM_S", "f32", _f(g["max_lateral_mm_s"]), "Fastest sideways speed.")
    const("MAX_YAW_RAD_S", "f32", _rad(g["max_yaw_deg_s"]), "Fastest turn rate.")
    const("ACCEL_MM_S2", "f32", _f(g["accel_mm_s2"]), "How fast a velocity command is followed.")
    const("HEIGHT_RATE_MM_S", "f32", _f(g["height_rate_mm_s"]), "How fast the height changes.")
    for kind in ("walk", "trot"):
        up = kind.upper()
        const(f"{up}_PERIOD_MS", "f32", _f(g["period_ms"][kind]), f"Cycle time of the {kind}.")
        const(f"{up}_DUTY", "f32", _f(g["duty"][kind]), f"Stance share of the {kind}.")
        const(f"{up}_PHASE", "[f32; 4]", _arr(g["phase"][kind]), f"Touchdown phase of each leg in the {kind}.")
        const(f"{up}_SWAY_MM", "f32", _f(g["sway_mm"][kind]), f"Body sway of the {kind}.")
        const(f"{up}_MAX_SPEED_MM_S", "f32", _f(g["max_speed_mm_s"][kind]), f"Top speed of the {kind}.")
    add("")
    add("// Safety.")
    for key, ty, doc in (
        ("command_timeout_ms", "u32", "No command for this long: stop walking."),
        ("link_timeout_ms", "u32", "No command for this long: sit, then torque off."),
        ("torque_limit_permille", "u16", "Written to every servo's torque limit register when arming."),
        ("load_limit_permille", "i16", "Load that counts as overloaded."),
        ("load_time_ms", "u32", "How long a servo may stay overloaded."),
        ("temperature_limit_c", "u8", "Temperature at which torque drops."),
        ("voltage_low_dv", "u8", "Supply (0.1 V) at which the robot sits."),
        ("voltage_cutoff_dv", "u8", "Supply at which torque drops at once."),
        ("voltage_high_dv", "u8", "Supply above the servo's rating."),
        ("voltage_time_ms", "u32", "How long a voltage must stay out of range."),
        ("missed_feedback_cycles", "u8", "Cycles a servo may miss in a row."),
        ("sit_ms", "u32", "Time allowed for sitting down."),
        ("servo_max_torque_permille", "u16", "Servo EEPROM: maximum torque (register 16)."),
        ("servo_protection_current_raw", "u16", "Servo EEPROM: protection current (register 28), raw units."),
        ("servo_overload_torque_percent", "u8", "Servo EEPROM: overload torque (register 36)."),
        ("servo_protection_time_10ms", "u8", "Servo EEPROM: protection time (register 35), units of 10 ms."),
    ):
        const(key.upper(), ty, str(s[key]), doc)
    const("TILT_LIMIT_DDEG", "i16", str(round(s["tilt_limit_deg"] * 10)), "Tilt from level (0.1 deg) at which torque drops.")
    add("")
    add("// Bus, pins and IMU.")
    const("BUS_BAUD", "u32", str(bus["baud"]), "Servo bus speed.")
    const("SERVO_TURNAROUND_US", "u32", str(bus["servo_turnaround_us"]), "Servo answer delay: a guess until measured.")
    const("UART_TX_GPIO", "u8", str(bus["uart_tx_gpio"]), "Bus UART transmit pin.")
    const("UART_RX_GPIO", "u8", str(bus["uart_rx_gpio"]), "Bus UART receive pin.")
    const("I2C_SDA_GPIO", "u8", str(pins["i2c_sda_gpio"]), "IMU data pin.")
    const("I2C_SCL_GPIO", "u8", str(pins["i2c_scl_gpio"]), "IMU clock pin.")
    const("LED_GPIO", "u8", str(pins["led_gpio"]), "Status LED pin.")
    const("IMU_ADDR", "u8", hex(imu["i2c_addr"]), "IMU bus address.")
    const("IMU_WHO_AM_I", "u8", hex(imu["who_am_i"]), "IMU identity byte.")
    const("IMU_ACCEL_RANGE_G", "u8", str(imu["accel_range_g"]), "Accelerometer full scale.")
    return "\n".join(out) + "\n"


def run(check: bool) -> int:
    text = render()
    if check:
        if not TARGET.exists() or TARGET.read_text() != text:
            print(f"{TARGET.relative_to(REPO)} is stale: run `uv run zancudo codegen` in sim/")
            return 1
        return 0
    TARGET.write_text(text)
    print(f"wrote {TARGET.relative_to(REPO)}")
    return 0
