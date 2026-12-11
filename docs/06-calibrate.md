# Calibrate

Not done yet: a plan. Calibration here means one thing: every servo reads 2048 when its joint is
at the kinematics' zero, **the leg straight down**. The firmware has no other trim; the offset
lives in the servo.

## Why not just fit the horn carefully

The output spline has 25 teeth: a horn can only go on every 14.4°. The nearest tooth can leave
the joint up to 7° from where the kinematics think it is, and 7° at the hip moves the foot
20 mm.

## Procedure

Per leg, with the robot on its back or the leg on the stand, battery on, torque **off**
(`status` says `Off`; the LED blinks slowly).

1. Set the joint to its zero by hand, against a reference:
   - **Abduction:** the hip bracket's plate square to the body's end wall. A small square or
     the edge of a ruler across both brackets of a pair.
   - **Hip pitch:** the thigh pointing straight down from the body: its long edge parallel to
     the bracket's vertical edge.
   - **Knee:** thigh and shin in one straight line. Lay a ruler along both.
2. Read it: `cargo run -p zancudo-bus -- read ID` (adapter on USB, jumper B, in place of the
   ESP32's adapter, or use the bench adapter on the spare header with the robot's adapter
   unplugged: two masters on one bus do not work).
3. If it reads within about 30 ticks of 2048, the horn is on the right tooth. Store the exact
   zero:

   ```sh
   cargo run -p zancudo-bus -- centre ID
   ```

   The servo now reads 2048 exactly where it stands (it stores an offset in its EEPROM; this is
   the "128 to the torque switch" calibration of Feetech's own tools).
4. If it reads more than about 80 ticks off, the horn is a tooth out: take the horn screw out,
   lift the horn, turn the joint to zero, refit. Then step 3.

Do all twelve. Write the readings before centring in a table: if they are all off the same way,
the reference was off, not the servos.

## Check

With every joint at zero the robot is a table with straight legs. Feet under hips, all four
shins parallel.

Then one joint at a time, torque off, by hand: move to each end of the travel and `read`:

| Joint | Travel | Ticks at the ends (front left; other legs mirror) |
| --- | --- | --- |
| abduction | -20° to +20° | 1820 to 2276 |
| hip pitch | 0 to 95° forward | 2048 down to 967 |
| knee | 0 to 120° folded | 2048 up to 3413 |

The firmware never commands outside these. If a joint cannot reach an end by hand, something
is in the way; find it now.

## What is assumed

That the `centre` command behaves on the STS3215 as on Feetech's other STS servos: it is their
SDK's `CalibrationOfs`, exercised here only against the simulated servo. `[measure]` After the
first `centre`, power-cycle the servo and `read` again: it must still say 2048.
