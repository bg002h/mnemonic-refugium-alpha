#!/usr/bin/env bash
# Spec SPEC_mr_codec_api.md, Appendix P: per-test coverage of mr-cli's source
# at the current checkout. Builds mr-cli's tests with `-C instrument-coverage`
# into target/api-cov, puts wrapper.py in place of the `mr` binary (cargo sees
# the unit as fresh: the artefact keeps its mtime), runs every non-ignored
# cli_tests test, runs each `mr` unit test on its own, then collect.py writes
# design/mr-codec-api/coverage.tsv and coverage-tests.tsv.
# Needs llvm-profdata and llvm-cov of the same LLVM as rustc (rustc -vV).
# What it does NOT cover: the #[ignore]d regtest rows (they need bitcoind),
# and a test that runs `mr` through a shell that is not a child of the test
# process.
set -euo pipefail
root=$(git rev-parse --show-toplevel)
cd "$root"
export CARGO_TARGET_DIR="$root/target/api-cov"
export RUSTFLAGS="-C instrument-coverage"
work="$root/target/api-cov-work"
rm -f -- "$work"/runs/*.json 2>/dev/null || true
mkdir -p "$work/runs" "$work/prof" "$work/unit" "$work/stray"
export LLVM_PROFILE_FILE="$work/stray/%p-%m.profraw"
cargo nextest run --locked -p mr-cli --no-run
bin="$CARGO_TARGET_DIR/debug/mr"
art=$(find "$CARGO_TARGET_DIR/debug/deps" -maxdepth 1 -samefile "$bin" | head -1)
[ -n "$art" ] || { echo "no deps artefact for $bin" >&2; exit 1; }
if ! head -c 2 "$bin" | grep -q '#!'; then cp -p "$bin" "$work/mr.real"; fi
touch -r "$art" "$work/stamp"
sed "s|@WORK@|$work|" scripts/api-coverage/wrapper.py > "$work/wrapper.py"
chmod +x "$work/wrapper.py"
rm -f -- "$art" "$bin"
cp "$work/wrapper.py" "$art"; touch -r "$work/stamp" "$art"; cp -p "$art" "$bin"
cargo nextest run --locked -p mr-cli -E 'binary(cli_tests)' --no-fail-fast > "$work/nextest.log" 2>&1 || true
grep -E '^ +Summary' "$work/nextest.log" || true
grep -E '^ +FAIL ' "$work/nextest.log" | sort -u || true
# The `mr` unit tests, one process each, so each profile names its test.
unit_bin=$(cargo nextest list --locked -p mr-cli --message-format json 2>/dev/null \
  | python3 -c 'import json,sys; d=json.load(sys.stdin); print(d["rust-suites"]["mr-cli::bin/mr"]["binary-path"])')
"$unit_bin" --list --format terse 2>/dev/null | sed -n 's/: test$//p' > "$work/unit-tests.txt"
while read -r t; do
  d="$work/unit/$(printf '%s' "$t" | sha1sum | cut -c1-16)"
  mkdir -p "$d"; printf '%s\n' "$t" > "$d/name"
  (cd crates/mr-cli && LLVM_PROFILE_FILE="$d/%p-%m.profraw" "$unit_bin" --exact "$t" >/dev/null 2>&1) || echo "unit test failed: $t" >&2
done < "$work/unit-tests.txt"
printf '%s\n' "$unit_bin" > "$work/unit-bin"
python3 scripts/api-coverage/collect.py "$work"
