"""The bus timing budget, computed from params.toml. The page docs/derivations/04-bus-timing.md
works the same numbers by hand; tests/test_timing.py keeps the two together."""

from __future__ import annotations

from dataclasses import dataclass

from .params import params

BITS_PER_BYTE = 10      # start bit, eight data bits, stop bit
OVERHEAD = 6            # FF FF, id, length, instruction or error, checksum
SERVOS = 12


@dataclass
class Budget:
    byte_us: float
    request_bytes: int
    reply_bytes: int
    write_bytes: int
    read_us: float          # request plus twelve answers, with each servo's turnaround
    write_us: float
    cycle_us: float
    period_us: float
    share: float
    one_by_one_us: float    # the same feedback with twelve separate read instructions


def budget(turnaround_us: float | None = None, servos: int = SERVOS) -> Budget:
    bus = params()["bus"]
    turnaround = bus["servo_turnaround_us"] if turnaround_us is None else turnaround_us
    byte_us = BITS_PER_BYTE * 1e6 / bus["baud"]
    request = OVERHEAD + 2 + servos                 # address, length, then the ids
    reply = OVERHEAD + bus["feedback_len"]
    write = OVERHEAD + 2 + servos * 3               # address, item length, then (id, 2 bytes) each
    read_us = request * byte_us + servos * (turnaround + reply * byte_us)
    write_us = write * byte_us
    period = 1e6 / bus["control_hz"]
    one = servos * ((OVERHEAD + 2) * byte_us + turnaround + reply * byte_us)
    return Budget(byte_us, request, reply, write, read_us, write_us, read_us + write_us, period,
                  (read_us + write_us) / period, one)


def run() -> int:
    b = budget()
    print(f"one byte at {params()['bus']['baud']} baud: {b.byte_us:.0f} us")
    print(f"sync read request {b.request_bytes} bytes, each answer {b.reply_bytes} bytes, sync write {b.write_bytes} bytes")
    print(f"read {b.read_us / 1000:.2f} ms + write {b.write_us / 1000:.2f} ms = {b.cycle_us / 1000:.2f} ms "
          f"of a {b.period_us / 1000:.0f} ms period ({b.share:.0%})")
    print(f"the same with twelve separate reads: {(b.one_by_one_us + b.write_us) / 1000:.2f} ms")
    for t in (0, 500, 1000):
        print(f"  with a servo turnaround of {t} us: {budget(t).cycle_us / 1000:.2f} ms")
    print("turnaround is a guess until measured: `zancudo-bus cycle` on the bench, `bus` on the robot")
    return 0
