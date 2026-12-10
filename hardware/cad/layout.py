"""Every component of the robot, named and placed: printed parts, reference bodies, fasteners.

An item is a dict: name, shape (in the body frame), kind ("print", "ref", "screw"), part (the
printed part it is a copy of), mass_g, link ("body", or "hip" / "thigh" / "shin" with a leg).
"""
import cadquery as cq

import parts_body as pb
import parts_leg as pl
import refs
from geom import (BAY, BODY, BR, EPS, F, HIP_ANGLE, HIP_DZ, HIP_X, HIP_Y, HOLE_Y, KNEE_ANGLE, L1, L2, LK, P, REAR_ROWS,
                  S, SCREW_HORN, T_THIGH, TOP_ROWS, V, WALL, X_A, X_PLATE, Y_K, Y_P, Y_REAR_P, Y_SHIN_OUT,
                  Y_THIGH_OUT, frame, horn_pattern, mirror, rot_y)

LEGS = {"fl": (1, 1), "fr": (1, -1), "rl": (-1, 1), "rr": (-1, -1)}
PRINT = P["print"]
HORN_G = 3.0                                 # of the servo's 55 g, estimate
M3_G, M2_G, INSERT_G = 0.6, 0.25, 0.35       # per piece, estimates
MATERIAL = {"body": "PETG", "deck": "PETG", "battery_door": "PLA", "hip_bracket": "PETG", "thigh": "PETG",
            "shin": "PETG", "foot": "TPU", "bench_stand": "PETG", "fit_servo": "PETG"}
_cache = {}


def part(name):
    """The printed part `name`, built once (leg parts for FL, in their own frames)."""
    if name not in _cache:
        if name == "battery_door":
            _cache[name], _cache["door_top"] = pb.battery_door()
        elif name == "bench_stand":
            _cache[name], _cache["stand_axis_y"] = pb.bench_stand()
        else:
            _cache[name] = getattr(pb, name, None)() if hasattr(pb, name) else getattr(pl, name)()
    return _cache[name]


def printed_mass(name):
    m = MATERIAL[name]
    return part(name).Volume() / 1000 * PRINT["density_g_cm3"][m] * PRINT["infill_factor"][m]


def item(name, shape, kind, link, mass, part_name=None):
    return {"name": name, "shape": shape, "kind": kind, "link": link, "mass_g": mass, "part": part_name}


def leg_fl(q1=0.0, q2=0.0, q3=0.0):
    """The front left leg at joint angles in degrees (right-hand about x, y, y). Items without suffix."""
    servo, horn = refs.servo_case(), refs.servo_horn()
    hip_loc = cq.Location(V(0, HIP_Y, 0)) * cq.Location(V(0, 0, 0), V(1, 0, 0), q1) * cq.Location(V(0, -HIP_Y, 0))
    thigh_loc = hip_loc * cq.Location(V(HIP_X, 0, HIP_DZ)) * rot_y(q2)
    shin_loc = thigh_loc * cq.Location(V(0, 0, -L1)) * rot_y(q3)
    case_g = S["mass_g"] - HORN_G
    out = []
    fa = frame((X_A, HIP_Y, 0), (0, -1, 0), (1, 0, 0))
    out.append(item("ref_servo_abd", servo.located(fa), "ref", "body", case_g))
    out.append(item("ref_horn_abd", horn.located(hip_loc * fa), "ref", "hip", HORN_G))
    out.append(item("hip_bracket", part("hip_bracket").located(hip_loc), "print", "hip", printed_mass("hip_bracket"), "hip_bracket"))
    fp = frame((HIP_X, Y_P, HIP_DZ), (0, 0, 1), (0, 1, 0))
    out.append(item("ref_servo_hip", servo.located(hip_loc * fp), "ref", "hip", case_g))
    out.append(item("ref_horn_hip", horn.located(thigh_loc * frame((0, Y_P, 0), (0, 0, 1), (0, 1, 0))), "ref", "thigh", HORN_G))
    out.append(item("thigh", part("thigh").located(thigh_loc), "print", "thigh", printed_mass("thigh"), "thigh"))
    fk = frame((0, Y_K, -L1), (0, 0, 1), (0, 1, 0))
    out.append(item("ref_servo_knee", servo.located(thigh_loc * fk), "ref", "thigh", case_g))
    out.append(item("ref_horn_knee", horn.located(shin_loc * frame((0, Y_K, 0), (0, 0, 1), (0, 1, 0))), "ref", "shin", HORN_G))
    out.append(item("shin", part("shin").located(shin_loc), "print", "shin", printed_mass("shin"), "shin"))
    out.append(item("foot", part("foot").located(shin_loc), "print", "shin", printed_mass("foot"), "foot"))
    # fasteners
    engage = LK["horn_engage_mm"]
    for k, (u, v) in enumerate(horn_pattern(), 1):
        seat = (X_PLATE - (BR["plate_mm"] - (SCREW_HORN - engage)), HIP_Y + u, v)
        out.append(item(f"scr6_abd_{k}", refs.screw(seat, (1, 0, 0), 6).located(hip_loc), "screw", "hip", M3_G))
        seat = (u, Y_THIGH_OUT - (T_THIGH - (SCREW_HORN - engage)), v)
        out.append(item(f"scr6_hip_{k}", refs.screw(seat, (0, 1, 0), 6).located(thigh_loc), "screw", "thigh", M3_G))
        seat = (u, Y_SHIN_OUT - ((Y_SHIN_OUT - Y_K - S["horn_span_mm"] / 2) - (8 - engage)), v)
        out.append(item(f"scr8_knee_{k}", refs.screw(seat, (0, 1, 0), 8).located(shin_loc), "screw", "shin", M3_G))
    k = 0
    for ra, rp, rk in zip(REAR_ROWS, REAR_ROWS, TOP_ROWS):
        for sg in (-1, 1):
            k += 1
            out.append(item(f"m2s_abd_{k}", refs.m2_screw((BAY, HIP_Y - ra, sg * HOLE_Y), (-1, 0, 0)), "screw", "body", M2_G))
            seat = (HIP_X + sg * HOLE_Y, Y_REAR_P - BR["wall_mm"], HIP_DZ + rp)
            out.append(item(f"m2s_hip_{k}", refs.m2_screw(seat, (0, -1, 0)).located(hip_loc), "screw", "hip", M2_G))
            seat = (sg * HOLE_Y, Y_THIGH_OUT - F["m2_head_mm"] - 0.1, -L1 + rk)
            out.append(item(f"m2s_knee_{k}", refs.m2_screw(seat, (0, 1, 0)).located(thigh_loc), "screw", "thigh", M2_G))
    out.append(item("scr10_foot", refs.screw((0, pl.FOOT_SCREW_SEAT, -L2), (0, 1, 0), 10).located(shin_loc), "screw", "shin", M3_G))
    out.append(item("ins_foot", refs.insert((0, Y_SHIN_OUT, -L2), (0, -1, 0)).located(shin_loc), "screw", "shin", INSERT_G))
    return out


def stand_angles():
    """FL joint angles of the standing pose: thigh forward, knee folded back, foot under the hip."""
    return 0.0, -HIP_ANGLE, KNEE_ANGLE


def legs(angles=None):
    """All four legs: FL posed, the others mirrored. Names get the leg suffix."""
    out = []
    base = leg_fl(*(angles or stand_angles()))
    for leg, (fore, side) in LEGS.items():
        for it in base:
            stem, _, num = it["name"].rpartition("_") if it["name"][-1].isdigit() else (it["name"], "", "")
            name = f"{stem}_{leg}" + (f"_{num}" if num else "")
            part_name = it["part"]
            if part_name == "hip_bracket":
                part_name = "hip_bracket_a" if fore * side > 0 else "hip_bracket_b"
            out.append({**it, "name": name, "shape": mirror(it["shape"], fore, side), "leg": leg, "part": part_name})
    return out


def body_items():
    b = P["boards"]
    z_top, z_deck, z_under = pb.Z_TOP, pb.Z_DECK, pb.Z_UNDER
    out = [item("body_1", part("body"), "print", "body", printed_mass("body"), "body"),
           item("deck_1", part("deck"), "print", "body", printed_mass("deck"), "deck"),
           item("battery_door_1", part("battery_door"), "print", "body", printed_mass("battery_door"), "battery_door")]
    out.append(item("bat_pack", refs.battery(_cache["door_top"]), "ref", "body", P["battery"]["mass_g"]))
    out.append(item("pcb_esp32", refs.board(pb.ESP32_AT, b["esp32_mm"], z_top + pb.RAIL_H), "ref", "body", b["esp32_mass_g"]))
    (ex, ey), (el, ew, et) = pb.ESP32_AT, b["esp32_mm"]
    out.append(item("blk_esp32_module", refs.board((ex - 8, ey), (26, 16, 3.2), z_top + pb.RAIL_H - 3.2), "ref", "body", 0.0))
    for k, sy in enumerate((-1, 1), 1):
        out.append(item(f"hdr_esp32_{k}", refs.board((ex, ey + sy * 12.7), (38, 2.4, 8.4), z_top + pb.RAIL_H + et), "ref", "body", 0.0))
    out.append(item("pcb_adapter", refs.board(pb.ADAPTER_AT, b["adapter_mm"], z_top + 4.0), "ref", "body", b["adapter_mass_g"]))
    (ax, ay), (hx, hy) = pb.ADAPTER_AT, b["adapter_holes_mm"]
    out.append(item("blk_adapter_term", refs.board((ax - 15, ay), (8, 10, 10), z_top + 5.6), "ref", "body", 0.0))
    out.append(item("blk_adapter_ports", refs.board((ax + 14, ay), (8, 18, 6), z_top + 5.6), "ref", "body", 0.0))
    out.append(item("pcb_buck", refs.board(pb.BUCK_AT, b["buck_mm"][:2] + [1.6], z_top + 1.0), "ref", "body", b["buck_mass_g"]))
    out.append(item("blk_buck_coil", refs.board(pb.BUCK_AT, (7, 7, 3), z_top + 2.6), "ref", "body", 0.0))
    out.append(item("pcb_imu", refs.board(pb.IMU_AT, b["imu_mm"], z_top + 1.0), "ref", "body", b["imu_mass_g"]))
    out.append(item("pcb_power", refs.board(pb.POWER_AT, pb.POWER_MM, z_top + 1.0), "ref", "body", P["boards"]["wiring_mass_g"]))
    px, py = pb.POWER_AT
    out.append(item("blk_power_cap", refs.cyl((px + 14, py, z_top + 2.6), (0, 0, 1), 10.0, 16.0), "ref", "body", 0.0))
    out.append(item("blk_power_fuse", refs.board((px - 8, py), (20, 6, 8), z_top + 2.6), "ref", "body", 0.0))
    out.append(item("swt_rocker", refs.box(18.0, 38.0, pb.HW - 12.0, pb.HW + 2.0, -6.5, 6.5), "ref", "body", 0.0))
    k = 0
    for sx in (-1, 1):
        for sy in (-1, 1):
            k += 1
            p = (sx * pb.PX, sy * pb.PY)
            out.append(item(f"scr8_deck_{k}", refs.screw((*p, z_top), (0, 0, 1), 8), "screw", "body", M3_G))
            out.append(item(f"ins_deck_{k}", refs.insert((*p, z_deck), (0, 0, -1)), "screw", "body", INSERT_G))
            q = (ax + sx * hx / 2, ay + sy * hy / 2, z_top + 4.0 + b["adapter_mm"][2])
            out.append(item(f"m2s_adapter_{k}", refs.m2_screw(q, (0, 0, 1)), "screw", "body", M2_G))
    for k, sy in enumerate((-1, 1), 1):
        p = (0, sy * pb.DOOR_Y)
        out.append(item(f"scr8_door_{k}", refs.screw((*p, z_under - BODY["door_mm"]), (0, 0, -1), 8), "screw", "body", M3_G))
        out.append(item(f"ins_door_{k}", refs.insert((*p, z_under), (0, 0, 1)), "screw", "body", INSERT_G))
    return out


def bench_items():
    """The one-leg stand with one leg hanging from it, and the fit test beside it. Own frame:
    the stand's servo seat is the FL seat moved so its axis is at y = stand_axis_y."""
    stand = part("bench_stand")
    dy = _cache["stand_axis_y"] - HIP_Y
    out = [item("bench_stand_1", stand, "print", "bench", printed_mass("bench_stand"), "bench_stand")]
    for it in leg_fl(0.0, -25.0, 50.0):
        out.append({**it, "name": it["name"] + "_bench", "shape": it["shape"].moved(cq.Location(V(0, dy, 0)))})
    fit = part("fit_servo").moved(cq.Location(V(X_A - 20, -110, -P["stand"]["axis_height_mm"])))
    out.append(item("fit_servo_1", fit, "print", "bench", printed_mass("fit_servo"), "fit_servo"))
    return out


__all__ = ["LEGS", "MATERIAL", "part", "printed_mass", "leg_fl", "legs", "body_items", "bench_items", "stand_angles", "EPS", "WALL"]
