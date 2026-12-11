# First walk

Not done yet: a plan, and a set of predictions from the simulator to compare against.

## Feet in the air first

Belly on a box, legs free. `arm`, wait for it to stand, then:

```
v 30 0 0
```

repeated once or twice a second. The **walk** is the default gait. One foot at a time lifts
28 mm, swings forward and comes back along a level line; the order is rear left, front left,
rear right, front right. All four feet also drift from side to side together: that is the
body's sway, 22 mm each way.

`v 0 0 0`: the feet finish their step and stop together. Enter.

## On the floor

A hard, flat floor with some grip. The cable held up and behind. Start slow:

```
arm
v 20 0 0     (repeated)
```

Then 30, then 48. What the simulator predicts for the walk at 48 mm/s:

| Quantity | Simulated |
| --- | --- |
| distance in 20 s | 1.0 m (the command asks for 0.96 m) |
| largest tilt | 3.4° |
| drift sideways in 20 s | under 20 mm |
| battery current | 3.1 A mean, 6.3 A peak |
| worst joint, RMS torque | 0.46 N m, 47 % of rated |

Measure the distance with a tape and a stopwatch. The real number will be lower: the simulated
feet have a friction coefficient of 1.0 and the simulated servos have no backlash.

Things to try, one at a time, sending Enter and re-arming between changes if in doubt:

- `v 0 0 20`: turn on the spot.
- `v 0 20 0`: sidestep.
- `h 90` then walk: a lower stance loads the knees more.

## The sway is the first thing to tune

If it tips towards the lifted foot, the sway is too small; if it rocks like a boat, too large.
It is `sway_mm.walk` in `hardware/params.toml` (22 mm, a geometric first guess). Change it,
`uv run zancudo codegen` in `sim/`, run the simulator's tests, flash.

## The trot

```
v 0 0 0
trot
v 60 0 0     (repeated)
```

The gait changes once the robot stands still. Diagonal pairs move together, 0.8 s per cycle.
The simulator is honest about this one: open loop, it covers 55 % of the commanded distance at
80 mm/s and 80 % at 144 mm/s, and the body pitches up to 11°, because the servos lag the foot
path and the feet land late. It stays on its feet in simulation. On the real floor it may not.
Have a hand under the belly the first time.

Simulated, trot at 144 mm/s: 4.0 A mean, 7.6 A peak; worst joint RMS 0.64 N m (65 % of rated).

## Write down

For each run: gait, command, distance, time, `status` at the end (voltage, hottest servo,
largest load), `bus` (mean and maximum read time, short cycles), and what it looked like. Ten
minutes of walking with temperatures every minute is the measurement the whole design waits
for.

A video of the first walk, with the measured speed next to the simulated one, is the evidence
the roadmap asks for.

## What comes after

The gait is open loop. The things that would improve it, roughly in order: tune the sway and
the step height; feed the commanded joint speed forward to the servos so they lag less; use the
IMU to hold the body level; use the servos' load to detect touchdown. Then the learned gaits of
the next roadmap project, on the same firmware interface and the same simulator.
