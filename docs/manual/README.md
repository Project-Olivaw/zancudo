# Zancudo: assembly manual

**Juan Manuel Young Hoyos** · [@Youngermaster](https://github.com/Youngermaster) · Project Olivaw

[This robot](https://github.com/Project-Olivaw/zancudo) · [Project Olivaw](https://github.com/Project-Olivaw)

PDF version: [zancudo-assembly-manual.pdf](zancudo-assembly-manual.pdf)

<p align="center"><img src="img/hero.png" width="640"></p>

**Designed and simulated. Not built yet:** these steps were written from the CAD, before any part was printed, and every picture is a drawing of the model. A quadruped with three servos per leg, built one leg at a time, the first of them on a bench stand. 17 printed pieces, 12 servos, 58 M3 screws, 52 M2 screws and 10 inserts.

## How this manual works

> **Warning.** **This robot has not been built yet.** The manual was written from the CAD model, before any part was printed. Every picture is a drawing of that model, and every fit is a calculation. The first thing you print is a test piece that checks the assumptions about the servo; if it does not fit, stop and fix [`hardware/params.toml`](../../hardware/params.toml) before printing anything else.

Zancudo is four small builds: a **leg**, four times; the **body** that the legs drop into; the **deck** with the electronics; and the **battery** behind a door in the belly. The first leg is built on a bench stand and tested there, alone, before the other three exist.

<p align="center"><img src="img/map.png" width="80%"></p>

In every picture the **coloured** parts are the ones you add in that step. **Pale** parts are already there. A blue arrow shows the way a part goes on. Small black screws are the M2 self-tapping screws that hold a servo by its case.

Screws are colour-coded by length in the pictures (real ones are all the same colour):

| Screw | Colour in the pictures |
| --- | --- |
| M3 x 6 | pink |
| M3 x 8 | blue |
| M3 x 10 | purple |

Yellow cylinders are heat-set inserts, light grey discs are washers.

| Build | What it is | Steps |
| --- | --- | --- |
| A  leg | Three servos, a bracket, a thigh, a shin and a foot. The first on the bench stand | A1 to A8 |
| B  body | The tray the four abduction servos sit in, and the switch | B1 to B3 |
| C  deck | The lid, with the controller, the servo adapter, the IMU and the power board | C1 to C3 |
| D  battery | The pack and its door, last | D1 |

## Parts

Printed, 17 pieces for the robot and two for the bench:

| <img src="img/part-body.png" width="150"> | <img src="img/part-deck.png" width="150"> | <img src="img/part-battery_door.png" width="150"> | <img src="img/part-hip_bracket.png" width="150"> |
| :---: | :---: | :---: | :---: |
| **1 x** body | **1 x** deck | **1 x** battery door | **4 x** hip bracket |

| <img src="img/part-thigh.png" width="150"> | <img src="img/part-shin.png" width="150"> | <img src="img/part-foot.png" width="150"> | <img src="img/part-bench_stand.png" width="150"> |
| :---: | :---: | :---: | :---: |
| **4 x** thigh | **4 x** shin | **4 x** foot (TPU) | **1 x** bench stand |

| <img src="img/part-fit_servo.png" width="150"> |
| :---: |
| **1 x** fit test |


Bought. The full list with what is owned and what is still to buy is in [`hardware/bom.md`](../../hardware/bom.md):

| <img src="img/part-servo.png" width="150"> | <img src="img/part-esp32.png" width="150"> | <img src="img/part-adapter.png" width="150"> | <img src="img/part-buck.png" width="150"> |
| :---: | :---: | :---: | :---: |
| **12 x** STS3215 servo, 12 V | **1 x** ESP32 DevKit V1 | **2 x** Bus Servo Adapter (A) | **1 x** 5 V converter |

| <img src="img/part-imu.png" width="150"> | <img src="img/part-power.png" width="150"> | <img src="img/part-battery.png" width="150"> | <img src="img/part-switch.png" width="150"> |
| :---: | :---: | :---: | :---: |
| **1 x** GY-6500 IMU | **1 x** power board | **1 x** LiPo 3S 2200 | **1 x** rocker switch |


One adapter stays on the bench with the laptop; the other rides on the robot. The power board is a piece of perfboard you solder yourself: [wiring and power](../04-wiring-and-power.md).

| Hardware | Count | Where |
| --- | --- | --- |
| M3 x 6 button head | 32 | every bracket and every thigh onto its servo horn |
| M3 x 8 button head | 22 | 16 shins onto their horns, 4 deck, 2 battery door |
| M3 x 10 button head | 4 | one per foot |
| M3 heat-set insert | 10 | 4 deck posts, 2 door posts, 4 shins |
| M2 x 6 self-tapping | 52 | 48 hold the servos by their cases, 4 hold the adapter |

> The servo's accessory bag should hold its horn, the horn's centre screw and a few small screws. What is in the bag, and whether the M2 screws listed here are the right thread for the holes in the case, is not confirmed: check it with the fit test before buying sixty of them.

**Tools:** a soldering iron (inserts, power board), a 2 mm hex driver, a small cross-head driver, side cutters, a multimeter, and a clamp or two wood screws for the bench stand.

## Printing

PETG for everything that carries load, TPU for the feet, PLA is enough for the battery door. These settings are a starting point, not a tested recipe: 0.2 mm layers, 4 walls, 30 to 40 % infill, no supports except where the table says so.

| Part | Qty | Lay it on the bed |
| --- | --- | --- |
| fit test | 1 | flat. Print it first |
| bench stand | 1 | on its side, so the upright and the base are both walls |
| body | 1 | floor down, open top |
| deck | 1 | underside down |
| battery door | 1 | outer face down, rails up |
| hip bracket A | 2 | horn face down. Front left and rear right |
| hip bracket B | 2 | horn face down. The mirror image: front right and rear left |
| thigh | 4 | outer face down, flanges up. The same part on all four legs |
| shin | 4 | outer face down, hub up |
| foot | 4 | flat face down, in TPU |

The print files are in [`hardware/cad/stl`](../../hardware/cad/stl), one per part, already turned to the orientation above. About 290 g of PETG in total.

## Fit test

Print `fit_servo` before anything else. Twenty minutes of printing checks every assumption the leg makes about a servo nobody has measured yet.

<p align="center"><img src="img/fit-servo.png" width="62%"></p>

| Check | It is right when | If not |
| --- | --- | --- |
| Lay a servo on the plate, its back on the four small holes | all four holes line up with holes in the case | measure the real spacing and correct `[servo]` in `params.toml` |
| Drive one M2 screw through the plate into the case | it bites and pulls the servo down without splitting anything | the thread or the depth is different: note what the bag's screws are |
| The servo's cable and plug through the window | the plug passes without force | widen `cable_window_mm` |
| Hold a horn on the four counterbored holes | an M3 x 6 goes through the plate into each horn hole and tightens | check the horn's hole circle and thread |
| Press an insert into the single hole | it goes in straight with the iron and holds a screw | adjust `insert_hole_mm` |

## Inserts

Ten brass inserts, pressed in with the soldering iron: set it a little above the temperature you print PETG at, rest the insert on the hole, and let its own weight and the heat take it down until it is flush. Do not push.

| <img src="img/ins-body-top.png" width="390"> | <img src="img/ins-body-under.png" width="390"> |
| :---: | :---: |
| **4 in the deck posts, from above** | **2 in the door posts, from below** |

| <img src="img/ins-shin.png" width="780"> |
| :---: |
| **1 in each shin, from the outer face** |

## Give every servo its number first

> **Warning.** All twelve servos leave the factory as number 1. Give each its own ID **before it is screwed into anything**, one servo on the cable at a time, and write the number on its case. Two servos with the same ID on one wire both answer at once, and finding them means taking the robot apart.

<p align="center"><img src="img/wiring-bench.png" width="92%"></p>

| Leg | Abduction | Hip | Knee |
| --- | --- | --- | --- |
| front left | 1 | 2 | 3 |
| front right | 4 | 5 | 6 |
| rear left | 7 | 8 | 9 |
| rear right | 10 | 11 | 12 |

The commands, and what each should print, are in [set the servo IDs](../02-set-servo-ids.md). The same page centres each servo: a centred servo is what lets the horn go on at the right angle in the steps that follow.

## A  One leg, on the bench stand

The first leg is the front left one: servos 1, 2 and 3. It is built hanging from the stand, where it can move freely and be tested alone. Each servo must be **centred** (it reads 2048) before a horn or a part goes on it; in the pictures the leg is drawn slightly bent so the parts can be told apart, but you build it straight down.

### A1  Abduction servo onto the stand  (servo 1)

**You need:** 1 x bench stand, 1 x STS3215 servo, 12 V, 4 x M2 x 6 self-tapping

<p align="center"><img src="img/a1.png" width="640"></p>

Feed the cable through the window, seat the back of the servo against the upright and drive four M2 screws from behind. The horn points away from the upright. Snug, not tight: the screws cut their own thread in the case.

### A2  Hip bracket onto the horn

**You need:** 1 x hip bracket, 4 x M3 x 6 (pink)

<p align="center"><img src="img/a2.png" width="640"></p>

Bracket A for this leg. Its small plate goes flat on the horn, the shelf points away from the stand. Four M3 x 6 from inside the bracket into the horn. **Do this before the next step:** the hip servo will cover these screws.

### A3  Hip servo into the bracket  (servo 2)

**You need:** 1 x STS3215 servo, 12 V, 4 x M2 x 6 self-tapping

<p align="center"><img src="img/a3.png" width="640"></p>

The servo stands on the shelf with its horn at the bottom, facing outwards. Four M2 screws through the bracket's back wall into the back of the servo. Lead its cable out through the wall's window.

### A4  Thigh onto the hip horn

**You need:** 1 x thigh, 4 x M3 x 6 (pink)

<p align="center"><img src="img/a4.png" width="640"></p>

Flanges towards the stand, the round hole at the bottom. With the servo centred the thigh points straight down. Four M3 x 6 into the horn.

### A5  Knee servo onto the thigh  (servo 3)

**You need:** 1 x STS3215 servo, 12 V, 4 x M2 x 6 self-tapping

<p align="center"><img src="img/a5.png" width="640"></p>

From the inner side, between the flanges: the horn goes into the round hole, and the face of the servo lies against the thigh. Four M2 screws from the outer face through the thigh into the servo.

### A6  Shin onto the knee horn

**You need:** 1 x shin, 4 x M3 x 8 (blue)

<p align="center"><img src="img/a6.png" width="640"></p>

The shin's hub goes into the round hole from the outer side and meets the horn. With the servo centred the shin points straight down, in line with the thigh. Four M3 x 8 into the horn.

### A7  Foot

**You need:** 1 x foot (TPU), 1 x M3 x 10 (purple)

<p align="center"><img src="img/a7.png" width="640"></p>

Push the TPU foot over the tongue at the end of the shin until the holes line up, then one M3 x 10 through the foot into the shin's insert. Stop when the head touches: TPU squashes.

### A8  Chain the cables and test

<p align="center"><img src="img/a8.png" width="640"></p>

Clamp the stand down. One cable from the adapter to servo 1, one from 1 to 2, one from 2 to 3, each with enough slack for the joint it crosses. Then run every check in [one leg on the bench](../03-one-leg-on-the-bench.md) before building another leg.

> Stop here until the bench checks pass. They tell you which way this servo counts, whether the horns are on the right tooth, and how much load a joint sees. Three more legs built on a wrong assumption are three legs to take apart.

## A, three more times

Take the leg off the stand by its four M2 screws: the abduction servo stays with the leg. Build the other three on the stand the same way and give each the same bench test.

| Leg | Servos | Bracket | Difference from the first |
| --- | --- | --- | --- |
| front left | 1, 2, 3 | A | the one above |
| front right | 4, 5, 6 | B | a mirror image: thigh and shin on the other side of the bracket |
| rear left | 7, 8, 9 | B | as the front left, turned to face backwards |
| rear right | 10, 11, 12 | A | as the front right, turned to face backwards |

> Thigh, shin and foot are the same parts on every leg; only the bracket has a left and a right. On the robot the knees of the front legs point forwards and those of the rear legs backwards, feet under the body.

## B  Body

### B1  Switch

**You need:** 1 x body, 1 x rocker switch

<p align="center"><img src="img/b1.png" width="640"></p>

Solder its two wires first (it sits in the battery's positive lead, after the fuse), then press the switch into the opening in the left wall from outside until it snaps.

### B2  A leg into each corner  (x 4)

**You need:** 4 x M2 x 6 self-tapping

<p align="center"><img src="img/b2.png" width="640"></p>

Lower the leg so its abduction servo sits in the corner, its back against the inner wall and its cable through the window into the bay. Four M2 screws from inside the bay, through the wall, into the servo. Front left first, then the other three.

### B3  Check the numbers

<p align="center"><img src="img/b3.png" width="640"></p>

Before going on, read the number written on every servo against this picture. Front is the end the knees of legs 1 to 6 point to.

## C  Deck

### C1  Boards onto the deck

**You need:** 1 x deck, 1 x ESP32 DevKit V1, 1 x Bus Servo Adapter (A), 1 x GY-6500 IMU, 1 x 5 V converter, 1 x power board, 4 x M2 x 6 self-tapping

<p align="center"><img src="img/c1.png" width="640"></p>

The servo adapter stands on its four pillars with four M2 screws. The ESP32 sits between the two cable-tie slots, USB port towards the edge, held by a cable tie over foam tape. The IMU, the 5 V converter and the power board go on foam tape. **The IMU must lie flat and square to the deck:** it is how the robot knows it has fallen.

## C2  Wiring

Do the wiring with the deck lying beside the body, then close it. Power first:

<p align="center"><img src="img/wiring-power.png" width="92%"></p>

Each leg's chain of three servos ends in one cable that comes into the bay through its window and up through the deck's port to one header on the power board: four chains, none carrying more than three servos. Then the signals:

<p align="center"><img src="img/wiring-signals.png" width="92%"></p>

| From | To | Wire |
| --- | --- | --- |
| battery + | fuse holder, then switch, then power board + | 16 AWG |
| battery - | power board GND | 16 AWG |
| power board | four leg chains (three-pin servo cables) | servo cable |
| power board | adapter screw terminal, + and GND | 22 AWG |
| power board | 5 V converter in; converter out to ESP32 VIN and GND | 22 AWG |
| adapter servo port | a spare header on the power board (carries the data line) | servo cable |
| ESP32 TX2 (GPIO17), RX2 (GPIO16), GND | adapter RXD, TXD, GND; jumper on A | jumper wires |
| ESP32 D21, D22, 3V3, GND | IMU SDA, SCL, VCC, GND | jumper wires |

> **Warning.** Set the 5 V converter to 5.0 V with a multimeter **before** connecting the ESP32 to it. Check the polarity of every servo header against a servo cable before plugging one in: the pin order of the cable is an assumption until you have one in your hand. Details and the reasons for the fuse and the wire sizes: [wiring and power](../04-wiring-and-power.md).

### C3  Close the deck

**You need:** 4 x M3 x 8 (blue)

<p align="center"><img src="img/c3.png" width="640"></p>

Tuck the cables into the bay, clear of the battery's space in the middle, and lower the deck onto the four posts. Four M3 x 8.

## D  Battery

### D1  Battery and door

**You need:** 1 x LiPo 3S 2200, 1 x battery door, 2 x M3 x 8 (blue)

<p align="center"><img src="img/d1.png" width="640"></p>

Robot on its back, switch off. The pack lies in the middle of the bay with its leads towards the rear; the door's two rails press it against the deck. Two M3 x 8 into the door posts. Plug the battery in last, and unplug it whenever the robot is not in use.

<p align="center"><img src="img/done.png" width="70%"></p>

## First power

Nothing here is a walk yet. The order matters: flash and calibrate with the robot lying on its belly or hanging from a strap, legs free.

| Do | Expect | Page |
| --- | --- | --- |
| Flash the firmware over USB, battery unplugged | the console prints its banner and `servos 0/12` | [flash](../05-flash.md) |
| Switch on, type `status` | `servos 12/12`, a supply voltage above 11 V, no faults | [flash](../05-flash.md) |
| Calibrate each joint | every joint reads near 2048 with the leg straight down | [calibrate](../06-calibrate.md) |
| `arm` with the legs in the air | the legs gather slowly; Enter drops them at once | [first stand](../07-first-stand.md) |
| `arm` on the table | it stands, level, 112 mm at the hip | [first stand](../07-first-stand.md) |
| `v 20 0 0`, repeated | it walks, one foot at a time | [first walk](../08-first-walk.md) |

| If | Look at |
| --- | --- |
| `servos 0/12` | TX and RX swapped at the adapter, jumper not on A, adapter without 12 V |
| `servos 9/12` | one leg's chain is unplugged: the missing numbers are that leg's |
| a leg moves the wrong way | a servo in the wrong place: read the numbers against step B3 |
| it sits down by itself after three seconds | nothing is wrong: it does that when no command arrives |
| anything else | [troubleshooting](../09-troubleshooting.md) |

> When it has stood, walked and been measured, replace this manual's warning on the first page with the date, and each drawing that turned out wrong with a photograph.

## About this manual

The pictures are drawn from `hardware/cad/zancudo-assembly.step` by the scripts in [`tools/`](tools/); the text lives in `tools/content_a.py` and `tools/content_b.py` and `tools/content_c.py`. To rebuild everything after a CAD change, run `./build.sh` in this folder.
