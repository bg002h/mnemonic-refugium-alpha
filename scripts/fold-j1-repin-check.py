#!/usr/bin/env python3
"""Check the J1 build's golden re-pins (spec "Fold J, slice J1", Build
impact (18); plan `design/PLAN_build_fold-j1.md`): every change to a
golden output file since BASE adds only lines fold J slice J1 adds to a
first card's output, or swaps §5a's slot-table line for its J1 form.

    python3 scripts/fold-j1-repin-check.py BASE

BASE is the J1 build's RED commit. The golden output files are every file
under `crates/mr-cli/tests/snapshots/` (insta `.snap` files and the
`gs__`, `pe__` and `m13a_fold_r5__` text snapshots). For each changed
file, each removed line must be the slot-table line before fold J, with
its J1 form added in its place, and each added line must be that J1 form
or a J1 line: after its indent and any `shape <k>: ` prefix, AT1 or AT2
("this set may have addenda: " / "this set may have more addenda: "),
AT13 ("if a scan below finds nothing in a shape: "), AT53 ("When a newer
card for this set reaches you: "), AT54 ("If a shape shows no funds: ") or
AT11 ("seat @<i> (letter <L>): sits in shape …", "… sits in shapes …",
"… sits in no shape of this card"). A new or deleted golden file fails.
It prints one line per changed file and the count of each kind, then
"repin-check: OK" (exit 0), or each offending line and "repin-check: FAIL"
(exit 1); exit 2 on a git error. stdlib only.

What it does not cover: a re-pin inside a `.rs` test file (an inline
literal or a count); it lists every changed `.rs` file under
`crates/*/tests/` (the `fj1_*` files and helper dirs left out) for the
reviewer instead.
"""

from __future__ import annotations

import re
import subprocess
import sys

OLD_SLOT = (
    "the slot table can never change for this set: a new slot needs a new set "
    "on new origin paths (new mk1 plates and a new card, §4, §5)"
)
NEW_SLOT = (
    "the slot table can never change for this set: a new slot needs a new shape, "
    "on an addendum card while the set has room, or a room successor or a new set "
    "on new origin paths (new mk1 plates and a new card, §4, §5d)"
)
STARTS = (
    "this set may have addenda: ",
    "this set may have more addenda: ",
    "if a scan below finds nothing in a shape: ",
    "When a newer card for this set reaches you: ",
    "If a shape shows no funds: ",
)
AT11 = re.compile(r"^seat @\d+ \(letter [A-P]\): sits in (shape \d+|shapes .+|no shape of this card)$")
SNAP = "crates/mr-cli/tests/snapshots/"


def bare(line: str) -> str:
    t = line.lstrip()
    m = re.match(r"shape \d+: ", t)
    return t[m.end():] if m else t


def kind(line: str) -> str | None:
    t = bare(line)
    if t == NEW_SLOT:
        return "slot"
    if t.startswith(STARTS[0]) or t.startswith(STARTS[1]):
        return "AT1/AT2"
    if t.startswith(STARTS[2]):
        return "AT13"
    if t.startswith(STARTS[3]):
        return "AT53"
    if t.startswith(STARTS[4]):
        return "AT54"
    if AT11.match(t):
        return "AT11"
    return None


def git(*args: str) -> str:
    r = subprocess.run(["git", *args], capture_output=True, text=True)
    if r.returncode != 0:
        sys.stderr.write(r.stderr)
        sys.exit(2)
    return r.stdout


def main(argv: list[str]) -> int:
    if len(argv) != 2:
        sys.stderr.write("usage: fold-j1-repin-check.py BASE\n")
        return 2
    base = argv[1]
    bad = 0
    status = git("diff", "--no-color", "--name-status", base, "--", SNAP)
    for line in status.splitlines():
        st, path = line.split("\t", 1)
        if st != "M":
            print(f"{path}: {st} (a golden file added or deleted)")
            bad += 1
    diff = git(
        "diff", "--no-color", "--no-ext-diff", "--src-prefix=a/", "--dst-prefix=b/", "-U0", base, "--", SNAP
    )
    per: dict[str, dict[str, int]] = {}
    path = None
    removed: list[str] = []
    for line in diff.splitlines():
        if line.startswith("+++ b/"):
            path = line[6:]
            per.setdefault(path, {})
            continue
        if line.startswith(("--- ", "diff ", "index ", "@@")):
            continue
        if line.startswith("-"):
            if bare(line[1:]) != OLD_SLOT:
                print(f"{path}: removed: {line[1:]}")
                bad += 1
            else:
                removed.append(path)
            continue
        if line.startswith("+"):
            k = kind(line[1:])
            if k is None:
                print(f"{path}: added: {line[1:]}")
                bad += 1
            else:
                per[path][k] = per[path].get(k, 0) + 1
    for p in removed:
        if per.get(p, {}).get("slot", 0) == 0:
            print(f"{p}: the slot-table line removed without its J1 form")
            bad += 1
    for p, counts in sorted(per.items()):
        print(f"{p}: " + ", ".join(f"{k} +{n}" for k, n in sorted(counts.items())))
    rs = [
        f
        for f in git("diff", "--name-only", base, "--", "crates/mr-cli/tests", "crates/mr-codec/tests").splitlines()
        if f.endswith(".rs") and "/fj1_" not in f
    ]
    for f in rs:
        print(f"review (not checked here): {f}")
    print("repin-check: " + ("FAIL" if bad else "OK"))
    return 1 if bad else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv))
