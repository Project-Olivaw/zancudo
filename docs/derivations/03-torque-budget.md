# Torque budget

Is the servo strong enough, with margin, to carry this robot all day? Worked by hand here,
computed by `hardware/cad/checks.py` from the CAD masses (the build fails if a margin is too
thin), and then checked a third way by the simulator.

## Which number on the datasheet

The listing says "30 kg cm". That is the **stall** torque at 12 V: 2.94 N m with the motor
stopped and drawing 2.7 A. A servo held there overheats in seconds. The number a robot can live
on is the **rated** torque, which Feetech gives as 10 kg cm: **0.98 N m** at 0.9 A.

So the rule for this robot: the torque a joint has to hold continuously, and the RMS of what it
produces while walking, stay under 0.98 N m. Stall is only for peaks.

## The load

From `hardware/cad/CAD_REPORT.md`: the robot weighs 1189 g (660 g of it servos). Its weight is

$$W = 1.189 \times 9.81 = 11.66\ \text{N}$$

The CAD puts the centre of mass within 2 mm of the centre, so the feet share the weight evenly.
What changes with the gait is how many feet share it:

| Situation | Feet down | Force per foot |
| --- | --- | --- |
| standing | 4 | 2.92 N |
| walk | 3 | 3.89 N |
| trot | 2 | 5.83 N |

## The lever arms

A vertical force $F$ at the foot loads each joint by $F$ times the horizontal distance from the
joint's axis to the foot, measured across that axis.

**Knee.** Standing at 100 mm, the thigh leans 38.6° forward
([`01-leg-kinematics.md`](01-leg-kinematics.md), example 1). The knee is

$$L_1 \sin 38.62° = 80 \times 0.624 = 49.9\ \text{mm}$$

ahead of the foot. At touchdown in a full stride the foot is 30 mm ahead of its middle position
and the knee moves with the leg; the arm grows by roughly that half stride, to about 80 mm. The
budget uses 79.9 mm as the walking arm.

**Hip pitch.** Standing, the foot is straight under the hip pitch axis: no arm, no torque. At
the ends of a 60 mm stride the arm is 30 mm.

**Abduction.** The foot is 27.5 mm outboard of the abduction axis, always.

## Static torques

| Situation | Knee | Hip pitch | Abduction |
| --- | --- | --- | --- |
| standing on four | $2.92 \times 0.0499 = 0.146$ | 0 | $2.92 \times 0.0275 = 0.080$ |
| walk, three feet | $3.89 \times 0.0799 = 0.311$ | $3.89 \times 0.030 = 0.117$ | 0.107 |
| trot, two feet | $5.83 \times 0.0799 = 0.466$ | $5.83 \times 0.030 = 0.175$ | 0.160 |

All in N m. The worst case is the knee in a trot: **0.466 N m**.

## Margins

- Against the rated torque: $0.98 / 0.466 = 2.10$.
- With a factor of 1.5 for the accelerations of walking (an assumption, not a measurement):
  $0.98 / (0.466 \times 1.5) = 1.40$.
- As a share of stall: $0.466 / 2.94 = 16\ \%$. The roadmap's rule of thumb is 30 % or less.

`build.py` fails if the first is under 2.0, the second under 1.3 or the third over 30 %. That is
what limits `max_step_mm` to 60 and the standing height to 100 mm: a lower stance or a longer
stride lengthens the knee's arm.

## What the simulator adds

The static sum leaves out two things the servo also pays for: its own gear friction, and its own
rotor. The rotor is small but spins 345 times faster than the output, so seen from the output it
weighs like a flywheel of 0.023 kg m² (Rhoban's identification of this servo). A hip swinging
±15° at the trot's rhythm needs roughly 0.4 N m at the ends of each swing just to stop and
restart its own rotor, more than the load on it.

The simulator includes both (`sim/src/zancudo_sim/servo.py`), and reports the RMS of the torque
each motor makes:

| Run (simulated, flat floor) | Worst joint, RMS | Share of rated | Peak |
| --- | --- | --- | --- |
| standing | 0.21 N m (knees, mean) | 21 % | |
| walk at 48 mm/s | 0.46 N m | 47 % | 2.42 N m |
| trot at 144 mm/s | 0.64 N m | 65 % | 2.41 N m |

So the honest margin while trotting is $0.98 / 0.64 = 1.5$, not the 2.1 of the static table.
The peaks touch 82 % of stall for an instant at each touchdown; the firmware's torque limit
(60 % duty) and the motor's own back-EMF set that ceiling.

`sim/tests/test_walk.py` fails if either gait's RMS reaches the rated torque.

## What is not known yet

- The servo's real continuous rating in a closed plastic leg. "Rated" on a datasheet assumes
  free air. The firmware stops at 65 °C whatever the calculation says. `[measure]`: run the
  walk for ten minutes and log the temperatures (`status` prints the hottest).
- The masses. Printed parts are volume times density times an infill guess; the battery's mass
  is from listings of similar packs. `[measure]`: weigh the finished robot and put the number
  in `params.toml`.
- The 1.5 dynamic factor and the simulator's friction values. `[measure]`: the `load` the servos
  report while walking, against the simulator's.
