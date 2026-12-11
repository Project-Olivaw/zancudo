"""`zancudo walk`: stand up, walk for a while with the firmware in the loop, and report distance,
torque against the servo's rated torque, and current."""

from __future__ import annotations

import numpy as np

from .params import joint_names, params
from .sitl import Sitl
from .world import World


def measure(gait: str, vx_mm_s: float, seconds: float, latency_ms: float | None = None, on_cycle=None) -> dict:
    """Run one walk and return what was measured (SI units; torques in N m per joint)."""
    with Sitl() as sitl:
        w = World(sitl, latency_ms=latency_ms)
        w.stand_up()
        stand_z = float(w.data.qpos[2])
        w.cycle(gait)
        w.run(0.3, "v 0 0 0")
        start = w.data.qpos[:2].copy()
        n0, k0 = len(w.log.torque), len(w.log.tilt)
        out = w.run(seconds, f"v {vx_mm_s} 0 0", on_cycle)
        tq = np.array(w.log.torque[n0:])
        amps = np.array(w.log.current[n0:])
        return {
            "gait": gait, "vx_mm_s": vx_mm_s, "seconds": seconds, "state": out["state"], "fault": out["fault"],
            "stand_z_m": stand_z,
            "forward_m": float(w.data.qpos[0] - start[0]), "sideways_m": float(w.data.qpos[1] - start[1]),
            "tilt_max_deg": float(max(w.log.tilt[k0:])),
            "z_min_m": float(min(p[2] for p in w.log.pos[k0:])),
            "rms_nm": np.sqrt((tq**2).mean(0)), "peak_nm": np.abs(tq).max(0),
            "current_mean_a": float(amps.mean()), "current_peak_a": float(amps.max()),
            "voltage_min_v": float(min(w.log.voltage[n0:])), "clamped_cycles": w.log.clamped,
            "t": np.array(w.log.t[n0:]), "torque": tq, "current": amps,
        }


def run(args) -> int:
    p = params()
    vx = args.vx if args.vx is not None else 0.8 * p["gait"]["max_speed_mm_s"][args.gait]
    frames: list = []
    renderer = None

    def record(w: World) -> None:
        nonlocal renderer
        import mujoco

        if renderer is None:
            renderer = mujoco.Renderer(w.model, 480, 640)
        if len(w.log.tilt) % 2 == 0:
            renderer.update_scene(w.data, camera="follow")
            frames.append(renderer.render())

    on_cycle = record if args.video else None

    r = measure(args.gait, vx, args.seconds, on_cycle=on_cycle)
    rated, stall = p["servo"]["rated_torque_nm"], p["servo"]["stall_torque_nm"]
    print(f"{r['gait']} at {vx:.0f} mm/s for {r['seconds']:.0f} s: state {r['state']}, fault {r['fault']}")
    print(f"  forward {r['forward_m'] * 1000:.0f} mm ({r['forward_m'] / (vx * r['seconds'] / 1000):.0%} of the command), "
          f"sideways {r['sideways_m'] * 1000:.0f} mm, largest tilt {r['tilt_max_deg']:.1f} deg")
    worst = int(np.argmax(r["rms_nm"]))
    print(f"  RMS torque, worst joint {joint_names()[worst]}: {r['rms_nm'][worst]:.2f} N m "
          f"({r['rms_nm'][worst] / rated:.0%} of the rated {rated} N m); peak {r['peak_nm'].max():.2f} N m "
          f"({r['peak_nm'].max() / stall:.0%} of stall)")
    print(f"  current {r['current_mean_a']:.1f} A mean, {r['current_peak_a']:.1f} A peak; "
          f"battery sags to {r['voltage_min_v']:.2f} V; fuse {p['power']['fuse_a']:.0f} A")
    print("  all of it simulated: nothing here has been measured on a robot")
    if args.video and frames:
        import imageio

        imageio.mimsave(args.video, frames, fps=25)
        print(f"  wrote {args.video}")
    if args.plot:
        import matplotlib

        matplotlib.use("Agg")
        import matplotlib.pyplot as plt

        fig, ax = plt.subplots(2, 1, figsize=(9, 6), sharex=True)
        t = r["t"] - r["t"][0]
        for j, name in enumerate(joint_names()[:3]):
            ax[0].plot(t, r["torque"][:, j], lw=0.8, label=name)
        ax[0].axhline(rated, color="k", ls="--", lw=0.8)
        ax[0].axhline(-rated, color="k", ls="--", lw=0.8)
        ax[0].set_ylabel("torque (N m), front left leg")
        ax[0].legend(loc="upper right", ncol=3)
        ax[1].plot(t, r["current"], lw=0.8, color="tab:red")
        ax[1].set_ylabel("battery current (A)")
        ax[1].set_xlabel("time (s), simulated")
        fig.tight_layout()
        fig.savefig(args.plot, dpi=130)
        print(f"  wrote {args.plot}")
    return 0
