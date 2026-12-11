"""The servo as the simulator sees it: a position loop driving a DC motor through a gearbox.

    duty   = clip(kp * (goal - angle) / stall, -limit, +limit)          the servo's own P loop
    torque = stall * (duty - speed / no_load_speed)                      a DC motor's straight line

`duty` is what the servo reports in its load register (per mille), and it is what the firmware's
overload check watches. The back-EMF term is the motor's own damping. Rotor inertia and gear
friction are in the MuJoCo joints (armature, frictionloss, damping: values identified by Rhoban's
BAM project for this servo at 12 V). Backlash is not modelled.

Current: a DC motor's current is proportional to the torque it makes, so each servo draws its idle
current plus the stall current times torque over stall torque. The gearbox friction that the
datasheet's no-load current pays for is in the joint model, so it is already inside that torque.
None of this has been checked against Zancudo's own servos: sim_kp is the first number to fit.
"""

from __future__ import annotations

from dataclasses import dataclass

import numpy as np

from .params import params


@dataclass
class ServoModel:
    kp: float                 # N m per rad at the output
    stall: float              # N m
    no_load_speed: float      # rad/s
    limit: float              # largest duty the firmware allows (torque limit register)
    stall_current: float
    no_load_current: float
    idle_current: float

    @classmethod
    def from_params(cls) -> ServoModel:
        s, safety = params()["servo"], params()["safety"]
        return cls(kp=s["sim_kp_nm_per_rad"], stall=s["stall_torque_nm"], no_load_speed=s["no_load_speed_rad_s"],
                   limit=safety["torque_limit_permille"] / 1000, stall_current=s["stall_current_a"],
                   no_load_current=s["no_load_current_a"], idle_current=s["idle_current_a"])

    def duty(self, goal: np.ndarray, angle: np.ndarray) -> np.ndarray:
        return np.clip(self.kp * (goal - angle) / self.stall, -self.limit, self.limit)

    def torque(self, duty: np.ndarray, speed: np.ndarray) -> np.ndarray:
        return np.clip(self.stall * (duty - speed / self.no_load_speed), -self.stall, self.stall)

    def current(self, torque: np.ndarray, torque_on: bool) -> np.ndarray:
        if not torque_on:
            return np.full_like(torque, self.idle_current)
        return self.idle_current + self.stall_current * np.abs(torque) / self.stall
