"""Parameters, the stack-up of the design and small shape helpers shared by every part.

Canonical leg: front left (FL). Everything is built for FL in the body frame (x forward, y left,
z up, origin at the body centre at the height of the abduction axes); the other three legs are
its mirror images.
"""
import math
import pathlib
import tomllib

import cadquery as cq

HERE = pathlib.Path(__file__).parent
P = tomllib.loads((HERE.parent / "params.toml").read_text())
S, LEG, BODY, BR, LK, F = P["servo"], P["leg"], P["body"], P["bracket"], P["link"], P["fasteners"]
V = cq.Vector
EPS = 0.01                       # shared tolerance: overshoot of cutting tools, mm

# ---- servo, derived --------------------------------------------------------------------------
SL, SW, SH = S["body_length_mm"], S["body_width_mm"], S["body_height_mm"]
HALF_H = SH / 2                  # centre plane to either mounting face
HORN = S["horn_span_mm"] / 2     # centre plane to the outer face of a horn
AX = S["axis_from_end_mm"]
FAR = SL - AX                    # axis to the far end
HORN_PROUD = HORN - HALF_H       # horn face above the mounting face
TOP_ROWS = (S["top_holes_from_horn_end_mm"] - AX, S["top_holes_from_horn_end_mm"] - AX + S["top_holes_along_mm"])
REAR_ROWS = (S["rear_holes_from_horn_end_mm"] - AX, S["rear_holes_from_horn_end_mm"] - AX + S["rear_holes_along_mm"])
HOLE_Y = S["top_holes_across_mm"] / 2
WINDOW = (-4.0, 19.0, 8.0)       # rear-face window: along from, along to, half width (shaft and connectors)

# ---- stack-up along x: bay, bulkhead, abduction servo, bracket plate, hip pitch servo ----------
CL = BODY["clearance_mm"]
BAY = BODY["bay_length_mm"] / 2
WALL = BODY["wall_mm"]
X_REAR_A = BAY + WALL                        # rear face of the abduction servo
X_END = X_REAR_A + SH                        # end of floor and deck
X_A = X_REAR_A + HALF_H                      # centre plane of the abduction servo
X_HORN_A = X_A + HORN                        # face the bracket bolts to
X_PLATE = X_HORN_A + BR["plate_mm"]
HIP_X = X_PLATE + BR["gap_mm"] + SW / 2      # hip pitch axis
HIP_Y, HIP_DZ = LEG["hip_y_mm"], LEG["hip_dz_mm"]
L1, L2, FOOT_R = LEG["thigh_mm"], LEG["shin_mm"], LEG["foot_radius_mm"]
# ---- stack-up along y: bracket wall, hip pitch servo, thigh plate, shin plate, foot ------------
T_THIGH, T_SHIN, GAP = LK["thigh_plate_mm"], LK["shin_plate_mm"], LK["shin_gap_mm"]
TONGUE_W, TONGUE_T, TONGUE_L = LK["foot_tongue_mm"]
Y_FOOT = HIP_Y + LEG["foot_offset_y_mm"]                         # leg plane
Y_SHIN_OUT = Y_FOOT + TONGUE_T / 2                               # outboard face of the shin
Y_SHIN_IN = Y_SHIN_OUT - T_SHIN
Y_THIGH_OUT = Y_SHIN_IN - GAP
Y_THIGH_IN = Y_THIGH_OUT - T_THIGH                               # = face of the hip pitch horn
Y_P = Y_THIGH_IN - HORN                                          # centre plane of the hip pitch servo
Y_REAR_P = Y_P - HALF_H                                          # bracket wall, outboard face
Y_K = Y_THIGH_IN - HALF_H                                        # knee servo: top face on the thigh plate
Y_HORN_K = Y_K + HORN
# ---- heights ------------------------------------------------------------------------------------
Z_FLOOR = -(SW / 2 + CL)                     # top of the floor
Z_DECK = SW / 2 + CL                         # underside of the deck
HW = BODY["half_width_mm"]
STAND = P["gait"]["stand_height_mm"]
Z0 = STAND + FOOT_R                          # abduction axes above the floor when standing
REACH = STAND + HIP_DZ                       # hip pitch axis to foot centre when standing
HIP_ANGLE = math.degrees(math.acos((REACH**2 + L1**2 - L2**2) / (2 * REACH * L1)))
KNEE_ANGLE = 180.0 - math.degrees(math.acos((L1**2 + L2**2 - REACH**2) / (2 * L1 * L2)))
SCREW_HORN = 6                                # M3 x 6 into every horn


def check_stackup():
    """The kinematic numbers in params.toml must be the ones this stack-up produces."""
    bad = []
    if abs(HIP_X - LEG["hip_x_mm"]) > 0.05:
        bad.append(f"leg.hip_x_mm is {LEG['hip_x_mm']} but the CAD stack-up gives {HIP_X:.3f}")
    if Y_REAR_P - BR["wall_mm"] < 2.0:
        bad.append("the hip pitch servo is too close to the centre line")
    return bad


def box(x0, x1, y0, y1, z0, z1):
    return cq.Solid.makeBox(x1 - x0, y1 - y0, z1 - z0, V(x0, y0, z0))


def cyl(p, d, dia, length):
    """Cylinder from point p along direction d."""
    return cq.Solid.makeCylinder(dia / 2, length, V(*p), V(*d))


def prism_xz(points, y0, y1):
    """Polygon given as (x, z) points, extruded from y0 to y1."""
    wp = cq.Workplane(cq.Plane(origin=(0, y0, 0), xDir=(1, 0, 0), normal=(0, 1, 0)))
    return wp.polyline([(x, -z) for x, z in points]).close().extrude(y1 - y0).val()


def fuse(first, *rest):
    out = first
    for r in rest:
        out = out.fuse(r)
    return out.clean()


def cut(first, *tools):
    out = first
    for t in tools:
        out = out.cut(t)
    return out.clean()


def frame(origin, x_dir, z_dir):
    """Location that maps a part's local x and z axes onto the given directions at `origin`."""
    return cq.Location(cq.Plane(origin=origin, xDir=x_dir, normal=z_dir))


def rot_y(deg, about=(0, 0, 0)):
    return cq.Location(V(*about)) * cq.Location(V(0, 0, 0), V(0, 1, 0), deg) * cq.Location(V(*[-a for a in about]))


def mirror(shape, fore, side):
    """The copy of an FL shape for the leg with the given fore (+1 front) and side (+1 left)."""
    if side < 0:
        shape = shape.mirror("XZ")
    if fore < 0:
        shape = shape.mirror("YZ")
    return shape


def m3_hole(p, d, length, cbore=0.0):
    """Clearance hole from p along d; with `cbore` a counterbore of that depth at p."""
    tool = cyl(p, d, F["m3_clear_mm"], length)
    if cbore > 0:
        tool = tool.fuse(cyl([a - b * EPS for a, b in zip(p, d)], d, F["m3_cbore_dia_mm"], cbore + EPS))
    return tool


def m2_hole(p, d, length, cbore=0.0):
    tool = cyl(p, d, F["m2_clear_mm"], length)
    if cbore > 0:
        tool = tool.fuse(cyl([a - b * EPS for a, b in zip(p, d)], d, F["m2_cbore_dia_mm"], cbore + EPS))
    return tool


def insert_hole(p, d):
    """Hole for an M3 heat-set insert with its mouth at p, pressed along d."""
    return cyl([a - b * EPS for a, b in zip(p, d)], d, F["insert_hole_mm"], F["insert_length_mm"] + 0.8 + EPS)


def horn_pattern():
    """(u, v) offsets of the four horn holes from the axis."""
    r = S["horn_bolt_circle_mm"] / 2
    return [(r, 0), (0, r), (-r, 0), (0, -r)]
