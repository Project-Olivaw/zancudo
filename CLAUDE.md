# Zancudo

A 12-servo quadruped (Feetech STS3215, ESP32). **Designed and simulated, not built.** Keep that
sentence true: when hardware exists, update the README's status line and replace `[measure]`
marks with measurements, one at a time.

## Rules

- `hardware/params.toml` is the only place a number is typed. The CAD (`hardware/cad/geom.py`),
  the firmware (`firmware/zancudo-params`, generated) and the simulator all read it. After
  changing it: `cd sim && uv run zancudo codegen`, and `hardware/cad/cad.sh` if a dimension
  changed.
- `scripts/verify.sh` green before anything is called done. `CAD=1` also rebuilds the CAD.
- Never invent a register address, a part number, a link or a measurement. Protocol facts come
  from the sources listed in `docs/papers/README.md`; what is not measured is `[measure]`.
- Safety contract: `firmware/zancudo-safety/src/lib.rs` lists nine rules, each with a test in
  `tests/contract.rs`. Change a rule and its test together, and the docs that state it
  (`docs/00-overview.md`, `docs/derivations/05-current-budget.md`).
- Files of about 300 lines; split before growing. No emojis. English. They/them for people.
- Files whose first line says "Olivaw makerkit file" are not edited here: change them in
  `olivaw-makerkit` and run `kit apply`.
- Commits: imperative subject, a body that says why, no AI attribution lines.

## Layout

| Path | Notes |
| --- | --- |
| `firmware/` | host workspace. `zancudo-sts` (protocol, plus a simulated bus), `-kin`, `-gait`, `-safety`, `-core` (the sans-IO loop), `-sitl`, `-bus` (bench CLI), `-params` (generated) |
| `firmware/zancudo-board`, `firmware/zancudo-fw` | ESP32 only, outside the workspace: `. ~/export-esp.sh && cd firmware/zancudo-fw && cargo build --release`. esp-* crates pinned exactly, the same set as `lazaro` |
| `sim/` | `uv run zancudo ...`: `codegen`, `fixtures`, `model`, `walk`, `timing` |
| `hardware/cad/` | `geom.py` (derived dimensions), `refs.py` (bought parts), `parts_*.py`, `layout.py` (named components), `checks.py`, `build.py` |
| `docs/manual/tools/` | `project.py`, `content*.py`, `shots*.py` are this project's; the rest is the kit's |

## Conventions that are easy to get wrong

- Leg order FL, FR, RL, RR; joint order abduction, hip pitch, knee; servo index = 3 x leg +
  joint; bus ID = index + 1.
- Angles are right-hand about +x (abduction) and +y (hip, knee), zero with the leg straight
  down, the same for all four legs. A front leg standing has a negative hip angle and a
  positive knee angle; a rear leg the opposite.
- Joint limits are written once in the "outward" sense and mapped per leg (`fore`, `side`).
- Servo `load` is PWM duty in per mille, not torque.
- An instruction packet has the same framing as a status packet: an adapter's echo must be
  stripped before parsing (`zancudo_bus::exchange`), or filtered by ID (`frames::Collector`).
