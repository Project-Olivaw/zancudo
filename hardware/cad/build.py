"""Zancudo's CAD, in code. Reads ../params.toml and writes the assembly STEP, one STEP and one STL
per printed part, links.toml for the simulator and CAD_REPORT.md. Run ./cad.sh.

  build.py            everything
  build.py --quick    no travel sweep (the slow interference check over the joint ranges)

Components are named so the manual can select them: body_1, thigh_fl, ref_servo_knee_rr,
scr6_hip_fl_2 ... Bought parts are plain reference bodies (ref_, pcb_, blk_, bat_, scr*_, m2s_, ins_).
"""
import sys

import cadquery as cq

import checks
import layout
import report
from geom import HERE, P, V, Z0, check_stackup

BED = P["print"]["bed_mm"]
# printed part -> (how many, rotation to print orientation as (axis, degrees) or None, note)
PRINTS = {
    "fit_servo": (1, None, "print this first: docs/manual, fit test"),
    "bench_stand": (1, ((1, 0, 0), 90), "on its side: the upright and the base are both walls"),
    "body": (1, None, "floor down, open top"),
    "deck": (1, None, "underside down"),
    "battery_door": (1, ((1, 0, 0), 180), "outer face down, rails up"),
    "hip_bracket_a": (2, ((0, 1, 0), 90), "horn face down; front left and rear right"),
    "hip_bracket_b": (2, ((0, 1, 0), 90), "horn face down; front right and rear left"),
    "thigh": (4, ((1, 0, 0), 90), "outer face down, flanges up; the same part on all four legs"),
    "shin": (4, ((1, 0, 0), 90), "outer face down, hub up"),
    "foot": (4, ((1, 0, 0), 180), "flat face down, TPU"),
}


def solid_of(name):
    if name == "hip_bracket_a":
        return layout.part("hip_bracket")
    if name == "hip_bracket_b":
        return layout.part("hip_bracket").mirror("XZ")
    return layout.part(name)


def export_parts():
    rows, problems = [], []
    for sub in ("step", "stl"):
        (HERE / sub).mkdir(exist_ok=True)
    for name, (qty, turn, note) in PRINTS.items():
        solid = solid_of(name)
        if not solid.isValid():
            problems.append(f"{name} is not a valid solid")
        flat = solid.rotate(V(0, 0, 0), V(*turn[0]), turn[1]) if turn else solid
        bb = flat.BoundingBox()
        if max(bb.xlen, bb.ylen) > BED or bb.zlen > 220:
            problems.append(f"{name} does not fit the bed: {bb.xlen:.0f} x {bb.ylen:.0f} x {bb.zlen:.0f} mm")
        flat = flat.moved(cq.Location(V(-(bb.xmin + bb.xmax) / 2, -(bb.ymin + bb.ymax) / 2, -bb.zmin)))
        solid.exportStep(str(HERE / "step" / f"{name}.step"))
        flat.exportStl(str(HERE / "stl" / f"{name}.stl"), 0.02, 0.2)
        base = "hip_bracket" if name.startswith("hip_bracket") else name
        material = layout.MATERIAL[base]
        rows.append({"name": name, "qty": qty, "size": (bb.xlen, bb.ylen, bb.zlen), "volume_cm3": solid.Volume() / 1000,
                     "mass_g": layout.printed_mass(base), "material": material, "note": note})
    return rows, problems


def save_assembly(items, path, lift):
    asm = cq.Assembly(name=path.stem)
    for it in items:
        asm.add(it["shape"].moved(cq.Location(V(0, 0, lift))), name=it["name"])
    asm.export(str(path))


def main():
    quick = "--quick" in sys.argv
    problems = check_stackup()
    rows, bad = export_parts()
    problems += bad
    body = layout.body_items()
    robot = body + layout.legs()
    names = [it["name"] for it in robot]
    problems += [f"duplicate component name {n}" for n in set(names) if names.count(n) > 1]
    hits = checks.overlaps(robot)
    problems += [f"standing pose: {a} and {b} share {v:.0f} mm3" for a, b, v in hits]
    travel = [] if quick else checks.travel_problems(body)
    problems += travel
    bench = layout.bench_items()
    problems += [f"bench stand: {a} and {b} share {v:.0f} mm3" for a, b, v in checks.overlaps(bench)]
    save_assembly(robot, HERE / f"{P['robot']['slug']}-assembly.step", Z0)
    save_assembly(bench, HERE / "bench-assembly.step", P["stand"]["axis_height_mm"])
    model = checks.mass_model()
    (HERE / "links.toml").write_text(checks.links_toml(model))
    total, com, _ = checks.lump(robot, (0, 0, 0))
    leg_g = sum(it["mass_g"] for it in robot if it.get("leg") == "fl" and it["link"] != "body")
    budget = checks.torque_budget(total, leg_g)
    problems += checks.budget_problems(budget)
    support = P["leg"]["hip_x_mm"], P["leg"]["hip_y_mm"] + P["leg"]["foot_offset_y_mm"]
    if abs(com[0]) > 0.15 * support[0] or abs(com[1]) > 0.15 * support[1]:
        problems.append(f"centre of mass is off centre: x {com[0]:.1f}, y {com[1]:.1f} mm")
    text = report.render(rows, robot, total, com, budget, problems, quick, len(list(checks.travel_poses())))
    (HERE / "CAD_REPORT.md").write_text(text)
    print(text.split("## Checks")[1])
    if problems:
        sys.exit("CAD checks failed: %d problem(s)" % len(problems))


if __name__ == "__main__":
    main()
