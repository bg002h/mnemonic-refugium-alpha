#!/usr/bin/env bash
# scripts/seeds-from-file-fix-gate.sh -- gate for design/FIX_sec_seeds_from_file.md
# (security-sweep unit seeds-from-file: mr's `--seeds -` read from a file;
# then refugium-wallet's Minted `--seeds` legend).
#
# Usage:
#   seeds-from-file-fix-gate.sh mr <mnemonic-refugium tree>
#   seeds-from-file-fix-gate.sh rw <refugium-wallet tree>
#
# mr: runs the pin row fix_seeds_stdin_from_file by exact name and requires
#     "1 test run: 1 passed"; requires its TRACE row (Gate GREEN) exactly once;
#     runs scripts/trace-quote-check.py.
# rw: requires the old Minted `--seeds` legend text nowhere under crates/ and
#     the new one exactly once in crates/refugium-view/src/mr_panel.rs; the
#     spec (whitespace folded) holds the new sentence, not the old, and the
#     D24-E39 note; runs the four rw rows by exact name (nix develop) and
#     requires "4 tests run: 4 passed".
# Either stage exits non-zero on any miss. On the unmodified bases
# (mr 9956e5923, rw 3400a779) both stages fail: that is the gate's RED.
#
# Does NOT cover: the repos' full CI (the builder runs every CI job of both
# repos); the toolkit manual (no mr text or flag changes); WORDING_REVIEW
# filing; FOLLOWUPS and secret-criticals bookkeeping after the merges.
#
# env: TARGET_DIR (default /scratch/cache/seeds-from-file-gate-<stage>-target),
#      LOG_DIR (default /scratch/cache/seeds-from-file-gate-logs).

set -u -o pipefail

stage=${1:-}
tree=${2:-}
if [[ -z "$stage" || -z "$tree" || ! -d "$tree" ]]; then
    echo "usage: $0 mr|rw <tree>" >&2
    exit 2
fi
LOG_DIR=${LOG_DIR:-/scratch/cache/seeds-from-file-gate-logs}
TARGET_DIR=${TARGET_DIR:-/scratch/cache/seeds-from-file-gate-$stage-target}
mkdir -p "$LOG_DIR" "$TARGET_DIR"
export PATH="$HOME/.cargo/bin:$PATH"
fail=0
miss() { echo "FAIL: $*"; fail=1; }

OLD_LEGEND='`--seeds` (in the kit notes): a check each holder runs with `mr` and their own seed on their own offline computer. Refugium Wallet does not run it and cannot (D13). It must pass before the first deposit.'
NEW_LEGEND='`--seeds` (in the kit notes): a check each holder runs with `mr` on their own offline computer, typing their own seed at its seeds prompt (`--seeds -`), never on the command line. Refugium Wallet does not run it and cannot (D13). It must pass before the first deposit.'
OLD_SPEC='"`--seeds` (in the kit notes): a check each holder runs with `mr` and their own seed on their own offline computer. Refugium does not run it and cannot (D13). It must pass before the first deposit."'
NEW_SPEC="\"$NEW_LEGEND\""

case "$stage" in
mr)
    log="$LOG_DIR/mr-nextest.log"
    (cd "$tree" && CARGO_TARGET_DIR="$TARGET_DIR" cargo nextest run --locked -p mr-cli \
        --test cli_tests --build-jobs 4 -j 4 --no-fail-fast \
        -E 'test(/(^|::)fix_seeds_stdin_from_file$/)') >"$log" 2>&1
    grep -q "1 test run: 1 passed" "$log" || miss "mr row fix_seeds_stdin_from_file: not exactly 1 passed (see $log)"
    n=$(grep -c '| fix_seeds_stdin_from_file | GREEN |$' "$tree/design/TRACE_mr_v0_1.md")
    [[ "$n" == 1 ]] || miss "TRACE row fix_seeds_stdin_from_file with Gate GREEN: $n, want 1"
    (cd "$tree" && python3 scripts/trace-quote-check.py) >"$LOG_DIR/mr-trace-quote.log" 2>&1 \
        || miss "trace-quote-check (see $LOG_DIR/mr-trace-quote.log)"
    ;;
rw)
    if git -C "$tree" grep -q -F -- "$OLD_LEGEND" -- crates; then
        miss "old Minted --seeds legend still under crates/"
    fi
    n=$(git -C "$tree" grep -c -F -- "$NEW_LEGEND" -- crates/refugium-view/src/mr_panel.rs | cut -d: -f2)
    [[ "${n:-0}" == 1 ]] || miss "new Minted --seeds legend in mr_panel.rs: ${n:-0}, want 1"
    spec=$(tr '\n' ' ' <"$tree/design/SPEC_ui_refugium_wallet.md" | tr -s ' ')
    [[ "$spec" == *"$NEW_SPEC"* ]] || miss "spec lacks the new Minted sentence"
    [[ "$spec" == *"$OLD_SPEC"* ]] && miss "spec still holds the old Minted sentence"
    [[ "$spec" == *"erratum D24-E39"* ]] || miss "spec lacks the D24-E39 note"
    log="$LOG_DIR/rw-nextest.log"
    (cd "$tree" && env -u DISPLAY -u WAYLAND_DISPLAY PATH="/scratch/cache/fakebin:$PATH" \
        CARGO_TARGET_DIR="$TARGET_DIR" nix develop .# -c cargo nextest run --locked \
        -p refugium-view --build-jobs 4 -j 4 --no-fail-fast \
        -E 'test(=legend_minted_seeds_variant) | test(=legend_minted_lines) | test(=create_step4_minted_seeds_legend) | test(=create_step4_minted_seeds_on_prompt)') \
        >"$log" 2>&1
    grep -q "4 tests run: 4 passed" "$log" || miss "rw rows: not exactly 4 passed (see $log)"
    ;;
*)
    echo "usage: $0 mr|rw <tree>" >&2
    exit 2
    ;;
esac

if [[ $fail == 0 ]]; then
    echo "seeds-from-file gate ($stage): PASS"
else
    echo "seeds-from-file gate ($stage): FAIL"
fi
exit $fail
