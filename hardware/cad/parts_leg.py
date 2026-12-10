"""Printed parts of one leg, built for the front left leg.

hip_bracket is in the body frame. thigh, shin and foot are in the thigh frame (origin on the hip
pitch axis, y as in the body frame, the link pointing down -z) so layout.py can pose them.
"""
import cadquery as cq

from geom import (BR, EPS, F, FOOT_R, HIP_DZ, HIP_X, HIP_Y, HOLE_Y, HORN_PROUD, L1, L2, LK, REAR_ROWS, S, SCREW_HORN,
                  SW, T_SHIN, T_THIGH, TONGUE_L, TONGUE_T, TONGUE_W, TOP_ROWS, WINDOW, X_HORN_A, X_PLATE,
                  Y_FOOT, Y_HORN_K, Y_REAR_P, Y_SHIN_IN, Y_SHIN_OUT, Y_THIGH_IN, Y_THIGH_OUT, AX, FAR,
                  box, cut, cyl, fuse, horn_pattern, insert_hole, m2_hole, m3_hole, prism_xz)

ENGAGE = LK["horn_engage_mm"]


def hip_bracket():
    """Plate on the abduction horn, wall for the hip pitch servo, shelf between them."""
    wall = BR["wall_mm"]
    y0, y1 = Y_REAR_P - wall, HIP_Y + 11.0
    z_top = HIP_DZ + FAR + 1.4
    x1 = HIP_X + SW / 2 + 1.0
    plate = box(X_HORN_A, X_PLATE, y0, y1, -11.0, z_top)
    back = box(X_PLATE - EPS, x1, y0, Y_REAR_P, HIP_DZ - AX - 1.4, z_top)
    shelf = box(X_PLATE - EPS, x1, y0, y1, HIP_DZ - AX - 3.4, HIP_DZ - AX - 0.4)
    part = fuse(plate, back, shelf)
    tools = [cyl((X_HORN_A - EPS, HIP_Y, 0), (1, 0, 0), 7.0, BR["plate_mm"] + 2 * EPS)]
    depth = BR["plate_mm"] - (SCREW_HORN - ENGAGE)
    for u, v in horn_pattern():
        tools.append(m3_hole((X_PLATE, HIP_Y + u, v), (-1, 0, 0), BR["plate_mm"] + EPS, depth))
    a0, a1, hw = WINDOW                      # rear-face window of the hip pitch servo (along = +z)
    tools.append(box(HIP_X - hw, HIP_X + hw, y0 - EPS, Y_REAR_P + EPS, HIP_DZ + a0, HIP_DZ + a1))
    for row in REAR_ROWS:
        for sx in (-1, 1):
            tools.append(m2_hole((HIP_X + sx * HOLE_Y, y0 - EPS, HIP_DZ + row), (0, 1, 0), wall + 2 * EPS))
    return cut(part, *tools)


def thigh():
    """Flat plate: hip pitch horn at the top, knee servo screwed on by its output face below."""
    hw = LK["thigh_width_mm"] / 2
    y0, y1 = Y_THIGH_IN, Y_THIGH_OUT
    z_end = -(L1 + AX + 1.5)
    plate = fuse(box(-hw, hw, y0, y1, z_end, 0), cyl((0, y0, 0), (0, 1, 0), 2 * hw, T_THIGH))
    fl = LK["thigh_flange_mm"]
    for sx in (-1, 1):                       # flanges hug the knee servo's long sides
        x0, x1 = sorted((sx * (hw - fl), sx * hw))
        plate = plate.fuse(box(x0, x1, y0 - LK["thigh_flange_depth_mm"], y0 + EPS, z_end, -24.0))
    tools = [cyl((0, y0 - EPS, 0), (0, 1, 0), 7.0, T_THIGH + 2 * EPS),
             cyl((0, y0 - EPS, -L1), (0, 1, 0), LK["knee_window_dia_mm"], T_THIGH + 2 * EPS)]
    depth = T_THIGH - (SCREW_HORN - ENGAGE)
    for u, v in horn_pattern():
        tools.append(m3_hole((u, y1, v), (0, -1, 0), T_THIGH + EPS, depth))
    for row in TOP_ROWS:                     # knee servo: output-face holes, rows towards the hip
        for sx in (-1, 1):
            tools.append(m2_hole((sx * HOLE_Y, y1, -L1 + row), (0, -1, 0), T_THIGH + EPS, F["m2_head_mm"] + 0.1))
    return cut(plate.clean(), *tools)


def shin():
    """Blade with a hub that reaches the knee horn through the thigh, and a tongue for the foot."""
    y0, y1 = Y_SHIN_IN, Y_SHIN_OUT
    rk, wf = LK["shin_width_knee_mm"] / 2, LK["shin_width_foot_mm"] / 2
    z_tip = -(L2 + TONGUE_L / 2)
    blade = prism_xz([(-rk, 0), (rk, 0), (wf, -(L2 - TONGUE_L)), (wf, z_tip), (-wf, z_tip), (-wf, -(L2 - TONGUE_L))], y0, y1)
    disc = cyl((0, y0, 0), (0, 1, 0), 2 * rk, T_SHIN)
    hub = cyl((0, Y_HORN_K, 0), (0, 1, 0), S["horn_dia_mm"] - 0.8, y0 - Y_HORN_K + EPS)
    tongue = box(-TONGUE_W / 2, TONGUE_W / 2, y1 - TONGUE_T, y1, z_tip, -(L2 - TONGUE_L / 2))
    part = fuse(blade, disc, hub, tongue)
    total = y1 - Y_HORN_K
    tools = [cyl((0, Y_HORN_K - EPS, 0), (0, 1, 0), 7.0, 2.6 + EPS)]          # head of the horn's centre screw
    for u, v in horn_pattern():
        tools.append(m3_hole((u, y1, v), (0, -1, 0), total + EPS, total - (8 - ENGAGE)))
    tools.append(insert_hole((0, y1, -L2), (0, -1, 0)))
    return cut(part, *tools)


def foot():
    """TPU ball pushed onto the shin's tongue and held by one screw."""
    c = (0, Y_FOOT, -L2)
    ball = cq.Solid.makeSphere(FOOT_R, cq.Vector(*c), cq.Vector(0, 0, 1))
    top = -(L2 - TONGUE_L / 2)
    ball = ball.cut(box(-20, 20, Y_FOOT - 20, Y_FOOT + 20, top, top + 20))
    slot = box(-TONGUE_W / 2, TONGUE_W / 2, Y_FOOT - TONGUE_T / 2, Y_FOOT + TONGUE_T / 2, -(L2 + TONGUE_L / 2), top + EPS)
    seat = Y_SHIN_OUT + 4.0                   # 4 mm of TPU under the screw head
    screw = fuse(cyl((0, Y_SHIN_OUT - EPS, -L2), (0, 1, 0), F["m3_clear_mm"], FOOT_R),
                 cyl((0, seat, -L2), (0, 1, 0), F["m3_cbore_dia_mm"] + 0.6, FOOT_R))
    return cut(ball, slot, screw)


FOOT_SCREW_SEAT = Y_SHIN_OUT + 4.0
HORN_PROUD_MM = HORN_PROUD
