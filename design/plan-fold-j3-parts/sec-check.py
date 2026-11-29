#!/usr/bin/env python3
"""Section authors' step checker (the plan's checker, reading rows.md).

Usage: python3 sec-check.py <step letter> <nextest log> [<section letter>]

Reads /scratch/code/shibboleth/mr-j3-parts/rows.md (Row | File | Home |
Author). Prints the rows homed at or before <step> that fail, every other
failing test that is not a row of the table, and the count of later rows
failing; then "step-ok" or "step-FAIL". With <section letter>, it also
prints how many rows that section authors and how many of them ran.
"""
import re
import sys

ORDER = "MLVOGSHKP"
step, log = sys.argv[1], sys.argv[2]
sec = sys.argv[3] if len(sys.argv) > 3 else None
t = open("/scratch/code/shibboleth/mr-j3-parts/rows.md").read()
rows = re.findall(r"^\| `([a-z][a-z0-9_]+)` \| `[a-z0-9_.]+` \| ([A-Z]) \| ([A-Z]) \|$", t, re.M)
home = {r: h for r, h, _ in rows}
author = {r: a for r, _, a in rows}
lines = open(log).read().splitlines()
fails = {re.sub(r".*\) ", "", l).strip().split("::")[-1] for l in lines if re.match(r"^ +FAIL \[", l)}
passes = {re.sub(r".*\) ", "", l).strip().split("::")[-1] for l in lines if re.match(r"^ +PASS \[", l)}
bad_old = sorted(f for f in fails if f in home and ORDER.index(home[f]) <= ORDER.index(step))
other = sorted(f for f in fails if f not in home)
later = sorted(f for f in fails if f in home and ORDER.index(home[f]) > ORDER.index(step))
print("rows homed at or before", step, "that fail:", bad_old or "none")
print("other failing tests:", other or "none")
print("later rows failing:", len(later))
if sec:
    mine = [r for r in home if author[r] == sec]
    ran = [r for r in mine if r in fails or r in passes]
    print(f"section {sec}: {len(mine)} rows in the table, {len(ran)} ran")
print("step-ok" if not bad_old and not other else "step-FAIL")
