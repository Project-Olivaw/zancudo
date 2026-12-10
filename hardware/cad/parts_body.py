"""Printed parts of the body, in the body frame: the tub, the deck, the battery door, and the two
bench pieces (the one-leg stand and the servo fit test)."""
from geom import (AX, BAY, BODY, EPS, F, FAR, HIP_Y, HOLE_Y, HW, P, REAR_ROWS, S, SH, SW, TOP_ROWS, WALL, WINDOW,
                  X_END, X_REAR_A, Z_DECK, Z_FLOOR, box, cut, cyl, fuse, horn_pattern, insert_hole, m2_hole, m3_hole, prism_xz)

B = P["boards"]
POST = BODY["post_dia_mm"]
PX, PY = BODY["post_xy_mm"]
DOOR_Y = BODY["door_post_y_mm"]
OPEN_X, OPEN_Y = (v / 2 for v in BODY["door_opening_mm"])
Z_UNDER = Z_FLOOR - WALL                     # underside of the floor
Z_TOP = Z_DECK + WALL                        # top of the deck
SWITCH = (20.0, 13.0)                        # rocker switch cut-out, as on the walker
# Where the boards sit on the deck: centre (x, y). The IMU is at the middle.
ESP32_AT, ADAPTER_AT, BUCK_AT, IMU_AT, POWER_AT = (30.0, 20.0), (-30.0, 18.0), (32.0, -25.0), (0.0, -27.0), (-38.0, -27.0)
POWER_MM = (46.0, 28.0, 1.6)                 # the piece of prototype board that is the star point
RAIL_H = 4.5                                 # ESP32 sits on two rails, pins up


def servo_seat(sy):
    """Cutting tools for one abduction servo's rear face on a bulkhead at +x: window and screw holes."""
    a0, a1, hw = WINDOW
    y0, y1 = sorted((sy * (HIP_Y - a0), sy * (HIP_Y - a1)))
    tools = [box(BAY - EPS, X_REAR_A + EPS, y0, y1, -hw, hw)]
    for row in REAR_ROWS:
        for sz in (-1, 1):
            tools.append(m2_hole((BAY - EPS, sy * (HIP_Y - row), sz * HOLE_Y), (1, 0, 0), WALL + 2 * EPS))
    return tools


def body():
    """The tub: floor, two bulkheads that carry the abduction servos, bay walls, insert posts."""
    sw = BODY["side_wall_mm"]
    solids = [box(-X_END, X_END, -HW, HW, Z_UNDER, Z_FLOOR)]
    for sx in (-1, 1):
        x0, x1 = sorted((sx * BAY, sx * X_REAR_A))
        solids.append(box(x0, x1, -HW, HW, Z_FLOOR - EPS, Z_DECK))
    for sy in (-1, 1):
        y0, y1 = sorted((sy * (HW - sw), sy * HW))
        solids.append(box(-BAY - EPS, BAY + EPS, y0, y1, Z_FLOOR - EPS, Z_DECK))
        solids.append(cyl((0, sy * DOOR_Y, Z_FLOOR - EPS), (0, 0, 1), POST, Z_DECK - Z_FLOOR + EPS))
        for sx in (-1, 1):
            solids.append(cyl((sx * PX, sy * PY, Z_FLOOR - EPS), (0, 0, 1), POST, Z_DECK - Z_FLOOR + EPS))
    tub = fuse(*solids)
    tools = [box(-OPEN_X, OPEN_X, -OPEN_Y, OPEN_Y, Z_UNDER - EPS, Z_FLOOR + EPS)]
    slot = BODY["cable_slot_mm"] / 2
    for sx in (-1, 1):
        x0, x1 = sorted((sx * (BAY - EPS), sx * (X_REAR_A + EPS)))
        tools.append(box(x0, x1, -slot, slot, -8.0, Z_DECK + EPS))
        for sy in (-1, 1):
            tools += [t.mirror("YZ") if sx < 0 else t for t in servo_seat(sy)]
            tools.append(insert_hole((sx * PX, sy * PY, Z_DECK), (0, 0, -1)))
    for sy in (-1, 1):
        tools.append(insert_hole((0, sy * DOOR_Y, Z_UNDER), (0, 0, 1)))
    tools.append(box(18.0, 18.0 + SWITCH[0], HW - sw - EPS, HW + EPS, -SWITCH[1] / 2, SWITCH[1] / 2))
    return cut(tub, *tools)


def deck():
    """Lid over the bay and the servos; the boards live on top."""
    plate = box(-X_END, X_END, -HW, HW, Z_DECK, Z_TOP)
    (ex, ey), (el, ew, _) = ESP32_AT, B["esp32_mm"]
    for sy in (-1, 1):                       # two rails under the long edges of the ESP32
        y = ey + sy * (ew / 2 - 1.0)
        plate = plate.fuse(box(ex - el / 2, ex + el / 2, y - 1.0, y + 1.0, Z_TOP - EPS, Z_TOP + RAIL_H))
    (ax, ay), (hx, hy) = ADAPTER_AT, B["adapter_holes_mm"]
    tools = []
    for sx in (-1, 1):
        for sy in (-1, 1):
            p = (ax + sx * hx / 2, ay + sy * hy / 2)
            plate = plate.fuse(cyl((*p, Z_TOP - EPS), (0, 0, 1), 6.0, 4.0 + EPS))
            tools.append(cyl((*p, Z_DECK - EPS), (0, 0, 1), F["m2_pilot_mm"], WALL + 4.0 + 2 * EPS))
            tools.append(m3_hole((sx * PX, sy * PY, Z_TOP), (0, 0, -1), WALL + EPS))
    for sx in (-1, 1):                       # cable-tie slots either side of the ESP32, cable ports at the ends
        tools.append(box(ex + sx * 14.0 - 1.5, ex + sx * 14.0 + 1.5, ey - ew / 2 - 3.2, ey - ew / 2 - 1.2, Z_DECK - EPS, Z_TOP + EPS))
        tools.append(box(ex + sx * 14.0 - 1.5, ex + sx * 14.0 + 1.5, ey + ew / 2 + 1.2, ey + ew / 2 + 3.2, Z_DECK - EPS, Z_TOP + EPS))
        tools.append(box(sx * 50.0 - 4.5, sx * 50.0 + 4.5, -14.0, 14.0, Z_DECK - EPS, Z_TOP + EPS))
    return cut(plate.clean(), *tools)


def battery_door():
    """Belly hatch: carries the battery on two rails sized to press it against the deck."""
    m, t = BODY["door_margin_mm"], BODY["door_mm"]
    z1 = Z_UNDER
    plate = fuse(box(-OPEN_X - m, OPEN_X + m, -OPEN_Y - m, OPEN_Y + m, z1 - t, z1),
                 *[cyl((0, sy * DOOR_Y, z1 - t), (0, 0, 1), 13.0, t) for sy in (-1, 1)])
    lift = (Z_DECK - z1) - P["battery"]["size_mm"][2] - 1.0          # 1 mm left for a strip of foam
    for sy in (-1, 1):
        plate = plate.fuse(box(-OPEN_X + 4, OPEN_X - 4, sy * 10.0 - 3.0, sy * 10.0 + 3.0, z1 - EPS, z1 + lift))
    tools = [m3_hole((0, sy * DOOR_Y, z1 - t), (0, 0, 1), t + EPS) for sy in (-1, 1)]
    return cut(plate.clean(), *tools), z1 + lift


def bench_stand():
    """One-leg stand: an upright with the same servo seat as the body, on a base to clamp down.
    Built with the abduction axis on the x axis at the origin, like the front left seat moved to y = 0."""
    st = P["stand"]
    w, h = st["width_mm"] / 2, st["axis_height_mm"]
    length, t = st["base_mm"]
    x0 = X_REAR_A - 5.0                       # upright: 5 mm thick, its front face is the servo seat
    upright = box(x0, X_REAR_A, -w, w, -h, SW / 2 + 8.0)
    shelf = box(X_REAR_A - EPS, X_END, -w, w, Z_FLOOR - WALL, Z_FLOOR)
    base = box(x0 - 45.0, x0 - 45.0 + length, -w, w, -h, -h + t)
    def rib(y):
        return prism_xz([(x0 - 45.0, -h + t), (x0 + EPS, -h + t), (x0 + EPS, -h + 70.0)], y - 2.0, y + 2.0)
    part = fuse(upright, shelf, base, rib(-w + 2.0), rib(w - 2.0))
    a0, a1, hw = WINDOW
    y_axis = 10.0                             # servo axis off-centre so the whole servo sits on the upright
    tools = [box(x0 - EPS, X_REAR_A + EPS, y_axis - a1, y_axis - a0, -hw, hw)]
    for row in REAR_ROWS:
        for sz in (-1, 1):
            tools.append(m2_hole((x0 - EPS, y_axis - row, sz * HOLE_Y), (1, 0, 0), 5.0 + 2 * EPS, 2.0))
    for sy in (-1, 1):                        # two holes to screw the base to a board
        tools.append(cyl((x0 + 70.0, sy * (w - 9.0), -h - EPS), (0, 0, 1), 4.5, t + 2 * EPS))
    return cut(part, *tools), y_axis


def fit_servo():
    """Fit test: one plate with both screw patterns of the servo case, a horn pattern and an insert."""
    t = 4.0
    plate = box(-AX - 3, FAR + 3, -SW / 2 - 3, SW / 2 + 22, 0, t)
    tools = []
    for row in REAR_ROWS:
        for sy in (-1, 1):
            tools.append(m2_hole((row, sy * HOLE_Y, -EPS), (0, 0, 1), t + 2 * EPS))
    a0, a1, hw = WINDOW
    tools.append(box(a0, a1, -hw, hw, -EPS, t + EPS))
    cx, cy = FAR - 12.0, SW / 2 + 11.0        # horn pattern beside the servo outline
    tools.append(cyl((cx, cy, -EPS), (0, 0, 1), 7.0, t + 2 * EPS))
    for u, v in horn_pattern():
        tools.append(m3_hole((cx + u, cy + v, t), (0, 0, -1), t + EPS, 0.4))
    tools.append(insert_hole((-AX + 5.0, cy, t), (0, 0, -1)))
    for row in TOP_ROWS:                      # the output-face pattern, marked by two shallow dimples per row
        for sy in (-1, 1):
            tools.append(cyl((row, sy * HOLE_Y, t - 0.6), (0, 0, 1), 1.2, 0.6 + EPS))
    return cut(plate, *tools)


__all__ = ["body", "deck", "battery_door", "bench_stand", "fit_servo", "S", "SH"]
