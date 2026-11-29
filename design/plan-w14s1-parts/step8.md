### Step 8: the toolkit manual (Build impact (10), letter T)

#### Items

- Build impact **(10)**: bg002h/mnemonic-toolkit's `mr` chapter
  (`docs/manual/src/40-cli-reference/45-mr.md`) in lockstep (§3.1 D15):
  every chapter line that quotes a text of §11.1 items 3 to 6 (the 36 line
  numbers `design/w14-tools/rootletters.py --list` prints at `1291015a`,
  each now the stage-1 text where its wording changed); every printed `mr
  child --check` and `mr child --network` naming `--letters` (T8, the root
  rehearsal line, AT28 and the successor's rehearsal line one command per
  root plate, the "has no key" tail); the four root procedures and the six
  stage-1 pages copied word for word as `mr procedure <name>` prints them;
  the later-card line; review r1 M5's item-1 texts (T3g, walk 2b in `mr
  child`'s section, the RPI copies); the `--horizon` rows of `create` and
  `upgrade` ("11 … 63"); `--root-letters <[N:]L,…>` on `create` and `mr
  lost-or-stolen`, and new rows `--grown <none>`, each value name and help
  exactly as `--help` prints them. `docs/manual/tests/cli-subcommands.list`
  is unchanged (no verb added). `ci/doc-flag-lint.test.sh`'s stub help gets
  `mr --help`'s new last line (a fixture; the test passes either way).
- Not quoted (Build impact (10) does not list them, and the chapter quoted
  none before): G31's two texts, refusals 1 to 4, the parsers' reasons, the
  `--grown` repeat and the `--horizon` above-63 refusal; the chapter's
  `--grown none` paragraph and `lost-or-stolen` step 1 name them.
- The edit blocks T1 to T{{NT}} below are the toolkit commit the plan's
  author made and checked (every page equal to `mr procedure`, every quote
  segment found in `mr`'s source, every printed remedy past clap's
  `requires` and `conflicts_with`), generated from it by the same tool as
  every other step's.

#### The run

```sh
git -C /scratch/code/shibboleth/mnemonic-toolkit fetch origin
git -C /scratch/code/shibboleth/mnemonic-toolkit rev-parse --short=8 origin/master
```

Expected: `1291015a` (any other: run `python3
$P/scripts/plan-edits.py $P/design/PLAN_build_w14-stage1.md --step T --root
. --check` first, from the new worktree below; a failure: stop and ask, the
chapter moved). Then:

```sh
git -C /scratch/code/shibboleth/mnemonic-toolkit worktree add -b build/w14-stage1-manual /scratch/code/shibboleth/mt-w14s1-manual origin/master
cd /scratch/code/shibboleth/mt-w14s1-manual
P=/scratch/code/shibboleth/mr-w14s1-build
MRB=$(cd $P && cargo metadata --locked --format-version 1 --no-deps | python3 -c 'import json, sys; print(json.load(sys.stdin)["target_directory"])')/debug/mr
CLIS=/scratch/cache/w14s1-sec-t-clis/bin
$MRB --version
test -x $CLIS/mk && test -x $CLIS/md && test -x $CLIS/ms && echo pinned-clis-present
python3 $P/scripts/plan-edits.py $P/design/PLAN_build_w14-stage1.md --step T --root .
for v in create upgrade child lost-or-stolen procedure; do diff <($MRB $v --help | grep -oE -- '^ +(-[a-zA-Z], )?--[a-z][a-z0-9-]+' | sed 's/^ *//' | grep -v -- '--help' | sort -u) <(awk -v v="$v" 'BEGIN{h="## `mr " v "`"} index($0,h)==1{f=1;next} /^## /{f=0} f' docs/manual/src/40-cli-reference/45-mr.md | grep -oE -- '--[a-z][a-z0-9-]+' | sort -u) | grep '^<'; done; echo flags-checked
python3 - $MRB docs/manual/src/40-cli-reference/45-mr.md <<'PYEOF'
import difflib, subprocess, sys
mr, man = sys.argv[1], open(sys.argv[2], encoding="utf-8").read().split("\n")
rows = subprocess.run([mr, "procedure"], capture_output=True, text=True, check=True).stdout.rstrip("\n").split("\n")
checked = differ = 0
for row in rows:
    name, title = row.split(": ", 1)
    if name == "if-a-seat-s-key-is-in-doubt":
        continue  # prose in the manual, not a copy of the page
    heads = [i for i, l in enumerate(man) if l == "### " + title or (l.startswith("#### ") and l.split(". ", 1)[-1] == title)]
    if len(heads) != 1 or man[heads[0] + 1] != "" or man[heads[0] + 2] != "```text":
        print(f"pages: {name}: {len(heads)} headings with a text block"); differ += 1; continue
    a = heads[0] + 3
    block = man[a:man.index("```", a)]
    page = subprocess.run([mr, "procedure", name], capture_output=True, text=True, check=True).stdout.rstrip("\n").split("\n")
    checked += 1
    if block != page:
        differ += 1
        print("\n".join(difflib.unified_diff(block, page, "manual " + name, "mr procedure " + name, lineterm="", n=0)))
print(f"pages: {checked} checked, {differ} differ")
PYEOF
mkdir -p $P/target/gate/manual-mr-tests
cp -R docs/manual/tests/. $P/target/gate/manual-mr-tests/
grep -E '^mr( |$)' docs/manual/tests/cli-subcommands.list > $P/target/gate/manual-mr-tests/cli-subcommands.list
bash docs/manual/tests/lint.sh SRC_DIR=$(pwd)/docs/manual/src TESTS_DIR=$P/target/gate/manual-mr-tests MNEMONIC_BIN=true MD_BIN=true MS_BIN=true MK_BIN=true MR_BIN=$MRB > $P/target/gate/manual-mr.log 2>&1; echo "manual-mr exit $?"
grep -c 'MR_BIN unset' $P/target/gate/manual-mr.log
grep -E '^\[lint\]' $P/target/gate/manual-mr.log | tail -1
DOC_GATE_TEST_TMP=$P/target/gate/doc-gate-test bash ci/doc-gate-guard.test.sh > $P/target/gate/manual-guard.log 2>&1; echo "guard-test exit $?"
cargo build --bin mnemonic > $P/target/gate/manual-mnemonic.log 2>&1; echo "mnemonic-build exit $?"
M=$(cargo metadata --format-version 1 --no-deps | python3 -c 'import json, sys; print(json.load(sys.stdin)["target_directory"])')/debug/mnemonic
(cd docs/manual && make audit MNEMONIC_BIN=$M MD_BIN=$CLIS/md MS_BIN=$CLIS/ms MK_BIN=$CLIS/mk MR_BIN=$MRB FIXTURES_DIR=$(pwd)/../../crates/mnemonic-toolkit/tests/fixtures/wallet_import > $P/target/gate/manual-audit.log 2>&1; echo "audit exit $?")
grep -E '^\[lint\]|^\[verify-examples\]|anchor-check' $P/target/gate/manual-audit.log | tail -3
MNEMONIC_BIN=$M MD_BIN=$CLIS/md MS_BIN=$CLIS/ms MK_BIN=$CLIS/mk bash ci/doc-flag-lint.test.sh > $P/target/gate/manual-flaglint.log 2>&1; echo "flag-lint-test exit $?"
tail -1 $P/target/gate/manual-flaglint.log
make -C docs/manual pdf MERMAID_FILTER=skip > $P/target/gate/manual-pdf.log 2>&1; echo "pdf exit $?"
make -C docs/manual html MERMAID_FILTER=skip > $P/target/gate/manual-html.log 2>&1; echo "html exit $?"
git status --short
```

{{TEXPECT}}

Then write `$P/target/gate/manual-msg.txt` (below, the attribution lines
last) with your file-editing tool and:

```sh
cd /scratch/code/shibboleth/mt-w14s1-manual && test -s $P/target/gate/manual-msg.txt && git add docs/manual/src/40-cli-reference/45-mr.md ci/doc-flag-lint.test.sh && git status --short && git commit -F $P/target/gate/manual-msg.txt && git push -u origin build/w14-stage1-manual && echo manual-pushed
```

Expected: both files as `M `, the commit, then `manual-pushed`.
`$P/target/gate/manual-msg.txt`:

```text
manual(mr): W-14 stage 1 in lockstep (mr spec §11.1 Build impact (10))

In lockstep with bg002h/mnemonic-refugium's W-14 stage 1 build (branch
build/w14-stage1): every printed mr child --check and mr child --network
names --letters (T8, the root rehearsal line, AT28 and the successor's
rehearsal line one command per root plate, the has-no-key tail); the
four root procedures and the six stage-1 pages word for word as mr
procedure prints them; the later-card line per root with --grown none;
T3g and walk 2b; --horizon 11 … 63 on create and upgrade;
--root-letters <[N:]L,…> and --grown <none> on create and
lost-or-stolen; the flag lint's stub help line.
```

#### The edits of step 8 (letter T)

Paths are relative to the toolkit worktree (`--root .` above).

{{TBLOCKS}}
