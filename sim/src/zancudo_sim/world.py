"""The closed loop: MuJoCo physics at 1 kHz, the firmware (through SITL) at the control rate, the
servo model and the bus delay between them."""

from __future__ import annotations

import math
from collections import deque
from dataclasses import dataclass, field

import mujoco
import numpy as np

from . import model as model_mod
from .params import params, servo_signs
from .servo import ServoModel
from .sitl import Sitl


@dataclass
class Log:
    t: list[float] = field(default_factory=list)
    torque: list[np.ndarray] = field(default_factory=list)       # N m per joint, every physics step
    current: list[float] = field(default_factory=list)           # A, whole robot
    voltage: list[float] = field(default_factory=list)
    pos: list[np.ndarray] = field(default_factory=list)          # trunk position, every control cycle
    tilt: list[float] = field(default_factory=list)              # degrees, every control cycle
    state: list[str] = field(default_factory=list)
    clamped: int = 0


class World:
    """One robot on a flat floor. `latency_ms` is the transport delay of a goal (bus plus servo)."""

    def __init__(self, sitl: Sitl, latency_ms: float | None = None, start_height_mm: float | None = None) -> None:
        p = params()
        self.p = p
        self.model = model_mod.build()
        self.data = mujoco.MjData(self.model)
        self.servo = ServoModel.from_params()
        self.sitl = sitl
        self.signs = np.array(servo_signs(), dtype=float)
        self.ticks_per_rad = p["servo"]["ticks_per_rev"] / (2 * math.pi)
        self.zero = float(p["joints"]["zero_ticks"])
        self.period = 1.0 / p["bus"]["control_hz"]
        self.steps = round(self.period / model_mod.TIMESTEP)
        self.latency = (p["bus"]["latency_ms"] if latency_ms is None else latency_ms) / 1000
        self.battery_v = p["battery"]["cells"] * 3.95
        self.battery_r = p["battery"]["internal_resistance_ohm"]
        self.logic_a = p["power"]["logic_current_a"] * p["power"]["buck_v"] / self.battery_v / 0.85
        self.qadr = np.array([self.model.joint(i + 1).qposadr[0] for i in range(12)])
        self.vadr = np.array([self.model.joint(i + 1).dofadr[0] for i in range(12)])
        self.goal = np.zeros(12)
        self.torque_on = False
        self.pending: deque[tuple[float, bool, np.ndarray]] = deque()
        self.duty = np.zeros(12)
        self.volts = self.battery_v
        self.temp_c = 30
        self.log = Log()
        self.last: dict = {}
        self.place(p["gait"]["sit_height_mm"] if start_height_mm is None else start_height_mm)

    def place(self, height_mm: float) -> None:
        """Put the robot on its feet at a hip height, legs folded to match, at rest."""
        leg = self.p["leg"]
        reach = height_mm + leg["hip_dz_mm"]
        half = math.acos(min(1.0, reach / (2 * leg["thigh_mm"])))
        for i in range(4):
            fore = float(self.p["joints"]["fore"][i])
            self.data.qpos[self.qadr[3 * i : 3 * i + 3]] = [0.0, -fore * half, fore * 2 * half]
        self.data.qpos[2] = (height_mm + leg["foot_radius_mm"]) / 1000 + 0.001
        self.data.qvel[:] = 0
        mujoco.mj_forward(self.model, self.data)

    @property
    def time(self) -> float:
        return float(self.data.time)

    def angles(self) -> np.ndarray:
        return self.data.qpos[self.qadr].copy()

    def tilt_deg(self) -> float:
        up = self.data.xmat[1].reshape(3, 3)[2, 2]
        return math.degrees(math.acos(max(-1.0, min(1.0, up))))

    def feet_down(self) -> int:
        floor = self.model.geom("floor").id
        feet = {self.model.geom(f"{n}_foot").id for n in ("fl", "fr", "rl", "rr")}
        return len({c.geom2 if c.geom1 == floor else c.geom1 for c in self.data.contact
                    if floor in (c.geom1, c.geom2)} & feet)

    def trunk_on_floor(self) -> bool:
        floor, trunk = self.model.geom("floor").id, self.model.geom("trunk").id
        return any({c.geom1, c.geom2} == {floor, trunk} for c in self.data.contact)

    def cycle(self, cmd: str | None = None, silent: list[int] | None = None, voltage_v: float | None = None) -> dict:
        """One control period: the firmware sees the servos, answers, and the physics runs on."""
        q = self.angles()
        w = self.data.qvel[self.vadr]
        volts = self.volts if voltage_v is None else voltage_v
        message = {
            "t_ms": round(self.time * 1000),
            "pos": [round(v) for v in self.zero + self.signs * q * self.ticks_per_rad],
            "speed": [round(v) for v in self.signs * w * self.ticks_per_rad],
            "load": [round(v) for v in self.signs * self.duty * 1000],
            "voltage_dv": round(volts * 10),
            "temp_c": self.temp_c,
            "tilt_ddeg": round(self.tilt_deg() * 10),
        }
        if cmd is not None:
            message["cmd"] = cmd
        if silent:
            message["silent"] = silent
        out = self.sitl.cycle(message)
        goal = self.signs * (np.array(out["goal"], dtype=float) - self.zero) / self.ticks_per_rad
        self.pending.append((self.time + self.latency, bool(out["torque"]), goal))
        for _ in range(self.steps):
            while self.pending and self.pending[0][0] <= self.time + 1e-9:
                _, self.torque_on, self.goal = self.pending.popleft()
            w = self.data.qvel[self.vadr]
            if self.torque_on:
                self.duty = self.servo.duty(self.goal, self.data.qpos[self.qadr])
                tau = self.servo.torque(self.duty, w)
            else:
                self.duty = np.zeros(12)
                tau = np.zeros(12)
            self.data.ctrl[:] = tau
            mujoco.mj_step(self.model, self.data)
            amps = float(np.sum(self.servo.current(tau, self.torque_on))) + self.logic_a
            self.volts = self.battery_v - amps * self.battery_r
            self.log.t.append(self.time)
            self.log.torque.append(tau.copy())
            self.log.current.append(amps)
            self.log.voltage.append(self.volts)
        self.log.pos.append(self.data.qpos[:3].copy())
        self.log.tilt.append(self.tilt_deg())
        self.log.state.append(out["state"])
        self.log.clamped += int(out["clamped"])
        self.last = out
        return out

    def run(self, seconds: float, cmd: str | None = None, on_cycle=None) -> dict:
        out = self.last
        for _ in range(round(seconds / self.period)):
            out = self.cycle(cmd)
            if on_cycle is not None:
                on_cycle(self)
        return out

    def stand_up(self) -> dict:
        """Let it settle limp, arm, and wait until it stands."""
        self.run(0.5)
        out = self.cycle("arm")
        if out["reply"] != "ok":
            raise RuntimeError(f"arm refused: {out['reply']}")
        return self.run(4.0, "v 0 0 0")
