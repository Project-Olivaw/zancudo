"""Byte-exact STS packets, written by a second implementation of the protocol.

This module follows Feetech's own Python SDK (`scservo_sdk/protocol_packet_handler.py`: header
FF FF, id, length = parameters + 2, instruction, parameters, checksum = ~sum & 0xFF; sync write
length = (item + 1) * count + 4; little-endian words) without sharing a line with the Rust crate.
`firmware/zancudo-sts/tests/fixtures.rs` asserts the Rust encoder produces the same bytes.

The packets are computed, not captured from a servo: a capture from the real bus belongs here as
soon as there is one (docs/02-set-servo-ids.md says how to take it).
"""

from __future__ import annotations

import json

from .params import REPO

TARGET = REPO / "fixtures" / "sts_packets.json"

PING, READ, WRITE, REG_WRITE, ACTION, SYNC_READ, SYNC_WRITE = 0x01, 0x02, 0x03, 0x04, 0x05, 0x82, 0x83
BROADCAST = 0xFE


def packet(servo_id: int, instruction: int, parameters: list[int]) -> list[int]:
    body = [servo_id, len(parameters) + 2, instruction, *parameters]
    return [0xFF, 0xFF, *body, (~sum(body)) & 0xFF]


def word(value: int) -> list[int]:
    return [value & 0xFF, (value >> 8) & 0xFF]


def sign_magnitude(value: int, bit: int) -> int:
    return (-value) | (1 << bit) if value < 0 else value


def status(servo_id: int, error: int, parameters: list[int]) -> list[int]:
    body = [servo_id, len(parameters) + 2, error, *parameters]
    return [0xFF, 0xFF, *body, (~sum(body)) & 0xFF]


def cases() -> list[dict]:
    ids = list(range(1, 13))
    ticks = [2048, 1608, 2927, 2048, 2488, 1169, 2048, 2488, 1169, 2048, 1608, 2927]
    sync_positions = [42, 2]
    for i, t in zip(ids, ticks, strict=True):
        sync_positions += [i, *word(t)]
    feedback = [*word(2047), *word(sign_magnitude(-120, 15)), *word(sign_magnitude(-312, 10)), 118, 31, 0, 0, 1, 0, 0,
                *word(sign_magnitude(45, 15))]
    out = [
        {"name": "ping_1", "kind": "ping", "id": 1, "bytes": packet(1, PING, [])},
        {"name": "read_position_3", "kind": "read", "id": 3, "addr": 56, "len": 2, "bytes": packet(3, READ, [56, 2])},
        {"name": "write_id_1_to_7", "kind": "write", "id": 1, "addr": 5, "data": [7], "bytes": packet(1, WRITE, [5, 7])},
        {"name": "unlock_eeprom_1", "kind": "write", "id": 1, "addr": 55, "data": [0], "bytes": packet(1, WRITE, [55, 0])},
        {"name": "torque_off_all", "kind": "write", "id": BROADCAST, "addr": 40, "data": [0],
         "bytes": packet(BROADCAST, WRITE, [40, 0])},
        {"name": "centre_calibration_5", "kind": "write", "id": 5, "addr": 40, "data": [128], "bytes": packet(5, WRITE, [40, 128])},
        {"name": "goal_2_to_3000", "kind": "write", "id": 2, "addr": 42, "data": word(3000), "bytes": packet(2, WRITE, [42, *word(3000)])},
        {"name": "reg_write_goal_4", "kind": "reg_write", "id": 4, "addr": 42, "data": word(1024),
         "bytes": packet(4, REG_WRITE, [42, *word(1024)])},
        {"name": "action_all", "kind": "action", "id": BROADCAST, "bytes": packet(BROADCAST, ACTION, [])},
        {"name": "sync_read_feedback_12", "kind": "sync_read", "addr": 56, "len": 15, "ids": ids,
         "bytes": packet(BROADCAST, SYNC_READ, [56, 15, *ids])},
        {"name": "sync_write_positions_12", "kind": "sync_write_positions", "ids": ids, "ticks": ticks,
         "bytes": packet(BROADCAST, SYNC_WRITE, sync_positions)},
        {"name": "status_feedback_9", "kind": "status_feedback", "id": 9, "error": 0, "bytes": status(9, 0, feedback),
         "expect": {"position_ticks": 2047, "speed_ticks_s": -120, "load_permille": -312, "voltage_dv": 118,
                    "temperature_c": 31, "status": 0, "moving": True, "current_raw": 45}},
        {"name": "status_ping_overheat_6", "kind": "status", "id": 6, "error": 4, "params": [], "bytes": status(6, 4, [])},
    ]
    return out


def render() -> str:
    note = ("Computed by sim/src/zancudo_sim/fixtures.py from the packet rules of Feetech's SDK. "
            "Not captured from a servo. Do not edit: run `uv run zancudo fixtures` in sim/.")
    return json.dumps({"note": note, "cases": cases()}, indent=1) + "\n"


def run(check: bool) -> int:
    text = render()
    if check:
        if not TARGET.exists() or TARGET.read_text() != text:
            print("fixtures/sts_packets.json is stale: run `uv run zancudo fixtures` in sim/")
            return 1
        return 0
    TARGET.parent.mkdir(exist_ok=True)
    TARGET.write_text(text)
    print(f"wrote {TARGET.relative_to(REPO)}")
    return 0
