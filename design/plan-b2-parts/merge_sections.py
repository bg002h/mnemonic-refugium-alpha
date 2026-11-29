#!/usr/bin/env python3
"""Merge the sections' test commits into the author's series (run in the
lead2 worktree): python3 -I merge_sections.py <tests-base> <sec>... where
each <sec> is N:<tests commit>. p13s_items.rs = the header at <tests-base>
plus each section's marked block, in the order given; b2_row_paths.rs is
the section's that wrote it; every other test file change is applied with
`git apply --3way`, section by section."""
import pathlib
import subprocess
import sys

base, secs = sys.argv[1], sys.argv[2:]
F = "crates/mr-cli/tests/p13s_items.rs"
CODEC = "crates/mr-codec/tests/b2_row_paths.rs"


def git(*a, inp=None):
    return subprocess.run(["git", *a], check=True, capture_output=True, text=True, input=inp).stdout


text = git("show", f"{base}:{F}").rstrip("\n") + "\n"
for s in secs:
    n, c = s.split(":")
    t = git("show", f"{c}:{F}")
    b, e = f"// ---- section S{n} begin ----", f"// ---- section S{n} end ----"
    assert t.count(b) == 1 and t.count(e) == 1, (n, t.count(b), t.count(e))
    block = t[t.index(b): t.index(e) + len(e)]
    head = t[: t.index(b)].rstrip("\n") + "\n"
    assert head == git("show", f"{base}:{F}").rstrip("\n") + "\n", f"S{n}: text outside its block"
    assert t[t.index(e) + len(e):].strip() == "", f"S{n}: text after its block"
    text += "\n" + block + "\n"
    names = git("diff", "--name-only", base, c).split()
    if CODEC in names:
        pathlib.Path(CODEC).write_text(git("show", f"{c}:{CODEC}"))
    rest = [x for x in names if x not in (F, CODEC)]
    if rest:
        d = git("diff", "--binary", base, c, "--", *rest)
        r = subprocess.run(["git", "apply", "--3way", "-"], input=d, text=True, capture_output=True)
        print(f"S{n}: applied {len(rest)} file(s): rc={r.returncode} {r.stderr.strip()[:300]}")
pathlib.Path(F).write_text(text)
print("merge: p13s_items.rs", len(text.splitlines()), "lines")
