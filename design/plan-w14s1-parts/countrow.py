import pathlib, re
p = pathlib.Path("design/TRACE_mr_v0_1.md"); s = p.read_text(); lines = s.split("\n")
st = [i for i, l in enumerate(lines) if l.startswith("## W-14, stage 1: derivation and record grammar (spec)")]
en = [i for i, l in enumerate(lines) if l.startswith("## Counts per phase")]
assert len(st) == 1 and len(en) == 1 and st[0] < en[0]
names = ["D", "P", "W", "O", "F", "V", "A"]
add = [0] * 7
for l in lines[st[0]:en[0]]:
    m = re.match(r"^\|.*\| ([A-Z]) \| W14S1 \| (w14s1_[a-z0-9_]+) \|", l)
    if m:
        add[names.index(m.group(1))] += 1
num = lambda x: int(x.strip().strip("*"))
def row_of(tag):
    at = [i for i, l in enumerate(lines) if l.startswith(f"| **{tag}** |")]
    assert len(at) == 1, (tag, at)
    return at[0]
# The two rows retired by W-14 stage 1: FI-2 and FI-3, each one A row.
ret = {"FI-2": "A", "FI-3": "A"}
old = {}
for tag, kind in ret.items():
    i = row_of(tag); c = lines[i].split("|")
    old[tag] = num(c[3])
    k = 4 + names.index(kind)
    assert num(c[k]) >= 1
    c[3] = f" **{num(c[3]) - 1}** "; c[k] = f" {num(c[k]) - 1} "
    lines[i] = "|".join(c)
tot = row_of("Total")
c = lines[tot].split("|")
rows, cols = num(c[3]), [num(c[k]) for k in range(4, 11)]
assert rows == sum(cols), (rows, cols)
sub = [0] * 7
sub[names.index("A")] = 2
new_rows = rows + sum(add) - 2
new_cols = [a + b - d for a, b, d in zip(cols, add, sub)]
old_total = lines[tot]
c[3] = f" **{new_rows}** "
for k, v in zip(range(4, 11), new_cols):
    c[k] = f" {v} "
lines[tot] = "|".join(c)
row = ("| **W14S1** | W-14 stage 1 build: walk 2b, the horizon's high bit, every printed `mr child --check` naming `--letters`, the per-root `--root-letters`, `--grown none`, the later-card line on every card of a set with a root, G31 | **"
       + str(sum(add)) + "** | " + " | ".join(str(a) for a in add) + " | — | 0 |")
lines.insert(tot, row)
anchor = [i for i, l in enumerate(lines) if l.startswith("**FJ3 re-pinned test files**")]
assert len(anchor) == 1
delta = ", ".join(f"{n} +{a}" for n, a in zip(names, add) if a)
para = ("**W-14 stage 1 build** (spec §11.1; plan `design/PLAN_build_w14-stage1.md`; RED `<W14S1-RED>`, last GREEN `<W14S1-GREEN>`) adds "
        f"{sum(add)} rows ({delta}) in a new phase row W14S1: the rows of section \"W-14, stage 1: derivation and record grammar (spec)\", the plan's among them; "
        "it retires 2 rows (`fi_chain_letters_filter_d_at_b_successor_index`, FI-2, A −1; `fi_mr_child_letters_filter_d_at_b_successor_index`, FI-3, A −1): "
        f"FI-2 {old['FI-2']} to **{old['FI-2'] - 1}**, FI-3 {old['FI-3']} to **{old['FI-3'] - 1}**, the Total {rows:,} to **{new_rows:,}**. "
        "It rewrites the text of the rows step 1's TRACE edits name. The columns sum to the Total: "
        f"{new_rows:,} = " + " + ".join(f"{n} {v:,}" for n, v in zip(names, new_cols)) + ".")
end = next(i for i in range(anchor[0], len(lines)) if lines[i] == "")
lines.insert(end, "")
lines.insert(end + 1, para)
assert new_rows == sum(new_cols)
p.write_text("\n".join(lines))
print("old:", old_total); print("new:", lines[tot + 1]); print("W14S1:", sum(add), add)
