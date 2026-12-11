# Firmware

Rust. Host-tested crates with no I/O in them, a thin ESP32 binary around them, and a bench tool.

**Compiled and tested on a computer. Never flashed:** there is no robot yet.

| Crate | What | Tests |
| --- | --- | --- |
| `zancudo-params` | constants generated from `hardware/params.toml` | checked current by `verify.sh` |
| `zancudo-sts` | Feetech STS protocol: packets, checksum, sync read and write, register map, a status parser, and a simulated bus of servos | unit tests; `tests/fixtures.rs` against bytes from a second implementation |
| `zancudo-kin` | leg forward and inverse kinematics, reach and joint limits | worked examples from `docs/derivations/01` |
| `zancudo-gait` | phase per leg, stance and swing paths, walk and trot, sway, velocity and height commands | foot paths over many cycles |
| `zancudo-safety` | the safety state machine | `tests/contract.rs`: one test per rule |
| `zancudo-core` | the control loop: feedback in, goals out; bus frames; the console's command parser; IMU maths; bus statistics | `tests/loop.rs`: the whole loop against twelve simulated servos |
| `zancudo-sitl` | the loop as a host program for the simulator | exercised by `sim/tests` |
| `zancudo-bus` | bench CLI through the USB adapter: `scan`, `set-id`, `centre`, `configure`, `jog`, `leg`, `cycle` | `tests/ops.rs` against the simulated bus |
| `zancudo-board`, `zancudo-fw` | ESP32 DevKit V1: pins, UARTs, I2C, watchdog; Embassy tasks | built for `xtensa-esp32-none-elf` by `verify.sh` |

```sh
cargo test                                   # host crates
cargo run -p zancudo-bus -- help
. ~/export-esp.sh && cd zancudo-fw && cargo build --release
```

The esp-* crates are pinned exactly and move as a set (esp-hal 1.2.2, esp-rtos 0.4.0), the same
set as the other Olivaw ESP32 firmware.

## Three rules the binary keeps

1. The first bytes on the bus after boot are "torque off" to every servo.
2. A panic resets the chip (and rule 1 follows). It never halts with servos powered.
3. A hardware watchdog resets the chip if the control loop stops for half a second.
