"""The firmware's control loop as a child process (firmware/zancudo-sitl): one JSON line in, one
JSON line out, per control cycle."""

from __future__ import annotations

import json
import subprocess
from typing import Any

from .params import REPO

BINARY = REPO / "firmware" / "target" / "release" / "zancudo-sitl"


def build() -> None:
    subprocess.run(["cargo", "build", "--release", "-q", "-p", "zancudo-sitl"], cwd=REPO / "firmware", check=True)


class Sitl:
    def __init__(self) -> None:
        build()
        self.proc = subprocess.Popen([str(BINARY)], stdin=subprocess.PIPE, stdout=subprocess.PIPE, text=True, bufsize=1)

    def cycle(self, message: dict[str, Any]) -> dict[str, Any]:
        assert self.proc.stdin is not None and self.proc.stdout is not None
        self.proc.stdin.write(json.dumps(message) + "\n")
        self.proc.stdin.flush()
        line = self.proc.stdout.readline()
        if not line:
            raise RuntimeError("zancudo-sitl exited")
        return json.loads(line)

    def close(self) -> None:
        if self.proc.poll() is None:
            assert self.proc.stdin is not None
            self.proc.stdin.close()
            self.proc.wait(timeout=5)

    def __enter__(self) -> Sitl:
        return self

    def __exit__(self, *_: object) -> None:
        self.close()
