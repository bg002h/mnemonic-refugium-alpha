#!/usr/bin/env python3
"""Collect every section report's row table and mutation legend.

Writes rows.json: {row: {sec, file, kind, kills, runs}} and legends.json:
{sec: [(id, text)]}. A report whose rows name mutations inline gets ids
<SEC><n> in order of first use; a report with a legend keeps its ids.
"""
import json
import pathlib
import re

P = pathlib.Path(__file__).parent
REPS = {"A": "a/design/plan-w14s1-parts/A-report.md", "G": "g/design/plan-w14s1-parts/G-report.md",
        "C": "c/design/plan-w14s1-parts/C-report.md", "P": "p/design/plan-w14s1-parts/P-report.md",
        "K": "k/design/plan-w14s1-parts/k-report.md", "S": "s/design/plan-w14s1-parts/S-report.md",
        "V": "v/design/plan-w14s1-parts/V-report.md"}
ROOT = "/scratch/code/shibboleth/mr-w14s1-sec-"


def cells(line):
    out, cur, tick = [], "", False
    body = line.strip()[1:-1]
    i = 0
    while i < len(body):
        ch = body[i]
        if ch == "`":
            tick = not tick
        if ch == "\\" and i + 1 < len(body) and body[i + 1] == "|":
            cur += "|"; i += 2; continue
        if ch == "|" and not tick:
            out.append(cur.strip()); cur = ""
        else:
            cur += ch
        i += 1
    out.append(cur.strip())
    return out


rows, legends = {}, {}
for sec, rel in REPS.items():
    t = pathlib.Path(ROOT + rel).read_text()
    a = t.index("## (a)")
    b = t.index("\n## ", a + 5)
    part = t[a:b]
    leg = []
    for l in part.split("\n"):
        m = re.match(r"^- (?:\*\*([A-Z][0-9]*)\*\*|(M[0-9]+)) (.*)$", l)
        if m:
            leg.append((m.group(1) or m.group(2), m.group(3)))
    ids = {i for i, _ in leg}
    inline = {}
    for l in part.split("\n"):
        if not l.startswith("| ") or l.startswith("| row") or l.startswith("|---"):
            continue
        c = cells(l)
        name = re.match(r"`?([a-z][a-z0-9_]+)`?", c[0]).group(1)
        kills = c[3]
        if not any(re.fullmatch(r"[A-Z][0-9]*", k.strip().split(" ")[0]) for k in re.split(r"[,;]| \(also ", kills)) or not ids:
            # an inline mutation: give it an id
            key = kills
            if key not in inline:
                inline[key] = f"{sec}{len(inline) + 1}"
                leg.append((inline[key], kills))
            kills = inline[key]
        else:
            kills = ", ".join(f"{sec}-{x}" for x in re.findall(r"\b(M[0-9]+|[A-Z])\b", kills) if x in ids)
        rows[name] = {"sec": sec, "file": c[1], "kind": c[2], "kills": kills, "runs": c[4] if len(c) > 4 else ""}
    legends[sec] = leg
json.dump(rows, open(P / "rows.json", "w"), indent=1, ensure_ascii=False)
json.dump(legends, open(P / "legends.json", "w"), indent=1, ensure_ascii=False)
print(len(rows), {s: len(v) for s, v in legends.items()})
