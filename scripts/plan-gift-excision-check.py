#!/usr/bin/env python3
"""Checks for the gift-excision plan gate (design/PLAN_gift_excision.md).

Subcommands (stdlib only; run as `python3 -I`):
  coverage            the coverage tsv against SPEC, FOLLOWUPS, TRACE, PLAN, the gate
  list KIND           row names of a kind (red, control, delete, new)
  filter KIND         the nextest filter expression for a kind
  count KIND N        compiled count: stdin is `nextest list --message-format json`
  residue             the residue rules (crates only)
  plan-count N        rows of design/w14s2-plan-existing-tests.json
  redgreen LOG FAILK PASSK  kinds joined by +, - for none; nextest log
  wire BASE           changed paths vs BASE touch no corpus or vector but the allowed
"""
import json, re, subprocess, sys, pathlib

ROOT = pathlib.Path(subprocess.check_output(["git", "rev-parse", "--show-toplevel"], text=True).strip())
TSV = ROOT / "design/PLAN_gift_excision-coverage.tsv"
SRC = {"SPEC": "design/SPEC_refugium_mr1.md", "FOLLOWUPS": "design/FOLLOWUPS.md",
       "TRACE": "design/TRACE_mr_v0_1.md"}
# Tests may hold the word only inside these functions (the three plan rows
# that feed the refused value, and the codec's parse leg).
ALLOWED_FN = {"w23_role_value_refused", "w23_preset_value_refused",
              "w23_help_text_clean", "w14s2_role_parse_codec"}
WIRE_ALLOWED = {
    "crates/mr-cli/tests/fj1_base/runs.json", "crates/mr-cli/tests/fj2_base/runs.json",
    "crates/mr-cli/tests/snapshots/m13a_fold_r5__3of5_create.txt",
    "crates/mr-cli/tests/snapshots/m13a_fold_r5__oh_tr_create.txt",
    "crates/mr-codec/tests/vectors/m10a_refuse_role_grammar.json",
    "crates/mr-cli/tests/fj3_base/kits.json"}
WIRE_DIRS = re.compile(r"(^|/)(vectors|corpus|golden|snapshots|fj[123]_base|root_fixtures|advice_runs)/")


def rows():
    out = []
    for ln in TSV.read_text().splitlines():
        if ln and not ln.startswith("#") and not ln.startswith("source\t"):
            f = ln.split("\t")
            assert len(f) == 5, f"bad tsv line: {ln}"
            out.append(f)
    return out


def names(kind):
    ks = kind.split("+")
    return [f[4] for f in rows() if f[3] in ks]


def norm(t):
    return re.sub(r"\s+", " ", t)


def coverage():
    bad = []
    txt = {k: norm((ROOT / v).read_text()) for k, v in SRC.items()}
    plan = (ROOT / "design/PLAN_gift_excision.md").read_text()
    gate = (ROOT / "scripts/plan-gift-excision-gate.sh").read_text()
    tests = "".join(p.read_text(errors="ignore") for p in (ROOT / "crates").rglob("*.rs") if "/tests/" in str(p))
    rs = rows()
    for src, q, sec, kind, row in rs:
        if norm(q) not in txt[src]:
            bad.append(f"quote not in {src}: {q[:70]}")
        for tok in re.split(r"\s*;\s*", row):
            if re.fullmatch(r"[a-z0-9_]+", tok):
                if (tok.startswith("w23_") and f"`{tok}`" in plan) or f"`{tok}`" in txt["TRACE"] \
                        or re.search(rf"fn {tok}\b", tests) \
                        or (kind == "delete" and f"`{tok}`" in plan):  # deleted in P1: no fn left
                    continue
                bad.append(f"row {tok} is in no TRACE row, test or plan row")
            elif tok.startswith("check:") and f'"{tok[6:]}"' not in gate and f" {tok[6:]} " not in gate:
                bad.append(f"{tok} names no gate check")
    kinds = {k: len(names(k)) for k in ("delete", "control", "red", "new", "fixture")}
    want = {"delete": 18, "control": 5, "red": 13, "new": 3, "fixture": 19}
    for k, n in want.items():
        if kinds[k] != n:
            bad.append(f"kind {k}: {kinds[k]} rows, expected {n}")
    secs = " ".join(f[2] for f in rs)
    for n in range(1, 13):
        if f"Build impact {n}" not in secs.replace("Build impact 1 ", "Build impact 1 ") and not re.search(rf"Build impact {n}\b", secs):
            bad.append(f"no line for Build impact {n}")
    for n in range(1, 9):
        if f"The items {n}" not in secs:
            bad.append(f"no line for E63 item {n}")
    # every row the plan prints in a RED table is a tsv row
    for n in re.findall(r"^\| `(w23_[a-z_]+)` \|", plan, re.M):
        if n not in names("new"):
            bad.append(f"plan row {n} is not in the tsv")
    print(f"coverage: {len(rs)} lines, kinds {kinds}")
    return bad


def flt(kind):
    ns = names(kind)
    return "test(/(^|::)(" + "|".join(sorted(ns)) + ")$/)"


def count(kind, n):
    data = json.load(sys.stdin)
    got = set()
    for suite in data["rust-suites"].values():
        for t, v in suite["testcases"].items():
            if v.get("filter-match", {}).get("status", "matches") == "matches":
                got.add(t)
    last = {t.split("::")[-1] for t in got}
    exp = set(names(kind))
    print(f"count {kind}: matched {len(got)} (distinct names {len(last)}), expected {n}")
    missing = sorted(exp - last)
    if missing:
        print("not compiled:", " ".join(missing))
    return [] if len(got) == n and len(last) == n else ["count mismatch"]


def enclosing(lines, i):
    for j in range(i, -1, -1):
        m = re.match(r"\s*(?:pub(?:\([a-z]+\))? )?fn (\w+)", lines[j])
        if m:
            return m.group(1)
    return None


def residue():
    bad, tot = [], {"src": 0, "tests": 0, "data": 0, "birthday": 0}
    for p in sorted((ROOT / "crates").rglob("*")):
        if not p.is_file() or "/target/" in str(p) or p.suffix in (".png", ".bin", ".gz"):
            continue
        rel = str(p.relative_to(ROOT))
        if rel.startswith("crates/mr-codec/tests/vectors/") and p.name != "m10a_refuse_role_grammar.json":
            continue  # corpus bytes: guarded by the wire check, not by words
        lines = p.read_text(errors="ignore").splitlines()
        for i, ln in enumerate(lines):
            lo = ln.lower()
            if "birthday" in lo:
                tot["birthday"] += 1
                bad.append(f"{rel}:{i+1} birthday")
            if "gift" in lo:
                if "/src/" in rel and p.suffix == ".rs":
                    tot["src"] += 1
                    bad.append(f"{rel}:{i+1} gift in src")
                elif p.suffix == ".rs":
                    fn = enclosing(lines, i)
                    if fn not in ALLOWED_FN:
                        tot["tests"] += 1
                        bad.append(f"{rel}:{i+1} gift in test code outside the allowed fns (in {fn})")
                else:
                    tot["data"] += 1
                    bad.append(f"{rel}:{i+1} gift in data")
    for p in (ROOT / "crates").rglob("*.rs"):
        for m in re.finditer(r"fn ([a-z0-9_]*(?:gift|birthday)[a-z0-9_]*)\(", p.read_text(errors="ignore")):
            bad.append(f"{p.relative_to(ROOT)}: test or fn named {m.group(1)}")
    for p in (ROOT / "crates/mr-cli/tests/snapshots").glob("*"):
        if "gift" in p.read_text(errors="ignore").lower():
            bad.append(f"snapshot {p.name} holds gift")
    print(f"residue: {tot}")
    return bad


def plan_count(n):
    d = json.loads((ROOT / "design/w14s2-plan-existing-tests.json").read_text())
    rows_ = d["tests"] if isinstance(d, dict) and "tests" in d else (d["rows"] if isinstance(d, dict) and "rows" in d else d)
    print(f"plan-count: {len(rows_)} rows, expected {n}")
    return [] if len(rows_) == n else ["plan json row count"]


def redgreen(log, failk, passk):
    txt = pathlib.Path(log).read_text()
    st = {}
    for m in re.finditer(r"^\s+(PASS|FAIL|SIGABRT|SIGSEGV|TIMEOUT)\s+\[[^\]]*\]\s+(?:\(\s*\d+/\d+\)\s+)?(\S+)\s+(\S+)", txt, re.M):
        st[m.group(3).split("::")[-1]] = m.group(1)
    bad = []
    for kinds, want in ((failk, "FAIL"), (passk, "PASS")):
        if kinds == "-":
            continue
        for n in names(kinds):
            s_ = st.get(n)
            if s_ is None:
                bad.append(f"{kinds} {n}: not run")
            elif (want == "PASS") != (s_ == "PASS"):
                bad.append(f"{kinds} {n}: {s_}, expected {want}")
    print(f"redgreen: {len(st)} tests seen; fail {failk} pass {passk}")
    return bad


def wire(base):
    ch = subprocess.check_output(["git", "diff", "--name-only", base, "HEAD"], text=True, cwd=ROOT).split()
    bad = [p for p in ch if WIRE_DIRS.search(p) and p not in WIRE_ALLOWED]
    bad += [p for p in ch if p.startswith((".github/", "vendor/")) or p in ("Cargo.lock",)]
    print(f"wire: {len(ch)} changed paths vs {base[:8]}")
    return [f"wire or CI path changed: {p}" for p in bad]


def main(a):
    c = a[0]
    if c == "coverage": bad = coverage()
    elif c == "list": print("\n".join(names(a[1]))); return 0
    elif c == "filter": print(flt(a[1])); return 0
    elif c == "count": bad = count(a[1], int(a[2]))
    elif c == "residue": bad = residue()
    elif c == "plan-count": bad = plan_count(int(a[1]))
    elif c == "redgreen": bad = redgreen(a[1], a[2], a[3])
    elif c == "wire": bad = wire(a[1])
    else: print(__doc__); return 2
    for b in bad[:40]:
        print("FAIL:", b)
    if len(bad) > 40:
        print(f"... {len(bad)-40} more")
    return 1 if bad else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
