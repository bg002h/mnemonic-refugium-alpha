#!/usr/bin/env python3
"""Apply a build plan's edit blocks to a worktree (stdlib only).

A build addendum (e.g. `design/PLAN_build_fold-i-readings.md`) carries
every file change as an edit block: a heading line

    #### Edit <ID>: `<path>` (<op>)

followed by one or two fenced blocks, each opened by a line of four
backticks (with or without a language tag) and closed by a line of four
backticks alone. <ID> is a step letter and a number (R1, G2, B3); <path>
is relative to the worktree root. The ops:

    replace        a FIND block, then a WITH block: FIND occurs exactly once
    insert-before  an ANCHOR block, then a TEXT block, put right before it
    insert-after   an ANCHOR block, then a TEXT block, put right after it
    append         a TEXT block, added at the end of the file
    delete         a FIND block, removed (it occurs exactly once)

A block's text is its lines, each ended by a newline. `--step R` applies
every edit whose ID starts with R, in plan order, each to the file as the
earlier edits of the run left it. `--subst KEY=VALUE` replaces `<KEY>` in
every block first (for values known only at run time, such as a commit's
hash); a block that still holds a `<KEY>` named by `--subst` is an error,
and so are an unknown `--subst` key no block uses and an empty VALUE. Nothing is written unless
every edit of the step applies. `--check` writes nothing and reports.

Exit status: 0 when every edit applied (or, with `--check`, would), 1
when one cannot, 2 on a malformed plan or a bad argument.

What it does not cover: whether the edited files build, pass or are
right; that the plan's prose agrees with its blocks; any change the plan
describes in prose without an edit block (commits, PRs, commands).
"""

from __future__ import annotations

import argparse
import re
import sys
from pathlib import Path

HEADING = re.compile(r"^#### Edit ([A-Z])(\d+): `([^`]+)` \((replace|insert-before|insert-after|append|delete)\)$")
OPEN = re.compile(r"^````[A-Za-z0-9_-]*$")
CLOSE = "````"
BLOCKS = {"replace": 2, "insert-before": 2, "insert-after": 2, "append": 1, "delete": 1}


def parse(plan: str) -> list[tuple[str, str, str, list[str]]]:
    """Every edit of the plan: (id, path, op, blocks)."""
    lines = plan.split("\n")
    edits = []
    i = 0
    while i < len(lines):
        m = HEADING.match(lines[i])
        if not m:
            i += 1
            continue
        eid, path, op = m.group(1) + m.group(2), m.group(3), m.group(4)
        blocks: list[str] = []
        i += 1
        while len(blocks) < BLOCKS[op]:
            if i >= len(lines) or HEADING.match(lines[i]):
                raise SystemExit(f"plan-edits: edit {eid}: {BLOCKS[op]} block(s) expected, found {len(blocks)}")
            if OPEN.match(lines[i]):
                body = []
                i += 1
                while i < len(lines) and lines[i] != CLOSE:
                    body.append(lines[i])
                    i += 1
                if i >= len(lines):
                    raise SystemExit(f"plan-edits: edit {eid}: a block is never closed")
                blocks.append("".join(line + "\n" for line in body))
            i += 1
        edits.append((eid, path, op, blocks))
    ids = [e[0] for e in edits]
    dup = {x for x in ids if ids.count(x) > 1}
    if dup:
        raise SystemExit(f"plan-edits: edit IDs used twice: {sorted(dup)}")
    return edits


def main() -> int:
    ap = argparse.ArgumentParser(description=__doc__.split("\n\n")[0])
    ap.add_argument("plan")
    ap.add_argument("--step", required=True, help="the step letter, e.g. R")
    ap.add_argument("--root", default=".", help="the worktree (default: the current directory)")
    ap.add_argument("--subst", action="append", default=[], metavar="KEY=VALUE")
    ap.add_argument("--check", action="store_true", help="write nothing; report")
    a = ap.parse_args()
    subst = {}
    for s in a.subst:
        if "=" not in s:
            print(f"plan-edits: --subst {s!r}: KEY=VALUE expected", file=sys.stderr)
            return 2
        k, v = s.split("=", 1)
        if not v:
            print(f"plan-edits: --subst {s!r}: VALUE is empty", file=sys.stderr)
            return 2
        subst[k] = v
    edits = [e for e in parse(Path(a.plan).read_text()) if e[0].startswith(a.step)]
    if not edits:
        print(f"plan-edits: no edit of step {a.step}", file=sys.stderr)
        return 2
    used = set()
    for k in subst:
        if any(f"<{k}>" in b for e in edits for b in e[3]):
            used.add(k)
    if set(subst) - used:
        print(f"plan-edits: --subst key(s) no block uses: {sorted(set(subst) - used)}", file=sys.stderr)
        return 2
    root = Path(a.root)
    files: dict[str, str] = {}
    bad = 0
    for eid, path, op, blocks in edits:
        blocks = list(blocks)
        for k, v in subst.items():
            blocks = [b.replace(f"<{k}>", v) for b in blocks]
        left = [k for k in subst if any(f"<{k}>" in b for b in blocks)]
        if left:
            print(f"{eid} {path}: FAIL: <{left[0]}> left after --subst")
            bad += 1
            continue
        if path not in files:
            p = root / path
            if not p.is_file():
                print(f"{eid} {path}: FAIL: no such file")
                bad += 1
                continue
            files[path] = p.read_text()
        text = files[path]
        if op == "append":
            files[path] = text + blocks[0]
            print(f"{eid} {path}: OK (append)")
            continue
        n = text.count(blocks[0])
        if n != 1:
            print(f"{eid} {path}: FAIL: its {'find' if op in ('replace', 'delete') else 'anchor'} block occurs {n} times, not once")
            bad += 1
            continue
        if op == "replace":
            text = text.replace(blocks[0], blocks[1])
        elif op == "delete":
            text = text.replace(blocks[0], "")
        elif op == "insert-before":
            text = text.replace(blocks[0], blocks[1] + blocks[0])
        else:
            text = text.replace(blocks[0], blocks[0] + blocks[1])
        files[path] = text
        print(f"{eid} {path}: OK ({op})")
    if bad:
        print(f"plan-edits: {bad} of {len(edits)} edit(s) of step {a.step} cannot apply; nothing written")
        return 1
    if a.check:
        print(f"plan-edits: all {len(edits)} edit(s) of step {a.step} apply (--check: nothing written)")
        return 0
    for path, text in files.items():
        (root / path).write_text(text)
    print(f"plan-edits: applied {len(edits)} edit(s) of step {a.step} to {len(files)} file(s)")
    return 0


if __name__ == "__main__":
    sys.exit(main())
