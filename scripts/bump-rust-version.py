#!/usr/bin/env python3
"""Write $1 into rust/Cargo.toml [workspace.package].

Works from repo root or rust/ (Commitizen pre_bump_hooks cwd varies).
"""

from __future__ import annotations

import pathlib
import re
import sys

VERSION = sys.argv[1]
ROOT = pathlib.Path(__file__).resolve().parents[1]
path = ROOT / "rust" / "Cargo.toml"
text = path.read_text()
updated, count = re.subn(
    r'(?ms)(^\[workspace\.package\]\n(?:(?!^\[).*\n)*?^version = )"[^"]*"',
    rf'\1"{VERSION}"',
    text,
    count=1,
)
if count != 1:
    raise SystemExit("workspace.package version not found in rust/Cargo.toml")
path.write_text(updated)
