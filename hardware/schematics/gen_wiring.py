"""Draw Zancudo's wiring diagrams (SVG and PNG) from hardware/params.toml.

    cd sim && uv run python ../hardware/schematics/gen_wiring.py          # writes the files
    cd sim && uv run python ../hardware/schematics/gen_wiring.py --check  # draws, writes nothing

Three drawings: the bench (one leg, powered through the USB adapter), power on the robot, and
signals on the robot. Pins are labelled as printed on the boards: match the labels, not positions.
"""

from __future__ import annotations

import sys
import tomllib
from pathlib import Path

import matplotlib

matplotlib.use("Agg")
import matplotlib.pyplot as plt
from matplotlib.patches import FancyBboxPatch

HERE = Path(__file__).resolve().parent
P = tomllib.loads((HERE.parent / "params.toml").read_text())
BUS, PINS, POWER = P["bus"], P["pins"], P["power"]

C = {"12v": "#d62828", "5v": "#e85d04", "3v3": "#7b2cbf", "gnd": "#222222", "data": "#f4a261", "tx": "#2a9d8f",
     "rx": "#1d6fa5", "sda": "#b5651d", "scl": "#3a86a8", "board": "#1d3557", "adapter": "#2f6fba", "servo": "#3d3d45",
     "bat": "#3a5a98", "part": "#5c6770", "imu": "#6a4c93", "usb": "#495057", "muted": "#6c757d"}


def box(ax, x, y, w, h, color, title, sub=""):
    ax.add_patch(FancyBboxPatch((x, y), w, h, boxstyle="round,pad=0.02,rounding_size=0.12", fc=color, ec="none"))
    ax.text(x + w / 2, y + h - 0.18, title, ha="center", va="top", color="white", fontsize=11, weight="bold")
    if sub:
        ax.text(x + w / 2, y + h - 0.55, sub, ha="center", va="top", color="white", fontsize=8)


def pin(ax, x, y, label, side):
    """A terminal on a box edge. `side` is where the label goes: 'l' (inside, pin on the right edge) or 'r'."""
    ax.plot([x], [y], "o", color="white", ms=7, mec="#bbbbbb", zorder=5)
    ax.text(x + (-0.13 if side == "l" else 0.13), y, label, ha="right" if side == "l" else "left", va="center",
            color="white", fontsize=8.5)
    return (x, y)


def wire(ax, pts, color, label=None, lw=3.0, at=None, dy=0.14):
    xs, ys = zip(*pts, strict=True)
    ax.plot(xs, ys, color=color, lw=lw, solid_capstyle="round", solid_joinstyle="round", zorder=3)
    if label:
        k = len(pts) // 2 - 1 if at is None else at
        (x0, y0), (x1, y1) = pts[k], pts[k + 1]
        ax.text((x0 + x1) / 2, (y0 + y1) / 2 + dy, label, ha="center", fontsize=8, color=color, weight="bold",
                bbox={"fc": "white", "ec": "none", "pad": 0.6})


def note(ax, x, y, text, size=8.5):
    ax.text(x, y, text, ha="left", va="top", fontsize=size, color="#111111", linespacing=1.45)


def canvas(w, h, title):
    fig, ax = plt.subplots(figsize=(w, h))
    ax.set_xlim(0, w)
    ax.set_ylim(0, h)
    ax.axis("off")
    ax.text(0.3, h - 0.3, title, fontsize=14, weight="bold", va="top")
    return fig, ax


def servo(ax, x, y, name, ident):
    box(ax, x, y, 1.5, 1.0, C["servo"], name, f"ID {ident}")


def bench():
    fig, ax = canvas(12, 6.2, "Bench: one leg through the USB adapter")
    box(ax, 0.4, 2.4, 1.7, 1.6, C["usb"], "Laptop", "zancudo-bus")
    box(ax, 3.2, 1.9, 2.6, 2.6, C["adapter"], "Bus Servo Adapter (A)", "jumper on B (USB)")
    usb = pin(ax, 3.2, 3.2, "USB-C", "r")
    wire(ax, [(2.1, 3.2), usb], C["usb"], "USB cable")
    vin = pin(ax, 3.2, 2.3, "9-12.6 V  +  -", "r")
    box(ax, 0.4, 0.5, 1.7, 1.2, C["bat"], "12 V supply", "3 A or more")
    wire(ax, [(2.1, 1.1), (2.7, 1.1), (2.7, 2.3), vin], C["12v"])
    ax.text(2.3, 0.8, "12 V and GND", fontsize=8, color=C["12v"], weight="bold", va="top")
    out = pin(ax, 5.8, 3.2, "servo port", "l")
    names = ("abduction", "hip pitch", "knee")
    for k, name in enumerate(names):
        servo(ax, 6.9 + 1.75 * k, 2.7, name, P["leg"]["ids"][k])
    wire(ax, [out, (6.9, 3.2)], C["data"], "servo cable")
    for k in range(2):
        wire(ax, [(8.4 + 1.75 * k, 3.2), (8.65 + 1.75 * k, 3.2)], C["data"])
    note(ax, 6.9, 2.4, "Each servo has two identical ports: in on one, out on the other.\n"
                       "Every cable carries GND, supply and data. One servo at a time while\n"
                       "you set IDs; the whole leg for the bench test.")
    note(ax, 0.4, 5.4, "Three servos draw well under the 6 A the adapter's servo ports are marked for.\n"
                       "Twelve do not: on the robot the servo current never passes through the adapter.", 9)
    return fig


def power():
    fig, ax = canvas(13, 7.2, "Power on the robot")
    box(ax, 0.3, 3.0, 1.9, 1.6, C["bat"], "LiPo 3S", "2200 mAh, XT60")
    box(ax, 2.9, 3.4, 1.3, 0.8, C["part"], "Fuse", f"{POWER['fuse_a']:.0f} A blade")
    box(ax, 4.8, 3.4, 1.3, 0.8, C["part"], "Switch", "rocker")
    box(ax, 6.9, 1.6, 2.3, 4.4, C["board"], "Power board", "perfboard, three bus rails")
    wire(ax, [(2.2, 3.8), (2.9, 3.8)], C["12v"], f"{POWER['trunk_awg']} AWG")
    wire(ax, [(4.2, 3.8), (4.8, 3.8)], C["12v"])
    wire(ax, [(6.1, 3.8), (6.9, 3.8)], C["12v"], "+")
    wire(ax, [(1.25, 3.0), (1.25, 2.2), (6.9, 2.2)], C["gnd"], f"GND, {POWER['trunk_awg']} AWG", at=1)
    ax.text(8.05, 4.6, f"{POWER['bulk_capacitor_uf']} uF 25 V\nacross + and GND", ha="center", va="center",
            color="white", fontsize=8)
    for k, leg in enumerate(("front left", "front right", "rear left", "rear right")):
        y = 5.9 - 1.15 * k
        ids = P["leg"]["ids"][3 * k : 3 * k + 3]
        box(ax, 10.3, y - 0.45, 2.4, 0.9, C["servo"], f"{leg} leg", f"IDs {ids[0]}, {ids[1]}, {ids[2]} in a chain")
        wire(ax, [(9.2, 2.6 + 0.8 * (3 - k)), (9.7, 2.6 + 0.8 * (3 - k)), (9.7, y), (10.3, y)], C["12v"])
    ax.text(10.3, 6.75, "four servo cables: +, GND, data", fontsize=8, color=C["12v"], weight="bold", va="top")
    box(ax, 6.9, 0.3, 1.6, 0.9, C["part"], "Buck", f"12 V to {POWER['buck_v']:.0f} V")
    wire(ax, [(7.7, 1.6), (7.7, 1.2)], C["12v"])
    box(ax, 9.3, 0.3, 1.7, 0.9, C["board"], "ESP32", "5V (VIN) pin")
    wire(ax, [(8.5, 0.75), (9.3, 0.75)], C["5v"], "5 V, GND")
    box(ax, 11.4, 0.3, 1.4, 0.9, C["adapter"], "Adapter", "9-12.6 V in")
    wire(ax, [(9.2, 1.75), (12.1, 1.75), (12.1, 1.2)], C["12v"], "12 V, GND, thin wire", at=0, dy=-0.3)
    note(ax, 0.3, 6.5, "One chain per leg, all four meeting at the power board (a star): no cable carries more than\n"
                       "three servos. Fuse and switch sit in the positive lead, the fuse nearest the battery.", 9)
    note(ax, 0.3, 1.5, "Plug the battery in last.\nSwitch off before you touch a connector.", 9)
    return fig


def signals():
    fig, ax = canvas(13, 6.6, "Signals on the robot")
    box(ax, 0.4, 1.2, 2.6, 4.2, C["board"], "ESP32 DevKit V1", "pin labels as printed")
    tx = pin(ax, 3.0, 4.4, f"TX2 (GPIO{BUS['uart_tx_gpio']})", "l")
    rx = pin(ax, 3.0, 3.8, f"RX2 (GPIO{BUS['uart_rx_gpio']})", "l")
    gnd = pin(ax, 3.0, 3.2, "GND", "l")
    sda = pin(ax, 3.0, 2.4, f"D{PINS['i2c_sda_gpio']} (SDA)", "l")
    scl = pin(ax, 3.0, 1.8, f"D{PINS['i2c_scl_gpio']} (SCL)", "l")
    box(ax, 5.6, 2.9, 2.7, 2.5, C["adapter"], "Bus Servo Adapter (A)", "jumper on A (UART)")
    arx = pin(ax, 5.6, 4.4, "RXD", "r")
    atx = pin(ax, 5.6, 3.8, "TXD", "r")
    agnd = pin(ax, 5.6, 3.2, "GND", "r")
    wire(ax, [tx, arx], C["tx"], "ESP32 sends")
    wire(ax, [rx, atx], C["rx"], "ESP32 receives")
    wire(ax, [gnd, agnd], C["gnd"])
    port = pin(ax, 8.3, 4.1, "servo port", "l")
    box(ax, 9.6, 3.3, 1.7, 1.6, C["board"], "Power board", "data rail")
    wire(ax, [port, (9.6, 4.1)], C["data"], "servo cable")
    box(ax, 11.7, 3.3, 1.1, 1.6, C["servo"], "12", "servos")
    wire(ax, [(11.3, 4.1), (11.7, 4.1)], C["data"])
    box(ax, 5.6, 0.6, 2.0, 1.8, C["imu"], "GY-6500", "MPU-6500")
    isda = pin(ax, 5.6, 1.7, "SDA", "r")
    iscl = pin(ax, 5.6, 1.25, "SCL", "r")
    wire(ax, [sda, (4.3, 2.4), (4.3, 1.7), isda], C["sda"])
    wire(ax, [scl, (3.9, 1.8), (3.9, 1.25), iscl], C["scl"])
    note(ax, 7.9, 2.3, "IMU power: VCC to the ESP32's 3V3 pin, GND to GND.\n"
                       "The bus is one wire shared by all twelve servos, half duplex,\n"
                       f"{BUS['baud'] // 1000} kbit/s. The adapter turns the ESP32's two pins into that wire.\n"
                       "If no servo answers, swap the TXD and RXD wires once: adapter\n"
                       "boards differ in how they label the two.")
    note(ax, 0.4, 0.8, "The ESP32's USB port is the operator's console (115200 baud).", 9)
    return fig


def main() -> None:
    check = "--check" in sys.argv
    for name, draw in (("01-bench", bench), ("02-power", power), ("03-signals", signals)):
        fig = draw()
        if not check:
            fig.savefig(HERE / f"{name}.svg", bbox_inches="tight")
            fig.savefig(HERE / f"{name}.png", dpi=150, bbox_inches="tight")
            print(f"wrote hardware/schematics/{name}.svg and .png")
        plt.close(fig)
    if check:
        print("wiring diagrams draw from params.toml")


if __name__ == "__main__":
    main()
