#!/usr/bin/env python3
"""Assemble design/PLAN_build_fold-j3.md from the parts (the lead's).

Usage: python3 assemble.py <out plan path>
Reads /scratch/code/shibboleth/mr-j3-parts/. Section files' "### " headings
inside §8 become "#### "; the row table comes from rows.md plus each
section's Kills column (kills.md, "| `row` | kills |" lines).
"""
import pathlib
import re
import sys

P = pathlib.Path("/scratch/code/shibboleth/mr-j3-parts")
ORDER = "MLVOGSHKP"
NAMES = {
    "M": "M: `member --for-spend` in card seats and the cross-verb audit",
    "L": "L: the codec `lost.rs`",
    "V": "V: the verb, its checks and the triage frame",
    "O": "O: the verdict and the plain-item lines",
    "G": "G: destroyed items, carriers and gone seats",
    "S": "S: AT47, the successor command",
    "H": "H: AT48, the older-epoch line and \"E and S\"",
    "K": "K: kit notes, the destination rule and §7a's rows",
    "P": "P: the pages",
}


def r(name):
    return (P / name).read_text()


def demote(t):
    return re.sub(r"^(#{2,3}) ", lambda m: "#" * (len(m.group(1)) + 1) + " ", t, flags=re.M)


def strip_comments(t):
    return re.sub(r"\A<!--.*?-->\n*", "", t, flags=re.S)


def table():
    rows = re.findall(r"^\| `([a-z][a-z0-9_]+)` \| `([a-z0-9_.]+)` \| ([A-Z]) \| ([A-Z]) \|$",
                      r("rows.md"), re.M)
    kills = dict(re.findall(r"^\| `([a-z][a-z0-9_]+)` \| (.+?) \|$", r("kills.md"), re.M))
    out = ["| Row | File | Home | Kills |", "|---|---|---|---|"]
    missing = []
    for name, f, home, _a in rows:
        k = kills.get(name)
        if k is None:
            missing.append(name)
            k = "—"
        out.append(f"| `{name}` | `{f}` | {home} | {k} |")
    if missing:
        print("rows with no Kills entry:", len(missing), missing[:10], file=sys.stderr)
    return "\n".join(out) + "\n", len(rows)


def main():
    outp = pathlib.Path(sys.argv[1])
    tab, n = table()
    parts = [r("lead-head.md"), r("lead-s1.md"), r("lead-s2.md"), r("lead-s3.md"),
             r("lead-s4.md") + tab, r("lead-step01.md")]
    for x in ORDER:
        g = strip_comments(r(f"{x}-green.md"))
        run = r(f"run-{x}.md")
        g2, k = re.subn(r"^#### Step [0-9]+.s run\n.*?(?=^#### )", lambda m: run + "\n", g, count=1, flags=re.S | re.M)
        assert k == 1, f"{x}: no run block"
        parts.append(g2)
    parts.append(r("lead-stepB.md") + "\n#### The edits of step 11 (letter B)\n\n" + r("lead-B-edits.md"))
    parts.append(strip_comments(r("T-green.md")))
    parts.append(r("lead-stepZ.md"))
    parts.append(r("lead-s6.md"))
    parts.append(r("lead-s7.md"))
    parts.append(r("lead-s8.md"))
    parts.append("### 8.1 The lead's edits (letter D, and the lead's E)\n\n" + demote(r("lead-d.md")))
    for i, x in enumerate(ORDER, start=2):
        red = strip_comments(r(f"{x}-red.md"))
        red = red[red.index("#### Edit "):]
        parts.append(f"### 8.{i} Step 1's edits from section {NAMES[x]}\n\n" + demote(red))
    plan = "\n".join(p.rstrip("\n") + "\n" for p in parts)
    sys.path.insert(0, str(P))
    import fill
    for k, v in fill.values().items():
        plan = plan.replace(f"<{k}>", v)
    extra = {}
    xf = P / "fill-replay.txt"
    if xf.is_file():
        import json
        extra = json.loads(xf.read_text())
    for k, v in extra.items():
        plan = plan.replace(f"<{k}>", v)
    left = sorted(set(re.findall(r"<(NR|NRF|NE|NEF|COUNTS|REDSUMMARY|REPINS|GATETABLE|S7|REPLAYTABLE|AFTERP|NITEMS|ITEMTABLE|NADDED|ADDEDLIST|NROWS|NQ|CITECHECKS|NCITES|MKDIRS|CAPTURE_[A-Z]+|NFN|BSUBST|NB|KREGTEST|Z1FIND|Z1WITH|QUOTECHECK|QUOTELINE|NEWFILES|QUESTIONS|REGRADES)>", plan)))
    if left:
        print("placeholders left:", left, file=sys.stderr)
    outp.write_text(plan)
    print(len(plan.splitlines()), "lines;", n, "rows in the table")


if __name__ == "__main__":
    main()
