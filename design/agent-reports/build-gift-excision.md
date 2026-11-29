# Build report: gift excision (W23)

Authored by Sonnet, medium.

## P0
Worktree /scratch/code/shibboleth/mr-gift-excision-build, branch build/gift-excision from 4e18a9fd. Cargo 1.85.0. gate plan: PASS (all 9 checks PASS).

## P1 (RED), commit b96908ba (local only)
- Tests converted per plan P1 step 4-7; 18 gift tests deleted.
- `gate red` (log /scratch/gx-logs/red2.log): PASS plan-no-code-blocks, check-selftest, trace-quote, trace-runs, fixed-inventory, plan-count, count-delete/control/red/fixture/new, red-green (`redgreen: 40 tests seen; fail red+new pass control+fixture`). SKIP plan-inventory (as designed). **FAIL coverage**; last line `GATE red: FAIL`.
- 7 FIXED tests (gift-excision-plan-r3-i1) run as a set: 7 failed, 0 passed (log /scratch/gx-logs/fixed7.log): w14s2_fixed_typed_parity, w14s2_fixed_all_fixed, w14s2_fixed_mixed, w14s2_fixed_card_current_unchanged, fixed_advice_cli_parity, w14s2_fixed_epochless, w14s2_fixed_later_metadata.
- 10 control/fixture rows that first failed were my conversion errors against the TRACE fixtures (QMS roles `bob=cosigner:H`, RG1 plate line, 19-case matrix, at52 text, an early m13a_create_kits edit that belongs to P2); all fixed, all 10 pass on old code.

## STOP: coverage check cannot pass at RED
`scripts/plan-gift-excision-check.py` `coverage()` accepts a row token only if it is backticked in TRACE, is `fn <tok>` in a `/tests/` .rs file, or starts `w23_` and is backticked in the plan. Six `delete` rows meet none of these once P1 step 4 deletes their tests, because their names are absent from TRACE (grep count 0 at 4e18a9fd) and do not start `w23_`:
`w14s2_role_gift_hot_refused`, `w14s2_role_gift_kit`, `w14s2_role_gift_no_every_seat`, `w14s2_role_gift_spends_today`, `w14s2_gift_kit_notes_heir_forms_codec`, `w14s2_plan_gift_never`.
`gate plan` passes only because the fns still exist then. Plan P1 step 4 says to delete them in the RED commit and section 4 says the gate's delete count is 0 in `red`, so plan and gate disagree. Options (not chosen, needs a ruling): accept tokens of delete rows by the plan's backticked mention (plan L231 backticks them), or keep the six fns until P2. I did not edit the check or the plan.

Nothing pushed; toolkit worktree not created.

## P1 resolved
Controller commit eb2bfd49 fixed the gate's coverage check (STOP above is closed; first line of this report is historical). Re-run of `gate red` at eb2bfd49 (log /scratch/gx-logs/red3.log): `GATE red: PASS`.

authored by Sonnet, medium

## P2 STOP: fj3_kits golden hashes

State: production code excised and compiling; full nextest (/scratch/gx-logs/p2-nextest2.log) 4485 tests, 4 FAIL at that run; 3 since fixed (`w14s2_delta_default`, `w14s2_closing_checklist_new_roles`, `w14s2_at4_creator_other_refuge_runs`). All P2 work is uncommitted in the worktree.

Open failure: `fj3_kits::fj3_kit_outputs_gain_only_j3_lines`, golden `run/n` (fixture N, fj1_common::n). Its kit notes changed: the gift excision edits kit-note text (the re-mint / `sheet in the bag` lines and the privacy line), the same lines already edited in `fj1_base/runs.json`. So the SHA-256 in `fj3_base/kits.json` for `run/n` (and probably other `run/*` entries; the test stops at the first) must be re-blessed.

Why STOP: `fj3_base/kits.json` is in no list of the plan or of spec §14 (grep: none), and `scripts/plan-gift-excision-check.py` `WIRE_ALLOWED` lists only the two `runs.json`, two snapshots and the m10a vector, so `gate implementation` wire-untouched would FAIL on a changed `kits.json`. Question for the architect: re-bless `kits.json` hashes (and extend `WIRE_ALLOWED`), or extend `g_unstage1` to put the changed lines back before hashing?

Flagged judgements so far: `qohb()` in `w14s2_cli.rs` uses `--role bob=cosigner:H` instead of `bob=heir:H` (not decided by plan or TRACE); `w14s2_delta_default` last leg now runs QOH with `--delta-blocks 26280` (TRACE L7772); `w14s2_closing_checklist_new_roles` expects "seal each heir's bag only after".

## P2 (GREEN, caeb8ab1)

P1 and P2 STOPs are closed (eb2bfd49; architect gift-excision-4, option a). `fj3_base/kits.json` re-blessed by hand, 18 hashes (16 run values from `e538cb2c^`, 2 snapshot hashes from the outside port), E66 added to the errata, TRACE L7738 fixed, `qohb()` comment fixed. FOLLOWUPS `gift-excision-build-impact` (1)-(10), (12) and `gift-excision-runs-owed` closed; (11) stays owed to P4. `w14s2-plan-existing-tests.json`: 127 -> 110 rows, `body_sha256` recomputed for the three changed bodies (`w14s2_stdout_tables`, `w14s2_closing_checklist_new_roles`, `w14s2_bare_creator_kit`). One residue fix: a section-header comment in `w14s2_cli.rs` containing "gift" was attributed to the preceding test by the gate; reworded.

Gate `implementation` PASS (log `/scratch/gx-logs/p2-impl2.log`): count red 13/13, fixture 19/19, new 3/3, control 5/5; redgreen 4484 tests seen; fmt, clippy (-D warnings), nextest (4485 pass at the earlier full run, gate rerun after the last code change), doctest (3), vendor-freshness, trace-quote (0 new, 189 allowlisted, 0 stale), trace-runs, api-stub, w14s2-plan-live all PASS. manual-lint, manual-residue and manual-heading SKIP until P4.

## P3 (docs, 5498c18b) and P4 (toolkit manual)

P3: spec, TRACE, errata E64 and E65, FOLLOWUPS and the coverage tsv updated; gate `implementation` PASS (`/scratch/gx-logs/p3-impl2.log`). Beyond the plan's TRACE-only wording, the "heir holds B" mirrors in `design/w14s2-plan-legs.json`, `design/w14s2-plan-coverage.tsv` and `design/SPEC_w14_stage2_plan_analysis.md` were changed so the plan-inventory and coverage checks pass (reported for review).

P4: toolkit PR branch `docs/gift-excision-manual` (base 368ec33a) edits only `docs/manual/src/40-cli-reference/45-mr.md`. Gate `implementation` with `TOOLKIT_REPO` at that head (`/scratch/gx-logs/p4-impl.log`): every check PASS including manual-lint. manual-residue and manual-heading showed FAIL in that run only because a local stash of the manual file (made for a baseline comparison) overlapped them; rerun by hand against the committed head, both commands as the gate prints them, both pass. Phase-close extras: `cargo test --locked --doc`, `vendor-freshness.sh`, `trace-quote-check.py` all rc=0.

Toolkit `ci/doc-flag-lint.test.sh` locally with the installed CLIs (mk 0.13.0, md 0.20.4, ms 0.20.2, mnemonic installed, not built from the tree): 12 passed, 3 failed (baseline, R4, G0), the same 3 on the unmodified base, so the failures come from the installed binaries not matching the CI pins, not from this change. The CI `manual` job on the PR head is the real check and must be green before merge.

FOLLOWUPS: `gift-excision-r1-n4` closed. Build impact (11) stays `owed-to-build`: it closes at landing (toolkit PR merges, `ci/toolkit-manual.rev` moves). Not done here: the toolkit-manual.rev move.

Counts: nextest 4485 passed, 34 skipped; gate implementation PASS apart from the SKIP regtest (needs Core).
