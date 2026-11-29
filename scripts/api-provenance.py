#!/usr/bin/env python3
"""Appendix P of design/SPEC_mr_codec_api.md: the provenance table.

For every item design/mr-codec-api/moves.tsv moves, at the base commit:
  - its origin `file:item` and line range;
  - the tests whose run executed it (design/mr-codec-api/coverage.tsv,
    made by scripts/api-coverage/run.sh), and which of them are TRACE rows
    (a test whose last path segment is a name in design/TRACE_mr_v0_1.md);
  - the commits `git log -L <start>,<end>:<path> <base>` lists for the range;
  - the review reports and folds that touched it: each file of
    design/agent-reports/ (at the base) whose text names one of those
    commits by its 7- or 8-digit prefix, or whose name the commit's message
    gives.
And for each touched file, `git log --follow` over the whole file.

Writes design/SPEC_mr_codec_api_provenance.md (the table) and
design/mr-codec-api/provenance.tsv (the same rows with every commit and
report; the test ids are coverage.tsv's). `--check` regenerates both and exits 1 on a difference.
Stdlib only; reads git objects at --base, never the working tree, except
the three design/mr-codec-api inputs.
"""

import argparse
import os
import re
import subprocess
import sys
from concurrent.futures import ThreadPoolExecutor

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
D = os.path.join(ROOT, "design", "mr-codec-api")
MD = os.path.join(ROOT, "design", "SPEC_mr_codec_api_provenance.md")
TSV = os.path.join(D, "provenance.tsv")
CLI = "crates/mr-cli/src/"


def git(*args):
    return subprocess.run(["git", "-C", ROOT] + list(args), check=True, capture_output=True,
                          text=True).stdout


def range_commits(base, path, s, e):
    out = git("log", "-L", f"{s},{e}:{path}", "--format=%H", "-s", base)
    return [l for l in out.splitlines() if re.fullmatch(r"[0-9a-f]{40}", l)]


def build(base):
    base = git("rev-parse", base).strip()
    rows = [l.rstrip("\n").split("\t") for l in open(os.path.join(D, "moves.tsv"))][1:]
    moving = [r for r in rows if r[5].startswith("app/")]
    cov = {}
    for l in list(open(os.path.join(D, "coverage.tsv")))[1:]:
        f, kind, name, s, ids = l.rstrip("\n").split("\t")
        cov[(f, kind, name, s)] = [int(x) for x in ids.split()] if ids else []
    tests = {}
    for l in list(open(os.path.join(D, "coverage-tests.tsv")))[1:]:
        i, t = l.rstrip("\n").split("\t")
        tests[int(i)] = t
    trace_text = git("show", f"{base}:design/TRACE_mr_v0_1.md")
    trace_names = set(re.findall(r"[a-z][a-z0-9_]{2,}", trace_text))
    trace_ids = {i for i, t in tests.items() if t.rsplit("::", 1)[-1] in trace_names}
    # Reports at the base (subfolders included), the commit prefixes each
    # names, and the commit ranges each names: `A..B` / `A...B`, `git diff A B`,
    # and a "base `A`" in its first 15 lines with another commit B named there.
    names = [n for n in git("ls-tree", "-r", "--name-only", f"{base}:design/agent-reports").split()
             if n.endswith(".md")]
    mentions = {}
    ranges = {}
    for n in names:
        text = git("show", f"{base}:design/agent-reports/{n}")
        for h in set(re.findall(r"(?<![0-9a-f])[0-9a-f]{7,40}(?![0-9a-f])", text)):
            mentions.setdefault(h[:7], set()).add(n)
        for a, b in set(re.findall(r"(?<![0-9a-f])([0-9a-f]{7,40})\.\.\.?([0-9a-f]{7,40})(?![0-9a-f])",
                                   text)):
            ranges.setdefault((a, b), set()).add(n)
        for a, b in set(re.findall(r"git diff `?([0-9a-f]{7,40})`?\s+`?([0-9a-f]{7,40})(?![0-9a-f])",
                                   text)):
            ranges.setdefault((a, b), set()).add(n)
        head = "\n".join(text.splitlines()[:15])
        for a in set(re.findall(r"\bbase `([0-9a-f]{7,40})`", head)):
            for b in set(re.findall(r"`([0-9a-f]{7,40})`", head)) - {a}:
                ranges.setdefault((a, b), set()).add(n)
    # A range covers commit c when A is an ancestor of c and c an ancestor of B
    # (both inclusive): `git rev-list --ancestry-path A..B`, plus A.
    in_range = {}
    for (a, b), ns in sorted(ranges.items()):
        ra = subprocess.run(["git", "-C", ROOT, "rev-parse", "-q", "--verify", f"{a}^{{commit}}"],
                            capture_output=True, text=True).stdout.strip()
        rb = subprocess.run(["git", "-C", ROOT, "rev-parse", "-q", "--verify", f"{b}^{{commit}}"],
                            capture_output=True, text=True).stdout.strip()
        if not ra or not rb:
            continue
        cs = git("rev-list", "--ancestry-path", f"{ra}..{rb}").split()
        if not cs:
            continue
        for c in cs + [ra]:
            in_range.setdefault(c, set()).update(ns)
    with ThreadPoolExecutor(os.cpu_count()) as ex:
        commits = list(ex.map(lambda r: range_commits(base, CLI + r[0], r[3], r[4]), moving))
    allc = sorted({c for cs in commits for c in cs})
    msgs = {}
    for c in allc:
        msgs[c] = git("show", "-s", "--format=%B", c)

    def reports(c):
        out = set(mentions.get(c[:7], ())) | in_range.get(c, set())
        for n in names:
            if n in msgs[c] or n[:-3] in msgs[c]:
                out.add(n)
        return out

    rep = {c: reports(c) for c in allc}
    files = sorted({r[0] for r in moving})
    follow = {f: [l for l in git("log", "--follow", "--format=%H", base, "--", CLI + f).splitlines() if l]
              for f in files}

    tsv = ["file\tkind\tname\tstart\tend\tdest\tcommits\treports\ttests\ttrace_tests"]  # counts; ids: coverage.tsv
    md = []
    md.append("# Appendix P: provenance of the moved code\n")
    md.append("> Generated by `python3 scripts/api-provenance.py --base %s --write` "
              "(re-run with `--check`); do not edit by hand. Part of "
              "`design/SPEC_mr_codec_api.md` (section 9). Base commit `%s`.\n" % (base[:8], base[:8]))
    md.append("Columns: **tests**, the number of tests whose run executed a function that "
              "starts inside the item (per-test coverage, `scripts/api-coverage/run.sh`; a "
              "`const`, `static`, `struct` or `enum` has no function of its own, so it shows 0, "
              "and its users' rows carry its tests); **TRACE**, how many of those tests are TRACE "
              "rows; **commits**, `git log -L` over the item's range at the base (8-digit "
              "prefixes, newest first); **reports**, the files of `design/agent-reports/` (and "
              "its subfolders) that name one of those commits, or a commit range holding one "
              "(`A..B`, `A...B`, `git diff A B`, or a \"base `A`\" in the report's first 15 lines "
              "with another commit B named there; A an ancestor of it, it an ancestor of B), or "
              "that a commit's message names. "
              "Full lists: "
              "`design/mr-codec-api/provenance.tsv` (commits, reports) and "
              "`design/mr-codec-api/coverage.tsv` with `coverage-tests.tsv` (test names).\n")
    md.append("## P.1 Files\n")
    md.append("| origin file | items moving | `git log --follow` commits | first | last |")
    md.append("|---|---|---|---|---|")
    for f in files:
        n = sum(1 for r in moving if r[0] == f)
        fl = follow[f]
        md.append(f"| `{CLI}{f}` | {n} | {len(fl)} | `{fl[-1][:8]}` | `{fl[0][:8]}` |")
    md.append("\n## P.2 Items\n")
    md.append("| # | origin (`file:item`) | lines | to | tests | TRACE | commits | reports |")
    md.append("|---|---|---|---|---|---|---|---|")
    for k, (r, cs) in enumerate(zip(moving, commits), 1):
        f, kind, name, s, e, dest, _note = r
        ids = cov.get((f, kind, name, s), [])
        tids = [i for i in ids if i in trace_ids]
        reps = sorted({x for c in cs for x in rep[c]})
        tsv.append("\t".join([f, kind, name, s, e, dest, " ".join(c[:8] for c in cs), " ".join(reps),
                              str(len(ids)), str(len(tids))]))
        shown = " ".join(f"`{c[:8]}`" for c in cs)
        md.append(f"| {k} | `{f}:{kind} {name}` | {s}-{e} | `{dest}` | {len(ids)} | {len(tids)} | "
                  f"{len(cs)}: {shown} | {len(reps)}: {', '.join(reps)} |")
    md.append("\n## P.3 Unit tests that move with the code\n")
    md.append("Each runs, by this exact name, in `mr-codec`'s test build after the move "
              "(section 6.6).\n")
    mods = {r[0][:-3].replace("/", "::") + "::" + r[2] + "::" for r in moving if r[1] == "mod"}
    for t in sorted(tests.values()):
        if any(t.startswith(m) for m in mods):
            md.append(f"- `{t}`")
    return "\n".join(md) + "\n", "\n".join(tsv) + "\n"


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--base", required=True)
    g = ap.add_mutually_exclusive_group(required=True)
    g.add_argument("--write", action="store_true")
    g.add_argument("--check", action="store_true")
    a = ap.parse_args()
    md, tsv = build(a.base)
    if a.write:
        open(MD, "w").write(md)
        open(TSV, "w").write(tsv)
        print(f"wrote {MD} ({len(md)} bytes) and {TSV}")
        return 0
    bad = [p for p, t in ((MD, md), (TSV, tsv)) if open(p).read() != t]
    for p in bad:
        print(f"{p} differs from a fresh run", file=sys.stderr)
    if not bad:
        print("provenance: ok")
    return 1 if bad else 0


if __name__ == "__main__":
    sys.exit(main())
