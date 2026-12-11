# The foot's path, by hand

What `firmware/zancudo-gait` implements. No keyframes: every foot position is a function of the
gait's phase and the velocity command.

## Phase

One number runs the whole gait: the cycle phase $\phi \in [0, 1)$, advancing by
$\Delta t / T$ per control period ($T$ is the gait's period). Each leg has an offset $\phi_i$,
the phase at which it touches down. Its own phase is

$$p_i = (\phi - \phi_i) \bmod 1$$

For the first fraction $\beta$ of its cycle (the **duty factor**) the foot is on the ground:
stance. For the rest it is in the air: swing.

| Gait | $T$ | $\beta$ | Offsets FL, FR, RL, RR | Feet in the air |
| --- | --- | --- | --- | --- |
| walk | 1.6 s | 0.80 | 0.5, 0, 0.25, 0.75 | one at a time |
| trot | 0.8 s | 0.55 | 0, 0.5, 0.5, 0 | a diagonal pair |

In the walk each swing lasts $1 - \beta = 0.2$ of the cycle and the four offsets are a quarter
apart, so swings never overlap. The order of lift-off is rear left, front left, rear right,
front right: a lateral-sequence walk, the one most four-legged animals use at low speed.

## Stance: the ground moves backwards

A foot on the ground must not slide. Seen from the body, the ground moves backwards at the body's
speed, so the stance foot does too, in a straight line at constant speed. Over one stance the
foot covers one **stride**:

$$\vec{S} = \vec{v}_{foot} \cdot \beta T$$

Write the foot's place along the stride as $a \in [-\tfrac12, \tfrac12]$, in strides, measured
from the middle. Touchdown is at $+\tfrac12$ (ahead), lift-off at $-\tfrac12$:

$$a_{stance}(p) = \tfrac12 - \frac{p}{\beta}$$

Turning adds a rotation to the ground's motion. A foot whose nominal place in the body frame is
$(r_x, r_y)$ sees the ground move with

$$v_x = V_x - \omega\, r_y, \qquad v_y = V_y + \omega\, r_x$$

where $V_x, V_y$ are the commanded speeds and $\omega$ the yaw rate. Each leg gets its own stride
vector; the left and right feet of a turning robot move in opposite directions.

If any leg's stride comes out longer than `max_step_mm` (60 mm) all four are scaled by the same
factor, so the robot slows down instead of turning differently.

## Swing: back to the front, without scrubbing

In swing the foot must travel from $-\tfrac12$ to $+\tfrac12$ in the remaining
$(1 - \beta)$ of the cycle. Write $s \in [0, 1]$ for the progress through the swing:

$$s = \frac{p - \beta}{1 - \beta}$$

If the foot left the ground at rest relative to the body it would be dragged forward against a
floor moving backwards. So the swing starts and ends **with the stance velocity**. In units of
strides per unit of $s$ that velocity is

$$m = \frac{da}{dp}\cdot\frac{dp}{ds} = -\frac{1}{\beta}(1 - \beta) = -\frac{1-\beta}{\beta}$$

A cubic is the lowest polynomial that can meet two positions and two velocities. In Hermite form:

$$a_{swing}(s) = -\tfrac12 H_{00}(s) + m\,H_{10}(s) + \tfrac12 H_{01}(s) + m\,H_{11}(s)$$

$$H_{00} = 2s^3 - 3s^2 + 1,\quad H_{10} = s^3 - 2s^2 + s,\quad H_{01} = -2s^3 + 3s^2,\quad H_{11} = s^3 - s^2$$

Because it leaves moving backwards, the foot first goes a little further back than its lift-off
point before it comes forward. For the trot ($\beta = 0.55$, $m = -0.818$) the lowest point of
the cubic is $a = -0.532$ at $s = 0.082$: an overshoot of 3 % of the stride. For the walk it is
0.4 %. Mid-swing ($s = \tfrac12$) is exactly over the middle of the stride, $a = 0$, by symmetry.

The lift is separate and simpler:

$$\text{lift}(s) = \sin^2(\pi s)$$

times `step_height_mm` (28 mm). It is zero with zero slope at both ends, so the foot leaves and
lands with no vertical speed, and it peaks at mid-swing.

## The walk's sway

With one foot in the air the body's weight must be over the triangle of the other three. The
generator leans the body away from the side whose leg is in the air, with one sinusoid per
cycle. The side-to-side signal is built from the swing midpoints: for each leg take the phase
$\mu_i$ of the middle of its swing and its side $s_i = \pm 1$, and form

$$c = \sum_i s_i\, e^{\,j 2\pi \mu_i}$$

The body offset is then

$$y_{body}(\phi) = -A\, \frac{\operatorname{Re}\!\left(c\, e^{-j 2\pi \phi}\right)}{|c|}$$

with $A$ = `sway_mm` (22 mm). The sign makes the body sit furthest to the right in the middle of
the left legs' swings and the reverse. A body shift to the left is the same as all four feet
moving right in their leg frames, which is how it reaches the kinematics. For the trot the two
legs in the air are on opposite sides, $c = 0$, and there is no sway.

22 mm is a starting value from the geometry: the feet are 67.5 mm from the centre line, and the
sway moves the centre of mass a third of the way towards the supporting side. It is the first
thing to tune on the real robot.

## From phase to foot position

For leg $i$ with stride $(S_x, S_y)$, in its leg frame (origin at the hip point):

$$x = S_x\, a, \qquad y = s_i\, d + S_y\, a - y_{body}, \qquad z = -H + \text{lift} \cdot h_{step}$$

$H$ is the commanded height of the hip point above the foot centres. These three numbers go to
the inverse kinematics of [`01-leg-kinematics.md`](01-leg-kinematics.md).

## Starting and stopping

- The command is not applied at once: each component ramps at `accel_mm_s2` (200 mm/s per
  second). A stride never changes abruptly.
- The lift and the sway fade in and out over 0.35 s.
- When the command returns to zero the phase keeps running until all four feet are down, then
  stops. The gait (walk or trot) only changes while stopped.
- The height ramps at 40 mm/s.

## What this does not do

It is open loop. Nothing here looks at where the feet actually are, at the body's tilt, or at
whether a foot found the ground. In the simulator the walk covers the commanded distance within a
few percent; the trot covers 55 to 80 % of it and pitches up to about 11°, because the servos
lag the path and the feet land late (`sim/README.md` has the numbers). Closing that loop, by
hand or with a learned policy, is the next project, not this one.
