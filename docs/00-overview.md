# Overview

**Status: designed and simulated. Not built yet.** No part of Zancudo has been printed, wired or
powered. The firmware compiles for the ESP32 and passes its tests on a computer; it has never
run on the board. Every step below that touches hardware is a plan, written before the
hardware, and each one says what to check.

## What it is

A four-legged robot the size of a shoebox: 363 mm long, 158 mm wide and 174 mm tall when
standing, 1.2 kg (CAD figures). Twelve Feetech STS3215 serial bus servos, three per leg: hip abduction, hip
pitch, knee. An ESP32 runs the gait at 50 Hz and talks to all twelve servos over one wire.

It walks with **calculated** motion: inverse kinematics and parametric foot paths, a walk and a
trot. No keyframes, no learning. It is the platform the roadmap's learned gaits will later run
on, and the bar they have to beat.

## How the pieces fit

```
operator (USB serial) --> ESP32: zancudo-fw
                            |  every 20 ms:
                            |    read 12 servos (position, load, voltage, temperature)
                            |    safety --> gait --> inverse kinematics --> 12 goals
                            v
                      servo bus, 1 Mbit/s, one wire  -->  12 x STS3215
```

| Path | What |
| --- | --- |
| `hardware/params.toml` | every dimension and constant; the CAD, the firmware and the simulator all read it |
| `hardware/cad/` | the CAD, in CadQuery, with its own checks |
| `firmware/` | Rust: protocol, kinematics, gait, safety, the control loop, the ESP32 binary, the bench tool |
| `sim/` | MuJoCo model generated from the same numbers; the firmware's control loop walks in it |
| `docs/derivations/` | the maths, by hand |
| `docs/manual/` | the assembly manual |

## The order of work

The order matters more than usual with bus servos, because two mistakes are expensive: two
servos with the same ID inside an assembled robot, and twelve servos powered for the first time
at once.

1. [Parts](01-parts.md): what to have on the table.
2. [Set the servo IDs](02-set-servo-ids.md): one servo at a time, before any is mounted.
3. [One leg on the bench](03-one-leg-on-the-bench.md): three servos, in the air, at low torque.
4. [Wiring and power](04-wiring-and-power.md): fuse, switch, power board, one chain per leg.
5. [Flash](05-flash.md): the firmware on the ESP32.
6. [Calibrate](06-calibrate.md): every joint's zero.
7. [First stand](07-first-stand.md).
8. [First walk](08-first-walk.md).
9. [Troubleshooting](09-troubleshooting.md).

The assembly itself (printing, screws, which part goes where) is in the
[assembly manual](manual/README.md).

## Safety, in one paragraph

The safe state is all twelve servos with torque off: the robot folds onto its belly from a few
centimetres. It boots in that state. Pressing Enter on the console puts it there from any other
state. It goes there by itself when a servo overloads, overheats, goes silent or reports a
fault, when the battery sags, when it tips past 60°, and (after sitting down first) when the
operator goes quiet for three seconds. Keep fingers out of the knees: a 30 kg cm servo closes a
gap without noticing a finger.
