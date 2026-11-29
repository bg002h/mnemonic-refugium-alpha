## 5. Steps

Every command runs in the build worktree unless it says otherwise, in a
POSIX shell (bash or zsh; not fish, where `$?` is `$status`) with the
toolchain `PATH` of §1 and `export MR_REQUIRE_TOOLS=1`. Capture each gate
run once to a file under `target/gate/` and grep that file; never run a
suite twice for its counts. "Stop and ask" is §6. Commit messages end with
the attribution lines of your session's system reminder.

**Every GREEN step's run** (steps 2 to 10) is the same eight commands
after its own `touch` lines and edits, with that step's letter as `S`
and its label as `L` (each step gives both, and its expected output):

```sh
cargo build --locked --all-targets > target/gate/$L-build.log 2>&1; echo "build exit $?"
cargo fmt --check > target/gate/$L-fmt.log 2>&1; echo "fmt exit $?"
cargo clippy --locked --all-targets -- -D warnings > target/gate/$L-clippy.log 2>&1; echo "clippy exit $?"
RUSTDOCFLAGS="-D warnings" cargo doc --locked --workspace --no-deps --document-private-items --all-features > target/gate/$L-rustdoc.log 2>&1; echo "rustdoc exit $?"
cargo test --locked --doc > target/gate/$L-doctest.log 2>&1; echo "doctest exit $?"
cargo nextest run --locked --no-fail-fast > target/gate/$L.log 2>&1; echo "nextest exit $?"
grep -E '^ +Summary' target/gate/$L.log
python3 scripts/trace-quote-check.py | sed 's/.*; 192/192/'
python3 - "$S" target/gate/$L.log <<'PY'
import re, sys
order = "MLVOGSHKP"
s, log = sys.argv[1], sys.argv[2]
t = open("design/PLAN_build_fold-j3.md").read()
t = t[t.index("\n| Row | File | Home | Kills |\n|---") + 1:]
t = t[: t.index("\n\n")]
home = dict(re.findall(r"^\| `([a-z][a-z0-9_]+)` \| `[a-z0-9_]+\.rs` \| ([A-Z]) \|", t, re.M))
lines = open(log).read().splitlines()
fails = {re.sub(r".*\) ", "", l).strip().split("::")[-1] for l in lines if re.match(r"^ +FAIL \[", l)}
ran = {re.sub(r".*\) ", "", l).strip().split("::")[-1] for l in lines if re.match(r"^ +(PASS|FAIL) \[", l)}
bad_old = sorted(f for f in fails if f in home and order.index(home[f]) <= order.index(s))
other = sorted(f for f in fails if f not in home)
later = sorted(f for f in fails if f in home and order.index(home[f]) > order.index(s))
missing = sorted(r for r in home if r not in ran)
print("rows homed at or before", s, "that fail:", bad_old or "none")
print("other failing tests:", other or "none")
print("later rows failing:", len(later))
print("rows that did not run:", missing or "none")
print("step-ok" if not bad_old and not other and not missing else "step-FAIL")
PY
```

Expected, every step: `build exit 0`, `fmt exit 0`, `clippy exit 0`,
`rustdoc exit 0`, `doctest exit 0`; `nextest exit 100` (exit 0 at step
10, when no row fails); the Summary line the step gives; the quote
check's `192 rows with a quote the spec does not hold (194 pieces: 0
new, 194 allowlisted); 0 stale allowlist entries; 0 unparsed` (or the
line the step gives, when it rewrites quoted rows); the checker's lines
the step gives, ending `step-ok`. Then commit, as the step says.

### Step 0: worktree, base, re-check before build

```sh
cd /scratch/code/shibboleth/mnemonic-refugium && git fetch origin
git worktree add -b build/fold-j3 ../mr-fold-j3-build origin/master
cd ../mr-fold-j3-build
export PATH=$HOME/.rustup/toolchains/1.85.0-x86_64-unknown-linux-gnu/bin:$HOME/.cargo/bin:$PATH
export MR_REQUIRE_TOOLS=1
cargo clippy --version
mkdir -p target/gate
test -f design/PLAN_build_fold-j3.md && test -f scripts/plan-edits.py && echo inputs-present
grep -c 'J3-PLAN-OPEN Q[0-9]* ANSWERED' design/PLAN_build_fold-j3.md
grep -c '| fj3_compute_renumbered_shape |' design/TRACE_mr_v0_1.md
grep -c '| fj3_member_renumbered_shape_paths |' design/TRACE_mr_v0_1.md
grep -c 'sweep it off$' design/SPEC_refugium_mr1.md
/scratch/cache/ci-tools/bin/mk --version
```

Expected: `clippy 0.1.85 (4d91de4e48 2025-02-17)`; `inputs-present`;
`<NQ>` (each answered question's marker line, §3.2; fewer: stop and
ask); `1`, `1` and `1` (this PR's plan-owned rows and Q3's spec text are
on master); `mk 0.13.0`.

Then the §2 check (its `<NITEMS> True`) and the re-check of the main
citations (each `grep -cF` prints `1`):

```sh
<CITECHECKS>
python3 scripts/plan-edits.py design/PLAN_build_fold-j3.md --step E --check | tail -1
```

Expected: <NCITES> lines of `1`; then `plan-edits: all <NE> edit(s) of
step E apply (--check: nothing written)` (step 1's TRACE edits; every
other edit is checked by applying it at its step, which stops on any
failure). Then the baseline, **before** step 1 touches any file:

```sh
cargo nextest run --locked > target/gate/base.log 2>&1; echo "base exit $?"
grep -E '^ +Summary' target/gate/base.log
python3 scripts/trace-quote-check.py
```

Expected: `base exit 0`; write down its `N tests run: N passed, S
skipped` as **N0** and **S0** (at `1ae6382c`: 4012 and 35); the quote
check exits 0 with `0 new` and `0 stale allowlist entries`. Any other
output: stop and ask.

### Step 1: RED (the skeleton, every row, TRACE)

One commit. It adds the lead's skeleton (letter **D**: Q1's mapping
helper, `mr_codec::lost`'s input types, the empty `mr_codec::lost_text`,
the fixtures `fj3_common`, the six row files and their `all.rs` lines),
every J3 row's test and every existing test J3 rewrites (letter **R**),
<CAPTURE_SUMMARY>the TRACE row-text fixes (letter **E**) and the FJ3
count row; it changes no behaviour of `mr`. Its edit blocks are in §8;
apply them only with the commands below, in this order.

**1.1 New files.**

```sh
mkdir -p crates/mr-cli/tests/fj3_common<MKDIRS>
touch crates/mr-codec/src/lost.rs crates/mr-codec/src/lost_text.rs crates/mr-cli/tests/fj3_common/mod.rs crates/mr-cli/tests/fj3_at47.rs crates/mr-cli/tests/fj3_kits.rs crates/mr-cli/tests/fj3_los.rs crates/mr-cli/tests/fj3_lost.rs crates/mr-cli/tests/fj3_member.rs crates/mr-cli/tests/fj3_pages.rs
```

**1.2 The edits.**

```sh
python3 scripts/plan-edits.py design/PLAN_build_fold-j3.md --step D
python3 scripts/plan-edits.py design/PLAN_build_fold-j3.md --step R
python3 scripts/plan-edits.py design/PLAN_build_fold-j3.md --step E
```

Expected: `plan-edits: applied 14 edit(s) of step D to 13 file(s)`,
`plan-edits: applied <NR> edit(s) of step R to <NRF> file(s)`,
`plan-edits: applied <NE> edit(s) of step E to <NEF> file(s)` (§8's
counts).

<CAPTURE_STEP>

**1.4 TRACE's count row and paragraph** (decision D12; it counts the FJ3
rows of TRACE's own table by Kind):

```sh
python3 - <<'PY'
import pathlib, re
p = pathlib.Path("design/TRACE_mr_v0_1.md"); s = p.read_text(); lines = s.split("\n")
st = [i for i, l in enumerate(lines) if l.startswith("## Fold J, slice J3")]
en = [i for i, l in enumerate(lines) if l.startswith("## Export per-shape epoch axis fix")]
assert len(st) == 1 and len(en) == 1
names = ["D", "P", "W", "O", "F", "V", "A"]
add = [0] * 7
for l in lines[st[0]:en[0]]:
    m = re.match(r"^\|.*\| ([A-Z]) \| FJ3 \| (fj3_[a-z0-9_]+) \|", l)
    if m:
        add[names.index(m.group(1))] += 1
tot = [i for i, l in enumerate(lines) if l.startswith("| **Total** |")]
assert len(tot) == 1, tot
c = lines[tot[0]].split("|")
num = lambda x: int(x.strip().strip("*"))
rows, cols = num(c[3]), [num(c[k]) for k in range(4, 11)]
assert rows == sum(cols), (rows, cols)
new_rows, new_cols = rows + sum(add), [a + b for a, b in zip(cols, add)]
old = lines[tot[0]]
c[3] = f" **{new_rows}** "
for k, v in zip(range(4, 11), new_cols): c[k] = f" {v} "
lines[tot[0]] = "|".join(c)
row = f"| **FJ3** | fold J slice J3 build: `mr lost-or-stolen` (its checks, what it computes, the triage AT36 to AT51, AT47, AT48, the older-epoch line), `member --for-spend` and the audited readers in card seats, the kit lines AT52, AT72, AT73, the destination rule, J3's pages | **{sum(add)}** | " + " | ".join(str(a) for a in add) + " | — | 0 |"
lines.insert(tot[0], row)
last = [i for i, l in enumerate(lines) if l.startswith("**FJ2 re-pins**")]
assert len(last) == 1, "no single FJ2 re-pins paragraph: stop and ask"
delta = ", ".join(f"{n} +{a}" for n, a in zip(names, add) if a)
para = (f"**Fold J, slice J3 build** (spec \"Fold J, slice J3\"; plan `design/PLAN_build_fold-j3.md`; RED `<FJ3-RED>`, last GREEN `<FJ3-GREEN>`) adds {sum(add)} rows ({delta}) in a new phase row FJ3: the rows of section \"Fold J, slice J3\", the plan's among them: the Total {rows:,} to **{new_rows:,}**. It retires no row; it rewrites the text of the rows step 1's TRACE edits name. The columns sum to the Total: {new_rows:,} = " + " + ".join(f"{n} {v:,}" for n, v in zip(names, new_cols)) + ".")
end = next(i for i in range(last[0], len(lines)) if lines[i] == "")
lines.insert(end, "")
lines.insert(end + 1, para)
assert new_rows == sum(new_cols)
p.write_text("\n".join(lines))
print("old:", old); print("new:", lines[tot[0] + 1]); print("FJ3:", sum(add), add)
PY
grep -cE '\| FJ3 \| fj3_[a-z0-9_]+ \| \|$' design/TRACE_mr_v0_1.md
```

Expected: <COUNTS> (measured on the base with this PR's plan-owned rows
and step 1's E edits; on a later base the old Total is whatever the
earlier builds left, and the script adds the same deltas).

**1.5 Checks, then the RED run.**

```sh
cargo build --locked --all-targets > target/gate/red-build.log 2>&1; echo "build exit $?"
cargo fmt --check; echo "fmt exit $?"
cargo clippy --locked --all-targets -- -D warnings > target/gate/red-clippy.log 2>&1; echo "clippy exit $?"
RUSTDOCFLAGS="-D warnings" cargo doc --locked --workspace --no-deps --document-private-items --all-features > target/gate/red-rustdoc.log 2>&1; echo "rustdoc exit $?"
python3 scripts/trace-quote-check.py
cat crates/mr-cli/tests/fj3_*.rs | grep -oE '^fn fj3_[a-z0-9_]+\(\)' | sort | uniq -d
cat crates/mr-cli/tests/fj3_*.rs | grep -cE '^fn fj3_[a-z0-9_]+\(\)'
cargo nextest run --locked --no-fail-fast > target/gate/red.log 2>&1; echo "red exit $?"
grep -E '^ +Summary' target/gate/red.log
grep -E '^ +FAIL \[' target/gate/red.log | sed -E 's/.*\) //' | sort -u > target/gate/red-fail.txt
grep -vE ' fj3_[a-z0-9_]+::fj3_' target/gate/red-fail.txt
grep -E '^ +PASS \[' target/gate/red.log | sed -E 's/.*\) //' | grep -E ' fj3_[a-z0-9_]+::fj3_' | sort -u
```

Expected: `build exit 0`; `fmt exit 0`; `clippy exit 0`; `rustdoc exit
0`; the quote check exits 0 with `0 new` and `0 stale allowlist
entries`; the `uniq -d` line prints nothing; the count `<NFN>`; `red
exit 100`; <REDSUMMARY>. The first `grep` after the summary prints
exactly the existing tests §4.3 lists with a non-`fj3_` name (each
rewritten by step 1 to pin J3's text; each passes at its home step). The
last `grep` prints nothing: no J3 row passes at RED (measured). Any
passing row: stop and ask (its test does not check its rule).

```sh
git add -A crates scripts design
git status --short | grep -vE '^(A|M)  (crates|scripts|design)/' ; echo "unexpected: $?"
git commit -F target/gate/red-msg.txt
```

`git status --short` lists only added and modified paths under `crates/`,
`scripts/` and `design/` (`unexpected: 1`). `target/gate/red-msg.txt`
(written with your file-editing tool):

```text
RED: fold J slice J3 (spec "Fold J, slice J3")

Plan design/PLAN_build_fold-j3.md, step 1: edits D1-D14 (the skeleton),
the sections' R and E edits (§8), <CAPTURE_MSG>the FJ3 rows (TRACE
section "Fold J, slice J3", the plan's included), the existing tests J3
rewrites, the TRACE row-text fixes, the Counts row FJ3.

<Summary line of red.log>
J3 rows passing at RED: none
trace-quote-check: <its one line>
```
