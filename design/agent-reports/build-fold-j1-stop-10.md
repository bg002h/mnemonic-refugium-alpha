# Build fold J slice J1: stop 10 (step P, `fj1_first_card_outputs_gain_only_j1_lines` fails on two seat-check values)

Written by the implementer. Head before this file: `cfb547b8` (WIP GREEN P).
Steps closed: W, C, A, S, H, V, X, K (`61c12d5c`, after the STOP 9 rulings in
`2ad59cd7` and `2228f13f`). Step K's gate: build, fmt, clippy, rustdoc and
`--doc` exit 0; `3931 tests run: 3921 passed, 10 failed, 34 skipped`
(`target/gate/K.log`); `step-ok`; `repin-check: OK`.

Stop rule: plan P.6, "A failure whose diff holds any other change: STOP and
ask", and the step-P text, "a failure that this step's text does not explain:
stop and ask".

## What was measured

Step P applied (`plan-edits.py --step P`: 15 edits, `--check` first, all OK),
`fold_j_pages.in` generated (`pages exit 0`, `root_procedures.in unchanged`),
P.6 re-pin run (`target/gate/P-repin.log`: 38 and 13 tests pass;
`repin-check: OK`, 12 snapshot files, each `AT1/AT2 +1, AT53 +1, AT54 +1,
slot +1`). Step gate (`target/gate/P-step.txt`): build, fmt, clippy, rustdoc
exit 0; `3931 tests run: 3930 passed, 1 failed, 34 skipped`; the one failure
is `fj1_guard::fj1_first_card_outputs_gain_only_j1_lines`; no other test
fails (the P.6 list of pre-existing tests all pass after the re-pin).

The row panics at `fj1_guard.rs:545`: "j3/member: stderr differs from the base
by more than J1's lines". A temporary probe (reverted, not committed) made
the loop collect instead of panic: exactly two runs differ, `j3/member` and
`j4/member`, stderr only. The differing lines are the "seat @i: xpub text
...; seat check sc:XXXX-..." notes (four lines on j3, two on j4). The xpub text
and the first half of each seat check are equal to the base; only the second
half (the wallet half) differs, e.g. j3 seat @0:

    base: sc:a3c0-184e-d864-0ab7-55b0-6360-fd1d-7de7
    head: sc:a3c0-184e-d864-0ab7-10a2-8e3a-c243-2d9b

j4 seat @0: base `...-0f8d-d0d6-2795-3a33`, head `...-9c10-b3ab-f0aa-2766`
(first four groups of each equal). Every other run of the 77 matches the base
after J1's lines are removed.

## Cause (read from the code and the STOP 6 files, not bisected)

STOP 6 Q1 (Critical, ruled by Brian 2026-10-15; commit `f0095c89`): on a
non-identity shape, `mr member --as policy` computed each seat check over the
shape's keys at the shape's local index, where the spec defines it over every
seat's key ("a seat check covers every seat's key";
`build-fold-j1-stop-6-recommend.md` Q1, "a second wrong value"). The ruling
takes the seat checks from the card's own seat checks
(`Bip388Policy::into_card_seats`). j3 (7 seats) and j4 members print four and
two seats, so they are non-identity shapes, and their wallet halves now cover
all of the card's seat keys. This is a change in a master value that the
ruling made on purpose, but the guard row (plan P.7, "the gain-only rule")
allows only J1's lines to differ from the base, and the base files
(`fj1_base/runs.json`, captured at RED) hold master's value. Neither the plan
nor the STOP 6 rulings mention the guard.

## Options (no choice made)

1. The guard row exempts these lines: in `fj1_guard.rs` the comparison masks
   the wallet half of `seat @<i>: xpub text ...; seat check sc:...` notes in
   the `member` runs (a test change; the plan's row text for the guard says
   only J1's lines may differ, so the plan and TRACE row would need the
   exemption written).
2. The base for these two runs is re-captured at the pre-Q1 commit's
   successor, i.e. `runs.json` is edited for `j3/member` and `j4/member`
   (the plan says never to re-capture after RED).
3. The Q1 behaviour is reverted for these two cards (contradicts the STOP 6
   ruling).

## State

Step P's code, `fold_j_pages.in` and the re-pinned snapshots are committed as
`cfb547b8` (WIP GREEN P). Not done: the GREEN P commit, steps 11, 12, 13 (no
PRs opened).
