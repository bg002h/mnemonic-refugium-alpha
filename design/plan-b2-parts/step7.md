### Step 7: bookkeeping and the phase-close gate (letter B)

**7.1 The commits into FOLLOWUPS and TRACE.**

```sh
RED=$(git rev-parse --short=8 "$(git log -1 --format=%H --grep='^RED: mr-batch-2')")
for L in O F N U C; do eval "G_$L=\$(git rev-parse --short=8 \"\$(git log -1 --format=%H --grep='^GREEN $L: mr-batch-2')\")"; done
echo "$RED $G_O $G_F $G_N $G_U $G_C"
python3 scripts/plan-edits.py design/PLAN_build_batch-2.md --step B --subst RED=$RED --subst GO=$G_O --subst GF=$G_F --subst GN=$G_N --subst GU=$G_U --subst GC=$G_C
sed -i "s/<B2-RED>/$RED/; s/<B2-GREEN>/$G_C/" design/TRACE_mr_v0_1.md
grep -c "RED \`$RED\`, last GREEN \`$G_C\`" design/TRACE_mr_v0_1.md
grep -c '<G[OFNUC]>\|<RED>\|<B2-' design/FOLLOWUPS.md design/TRACE_mr_v0_1.md
```

Expected: six 8-digit hashes on one line (a missing commit prints an empty
field: stop and ask); `plan-edits: applied {{NB}} edit(s) of step B to 1
file(s)` (FOLLOWUPS: `mr-batch-2-build-impact`'s items, each closed by the
GREEN §2 names, (13) closing at landing; `mr-batch-2-runs-owed`'s 29
items, each closed by its row's home GREEN; `mr-pre1013-sweep-importants`'
twelve items, each closed by its Build impact item's GREEN; review r1
N-3's two lines, `mr-r262-deferred-minors` M-6 (item 2, GREEN O) and
`mr-fold-j1-plan-r1-deferred-minors` edits-r M-4 (item 11, GREEN N));
`1`; then `design/FOLLOWUPS.md:1` (the base's one: a J2 review note quotes
`<RED>`) and `design/TRACE_mr_v0_1.md:0` (no placeholder left). Then the
paragraph naming the existing test files the build re-pins, under TRACE's
"mr-batch-2 build" paragraph:

```sh
RED=$(git rev-parse --short=8 "$(git log -1 --format=%H --grep='^RED: mr-batch-2')"); test -n "$RED" && echo "RED $RED"
git diff --name-only --diff-filter=M "$RED"^ HEAD -- crates/mr-cli/tests crates/mr-codec/tests | grep -E '\.rs$' > target/gate/repins.txt
cat target/gate/repins.txt
python3 - <<'PY'
import pathlib
p = pathlib.Path("design/TRACE_mr_v0_1.md"); s = p.read_text()
files = [l.strip() for l in pathlib.Path("target/gate/repins.txt").read_text().splitlines() if l.strip()]
para = "**B2 re-pinned test files** (Build impact (14)): the existing test files the mr-batch-2 build changes, each for a batch-2 text or call its tests now pin: " + "; ".join(f"`{f}`" for f in files) + "."
at = s.index("**mr-batch-2 build**")
end = s.index("\n", at)
p.write_text(s[: end + 1] + "\n" + para + "\n" + s[end + 1 :])
print(para)
PY
```

Expected: first `RED <hash>`, the same 8-digit hash as the first field of
the block above (no such line: stop and ask); then the {{NREPINS}} files,
one per line (measured): {{REPINS}}, then the paragraph.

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
bash ci/run-decision-test.sh > target/gate/decide-rd.log 2>&1; echo "run-decision-test exit $?"
sha256sum --check --strict ci/shared-ci.sha256 > target/gate/decide-sha.log 2>&1; echo "shared-ci exit $?"
bash ci/code-docs-check.test.sh > target/gate/decide-cdt.log 2>&1; echo "code-docs-test exit $?"
bash ci/code-docs-check.sh > target/gate/decide-cd.log 2>&1; echo "code-docs exit $?"
bash scripts/pr-merge-check.test.sh > target/gate/decide-pm.log 2>&1; echo "merge-check-test exit $?"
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
rows = re.findall(r"\| B2 \| (p13s_[a-z0-9_]+) \|", t)
three = ["fh_1_help_prints_the_procedure_word_for_word", "fi_help_prints_the_thirteen_procedures_word_for_word", "fj1_proc_page_cosigner"]
f = lambda rs: "test(/(^|::)(" + "|".join(rs) + ")$/)"
print(len(rows), len(set(rows)), len(three))
print(f(rows))
print(f(three))
PY
head -1 target/gate/filters.txt
cargo nextest run --locked --workspace -E "$(sed -n 2p target/gate/filters.txt)" > target/gate/rows.log 2>&1; echo "rows exit $?"
cargo nextest run --locked --workspace -E "$(sed -n 3p target/gate/filters.txt)" > target/gate/three.log 2>&1; echo "three exit $?"
bash scripts/regtest-spend/run.sh /nix/store/h014588m81wq2q1pw5s81b8hv610ziy3-bitcoind-31.1/bin > target/gate/regtest.log 2>&1; echo "regtest exit $?"
grep -hE '^ +Summary' target/gate/nextest.log target/gate/rows.log target/gate/three.log target/gate/regtest.log | sed -E 's/^ +Summary \[ *[0-9.]+s\] //'
grep -E '^test result' target/gate/doc.log | sed -E 's/; finished in .*//' | sort | uniq -c
bash scripts/api-stub-check.sh > target/gate/api-stub.log 2>&1; echo "api-stub exit $?"
grep -c 'could not compile `mr-codec`' target/gate/api-stub.log
grep -oE '^error\[E[0-9]+\]' target/gate/api-stub.log | sort | uniq -c
tail -1 target/gate/vendor.log; tail -1 target/gate/trace.log; tail -1 target/gate/runs.log; cat target/gate/identity.log target/gate/identity-i.log
tail -1 target/gate/trace-tests.log; tail -1 target/gate/runs-tests.log; tail -1 target/gate/plan-edits-tests.log
tail -1 target/gate/decide-rd.log; tail -1 target/gate/decide-cdt.log; tail -1 target/gate/decide-cd.log; tail -1 target/gate/decide-pm.log
grep -c '"test not found: p13s_' scripts/trace-runs-allowlist.txt
git diff c2a004aa -- scripts/trace-runs-allowlist.txt | grep '^+\[' | sed 's/, "runs nothing printed"\]//'
```

| Run | Expected |
|---|---|
| the exit lines | `nextest exit 0`, `doc exit 0`, `fmt exit 0`, `clippy exit 0`, `rustdoc exit 0`, `vendor exit 0`, `run-decision-test exit 0`, `shared-ci exit 0`, `code-docs-test exit 0`, `code-docs exit 0`, `merge-check-test exit 0` (CI's `decide` job, its five checks as `.github/workflows/ci.yml` runs them), `trace-tests exit 0`, `trace exit 0`, `runs-tests exit 0`, `runs exit 0`, `plan-edits-tests exit 0`, `identity exit 0`, `identity-i exit 0`; `rows exit 0`, `three exit 0`, `regtest exit 0` |
| the filters | `head -1` prints `{{NROWS}} {{NROWS}} 3` (TRACE's B2 rows, distinct; the 3 of §1) |
| the Summary lines | {{GATESUMMARIES}} |
| doc tests | {{DOCTESTS}} |
| the API stub (D7) | {{APISTUB}} |
| the rest | {{GATEREST}} |
| the `decide` job's checks | {{DECIDE}} |
| `mr-batch-2-runs-owed`'s closing check | `0`; then {{NPLINES}} |

The regtest step needs Core v26 or later; `/usr/local/bin/bitcoind` on
13764k is Core 25 (papercut 2026-10-07): use the nix path above; if it is
gone, do not claim the step, say so in the PR, and stop and ask. The
last two lines are FOLLOWUPS `mr-batch-2-runs-owed`'s closing check (§3.1
D3): `0`, then the (P) rows of §4.4, one per line. Any other count or
exit: stop and ask.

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
mr-batch-2: bookkeeping and the phase-close gate

Plan design/PLAN_build_batch-2.md, step 7: edits B1-B{{NB}} (FOLLOWUPS
closures), TRACE's mr-batch-2 build paragraph and re-pinned files.

nextest: <its Summary line>
B2 rows by exact name: <rows.log's Summary> (TRACE holds {{NROWS}})
the 3 spec-reading tests by exact name: <three.log's Summary>
regtest (Core v31.1): <regtest.log's Summary>
doc, fmt, clippy, rustdoc, vendor-freshness, TRACE checks and their
tests, plan-edits tests, identity scripts, the CI decide job's checks:
exit 0
```

#### The edits of step 7 (letter B)

{{BBLOCKS}}
