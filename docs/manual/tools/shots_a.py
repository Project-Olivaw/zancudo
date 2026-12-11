"""Pictures for the cover, the map, the parts pages, the fit test and the inserts."""
import os

import bench
from scene import shot

FLIP = [[1, 0, 0, 0], [0, -1, 0, 0], [0, 0, -1, 0], [0, 0, 0, 1]]      # robot on its back
ISO = (1, -1.3, 0.8)


def leg(name, with_abd=False):
    """Patterns for one whole leg (without its abduction servo unless asked)."""
    parts = ("hip_bracket_{0} thigh_{0} shin_{0} foot_{0} ref_servo_hip_{0} ref_servo_knee_{0} ref_horn_hip_{0} "
             "ref_horn_knee_{0} scr6_hip_{0}_? scr8_knee_{0}_? scr10_foot_{0} m2s_hip_{0}_? m2s_knee_{0}_? ins_foot_{0}")
    if with_abd:
        parts += " ref_servo_abd_{0} ref_horn_abd_{0} m2s_abd_{0}_? scr6_abd_{0}_?"
    return parts.format(name)


BOARDS = "pcb_* blk_* hdr_* m2s_adapter_?"
THUMBS = {  # name -> (pattern, view, turn)
    "body": ("body_1", (1, -1.3, 1.1), None), "deck": ("deck_1", (1, -1.3, 1.1), None),
    "battery_door": ("battery_door_1", (1, -1.3, 1.1), FLIP), "hip_bracket": ("hip_bracket_fl", (1.2, 0.5, 0.6), None),
    "thigh": ("thigh_fl", (0.4, -1, 0.3), None), "shin": ("shin_fl", (0.4, -1, 0.3), None),
    "foot": ("foot_fl", (0.6, 1, 0.8), None),
    "servo": ("ref_servo_knee_fl ref_horn_knee_fl", (0.5, 1, 0.5), None),
    "esp32": ("pcb_esp32 blk_esp32_* hdr_esp32_*", ISO, None), "adapter": ("pcb_adapter blk_adapter_*", ISO, None),
    "buck": ("pcb_buck blk_buck_*", ISO, None), "imu": ("pcb_imu", ISO, None),
    "power": ("pcb_power blk_power_*", ISO, None), "battery": ("bat_pack", ISO, None),
    "switch": ("swt_rocker", (1, 1.3, 0.8), None), "m2": ("m2s_adapter_1", (1, -1.3, 0.5), None),
    "insert": ("ins_deck_1", (1, -1.3, 0.6), None),
}


def render(P, out, root):
    o = lambda n: os.path.join(out, n + ".png")  # noqa: E731
    B = bench.load(root)
    shot(P, o("hero"), old="*", pale=False, view=(1, -1.3, 0.7), size=(1700, 1250))
    shot(P, o("hero-side"), old="*", pale=False, view=(0.02, -1, 0.1), size=(1700, 900))
    shot(P, o("hero-front"), old="*", pale=False, view=(1, 0.02, 0.1), size=(1300, 900))
    body = "body_1 swt_rocker ins_deck_* ins_door_*"
    deck = "deck_1 scr8_deck_? " + BOARDS
    door = "battery_door_1 bat_pack scr8_door_?"
    shot(P, o("map"), pale=False, view=(1, -1.3, 0.75), size=(1700, 1500), new=[
        (body, (0, 0, 0)), (deck, (0, 0, 70), (0, 0, 0), "none"), (door, (0, 0, -60), (0, 0, 0), "none"),
        (leg("fl", True) + " " + leg("fr", True), (70, 0, 0), (0, 0, 0), "none"),
        (leg("rl", True) + " " + leg("rr", True), (-70, 0, 0), (0, 0, 0), "none")],
        labels=[("A  leg x 4", (240, -66, 70), (170, 110)), ("B  body", (-60, -53, 110), (-260, 150)),
                ("C  deck", (-94, -53, 198), (-190, -40)), ("D  battery", (0, -31, 38), (-200, 110))], lsize=40)
    for name, (pat, view, turn) in THUMBS.items():
        shot(P, o("part-" + name), old=pat, pale=False, view=view, turn=turn, size=(700, 600))
    shot(B, o("part-bench_stand"), old="bench_stand_1", pale=False, view=(1, -1.3, 0.6), size=(700, 600))
    shot(B, o("part-fit_servo"), old="fit_servo_1", pale=False, view=(1, -1.3, 1.2), size=(700, 600))
    # fit test: the plate alone, with what each feature checks
    shot(B, o("fit-servo"), old="fit_servo_1", pale=False, view=(0.6, -1, 1.6), size=(1300, 900), labels=[
        ("4 x M2: the servo case", (64.8, -120.2, 4), (-150, 150)), ("cable window", (64, -110, 4), (-260, 20)),
        ("4 x M3: the horn", (86.6, -86.6, 4), (170, -60)), ("M3 insert", (51.4, -86.6, 4), (-150, -70))])
    # inserts
    shot(P, o("ins-body-top"), old="body_1", view=(1, -1.3, 1.3), size=(1500, 950),
         new=[("ins_deck_?", (0, 0, 26), (0, 0, 0), "each")], labels=[("4 x deck post", (50.5, -45, 150), (190, -20))])
    shot(P, o("ins-body-under"), old="body_1", turn=FLIP, view=(1, -1.3, 1.3), size=(1500, 950),
         new=[("ins_door_?", (0, 0, 26), (0, 0, 0), "each")], labels=[("2 x door post", (0, 24.5, 70), (220, -60))])
    shot(P, o("ins-shin"), old="shin_fl", new=[("ins_foot_fl", (0, 18, 0))], view=(0.5, 1, 0.3), size=(900, 800),
         labels=[("from the outer face", (112.8, 88.7, 12), (190, 60))])
