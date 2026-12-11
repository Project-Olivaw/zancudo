#!/usr/bin/env bash
# Clips this project already has: the simulator renders the two "sim-" slots.
# They are simulation and the timeline says so on screen; nothing here is footage of a robot.
set -euo pipefail
cd "$(dirname "$0")"
mkdir -p footage
clip() {  # clip <slot id> <gait> <vx mm/s> <seconds>
  [[ -f "footage/$1.mp4" ]] && return 0
  (cd ../sim && uv run zancudo walk --gait "$2" --vx "$3" --seconds "$4" --video "../video/footage/$1.mp4")
}
clip sim-walk walk 48 12
clip sim-trot trot 144 10
