#!/usr/bin/env python3
"""Self-test of plan-fixed-excision-check.py.

Run as `python3 -I scripts/test_plan_fixed_excision_check.py`. It covers the
kind rosters, the `redgreen` counter forms and skip list, the minors counters,
the flag-test offender logic, and that no coverage quote holds text P3 removes.
"""
import importlib.util, pathlib, re, sys, tempfile

here = pathlib.Path(__file__).resolve().parent
spec = importlib.util.spec_from_file_location("chk", here / "plan-fixed-excision-check.py")
chk = importlib.util.module_from_spec(spec)
spec.loader.exec_module(chk)

# 1. redgreen reads (  1/58), ( 207/4500), (1000/4500) as the test name's counter
LOG = (
    "        PASS [   0.011s] (  1/58) mr-cli::cli_tests a::t_one\n"
    "        FAIL [   0.277s] ( 207/4500) mr-cli::cli_tests b::t_two\n"
    "        PASS [   0.300s] (1000/4500) mr-codec::codec_tests c::t_three\n"
)
real_names = chk.names
want = {"pass": ["t_one", "t_three"], "fail": ["t_two"], "gone": ["t_missing"]}
chk.names = lambda kinds: want[kinds]
with tempfile.TemporaryDirectory() as d:
    log = pathlib.Path(d) / "run.log"
    log.write_text(LOG)
    assert chk.redgreen(str(log), "fail", "pass") == [], "counter forms misparsed"
    bad = chk.redgreen(str(log), "pass", "fail")
    assert len(bad) == 3 and not any("not run" in b for b in bad), bad
    assert chk.redgreen(str(log), "-", "pass") == [], "'-' must skip the fail side"
    assert any("not run" in b for b in chk.redgreen(str(log), "-", "gone")), "a missing row must fail"
    assert chk.redgreen(str(log), "-", "gone", ("t_missing",)) == [], "the skip list must skip a row"
chk.names = real_names
print("OK: redgreen counter forms, '-', missing row and skip list")

# 2. the rosters: 15 + 49 + 8 + 15 + 34, fixture disjoint from red, identifiers only
for kind, n in chk.WANT.items():
    got = chk.names(kind)
    assert len(got) == n and all(re.fullmatch(r"[a-z0-9_]+", x) for x in got), (kind, len(got))
assert not set(chk.names("fixture")) & set(chk.names("red")), "a row is both red and fixture"
assert len(chk.names("red+control+fixture+refix")) == 49 + 8 + 15 + 34
print("OK: rosters 15/49/8/15/34, fixture disjoint from red")

# 3. minors counters
assert chk.minor_count("a  b\nc", "lit", "a b c") == 1, "lit matches across whitespace"
assert chk.minor_count("a.b", "lit", "a.b") == 1 and chk.minor_count("axb", "lit", "a.b") == 0, "lit is escaped"
assert chk.minor_count("x\n\nY\nx\n\nY", "re", r"\n\nY") == 2
print("OK: minor_count lit and re")

# 4. flag_test_offenders: allowed inside the named fns, on comments and consts
FN = sorted(chk.FLAG_FNS)[0]
src = [
    "// accept-creator-cannot-spend in a comment\n",
    "const C: &str = \"--accept-creator-cannot-spend\";\n",
    "static D: &[&str] = &[\n",
    "    \"accept_creator_cannot_spend\",\n",
    "];\n",
    f"fn {FN}() {{\n",
    "    run(\"--accept-creator-cannot-spend\");\n",
    "}\n",
    "fn other() {\n",
    "    run(\"--accept-creator-cannot-spend\");\n",
    "}\n",
]
assert chk.flag_test_offenders(src) == [10], chk.flag_test_offenders(src)
assert chk.flag_test_offenders(src[:9] + ["    run(\"--ok\");\n", "}\n"]) == []
print("OK: flag_test_offenders allows the six fns, comments and consts only")

# 5. no coverage quote holds text that P3 removes (a minor with post 0)
removed = [(f, k, p) for ents in chk.MINORS.values() for f, k, p, pre, post in ents if post == 0 and pre > 0]
assert removed, "expected removing minors"
for src_, q, sec, kind, row in chk.rows():
    qn = chk.norm(q)
    for f, k, p in removed:
        if chk.SRC[src_] != f:
            continue  # only the file P3 edits can lose the text
        rx = chk.lit_re(p) if k == "lit" else p
        assert not re.search(rx, qn), f"quote holds text P3 removes: {q[:60]!r} ({p[:40]!r})"
print("OK: no coverage quote holds text P3 removes")
