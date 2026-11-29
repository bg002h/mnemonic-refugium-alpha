#!/usr/bin/env python3
"""lead2's E commit and the step commits (after R1 and R2).

Usage: python3 assemble_e.py <lead2 worktree> [--steps-only]
E: TRACE by 3-way apply of each section's diff; the three lint lists
merged as sets (base lines less every line a section removed, plus every
line a section added, in the base's order, added lines placed where the
section placed them). Then W, H, C, P, L as assemble_lead2.py does.
"""
import pathlib
import subprocess
import sys

sys.path.insert(0, str(pathlib.Path(__file__).parent))
import assemble_lead2 as A  # noqa: E402

LISTS = ["scripts/trace-runs-allowlist.txt", "scripts/trace-quote-allowlist.txt", "scripts/trace-runs-rows.txt"]


def merged(base: list[str], versions: list[list[str]]) -> list[str]:
    removed = set()
    for v in versions:
        vs = set(v)
        removed |= {l for l in base if l not in vs}
    out = [l for l in base if l not in removed]
    for v in versions:
        bs = set(base)
        prev = None
        for l in v:
            if l not in bs and l not in out:
                # place after the line that precedes it in the section's file
                at = out.index(prev) + 1 if prev in out else len(out)
                out.insert(at, l)
            prev = l
    return out


def main():
    wt = sys.argv[1]
    br = {x: A.git(A.REPO, "rev-parse", f"sec/w14s1-{x}").strip() for x in A.SECS}
    if "--steps-only" not in sys.argv:
        d = A.git(A.REPO, "diff", "--binary", "af5fc21b", br[A.SECS[0]], "--", "design/TRACE_mr_v0_1.md")
        for x in A.SECS:
            d = A.git(A.REPO, "diff", "--binary", "af5fc21b", br[x], "--", "design/TRACE_mr_v0_1.md")
            if d.strip():
                A.git(wt, "apply", "--3way", "--whitespace=nowarn", inp=d)
        for f in LISTS:
            base = A.git(A.REPO, "show", f"af5fc21b:{f}").split("\n")
            vs = [A.git(A.REPO, "show", f"{br[x]}:{f}").split("\n") for x in A.SECS]
            pathlib.Path(wt, f).write_text("\n".join(merged(base, vs)))
        A.commit(wt, "E: TRACE row texts and the lint lists")
    for s, c in A.STEPS.items():
        prev = A.git(A.REPO, "rev-parse", f"{c}^").strip()
        excl = [f":(exclude)crates/mr-codec/tests/vectors/{f}" for f in A.CORPUS + ["m4_hdr_vec_floor_flag_refused.json"]]
        d = A.git(A.REPO, "diff", "--binary", prev, c, "--", ".", *excl)
        A.git(wt, "apply", "--3way", "--whitespace=nowarn", inp=d)
        A.commit(wt, f"{s}: step {s} (the lead's code)")


if __name__ == "__main__":
    main()
