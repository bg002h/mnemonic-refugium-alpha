#!/usr/bin/env python3
# W-14 stage 1 build: the GREEN steps' checker (plan
# design/PLAN_build_w14-stage1.md, §5; step 1 writes it).
#
# Usage, from the root of the build's tree, after a step's nextest run:
#   python3 design/w14-tools/stage1steps.py <S> target/gate/<S>.log
# <S> is the step's letter (W, H, C, P or L). It reads the plan's §4.3
# table (one line per test the build writes or changes, its home step) and
# the run's log, and prints, in this order: the rows homed at or before <S>
# that fail; the failing tests the table does not hold; how many rows homed
# after <S> fail; the table's rows that did not run; then "step-ok" when the
# first, second and fourth are "none", else "step-FAIL". A test is matched
# by its function name (the last `::` part of nextest's name).
#
# What it does not cover: whether a row checks its rule (§4.3's Kills
# column, measured by the plan's author, says what each row catches); a
# test that passes by accident at an earlier step than its home is not
# reported (only a failure at or after its home is).
import re
import sys

ORDER = "WHCPL"


def main():
    s, log = sys.argv[1], sys.argv[2]
    if s not in ORDER:
        sys.exit("stage1steps: the step letter is one of " + ", ".join(ORDER))
    t = open("design/PLAN_build_w14-stage1.md", encoding="utf-8").read()
    t = t[t.index("\n| Row | File | Home | Kills |\n|---") + 1:]
    t = t[: t.index("\n\n")]
    home = dict(re.findall(r"^\| `([a-z][a-z0-9_]+)` \| `[A-Za-z0-9_./-]+\.rs` \| ([WHCPL]) \|", t, re.M))
    lines = open(log, encoding="utf-8").read().splitlines()
    name = lambda l: re.sub(r".*\) ", "", l).strip().split("::")[-1]
    fails = {name(l) for l in lines if re.match(r"^ +FAIL \[", l)}
    ran = {name(l) for l in lines if re.match(r"^ +(PASS|FAIL) \[", l)}
    bad_old = sorted(f for f in fails if f in home and ORDER.index(home[f]) <= ORDER.index(s))
    other = sorted(f for f in fails if f not in home)
    later = sorted(f for f in fails if f in home and ORDER.index(home[f]) > ORDER.index(s))
    missing = sorted(r for r in home if r not in ran)
    print("rows homed at or before", s, "that fail:", bad_old or "none")
    print("other failing tests:", other or "none")
    print("later rows failing:", len(later))
    print("rows that did not run:", missing or "none")
    print("step-ok" if not bad_old and not other and not missing else "step-FAIL")


if __name__ == "__main__":
    main()
