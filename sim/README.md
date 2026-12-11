# zancudo-sim

The simulator Zancudo's gait was designed on. MuJoCo, Python, `uv`.

**Everything here is simulated.** No number on this page has been compared with a robot, because
there is no robot yet.

## What is in the loop

```
MuJoCo, 1 kHz                         zancudo-sitl (Rust, the firmware's own code)
  joint angles, speeds ---- as servo ticks, through simulated STS packets ---->  Robot::tick
  servo model  <----------- goal ticks, delayed by the bus latency -----------   safety, gait, IK
```

- **The model** (`model.py`) is generated from `hardware/params.toml` (geometry, joint limits)
  and `hardware/cad/links.toml` (mass, centre of mass and inertia of every link, computed from
  the CAD solids).
- **The servo** (`servo.py`) is a position loop driving a DC motor: torque falls with speed
  along the motor's straight line from stall (2.94 N m) to no-load speed (4.72 rad/s), and the
  firmware's torque limit caps the drive. Rotor inertia and gear friction are in the joints,
  with the values Rhoban's BAM project identified for this servo at 12 V. Backlash is not
  modelled.
- **The bus** is a transport delay on every goal (`latency_ms`, 10 ms, with a range of 5 to
  30 ms for robustness tests), derived in `docs/derivations/04-bus-timing.md`.
- **The controller** is not a Python copy. `firmware/zancudo-sitl` wraps the same
  `zancudo-core` the ESP32 runs, including the packet encoder and parser, and is driven one
  control period at a time over stdin and stdout.

## Results

`uv run zancudo walk`, 20 s on a flat floor with friction 1.0:

| Gait | Commanded | Covered | Largest tilt | Worst joint RMS torque | Current, mean / peak |
| --- | --- | --- | --- | --- | --- |
| walk | 48 mm/s | 51 mm/s (106 %) | 3.4° | 0.46 N m (47 % of rated) | 3.1 / 6.3 A |
| trot | 144 mm/s | 116 mm/s (80 %) | 10.3° | 0.64 N m (65 % of rated) | 4.0 / 7.6 A |
| trot | 80 mm/s | 44 mm/s (55 %) | 11.4° | 0.59 N m (60 % of rated) | 3.7 / 7.0 A |

The walk tracks its command. The trot does not: it is open loop, the servos lag the foot path,
the feet land late and the body pitches. It is here as a baseline, not as a result.

## Tests

`uv run pytest` (about ten seconds):

| Test | Claim |
| --- | --- |
| `test_it_does_nothing_until_armed` | velocity commands alone produce no torque |
| `test_it_stands` | hip height within 6 mm, level, four feet down, belly off the floor |
| `test_it_walks_forward_a_measured_distance` | 0.36 to 0.55 m in 10 s at 48 mm/s, straight, without dropping |
| `test_the_walk_stays_under_the_continuous_torque` | every joint's RMS under 0.98 N m (and under 60 % of it), peak current under the fuse |
| `test_the_trot_moves_and_stays_under_the_continuous_torque` | the same limit for the trot |
| `test_stop_drops_it_and_silence_sits_it_down` | the stop and the link watchdog, end to end |
| `test_it_survives_the_whole_latency_range` | walks at 5 ms and at 30 ms of bus latency |
| `test_a_sagging_battery_is_caught` | sits at 10.0 V, drops torque at 9.4 V |
| `test_model.py` | the model's mass is the CAD's; joints and limits are the firmware's; feet are where the kinematics put them |
| `test_generated.py` | generated firmware constants and protocol fixtures are current; the bus budget matches the derivation |

## Commands

```sh
uv sync
uv run zancudo walk --gait trot --vx 100 --seconds 20 --video out/trot.mp4 --plot out/trot.png
uv run zancudo model          # writes out/zancudo.xml
uv run zancudo timing         # the bus budget
uv run zancudo codegen        # firmware/zancudo-params from params.toml
uv run zancudo fixtures       # fixtures/sts_packets.json
```

## For learning, later

The pieces a reinforcement-learning environment needs are here and separate: the model, the
servo and latency models with their ranges, and the firmware's safety limits. What is missing
is the environment itself (observations, rewards, resets, domain randomisation). The servo
stiffness `sim_kp_nm_per_rad` is the first parameter to fit against a real leg on the bench.
