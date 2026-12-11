# Flash

The firmware builds for the ESP32 (`scripts/verify.sh` does it every time). **It has never been
flashed**: there is no robot yet. Expect the first flash to find things the compiler could not.

## Once

```sh
cargo install espup espflash
espup install            # the Xtensa Rust toolchain
```

## Every time

```sh
. ~/export-esp.sh
cd firmware/zancudo-fw
cargo run --release
```

That builds, flashes over the DevKit's USB port and opens the serial monitor (115200 baud).
The DevKit V1 resets itself into the bootloader; if it does not, hold `BOOT` while the flasher
says "Connecting".

Flash with the battery switched **off** the first time. The servos do nothing without it, and
the ESP32 runs from USB.

## What it should print

```
# zancudo 0.1.0 on ESP32 DevKit V1 (ESP32-WROOM-32), reset: Some(...)
# ready: torque is off. `help` lists the commands, `arm` stands it up, Enter stops it.
```

and, if the IMU is not wired yet, a line saying the tilt check is off.

## The console

Type a line, press Enter. Any serial terminal works (`espflash monitor`, `screen`, `tio`).

| Line | Does |
| --- | --- |
| *(empty line)*, `s`, `x`, `stop` | torque off, now. Always works |
| `status` | state, servos answering, supply voltage, hottest servo, largest load, tilt |
| `bus` | bus timing since the last time you asked |
| `arm` | torque on: gathers the legs, then stands up |
| `sit` | lowers the body, then torque off |
| `walk`, `trot` | choose the gait (takes effect when standing still) |
| `v VX VY WZ` | velocity: mm/s forward, mm/s to the left, degrees/s turning left |
| `h MM` | hip height above the feet, 62 to 125 |
| `clear` | forget a latched fault. Does not arm |
| `help` | the list |

**The robot stops walking 0.5 s after the last line it received**, and sits down and drops
torque after 3 s. To keep it walking, something has to keep sending `v` lines: a script, or a
terminal with a repeat key. That is deliberate. v0 is tethered by its USB cable; a wireless
link is future work.

## First checks, servos powered

1. Battery on. `status` shows `servos 12/12` and a supply near the battery's voltage.
2. `bus` twice, a few seconds apart. The second answer is a clean window: write the mean down
   and compare with [`derivations/04-bus-timing.md`](derivations/04-bus-timing.md). `short`,
   `corrupt` and `overruns` should all be 0.
3. Do **not** `arm` yet. [Calibrate](06-calibrate.md) first.

## The LED

| Blue LED | Means |
| --- | --- |
| short blink every two seconds | torque off |
| on | torque on |
| fast blink | fault latched: read the console |
