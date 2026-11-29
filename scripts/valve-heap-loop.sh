#!/usr/bin/env bash
# scripts/valve-heap-loop.sh BIN [PER_LOOP] -- the FIX sec-mr-valve-zero-free build-time loop:
# the prefill TUI signal row of scripts/sitting-heap-residue.py, 4 parallel loops of PER_LOOP
# (default 25) runs, each its own --work dir. Prints one count line
#   runs <n>: FOUND <a> CLEAN <b> NO_DUMP <c>
# A run that prints no verdict line is counted nowhere (exit 1).
# Exit 0 only when FOUND and NO_DUMP are 0. Needs gdb (about 18 s a run). Env: WORK (default
# /scratch/cache/valve-heap-loop). Does NOT cover the typed or line rows (run the script by hand).
set -euo pipefail
BIN="${1:?usage: valve-heap-loop.sh BIN [PER_LOOP]}"
K="${2:-25}"
WORK="${WORK:-/scratch/cache/valve-heap-loop}"
case "$WORK" in /tmp/*) echo "WORK must not be under /tmp" >&2; exit 2;; esac
HERE="$(cd "$(dirname "$0")" && pwd)"
mkdir -p "$WORK"
for j in 1 2 3 4; do
  (
    for _ in $(seq "$K"); do
      python3 "$HERE/sitting-heap-residue.py" --bin "$BIN" --scenario prefill --mode tui --exit signal \
        --work "$WORK/w$j" || true
    done
  ) > "$WORK/out$j.txt" 2>&1 &
done
wait
cat "$WORK"/out?.txt > "$WORK/all.txt"
f=$(grep -c ': FOUND' "$WORK/all.txt" || true)
c=$(grep -c ': CLEAN' "$WORK/all.txt" || true)
n=$(grep -c ': NO DUMP' "$WORK/all.txt" || true)
echo "runs $((4 * K)): FOUND $f CLEAN $c NO_DUMP $n"
[ "$f" -eq 0 ] && [ "$n" -eq 0 ] && [ "$c" -eq $((4 * K)) ]
