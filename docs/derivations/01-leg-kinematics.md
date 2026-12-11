# Leg kinematics, by hand

What `firmware/zancudo-kin` implements. The two worked examples at the end are tests in that
crate (`standing_pose_matches_the_derivation`, `offset_foot_matches_the_derivation`).

## The leg

Three servos in series:

1. **Abduction.** Axis along the body's x axis. Swings the whole leg sideways.
2. **Hip pitch.** Axis along y, carried by the abduction servo. Swings the thigh forward and back.
3. **Knee.** Axis along y, carried by the thigh.

Leg frame: x forward, y left, z up, origin at the **hip point**: where the abduction axis crosses
the plane of the hip bracket. All angles are right-hand rotations (abduction about +x, hip and
knee about +y) and all are zero with the leg hanging straight down.

Four lengths, from `hardware/params.toml`:

| Symbol | Key | Value | What |
| --- | --- | --- | --- |
| $h$ | `hip_dz_mm` | 25 mm | hip pitch axis above the abduction axis |
| $d$ | `foot_offset_y_mm` | 27.5 mm | the leg's plane, outboard of the abduction axis |
| $L_1$ | `thigh_mm` | 80 mm | hip pitch axis to knee axis |
| $L_2$ | `shin_mm` | 80 mm | knee axis to the centre of the foot ball |

The hip pitch axis sits *above* the abduction axis ($h > 0$) so that the screws of the abduction
horn stay reachable with the hip servo in place. That is a mechanical choice; the maths only has
to carry the extra term.

For a right leg $d$ is negative: write $d = s\,d_0$ with $s = +1$ left, $-1$ right.

## Forward kinematics

Start with the abduction at zero and work in the leg's own plane, which is then vertical at
$y = d$. In that plane, with $u$ forward and $v$ up, measured from the abduction axis:

$$u = -L_1 \sin q_2 - L_2 \sin(q_2 + q_3)$$

$$v = h - L_1 \cos q_2 - L_2 \cos(q_2 + q_3)$$

Signs: a positive rotation about +y takes the downward direction $-z$ towards $-x$. So a positive
hip angle swings the thigh **backwards**, and a front leg standing with its thigh forward has a
negative $q_2$.

Now rotate that plane about the x axis by the abduction angle $q_1$. A point at $(y, z) = (d, v)$
goes to:

$$x = u, \qquad y = d \cos q_1 - v \sin q_1, \qquad z = d \sin q_1 + v \cos q_1$$

Check: all angles zero gives $(0,\ d,\ h - L_1 - L_2) = (0,\ 27.5,\ -135)$. The foot is under the
leg plane, 135 mm below the abduction axis.

## Inverse kinematics

Given a foot position $(x, y, z)$, find $q_1, q_2, q_3$.

**Abduction.** Look along the x axis. The rotation does not change distances from the axis, so

$$y^2 + z^2 = d^2 + v^2 \quad\Rightarrow\quad v = -\sqrt{y^2 + z^2 - d^2}$$

The negative root: the foot is below the hip. If $y^2 + z^2 \le d^2$ the foot would be inside the
hip and there is no solution (`Unreachable::InsideHip`).

The point $(d, v)$ rotated by $q_1$ is $(y, z)$, so $q_1$ is the difference of their directions:

$$q_1 = \operatorname{atan2}(z, y) - \operatorname{atan2}(v, d)$$

**Hip pitch and knee.** In the leg plane, measured from the hip pitch axis, the foot is at
$(x,\ z_s)$ with $z_s = v - h$. That is a two-link arm. Its squared reach:

$$D^2 = x^2 + z_s^2 = L_1^2 + L_2^2 + 2 L_1 L_2 \cos q_3$$

(the law of cosines, with $q_3$ the angle the shin makes with the thigh's extension), so

$$\cos q_3 = \frac{D^2 - L_1^2 - L_2^2}{2 L_1 L_2}$$

A value above 1 means the foot is further than the straight leg reaches (`TooFar`); below $-1$,
closer than the folded leg (`TooClose`, only possible when the links differ).

There are two solutions, knee forward or knee back. Zancudo's knees fold so the feet point
outwards along the body: a front leg has its thigh forward and its shin sweeping back
($q_3 > 0$), a rear leg is the mirror image ($q_3 < 0$). With $f = +1$ for front legs and $-1$ for
rear legs:

$$q_3 = f \arccos\!\left(\frac{D^2 - L_1^2 - L_2^2}{2 L_1 L_2}\right)$$

The hip angle is the direction of the foot minus the angle the folded shin adds:

$$q_2 = \operatorname{atan2}(-x,\ -z_s) - \operatorname{atan2}(L_2 \sin q_3,\ L_1 + L_2 \cos q_3)$$

The first term is the angle of the line from hip to foot, measured the same way as $q_2$ (zero
straight down, positive towards $-x$). The second is the angle between that line and the thigh.

## Reach and limits

`zancudo_kin::solve` wraps the formulas so the firmware always gets a usable answer:

- A target further than `reach_fraction` (0.98) of $L_1 + L_2$ is pulled along the line to the hip
  pitch axis until it is at that distance. The leg never straightens completely: at full
  extension the knee has no leverage and the solution flips with noise.
- Each angle is clamped to its travel. The travel is written once, in each leg's "outward"
  sense, and mapped to that leg's signs: abduction $\pm 20°$, hip 0 to 95° away from the body,
  knee 0 to 120° folded. The CAD checks that no part touches another anywhere inside those
  ranges (`hardware/cad/CAD_REPORT.md`).
- A target inside the hip, or one that is not a number, is refused. The control loop then keeps
  the previous angles.

## Worked example 1: standing

Foot directly under the hip point, 100 mm down: $(0,\ 27.5,\ -100)$ on a front left leg.

- $v = -\sqrt{27.5^2 + 100^2 - 27.5^2} = -100$
- $q_1 = \operatorname{atan2}(-100, 27.5) - \operatorname{atan2}(-100, 27.5) = 0$
- $z_s = -100 - 25 = -125$, $D = 125$
- $\cos q_3 = (15625 - 12800) / 12800 = 0.2207$, so $q_3 = 77.25°$
- $q_2 = \operatorname{atan2}(0, 125) - \operatorname{atan2}(80 \sin 77.25°,\ 80 + 80 \cos 77.25°) = 0 - 38.62° = -38.62°$

With equal links the second term is always half the knee angle. The thigh leans 38.6° forward
and the knee is 49.9 mm ahead of the foot: the lever arm the knee servo holds the robot on.

## Worked example 2: foot ahead and outboard

$(30,\ 47.5,\ -90)$: 30 mm ahead, 20 mm further out, 90 mm down.

- $y^2 + z^2 = 10356.25$, so $v = -\sqrt{10356.25 - 756.25} = -97.98$
- $q_1 = \operatorname{atan2}(-90, 47.5) - \operatorname{atan2}(-97.98, 27.5) = -62.18° - (-74.32°) = 12.15°$
- $z_s = -97.98 - 25 = -122.98$, $D = \sqrt{900 + 15124} = 126.59$
- $\cos q_3 = (16024 - 12800)/12800 = 0.2519$, so $q_3 = 75.41°$
- $q_2 = \operatorname{atan2}(-30, 122.98) - 37.71° = -13.71° - 37.71° = -51.41°$

Putting the three angles back through the forward kinematics returns the foot to within 0.01 mm
(`forward_of_inverse_is_the_identity_over_the_workspace` does this for about 3000 points on all
four legs).

## From angles to servo ticks

A servo counts 4096 ticks per turn. With the horn fitted so that 2048 is "leg straight down":

$$\text{ticks} = 2048 + \sigma \cdot q \cdot \frac{4096}{2\pi}$$

$\sigma = \pm 1$ is the servo's direction against the joint's, one per servo
(`[joints]` in `params.toml`). The table there assumes the tick count grows counter-clockwise
seen from the horn. That is `[measure]`: `docs/03-one-leg-on-the-bench.md` checks it with one
command before any leg is assembled.
