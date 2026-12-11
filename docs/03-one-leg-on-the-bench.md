# One leg on the bench

Not done yet: a plan. One leg, three servos, hanging in the air from the printed stand, at 30 %
torque, before four legs and a battery are involved. This is where the assumptions about the
servo get checked while a mistake is still cheap.

## Set up

1. Build one leg as far as the manual's "one leg" chapter: the abduction servo on the
   `bench_stand` instead of the body, then hip bracket, hip servo, thigh, knee servo, shin, foot.
2. Clamp or screw the stand to the bench. The leg hangs free with the foot about 30 mm above the
   table.
3. Chain the three servos, adapter on USB (jumper B), 12 V in.
4. `cargo run -p zancudo-bus -- scan 3` shows IDs 1, 2, 3.

Keep one hand on the supply's switch the first time anything moves.

## Check 1: which way is positive

The firmware assumes a servo's tick count grows when its horn turns **counter-clockwise, seen
from the horn side**. Nothing confirms that for this servo. `[measure]`

```sh
cargo run -p zancudo-bus -- jog 1 10
```

The servo turns 10° slowly at low torque and releases. The tool prints the ticks before and
after; they grow by about 114. Watch the horn:

- Counter-clockwise seen from the horn: the assumption holds.
- Clockwise: flip every sign in `[joints]` of `hardware/params.toml` (`abduction_sign`,
  `hip_sign`, `knee_sign`), run `uv run zancudo codegen` in `sim/`, and rebuild.

Then check each joint of this leg against the convention the kinematics use:

| Command | The front left leg should |
| --- | --- |
| `jog 1 10` | swing outwards (foot away from where the body would be) |
| `jog 2 -10` | swing its thigh forward |
| `jog 3 10` | fold its knee (foot moves back and up) |

If one joint goes the other way and the others are right, flip only that leg's entry in that
joint's sign list.

## Check 2: the zero

With torque off the leg hangs. Straight down should read near 2048 on all three
(`zancudo-bus read 2`). If the horn went on a spline tooth off, the reading is 2048 ± 164
(4096 / 25 teeth); refit the horn. Small errors are removed in [calibration](06-calibrate.md).

## Check 3: the foot path

```sh
cargo run -p zancudo-bus -- leg fl 3
```

The leg gathers itself, then traces the trot's foot path three times, slowly (3 s per cycle),
with a 40 mm stride at the standing height, and releases. The tool prints the largest load each
joint reported, the hottest servo and the lowest supply voltage.

What to look for:

- The foot moves back in a straight level line, lifts, comes forward and lands. No jerk at
  lift-off or touchdown.
- Nothing touches: thigh against hip bracket, cable against anything.
- Loads well under 300 per mille in the air. A joint near the limit with no load on it is
  binding: loosen, find the rub.
- The cables have slack at both ends of every joint's travel. Move each joint by hand through
  its whole range with torque off: abduction ±20°, hip 0 to 95° forward, knee 0 to 120°.

## Check 4: how long the bus takes

```sh
cargo run -p zancudo-bus -- cycle 200 1 2 3
```

Write down the mean and the "left over per servo". It is the first measurement of the number
the whole timing budget rests on
([`derivations/04-bus-timing.md`](derivations/04-bus-timing.md)).

## Check 5: push back

Run `leg fl 3` again and, during the stance part of the path, press up on the foot with a
finger. The loads the tool prints at the end should be visibly higher than in check 3 and still
under the bench limit of 300 per mille, and no servo should report a fault. Pressing hard
enough to stall the leg is safe at this torque: it gives, and carries on when released.

Holding the robot's real share of weight (about 600 g per foot in a trot, 0.47 N m at the knee
by the torque budget) is not tested here: the bench limit is deliberately below it. That test
is the [first stand](07-first-stand.md).

## Done when

- [ ] all three joints turn the way the table says
- [ ] the leg traces the path without touching anything
- [ ] no servo reported a fault and none got warm
- [ ] the bus cycle time is written down

Only then build the other three legs.
