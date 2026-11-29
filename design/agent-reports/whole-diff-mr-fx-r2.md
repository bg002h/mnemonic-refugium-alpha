r2: 0C/0I/2M/2N

# Whole-diff review r2: export per-shape epoch ranges (FX), mr #96 + toolkit #108

Reviewer: Opus, 2026-10-16. Diff `0f6ee01e..0ee526ee` (mr) and toolkit
`origin/docs/mr-export-epoch-scan` (`d477a07d`, unchanged since r1). Whole diff
reviewed, not only the r1 fold (`8166193b`, Sonnet 5.5 high: one test, one TRACE
row, counts).

**Verdict.** 0 Critical, 0 Important. Every card kind I minted gives the right
per-shape range in every form I ran: default tip scan, `--horizon 30`,
`--exhaustive`, eight `--epochs` ranges and no tip. Every printed remedy runs as
printed. Every member `address` hands out is inside export's default scan. The
manual's three quoted lines match the binary byte for byte. The r1 fold row fails
under the mutations it targets, and my extra mutations die too, except one test gap
(M-2).

## Method

- I added a probe test (`zz_r2_probe.rs`, kept in my scratchpad only, removed from the
  tree, `all.rs` restored) to mint 10 signet cards with FX1's children B and D:
  `one_none` [no axis], `one_1y` [Δ52560], `mixed` [none, Δ1y], `swapped` [Δ1y, none],
  `two` [Δ1y, Δ6m], `two_rev` [Δ6m, Δ1y], `three` [none, Δ6m, Δ1y], `none2`
  [none, none], `time_mixed` [none, Δt 15,768,000 s], `blk_time` [Δ1y, Δt].
  The two time cards were minted with `--accept-set-end`.
- I copied the head binary to my scratchpad and ran 13 export forms on each card
  (`--no-child-discovery`, tip 1,000,000 / 1,900,000,000). That is 130 runs, each
  captured to a file once.
- Mutations: each one edited `crates/mr-cli/src/export.rs` in the worktree, ran
  `cargo nextest run --locked -p mr-cli --no-fail-fast` once (2767 tests), and then
  restored the file from a copy. At exit `git status` is clean, `cmp` against the
  original passes, and `target/debug/mr` is rebuilt unmutated (`mr 0.1.0-dev (0ee526ee)`).

## Case table (per-shape lines; "0" = `epoch 0 only`, "n/s" = `not scanned`)

Last valid epochs: Δ1y 9488, Δ6m 18977, Δt 12, no axis 0. Card line = `epochs lo … hi (…)`.

| Card | default | `--exhaustive` | `--epochs 3..3` | `9486..9492` | `18977..18977` | no tip |
|---|---|---|---|---|---|---|
| one_none | 0…0 (no axis), no shape lines | 0…0 | refused "use --epochs 0..0" | refused | refused | exit 0 |
| one_1y | 0…7, no shape lines | 0…9488 | 3…3 | 9486…9488 clamped + warning | refused at 9488 | refused |
| none2 | 0…0 (no axis), no shape lines | 0…0 | refused "use --epochs 0..0" | refused | refused | exit 0 |
| mixed | 0…7 / 0, 0…7 | 0…9488 / 0, 0…9488 | n/s(axis), 3…3 | clamped / n/s, 9486…9488 | refused at 9488 | refused |
| swapped | 0…7 / 0…7, 0 | 0…9488, 0 | 3…3, n/s(axis) | clamped / 9486…9488, n/s | refused at 9488 | refused |
| two | 0…14 / 0…7, 0…14 | 0…18977 / 0…9488, 0…18977 | 3…3 ×2 | 9486…9492 / 9486…9488, 9486…9492 | n/s last 9488, 18977…18977 | refused |
| two_rev | mirror of two | mirror | mirror | mirror | mirror | refused |
| three | 0…14 / 0, 0…14, 0…7 | 0, 0…18977, 0…9488 | n/s, 3…3, 3…3 | n/s, …9492, …9488 | n/s, 18977, n/s last 9488 | refused |
| time_mixed | 0…12 / 0, 0…12 | 0…12 / 0, 0…12 | n/s, 3…3 | refused at 12 | refused at 12 | refused |
| blk_time | 0…12 / 0…7, 0…12 | 0…9488 / 0…9488, 0…12 | 3…3 ×2 | clamped / 9486…9488, n/s last 12 | refused at 9488 | refused |

Also run on every card:
- `--epochs 0..5`, `0..0` and `9488..9488`: correct per shape. A no-axis shape gets
  `0` when lo = 0 and `n/s` otherwise.
- `--horizon 30`: per shape (two: 0…29 and 0…58).
- No run printed a `skipped:` line.
- "the exhaustive range is epochs 0 … L" uses the card-wide L on every card (9488,
  18977, 12, 0).
- The heir file (`--heir-file`, mixed) carries the card line and both shape lines.
- `address --shape k --epoch e` at the same tip, on 11 card/shape pairs: every epoch
  handed out without an override lies inside export's per-shape default range. The
  refusal comes at e_hi+1 for Δ1y; e_hi is 13 for Δ6m against export's 14 (the tip
  less 180 days), and the set end is 12 for Δt.
- `--next 0:3/0` on mixed: scans shape 1's (3, 0) only. `0:0/0` scans both shapes'
  (0, 0). `0:9489/0` is refused, naming epochs 0 … 9488.

## Mutation check (each alone, full `-p mr-cli` suite)

| Site | Mutation | Result |
|---|---|---|
| `:1197` `per_shape` | drop `axis &&` | killed (`fj1_guard::fj1_first_card_outputs_gain_only_j1_lines`) |
| `:1197` `per_shape` | drop `shape_count() > 1` | killed (5, incl. `m12_golden_export_oh_history`, `m12_export_vec_time_axis_card`) |
| `:1248` per-shape `head.push` | removed | **survives 2767/2767** (M-2) |

I did not re-run r1's 16-site table or the fold's m13/m09 (settled). I also read
these sites, and the existing FX rows pin them: `lo <= slast` → `lo < slast` (killed
by mixed `--epochs 0..5`, shape 0 at lo = slast = 0); `hi.min(slast)` → `slast`
(mixed 3..3); `epochless_shape` over shape 0 only (swapped in the history row).

## Advice lens (each followed literally on the cards above; all exit 0)

| Printed text | Followed | Result |
|---|---|---|
| tip-group refusal "give the tip (--height H --time T …), --epochs a..b or --exhaustive" | all three, on mixed, swapped, two, three, time_mixed, blk_time | exit 0, per-shape ranges |
| "epoch X does not exist on this card: its last valid epoch is L" | `--epochs L..L` (two 18977, mixed 9488) | exit 0 |
| "this card has no epoch axis: its only epoch is 0; use --epochs 0..0" | as printed (one_none, none2) | exit 0 |
| "the exhaustive range is epochs 0 … L (`--exhaustive`)" | `--exhaustive` | every shape to its own last (three: 56,936 members with `--history`) |
| `--history` advice, both "this epoch-less card" (one_none, none2) and "a shape with no epoch axis" (mixed, swapped, three, time_mixed); neither on two or blk_time | `--history` with the same args | exit 0 |
| "`mr export SAME_ARGUMENTS --history --next 1`" | as printed (mixed, three) | exit 0 |

Create-input table: no new flag. Every flag named (`--height`, `--time`, `--epochs`,
`--exhaustive`, `--history`, `--next`) exists on `mr export --help` at the head
binary. The tip group's `--height`/`--time` pair parses as printed, and none of the
followed commands hit a clap conflict. None of the new texts names a card, a seat or
a binding, so none can give a wrong card or seat binding.

## Manual (#108, `45-mr.md` @ d477a07d)

`grep -F` finds all three quoted lines in the head runs: `shape 1 (id 9691750c):
epochs 0 … 7; deadlines from height 1,260,000 (≈ 2034-08-28) to height 1,627,920 (≈
2040-12-14)` and `shape 0 (id 7f0a0b98): epoch 0 only (this shape has no epoch axis)`
in mixed default, and `shape 0 (id 9691750c): not scanned: its last valid epoch is
9488` in two `--epochs 18977..18977`. A newline inside a code span renders as a
space. The manual elides the `--history` advice ("for: …"), so its new part needs no
manual text. The rest of the paragraph is true of every row in the case table. r1's
M-3 and N-2 still apply, unchanged.

## Deferred minors in touched text

The fold (`8166193b`) changed only `tests/fx_export_epoch_axis.rs` and TRACE.
`bd8970aa` filed r1's M-1..M-5 and N-1..N-5 faithfully. No deferred item's subject
text changed, so none is re-graded. N-1 (the `--history` advice on `--epochs a..b`
with a > 0) stays a Nit under the advice lens: it is a no-op suggestion that exits 0
and binds nothing.

## Minor

- **M-1 [fold 8166193b]**: in TRACE, the row for `fx_export_shape_capped_at_own_last_epoch`
  says "the swapped card (shape 0 without axis)". The swapped card is `[AFTER_1Y,
  OLDER]`, so shape 1 is the one without an axis. The test asserts `shape 1 (id
  7f0a0b98): not scanned: this shape has no epoch axis…`, so the row's rule text
  contradicts its own test. Fix: "(shape 1 without axis)". This is a text defect and
  does not touch the test.
- **M-2 [d300ea0f]**: R-1 puts the per-shape lines in the heir file's head (plan §4
  R-1, "each also put in the heir file's head"), and no test pins that. With
  `export.rs:1248 head.push(l.clone())` removed, all 2767 tests pass. The current
  behaviour is correct (checked on mixed `--heir-file`). Fix: a holds_line on the
  heir file in one FX row.

## Nit

- N-1 [d300ea0f]: the doc comment of `mr-codec/src/export.rs:655-657` `history_advice`
  still lists only `epochless` and `marked`, not the new `epochless_shape`.
- N-2 [pre-existing, `address`, same class as deferred r1 M-5]: on blk_time,
  `address --shape 1 --epoch 13` is refused with "epoch 13 does not exist on this card:
  the last valid epoch is 12 (spec §5)". That is shape 1's last; the card's is 9488.
  It fails closed.

## Fold accounting

r2 found 0 C / 0 I / 2 M / 2 N. One of them (M-1) comes from the r1 fold commit
`8166193b` (Sonnet 5.5, high effort). M-2 and N-1 are from the FX build `d300ea0f`
(Sonnet, high); N-2 is pre-existing. The fold resolved r1 I-1. The new row passes
at head and is not a false PASS: its swapped part pins the later-shape site that m09
reverts.
