# Whole-diff re-check: spec PR 31/32 minors fold (`e62c46c92`, toolkit manual `a24b6c6`)

Reviewer: independent adversarial re-check. Read-only; one scratch worktree (probe test, removed).
Inputs: `whole-diff-mr-PR32.md` (M-1..M-3, N-1..N-7), `whole-diff-mr-PR31-minors-r1.md` (N-1..N-5).

## Verified resolved

- **PR32 N-4 (`KitCard::lockup_no_window`)**: spec L11417-11419 reads "on a lock-up row created without `--lockup-no-window`"; `kits.rs:2241` now tests `!card.lockup_no_window`. `KitCard` has one struct-literal site (`KitCard::new`, default false); every construction site elsewhere goes through `new`. The only production builder is `create.rs:2250`, and the field is set at `create.rs:2259` inside `run_numbered`, which `upgrade` reaches via `run_upgrade -> run_mapped -> run_numbered` with `CreateArgs.lockup_no_window` copied in `upgrade.rs:258`. So `upgrade` sets it. Test `pr32_create_kit_note_lockup_suffix_not_with_no_window_flag` passes (11/11 in the file); the old `window_needed` expression would add the suffix there, so it would fail (by reading; I did not mutate). The window refuse case is unaffected (create refuses without the flag).
- **PR32 N-1**: `pe_capped_sweep_same_at_every_thread_count` passes. Scratch probe (same inputs): reorder case sweeps to epoch 530 of E_s 83,122 (531 epochs); lock-up case sweeps to 580 of E_s 83,123 (`capped_row = Some(580)`, 581 epochs). Both capped (< E_s) and >= 256 epochs. `same_at_every_count` compares text of the verdict at 1 vs 2/3/8 threads and asserts workers were actually spawned (>= n) and none at 1 thread: a meaningful comparison.
- **PR32 N-2**: `pr32_guard_check_all_epochs_noop_time_only_card` passes; asserts no capped row, no checked-to line, no warning by default, the `CHECK_ALL_NOOP` warning under the flag, and that the row has a last valid epoch (so it is not epoch-less). Matches spec L9627.
- **PR32 M-2 (manual)**: "never to slot 0, as for every other refusal there" matches spec §7a step (2). **PR31 N-4** reflow: word-level diff of the paragraph (old vs new) shows only added words "with the message" before the quoted message (and `1):` to `1),`); nothing lost. The quoted message equals `verify.rs:257`.
- **PR32 M-3 / PR31 N-2 TRACE rows**: L11407 and L11412 quotes match the live spec lines verbatim; new-row quotes L9585, L9627, L11418 also match their lines. Counts table: PE 15 to 16, M9 119 to 120, M13a 336 to 337; Total 1,745 to 1,748; P 439 to 440, W 78 to 79, O 363 to 364. The per-row kind columns and the +3 sum (3 new rows: P, W, O) are consistent.
- **PR32 M-1**: spec erratum shipped (`4f602c4fe` exists; spec L3627 and L9617 read "20.5 to 21.4 years"); FOLLOWUPS records it resolved. **Nits 3 and 7**: spec is silent (no refused-run rule for the checked-to line; no removal wording for the at-tip line) so logging as *default* for the spec thread is correct. **Nit 6**: documented in FOLLOWUPS. **Nit 5**: skipped by design, accepted.
- **PR31 N-1/N-3/N-5 and FOLLOWUPS item (10)**: cap and new refusals now logged as non-spec defaults; N-3 wording logged as not verbatim.
- **PR31 N-5 (`Zeroizing`)**: `verify.rs` holds the read buffer (`Zeroizing<Vec<u8>>`), the returned text, the inline-text arg copy and the CRLF-normalised copy in `Zeroizing`; no behaviour change (`m11_verify` 32/32, `pr31_heir_cards` 25/25 pass). Errors still name fixed text only (no content, no path); no `Debug` of the text. Single-writer scan `m13a_fold_r5` 22/22 passes (incl. `..._source_scan` and `..._scan_bites`); the diff adds no stdout/stderr writer.

## Critical
None.

## Important
None.

## Minor
None.

## Nit

1. **TRACE row for the PE capped test misdescribes its inputs** (`design/TRACE_mr_v0_1.md`, "Spec PR 31/32 minors log", row `pe_capped_sweep_same_at_every_thread_count`): the Rule says "Delta = 3,000, tip 900,000: cap 280" and "the default capped sweep"; the test (`crates/mr-codec/tests/pe_items.rs`, the new test and its doc comment) uses Delta = 6,000, a 30-year horizon (not the default), cap 530 (reorder) and 580 (lock-up, tip 1,200,000). Failure scenario: a reader reproducing the row from TRACE gets different numbers. Fix: align the row text with the test.
2. **Second half of the PE test does not assert the cap** (`pe_items.rs`, lock-up half): it calls `long_sweep` but, unlike the reorder half, never asserts the sweep stops short of E_s. I confirmed by probe that it does (580 < 83,123), so the test is correct today; a future ctx change could silently make it uncapped. Optional: assert `guard::capped_row(..)` is `Some`.
3. **Stale line cite in the rewritten passphrase TRACE row** (`pr31_create_checklist_passphrase_clause`, line "L9608"): the quoted text is at spec L9919 now (L9608 is unrelated text); the same row's neighbour at "L6848" (xpub-alone quote) is at L7087. The quotes are verbatim, only the Line cells decayed (pre-existing; the fold rewrote the row but kept the cell).
4. **No `upgrade`-side test of the new field**: the field flows from `CreateArgs` through the shared `run_numbered`, so it is correct by construction, but `pr32_create_kit_note_lockup_suffix_not_with_no_window_flag` is create-only. A one-line upgrade twin would pin it.
5. **Zeroizing is best effort**: `read_to_end` into a `Zeroizing<Vec>` can leave grown-from buffers un-zeroed, and the clap `--seat-lines` String itself is un-zeroized. The content is public seat-key lines (or kit notes), so no action beyond what the log says.

## Verdict
GREEN - 0 C / 0 I / 0 M / 5 N
