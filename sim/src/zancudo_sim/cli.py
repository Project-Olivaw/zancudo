"""`zancudo`: the simulator's command line. `uv run zancudo --help` in sim/."""

from __future__ import annotations

import argparse
import sys


def main() -> None:
    ap = argparse.ArgumentParser(prog="zancudo", description="Zancudo's simulator and generators")
    sub = ap.add_subparsers(dest="cmd", required=True)
    c = sub.add_parser("codegen", help="write firmware/zancudo-params from hardware/params.toml")
    c.add_argument("--check", action="store_true", help="fail if the file on disk is stale")
    f = sub.add_parser("fixtures", help="write fixtures/sts_packets.json from the reference encoder")
    f.add_argument("--check", action="store_true")
    m = sub.add_parser("model", help="write the MuJoCo model to sim/out/zancudo.xml and print its masses")
    m.add_argument("--print", action="store_true", help="print the XML instead")
    w = sub.add_parser("walk", help="run the firmware's gait in the simulator and report")
    w.add_argument("--gait", choices=("walk", "trot"), default="trot")
    w.add_argument("--vx", type=float, default=None, help="forward speed in mm/s (default: 80 %% of the gait's top speed)")
    w.add_argument("--seconds", type=float, default=10.0)
    w.add_argument("--video", default=None, help="write an MP4 to this path")
    w.add_argument("--plot", default=None, help="write a torque plot (PNG) to this path")
    sub.add_parser("timing", help="print the bus timing budget computed from params.toml")
    args = ap.parse_args()

    if args.cmd == "codegen":
        from . import codegen

        sys.exit(codegen.run(args.check))
    if args.cmd == "fixtures":
        from . import fixtures

        sys.exit(fixtures.run(args.check))
    if args.cmd == "model":
        from . import model

        sys.exit(model.run(args.print))
    if args.cmd == "walk":
        from . import walk

        sys.exit(walk.run(args))
    if args.cmd == "timing":
        from . import timing

        sys.exit(timing.run())


if __name__ == "__main__":
    main()
