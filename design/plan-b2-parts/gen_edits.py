#!/usr/bin/env python3
"""Edit blocks for `scripts/plan-edits.py`, generated from a git commit (the lead's).

Usage: python3 gen_edits.py <repo> <from-commit> <to-commit> <LETTER> [--exclude PATH]... [--only PATH]...

Prints, for every text file that differs between the two commits, the
edit blocks that turn the first commit's file into the second's when
applied in order by `scripts/plan-edits.py --step LETTER`: a modified file
gets one `replace` block per change, each FIND widened by whole lines of
context until it occurs exactly once in the file as the earlier blocks
left it; a new file gets one `append` block (its `touch` is the step's);
a deleted file gets none (the step's `git rm` line). On stderr: the new
files (`touch` list), the deleted files (`git rm` list), the number of
blocks per file. It checks its own output by applying the blocks to the
first commit's text and comparing with the second's (exit 1 on a
mismatch).
"""
from __future__ import annotations

import difflib
import subprocess
import sys

FENCE = "````"


def git(repo: str, *args: str) -> str:
    return subprocess.run(["git", "-C", repo, *args], check=True, capture_output=True, text=True).stdout


def show(repo: str, commit: str, path: str) -> str:
    return git(repo, "show", f"{commit}:{path}")


def blocks_for(old: str, new: str) -> list[tuple[str, str]]:
    """(FIND, WITH) pairs, in order, turning `old` into `new`."""
    a = old.splitlines(keepends=True)
    b = new.splitlines(keepends=True)
    sm = difflib.SequenceMatcher(a=a, b=b, autojunk=False)
    ops = [op for op in sm.get_opcodes() if op[0] != "equal"]
    # Merge changes closer than 3 lines into one hunk.
    hunks: list[list] = []
    for op in ops:
        if hunks and op[1] - hunks[-1][2] <= 3:
            hunks[-1][2] = op[2]
            hunks[-1][4] = op[4]
        else:
            hunks.append([op[0], op[1], op[2], op[3], op[4]])
    out = []
    cur = list(a)  # the file as earlier blocks leave it
    shift = 0  # line offset of `cur` against `a`
    for _, i1, i2, j1, j2 in hunks:
        s, e = i1 + shift, i2 + shift
        new_mid = b[j1:j2]
        lo, hi = s, e
        while True:
            find = "".join(cur[lo:hi])
            if find and "".join(cur).count(find) == 1 and find.strip():
                break
            if lo == 0 and hi == len(cur):
                raise SystemExit("gen_edits: no unique anchor")
            # widen: one line before, then one after, alternately
            if lo > 0 and (hi - lo) % 2 == 0 or hi == len(cur):
                lo -= 1
            else:
                hi += 1
        with_ = "".join(cur[lo:s]) + "".join(new_mid) + "".join(cur[e:hi])
        out.append((find, with_))
        cur = cur[:lo] + cur[lo:s] + new_mid + cur[e:hi] + cur[hi:]
        shift += len(new_mid) - (i2 - i1)
    assert "".join(cur) == new, "blocks do not rebuild the file"
    return out


def fence_ok(text: str) -> bool:
    return not any(line == FENCE or line.startswith(FENCE) for line in text.split("\n"))


def main(argv: list[str]) -> int:
    repo, frm, to, letter = argv[1:5]
    excl = [argv[i + 1] for i, a in enumerate(argv) if a == "--exclude"]
    only = [argv[i + 1] for i, a in enumerate(argv) if a == "--only"]
    start = int(next((argv[i + 1] for i, a in enumerate(argv) if a == "--start"), "1"))
    names = git(repo, "diff", "--name-status", "--no-renames", frm, to).splitlines()
    n = start
    touch, rm = [], []
    for line in names:
        st, path = line.split("\t", 1)
        if any(path == x or path.startswith(x.rstrip("/") + "/") for x in excl):
            continue
        if only and not any(path == x or path.startswith(x.rstrip("/") + "/") for x in only):
            continue
        if st == "D":
            rm.append(path)
            continue
        new = show(repo, to, path)
        if not new.endswith("\n"):
            raise SystemExit(f"gen_edits: {path} does not end with a newline")
        if st == "A":
            if not fence_ok(new):
                raise SystemExit(f"gen_edits: {path} holds a 4-backtick line")
            touch.append(path)
            print(f"#### Edit {letter}{n}: `{path}` (append)\n\n{FENCE}\n{new}{FENCE}\n")
            n += 1
            continue
        old = show(repo, frm, path)
        bl = blocks_for(old, new)
        for f, w in bl:
            if not (fence_ok(f) and fence_ok(w)):
                raise SystemExit(f"gen_edits: {path} holds a 4-backtick line")
            print(f"#### Edit {letter}{n}: `{path}` (replace)\n\n{FENCE}\n{f}{FENCE}\n\n{FENCE}\n{w}{FENCE}\n")
            n += 1
        print(f"gen_edits: {path}: {len(bl)} block(s)", file=sys.stderr)
    print(f"gen_edits: touch {' '.join(touch) or '(none)'}", file=sys.stderr)
    print(f"gen_edits: git rm {' '.join(rm) or '(none)'}", file=sys.stderr)
    print(f"gen_edits: {n - start} edit(s), {letter}{start} to {letter}{n - 1}", file=sys.stderr)
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv))
