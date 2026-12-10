"""Preliminary pictures."""
import os
from scene import shot

def render(P, out, root):
    o = lambda n: os.path.join(out, n + ".png")
    print(sorted(P)[:200])
    shot(P, o("hero"), old="*", pale=False, view=(1, -1.3, 0.8), size=(1700, 1250))
    shot(P, o("side"), old="*", pale=False, view=(0, -1, 0.05), size=(1700, 1000))
    shot(P, o("front"), old="*", pale=False, view=(1, 0, 0.05), size=(1700, 1000))
    shot(P, o("top"), old="*", pale=False, view=(0.01, -0.01, 1), size=(1700, 1000))
    shot(P, o("under"), old="*", pale=False, view=(1, -1.3, -0.9), size=(1700, 1250))
    shot(P, o("leg"), old="*_fl *_fl_?", pale=False, view=(0.3, 1, 0.3), size=(1500, 1250))
    shot(P, o("leg2"), old="*_fl *_fl_?", pale=False, view=(1, -1, 0.3), size=(1500, 1250))
