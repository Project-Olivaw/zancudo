"""The MuJoCo model is the robot of params.toml and the CAD."""

import math

import mujoco
import numpy as np

from zancudo_sim import model
from zancudo_sim.params import joint_names, links, params


def test_mass_matches_the_cad():
    m = model.build()
    k = links()
    cad = k["body"]["mass_g"] + 4 * (k["hip"]["mass_g"] + k["thigh"]["mass_g"] + k["shin"]["mass_g"])
    assert math.isclose(float(sum(m.body_mass)) * 1000, cad, rel_tol=1e-4)


def test_joints_are_in_bus_order_with_the_firmware_limits():
    m = model.build()
    names = [m.joint(i + 1).name for i in range(12)]
    assert names == joint_names()
    leg = params()["leg"]
    fl_hip, rl_hip = m.joint("fl_hip").range, m.joint("rl_hip").range
    assert np.allclose(np.degrees(fl_hip), [-leg["hip_out_range_deg"][1], -leg["hip_out_range_deg"][0]], atol=1e-3)
    assert np.allclose(np.degrees(rl_hip), leg["hip_out_range_deg"], atol=1e-3)
    assert np.allclose(np.degrees(m.joint("fr_knee").range), leg["knee_range_deg"], atol=1e-3)
    assert np.allclose(np.degrees(m.joint("rr_knee").range), [-leg["knee_range_deg"][1], 0.0], atol=1e-3)


def test_feet_are_where_the_firmware_kinematics_put_them():
    """Zero pose: each foot under its hip point, offset outboard, hip_dz - thigh - shin below it."""
    p = params()
    leg = p["leg"]
    m = model.build()
    d = mujoco.MjData(m)
    d.qpos[2] = 0.3
    mujoco.mj_forward(m, d)
    for i, name in enumerate(("fl", "fr", "rl", "rr")):
        fore, side = p["joints"]["fore"][i], p["joints"]["side"][i]
        foot = d.geom_xpos[m.geom(f"{name}_foot").id] * 1000
        want = [fore * leg["hip_x_mm"], side * (leg["hip_y_mm"] + leg["foot_offset_y_mm"]),
                300 + leg["hip_dz_mm"] - leg["thigh_mm"] - leg["shin_mm"]]
        assert np.allclose(foot, want, atol=0.01)


def test_the_standing_pose_is_the_one_in_the_cad_report():
    """Hip pitch 38.62 deg and knee 77.25 deg put the foot 100 mm under the hip point."""
    m = model.build()
    d = mujoco.MjData(m)
    d.qpos[2] = 0.3
    for name, fore in (("fl", 1), ("rr", -1)):
        d.qpos[m.joint(f"{name}_hip").qposadr[0]] = -fore * math.radians(38.62)
        d.qpos[m.joint(f"{name}_knee").qposadr[0]] = fore * math.radians(77.25)
    mujoco.mj_forward(m, d)
    for name in ("fl", "rr"):
        foot = d.geom_xpos[m.geom(f"{name}_foot").id] * 1000
        hip = d.xpos[m.body(f"{name}_hip").id] * 1000
        assert abs(foot[0] - hip[0]) < 0.05 and abs((hip[2] - foot[2]) - 100.0) < 0.05
