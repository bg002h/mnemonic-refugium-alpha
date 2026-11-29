#!/usr/bin/env bash
# design/SPEC_mr_codec_api.md section 7: the golden-corpus run. Usage:
#   bash scripts/golden/run.sh <baseline mr binary> [<nextest filter> [<minimum compared>]]
# Builds this checkout's tests, installs diff-wrapper.py in place of the `mr`
# binary they run (the artefact keeps its mtime, so cargo sees it fresh),
# runs the whole workspace suite once, puts the real binary back, and prints
# the counts. Exits 1 when any compared run differs, a test fails, or it
# compared fewer runs than <minimum compared> (with no minimum given: when it
# compared none). The target directory is cargo's (`cargo metadata`), so a
# CARGO_TARGET_DIR set elsewhere is the one wrapped.
# What it does NOT cover: the #[ignore]d regtest rows (scripts/regtest-spend),
# the runs it logs as not compared (a terminal, or a pipe heir file), and any
# `mr` run not started by a nextest test of this workspace.
set -euo pipefail
baseline=$(realpath "$1")
filter=${2:-all()}
minimum=${3:-1}
root=$(git rev-parse --show-toplevel)
cd "$root"
tgt=$(cargo metadata --format-version 1 --no-deps | python3 -c 'import json,sys; print(json.load(sys.stdin)["target_directory"])')
work="$tgt/golden"
mkdir -p "$work/log"
find "$work/log" -name '*.json' -delete
cargo nextest run --locked --workspace --no-run
bin="$tgt/debug/mr"
art=$(find "$tgt/debug/deps" -maxdepth 1 -samefile "$bin" | head -1)
[ -n "$art" ] || { echo "no deps artefact for $bin" >&2; exit 1; }
cp -p "$art" "$work/mr.candidate"
# The tests about how much of stdin `mr` reads (the wrapper reads it all).
cat > "$work/conf.json" <<JSON
{"baseline": "$baseline", "candidate": "$work/mr.candidate",
 "not_compared_tests": ["pr51_build::pr54_sitting_passphrase_with_no_reads_nothing_from_stdin",
                        "pr51_build::pr54_sitting_empty_passphrase_value_is_no_passphrase"]}
JSON
sed "s|@WORK@|$work|" scripts/golden/diff-wrapper.py > "$work/wrapper.py"
put() { rm -f -- "$art" "$bin"; cp "$1" "$art"; touch -r "$work/mr.candidate" "$art"; cp -p "$art" "$bin"; }
put "$work/wrapper.py"; chmod +x "$art" "$bin"
trap 'put "$work/mr.candidate"' EXIT
status=0
cargo nextest run --locked --workspace --no-fail-fast -E "$filter" > "$work/nextest.log" 2>&1 || status=1
grep -E '^ +Summary' "$work/nextest.log" || true
grep -E '^ +FAIL ' "$work/nextest.log" | sort -u || true
python3 - "$work" "$minimum" <<'PY' || status=1
import glob, json, sys, hashlib
work, minimum = sys.argv[1], int(sys.argv[2])
recs = [json.load(open(p)) for p in glob.glob(f"{work}/log/*.json")]
comp = [r for r in recs if r["kind"] == "compared"]
diff = [r for r in comp if not r["same"]]
skip = [r for r in recs if r["kind"] != "compared"]
print(f"mr runs: {len(recs)}; compared: {len(comp)}; differ: {len(diff)}; not compared: {len(skip)}")
for r in skip:
    print(f"  not compared ({r['why']}): {r['test']}")
for r in diff[:20]:
    print(f"  DIFFERS: {r['test']}: mr {' '.join(r['argv'])[:200]}")
lines = sorted(f"{r['test']}\t{r['digest']}" for r in comp)
print("corpus digest:", hashlib.sha256("\n".join(lines).encode()).hexdigest())
if len(comp) < minimum:
    print(f"golden: compared {len(comp)}, fewer than the minimum {minimum}")
    sys.exit(1)
sys.exit(1 if diff else 0)
PY
exit $status
