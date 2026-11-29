# Fold J1 build, whole-diff r1: fold report

Authority: `design/agent-reports/whole-diff-fold-j1-r1-recommend.md` (d2e081f4),
with Brian's rulings of 2026-10-16. mr: `build/fold-j1` (PR 95), from d2e081f4.
Toolkit: `build/mr-fold-j1-manual` (PR 107), from f31364c6. Authored by Sonnet.
Result: all 11 deduped Importants, O1 and N1 are applied; no
STOP; nothing owed except the items under "Not done" below.

Method: for a row that pins existing behaviour, the new assertions were first
run on clean code (pass, values measured by running the code), then under the
mutant the report names (fail, shown below), then restored. For a product
change the new row failed first, then passed after the change. Mutants were
applied to a copy and reverted (`git status` clean of source files after each).

## Items

| item | commit | test (TRACE row) | RED evidence | GREEN |
|---|---|---|---|---|
| a I-1 (F1) | 1b68cb81 | `fj1_succ_at77_privacy_replacement` | m4 (`round(..) != round(..)` -> `false`) in `chain.rs`: `no line "shape 0 (id 1160cd94): replaces shape 0 of card f79525197a3787c2: sweep its funds"` | pass on clean |
| a I-2 (F2) | 1b68cb81 | `fj1_succ_no_path_convention_then_runs` | m16 (`!pred.header.path_convention` -> `false`): `no line "shape 0 (id 00343633): new on this card"` (m4 and m16 were built together; each row fails on its own clause) | pass on clean |
| b1 I-3 = d I-1 (F3) | cde4edc3 | `fj1_add_at5_runs` | F15 (`PolicyKey::Card(*j)`): `no line "policy key @1 = seat @3 (your seed); a signer shows it as Key @1"`. F14 (check by shape-local index): `no line "seat @3: xpub text ...; seat check sc:064d-4e6e-..."`. seating.rs:1384 mutant (checks over unused seats): `no line "seat @0: xpub text ...; seat check sc:ecc3-97b8-..."` | pass on clean; all four lines are on stderr (d I-1's fix wording said stdout for the policy-key line) |
| b1 I-1 (F4) | cde4edc3 | `fj1_add_at5_runs` (recipe legs) | before the change: `mr: seat @1's plate carries no stub of this addendum's shapes: it was minted for the parent card; give the parent card with `--card`` (AT10, exit 1) on the "save the JSON" command | after `member.rs`: both recipe commands exit 0 |
| b1 I-2 (F5) | 977fbe59 | `fj1_export_chain_lines` | before the change the first printed spend line exits 1 with AT10 | after `export.rs`: every spend line exits 0 (>= 3 lines run); A's line holds `--card "<N's strings>"` |
| b2 I-1 (F6) | toolkit 14f3bd2e | manual job | the AT4 and AT5 blocks stopped at `--seeds ` | full templates pasted from the recommendation (read from the file, not retyped); `make audit` OK |
| c I-1 (F7) | b557f67f | `fj1_add_chain_checks_on_new_card` | step 10 disabled (`chain_wide.filter(\|_\| false)`): the new run exits 0 where 1 is asserted | pass on clean (check 5 text and check 4 text) |
| d I-2 (F8) | ea9d29d6 | `fj1_succ_carry_over_makes_successor` | M18 (carried rows table -> preset none): `no "slot table (the carried shape's rows): 2 slots"`. M19 (own-wallet marks dropped): `left: None, right: Some([Marked { open_consent: false }])` | pass on clean |
| d I-3 (F9) | ed3810cb | `fj1_kit_room_line_at53_at54`, `fj1_kit_helper_at53_runs`, `fj1_kit_cosigner_at5`, `fj1_kit_at53_sheet_values_confirm_without_fingerprints` | M16 (kept-hot branch off): the room-line row fails at the kept-hot leg. A one-word change of AT1's text in `chain_text` fails the room-line row (before: formatter against itself, passed) | all nine `fj1_kit_*` rows pass on clean |
| d I-4, narrow (F10) | 92148728 | `fj1_add_parent_retired_then_runs`, `fj1_succ_contiguity_by_kind` | M17 (swap `{d}`/`{d_live}`): `no line "mr: card f79525197a3787c2 is retired: successor 82436f12287f5fb4 replaces it; give `--addendum-to` the live card 82436f12287f5fb4, and f79525197a3787c2 with `--card`"`. M21 (`if remedy` -> `if true`): the contiguity row fails | pass on clean; the 69-item test is not added (ruling 2); FOLLOWUPS `mr-fold-j1-r1-literal-chain-text-test` (1cb96aa9) |
| d I-5 (F11) | e43c87d7 | `fj1_succ_sibling_exemption` | M20 (every card `--sibling` dropped on a chain run): the colliding Y run exits 0 where 1 is asserted | pass on clean (Y's set id 27e9fbe8c72e4e4b) |
| O1 (ruling 1) | 0e895241 | `fj1_create_checklist_verify_runs` (new TRACE row) | before the change the printed step ends at `--keys`, not `--card <N>` (assertion fails) | after `create.rs`: the filled step exits 0 |
| N1 (ruling 3) | e43c87d7 | `fj1_succ_sibling_exemption` | before the change the refusal printed `(`--round @j=R`, §3)` | the refusal holds `(`--replace @<j>`, §3)` and no `--round`; `--round @0=1` exits 2 (clap conflict); the printed remedy run (seat @0 key at round 1, `--replace @0 --word1 @0=<B word 1>`) exits 0, not 2 |

Also from the recommendation: the b1 I-2 spec sentence is in 977fbe59 (§5d
*`export` on a chain*); the O1 spec sentence is in 0e895241 (§5d, after "the
kit texts are unchanged"); FOLLOWUPS (1cb96aa9) hold O2, the manual lint
extension, the all-texts test and the N1 spec item.

## Points the recommendation left, and what was done

- N1 wording: the ruling and recommendation name `--replace @<j>` in place
  of `--round @j=R`. I substituted the flag text alone and left "§3" and the
  rest of the sentence. Only a `--supersedes` run changes; other runs keep
  the old text. Spec §7 *Siblings* is not edited (no wording was given):
  FOLLOWUPS `mr-fold-j1-r1-sibling-collision-successor-wording`
  (`spec-must-decide`). That entry also records that `--addendum-to`
  conflicts with `--round` too (clap attribute, not run), so an addendum
  run's collision refusal still names an unusable flag.
- O1 spec sentence: the recommendation gives the rule, not a sentence; the
  sentence in the spec restates (A) in its words.
- F9 scope: "drop the `chain_text` import" is done for the top-level import
  of `fj1_kits.rs` (AT1, AT2, AT10, AT11 for an unused seat, AT12, AT53 and
  its helper form, AT54, the check line, the two unused-seat texts, and the
  re-mint letter item for seat @3 are literals from spec §5d, extracted from
  the spec text and joined; AT53 and the check line print `--seeds
  "THEIR_SEEDS"` double-quoted, plan decision K-D1). Not changed: the
  in-function `use mr_codec::chain_text::{...}` of
  `fj1_kit_sheet_new_kit_keyed`, a row the plan's table does not home in
  that file. The `at12_still_live` list text ("shapes 0 and 1") is not given
  by the spec (`<list>`); it is what the code prints.
- b1 I-3's text also names `fj1_add_at5_passphrase_route` and the
  `--seat-check` gate rows; the recommendation (F3) fixes only
  `fj1_add_at5_runs`, so only that row was extended.
- The manual has no text for the collision remedy, so N1 needed no manual
  line. Manual lockstep done for F4, F5, F6 and O1 (`45-mr.md`).
- `cargo fmt` reformatted two lines of the F9 commit's `fj1_kits.rs` after
  that commit; the change is in 92148728.

## Gate

Toolchain 1.85.0 first on PATH; `target/` and the worktrees are off `/tmp`.

- `cargo nextest run --locked`: 3932 run, 3932 passed, 34 skipped (3931 before
  this fold, plus the one new row).
- `cargo test --locked --doc`: exit 0. `cargo fmt --check`: exit 0.
  `cargo clippy --locked --all-targets -- -D warnings`: exit 0.
- `bash ci/repro/vendor-freshness.sh`: OK (both git sources grounded).
- `python3 scripts/trace-quote-check.py`: 4050 rows, 3429 quote spec text;
  194 pieces allowlisted, 0 new, 0 stale, 0 unparsed (no allowlist change).
  `python3 scripts/test_trace_quote_check.py`: 22 tests OK.
- TRACE rows touched or added, run by exact name
  (`-E 'test(/(^|::)<row>$/)'`): 14 names, 14 TRACE rows, 14 tests run, 14
  passed.
- Regtest rows: no Core 31.x on this machine. `scripts/regtest-spend/run.sh`
  on `/scratch/code/bitcoin/build/bin` (Bitcoin Core v30.99.0-64a7c7cbb975, a
  development build): 31 of 31 passed. CI's `regtest (Bitcoin Core 31.1)` job
  is the 31.x gate.
- Toolkit (f31364c6 -> 14f3bd2e), with the pinned `md`, `mk`, `ms` from
  `/scratch/cache/ci-tools/bin` and `MR_BIN` set to this tree's `mr`: `make
  audit` exit 0 (markdownlint, cspell, lychee, flag coverage, root-shaped, 62
  transcripts, anchor check); `ci/doc-flag-lint.test.sh` 12 passed, 0 failed;
  `ci/doc-gate-guard.test.sh` 88 passed, 0 failed. A first run failed
  markdownlint MD033 on two bare `<k>`/`<chain cards>` in the new paragraph
  (fixed, amended before the push). The `~/.cargo/bin/mk` build is newer than
  the pinned tag and fails the lint on the untouched base too (papercuts row
  added).

## Not done

- The "possible Critical" `export` epoch scan (N2): not touched.
- The manual job's PDF build and release steps (pandoc, texlive): not run
  locally; CI's `manual` job covers them.
- Addendum runs' collision remedy (see above), O2 and the manual lint
  extension: filed, not fixed.
- Scratch: `/scratch/code/shibboleth/fj1-fold-scratch` (mine) is removed at
  the end of this run. `/scratch/code/shibboleth/fj1-r1-recommend` (the
  recommendation's) is not mine and is left.
