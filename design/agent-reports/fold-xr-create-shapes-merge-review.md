# Fold of the scoped merge review into mr#178 (FIX xr create shapes)

Base head 79453b6b; commits: I-1 row (85f11021), I-2 (4234d2d9), this report.

## I-1
Row `fj1_hot_record_run_carry_over_no_tlv_letter_refusal_names_seeds` into `fj1_hot.rs` (cargo fmt re-wrapped nothing else).
- GREEN: `1 test run: 1 passed, 3450 skipped`.
- Plant (scratch worktree, create.rs:2839 as `.map_err(no_fp_unlever)`): `1 test run: 0 passed, 1 failed, 3450 skipped`, stderr ending "so drop `--no-fingerprints`". Scratch worktree removed.

## I-2
Rows in `fj3_nofp_letter.rs`: `fj3_nofp_letter_no_fp_known_lever_withheld_where_letter_refusal_follows` (create) and `fj3_nofp_letter_upgrade_no_fp_known_lever_withheld_where_letter_refusal_follows` (upgrade: `up_nofp` with `md1_fps=false`, no flag, seat 0 replaced by `plate(0, false)`; existing helpers only, no new fixture kind).
- RED on the unfixed head: `2 tests run: 0 passed, 2 failed`; both print the clause ", or pass `--no-fingerprints`".
- GREEN with the report's block in `create_letters`: `2 tests run: 2 passed, 3451 skipped`.
- Condition compared: `LetterNotComparedNoFingerprints` fires when `!inputs.fingerprints && letters[a]==letters[b] && !skip(a) && !skip(b) && (real(fps[a]).is_none() || real(fps[b]).is_none())`, `real` = not `00000000`. The block has the same terms (letters equal, both not skipped, one side without a real fingerprint) with `a != i && b != i` added: a pair holding seat i was already returned by the `LetterShared` branch above. Same notion of a real fingerprint, same skipped seats. No divergence found.
- Doc comment of `SeatNoFingerprintKnownLetterShared` widened; the two `#[error]` texts unchanged.
- Spec §5c: the clause list now reads "in a `--root` run (T2), on a later card that follows a card with the Fingerprints TLV (AT30), in an addendum or a carry-over of a card without fingerprints, and where the flag would meet the refusal of two seats of one letter that no given seed and no two real fingerprints show to be one seed, at another pair of seats" (M-1 folded). The list matches `no_fp_lever` in create.rs (root mode, or a chain run that is not a room successor of a card with no fingerprints at all).
- TRACE: one row after the mr#176 L15602 row, quote = the new spec phrase, naming both rows.
- `FIX_xr_create_shapes.md`: not edited; the text gate did not ask for it.
- Manual: no sentence changes (grep of toolkit origin/master `45-mr.md` for 'no master fingerprint known' and 'pass `--no-fingerprints`': no match).

## Checks
- `cargo fmt --all --check`: clean. `cargo clippy --locked --workspace --all-targets --all-features -- -D warnings`: finished, no warnings.
- trace-quote-check: 191 rows with a quote the spec does not hold (193 pieces: 0 new, 193 allowlisted); 0 stale; 0 unparsed.
- trace-runs-check: 630 misses: 0 new, 630 allowlisted; 0 stale; 0 not listed; the "1 name a test not found" is on the base too (checked).
- `FIX_BASE=0bc4d99e bash scripts/xr-create-shapes-fix-gate.sh text`: `text: PASS`.
- Suite on the I-2 head 4234d2d9: `4702 tests run: 4702 passed, 34 skipped` (4699 plus three rows). Log /scratch/cache/xr-s14/fold-merge-suite.log.

## STOPs
None.

## Chosen where the brief did not decide
- Create row: seat @2's plate built from `record_at(&seed('F', 0), 2, 0)` fields as the existing plate row does, with stub `[1,2,3,4]`.
- TRACE row names both tests in the one test cell, comma-separated.
- Spec sentence wording as above (the brief left it to me).

0 / 0 / 0 / 0
