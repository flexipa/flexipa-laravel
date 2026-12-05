#!/usr/bin/env python3
"""Write $1 into ts package.json manifests.

Works from repo root or ts/ (Commitizen pre_bump_hooks cwd varies).
"""

from __future__ import annotations

import json
import pathlib
import sys

VERSION = sys.argv[1]
ROOT = pathlib.Path(__file__).resolve().parents[1]
FILES = (
    ROOT / "ts" / "package.json",
    ROOT / "ts" / "apps" / "erp" / "package.json",
    ROOT / "ts" / "packages" / "tsconfig" / "package.json",
)

for path in FILES:
    data = json.loads(path.read_text())
    data["version"] = VERSION
    path.write_text(json.dumps(data, indent=2) + "\n")
