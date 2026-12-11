"""Pictures for the steps: one leg on the bench stand, the body, the deck, the battery."""
import os
import shutil

import bench
from scene import shot
from shots_a import BOARDS, FLIP, leg

SIDE = (0.8, 1, 0.4)             # the leg seen from its outer face
OVER = (1, 0.15, 0.9)            # from the front and above: both faces of a plate show
WIRING = {"01-bench": "wiring-bench", "02-power": "wiring-power", "03-signals": "wiring-signals"}


def b(*names):
    """Bench assembly names: the leg's parts carry the suffix _bench."""
    return " ".join(n if n.endswith("_1") else n + "_bench" for n in names)


def bench_shots(B, o):
    # the steps happen at the top of the stand: draw only its upper part, so the parts are large
    B["bench_stand_top"] = B["bench_stand_1"].clip(normal=(0, 0, -1), origin=(0, 0, 84), invert=True)
    stand, top = "bench_stand_1", "bench_stand_top"
    abd = b("ref_servo_abd", "ref_horn_abd", "m2s_abd_?")
    brk = b("hip_bracket", "scr6_abd_?")
    hip = b("ref_servo_hip", "ref_horn_hip", "m2s_hip_?")
    thigh = b("thigh", "scr6_hip_?")
    knee = b("ref_servo_knee", "ref_horn_knee", "m2s_knee_?")
    shin = b("shin", "ins_foot", "scr8_knee_?")
    shot(B, o("a1"), old=top, view=(0.25, 1, 0.45), size=(1500, 1000), new=[
        (b("ref_servo_abd", "ref_horn_abd"), (45, 0, 0)), (b("m2s_abd_?"), (-32, 0, 0), (0, 0, 0), "each")],
        labels=[("horn away from the upright", (139, 10, 165), (-60, 150)), ("4 x M2 from behind", (24, 2, 154), (130, 130)),
                ("cable through this window", (59, 2, 165), (90, -210))])
    shot(B, o("a2"), old=top + " " + abd, view=(0.45, 1, 0.45), size=(1500, 1000), new=[
        (b("hip_bracket"), (45, 0, 0)), (b("scr6_abd_?"), (95, 0, 0), (0, 0, 0), "each")],
        labels=[("4 x M3 x 6 into the horn", (193, 12, 160), (-60, 170)),
                ("the hip servo will sit on this shelf", (165, 20, 178), (-140, -230))])
    shot(B, o("a3"), old=" ".join([top, abd, brk]), view=(1, 0.3, 0.75), size=(1500, 1000), new=[
        (b("ref_servo_hip", "ref_horn_hip"), (0, 55, 0)), (b("m2s_hip_?"), (0, -30, 0), (0, 0, 0), "each")],
        labels=[("horn outwards, at the bottom", (113, 87, 190), (130, 130)), ("4 x M2 through the back wall", (113, -39, 222), (-130, -130))])
    shot(B, o("a4"), old=" ".join([top, abd, brk, hip]), view=SIDE, size=(1500, 1100), new=[
        (b("thigh"), (0, 40, 0)), (b("scr6_hip_?"), (0, 75, 0), (0, 0, 0), "each")],
        labels=[("4 x M3 x 6 into the horn", (113, 112, 190), (220, -70)), ("flanges towards the stand", (140, 62, 140), (230, 70))])
    shot(B, o("a5"), old=" ".join([top, abd, brk, hip, thigh]), view=(1, 0.3, 0.75), size=(1500, 1100), new=[
        (b("ref_servo_knee", "ref_horn_knee"), (0, -50, 0)), (b("m2s_knee_?"), (0, 32, 0), (0, 0, 0), "each")],
        labels=[("horn into the round hole", (146.6, -18, 117.5), (-170, 150)), ("4 x M2 through the thigh", (133, 68, 121), (230, 60))])
    shot(B, o("a6"), old=" ".join([top, abd, brk, hip, thigh, knee]), view=SIDE, size=(1500, 1100), new=[
        (b("shin", "ins_foot"), (0, 40, 0)), (b("scr8_knee_?"), (0, 75, 0), (0, 0, 0), "each")],
        labels=[("4 x M3 x 8 into the horn", (146, 112, 117), (230, -30))])
    shot(B, o("a7"), old=" ".join([stand, abd, brk, hip, thigh, knee, shin]), view=SIDE, size=(1500, 1200), new=[
        (b("foot"), (-12.7, 0, -27.2)), (b("scr10_foot"), (0, 45, 0))],
        labels=[("M3 x 10 into the insert", (112.8, 88, 45), (210, 40))])
    shot(B, o("a8"), old="*_bench " + stand, pale=False, view=(0.9, 1, 0.35), size=(1500, 1200), labels=[
        ("ID 1  abduction", (70, 20, 170), (300, -60)), ("ID 2  hip", (113, 10, 225), (260, -90)),
        ("ID 3  knee", (150, -4, 130), (-250, 90)), ("clamp or screw down", (110, 0, 5), (230, 60))])


def body_shots(P, o):
    body = "body_1 ins_deck_? ins_door_?"
    shot(P, o("b1"), old=body, new=[("swt_rocker", (0, 32, 0))], view=(0.7, 1.3, 0.9), size=(1500, 950),
         labels=[("snaps in from outside", (28, 87, 112), (200, -60))])
    unit = leg("fl", True).replace(" m2s_abd_fl_?", "")
    shot(P, o("b2"), old=body + " swt_rocker", view=(0.5, 1.3, 1.0), size=(1500, 1200), new=[
        (unit, (0, 0, 75)), ("m2s_abd_fl_?", (-34, 0, 0), (0, 0, 0), "each")],
        labels=[("servo down into its corner", (76, 27, 187), (-60, -210)), ("4 x M2 from inside the bay", (22, 8, 102), (60, 190))])
    legs = " ".join(leg(n, True) for n in ("fl", "fr", "rl", "rr"))
    shot(P, o("b3"), old=body + " swt_rocker " + legs, pale=False, view=(1, -1.3, 0.9), size=(1600, 1100), labels=[
        ("front left  1 2 3", (113, 45, 173), (170, -90)), ("front right  4 5 6", (125, -43, 150), (330, 60)),
        ("rear left  7 8 9", (-113, 45, 173), (-60, -120)), ("rear right  10 11 12", (-113, -45, 173), (-260, -60))])
    # deck
    shot(P, o("c1"), old="deck_1", view=(1, -1.3, 1.1), size=(1600, 1100), new=[
        ("pcb_esp32 blk_esp32_* hdr_esp32_?", (0, 0, 30)), ("pcb_adapter blk_adapter_*", (0, 0, 30)),
        ("m2s_adapter_?", (0, 0, 52), (0, 0, 0), "each"), ("pcb_buck blk_buck_*", (0, 0, 30)), ("pcb_imu", (0, 0, 30)),
        ("pcb_power blk_power_*", (0, 0, 30))],
        labels=[("ESP32", (56, 20, 164), (190, -90)), ("servo adapter, 4 x M2", (-51, 18, 164), (-170, -130)),
                ("5 V converter", (43, -25, 160), (230, 30)), ("IMU, flat", (0, -34, 160), (130, 150)),
                ("power board", (-61, -27, 160), (-230, 40))])
    shot(P, o("c3"), old=body + " swt_rocker " + legs, view=(1, -1.3, 0.9), size=(1600, 1250), new=[
        ("deck_1 " + BOARDS, (0, 0, 50)), ("scr8_deck_?", (0, 0, 85), (0, 0, 0), "each")],
        labels=[("4 x M3 x 8", (50.5, -45, 216), (240, -40))])
    # battery, from below
    everything = body + " swt_rocker deck_1 scr8_deck_? " + BOARDS + " " + legs
    shot(P, o("d1"), old=everything, turn=FLIP, view=(1, -1.3, 0.9), size=(1600, 1250), new=[
        ("bat_pack", (0, 0, 45)), ("battery_door_1", (0, 0, 80)), ("scr8_door_?", (0, 0, 110), (0, 0, 0), "each")],
        labels=[("rails towards the battery", (-59, 0, 13), (-250, -40)), ("2 x M3 x 8", (0, 24.5, -18), (240, -70)),
                ("plug at the rear", (-52, 0, 68), (-260, 30))])
    shot(P, o("done"), old="*", pale=False, view=(1, 1.3, 0.6), size=(1700, 1250))


def render(P, out, root):
    o = lambda n: os.path.join(out, n + ".png")  # noqa: E731
    bench_shots(bench.load(root), o)
    body_shots(P, o)
    for src, dst in WIRING.items():           # the wiring diagrams are drawn by hardware/schematics/gen_wiring.py
        shutil.copyfile(os.path.join(root, "hardware", "schematics", src + ".png"), o(dst))
