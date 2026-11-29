#!/usr/bin/env python3
"""Self-test of `redgreen` in plan-gift-excision-check.py (review r1 I-1).

Run as `python3 -I scripts/test_plan_gift_excision_check.py`. The fixture holds
nextest 0.9.140 lines with a `(  1/58)`, a `( 207/4500)` and a `(1000/4500)`
counter; each must be read as the test name, never the binary name.
"""
import importlib.util, pathlib, sys, tempfile

here = pathlib.Path(__file__).resolve().parent
spec = importlib.util.spec_from_file_location("chk", here / "plan-gift-excision-check.py")
chk = importlib.util.module_from_spec(spec)
spec.loader.exec_module(chk)

LOG = (
    "        PASS [   0.011s] (  1/58) mr-cli::cli_tests a::t_one\n"
    "        FAIL [   0.277s] ( 207/4500) mr-cli::cli_tests b::t_two\n"
    "        PASS [   0.300s] (1000/4500) mr-codec::codec_tests c::t_three\n"
)
want = {"pass": ["t_one", "t_three"], "fail": ["t_two"]}
chk.names = lambda kinds: want[kinds]
with tempfile.TemporaryDirectory() as d:
    log = pathlib.Path(d) / "run.log"
    log.write_text(LOG)
    assert chk.redgreen(str(log), "fail", "pass") == [], "counter forms misparsed"
    bad = chk.redgreen(str(log), "pass", "fail")
    assert len(bad) == 3 and not any("not run" in b for b in bad), bad
print("OK: redgreen reads (  1/58), ( 207/4500) and (1000/4500) counters")

# Review r1 I-7: the kind `fixture` is the 19 rewritten rows that pass on the old
# code; the 70-fixtures line is kind `data` so its text never reaches a test filter.
spec2 = importlib.util.spec_from_file_location("chk2", here / "plan-gift-excision-check.py")
chk2 = importlib.util.module_from_spec(spec2)
spec2.loader.exec_module(chk2)
fx = chk2.names("fixture")
assert len(fx) == 19 and all(__import__("re").fullmatch(r"[a-z0-9_]+", n) for n in fx), fx
assert not set(fx) & set(chk2.names("red")), "a row is both red and fixture"
assert len(chk2.names("red+new+control+fixture")) == 13 + 3 + 5 + 19
print("OK: kind fixture holds 19 identifier rows, disjoint from red")
