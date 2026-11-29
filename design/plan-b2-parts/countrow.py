import pathlib, re
p = pathlib.Path("design/TRACE_mr_v0_1.md"); s = p.read_text(); lines = s.split("\n")
st = [i for i, l in enumerate(lines) if l.startswith("## mr-batch-2: twelve printed-command and wrong-data fixes (spec)")]
en = [i for i, l in enumerate(lines) if l.startswith("## Counts per phase")]
assert len(st) == 1 and len(en) == 1 and st[0] < en[0]
names = ["D", "P", "W", "O", "F", "V", "A"]
add = [0] * 7
for l in lines[st[0]:en[0]]:
    m = re.match(r"^\|.*\| ([A-Z]) \| B2 \| (p13s_[a-z0-9_]+) \|", l)
    if m:
        add[names.index(m.group(1))] += 1
num = lambda x: int(x.strip().strip("*"))
tot = [i for i, l in enumerate(lines) if l.startswith("| **Total** |")]
assert len(tot) == 1
tot = tot[0]
assert not any(l.startswith("| **B2** |") for l in lines)
c = lines[tot].split("|")
rows, cols = num(c[3]), [num(c[k]) for k in range(4, 11)]
assert rows == sum(cols), (rows, cols)
new_rows = rows + sum(add)
new_cols = [a + b for a, b in zip(cols, add)]
old_total = lines[tot]
c[3] = f" **{new_rows}** "
for k, v in zip(range(4, 11), new_cols):
    c[k] = f" {v} "
lines[tot] = "|".join(c)
row = ("| **B2** | mr-batch-2 build: the move's and the orders' step 2, the closed heirs' clause, AT4's `--seeds` and passphrase clauses, AT53 and the \"For a co-signer\" page, NETWORK in the seat-key procedure, `upgrade`'s KEY at a `00000000` seat and its witness remedy, `create`'s coin lead and `--hot-key` record text, the row-path words, AT81 on a predecessor without fingerprints, the NOFP note | **"
       + str(sum(add)) + "** | " + " | ".join(str(a) for a in add) + " | — | 0 |")
lines.insert(tot, row)
anchor = [i for i, l in enumerate(lines) if l.startswith("**W14S1 re-pinned test files**")]
assert len(anchor) == 1
delta = ", ".join(f"{n} +{a}" for n, a in zip(names, add) if a)
para = ("**mr-batch-2 build** (spec §12; plan `design/PLAN_build_batch-2.md`; RED `<B2-RED>`, last GREEN `<B2-GREEN>`) adds "
        f"{sum(add)} rows ({delta}) in a new phase row B2: the rows of section \"mr-batch-2: twelve printed-command and wrong-data fixes (spec)\", the plan's among them: "
        f"the Total {rows:,} to **{new_rows:,}**. It retires no row; it rewrites the text of the rows step 1's TRACE edits name. The columns sum to the Total: "
        f"{new_rows:,} = " + " + ".join(f"{n} {v:,}" for n, v in zip(names, new_cols)) + ".")
end = next(i for i in range(anchor[0], len(lines)) if lines[i] == "")
lines.insert(end, "")
lines.insert(end + 1, para)
assert new_rows == sum(new_cols)
p.write_text("\n".join(lines))
print("old:", old_total); print("new:", lines[tot + 1]); print("B2:", sum(add), add)
