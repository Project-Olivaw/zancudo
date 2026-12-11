# Zancudo

> A four-legged robot on twelve serial bus servos that walks with calculated motion: inverse
> kinematics and parametric foot paths, no keyframes. Every dimension, the firmware's constants
> and the simulator's model come from one file, and the firmware's own control loop is what
> walks in the simulator.

![Zancudo, from the CAD](docs/manual/img/hero.png)

Part of [Project Olivaw](https://github.com/Project-Olivaw).

**Status: designed and simulated. Not built yet.** Nothing has been printed, wired or powered.
The firmware compiles for the ESP32 and passes its tests on a computer; it has never been
flashed. The numbers below are from the CAD and the simulator. Anything taken from a datasheet
or a listing instead of a part on the table is marked `[measure]` where it lives.

## In numbers

| | | Source |
| --- | --- | --- |
| Size, standing | 363 x 158 x 174 mm | CAD |
| Mass | 1.19 kg | CAD estimate |
| Actuators | 12 x Feetech STS3215 (12 V), 3 per leg: abduction, hip pitch, knee | |
| Controller | ESP32 DevKit V1, 50 Hz, servo bus at 1 Mbit/s | |
| Battery | LiPo 3S 2200 mAh, 15 A fuse | |
| Walk, simulated | 48 mm/s commanded, 51 mm/s covered, 3.4° largest tilt | `sim/` |
| Trot, simulated | 144 mm/s commanded, 116 mm/s covered, 10° largest tilt | `sim/` |
| Worst joint torque, RMS, simulated | 0.46 N m walking, 0.64 N m trotting; the servo is rated 0.98 N m | `sim/` |
| Battery current, simulated | 3.1 A walking, 4.0 A trotting, 7.6 A peak | `sim/` |
| Bus cycle, calculated | 6.2 ms of every 20 ms, on a guessed servo answer delay `[measure]` | `docs/derivations/04` |

## Building one

**[Assembly manual](docs/manual/README.md)** ([PDF](docs/manual/zancudo-assembly-manual.pdf)):
every step with a picture. **[Tutorial video](video/README.md)** (a Remotion project; the
footage slots are empty until there is a robot to film).

Then the guide, in order: [overview](docs/00-overview.md), [parts](docs/01-parts.md),
[set the servo IDs](docs/02-set-servo-ids.md), [one leg on the bench](docs/03-one-leg-on-the-bench.md),
[wiring and power](docs/04-wiring-and-power.md), [flash](docs/05-flash.md),
[calibrate](docs/06-calibrate.md), [first stand](docs/07-first-stand.md),
[first walk](docs/08-first-walk.md), [troubleshooting](docs/09-troubleshooting.md).

## Where things are

| Path | What |
| --- | --- |
| [`hardware/params.toml`](hardware/params.toml) | every dimension and constant, one source of truth |
| [`hardware/bom.md`](hardware/bom.md) | parts: owned, in transit, to buy, to print |
| [`hardware/cad/`](hardware/cad/CAD_REPORT.md) | the CAD in CadQuery (`build.py`), the assembly STEP, STEP and STL per part, the report with its checks |
| [`hardware/schematics/`](hardware/schematics/02-power.png) | wiring diagrams and the script that draws them |
| [`firmware/`](firmware/README.md) | Rust workspace: protocol, kinematics, gait, safety, control loop, ESP32 binary, bench tool |
| [`sim/`](sim/README.md) | MuJoCo model generated from `params.toml`, with the firmware in the loop |
| [`docs/derivations/`](docs/derivations/01-leg-kinematics.md) | the maths by hand: kinematics, foot path, torque, bus timing, current |
| [`docs/papers/`](docs/papers/README.md) | what to read around it |
| [`docs/manual/`](docs/manual/README.md), [`video/`](video/README.md) | assembly manual and tutorial video |
| [`scripts/verify.sh`](scripts/verify.sh) | every check that needs no robot |

## Try it without a robot

```sh
cd sim && uv sync
uv run zancudo walk --gait walk --seconds 20      # the firmware walks in MuJoCo and reports
uv run zancudo walk --gait trot --video out/trot.mp4
uv run zancudo timing                             # the bus budget
uv run pytest

cd ../firmware && cargo test                      # protocol, kinematics, gait, safety, the loop
cargo run -p zancudo-bus -- help                  # the bench tool

cd ../hardware/cad && ./cad.sh                    # rebuild the CAD and its checks
```

## What is and is not known

Known, because a test or a check fails otherwise: the packets match a second implementation
byte for byte; the inverse kinematics return the worked examples; no part touches another
anywhere in the joint travel; the safety machine boots with torque off and a stop always gets
through; in simulation the robot stands, walks a measured distance, and stays under the
servo's continuous torque.

Not known until there is hardware: everything marked `[measure]`. The first five are listed at
the end of [troubleshooting](docs/09-troubleshooting.md). The trot is weak in simulation and
may not survive a real floor without closing the loop.

## Author

Juan Manuel Young Hoyos · [@Youngermaster](https://github.com/Youngermaster)

MIT licence.
