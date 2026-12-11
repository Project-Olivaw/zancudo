"""The MuJoCo model, generated from hardware/params.toml (geometry, limits, servo constants) and
hardware/cad/links.toml (mass, centre of mass and inertia of each link, from the CAD).

Frames: x forward, y left, z up. The trunk's origin is the body centre on the abduction axes.
Joints are named fl_abd, fl_hip, fl_knee ... in bus order, all zero with the legs straight down,
positive by the right-hand rule about +x (abduction) and +y (hip, knee): the firmware's
convention, so no sign table sits between the two.
"""

from __future__ import annotations

import math

import mujoco

from .params import JOINTS, LEGS, REPO, links, params

TIMESTEP = 0.001


def _mirror(link: dict, fore: float, side: float) -> tuple[list[float], list[float]]:
    """Centre of mass and full inertia (xx yy zz xy xz yz) of a front-left link, mirrored."""
    c = link["com_mm"]
    i = link["inertia_kgm2"]
    com = [fore * c[0] / 1000, side * c[1] / 1000, c[2] / 1000]
    full = [i[0][0], i[1][1], i[2][2], fore * side * i[0][1], fore * i[0][2], side * i[1][2]]
    return com, full


def _inertial(link: dict, fore: float = 1.0, side: float = 1.0) -> str:
    com, full = _mirror(link, fore, side)
    return '<inertial pos="%.6f %.6f %.6f" mass="%.5f" fullinertia="%.4e %.4e %.4e %.4e %.4e %.4e"/>' % (
        *com, link["mass_g"] / 1000, *full)


def _range(lo_hi: list[float], sign: float) -> str:
    lo, hi = (math.radians(v) for v in lo_hi)
    if sign < 0:
        lo, hi = -hi, -lo
    return f"{lo:.5f} {hi:.5f}"


def xml() -> str:
    p, k = params(), links()
    leg, servo, body = p["leg"], p["servo"], p["body"]
    m = lambda mm: mm / 1000  # noqa: E731
    half_x = leg["hip_x_mm"] - 20.0
    half_y = body["half_width_mm"]
    half_z = servo["body_width_mm"] / 2 + body["wall_mm"] + 0.3
    out = [
        '<mujoco model="zancudo">',
        f'  <option timestep="{TIMESTEP}" integrator="implicitfast" cone="elliptic" impratio="10"/>',
        '  <compiler angle="radian" autolimits="true"/>',
        "  <default>",
        f'    <joint armature="{servo["sim_armature_kgm2"]}" frictionloss="{servo["sim_friction_nm"]}"'
        f' damping="{servo["sim_damping_nm_s"]}"/>',
        '    <geom contype="1" conaffinity="0" friction="0.9 0.01 0.001" rgba="0.55 0.6 0.65 1"/>',
        f'    <motor ctrllimited="true" ctrlrange="-{servo["stall_torque_nm"]} {servo["stall_torque_nm"]}"/>',
        "  </default>",
        "  <asset>",
        '    <texture name="grid" type="2d" builtin="checker" rgb1="0.93 0.93 0.93" rgb2="0.85 0.85 0.85" width="256" height="256"/>',
        '    <material name="grid" texture="grid" texrepeat="10 10" reflectance="0.05"/>',
        "  </asset>",
        "  <worldbody>",
        '    <light pos="0 0 2" dir="0 0 -1" diffuse="0.9 0.9 0.9"/>',
        '    <geom name="floor" type="plane" size="5 5 0.1" material="grid" contype="1" conaffinity="1"/>',
        f'    <body name="trunk" pos="0 0 {m(p["gait"]["stand_height_mm"] + leg["foot_radius_mm"]):.4f}">',
        '      <freejoint name="root"/>',
        "      " + _inertial(k["body"]),
        f'      <geom name="trunk" type="box" size="{m(half_x):.4f} {m(half_y):.4f} {m(half_z):.4f}"/>',
        '      <site name="imu" pos="0 0 0"/>',
        '      <camera name="follow" pos="0.25 -0.75 0.25" xyaxes="0.95 0.32 0 -0.08 0.25 0.96" mode="trackcom"/>',
    ]
    for i, name in enumerate(LEGS):
        fore, side = float(p["joints"]["fore"][i]), float(p["joints"]["side"][i])
        y_foot = side * m(leg["foot_offset_y_mm"])
        out += [
            f'      <body name="{name}_hip" pos="{fore * m(leg["hip_x_mm"]):.5f} {side * m(leg["hip_y_mm"]):.5f} 0">',
            f'        <joint name="{name}_abd" axis="1 0 0" range="{_range(leg["abduction_range_deg"], side)}"/>',
            "        " + _inertial(k["hip"], fore, side),
            f'        <geom type="box" size="0.012 0.018 0.022" pos="0 {side * 0.004:.4f} {m(leg["hip_dz_mm"]):.4f}"'
            ' rgba="0.2 0.2 0.22 1" contype="0"/>',
            f'        <body name="{name}_thigh" pos="0 0 {m(leg["hip_dz_mm"]):.5f}">',
            f'          <joint name="{name}_hip" axis="0 1 0" range="{_range(leg["hip_out_range_deg"], -fore)}"/>',
            "          " + _inertial(k["thigh"], fore, side),
            f'          <geom name="{name}_thigh" type="capsule" size="0.012" fromto="0 {y_foot:.4f} 0 0 {y_foot:.4f} {-m(leg["thigh_mm"]):.4f}"'
            ' rgba="0.25 0.28 0.32 1"/>',
            f'          <body name="{name}_shin" pos="0 0 {-m(leg["thigh_mm"]):.5f}">',
            f'            <joint name="{name}_knee" axis="0 1 0" range="{_range(leg["knee_range_deg"], fore)}"/>',
            "            " + _inertial(k["shin"], fore, side),
            f'            <geom type="capsule" size="0.005" fromto="0 {y_foot:.4f} 0 0 {y_foot:.4f} {-m(leg["shin_mm"]):.4f}" contype="0"/>',
            f'            <geom name="{name}_foot" type="sphere" size="{m(leg["foot_radius_mm"]):.4f}"'
            f' pos="0 {y_foot:.4f} {-m(leg["shin_mm"]):.4f}" rgba="0.12 0.12 0.14 1" friction="1.0 0.01 0.001"/>',
            "          </body>",
            "        </body>",
            "      </body>",
        ]
    out += ["    </body>", "  </worldbody>", "  <actuator>"]
    out += [f'    <motor name="{leg_name}_{j}" joint="{leg_name}_{j}"/>' for leg_name in LEGS for j in JOINTS]
    out += ["  </actuator>", "  <sensor>",
            '    <accelerometer name="accel" site="imu"/>', '    <gyro name="gyro" site="imu"/>',
            "  </sensor>", "</mujoco>"]
    return "\n".join(out) + "\n"


def build() -> mujoco.MjModel:
    return mujoco.MjModel.from_xml_string(xml())


def run(print_only: bool) -> int:
    text = xml()
    if print_only:
        print(text)
        return 0
    out = REPO / "sim" / "out"
    out.mkdir(exist_ok=True)
    (out / "zancudo.xml").write_text(text)
    model = build()
    total = float(sum(model.body_mass))
    print(f"wrote sim/out/zancudo.xml: {model.nbody - 1} bodies, {model.nu} actuators, {total * 1000:.0f} g")
    for b in range(1, 5):
        print(f"  {model.body(b).name:10s} {model.body_mass[b] * 1000:7.1f} g")
    return 0
