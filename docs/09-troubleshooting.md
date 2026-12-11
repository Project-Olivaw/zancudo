# Troubleshooting

Written before the robot exists, from how the firmware and the bench tool behave against the
simulated bus and from what others report about these servos. Add what the real robot teaches.

## The bench tool

| Symptom | Likely cause | Do |
| --- | --- | --- |
| `no adapter found` | cable, or the port has another name | `zancudo-bus ports`, then `--port` |
| `servo N did not answer` | no power to the servo, jumper on A instead of B, wrong ID, wrong baud | 12 V on the adapter? jumper on B? `scan 253` finds any ID. A servo set to another speed: `--baud 500000`, `115200` |
| `answered with a broken packet` | two servos with the same ID on the bus | unplug one at a time |
| `a servo already answers on ID N` | `set-id` would create a duplicate | connect only the servo being set |
| `reads X after centring` | torque was on, or the servo ignores the command | `off`, try again; see the note in [calibrate](06-calibrate.md) |

## The firmware, at boot

| Symptom | Likely cause | Do |
| --- | --- | --- |
| nothing on the console | wrong baud (115200), or the board is in the bootloader | press `EN` |
| `reset: Some(...)` names a brown-out or a watchdog | the 5 V rail dipped; or the control loop stalled for 0.5 s | check the buck's output under load; report the watchdog as a bug |
| `imu: not found` | wiring, or a different chip | SDA 21, SCL 22, 3V3; the tilt check stays off, everything else works |
| `status` shows `servos 0/12` | TX and RX swapped at the adapter, jumper on B, adapter unpowered | swap the two wires once; jumper on A; 12 V on its terminal |
| `servos 9/12` | one leg's chain is unplugged | the missing IDs are consecutive: that leg |
| `servos 11/12` | one cable, or a duplicate ID (the two answers destroy each other) | `scan` with the bench adapter |

## Arming

| `refused: ...` | Means |
| --- | --- |
| `ServoMissing { servo: N }` | servo index N (ID N+1) did not answer in the last cycle |
| `Unsafe(BatteryLow)` | some servo sees 10.2 V or less. Charge |
| `Unsafe(Overheat ...)`, `Unsafe(ServoStatus ...)` | a servo is hot or reports its own fault. Power-cycle the servos after it cools |
| `Unsafe(Tilt)` | the body is past 60°, or the IMU is mounted on edge |
| `FaultLatched(...)` | `clear` first, after fixing the cause |

## Faults

All of them drop torque and latch. The console names the servo's ID.

| Fault | Cause | Look at |
| --- | --- | --- |
| `Overload` | a servo's drive stayed above 85 % for 0.8 s | a joint against its stop, a leg caught, a servo whose torque limit was not written |
| `Overheat` | 65 °C | let it cool; how long had it been standing? Write it down: it is data for the torque budget |
| `ServoStatus { bits }` | the servo's own flags: 1 voltage, 2 sensor, 4 temperature, 8 current, 32 overload | the servo's own protection acted. Its limits are in [`05-current-budget.md`](derivations/05-current-budget.md) |
| `Lost` | no answer for 5 cycles | a cable pulled out at a joint: check slack at the ends of travel |
| `BatteryLow` | 10.2 V or less for 0.3 s; it sat down first | charge. If the battery is full, the wiring drops too much: measure at the power board while standing |
| `BrownOut` | 9.6 V or less | as above, worse. Thin wire, a bad crimp, a tired pack |
| `OverVoltage` | 13.0 V or more | a 4S pack. Unplug it now |
| `Tilt` | past 60° | it fell over |
| `LinkLost` | no command for 3 s; it sat down first | normal if you stopped typing |

## Walking

| Symptom | Likely cause | Do |
| --- | --- | --- |
| a leg moves the wrong way | sign or ID | [bench check 1](03-one-leg-on-the-bench.md) |
| it stands crooked | a joint's zero | [calibrate](06-calibrate.md) |
| it tips towards the lifted foot | sway too small, or the battery is not centred | `sway_mm.walk` |
| feet scuff in swing | step height too low for the floor, or the knee lags | `step_height_mm` |
| it walks in a curve | one side slips, or a calibration offset on one side | swap the floor first |
| the trot stalls or pitches hard | expected from the simulator at low speed | walk first; see [first walk](08-first-walk.md) |
| `bus` shows `short` cycles while walking | a marginal connector, or the read budget is too tight for the real turnaround | reseat; then measure with `zancudo-bus cycle` |
| servos twitch at rest | two masters on the bus (bench adapter still on USB) | unplug it |

## Known unknowns

Every `[measure]` in this repository is one. The ones most likely to bite first:

1. the direction of the servo's tick count (bench check 1);
2. the adapter's UART pin labels and levels ([wiring](04-wiring-and-power.md));
3. the screws in the servo's accessory bag and the depth of the case holes;
4. the servo's answer delay, which sets the bus cycle time;
5. whether a goal written with torque off moves the servo when torque is enabled (the firmware
   writes the present position as the first goal so that it cannot matter).
