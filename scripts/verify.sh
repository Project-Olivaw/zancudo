#!/usr/bin/env bash
# The single gate: everything that can be checked without the robot.
#   ./scripts/verify.sh            all of it
#   FAST=1 ./scripts/verify.sh     skip the xtensa build
#   CAD=1 ./scripts/verify.sh      also rebuild the CAD and its travel sweep (about two minutes)
set -euo pipefail
ROOT="$(cd "$(dirname "$0")/.." && pwd)"
step() { printf '\n==> %s\n' "$*"; }

step "generated files are current (firmware params, protocol fixtures)"
(cd "$ROOT/sim" && uv run zancudo codegen --check && uv run zancudo fixtures --check)

step "CAD: the report on disk has no problems"
if [ -n "${CAD:-}" ]; then (cd "$ROOT/hardware/cad" && ./cad.sh >/dev/null); fi
if grep -q "PROBLEM" "$ROOT/hardware/cad/CAD_REPORT.md"; then
  grep "PROBLEM" "$ROOT/hardware/cad/CAD_REPORT.md"; exit 1
fi
grep -c "^- " "$ROOT/hardware/cad/CAD_REPORT.md" | xargs -I{} echo "{} checks pass in CAD_REPORT.md"
[ "$ROOT/hardware/params.toml" -ot "$ROOT/hardware/cad/CAD_REPORT.md" ] \
  || echo "note: params.toml is newer than CAD_REPORT.md; run hardware/cad/cad.sh if a dimension changed"

step "wiring diagram generator runs"
(cd "$ROOT/sim" && uv run python "$ROOT/hardware/schematics/gen_wiring.py" --check)

step "firmware host crates: fmt, test, clippy"
(cd "$ROOT/firmware" && cargo fmt --all --check && cargo test -q --workspace 2>&1 | grep -E "^test result|FAILED|panicked|error" \
  && cargo clippy -q --workspace --all-targets -- -D warnings)

if [ -z "${FAST:-}" ] && [ -f "$HOME/export-esp.sh" ]; then
  step "firmware: xtensa-esp32 build and clippy"
  # shellcheck disable=SC1090,SC1091
  (cd "$ROOT/firmware/zancudo-fw" && . "$HOME/export-esp.sh" && cargo fmt --check \
    && cargo build --release -q && cargo clippy --release -q -- -D warnings)
  SZ=$(find "$HOME/.rustup/toolchains/esp" -name xtensa-esp32-elf-size 2>/dev/null | head -1)
  if [ -n "$SZ" ]; then "$SZ" "$ROOT/firmware/target-xtensa/xtensa-esp32-none-elf/release/zancudo-fw"; fi
else
  echo "(xtensa build skipped)"
fi

step "sim: ruff, pyright, pytest (the firmware's gait walking in MuJoCo)"
(cd "$ROOT/sim" && uv run ruff check src tests && uv run pyright && uv run pytest -q)

if [ -d "$ROOT/video/node_modules" ]; then
  step "video: pnpm verify"
  (cd "$ROOT/video" && pnpm verify)
else
  echo "(video skipped: cd video && pnpm install)"
fi

step "all green"
