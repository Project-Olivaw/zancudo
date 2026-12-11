"""hardware/params.toml and hardware/cad/links.toml, loaded once. The single source of numbers."""

from __future__ import annotations

import tomllib
from functools import cache
from pathlib import Path
from typing import Any

REPO = Path(__file__).resolve().parents[3]
PARAMS_PATH = REPO / "hardware" / "params.toml"
LINKS_PATH = REPO / "hardware" / "cad" / "links.toml"

LEGS = ("fl", "fr", "rl", "rr")
JOINTS = ("abd", "hip", "knee")


@cache
def params() -> dict[str, Any]:
    with PARAMS_PATH.open("rb") as f:
        return tomllib.load(f)


@cache
def links() -> dict[str, Any]:
    """Mass, centre of mass and inertia of each link, written by the CAD (hardware/cad/build.py)."""
    with LINKS_PATH.open("rb") as f:
        return tomllib.load(f)


def joint_names() -> list[str]:
    """The twelve joints in bus order: fl_abd, fl_hip, fl_knee, fr_abd ..."""
    return [f"{leg}_{joint}" for leg in LEGS for joint in JOINTS]


def servo_signs() -> list[int]:
    """Tick direction of each servo against its joint angle, in bus order."""
    j = params()["joints"]
    return [int(j[key][leg]) for leg in range(4) for key in ("abduction_sign", "hip_sign", "knee_sign")]
