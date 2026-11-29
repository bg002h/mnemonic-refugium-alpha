#!/usr/bin/env python3
"""Build the lead's commit series `lead2/w14s1` from D, the sections and the steps.

Usage: python3 assemble_lead2.py <lead2 worktree>   (its HEAD at D, c53b7eac, clean)

Commits, in order: R1 (the four re-captured bases and stage1rebase.py's
rewrite of fj1_guard.rs's tables), R2 (every test change: R0's fixtures,
the sections' tests, the header corpus files), E (the sections' TRACE and
lint-list edits), then W, H, C, P, L (the steps' code, cherry-picked from
`steps/w14s1`, H without its corpus files). Stops at the first conflict.
"""
import pathlib
import subprocess
import sys

REPO = "/scratch/code/shibboleth/mnemonic-refugium"
STEPS = {"W": "4387fe96", "H": "cab577f5", "C": "96011220", "P": "adc3b9d4", "L": "4e01b521"}
R0 = ("4e01b521", "4c54b222")
SECS = ["a", "g", "c", "p", "k", "s", "v"]
CLI_ORDER = ["a", "c", "p", "k", "s", "v"]
TRACE_FILES = ["design/TRACE_mr_v0_1.md", "scripts/trace-runs-allowlist.txt",
               "scripts/trace-quote-allowlist.txt", "scripts/trace-runs-rows.txt"]
G_BASES = ["crates/mr-cli/tests/fj1_base/runs.json", "crates/mr-cli/tests/fj1_base/cards.json",
           "crates/mr-cli/tests/fj2_base/runs.json", "crates/mr-cli/tests/fj3_base/kits.json"]
CORPUS = ["m4_hdr_vec_horizon_10_refused.json", "m4_hdr_vec_horizon_42_high_bit.json",
          "m4_hdr_vec_horizon_52_high_bit.json", "m4_hdr_vec_horizon_63.json", "manifest.json"]
CLI = "crates/mr-cli/tests/w14s1_cli.rs"


def sh(wt, *a, inp=None):
    r = subprocess.run(a, cwd=wt, capture_output=True, text=True, input=inp)
    if r.returncode != 0:
        sys.exit(f"assemble: {' '.join(a)} failed:\n{r.stdout}\n{r.stderr}")
    return r.stdout


def git(wt, *a, inp=None):
    return sh(wt, "git", *a, inp=inp)


def commit(wt, msg):
    git(wt, "add", "-A")
    git(wt, "commit", "-q", "-m", msg)
    print(msg.split("\n")[0], git(wt, "rev-parse", "--short=8", "HEAD").strip())


def main():
    wt = sys.argv[1]
    br = {x: git(REPO, "rev-parse", f"sec/w14s1-{x}").strip() for x in SECS}
    # R1: the bases (G's files) and stage1rebase.py.
    for f in G_BASES:
        data = git(REPO, "show", f"{br['g']}:{f}")
        pathlib.Path(wt, f).write_text(data)
    print(sh(wt, "python3", "-I", "design/w14-tools/stage1rebase.py").strip())
    commit(wt, "R1: the fold J bases re-captured under walk 2b; fj1_guard.rs's values (stage1rebase.py)")
    # R2: R0, then every section's test changes but w14s1_cli.rs and TRACE.
    diff = git(REPO, "diff", "--binary", R0[0], R0[1], "--", "crates")
    git(wt, "apply", "--3way", "--whitespace=nowarn", inp=diff)
    for x in SECS:
        excl = [f":(exclude){CLI}"] + [f":(exclude){t}" for t in TRACE_FILES] + [":(exclude)design/plan-w14s1-parts"]
        if x == "g":
            excl += [f":(exclude){f}" for f in G_BASES]
        d = git(REPO, "diff", "--binary", "af5fc21b", br[x], "--", ".", *excl)
        if d.strip():
            git(wt, "apply", "--3way", "--whitespace=nowarn", inp=d)
    # w14s1_cli.rs: R0's header, then each section's block in order.
    head = git(REPO, "show", f"af5fc21b:{CLI}")
    parts = [head]
    for x in CLI_ORDER:
        t = git(REPO, "show", f"{br[x]}:{CLI}")
        assert t.startswith(head), f"section {x}: {CLI} does not start with R0's header"
        blk = t[len(head):].strip("\n")
        if blk:
            parts.append("\n" + blk + "\n")
    pathlib.Path(wt, CLI).write_text("".join(parts))
    # The header corpus files (step H's output) are RED fixtures.
    for f in CORPUS:
        p = f"crates/mr-codec/tests/vectors/{f}"
        pathlib.Path(wt, p).write_text(git(REPO, "show", f"{STEPS['H']}:{p}"))
    git(wt, "rm", "-q", "crates/mr-codec/tests/vectors/m4_hdr_vec_floor_flag_refused.json")
    commit(wt, "R2: every W-14 stage 1 test (rows, rewrites, fixtures, corpus files)")
    # E: TRACE and the lint lists.
    for x in SECS:
        d = git(REPO, "diff", "--binary", "af5fc21b", br[x], "--", *TRACE_FILES)
        if d.strip():
            git(wt, "apply", "--3way", "--whitespace=nowarn", inp=d)
    commit(wt, "E: TRACE row texts and the lint lists")
    # The steps.
    for s, c in STEPS.items():
        prev = git(REPO, "rev-parse", f"{c}^").strip()
        excl = [f":(exclude)crates/mr-codec/tests/vectors/{f}" for f in CORPUS + ["m4_hdr_vec_floor_flag_refused.json"]]
        d = git(REPO, "diff", "--binary", prev, c, "--", ".", *excl)
        git(wt, "apply", "--3way", "--whitespace=nowarn", inp=d)
        commit(wt, f"{s}: step {s} (the lead's code)")


if __name__ == "__main__":
    main()
