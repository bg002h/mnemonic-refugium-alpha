#!/usr/bin/env python3
"""Runs one `sh` block of design/PLAN_build_mr-codec-api.md in bash (stdlib only).

  python3 design/mr-codec-api/plan/run-block.py <ID> [KEY=VALUE ...]

Run it from anywhere inside the build worktree, in any shell (fish included).
A run block is a fenced block opened by the line "```sh <ID>" and closed by
the line "```"; four-backtick edit blocks (scripts/plan-edits.py's) are
skipped while scanning, so nothing inside one is taken for a run block. The
runner writes the text of block ENV, then one `export KEY=VALUE` line per
argument (the value shell-quoted), then the block, to
`target/gate/block-<ID>.sh`, runs it with `bash` (stdin `/dev/null`), and
exits with bash's status. Each block ID occurs once in the plan.

What it does not cover: whether a block's output is the one the plan
expects (each block prints what the plan compares; the gate blocks print
`step-ok`), and any state a block leaves (the next block re-runs ENV).
"""

import re
import shlex
import subprocess
import sys
from pathlib import Path

PLAN = "design/PLAN_build_mr-codec-api.md"
OPEN = re.compile(r"^```sh ([A-Z0-9][A-Z0-9-]*)$")


def blocks(text):
    out, lines, i = {}, text.split("\n"), 0
    while i < len(lines):
        line = lines[i]
        if line.startswith("````"):
            i += 1
            while i < len(lines) and lines[i] != "````":
                i += 1
            i += 1
            continue
        m = OPEN.match(line)
        if m:
            body, i = [], i + 1
            while i < len(lines) and lines[i] != "```":
                body.append(lines[i])
                i += 1
            if i >= len(lines):
                raise SystemExit(f"run-block: block {m.group(1)} is never closed")
            if m.group(1) in out:
                raise SystemExit(f"run-block: block {m.group(1)} occurs twice")
            out[m.group(1)] = "".join(l + "\n" for l in body)
        i += 1
    return out


def main():
    if len(sys.argv) < 2:
        print(__doc__.split("\n\n")[1], file=sys.stderr)
        return 2
    top = subprocess.run(["git", "rev-parse", "--show-toplevel"], check=True,
                         capture_output=True, text=True).stdout.strip()
    b = blocks((Path(top) / PLAN).read_text())
    bid = sys.argv[1]
    if bid not in b:
        print(f"run-block: no block {bid} in {PLAN}", file=sys.stderr)
        return 2
    exports = ""
    for kv in sys.argv[2:]:
        k, sep, v = kv.partition("=")
        if not sep or not re.fullmatch(r"[A-Z][A-Z0-9_]*", k):
            print(f"run-block: {kv!r}: KEY=VALUE expected", file=sys.stderr)
            return 2
        exports += f"export {k}={shlex.quote(v)}\n"
    gate = Path(top) / "target" / "gate"
    gate.mkdir(parents=True, exist_ok=True)
    path = gate / f"block-{bid}.sh"
    path.write_text(b["ENV"] + exports + b[bid])
    return subprocess.run(["bash", str(path)], stdin=subprocess.DEVNULL, cwd=top).returncode


if __name__ == "__main__":
    sys.exit(main())
