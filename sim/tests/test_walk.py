"""The firmware's control loop (zancudo-sitl) driving the simulated robot. These are the claims
the README makes about the simulation, measured each time the tests run."""

import numpy as np
import pytest

from zancudo_sim.params import params
from zancudo_sim.sitl import Sitl
from zancudo_sim.walk import measure
from zancudo_sim.world import World

RATED = params()["servo"]["rated_torque_nm"]
STALL = params()["servo"]["stall_torque_nm"]
FUSE = params()["power"]["fuse_a"]


@pytest.fixture(scope="module")
def walk():
    return measure("walk", 48.0, 10.0)


@pytest.fixture(scope="module")
def trot():
    return measure("trot", 140.0, 10.0)


def test_it_does_nothing_until_armed():
    with Sitl() as sitl:
        w = World(sitl)
        out = w.run(1.0, "v 100 0 0")
        assert out["state"] == "off" and not out["torque"]
        assert not w.torque_on
        assert np.allclose(np.array(w.log.torque), 0.0)


def test_it_stands():
    with Sitl() as sitl:
        w = World(sitl)
        out = w.stand_up()
        w.run(1.0, "v 0 0 0")
        assert out["state"] == "armed" and out["mode"] == "active"
        want = (params()["gait"]["stand_height_mm"] + params()["leg"]["foot_radius_mm"]) / 1000
        assert abs(float(w.data.qpos[2]) - want) < 0.006, "hip height within 6 mm"
        assert w.tilt_deg() < 2.0
        assert w.feet_down() == 4 and not w.trunk_on_floor()
        # Standing still must be cheap: well under the rated torque on every joint.
        still = np.array(w.log.torque[-500:])
        assert np.abs(still).max() < 0.5 * RATED


def test_it_walks_forward_a_measured_distance(walk):
    assert walk["fault"] is None and walk["state"] == "armed"
    # 48 mm/s for 10 s is 480 mm. The feet slip a little and the body sways: 75 % to 115 %.
    assert 0.36 < walk["forward_m"] < 0.55, walk["forward_m"]
    assert abs(walk["sideways_m"]) < 0.08
    assert walk["tilt_max_deg"] < 8.0
    assert walk["z_min_m"] > walk["stand_z_m"] - 0.015, "it never drops"


def test_the_walk_stays_under_the_continuous_torque(walk):
    assert walk["rms_nm"].max() < RATED, walk["rms_nm"]
    assert walk["rms_nm"].max() < 0.6 * RATED, "the margin the README quotes for the walk"
    assert walk["peak_nm"].max() < STALL
    assert walk["current_peak_a"] < FUSE


def test_the_trot_moves_and_stays_under_the_continuous_torque(trot):
    assert trot["fault"] is None and trot["state"] == "armed"
    # The open-loop trot loses ground to slip and to servo lag: at least half the command.
    assert trot["forward_m"] > 0.7, trot["forward_m"]
    assert trot["tilt_max_deg"] < 20.0
    assert trot["rms_nm"].max() < RATED, trot["rms_nm"]
    assert trot["current_peak_a"] < FUSE


def test_stop_drops_it_and_silence_sits_it_down():
    with Sitl() as sitl:
        w = World(sitl)
        w.stand_up()
        w.run(1.0, "v 40 0 0")
        out = w.cycle("stop")
        assert not out["torque"] and out["state"] == "off"
        w.run(0.2)
        assert not w.torque_on
    with Sitl() as sitl:
        w = World(sitl)
        w.stand_up()
        w.run(1.0, "v 40 0 0")
        out = w.run(5.0)
        assert out["state"] == "fault" and out["fault"] == "link lost" and not out["torque"]


def test_it_survives_the_whole_latency_range():
    lo, hi = params()["bus"]["latency_range_ms"]
    for latency in (lo, hi):
        r = measure("walk", 48.0, 6.0, latency_ms=latency)
        assert r["fault"] is None
        assert r["forward_m"] > 0.2, (latency, r["forward_m"])
        assert r["rms_nm"].max() < RATED


def test_a_sagging_battery_is_caught():
    with Sitl() as sitl:
        w = World(sitl)
        w.stand_up()
        out = {}
        for _ in range(30):
            out = w.cycle("v 0 0 0", voltage_v=10.0)
        assert out["state"] == "sitting" and out["fault"] == "battery low" and out["torque"]
        for _ in range(80):
            out = w.cycle("v 0 0 0", voltage_v=10.0)
        assert out["state"] == "fault" and not out["torque"]
    with Sitl() as sitl:
        w = World(sitl)
        w.stand_up()
        for _ in range(30):
            out = w.cycle("v 0 0 0", voltage_v=9.4)
        assert out["fault"] == "brown-out" and not out["torque"]
