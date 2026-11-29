for v in create upgrade verify address procedure; do diff <($MRB $v --help | grep -oE -- '^ +(-[a-zA-Z], )?--[a-z][a-z0-9-]+' | sed 's/^ *//' | grep -v -- '--help' | sort -u) <(awk -v v="$v" 'BEGIN{h="## `mr " v "`"} index($0,h)==1{f=1;next} /^## /{f=0} f' docs/manual/src/40-cli-reference/45-mr.md | grep -oE -- '--[a-z][a-z0-9-]+' | sort -u) | grep '^<'; done; echo flags-checked
python3 - $MRB docs/manual/src/40-cli-reference/45-mr.md <<'PYEOF'
import difflib, subprocess, sys
mr, man = sys.argv[1], open(sys.argv[2], encoding="utf-8").read().split("\n")
rows = subprocess.run([mr, "procedure"], capture_output=True, text=True, check=True).stdout.rstrip("\n").split("\n")
checked = differ = 0
for row in rows:
    name, title = row.split(": ", 1)
    heads = [i for i, l in enumerate(man) if l == "### " + title or (l.startswith("#### ") and l.split(". ", 1)[-1] == title)]
    # The seat-key page's section opens with prose: its copy is the first text block after the heading.
    first = name == "if-a-seat-s-key-is-in-doubt"
    if len(heads) != 1 or not first and (man[heads[0] + 1] != "" or man[heads[0] + 2] != "```text"):
        print(f"pages: {name}: {len(heads)} headings with a text block"); differ += 1; continue
    a = man.index("```text", heads[0]) + 1 if first else heads[0] + 3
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
