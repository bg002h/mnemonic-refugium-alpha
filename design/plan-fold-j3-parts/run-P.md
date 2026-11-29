#### Step 10's run

The edits and the step's generator:

```sh
python3 scripts/plan-edits.py design/PLAN_build_fold-j3.md --step P
python3 scripts/fold-i-clean-procedures.py --fold-j design/SPEC_refugium_mr1.md crates/mr-codec/src/fold_j_pages.in > target/gate/P-pages.txt; echo "fold-j exit $?"
sha256sum crates/mr-codec/src/fold_j_pages.in target/gate/P-pages.txt
wc -l crates/mr-codec/src/fold_j_pages.in target/gate/P-pages.txt
```

Expected: `plan-edits: applied 17 edit(s) of step P to 5 file(s)`, then exactly these lines (measured):

```text
fold-j exit 0
b39cc9e3ca69ec95ded1e97d35f0e17a7d3f0d2064ae8ded4de0919290bea902  crates/mr-codec/src/fold_j_pages.in
05dd9865cb754ac904daf168e6f891bc283ea21817df143187ae91effb06c941  target/gate/P-pages.txt
  416 crates/mr-codec/src/fold_j_pages.in
  451 target/gate/P-pages.txt
  867 total
```

Then the gate and the step checker:

```sh
S=P; L=P
cargo build --locked --all-targets > target/gate/$L-build.log 2>&1; echo "build exit $?"
cargo fmt --check > target/gate/$L-fmt.log 2>&1; echo "fmt exit $?"
cargo clippy --locked --all-targets -- -D warnings > target/gate/$L-clippy.log 2>&1; echo "clippy exit $?"
RUSTDOCFLAGS="-D warnings" cargo doc --locked --workspace --no-deps --document-private-items --all-features > target/gate/$L-rustdoc.log 2>&1; echo "rustdoc exit $?"
cargo test --locked --doc > target/gate/$L-doctest.log 2>&1; echo "doctest exit $?"
cargo nextest run --locked --no-fail-fast > target/gate/$L.log 2>&1; echo "nextest exit $?"
grep -E '^ +Summary' target/gate/$L.log
python3 scripts/trace-quote-check.py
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
grep -cE '^ +PASS \[.*(fh_1_help_prints_the_procedure_word_for_word|fi_help_prints_the_thirteen_procedures_word_for_word)$' target/gate/P.log
python3 scripts/fold-i-identity.py --check; echo "fold-i identity exit $?"
python3 scripts/fold-j1-identity.py --check; echo "fold-j1 identity exit $?"
```

Expected: `build exit 0`, `fmt exit 0`, `clippy exit 0`, `rustdoc exit 0`, `doctest exit 0`, `nextest exit 0`, then `Summary […] 4202 tests run: 4202 passed, 34 skipped` (the time in brackets varies), then `4140 rows with a Quote column: 3519 quote spec text, 621 cite none; 187 rows with a quote the spec does not hold (189 pieces: 0 new, 189 allowlisted); 0 stale allowlist entries; 0 unparsed`, then the checker's

```text
rows homed at or before P that fail: none
other failing tests: none
later rows failing: 0
rows that did not run: none
step-ok
```

and then, from the step's last commands:

```text
2
fold-i identity exit 0
fold-j1 identity exit 0
```

(all measured by the plan's replay, §7). Any other line: stop and ask (§6). Then write `target/gate/P-msg.txt` with your file-editing tool:

```text
GREEN P: fold J slice J3, the pages, the root procedures and the help tests

Plan design/PLAN_build_fold-j3.md step 10.
<Summary line of target/gate/P.log>
checker: step-ok
```

(your session's attribution lines last), and commit:

```sh
git add -A crates scripts design
git status --short | grep -vE '^(A|M|D)  (crates|scripts|design)/'; echo "unexpected: $?"
git commit -F target/gate/P-msg.txt
```

Expected: `unexpected: 1` (every change is under `crates/`, `scripts/` or `design/`), then the commit.
