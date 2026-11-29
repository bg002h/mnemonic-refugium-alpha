## 5. Steps

Every command runs in the build worktree unless it says otherwise, in a
POSIX shell (bash or zsh; not fish, where `$?` is `$status`) with the
toolchain `PATH` of §1, `export MR_REQUIRE_TOOLS=1` and `export
MR_REQUIRE_SHELLS=fish,zsh`. Run each `sh` block whole, as one call of
a fresh shell (your tool keeps no variable and no working directory
between calls), after these three lines: `cd
/scratch/code/shibboleth/mr-b2-build` (not for step 0's first block,
which makes that worktree) and step 0's two `export` lines. No block
reads a variable that another block set: each block sets every variable
it reads. The replay (§7) runs every block so, each in a fresh shell
under `set -u`, and fails on a block that reads a variable it did not
set. Capture each gate run once to a file under `target/gate/` and grep
that file; never run a suite twice for its counts. "Stop and ask" is §6.
Commit messages end with the attribution lines of your session's system
reminder.

**Every GREEN step's run** (steps 2 to 6) is the same commands after its
own edits, with that step's letter as `S` (O, F, N, U or C): its edits
and any extra command the step gives, then

```text
cargo build --locked --all-targets > target/gate/$S-build.log 2>&1; echo "build exit $?"
cargo fmt --check > target/gate/$S-fmt.log 2>&1; echo "fmt exit $?"
cargo clippy --locked --all-targets -- -D warnings > target/gate/$S-clippy.log 2>&1; echo "clippy exit $?"
RUSTDOCFLAGS="-D warnings" cargo doc --locked --workspace --no-deps --document-private-items --all-features > target/gate/$S-rustdoc.log 2>&1; echo "rustdoc exit $?"
cargo test --locked --doc > target/gate/$S-doctest.log 2>&1; echo "doctest exit $?"
cargo nextest run --locked --no-fail-fast > target/gate/$S.log 2>&1; echo "nextest exit $?"
grep -E '^ +Summary' target/gate/$S.log
python3 scripts/trace-quote-check.py | tail -1
python3 scripts/trace-runs-check.py | tail -1
python3 design/b2-tools/b2steps.py $S target/gate/$S.log
```

(each step's block spells them out with its letter). The checker
`design/b2-tools/b2steps.py` (written by step 1) reads §4.3's table and
prints: the rows homed at or before the step that fail (must be none),
the failing tests the table does not hold (must be none), how many later
rows fail, the table's rows that did not run (must be none), then
`step-ok`, or `step-FAIL` (stop and ask). Expected, every step: `build
exit 0`, `fmt exit 0`, `clippy exit 0`, `rustdoc exit 0`, `doctest exit
0`; `nextest exit 100` (exit 0 at step 6, when no row fails); the Summary
line the step gives; the two TRACE checks' lines the step gives (each
ends `0 unparsed` with `0 new` and `0 stale`); the checker's lines the
step gives, ending `step-ok`. Then commit, as the step says.

### Step 0: worktree, base, re-check before build

```sh
cd /scratch/code/shibboleth/mnemonic-refugium && git fetch origin
git worktree add -b build/batch-2 ../mr-b2-build origin/plan/batch-2
cd ../mr-b2-build
export PATH=$HOME/.rustup/toolchains/1.85.0-x86_64-unknown-linux-gnu/bin:$HOME/.cargo/bin:$PATH
export MR_REQUIRE_TOOLS=1 MR_REQUIRE_SHELLS=fish,zsh
cargo clippy --version
mkdir -p target/gate
test -f design/PLAN_build_batch-2.md && test -f scripts/plan-edits.py && echo inputs-present
grep -c 'B2-PLAN-OPEN Q[0-9]* ANSWERED' design/PLAN_build_batch-2.md
git merge-base --is-ancestor c2a004aa HEAD && echo base-ok
/scratch/cache/ci-tools/bin/mk --version
```

Expected: `clippy 0.1.85 (4d91de4e48 2025-02-17)`; `inputs-present`;
`{{NOPEN}}` (each answered question's marker line, §3.2; fewer: stop and
ask); `base-ok`; `mk 0.13.0`.

Then the §2 check (its `14 True`) and the re-check of the main
citations (each `grep -cF` prints `1`):

```sh
python3 - <<'PY2'
import re
plan = open("design/PLAN_build_batch-2.md").read()
table = plan[plan.index("| Item | What |"):]
table = table[: table.index("\n\n")]
items = re.findall(r"^\| \*\*\((\d+)\)\*\* \|", table, re.M)
print(len(items), sorted(set(map(int, items))) == list(range(1, 14 + 1)))
PY2
{{RECHECK}}
python3 scripts/plan-edits.py design/PLAN_build_batch-2.md --step D --check | tail -1
python3 scripts/plan-edits.py design/PLAN_build_batch-2.md --step E --check | tail -1
```

Expected: `14 True`; then {{NRECHECK}} lines of `1`; then `plan-edits:
all {{ND}} edit(s) of step D apply (--check: nothing written)` and
`plan-edits: all {{NE}} edit(s) of step E apply (--check: nothing
written)` (every other step's edits are checked when applied: each step
stops on a failure). Then the baseline, **before** step 1 touches any
file:

```sh
cargo nextest run --locked --no-fail-fast > target/gate/base.log 2>&1; echo "base exit $?"
grep -E '^ +Summary' target/gate/base.log
grep -E '^ +FAIL \[' target/gate/base.log | sed -E 's/.*\) //' | sort -u
python3 scripts/trace-quote-check.py | tail -1
python3 scripts/trace-runs-check.py | tail -1
```

Expected: `base exit 100`; `{{BASESUMMARY}}`; exactly the 3 tests of §1,
one per line (with their crate and binary prefix `mr-cli::cli_tests `);
the two checks' lines `{{BASEQUOTE}}` and `{{BASERUNS}}`. Any other
output: stop and ask.
