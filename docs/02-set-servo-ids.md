# Set the servo IDs

Not done yet on real servos: this is the procedure the bench tool was written and tested for
(against a simulated bus, `firmware/zancudo-bus/tests/ops.rs`).

Every servo leaves the factory as ID 1. On a shared wire each needs its own, and the time to
give it one is **before it is screwed into anything**: two servos answering to the same ID talk
over each other, and finding which two means taking the robot apart.

## The map

| Leg | Abduction | Hip pitch | Knee |
| --- | --- | --- | --- |
| front left | 1 | 2 | 3 |
| front right | 4 | 5 | 6 |
| rear left | 7 | 8 | 9 |
| rear right | 10 | 11 | 12 |

It is `[leg] ids` in `hardware/params.toml`.

## Wiring

See [`hardware/schematics/01-bench.png`](../hardware/schematics/01-bench.png). Adapter jumper
on B. **One servo connected at a time.** 12 V into the adapter.

## Procedure

Start with the servo that will be ID 12 and work down, so the servo left at the factory ID is
the last one and never shares the bus with another.

```sh
cd firmware
cargo run -p zancudo-bus -- scan
```

One line should come back: `id 1  model 777 ...`. Model 777 is the STS3215. Note the firmware
version it prints for every servo; servos from different batches can differ, and LeRobot's
notes record trouble with mixed versions.

```sh
cargo run -p zancudo-bus -- set-id 1 12
```

The tool refuses if ID 1 does not answer, or if something already answers on 12. It unlocks the
servo's EEPROM, writes the ID, locks it again and checks that 12 answers and 1 does not.

**Write 12 on the servo now**, on the case and on a flag of tape on its cable. Unplug it. Next
servo: `set-id 1 11`. And so on down to the servo that stays 1 (label it too).

## Then configure each one

With one servo connected, or later with all twelve:

```sh
cargo run -p zancudo-bus -- configure 12      # or: configure all
```

This writes the servo's own protection limits and sets its answer delay to zero
([`derivations/05-current-budget.md`](derivations/05-current-budget.md), layer 2). It prints
what it changed and reads everything back.

## Check

With all twelve labelled, chain any three or four and run `scan`: each must appear once, with
its own ID.

If `scan` reports "answered with a broken packet": two servos on the bus share an ID. Unplug
one at a time until the error goes; the last one unplugged and the ID in the message are the
pair.

## A first measurement for free

`scan` prints each servo's voltage and temperature. If the supply is 12.0 V and a servo says
11.4, that is the drop in the cable and the adapter: worth knowing before the current budget is
trusted.

When there is a logic analyser or a second adapter to listen with, capture one `ping` and one
`scan` and put the bytes in `fixtures/`: today's fixtures are computed from the protocol's
rules, not captured.
