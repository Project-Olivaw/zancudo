# Current budget

Twelve servos on one battery. This page decides the fuse, the wire, the firmware's torque limit
and what happens when the voltage sags. Every current here is from a datasheet or from the
simulator; none has been measured. `[measure]`

## What one servo draws at 12 V

| State | Current | Source |
| --- | --- | --- |
| torque off | 6 mA | Feetech sheet (7.4 V version) |
| running free | 0.2 A | Waveshare table |
| rated load, 0.98 N m | 0.9 A | Feetech sheet |
| stall, 2.94 N m | 2.7 A | Waveshare table |

A DC motor's current is proportional to its torque, so between those points:
$I \approx 2.7 \times \tau / 2.94$ amperes, about 0.92 A per N m.

## What twelve draw

| Situation | Total | How it was obtained |
| --- | --- | --- |
| torque off | 0.07 A, plus about 0.1 A for the ESP32 | $12 \times 0.006$; logic through the buck |
| standing | 1.7 A | simulator |
| walking at 48 mm/s | 3.1 A mean, 6.3 A peak | simulator |
| trotting at 144 mm/s | 4.0 A mean, 7.6 A peak | simulator |
| every servo at the firmware's torque limit | 19.4 A | $12 \times 0.6 \times 2.7$ |
| every servo stalled, no limit | 32.4 A | $12 \times 2.7$ |

The last two rows cannot happen in a walk: they need all twelve joints jammed at once. They are
what a bug or a fall into a corner could produce, which is why there are four layers below.

## Layer 1: the firmware's torque limit

When arming, the firmware writes 600 to every servo's torque limit register (48): the servo
will not drive its motor past 60 % duty, about 1.6 A. Then it watches the load every servo
reports. Above 850 per mille for 0.8 s, or any servo's own fault flag, or 65 °C: torque off for
all twelve, latched.

(With the limit at 600 the 850 threshold cannot be reached in normal operation; it is there for
a servo whose limit was not written, for instance one that reset on its own.)

## Layer 2: the servo's own protection

`zancudo-bus configure` writes these to each servo's EEPROM, so they hold even if the controller
hangs:

| Register | Value | Meaning |
| --- | --- | --- |
| maximum torque (16) | 800 | never more than 80 % |
| protection current (28) | 310 | about 2.0 A (6.5 mA per unit, Waveshare's memory table) |
| overload torque (36) | 60 | the servo backs off to this after an overload |
| protection time (35) | 100 | after 1 s |
| return delay (7) | 0 | not protection: bus timing |

The unit of register 28 and the exact behaviour of 35 and 36 are read from Waveshare's memory
table, not tested. `[measure]`

## Layer 3: the fuse

A fuse protects wire, not servos. The trunk is 16 AWG silicone wire, good for well over 15 A
across 20 cm. The fuse has to sit:

- above the largest current a healthy robot draws: 7.6 A peak in the simulated trot, with room
  for the real robot being worse;
- below what the trunk and the battery connector stand: an XT60 is a 60 A connector.

**15 A**, blade type, in the positive lead next to the battery. A blade fuse carries its rating
indefinitely and takes seconds to open at twice that, so the short peaks of walking pass and a
short circuit does not.

## Layer 4: the wire to each leg

Each leg is a chain: three servos on the cables that come with them. The power board is a star,
one header per leg, so no servo cable carries more than one leg's current:

- trotting, simulated: 4.0 A / 4 = 1.0 A mean per leg;
- one leg with all three servos at the torque limit: $3 \times 1.6 = 4.9$ A;
- one leg stalled without limits: 8.1 A.

The cables' wire gauge is not in the datasheet; `params.toml` assumes 22 AWG. `[measure]` At
22 AWG, 5 A for a second is harmless and 8 A sustained is not, which is one more reason the
torque limit is written before torque is enabled, in the same arming sequence.

A single chain of twelve would put the whole robot's current through the first cable. Do not
do that.

## Sag and brown-out

A 3S pack is 12.6 V full and about 11.1 V nominal. Its internal resistance (45 mΩ assumed,
`[measure]`) and the wiring drop the voltage in proportion to the current: 7.6 A costs about
0.35 V at the pack. A 1000 µF capacitor at the power board takes the edge off the spikes at
touchdown.

Each servo reports the voltage **at its own terminals**, at the far end of its chain. The
firmware uses the lowest of the twelve:

| Lowest servo voltage | For | The robot |
| --- | --- | --- |
| 10.2 V or less (3.4 V per cell under load) | 0.3 s | stops walking, sits down, then torque off. Fault `BatteryLow` |
| 9.6 V or less | 0.3 s | torque off at once. Fault `BrownOut` |
| 13.0 V or more | 0.3 s | torque off at once. Fault `OverVoltage` (wrong battery) |

It will not arm at 10.2 V or less.

The ESP32 runs from a buck converter that needs about 6 V in, so the controller outlives the
servos in a sag. If it does reset (the reset reason is printed at boot), three things are true
whatever state it was in: the first bytes it sends are "torque off" to every servo, three times;
a panic ends in a reset, not a halt; and a watchdog resets it if the control loop stops for
half a second. A servo left holding torque by a dead controller is the failure this is built
against.

## Battery life

2200 mAh at 3.1 A is about 40 minutes of walking, at 4.0 A about 30 of trotting, before the
usual rule of leaving 20 % in the pack. Simulated currents; expect less.

A cell alarm on the balance lead is on the parts list because the firmware sees the pack, not
the cells.
