#!/usr/bin/env python3
"""kills.md from each X-green.md's "Rows homed here" table (row -> its last cell)."""
import pathlib, re, sys
P = pathlib.Path("/scratch/code/shibboleth/mr-j3-parts")
out = {}
for x in "MLVOGSHKP":
    f = P / f"{x}-green.md"
    if not f.is_file():
        continue
    t = f.read_text()
    m = re.search(r"^#### Rows homed here\n(.*?)(?=^#### )", t, re.S | re.M)
    if not m:
        print("no table in", x, file=sys.stderr); continue
    for l in m.group(1).splitlines():
        r = re.match(r"^\| `([a-z][a-z0-9_]+)`[^|`]*\|(.*)\|\s*$", l)
        if not r:
            continue
        cells = re.split(r" \| (?=[^`]*(?:`[^`]*`[^`]*)*$)", r.group(2).strip())
        k = cells[-1].strip().replace("|", "\\|")
        out.setdefault(r.group(1), k)
for l in (P / "kills-extra.md").read_text().splitlines():
    r = re.match(r"^\| `([a-z][a-z0-9_]+)` \| (.*) \|$", l)
    if r:
        out.setdefault(r.group(1), r.group(2))
rows = re.findall(r"^\| `([a-z][a-z0-9_]+)` \|", (P / "rows.md").read_text(), re.M)
miss = [r for r in rows if r not in out]
(P / "kills.md").write_text("".join(f"| `{r}` | {out[r]} |\n" for r in rows if r in out))
print(len(rows), "rows;", len(rows) - len(miss), "with a kill;", "missing:", miss)
