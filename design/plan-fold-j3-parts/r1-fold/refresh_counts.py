#!/usr/bin/env python3
"""J3 plan review r1 fold: the measured counts, from the fold's replay
(`/scratch/code/shibboleth/mr-j3-r1fold-replay/target/gate/replay-step<N>.log`),
written into run-X.md, fill-replay.txt, fill.py and lead-s7.md."""
import json
import pathlib
import re
import sys

P = pathlib.Path("/scratch/code/shibboleth/mr-j3-parts")
G = pathlib.Path("/scratch/code/shibboleth/mr-j3-r1fold-replay/target/gate")
STEP = dict(zip("MLVOGSHKP", range(2, 11)))
OLDQ = "4138 rows with a Quote column: 3517 quote spec text, 621 cite none"
NEWQ = "4140 rows with a Quote column: 3519 quote spec text, 621 cite none"


def log(n):
    return (G / f"replay-step{n}.log").read_text()


def summary(t):
    m = re.findall(r"^ +Summary \[[^\]]*\] (.*)$", t, re.M)
    return m[0]


def rep_re(s, pat, new, cnt=1):
    s2, k = re.subn(pat, new, s)
    if k != cnt:
        sys.exit(f"{pat!r}: {k}")
    return s2


meas = {}
for x, n in STEP.items():
    t = log(n)
    summ = summary(t)
    later = int(re.search(r"^later rows failing: (\d+)$", t, re.M).group(1))
    edits = re.search(r"^plan-edits: applied (\d+) edit\(s\) of step " + x + r" to (\d+) file\(s\)$", t, re.M).groups()
    assert "step-ok" in t, x
    meas[x] = (summ, later, edits)
    p = P / f"run-{x}.md"
    s = p.read_text()
    s = rep_re(s, r"Summary \[…\] \d+ tests run: [^`]*`", f"Summary […] {summ}`")
    s = rep_re(s, r"(?m)^later rows failing: \d+$", f"later rows failing: {later}")
    s = rep_re(s, r"plan-edits: applied \d+ edit\(s\) of step " + x + r" to \d+ file\(s\)",
               f"plan-edits: applied {edits[0]} edit(s) of step {x} to {edits[1]} file(s)")
    s = s.replace(OLDQ, NEWQ)
    p.write_text(s)
    print(x, summ, later, edits)

t1 = log(1)
red = summary(t1)
nr = re.search(r"applied (\d+) edit\(s\) of step R to (\d+) file", t1).groups()
ne = re.search(r"applied (\d+) edit\(s\) of step E to (\d+) file", t1).groups()
old = re.search(r"^(old: .*)$", t1, re.M).group(1)
new = re.search(r"^(new: .*)$", t1, re.M).group(1)
fj3 = re.search(r"^(FJ3: .*)$", t1, re.M).group(1)
nrows = int(fj3.split()[1])
nfn = re.findall(r"^(\d+)$", t1, re.M)
print("RED", red, nr, ne, old, new, fj3, nfn)
t11, t12 = log(11), log(12)
fx = P / "fill-replay.txt"
v = json.loads(fx.read_text())
v["NR"], v["NRF"] = nr
v["NE"], v["NEF"] = ne
v["COUNTS"] = f"`{old}`, `{new}`, `{fj3}`; then `{nrows}`"
nfail = int(re.search(r"(\d+) failed", red).group(1))
ntot = int(re.search(r"(\d+) tests run", red).group(1))
v["REDSUMMARY"] = (f"`N0+{nrows} tests run: N0-{nfail - nrows} passed, {nfail} failed, S0+1 skipped` "
                   f"(measured: `{red}`; the {nfail} are the {nrows} rows and the {nfail - nrows} rewritten tests)")
fin = summary(re.search(r"nextest.log: (.*)", t11).group(0).replace("target/gate/nextest.log:", ""))  if False else re.search(r"nextest.log: +Summary \[[^\]]*\] (.*)", t11).group(1)
rows = re.search(r"rows.log: +Summary \[[^\]]*\] (.*)", t11).group(1)
rg = re.search(r"regtest.log: +Summary \[[^\]]*\] (.*)", t11).group(1)
head = re.search(r"^(\d+ \d+)$", t11, re.M).group(1)
g = v["GATETABLE"]
g = re.sub(r"N = N0 \+ \d+ \(the \d+ J3 rows", f"N = N0 + {nrows + 2} (the {nrows} J3 rows", g)
g = re.sub(r"measured: `\d+ tests run: \d+ passed, \d+ skipped`", f"measured: `{fin}`", g)
g = g.replace(OLDQ, NEWQ)
g = re.sub(r"`head -1` prints `\d+ \d+`; exit 0, `[^`]*`; TRACE holds \d+ FJ3 rows \(`\d+`\)",
           f"`head -1` prints `{head}`; exit 0, `{rows}`; TRACE holds {nrows} FJ3 rows (`{nrows}`)", g)
v["GATETABLE"] = g
rt = ["| Step | Edits | nextest |", "|---|---|---|"]
extra = {"K": " (and the 13 kit vectors, their hashes as step 9 gives them; the regtest rows `31 tests run: 31 passed`)",
         "P": " (and the pages regeneration, hashes `b39cc9e3…a902`, `05dd9865…c941`)"}
for x, n in STEP.items():
    rt.append(f"| {n} ({x}) | {meas[x][2][0]}{extra.get(x, '')} | `{meas[x][0]}` |")
v["REPLAYTABLE"] = "\n".join(rt)
nb = re.search(r"applied (\d+) edit\(s\) of step B", t11).group(1)
nt = re.search(r"applied (\d+) edit\(s\) of step T", t12).group(1)
a = v["AFTERP"]
a = re.sub(r"step 11's \d+ B edits", f"step 11's {nb} B edits", a)
a = re.sub(r"its gate: nextest `[^`]*`", f"its gate: nextest `{fin}`", a)
a = re.sub(r"the J3 rows `\d+ tests run: \d+ passed`", f"the J3 rows `{rows.split(',')[0]}`", a)
a = re.sub(r"step 12's \d+ T edits", f"step 12's {nt} T edits", a)
v["AFTERP"] = a
fx.write_text(json.dumps(v, indent=1, ensure_ascii=False) + "\n")
f = P / "fill.py"
s = f.read_text().replace(OLDQ, NEWQ)
f.write_text(s)
print("fill: ok", nb, nt, fin, rows, rg, head)
