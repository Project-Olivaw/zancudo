"""Generated files are current, and the generators agree with the hand-worked pages."""

import math

from zancudo_sim import codegen, fixtures, timing
from zancudo_sim.params import links, params


def test_firmware_params_are_current():
    assert codegen.TARGET.read_text() == codegen.render()


def test_fixtures_are_current():
    assert fixtures.TARGET.read_text() == fixtures.render()


def test_checksum_rule_on_a_packet_from_the_protocol_manual():
    # Ping of servo 1: FF FF 01 02 01 FB. The example every STS and Dynamixel 1.0 manual opens with.
    assert fixtures.packet(1, fixtures.PING, []) == [0xFF, 0xFF, 0x01, 0x02, 0x01, 0xFB]


def test_bus_budget_matches_the_derivation():
    b = timing.budget()
    assert (b.request_bytes, b.reply_bytes, b.write_bytes) == (20, 21, 44)
    assert math.isclose(b.byte_us, 10.0)
    # docs/derivations/04-bus-timing.md: 0.20 + 12 * (0.25 + 0.21) + 0.44 = 6.16 ms
    assert math.isclose(b.cycle_us, 6160.0)
    assert b.share < 0.5
    assert math.isclose(timing.budget(0).cycle_us, 3160.0)
    assert b.one_by_one_us > b.read_us


def test_cad_masses_are_sane():
    k, p = links(), params()
    total = k["body"]["mass_g"] + 4 * (k["hip"]["mass_g"] + k["thigh"]["mass_g"] + k["shin"]["mass_g"])
    assert 900 < total < 1600
    assert k["body"]["mass_g"] > 4 * p["servo"]["mass_g"] + p["battery"]["mass_g"]
    assert abs(k["body"]["com_mm"][0]) < 10 and abs(k["body"]["com_mm"][1]) < 10
