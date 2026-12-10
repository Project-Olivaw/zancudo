"""Bought parts as plain reference bodies: servos, horns, boards, battery, screws, inserts.

A servo is modelled in its own frame: origin on the output axis at mid-height, +z out of the
output shaft, +x along the case away from the horn end, so the case spans x from -AX to FAR.
"""
import cadquery as cq

from geom import AX, F, FAR, HALF_H, HORN, P, S, SW, V, box, cyl, fuse  # noqa: F401 (box, cyl re-exported)

B = P["boards"]


def servo_case():
    core = S["core_height_mm"] / 2
    covers = fuse(box(7.0, FAR, -SW / 2, SW / 2, core, HALF_H), box(7.0, FAR, -SW / 2, SW / 2, -HALF_H, -core))
    covers = covers.cut(cyl((0, 0, -HALF_H - 1), (0, 0, 1), S["horn_dia_mm"] + 1.6, 2 * HALF_H + 2))
    shaft = cyl((0, 0, -core - S["rear_shaft_proud_mm"]), (0, 0, 1), S["rear_shaft_dia_mm"], S["rear_shaft_proud_mm"])
    spline = cyl((0, 0, core), (0, 0, 1), S["spline_dia_mm"], HORN - S["horn_thickness_mm"] - core)
    plugs = box(S["connector_from_axis_mm"] - 3, S["connector_from_axis_mm"] + 3, -7.6, 7.6, -HALF_H - 1.0, -HALF_H)
    return fuse(box(-AX, FAR, -SW / 2, SW / 2, -core, core), covers, shaft, spline, plugs)


def servo_horn():
    return cyl((0, 0, HORN - S["horn_thickness_mm"]), (0, 0, 1), S["horn_dia_mm"], S["horn_thickness_mm"])


def screw(seat, out, length, dia=3.0, head=None, head_h=None):
    """Button-head screw: `seat` is the point under the head, `out` the unit vector towards the head."""
    head = head or F["m3_head_dia_mm"]
    head_h = head_h or F["m3_head_mm"]
    o = V(*out)
    s = V(*seat)
    return cyl(s.toTuple(), o.toTuple(), head, head_h).fuse(cyl((s - o * length).toTuple(), o.toTuple(), dia, length))


def m2_screw(seat, out, length=6):
    return screw(seat, out, length, dia=2.0, head=F["m2_head_dia_mm"], head_h=F["m2_head_mm"])


def insert(mouth, into):
    return cyl(mouth, into, F["insert_dia_mm"], F["insert_length_mm"])


def board(center, size, z):
    """A board lying flat: centre (x, y), size (x, y, thickness), underside at z."""
    (cx, cy), (lx, ly, t) = center, size
    return box(cx - lx / 2, cx + lx / 2, cy - ly / 2, cy + ly / 2, z, z + t)


def battery(z_under):
    lx, ly, lz = P["battery"]["size_mm"]
    return box(-lx / 2, lx / 2, -ly / 2, ly / 2, z_under, z_under + lz)


def bbox_mass(shape, mass_g):
    """(mass, centre of mass, inertia about it in g mm^2) of a reference body with uniform density."""
    vol = shape.Volume()
    com = cq.Shape.centerOfMass(shape)
    m = cq.Shape.matrixOfInertia(shape)
    k = mass_g / vol
    return mass_g, com, [[m[i][j] * k for j in range(3)] for i in range(3)]
