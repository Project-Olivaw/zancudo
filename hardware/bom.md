# Bill of materials

Quantities for one robot. Dimensions and counts come from [`params.toml`](params.toml) and the
CAD ([`cad/CAD_REPORT.md`](cad/CAD_REPORT.md)). Nothing has been built yet: every "fits" below is
a claim of the CAD, not of a part in the hand.

## Owned or on its way

| Part | Qty | Used for | Notes |
| --- | --- | --- | --- |
| Feetech STS3215 serial bus servo, 12 V, 30 kg cm | 12 | three per leg | in transit. Each comes with a horn and a 15 cm cable; the accessory bag's screws are not confirmed `[measure]` |
| LiPo 3S 2200 mAh, XT60 (OVONIC) | 1 | power | in transit. Size and mass in `params.toml` are from listings of similar packs `[measure]` |
| ESP32 DevKit V1 (ESP32-WROOM-32, 30 pins) | 1 | controller | owned. Not an S2 Mini: the gait maths wants the FPU |
| Waveshare Bus Servo Adapter (A) | 1 | bench: set IDs, one-leg test | owned (it came with the arm). Stays on the bench |
| GY-6500 (MPU-6500) | 1 | tilt check | owned |
| M3 heat-set inserts | 10 | deck 4, belly door 2, feet 4 | from the insert kit |
| M3 x 6 button-head screws | 32 | horns to hip brackets and thighs | from the screw kit |
| M3 x 8 button-head screws | 22 | knee horns 16, deck 4, door 2 | from the kit |
| M3 x 10 button-head screws | 4 | feet | from the kit |
| Filament | | printed parts | about 300 g PETG, 15 g PLA+, 10 g TPU with the bench pieces (CAD estimate) |

## To buy

| Part | Qty | Why | Notes |
| --- | --- | --- | --- |
| Waveshare Bus Servo Adapter (A), a second one | 1 | the ESP32's link to the bus on the robot | used through its UART header. A bare half-duplex buffer would do the same job; the adapter is the part already known to work with these servos |
| M2 x 6 self-tapping screws, pan head | 60 | servo cases to printed parts (48), adapter to deck (4), spares | the servo case holes are marked "PA2.0" on the drawing. Check the servo's accessory bag first `[measure]` |
| Blade fuse holder, inline, 16 AWG leads, with 15 A fuses | 1 + 3 fuses | battery lead | mini or standard blade |
| Rocker switch, 20 x 13 mm cut-out, 10 A or more at 12 V DC | 1 | battery lead | the cut-out is in the left wall of the body. Most small rockers are rated 6 A: read the rating |
| XT60 male pigtail, 16 AWG | 1 | battery connector | |
| Silicone wire, 16 AWG, red and black | 0.5 m each | trunk: battery, fuse, switch, power board | |
| Silicone wire, 22 AWG | 1 m | buck, adapter and IMU leads | |
| MP1584EN buck module (or any 12 V to 5 V, 1 A or more) | 1 | 5 V for the ESP32 | set it to 5.0 V before connecting the ESP32 |
| Electrolytic capacitor, 1000 uF, 25 V | 1 | across the servo supply at the power board | |
| Perfboard, about 40 x 25 mm, and 2.54 mm pin headers | 1 | power board: three rails, six 3-pin headers | |
| 3S cell alarm | 1 | on the balance lead whenever the battery is plugged in | the firmware watches the pack voltage, not each cell |
| Dupont jumper wires, female to female | 10 | ESP32 to adapter and IMU | |
| Double-sided foam tape, small cable ties | | boards on the deck, cable runs | |
| 12 V bench supply, 3 A or more, 5.5 x 2.1 mm plug | 1 | bench work before the battery | optional if the battery is used with the fuse from day one |
| LiPo charger with a balance port and an HV setting if the pack is LiHV | 1 | charging | read the pack's label: charge to 4.20 V per cell unless it says HV `[measure]` |

## To print

Settings and orientations are in the assembly manual and in `cad/CAD_REPORT.md`.

| Part | Qty | Material | Notes |
| --- | --- | --- | --- |
| `fit_servo` | 1 | PETG | first, before anything else: it checks the servo's hole patterns and the horn |
| `bench_stand` | 1 | PETG | holds one leg in the air for the bench test |
| `body` | 1 | PETG | |
| `deck` | 1 | PETG | |
| `battery_door` | 1 | PLA+ orange | |
| `hip_bracket_a` | 2 | PETG | front left and rear right |
| `hip_bracket_b` | 2 | PETG | front right and rear left (the mirror image) |
| `thigh` | 4 | PETG | the same part on every leg |
| `shin` | 4 | PETG | |
| `foot` | 4 | TPU 95A | |

## Why these parts

**Servo.** The STS3215 reports position, speed, load, voltage and temperature over the same wire
that commands it, which is what makes a current budget and a thermal limit possible at all. The
robot is sized on its rated torque (0.98 N m), not on the 2.94 N m stall figure on the listing:
see [`docs/derivations/03-torque-budget.md`](../docs/derivations/03-torque-budget.md).

**Controller.** ESP32 DevKit V1: an FPU for the kinematics, three UARTs (one for the bus, one for
the console), and Bluetooth for a later wireless link. The ESP32-S2 Mini has neither FPU nor
Bluetooth.

**Fuse, 15 A.** Twelve servos at their stall current would draw 32 A; the firmware's torque limit
and the walking loads keep the simulated peak under 10 A. The fuse protects the wiring from a
short, not the servos from overload: that is the firmware's job and the servo's own.
[`docs/derivations/05-current-budget.md`](../docs/derivations/05-current-budget.md) has the numbers.
