# Wiring and power

Not built yet: a plan. Diagrams:
[power](../hardware/schematics/02-power.png) and
[signals](../hardware/schematics/03-signals.png), drawn from `hardware/params.toml` by
`hardware/schematics/gen_wiring.py`. The reasoning behind the fuse, the wire and the limits is
[`derivations/05-current-budget.md`](derivations/05-current-budget.md).

![Power](../hardware/schematics/02-power.png)

## The power board

A piece of perfboard with three parallel rails: **+**, **GND**, **data**. On it:

- six 3-pin headers across the rails, in the servo cable's order (GND, +, data: check it
  against a servo cable before soldering `[measure]`). Four for the legs, one for the adapter,
  one spare;
- the 1000 µF capacitor across + and GND, its stripe (negative) to GND;
- the trunk's two 16 AWG wires soldered straight to the + and GND rails, with the rails
  thickened with solder or a strand of the same wire;
- two thin leads to the buck module's input.

The trunk: battery XT60, then the fuse holder in the positive lead, then the switch, then the
board. Negative goes straight from the XT60 to the board.

## The 5 V side

Set the buck module to 5.0 V with a multimeter **before** it is connected to the ESP32. Output
+ to the ESP32's `VIN` (or `5V`) pin, output - to `GND`.

When the ESP32's USB cable is plugged in at the same time as the battery, the board's own diode
keeps USB and the buck apart on most DevKit V1 boards. `[measure]` If in doubt, unplug the buck
from VIN while flashing.

## Signals

![Signals](../hardware/schematics/03-signals.png)

| From | To | Note |
| --- | --- | --- |
| ESP32 `TX2` (GPIO17) | adapter `RXD` | |
| ESP32 `RX2` (GPIO16) | adapter `TXD` | |
| ESP32 `GND` | adapter `GND` | |
| adapter servo port | power board, adapter header | an ordinary servo cable |
| adapter screw terminal | power board + and GND | thin wire; this powers the adapter |
| ESP32 `D21` | GY-6500 `SDA` | |
| ESP32 `D22` | GY-6500 `SCL` | |
| ESP32 `3V3`, `GND` | GY-6500 `VCC`, `GND` | |

Adapter jumper on **A** (UART) on the robot.

Three things about the adapter are taken from its wiki and schematic, not from a board on the
table `[measure]`:

1. Which of its two UART pins the ESP32's TX goes to. Boards label them from either side. If
   no servo answers after flashing, swap the two wires once.
2. That its UART pins accept the ESP32's 3.3 V levels and do not drive 5 V back into GPIO16.
   Measure the adapter's `TXD` pin with a multimeter, idle, before connecting it: it should read
   about 3.3 V. If it reads 5 V, put a divider (10 kΩ and 20 kΩ) on that one wire.
3. Whether it echoes what the ESP32 sends. The firmware does not care: it ignores anything that
   is not a valid answer from one of its twelve servos.

## The legs

Each leg is one chain: power board header, abduction servo, hip servo, knee servo. Each servo
has two identical ports; in on one, out on the other. The abduction servo's ports face into the
body through the window in the bulkhead.

Leave a loop of slack at the hip and at the knee. Move every joint through its whole travel by
hand, torque off, and watch the cables.

## Before the battery goes in

- [ ] Multimeter, continuity: + rail to GND rail is **open** (the capacitor reads as a short
      for a second, then open).
- [ ] Bench supply at 12 V with a current limit of 1 A on the power board, nothing else
      connected: buck output reads 5.0 V.
- [ ] ESP32 connected: it boots (the blue LED blinks slowly: torque off).
- [ ] One leg connected: `status` on the console shows `servos 3/12`.
- [ ] All four: `servos 12/12`, and the supply shows well under 0.5 A with torque off.

Then the battery, through the fuse, with the cell alarm on its balance lead.
