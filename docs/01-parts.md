# Parts

The full list with quantities and reasons is [`hardware/bom.md`](../hardware/bom.md). This page
is the checklist for the table.

## Before anything is printed

- [ ] 12 servos, each with its horn, horn screw and cable. Count them.
- [ ] One servo's accessory bag opened: what screws came with it? The design uses M2 x 6
      self-tapping screws in the case holes and M3 x 6 in the horn. `[measure]` both on a real
      servo before buying sixty M2 screws.
- [ ] Callipers on one servo. Compare with `[servo]` in `hardware/params.toml`, especially
      `body_height_mm` (35.0), `horn_thickness_mm` (2.6) and the two hole patterns. If a number
      is off by more than 0.2 mm, change it in `params.toml` and run `hardware/cad/cad.sh`:
      every part follows.
- [ ] Print `fit_servo` (20 minutes). It has both screw patterns of the servo case, the horn's
      four holes and one insert hole. If a servo screws onto it, the rest will fit.

## For the bench (pages 02 and 03)

- [ ] Waveshare Bus Servo Adapter (A), jumper on **B** (USB)
- [ ] USB-C cable
- [ ] 12 V supply into the adapter's barrel jack or screw terminal (or the battery, through
      the fuse)
- [ ] `bench_stand` printed, clamped or screwed to something heavy
- [ ] A marker or labels for the servo IDs

## For the robot

- [ ] All printed parts (see the manual for settings)
- [ ] Second adapter, jumper on **A** (UART)
- [ ] ESP32 DevKit V1, GY-6500, buck module set to 5.0 V
- [ ] Power board, fuse holder with a 15 A fuse, switch, XT60 pigtail, capacitor
- [ ] Battery, charged; cell alarm
- [ ] Screws and inserts per the BOM

## Tools

Soldering iron (inserts and the power board), 2 mm hex key or driver for M3 button heads, a
small Phillips for the M2 screws, callipers, a multimeter, side cutters.

## Software on the computer

```sh
# Rust host tools and tests
cd firmware && cargo test

# The bench tool
cargo run -p zancudo-bus -- help

# ESP32 toolchain (once): espup install, then in every shell
. ~/export-esp.sh

# The simulator
cd sim && uv sync && uv run pytest
```

`scripts/verify.sh` runs all of it.
