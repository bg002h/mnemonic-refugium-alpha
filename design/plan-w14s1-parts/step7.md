### Step 7: bookkeeping and the phase-close gate (letter B)

**7.1 The commits into FOLLOWUPS and TRACE.**

```sh
RED=$(git rev-parse --short=8 "$(git log -1 --format=%H --grep='^RED: W-14 stage 1')")
for L in W H C P L; do eval "G_$L=\$(git rev-parse --short=8 \"\$(git log -1 --format=%H --grep='^GREEN $L: W-14 stage 1')\")"; done
echo "$RED $G_W $G_H $G_C $G_P $G_L"
python3 scripts/plan-edits.py design/PLAN_build_w14-stage1.md --step B --subst RED=$RED --subst GW=$G_W --subst GH=$G_H --subst GC=$G_C --subst GP=$G_P --subst GL=$G_L
sed -i "s/<W14S1-RED>/$RED/; s/<W14S1-GREEN>/$G_L/" design/TRACE_mr_v0_1.md
grep -c "RED \`$RED\`, last GREEN \`$G_L\`" design/TRACE_mr_v0_1.md
grep -c '<G[WHCPL]>\|<RED>\|<W14S1-' design/FOLLOWUPS.md design/TRACE_mr_v0_1.md
```

Expected: six 8-digit hashes on one line (a missing commit prints an empty
field: stop and ask); `plan-edits: applied 7 edit(s) of step B to 1
file(s)` (FOLLOWUPS: `w14-stage1-build-impact`'s items, each closed by the
GREEN §2 names, (10) closing at landing; `w14s1-runs-owed`'s 32 items, each
closed by its row's home GREEN; `api-stub-check-extern-crate-dup` closed by
P; the four review entries' status lines); `1`; then
`design/FOLLOWUPS.md:1` (the base's one: a J2 review note, FOLLOWUPS
line 3392, quotes `<RED>`) and `design/TRACE_mr_v0_1.md:0` (no
placeholder left). Then the paragraph naming the existing test files the build
re-pins, under TRACE's W14S1 count paragraph:

```sh
git diff --name-only --diff-filter=M "$RED"^ HEAD -- crates/mr-cli/tests crates/mr-codec/tests | grep -E '\.rs$' > target/gate/repins.txt
cat target/gate/repins.txt
python3 - <<'PY'
import pathlib
p = pathlib.Path("design/TRACE_mr_v0_1.md"); s = p.read_text()
files = [l.strip() for l in pathlib.Path("target/gate/repins.txt").read_text().splitlines() if l.strip()]
para = "**W14S1 re-pinned test files** (Build impact (2), (4), (5), (6), (11)): the existing test files the W-14 stage 1 build changes, each for a value walk 2b moves, the horizon's high bit or a stage-1 text its tests now pin: " + "; ".join(f"`{f}`" for f in files) + "."
at = s.index("**W-14 stage 1 build**")
end = s.index("\n", at)
p.write_text(s[: end + 1] + "\n" + para + "\n" + s[end + 1 :])
print(para)
PY
```

Expected: {{REPINS}}, then the paragraph.

**7.2 The phase-close gate** (repo `CLAUDE.md` "Process gates", and CI's
jobs as `.github/workflows/ci.yml` and `trace.yml` run them; RULES "Build
gate = full CI"), each run once, captured:

```sh
cargo nextest run --locked --workspace --all-targets --all-features --no-fail-fast > target/gate/nextest.log 2>&1; echo "nextest exit $?"
cargo test --locked --workspace --doc --all-features > target/gate/doc.log 2>&1; echo "doc exit $?"
cargo fmt --all --check > target/gate/fmt.log 2>&1; echo "fmt exit $?"
cargo clippy --locked --workspace --all-targets --all-features -- -D warnings > target/gate/clippy.log 2>&1; echo "clippy exit $?"
RUSTDOCFLAGS="-D warnings" cargo doc --locked --workspace --no-deps --document-private-items --all-features > target/gate/rustdoc.log 2>&1; echo "rustdoc exit $?"
bash ci/repro/vendor-freshness.sh > target/gate/vendor.log 2>&1; echo "vendor exit $?"
python3 scripts/test_trace_quote_check.py > target/gate/trace-tests.log 2>&1; echo "trace-tests exit $?"
python3 scripts/trace-quote-check.py > target/gate/trace.log 2>&1; echo "trace exit $?"
python3 scripts/test_trace_runs_check.py > target/gate/runs-tests.log 2>&1; echo "runs-tests exit $?"
python3 scripts/trace-runs-check.py > target/gate/runs.log 2>&1; echo "runs exit $?"
python3 scripts/test_plan_edits.py > target/gate/plan-edits-tests.log 2>&1; echo "plan-edits-tests exit $?"
python3 scripts/fold-j1-identity.py --check > target/gate/identity.log 2>&1; echo "identity exit $?"
python3 scripts/fold-i-identity.py --check > target/gate/identity-i.log 2>&1; echo "identity-i exit $?"
python3 - > target/gate/filters.txt <<'PY'
import re
t = open("design/TRACE_mr_v0_1.md").read()
rows = re.findall(r"\| W14S1 \| (w14s1_[a-z0-9_]+) \|", t)
twelve = ["fh_1_help_prints_the_procedure_word_for_word", "fi_help_prints_the_thirteen_procedures_word_for_word", "fj2_proc_list_and_help", "fj2_proc_page_adding_a_person", "fj2_proc_page_replacing_a_seat", "fj3_proc_first_steps_live_card", "fj3_proc_list_and_help", "fj3_proc_page_first_steps", "fj3_proc_page_journal_first", "fj3_proc_page_kept_as_lost", "fj3_proc_page_root_stolen", "fj3_proc_rpi_restoring_when"]
f = lambda rs: "test(/(^|::)(" + "|".join(rs) + ")$/)"
print(len(rows), len(set(rows)), len(twelve))
print(f(rows))
print(f(twelve))
PY
head -1 target/gate/filters.txt
cargo nextest run --locked -E "$(sed -n 2p target/gate/filters.txt)" > target/gate/rows.log 2>&1; echo "rows exit $?"
cargo nextest run --locked -E "$(sed -n 3p target/gate/filters.txt)" > target/gate/twelve.log 2>&1; echo "twelve exit $?"
bash scripts/regtest-spend/run.sh /nix/store/h014588m81wq2q1pw5s81b8hv610ziy3-bitcoind-31.1/bin > target/gate/regtest.log 2>&1; echo "regtest exit $?"
grep -hE '^ +Summary' target/gate/nextest.log target/gate/rows.log target/gate/twelve.log target/gate/regtest.log | sed -E 's/^ +Summary \[ *[0-9.]+s\] //'
grep -E '^test result' target/gate/doc.log | sed -E 's/; finished in .*//' | sort | uniq -c
bash scripts/api-stub-check.sh > target/gate/api-stub.log 2>&1; echo "api-stub exit $?"
grep -c 'could not compile `mr-codec`' target/gate/api-stub.log
grep -oE '^error\[E[0-9]+\]' target/gate/api-stub.log | sort | uniq -c
tail -1 target/gate/vendor.log; tail -1 target/gate/trace.log; tail -1 target/gate/runs.log; cat target/gate/identity.log target/gate/identity-i.log
tail -1 target/gate/trace-tests.log; tail -1 target/gate/runs-tests.log; tail -1 target/gate/plan-edits-tests.log
grep -c '"test not found: w14s1_' scripts/trace-runs-allowlist.txt
git diff 96fcc847 -- scripts/trace-runs-allowlist.txt | grep '^+\[' | sed 's/, "runs nothing printed"\]//'
```

{{GATE}}

The regtest step needs Core v26 or later; `/usr/local/bin/bitcoind` on
13764k is Core 25 (papercut 2026-10-07): use the nix path above; if it is
gone, do not claim the step, say so in the PR, and stop and ask. The
last two lines are FOLLOWUPS `w14s1-runs-owed`'s closing check (§3.1 D12):
`0`, then the nine (P) rows, one per line. Any other count or exit: stop
and ask.

Write `target/gate/close-msg.txt` (below, its placeholders filled from the
logs, your attribution lines last) with your file-editing tool, then:

```sh
test -s target/gate/close-msg.txt && echo close-msg-written
git add -A crates scripts design
git status --short | grep -vE '^(A|M|D)  (crates|scripts|design)/' ; echo "unexpected: $?"
git commit -F target/gate/close-msg.txt
```

Expected: `close-msg-written`; only `design/FOLLOWUPS.md` and
`design/TRACE_mr_v0_1.md` staged (`unexpected: 1`); the commit.
`target/gate/close-msg.txt`:

```text
W-14 stage 1: bookkeeping and the phase-close gate

Plan design/PLAN_build_w14-stage1.md, step 7: edits B1-B7 (FOLLOWUPS
closures), TRACE's W14S1 count paragraph and re-pinned files.

nextest: <its Summary line>
W14S1 rows by exact name: <rows.log's Summary> (TRACE holds 74)
the 12 spec-reading tests by exact name: <twelve.log's Summary>
regtest (Core v31.1): <regtest.log's Summary>
doc, fmt, clippy, rustdoc, vendor-freshness, TRACE checks and their
tests, plan-edits tests, identity scripts: exit 0
```

#### The edits of step 7 (letter B)

{{BBLOCKS}}
