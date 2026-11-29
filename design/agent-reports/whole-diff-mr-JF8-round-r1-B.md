# Whole-round review JF8, round r1, lens B (spec, text, test and TRACE integrity; advice lens; run what you print)

- Reviewed: `mnemonic-refugium` `claude/project-thread-o0042a` at `8dfd13b4`, diff `85dcdf8b..8dfd13b4` (crates/, design/ errata E58, TRACE, FOLLOWUPS); toolkit manual `docs/manual/src/40-cli-reference/45-mr.md`, diff `75bfdba3..a866e65c`.
- Note: during the review the branch head moved to `ad22e804`. This report is against `8dfd13b4`.
- Method:
  - Read the whole src diff and the jf8 test files.
  - Built `mr` (debug, opt-level 2) and md-cli 0.20.3.
  - Followed advice texts by hand and with probe tests in a scratch worktree, since removed. Nothing was committed.
- Per-batch reviews `whole-diff-mr-JF8-{A,B,C,D}-r*.md` were read first. Findings below are the ones those reviews do not record.

**Counts: Critical 0, Important 1, Minor 6, Nit 4.**

## Critical

None found.

- No run tested produced a wrong card or binding with exit 0.
- Snapshots: every changed snapshot hunk in the round is an intended text change. No guard verdict, exit code or card string moved.

## Important

### I-1. PR 64 (8): the md-cli run-test is silently skipped wherever md-cli is absent, CI included

`crates/mr-cli/tests/jf8_pr64.rs:1221-1227, 1330-1333, 1392-1398`

**Evidence**
- `md_bin()` reads `MR_TEST_MD_BIN`, falling back to `/scratch/cache/ci-tools/bin/md`. With neither present, `run_md` returns `None` and the test only `eprintln!`s "no md-cli binary: … not run" and passes.
- Nothing provisions md-cli:
  - `.github/workflows/ci.yml` names neither `MR_TEST_MD_BIN` nor `ci-tools`;
  - `/scratch/cache/ci-tools/bin` does not exist on this box.
- So in CI and in the cloud, the rows `jf8_pr64_8_a_fully_keyed_card_*` (the "plain command run under md-cli 0.20.3" that Build impact item (8) of the round 8 entry requires, spec L7300-7301) pass without running the printed `md descriptor` command. That is a vacuous run-test standing in for a required one, on the heir's descriptor-export path.
- The mk side does not have this gap: `jf8_b_advice.rs` L180-245 falls back to an in-process `mk_codec` mint and compares the two.

**Mitigation observed.** I ran both rows by hand with md-cli 0.20.3 (`MR_TEST_MD_BIN=/home/claude/target-review/md/debug/md`). Both run the command and pass. The texts are right today; the gap is that nothing would catch a regression.

**Suggested fix (any one of these):**
- (a) Add an in-process fallback through the `md-codec` dependency mr already has: parse the printed command's md1 and `--from-mk1` arguments and decode the descriptor, as the mk fallback does.
- (b) Provision md-cli 0.20.3 in `ci.yml`, and make `run_md` panic when `MR_REQUIRE_MD=1` and no binary is found, as `MR_REQUIRE_BITCOIND` does for regtest.
- (c) At minimum, record the skip in TRACE (the row's column 4) and in FOLLOWUPS, so the count does not read as a run.

## Minor

### M-1. TRACE advice rows quote PR 64 text that PR 65 replaced

`design/TRACE_mr_v0_1.md` L5013, L5015, L5016, L5017, L5019. Rows L5014 and L5018 are fine on text but have the same stale line numbers.

**Evidence**
- The section header (L4986) anchors these rows to the spec at `9dc47c4f`.
- The rows quote "filled in from the md1 it holds" (L5013, L5016, L5017) and "where the md1 declares no fingerprint for the seat" (L5015, L5019), with spec line ranges L11848-11855.
- At `72a9a83a` (PR 65) and at HEAD, the clause reads (spec L11901-11907): "filled in, XPUB and PATH from the md1 it holds, STUB as above, FP the fingerprint the card carries for the seat (`--privacy-preserving` in place of `--origin-fingerprint FP` on a card without fingerprints, whose md1 declares none …)".
- Neither quoted phrase exists in the spec any more.
- Column 4 of several rows already says "spec PR 65 (72a9a83a)", so each row is internally inconsistent: it quotes text the row says was replaced.
- The rule PR 65 introduced ("FP the fingerprint the card carries for the seat") is quoted by no row, although four rows test it:
  - `jf8_pr64_9_mixed_md1_takes_the_cards_fingerprint`
  - `jf8_pr64_9_fps_added_card_takes_the_cards_fingerprints`
  - `jf8_pr64_9_md1_declared_zero_prints_origin_fingerprint_00000000`
  - `jf8_pr64_9_nofp_card_prints_privacy_preserving_at_every_keyed_seat`
- L5019 is the evidence row for the *replaced* rule. It is correctly a negative row, but its column 3 should say so, as L4961/L4962 do ("superseded").
- The test functions themselves are correct; only the TRACE quote and anchor are stale. This is not a gate break: the rows run by name and the counts sum.

**Suggested fix**
- Re-quote L5013/5016/5017 as "FP the fingerprint the card carries for the seat" and L5015 as "whose md1 declares none" (the `--no-fingerprints` arm), with live line numbers (L11901-11907).
- Re-anchor the rows to the HEAD spec.
- Mark L5019 "(superseded PR 64 reading, kept as the negative row)".

### M-2. The PR 64 (13) re-mint gloss names a typed number as "seat @j" with no "typed" mark

`crates/mr-codec/src/kits.rs:3189-3192`, fed by `crates/mr-cli/src/create.rs:2892-2904`

**Evidence**
- `checked_letters` holds typed numbers for `create` (`nb.stored_to_typed[&i]`).
- The gloss prints "`--accept-typed-letter @{j}` (this run checked seat @{j}'s letter against its seed; …)".
- The flag is right: `--accept-typed-letter` takes the typed number.
- But the kit notes elsewhere name seats in the card's (stored) numbering, annotating "seat @i (typed @j)" wherever the two differ.
- Probe (removed): on `wsh(multi(2,@1,@2,@0))` with `--no-fingerprints`, the gloss says "checked seat @0's letter" for what the seat map and the rest of the note call seat @2 (typed @0).
- Followed literally, the re-mint still gives the recorded digest; I checked this in the probe. So no card is wrong, but a reader cross-checking against the seat map is pointed at the wrong seat.
- The only covering row, `jf8_pr64_13_the_remint_note_names_accept_typed_letter_for_seats_a_seed_checked`, uses an in-order template, so it cannot see this.

**Suggested fix**
- Gloss as "this run checked typed seat @{j}'s letter", or name the stored seat with its typed number as `nb.line` does.
- Add an out-of-order row.

### M-3. Manual lockstep: the R8-15(b) parentage lead is missing

Manual `45-mr.md` at `a866e65c`, the parentage section (about L826-870).

**Evidence**
- `verify/parentage.rs` now leads the refusal with "seed {L} as given here has master fingerprint {pfp}, but {set}'s seat @{j} has letter {L} with fingerprint {b}: if that is seed {L}, the passphrase typed here is wrong; type it again; …". This was spec PR 64 (14), R8-15(b), tested by `jf8_pr64_14_a_wrong_passphrase_that_a_given_card_disproves_leads_the_refusal`.
- The manual's parentage refusal text has no such lead.

**Suggested fix.** Add the lead, with its condition (a given card's seat of the same letter carries a different fingerprint), to the manual's parentage section.

### M-4. Manual lockstep: the PR 64 (12)(b) confirmed-by-seat sharing path is not described

Manual `45-mr.md` about L2373-2387.

**Evidence**
- The manual still says the sharing form is printed "once the own-card question is answered yes", as if the question were always asked.
- After PR 64 (12)(b), a seat confirmed by a seat check skips the question and prints its own line. That line and that path are not in the manual.

**Suggested fix.** Describe the confirmed-by-seat path and quote its line.

### M-5. Run what you print: several advice lines are text-only pins

**Evidence.** Each line below is printed by the round and pinned only by substring or `assert_eq!`. No row runs the command or follows the lead (see the table below).
- The R8-3 `member` seat-check recipe (`jf8_d_items.rs` L80-121).
  - I ran the recipe by hand at `8dfd13b4`; it works.
- The R8-8 `mk` mint offer (`jf8_d_items.rs` L407-447).
- The PR 64 (11) executor and passphrase-holder `mr verify … THEIR_KIT_*` checklist lines (`jf8_pr64.rs` L1597-1629).
  - The open-heir variant of the same command is followed in `jf8_pr64_2_an_open_heirs_note_followed_literally_*`, so the shape is exercised.
  - The executor's own `--keys THEIR_KIT_PLATES THEIR_KIT_SEAT_CHECKS` form is not.
- The R8-15(b) lead's remedy "type it again". The test's second run gives no passphrase rather than the right one.
- PR 63 (4)(b) "give it as `--keys @1=KEY`, KEY its mk1 plate or the `[fingerprint/path]xpub` record …". No row re-runs `create` with a record in place of the plate.
- The sealed-heir bag label. Open and executor heirs are followed; sealed is a text pin.

**Grading.** None of these is the main re-mint path or the main heir recovery path, which are both followed (see the table). So they are Minor rather than Important under the coordinator's rule.
- Closest to the line: the executor kit check. It is the executor's pre-handover verification, and a wrong placeholder there would send an executor to a failing command.

**Suggested fix.** Add follow rows:
- the executor checklist line, with placeholders filled from the kit, `mr verify` exit 0;
- the R8-15(b) retype with the right passphrase passing;
- PR 63 (4)(b) with a record;
- the R8-3 recipe run as printed.

### M-6. FOLLOWUPS `mr-journeys-rerun-fixlist-r8`: Status is stale

`design/FOLLOWUPS.md` L869-885

**Evidence**
- Status still reads `open (Part A built …; its re-check r3 fold 3f4bd7f5, pending re-review; Part D built, …`.
- It does not record:
  - the Part C r2 fold;
  - the Part D r2 fold;
  - PR 65's bag-fingerprint build;
  - that a whole-round review is the remaining gate.
- The tier line still lists the Importants as v0.1-blockers without saying which remain.

**Suggested fix.** Bring Status up to the round's last fold, and list what remains open (this review, and the recorded-not-built items).

## Nit

- **N-1.** `jf8_d_items.rs` L295-328 (R8-23) follows the note at a hand-out tip, not at the spend-time tip where the journey hit the bug.
  - My probe at the spend-time tip passes, so the fix is right.
  - Suggest moving the row's tip to the one in the journey.
- **N-2.** R8-7 (`verify.rs` `against_mixed`): when a forged value ties a forged plate, the line drops the "fingerprint only" qualification. This conforms to the spec (§7 `verify --against` names only the seated keys). Noted, not a defect.
- **N-3.** `history.rs` `check_flag_ids(history, hot_seat)` with more than one `--hot-on` id.
  - The order of the printed `--seat-check` flags follows the history order, not the order given.
  - Harmless, but the text could say so.
- **N-4.** Manual L934: the `--seat-check` row says "one value per flag". `member`'s R8-3 recipe prints one flag per value, which agrees, but the row could name the `SETID:@i=sc:…` form the recipe prints.

## Advice texts followed

| Advice text (round) | Followed by | Outcome |
|---|---|---|
| Re-mint note: "`mr create` is deterministic …; check the re-minted card with `mr verify MR1_CARD --network testnet --digest DG` … DG is this kit's digest" (PR 64 (1)) | Hand: re-minted from the note, then `verify --digest` | Exit 0, "card digest: matches" |
| Re-mint `--accept-typed-letter @j` gloss (PR 64 (13)) | Hand plus probe, in-order and out-of-order templates | Digest equal; seat naming off on out-of-order (M-2) |
| Bag step `mk encode --xpub … --origin-fingerprint FP … --policy-id-stub STUB` (PR 64 (9), PR 65) | Hand: STUB from `mr decode`, FP from the card | Plates pass `mr verify`, seats confirmed |
| Open heir: `mr verify --digest` then `mr export … --keys THEIR_KIT_MK1_PLATES THEIR_KIT_SEAT_CHECKS` (PR 64 (2)) | Hand | Every seat tied, exit 0 |
| `member --as md1` → `md descriptor …` (PR 64 (8)) | Hand under md-cli 0.20.3 | Exit 0, `wsh(multi(2,…` |
| R8-3 `member` seat-check recipe (`--seat-check SETID:@i=…` per check) | Hand | Accepted, seats tied |
| R8-24 lead | Hand (and the row) | As stated |
| PR 64 (5) bag label value | Hand (and the row) | Label value matches the plate |
| `mr decode` stub and seat map, as the bag step says to read them | Hand | Printed as the advice says |
| R8-15(b) "the passphrase typed here is wrong; type it again" | Hand: retyped the right passphrase | Passes (no row does this, M-5) |
| R8-23 open-spend note | Probe at the spend-time tip | Correct (N-1) |
| THEIR_KIT_SEAT_CHECKS / EXECUTOR_KIT_SEAT_CHECKS placeholders (`placeholder_text`) | Read against kit notes | The `_SEAT_CHECKS` remedy names the kit's `--seat-check` lines; consistent |

## Run what you print

"Followed" means the row runs the printed command, or follows the lead to the card it makes, and asserts the outcome.

| Advice line | Covering row | Status |
|---|---|---|
| Re-mint note digest step (PR 64 (1)) | `jf8_pr64_13_the_remint_note_names_accept_typed_letter_…` (re-mints, asserts digest equality); `jf8_pr64_2_an_open_heirs_note_followed_literally_…` (runs `verify --digest`) | Followed (by equivalence); `jf8_a_r2_remint_note_names_the_digest_check` itself is a text pin |
| Re-mint `--accept-typed-letter` gloss (PR 64 (13)) | `jf8_pr64_13_the_remint_note_names_accept_typed_letter_for_seats_a_seed_checked` | Followed (in-order only, M-2) |
| Wrong re-mint, seat map (jf8_items L1600-1637) | That row runs `verify --digest` against the minted and the right card | Followed |
| Bag step mk encode commands (PR 64 (9), PR 65) | `jf8_pr64_9_*` literal row (mk-cli via `sh -c` and in-process mk-codec, then `mr verify --keys`) | Followed |
| PR 63 (4)(a) bag-step own-seed route | `jf8_pr63_4a_*` | Text-only pin (the route's mk command is covered by the PR 64 (9) literal row) |
| PR 63 (4)(b) "`--keys @1=KEY`, KEY its plate or record" | `jf8_pr63_4b_create_missing_key_asks_for_plate_or_record` | Text-only pin (M-5) |
| Open-heir verify + export (PR 64 (2)) | `jf8_pr64_2_an_open_heirs_note_followed_literally_recovers_with_every_seat_tied` | Followed |
| Executor heir note (PR 64 (2)) | `jf8_pr64_2_*executor*` follow row | Followed |
| Sealed-heir bag label | — | Text-only pin (M-5) |
| PR 64 (5) label value | `jf8_pr64_5_*` | Followed |
| PR 64 (8) `md descriptor` command | `jf8_pr64_8_a_fully_keyed_card_*` | Conditional: runs only with md-cli present; skipped silently in CI (I-1) |
| PR 64 (11) sibling move step (2) | `jf8_pr64_11_the_sibling_move_step_2_takes_the_kit_values` | Followed (2 runs) |
| PR 64 (11) executor checklist `mr verify … THEIR_KIT_PLATES THEIR_KIT_SEAT_CHECKS` | `jf8_pr64_11_executor_line_takes_the_kit_values` | Text-only pin (M-5) |
| PR 64 (11) passphrase holder's `mr verify … THEIR_DEVICE_RECORD …` | `jf8_pr64_11_passphrase_holders_line_takes_the_kit_values` | Text-only pin (M-5) |
| PR 64 (12) sharing form / confirmed-by-seat line | `jf8_pr64_12_*` | Followed for the form; the confirmed-by-seat line is a pin |
| PR 64 (14) R8-15(b) "type it again" | `jf8_pr64_14_a_wrong_passphrase_that_a_given_card_disproves_leads_the_refusal` | Text-only pin for the remedy (M-5) |
| R8-1 plate lead (Part A) | `jf8_r8_1_*`, `jf8_a_r2_plate_lead_*` | Followed (the lead's plate is seated and verified) |
| R8-11 / PR 64 (7) new-set line past E_0 | `jf8_a_r2_current_open_row_past_slot_0_moves_to_a_new_set` | Followed (the new set mints) |
| R8-3 `member` recipe | `jf8_d_r8_3_*` | Text-only pin (M-5); hand-run OK |
| R8-8 mk mint offer | `jf8_d_r8_8_*` | Text-only pin (M-5) |
| R8-15(a) hot-parent lead | `jf8_d_r8_15a_*` | Followed |
| R8-17 `--keys-file` KEYS_FILE placeholder | `jf8_d_r8_17_*` | Followed (file read, plates split) |
| R8-23 open-spend note | `jf8_d_r8_23_*` | Followed at a hand-out tip (N-1) |
| R8-24 lead | `jf8_d_r8_24_*` | Followed |
| R8-25 re-export note | `jf8_d_r8_25_*` | Text-only pin (the export it names is the PR 64 (2) followed path) |
| R8-26 re-mint typed clause | `jf8_d_r8_26_remint_clause_names_seat_key_records_by_typed_number` | Followed (3 runs) |
| D r1 M-1 wrong-letter seat line, "card or copy" | `jf8_d_r1_m1_seat_line_wrong_letter_says_card_or_copy_and_both_followed` | Followed (both readings) |
| Part B advice-lens texts (`jf8_badv_*`) | `jf8_b_advice.rs` (mk-cli or in-process mk) | Followed |

## Build impact coverage

| Entry, item | Built | Rows (TRACE) | Non-vacuous |
|---|---|---|---|
| Round 7 (1), (5), (8) | None (spec says none) | — | — |
| Round 7 (2) quoted PATH; (7) | None, as built | `jf8_pr63_2_*` (7) | Yes |
| Round 7 (3) `REMINT_SHEET_KEYS` | Yes | `jf8_pr63_3_*` (3) | Yes |
| Round 7 (4) bag route / missing key | Yes | `jf8_pr63_4a_*` (2), `4b` (1) | Pins (M-5) |
| Round 7 (6) `ENDS_WITHIN_SCAN` | Yes | `jf8_pr63_6_*` (6) | Yes |
| Round 7 (9) (a), (b) | Yes | `jf8_pr63_9a_*` (3), `9b` (1) | Yes |
| Round 7 (10) (a)-(c) | Yes | `jf8_pr63_10a/b/c_*` (1/5/2) | Yes |
| Round 8 (1) `create` plate lead / re-mint note | Yes (Part A) | `jf8_r8_1_*`, `jf8_a_r2_*` | Yes |
| Round 8 (2) | Yes | `jf8_pr64_2_*` (11) | Yes |
| Round 8 (3), (4) `value_check` | Yes | `jf8_pr64_3_*` (5), `4` (9) | Yes |
| Round 8 (5) `ExtraPlate` label/placement | Yes | `jf8_pr64_5_*` (9) | Yes |
| Round 8 (6) `verify.rs` | Yes | `jf8_pr64_6_*` (3) | Yes |
| Round 8 (7) slot 0 past E_0 | Yes (Part A) | `jf8_r8_11_*`, `jf8_a_r2_*past_slot_0*` | Yes |
| Round 8 (8) `md_command` / `partial_md_note` | Yes | `jf8_pr64_8_*` (4) | The run row is conditional (I-1) |
| Round 8 (9) `bag_step` | Yes (Part B) | `jf8_pr64_9_*` (11) | Yes |
| Round 8 (10)-(14) | Yes | `jf8_pr64_10/11/12/13/14_*` (4/9/9/6/7) | Yes; text pins noted in M-5 |
| Round 8 (15) | None, as built | `b3n` nit rows | — |
| Round 8 (16) | None, as built | — | — |
| Bag fingerprint (1), card's FP | Yes | `jf8_pr64_9_mixed_md1_takes_the_cards_fingerprint`, `_fps_added_card_*`, `_md1_declared_zero_*`, `_nofp_card_*` | Yes; TRACE quote stale (M-1) |

**FIXLIST R8-1..R8-30.** Every item is either built or dispositioned in E58's Part D item table (about L13731):
- built: R8-3, 8, 9, 10, 15(a), 16, 17, 18, 20-27, 29;
- covered by PR 64 or Parts A/B: R8-1, 2, 4, 5, 6, 7, 11, 12, 13, 14, 15(b), 19;
- spec choice, not built: R8-28, R8-30.

None is dropped silently.

**TRACE integrity**
- The JF8 sections (L4810-5279) hold 192 rows for 192 test functions.
- The counts table (L5280-5309) sums: 2664 / 99 / 1060 / 125 / 524 / 226 / 215 / 415 / 14.
- `tests/all.rs` lists every new file.
- The only TRACE defect found is the stale quote in M-1.
