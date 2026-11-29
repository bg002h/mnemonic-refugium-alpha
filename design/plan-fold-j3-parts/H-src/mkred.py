#!/usr/bin/env python3
"""Section H: build the RED edit blocks (R900 helpers, R901.. rows) from H-src."""
import re
from pathlib import Path

SRC = Path("/scratch/code/shibboleth/mr-j3-parts/H-src")
F = "````"


def rows():
    t = (SRC / "rows.rs").read_text()
    parts = re.split(r"^//@ROW (\S+)\n", t, flags=re.M)
    out = []
    for i in range(1, len(parts), 2):
        out.append((parts[i], parts[i + 1].rstrip("\n") + "\n"))
    return out


def render():
    s = [(SRC / "red-head.md").read_text()]
    h = (SRC / "helpers.rs").read_text()
    s.append("#### Edit R900: `crates/mr-cli/tests/fj3_common/mod.rs` (append)\n")
    s.append(f"{F}rust\n{h if h.endswith(chr(10)) else h + chr(10)}{F}\n\n")
    for n, (name, body) in enumerate(rows(), start=901):
        s.append(f"Row `{name}`.\n\n")
        s.append(f"#### Edit R{n}: `crates/mr-cli/tests/fj3_at47.rs` (append)\n")
        s.append(f"{F}rust\n\n{body}{F}\n\n")
    return "".join(s)


if __name__ == "__main__":
    print(render(), end="")
