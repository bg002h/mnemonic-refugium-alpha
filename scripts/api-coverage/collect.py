#!/usr/bin/env python3
"""Spec SPEC_mr_codec_api.md, Appendix P: turns run.sh's profiles into
design/mr-codec-api/coverage.tsv (one row per moving item of moves.tsv: the
ids of the tests whose run executed any function that starts inside it) and
coverage-tests.tsv (test id, test name). A function is attributed to the
top-level item whose line range holds its first region's start line, so a
closure counts for the function around it. Stdlib only; uses llvm-profdata
and llvm-cov on PATH."""
import glob
import json
import os
import subprocess
import sys
from concurrent.futures import ProcessPoolExecutor

ROOT = os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
SRC = os.path.join(ROOT, "crates", "mr-cli", "src")
MOVES = os.path.join(ROOT, "design", "mr-codec-api", "moves.tsv")
OUT = os.path.join(ROOT, "design", "mr-codec-api", "coverage.tsv")
TESTS = os.path.join(ROOT, "design", "mr-codec-api", "coverage-tests.tsv")


def load_items():
    rows = [l.rstrip("\n").split("\t") for l in open(MOVES)][1:]
    by_file = {}
    for f, kind, name, s, e, dest, _note in rows:
        if kind == "use":
            continue
        by_file.setdefault(os.path.join(SRC, f), []).append((int(s), int(e), f, kind, name, dest))
    return rows, by_file


ROWS, BY_FILE = load_items()
FILES = sorted(BY_FILE)


def one(job):
    work, name, profs, binary = job
    pd = os.path.join(work, "pd", f"{os.getpid()}-{abs(hash(name))}.profdata")
    subprocess.run(["llvm-profdata", "merge", "-sparse", "-o", pd] + profs, check=True,
                   capture_output=True)
    out = subprocess.run(["llvm-cov", "export", "-format=text", "-skip-expansions",
                          "-instr-profile=" + pd, binary] + FILES,
                         check=True, capture_output=True, text=True).stdout
    os.remove(pd)
    hit = set()
    for fn in json.loads(out)["data"][0]["functions"]:
        if fn["count"] <= 0:
            continue
        f = fn["filenames"][0]
        line = fn["regions"][0][0]
        for s, e, rel, kind, iname, _dest in BY_FILE.get(f, []):
            if s <= line <= e:
                hit.add((rel, kind, iname, s))
                break
    return name, hit


def main(work):
    os.makedirs(os.path.join(work, "pd"), exist_ok=True)
    jobs = []
    names = {}
    for r in glob.glob(os.path.join(work, "runs", "*.json")):
        j = json.load(open(r))
        names[j["tag"]] = j["test"]
    for tag, test in names.items():
        profs = glob.glob(os.path.join(work, "prof", tag, "*.profraw"))
        if profs:
            jobs.append((work, test, profs, os.path.join(work, "mr.real")))
    unit_bin = open(os.path.join(work, "unit-bin")).read().strip()
    for d in glob.glob(os.path.join(work, "unit", "*")):
        profs = glob.glob(os.path.join(d, "*.profraw"))
        if profs:
            jobs.append((work, open(os.path.join(d, "name")).read().strip(), profs, unit_bin))
    cover = {}
    with ProcessPoolExecutor(os.cpu_count()) as ex:
        for name, hit in ex.map(one, jobs, chunksize=4):
            for k in hit:
                cover.setdefault(k, set()).add(name)
    tests = sorted({t for v in cover.values() for t in v})
    tid = {t: i + 1 for i, t in enumerate(tests)}
    with open(TESTS, "w") as f:
        f.write("id\ttest\n")
        for t in tests:
            f.write(f"{tid[t]}\t{t}\n")
    with open(OUT, "w") as f:
        f.write("file\tkind\tname\tstart\ttests\n")
        for fl, kind, name, s, e, dest, _note in ROWS:
            if kind == "use" or not dest.startswith("app/"):
                continue
            ids = sorted(tid[t] for t in cover.get((fl, kind, name, int(s)), ()))
            f.write(f"{fl}\t{kind}\t{name}\t{s}\t{' '.join(map(str, ids))}\n")
    print(f"{len(jobs)} test runs, {len(tests)} tests cover a moving item")


if __name__ == "__main__":
    main(sys.argv[1])
