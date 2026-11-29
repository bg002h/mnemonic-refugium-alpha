**⚠ r2: 0C/5I/6M/1N**
Claude Sonnet 5.5 (claude-sonnet-5-5), medium effort

# Review r2: W1T spec, the r1 fold (SPEC_w1t_mr_sitting_tui.md @caf99a2e4, diff 1cbb2fa26..caf99a2e4)

Worktree /scratch/cache/review-w1t-r2 (detached caf99a2e4); builds in /scratch/cache/target-review-w1t-r2 (`cargo build --locked -p mr-cli -p mr-sitting`, cargo 1.85.0).

## Fold accounting
All 5 I, 6 M and 1 N below come from fold commit 2985714fc (Claude Opus 5.5, claude-opus-5-5, medium effort). 0 come from caf99a2e4 (Haiku transcription of STOP-r1-1; its texts are consistent: ST-W-01/01b, ST-CL-03, ST-END-05, ST-G-E19, W2-C-05 all carry the narrowed claim, and a grep of the spec finds no leftover "can spend" / "matches its seat" / "matches the seeds").

## Per r1 finding
- C-1 FIXED in substance. Step 3 (§T10.2), ST-CI-09, ST-W-08 and the narrowed texts hold: each text a holder sees after a pass claims only "each seat the hand-back gives a seed of this sitting holds that seed's key". The three rows refuse or fail the reviewer's signet case as designed (ST-CI-09 for `record_over_seat`; step 3 for `seat_swapped` and `seat_other_letter`). API cites resolve at c4778669f (chunked.rs:518 `decode_strings`, seating.rs:102 `SeatingCard::of`, :56 `letters`, :244 `paths()`, :254 `fingerprint`); a `--keys`-minted card carries the Fingerprints TLV (ran `mr decode`: "seat fingerprints (the Fingerprints TLV): @0 42f94ff7, @1 aadda893"). But two of the rows' expected texts are untrue (I-3 below) and step 3 has an undecided case (I-4).
- I-1 FIXED (§T19.1 both bullets: Q..Z is a usage error, exit 2; rows agree).
- I-2 FIXED (ST-END-11 (3)/(4), ST-END-02 with `<unchecked>`/`<wait>`; row added). Nit N-1 only.
- I-3 PARTLY: the Cards rule exists but mints a card `mr create` refuses for shapes c and hotq (I-1 below).
- I-4 FIXED (ST-HOT-06 words in the secret class, ST-T-11 fill, ST-HOT-02 rule, §T7.3 refusal rule, row). M-5 below.
- I-5 PARTLY: the rename is specified, but two renames have no failure semantics (I-2 below).
- I-6 FIXED (ST-CL-02 text as prescribed; §T19.3 item 6 carries the W2 side; row added).
- I-7 FIXED (gate check 12/13 pass; rows 3-23 agree with `ms_w1t_layout_80x24` and `ms_w1t_scroll_hint`).
- I-8 FIXED (word-start rule stated; row expects `seed, drawn, hand-checkable, hashed, coins, pills`; gate computes it).
- I-9 FIXED (row text as prescribed).
- I-10 FIXED (§T4 Up/Down moves over every row).
- I-11 PARTLY: the rule now stops the jump past an unfinished current row, but its "done" test has a gap (I-5 below).
- I-12 FIXED (item 14 adds no trace-runs line). Ran CI's trace job's four steps as printed: `test_trace_quote_check.py` exit 0 OK; `trace-quote-check.py` exit 0; `test_trace_runs_check.py` exit 0 OK; `trace-runs-check.py` exit 0 ("857 printed-command rows ... 0 new").
- I-13 FIXED (every name I sampled, 14 of them, exists in the tree; `tui.rs` has 0 `#[test]` at 1cbb2fa26 as stated).
- Skip's command run as printed (`printf '\n<parity_child.txt ROOT>\n\n\n\n' | mr-sitting child --network signet --letters B`): exit 0, prints a 24-word line (`business second salad ...`). Matches the record. The other printed commands (`mr-sitting practice`, `mr-sitting glossary`) cannot run: this tree has no such subcommand yet (`error: unrecognized subcommand`); they are build items.
- Gate: `spec-gate-w1t: 113 texts, 68 rows, 16 build items, 7 practice cases, 51/51 required tags; 0 miss(es)`.

## Important

### I-1 §T12.6 Cards rule mints cards `mr create` refuses in shapes c and hotq
Location: SPEC_w1t_mr_sitting_tui.md §T12.6 "Cards" paragraph (L709-L735 region: "with role `--role extra<j>=cosigner:<its letter>`"), with §T12.7's "a case `create` refuses is a build STOP".
Failure: shape c has the plan key C (bob, cosigner) and extra seat @0 (cosigner); hotq has dave (heir) and extras (cosigner). No role is the creator. I ran the rule as printed (extra 0's record at @0, a plan key at @1, `--preset none --height 1000000 --time 1900000000 --no-other-cards-on-these-paths`, `--role extra0=cosigner:O --role bob=cosigner:N`): `mr create` exit 1, `mr: no role is the creator: add --role NAME=creator:LETTERS, or, when --root or --root-letters lets ...`. Same with `dave=heir`. So the library generator STOPs on the c, hotq and one-seed cases and on every wide-check row card built by this rule on plan-c (`ms_w1t_wide_check_no_hot`, `_wrong_seat`, `_record_over_seat`, `_seat_other_letter`, `fail_then_*`, `skip_*`, `success_screen_plate_skipped`).
Fix text (Cards paragraph, after "with role ..."): "when no plan key of the shape has role `creator`, the extra seat of the least `<j>` takes `--role extra<j>=creator:<its letter>` instead of `cosigner`". Run: with `--role extra0=creator:O --role bob=cosigner:N` the same command exits 0; with `--role extra0=creator:O --role dave=heir:N` exits 0.

### I-2 §T7.4: two renames, no rule for the second failing after the first succeeded
Location: §T7.4 (L305-L316): "a rename that fails is ST-BK-06, the overlay stays, nothing is carried out ..." and the new "a rename of it [the I9] that fails is ST-BK-06 naming it, as above"; ST-BK-06 text "nothing is changed".
Failure: plan-c, fail, back, change C's passphrase, `y`. The hand-back is renamed to `.replaced-1`, then the I9 rename fails (read-only drive, a permission change). ST-BK-06 says "nothing is changed ... press y to try again", but the hand-back is already moved. `y` again: the hand-back rename now fails (the path is empty, ENOENT) so ST-BK-06 repeats for ever naming the hand-back; `n` keeps the old answer but leaves no hand-back at the path and a stale `result fail`. The text is untrue and the retry cannot succeed (an advice text the holder follows literally).
Fix text (§T7.4, replace "a rename of it that fails is ST-BK-06 naming it, as above" and add): "The two renames are made I9 first, then the hand-back; if the second fails, the first is renamed back (`renameat2(RENAME_NOREPLACE)`) before ST-BK-06 is shown, so ST-BK-06's "nothing is changed" is true; if that undo fails too, ST-BK-06 names both paths and `n` is the only key that continues." Add a row `ms_w1t_back_rename_fails_second` (read-only seam on the hand-back rename: ST-BK-06 naming it, the I9 at its path again).

### I-3 Rows `ms_w1t_wide_check_seat_other_letter` and `_record_over_seat` expect texts a run contradicts
Location: rows L996-L997 (§T16).
Failure: I minted the row's card (`wsh(sortedmulti(2,@0,@1))`, `--keys @0=<extra 0's record> @1=<M's record>`, `--seat-map O,M`, plus the creator role of I-1; signet) and ran `mr verify <card> --network signet --seeds "<C's words>" --keys ...` as §T10.2 builds the request.
- `seat_other_letter` (keys: @0's record only): output `warning: seed 1 (letter N, fp ede0849f) fills no seat of this card: not checked here` then `mr: no given seed fills a seat of this card or agrees with what fills it: a wrong seed, a wrong passphrase, or another card's seed? ...`, exit 1. The row says the failure is "`no seed and no plate given`, as review r1 ran it". That message appears only when some seed does fill a seat (I got it with a second seed that matched @0, `seeds` = extra 0's words and C's). With plan-c, `seeds` holds C alone, so the row's expected line is wrong and a RED/GREEN build fails it.
- `record_over_seat` (both records): exit 1 with the same "no given seed fills a seat" line, not "warn ... and exit 0" as the row's parenthesis says. The row's assertion (ST-CI-09, no run, no I9) is still right; the claim that without ST-CI-09 a `pass` would be written is not true for this fixture, so the row does not show the C-1 path (a seat filled only by a record while another seed passes). 
Fix text: row `seat_other_letter` expected: "the `fills no seat of this card` warning for seed 1, then `mr: no given seed fills a seat of this card or agrees with what fills it: ...`, exit 1"; row `record_over_seat`: delete the parenthesis "(Without the refusal ... exit 0 ...)" and say "no I9 is written (without ST-CI-09 the run would write one, `result fail` for this fixture)". To keep a row that covers the exit-0 path, add a fixture with two seed seats: plan-root-e (seats @0-@3 by seeds B,E,D,F) with I8 `record @2=<another key>` and a card whose @2 holds that record: ST-CI-09 naming `seat @2` and `Seed D`, and say its card form run would end `verify: passed, but seat @2 is only filled` (r1's own run on a two-seed case; I did not re-run it on root-e).

### I-4 Step 3 (i) undecided when the card has no seat @j (a card that drops a seat the hand-back fills)
Location: §T10.2 step 3 (i) "the card's seat @j has that key's letter, the fingerprint ... and its path" and "How (decided here)".
Failure: card minted from a hand-back with seats @0-@4 but only seats @0-@3 on the card (mr-gui dropped dave's @4 or minted a shorter template). The card form passes: a given seed whose letter no seat uses is only warned ("fills no seat of this card", seating.rs E50 option A), the other seats match. Step 3 (i) for `record @4` indexes `letters[4]`, `fingerprint(4)`, `paths()[4]` past the end: the spec does not say whether that is ST-W-08, a panic, or not checked ("the implementer must choose"). It is the same class as C-1 (a seed the card does not cover, certified).
Fix text (step 3, after (iii)): "(iv) a seat @j that (i) names and the card does not have is broken as (i) is". And in ST-W-08's text keep `<name>`. Add row `ms_w1t_wide_check_card_missing_seat` (plan-full.txt, card with seats @0-@3 only: ST-W-08 for `seat @4` naming dave's seed, ST-CL-04, I9 `result fail`).

### I-5 §T5.2's new "done" test counts a step row as not done while its sub-step is current
Location: §T5.2 (L195-L198): "the first row marked a space ... only when every row before it is done (marked `+`, or the current row once its answers are taken)".
Failure: at `> Seed C` / `>   random bits`, answers taken (not yet moved on). Rows before `passphrase` are `Seed C` (marked `>` by §T5.1's rule "`>` when one [sub-step] is current") and `random bits`. `Seed C` is neither `+` nor "the current row once its answers are taken" (its answers include the passphrase), so under the letter `passphrase` is not selectable, though the parenthesis ("going forward one row past the last done one is going on, as Enter does") says it should be. An implementer must choose (the 40-coins leg of the row is right either way).
Fix text: "...only when every row before it is done: marked `+`; the current row once its answers are taken; or a step row whose sub-steps before this row are done".

## Minor
- M-1 ST-W-08 for a (ii) break reads "the wallet card does not hold here the key the hand-back gives it (no key of this sitting)", but the hand-back gives that seat no key; give (ii) its own text (`seat @<j>: the wallet card holds a key here that no seed of this sitting gives, and no record line names it`) or reword.
- M-2 ST-END-07 (d) `<seats>`: a root none of whose grown seeds fills a seat prints "seats  above"; say the line is omitted (or has its own form) then.
- M-3 Row `ms_w1t_back_hot_words_kept`: "other 24 words whose child is taken" is not constructible from the row (the typed words are the child; a taken letter needs a search of 16 indices, ~64% to exist); name the fixture words or say the test searches.
- M-4 ST-CI-09 has no line-mode note (ST-CI-06 says its text ends at `writes the closing file again`); §T14 should say ST-CI-09 is shown with ST-W-L1 after it.
- M-5 `ms_w1t_wide_check_seat_swapped` expects "the card form's lines, whatever they end with ... not run": run it at build before folding, or assert only step 3's lines and ST-CL-04.
- M-6 ST-END-11 `<unchecked>` says "(their checks were skipped)" for one plate; "its check was skipped" when there is one; also (3) tells the holder to check the plate but not to keep it meanwhile ("keep every plate that passed its check ...; check <plate> ..."): add "and keep it until then".

## Nit
- N-1 Several folded lines in §T3.3, §T7.4, §T10.2 and the ST-CL-02 row are well over the file's 120 columns (mid-paragraph joins).

C / I / M / N: 0 / 5 / 6 / 1
