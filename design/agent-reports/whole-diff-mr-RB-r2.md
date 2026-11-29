# Whole-diff review r2: confirmation of the RB fold

- **Worktree:** `/home/claude/wt/mr-rb-impl`, branch `rb-impl`
- **Fold commits:** `644178d` (the r1 report), `adb4263` (RED), `02e3064` (GREEN), `c5c651a` (vectors), `05ebb94` (rustdoc escape), `0eddaf2` (docs)
- **Diff reviewed:** `git diff feb4d2a..0eddaf2`
- **Spec:** `e69c7f1`
- **r1 report:** `design/agent-reports/whole-diff-mr-RB.md` (AMBER: 0 Critical, 1 Important, 4 Minor, 4 Nit)
- **Reviewer:** the r1 reviewer, 2026-09-29

## Verdict

**GREEN: 0 Critical, 0 Important, 1 Minor, 2 Nit.**

- **r1 findings:** every finding is fixed or, where the fold chose a follow-up, recorded.
- **Separators:** none reached script text, command lines, flag values, indexes or hex ids.
- **Audits:** the three separator audits cannot pass vacuously. Mutation probes (below) show that each one catches a reverted separator.
- **Regressions:** none found. Every gate passes, and the 119 rows pass by exact name.
- **New findings:** the Minor finding and both Nits are new. None blocks the merge.

## Gates

Each gate ran once and its output was captured to a file. `cargo-nextest` is not installed, so the test suite ran under the CLAUDE.md fallback (`cargo test --locked --workspace`). Every gate exited 0.

| Gate | Result |
|---|---|
| `cargo test --locked --workspace` | 741 passed, 0 failed, 2 ignored |
| `cargo test --locked --doc` | 1 passed |
| `cargo fmt --check` | clean |
| `cargo clippy --locked --all-targets -- -D warnings` | clean |
| `RUSTDOCFLAGS="-D warnings" cargo doc --locked --workspace --no-deps --document-private-items --all-features` | clean |
| `bash ci/repro/vendor-freshness.sh` | OK: md-codec 433 files, miniscript 98 |
| 119 row names (the 115 plus 4 fold rows), rebuilt from TRACE's RB sections and markers | 119 of 119 appear exactly once, each `ok` |
| The 3 retired names | 0 matches each |
| The 4 fold rows (`m9_guard_separators_error_display`, `m9_guard_separators_guard_lines`, `m3_lexer_hash_fragment_tree`, `m10a_kit_spends_today_minimal_set_order`) | all in the 119, all `ok` |

The TRACE extraction also turned up 7 M11-M13 names: rows for later phases that carry RB markers. They were excluded, which leaves exactly 119.

## r1 findings

| r1 finding | Status | Evidence |
|---|---|---|
| **I-1** Separators missing in printed messages | **Fixed** | See the three lists below. |
| **M-1** The audit was only as complete as the corpus | **Fixed** | See "Can the audits pass vacuously?" |
| **M-2** Deadline tie at `--min-lead 0` | **Recorded, as asked** | FOLLOWUPS `mr-pr7-min-lead-zero-deadline-tie` names `guard.rs` `deadline_verdict`, `eval.rs` `try_first_receivable_epoch` and the test. It gives the exact change (`v <= now` to `v < now`, the closer-than-lead branch, admit 0) and is tiered v0.1-blocker at PR 7's re-anchor. No code change at `e69c7f1`, which is correct. |
| **M-3** The hash-fragment check was a text scan | **Fixed** | `template::hash_fragment_in_tree` is the tree walk moved from `card.rs`, and decode's warning uses it. `parse_template` runs it on the parsed descriptor after the text scan, with the tree as the authority. New row `m3_lexer_hash_fragment_tree` covers all four fragments in `wsh`, nested `or_d` and `tr` leaves, first-in-order naming, and hash-free trees. |
| **M-4** Which minimal set is named was undocumented | **Fixed** | The `spending_keys` doc states ascending-seat removal and minimal-not-minimum. Errata E39 gains an *Order* paragraph. New row `m10a_kit_spends_today_minimal_set_order` and vector `m10a_refuse_heir_spends_today_minimal_set` use `or_d(pk(@0),or_d(pk(@1),pk(@2)))` with heir A,B and name `(@1)`. I traced this by hand: dropping @0 leaves {@1}, which still spends; @1 is then kept. |
| **N-1** `check_set` order | **Fixed** | Comment at `chunked.rs:357`. |
| **N-2** `Count::Lock` doc | **Fixed** | `paths.rs:431`, `:471`. |
| **N-3** `Tie` has one variant | **Fixed** | Doc line at `hot.rs:568`. |
| **N-4** The hand-out print must use the lead in force | **Fixed** | Doc at `guard.rs:70`. |

**I-1 evidence, the tip and guard lines now grouped:**
- `tip.rs` `tip_line` and the tip-check refusal: height, time, days and anchor height.
- `guard.rs` `deadline_verdict` time branch, `set_end_verdict` (both time lines), `set_end_warning`, `anchor_range_verdict` time anchor, and `axis_value` on the time axis.

**I-1 evidence, the `Error` quantities now grouped** through a new private `error.rs` `grp`, which falls back to plain `to_string` beyond `i128`. The variants are:
- `TipBelowAnchor`, `TipLeadOverflow` and `CostSelfCheck`.
- The chunk and padding counts: `ChunkCountOverMax`, `ChunkCountUnusable`, `ChunkTooShort`, `ChunkPadding`, `ChunkedPadding`, `PayloadPadding`, `TotalBitsCap` and `chunk_sizes_text`'s `total`.
- `GuardRangeTooLarge`, `TooManyPaths`, `SeparateCards` and `TooManySeatings`.
- The symbol, unit, slot, row, seat and seed counts.

**I-1 evidence, the literals updated.** The `m9_tip` literals now read "tip = 850,000", "time 1,739,571,767" and "anchor height 840,000".

## Did a separator reach text that must stay bare?

No. I checked every new `grp` and `fmt_int` argument in the fold diff. All are quantities: heights, Unix times, day counts, and counts of seeds, symbols, units, slots, rows, bits, bytes, chunks, epochs, paths, seatings and weights.

These stay bare:
- **Indexes and positions:** `slot {slot}`, `seed {n}`, `@{index}`, `epoch {e}` and the chunk index.
- **Hex ids:** `ChunkSetIdMismatch`'s expected id.
- **Flag values:** `--try-seatings <K>`'s `{k}!`, and `after(500042560)` in `LockOutOfRange`.

The new tests assert several of these exceptions directly: `after(500042560)`, "bound 1000! = 1" and index forms. The only vector change is the one added vector; no existing vector text drifted, so no script text, command line or flag value in the corpus changed.

## Can the audits pass vacuously?

No.

- **Structural guards.**
  - `m9_guard_separators_error_display` reads the variant list from `src/error.rs` itself. It requires at least 213 variants read, a fixture for every declared variant (set difference empty), and at least declared + 3 fixtures.
  - The fixtures use a large quantity `Q` for every numeric field wider than `u8`.
  - `m9_guard_separators_guard_lines` requires at least 400 texts.
  - The corpus audit requires at least 401 files and at least 1,618 texts, with a floor per printed key, so renaming a key cannot silently empty it.
- **Mutation probe.** In a scratch copy (outside the worktree), I reverted three fixes at once:
  - `TipBelowAnchor`'s height;
  - `guard.rs` `axis_value` and `deadline_verdict` on the time axis;
  - `tip::tip_line`.

  The results:
  - `m9_guard_separators_error_display` FAILED, naming `839999` in the `TipBelowAnchor` text.
  - `m9_guard_separators_guard_lines` FAILED with 44 bare runs, among them "deadline: time 1800000000", "the @1 path opens at time 1800000000" and the bare tip line.
  - The corpus audit (`m9_guard_readings_thousands_separators`) still passed, as expected: no vector prints those lines. The two new rows exist to close exactly that gap.
- **One loosening, which is sound.** The date exemption in `bare_runs` now accepts years of 4 or more digits. It still requires the `YYYY…-MM-DD` shape, so it cannot hide a bare quantity.

## Regressions

None found.

- **Removed test lines:** only literals updated to grouped forms, plus the corpus audit's old walk, which was replaced by the floored version.
- **Assertions:** none were dropped.
- **Hash fragments:** moving `hash_fragment` from `card.rs` to `template.rs` leaves decode's warning unchanged; the same walk now runs from a public path.
- **Parser:** the new tree check in `parse_template` sits after the text scan, so the error text for a text-detected fragment is unchanged.

## New findings

### Critical

None.

### Important

None.

### Minor

**m-1. Two day counts are still printed bare, while other day counts are now grouped.**

The fold grouped day counts in `tip.rs` ("disagree by {} days", "{} days old") and in `delta_duration` (`fmt_int(tenths / 10)`). Two day counts are still bare:

- `guard.rs:1286`, "deposit at least {gap} days before the deadline". `gap` is the earliest path's wait plus the lead, in days, so it exceeds 999 when that path opens about 2.7 years or more after the tip.
- `guard.rs:2166`, `fmt_duration`'s "≈ {}.{} days". This is printed for the heir's default and exhaustive scan times in the `--small-delta` override, and for relative locks in kit notes.
  - The kit-note case stays under 1,000 days (at most 65,535 × 512 s ≈ 388 days).
  - The scan-time case is unbounded in principle.

No fixture reaches four digits at either site, so the audits cannot see them. I did not construct a probe that reaches 1,000 days.

Whether day counts fall under the rule's "heights, block counts and amounts" is a reading. But the fold already treats them as quantities, so these two sites are inconsistent with the rest.

Fix:
- use `tip::fmt_int(gap)` at `guard.rs:1286`;
- use `tip::fmt_int(tenths / 10)` in `fmt_duration`, as `delta_duration` does;
- add a guard-lines fixture whose lockup gap, or whose `--small-delta` scan time, is at least 1,000 days.

### Nit

- **n-1.** `error.rs:1901-1912`: `grp` was inserted between `chunk_sizes_text` and its doc comment. `grp`'s rustdoc now opens with "[`Error::ChunkSizes`]'s text: …", and `chunk_sizes_text` has no doc. Fix: move `grp` (and its three doc lines) above that doc block, or below `chunk_sizes_text`.
- **n-2.** `card.rs:144`: `PayloadDecode("a run of {bit_len} bits in {} bytes")` prints bare counts, and `bit_len` can exceed 999. It is an internal-invariant refusal. The display audit's `PayloadDecode` fixture carries a fixed string, so it cannot see this. Fix: group both numbers with `fmt_int`.

  Related: a few mismatch texts group one side only, all `u8`-bounded, so they never reach four digits. They are `SeatCountMismatch {n}`, `PresetSlotMismatch {slots}` and `UnitCountMismatch {header}`. Harmless, but `grp` both sides for symmetry.

## Documents

- **Plan:** "RB build status" records the fold, and correctly calls stage C's corpus-only audit a plan-scope defect.
- **TRACE:** +4 rows (1,313 to 1,317), each quoting its spec line; the table totals were updated.
- **Errata:** E39 gains the order paragraph.
- **FOLLOWUPS:** the RB entry points to the fold, and there is the new PR 7 entry.

All of these are consistent with the code and the test run.

## Housekeeping

- Probes ran in a scratch copy at `/home/claude/scratch-rb-r2/copy`. No worktree file was edited except this report.
- Builds used the workspace `opt-level = 2` profiles, never `--release`, and nothing was built under `/tmp`.
- `target/` and `/home/claude/scratch-rb-r2/` are deleted after this report is written.
- The report is uncommitted.
