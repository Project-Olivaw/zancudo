# Bus timing budget

Twelve servos share one wire. Only one device may talk at a time, and every byte takes time.
How long is one round of "read all twelve, command all twelve", and does it fit in a control
period?

## One byte

The bus runs at 1 000 000 bit/s. A byte on a UART is a start bit, eight data bits and a stop
bit: ten bits.

$$t_{byte} = \frac{10}{1\,000\,000} = 10\ \mu\text{s}$$

## One packet

Every packet has six bytes of framing around its payload: `FF FF`, the ID, a length, an
instruction (or, in an answer, the servo's error byte), and a checksum at the end.

| Packet | Payload | Bytes | Time |
| --- | --- | --- | --- |
| sync read request | address, length, 12 IDs | $6 + 2 + 12 = 20$ | 0.20 ms |
| one servo's answer | the feedback block, registers 56 to 70 | $6 + 15 = 21$ | 0.21 ms |
| sync write of 12 goal positions | address, item length, 12 × (ID + 2 bytes) | $6 + 2 + 36 = 44$ | 0.44 ms |

The feedback block is position, speed, load, voltage, temperature, status, moving and current:
everything the safety checks need, in one read.

## One cycle

1. The controller sends the sync read request: 0.20 ms.
2. Each servo answers in the order it was named. Before it answers it waits: the bus has to turn
   round, and the servo has its own delay. Call that $t_{turn}$.
3. The controller computes (well under a millisecond on the ESP32).
4. The controller sends the goals: 0.44 ms. Sync write gets no answer.

$$t_{cycle} = 0.20 + 12\,(t_{turn} + 0.21) + 0.44\ \text{ms}$$

$t_{turn}$ is the unknown. The servo has a register for it (7, "return delay", in units of
2 µs); the factory value is 250, which is 500 µs, and `zancudo-bus configure` sets it to 0.
What remains with the register at 0 is not in any document found: `params.toml` carries a guess
of 250 µs. `[measure]`

| $t_{turn}$ | Cycle | Share of a 20 ms period |
| --- | --- | --- |
| 0 (bytes alone) | 3.16 ms | 16 % |
| 250 µs (the guess) | **6.16 ms** | 31 % |
| 500 µs (register 7 left at the factory value) | 9.16 ms | 46 % |
| 1000 µs | 15.16 ms | 76 % |

So 50 Hz fits with room to spare if the guess is near, and still fits if the servos are left
unconfigured. 100 Hz (10 ms) would fit only with the return delay at 0 and a turnaround under
about 500 µs. The firmware runs at 50 Hz and gives the read 12 ms before it goes on without the
servos that have not answered; a servo silent for five cycles in a row is a fault.

`uv run zancudo timing` (in `sim/`) prints this table from `params.toml`, and
`sim/tests/test_generated.py` holds the 6.16 ms and 3.16 ms figures to this page.

### Why sync read

Asking the servos one at a time costs a request per servo: $12 \times (0.08 + t_{turn} + 0.21)$
instead of $0.20 + 12 \times (t_{turn} + 0.21)$, which is 0.76 ms more. The saving is small.
The better reason is on the controller's side: one request, then one uninterrupted stream of
252 bytes to receive, instead of twelve turn-rounds to get right.

## From bus time to latency

What matters for control is the delay from a measurement to the motion it causes:

| Piece | Time | Source |
| --- | --- | --- |
| reading all twelve (the last servo's answer is the freshest) | up to 5.7 ms | above, with the guess |
| computing and sending the goals | 0.5 ms | above |
| the servo acting on a goal it has received | 5.6 ms | Rhoban BAM's identified `command_delay` for this servo at 12 V |

About 10 ms, on top of the control period itself (a goal is held for 20 ms, which the simulator
has anyway because it runs the controller at 50 Hz). The simulator delays every goal by
`latency_ms = 10` and the tests run the walk at both ends of `latency_range_ms = [5, 30]`
(`test_it_survives_the_whole_latency_range`). A learning run should randomise over that range.

## Measuring it

Two measurements replace the guess, and both tools exist:

1. **On the bench, through USB:** `zancudo-bus cycle 200` times 200 sync reads and prints
   minimum, mean and maximum, the time the bytes alone take, and what is left per servo. USB
   adds its own latency (the adapter's chip batches bytes), so this is an upper bound.
2. **On the robot:** the firmware times every read with the ESP32's microsecond clock. The
   console command `bus` prints minimum, mean and maximum since the last time it was asked, and
   counts short cycles, checksum failures and overruns.

Put the mean of the second into `servo_turnaround_us` (subtract the 2.72 ms of bytes, divide
by 12) and `latency_ms` in `params.toml`, and say so in this page.
