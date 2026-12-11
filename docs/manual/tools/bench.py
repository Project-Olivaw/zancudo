"""The bench assembly (stand, one leg, fit test) as meshes. The kit converts only the robot's STEP
file, so this module converts hardware/cad/bench-assembly.step the same way, once per run."""
import json
import os
import subprocess
import sys
import tempfile

import pyvista as pv

HERE = os.path.dirname(os.path.abspath(__file__))
_cache = {}


def load(root):
    """name -> mesh for every component of the bench assembly. ZANCUDO_BENCH_MESH names a
    directory of meshes already converted (used while iterating on the pictures)."""
    if not _cache:
        ready = os.environ.get("ZANCUDO_BENCH_MESH")
        with tempfile.TemporaryDirectory() as tmp:
            mesh = ready or tmp
            if not ready:
                step = os.path.join(root, "hardware", "cad", "bench-assembly.step")
                subprocess.run([sys.executable, os.path.join(HERE, "step2mesh.py"), step, mesh], check=True,
                               stdout=subprocess.DEVNULL)
            for e in json.load(open(os.path.join(mesh, "index.json"))):
                _cache[e["name"]] = pv.read(os.path.join(mesh, e["file"]))
    return dict(_cache)
