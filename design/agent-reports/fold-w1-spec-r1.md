**⚠ 1 Important: open product point (STOP-A below); the rest of the fold is done**

# Fold report: W1 spec r1, both loops, under B51

Author: Claude Sonnet 5.5 (claude-sonnet-5-5), agent type implementer, effort medium. 2026-11-15.
Worktree /scratch/cache/wt-mr-refugium-os, branch design/refugium-os. Start head 392029b72.
Commits: 47d6f68e3 (phase-0 loop), a005aa08f (B51 narrowing), a78c38620 (sitting loop). mr master untouched (4e927cc7).

## Closed findings (anchors are SPEC_mr_sitting.md section / row / text id)

Phase-0 loop (commit 47d6f68e3):
- I-3: §14.4 new row "hot search ... refused after the record check, exit 1, ST-RR-19"; §15 ST-RR-19 (architect's text); §14.7 exit-1 list; §14.8 map; §21 item 16; row `ms_rr_hot_search_refused`.
- I-4: §14.2 "on a tie, the lowest-numbered item below"; `ms_rr_record_holds_together` tie case (form b).
- I-5: §19 B49 list, the `G_RS_REHEARSAL_BASE` sentence (reviewer's text; `fj3_kits.rs`@4e927cc7 L355, L388-394, L590-597 checked by the gate); §23 and the gate header no longer claim the builder judges it; `w1-bi-20` updated.
- I-8: row `ms_rr_remint_grown_passphrase` (reviewer's text, EXACT), §14.8 maps it to ST-RR-17, ST-RR-18, ST-C-15.
- Minors M-1..M-8 and Nits N-1..N-3: FOLLOWUPS `w1-spec-r1p-m1..m8, n1..n3` (deferred-minor, each with an owning phase). M-9: `w1-spec-r1p-m9`, closed-by-B51.

B51 commit (a005aa08f), architect Q1 "What changes under (b3)" applied:
- §8.4 (creator's own grown key only), §8.5 Found line, §10 both bullets, §5 `hot-key` line, §11.2 step 3 (ST-PL-16), §12.3 hot, ST-PP-05 ("from root <n>'s plate"), row `ms_sit_grown_passphrase` on key B, §22 STOP-11 recorded RULED B51 (outcome b), STOP-10 marked "stands", §14.4 B29 paragraph gains the sentence that a sitting never writes such a seed. The W2 note is in STOP-11.
- Each moot finding checked:
  - Phase-0 I-1 (heir plate check): closed. An heir's grown seed has no passphrase (§8.4, §10), so `verify --seeds` derives it bare; §14.4's sentence says J1p's heir D only tests `create`'s mechanism.
  - Phase-0 I-2 (creator's rehearsal of an heir's passphrase): closed. Only the creator's own key has one, and she runs the rehearsal; STOP-10 (a) is now true.
  - Phase-0 I-6 (ST-C-08 "can" spend): closed. The only passphrased grown seed is the creator's own, which she types.
  - Phase-0 I-7 (four hot "no passphrase" texts): closed. The phone wallet seed has none (§8.5).
  - Sitting I-11 and the architect's N-1: closed by §8.5, §5 and §11.2/§12.3.
  - None failed to close, so no STOP on this.

Sitting loop (commit a78c38620):
- I-1: §9.5 (bits 19-255 in `PUBLISHED_TEST_TAILS`), row `ms_sit_published_drawn` (15 `T` + K10's 237-flip `spec coins vector`), `ms_fixtures_not_published`, §21 item 2 withdrawn. FOLLOWUPS `w1-bi-02` withdrawn.
- I-2: §8.3 new paragraph; §16 Q35-Q37 (root.rs@4e927cc7 L68, L72, L76).
- I-3: §13.1 `From` enum and `run_with_input`; §21 item 3; row `ms_root_dice_hand_equals_coins`.
- I-4: §2.1 (`parse_cli`, `card_out_of_variadics` to lib.rs), §7.1, §21 items 3, 8; row `ms_closing_i8_parse`.
- I-5: ST-CL-01, ST-CL-02 (three `<source>` forms); row `ms_sit_closing_later_no_plate`.
- I-6: §12.2 letter A branch; row `ms_verify_hot_letter_a`.
- I-7: §2.1 and §3.3 item 1 (worker first), §13.3 (strip ST-HARD-01); row `ms_start_hardening_real`.
- I-8: §3.3 item 7 "`sit` and `verify` only"; §13.1 and §13.2 sentence (architect's corrected text).
- I-9: ST-V-07 (reviewer's text, with `--hot`), row `ms_verify_ambiguous` second run.
- I-10: §4.3 item 2, ST-PLAN-27, row `ms_plan_grown_letter_a`.
- Minors M1..M16, Nits N1..N3: FOLLOWUPS `w1-spec-r1s-m1..m16, n1..n3`; the architect's `parse_cli` OnceLock Minor: `w1-spec-r1a-m1`.
- Owed-to-build lines: `w1-bi-21` (phase 0), `w1-bi-22` (B51), `w1-bi-23` (sitting), and edits to `w1-bi-02, 03, 04, 08, 10, 16, 20`.

## Machine checks run

`scripts/spec-gate-mr-sitting.sh` gained checks 11 (phase-0 loop), 12 (B51), 13 (sitting loop); header comment says what each does not cover.

GREEN, final tree (a78c38620):
    TRACE rows: 139
    phase 0: 19 ST-RR texts, 18 ms_rr rows, §14.6 rows 17, I2 fields read 8, not read 8, hot block 4, §5 fields 18
    B48: 8 rows, 5 changed spans checked
    B49: 15 texts, 17 changed spans, 6 rows checked
    fold r1 (phase-0 loop): ST-RR-19, tie rule, G_RS_REHEARSAL_BASE sentence, re-mint row checked
    B51: §8.4, §8.5, §10, §5, §11.2, §12.3, ST-PP-05, row ms_sit_grown_passphrase, STOP-10/11, §14.4 checked
    fold r1 (sitting loop): I-1 … I-10 texts, ST-PLAN-27/ST-V-07/ST-CL-01/02, rows, shipped facts checked
    vectors: §9.6 equals sitting_vectors.py output
    RESULT: PASS (0 misses)

RED, planted fault, one per check (a temp copy of the spec, gate run with it as argument):
    check 11: `--hot-parent-fp` read `--hot-parent-fpx` in ST-RR-19
    MISS: fold r1 I-3: flag --hot-parent-fpx of ST-RR-19 not in create.rs@4e927cc7
    RESULT: FAIL (1 misses)
    check 12: §8.5 "asked no passphrase and has none" read "asked its own passphrase"
    MISS: fold r1: B51 §8.5: 'Found: ST-HOT-04. The phone wallet seed is asked no passphrase and has' not found
    RESULT: FAIL (1 misses)
    check 13: ST-V-07 put back to "run again with --root <n> or --key A to say which"
    MISS: sitting: old text still present: 'run again with --root <n> or --key A to say which'
    MISS: sitting: ST-V-07 does not read as ruled
    RESULT: FAIL (2 misses)

Rows that cannot run at 4e927cc7 (`create --root-record`, `mr-sitting` and `mr child`'s new prompt do not exist there): every new or changed row, namely ms_rr_hot_search_refused, ms_rr_remint_grown_passphrase, ms_rr_record_holds_together (tie case), ms_sit_grown_passphrase, ms_sit_published_drawn, ms_plan_grown_letter_a, ms_start_hardening_real, ms_closing_i8_parse, ms_sit_closing_later_no_plate, ms_verify_hot_letter_a, ms_root_dice_hand_equals_coins, ms_verify_ambiguous. Shipped-fact preconditions the gate did run: `prlimit --memlock=8388608 true` exit 0; K10 `spec coins vector` is 237 flips with tail `0aaa…`; `parse_cli`, `card_out_of_variadics`, `record_order` exist at 4e927cc7.

## STOPs (question, options, recommendation; I continued around each)

- STOP-A (Important): sitting I-3's `run_with_input` is "split out of `run` after its prompt read", but `run` prints the `none` warning and HISTORY_OFF_LINE before the prompt. A dice-hand root then omits both, so its stderr cannot equal a coins run's "after ST-R-01" as the row says. Options: (a) `mr-sitting root --from dice-hand` prints those two lines itself before ST-R-01, using the same constants; (b) the split is placed before them and ST-R-01 follows; (c) as written, and the parity row compares from the passphrase prompt on. Recommend (a). The row and §13.1 are written to the reviewer's literal text.
- STOP-B: three rows the reviewers asked for gave no name; I used `ms_root_dice_hand_equals_coins` (I-3), `ms_closing_i8_parse` (I-4), `ms_sit_closing_later_no_plate` (I-5). `ms_start_hardening_real`'s command (`--network signet --letters B,D`, the §9.6 root coins) is my fill of "runs `root`". Recommend keeping these; confirm or rename.
- STOP-C: the architect's §10 instruction "first bullet ends '…, but the seeds the second bullet exempts'" does not read at the bullet's end; I put the clause after "every seed made or read in the session". Confirm.
- STOP-D: the architect's "plan-full stdin loses D's and the phone seed's passphrase lines": the spec holds no plan-full stdin list (rows say "empty passphrases"), so nothing was removed. If a stdin list is wanted, say where.

## Not covered by the gate
That any new row's command passes; that `run_with_input` can be split; that every other spec mention of a grown seed's passphrase agrees with B51 (§4.3 item 4 still says a key A "goes on" with ST-PLAN-W1, while item 2 now refuses a grown key A: item 2 comes first, not reworded); the toolkit manual lockstep for ST-RR-19 (`w1-spec-r1p-m4` covers the manual's text lists); that any wording is right.

Model: Claude Sonnet 5.5 (claude-sonnet-5-5).

C / I / M / N: 0 / 1 / 2 / 0
