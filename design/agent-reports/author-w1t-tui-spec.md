**⚠ 1 Important (I-1 below). Author: Claude Opus 5.5 (claude-opus-5-5).**

# Report: W1T spec author (mr-sitting TUI, practice mode, wider closing check)

Brief: coordinator `briefs/author-w1t-tui-spec.md`. Worktree `/scratch/cache/wt-mr-w1t-spec`, branch
`design/w1t-tui-spec` from `origin/build/w1-sitting` c4778669f. Spec commit a00ae1690 (pushed
`HEAD:refs/heads/design/w1t-tui-spec`, no PR). Rulings R1-R11 from the notes file, R12 from the coordinator's
mid-task message (Brian: "We also need to test. That a password entered differently each time is rejected as not
matching.").

## Per item of the brief

1. **`design/SPEC_w1t_mr_sitting_tui.md`** (delta over `SPEC_mr_sitting.md`): layout §T3 (banner row 1, rule,
   24-column step list, divider at column 26, body from column 28, key line at row H, practice footer up to 5 rows,
   overlays over the body; 80 x 24 minimum, ST-T-02 below it); keys §T4 (Esc = step list, Ctrl-G glossary, Ctrl-Q and
   Ctrl-C = the quit question, PgUp/PgDn scroll, `s` Skip, `c` change a kept secret; no letter is a navigation key);
   steps and states §T5 (marks `>` `+` `!` space; which rows are selectable); going back §T6-§T7 (kept answers, the
   stale table, events E1 words shown / E2 hand-back / E3 closing result, the cost set and its texts ST-BK-01 … 06,
   `.replaced-<k>` renames with `renameat2(RENAME_NOREPLACE)`); quitting §T8 (ST-Q-01/02; SIGTERM still stops at once);
   screens §T9 (ST-HARD-01 held for the Start screen: `w1-walk-hard-tui`; a refusal stays on screen: walk 14a);
   wider closing check §T10 (I8 gains `handback-sha256`, `card`, `record`; two `api::verify` runs: the card form with
   passphrase-free seeds in `seeds` and passphrased seeds' seats as records made again from RAM, then the parentage form
   for `hot` plans; the waiting screen polls every 500 ms; refusals ST-CI-06/07/08; closing paths optional for every
   plan with W2's default names; ST-START-08/09 withdrawn); I2 §T11 (`hot <L> <len> <i> <C>`, `practice yes`); practice
   §T12 (`mr-sitting practice [<case>] [--dir]`, fixed value `mr-sitting practice 1` and SHA-256 per seed label, the
   pre-fill of every method and answer, the banner and "changed", the footer ST-PF-01 … 21 with `<case tags>`, 7 cases
   and their plans, the case-file grammar, the generator, the 51-tag coverage rule, the e2e rows); glossary §T13 (21
   entries incl. `card`; verb and overlay); line mode §T14 (one-way; ST-W-L1). Texts §T15 (100 ids), TRACE §T16 (56
   rows), Tests that change §T17, Build impact §T18 (15 items).
2. **Cross-repo errata** §T19: (a) R6: W1 hot line, mr spec §5c `--hot-record <L>/<len>/<i>=<C>` beside the word form
   (kept, so no shipped command or test changes), mr-codec `split_value`/`word_letter`, texts ST-MR-01 … 03; (b) R10:
   `handback-sha256`; (c) W2 errata §T19.3 items 1-5 (R6, I8 for every plan, I8's new lines and atomic write, W2-C texts,
   R7 banner and mainnet refusal with proposed W2-PR-01/02 texts). rw not edited.
3. **Library**: keep `tui.rs`, no crate (§T2). Measured: ratatui 0.30.x needs Rust 1.86/1.88 (toolchain 1.85.0);
   0.29.0 resolves `lru v0.12.5` (RUSTSEC-2026-0002, unsound) and adds 26 crates not in `Cargo.lock` (32 with
   crossterm), incl. proc macros (probe crate, `cargo tree -e normal`); crossterm's input buffers cannot be wiped.
   Buffer wiping: §T2 (a)-(f).
4. **Gate**: `scripts/spec-gate-w1t.sh` (new; 11 checks in its header).

## Gate output

GREEN on a00ae1690: `spec-gate-w1t: 100 texts, 56 rows, 15 build items, 7 practice cases, 51/51 required tags; 0
miss(es)`, exit 0.

RED once, on a mutated copy (one ST id duplicated, case `full-2` dropped, a cite to Base:L99999, a numbering gap in
§T18, the word "gloss" in ST-CL-02, one vector digit changed, an unknown id ST-W-99): exit 1, 13 misses, among them
`MISS 1: ST-T-06 defined twice in §T15.1`, `MISS 5: Build impact items are [1, 2, 3, 4, 5, 7, 7, …]`, `MISS 8:
Base:L99999 … outside design/SPEC_mr_sitting.md (2044 lines)`, `MISS 9: root 1: d3562aadd6… is not d3562aadd5…`, and
six `MISS 10: required tag not covered` (`check-wrong:key`, `method:root:1`, `mismatch:grown-emergency`,
`pair:hot-parent:grown-creator:no`, `pair:root+grown-creator:no/no`, `pair:root+grown-emergency:no/yes`).

## Rulings against the base spec (one line each; the spec's §T1 has the detail)

- R1: contradicts base §3.7 (one-way TUI, Ctrl-C stops, ST-UI-03, one closing screen); replaced by §T3-§T9.
- R2: contradicts base §8.7 and ST-CL-01 (`ready`/`later`); replaced by §T10.3.
- R3: contradicts base ST-CL-01, ST-CL-02, ST-END-02, ST-END-04 ("the card"); rewritten texts, glossary `card`.
- R4: contradicts base ST-CL-01 (phone-only why); ST-W-01 is the draft (STOP-T1).
- R5: contradicts base §7.1, §8.1 step 8, §8.7, §3.1, ST-START-08/09; replaced by §T10.
- R6: contradicts base §5 (L409, L424-425), §12.2 (L776), mr spec §5c (L19308-19312), W2 L486; §T11.1, §T19.1.
- R7: no base text; new §T12, I2 `practice` line, W2 errata.
- R8: no base text; §T12.3.
- R9: no base text; §T12.2, §T12.6, §T12.7.
- R10: contradicts base §7.1's grammar; §T10.1, ST-CI-06.
- R11: no base text; §T12.5, ST-PF-….
- R12: no base text (ST-PP-04, ST-PL-08 unchanged); §T12.6 cases with `mismatch yes` for all six kinds and `check
  wrong-passphrase` on a root and a key plate; tags `mismatch:<K>`, `check-wrong:<root|key>`; row `ms_w1t_practice_e2e`.

## STOPs (spec written to the recommendation)

- STOP-T1: R4's "they are never written to disk" is untrue when `mlockall` fails (swap). Recommend "mr-sitting writes
  them to no file". Written: the draft verbatim.
- STOP-T2: going back past the closing result (I9) is not among R1's events. Recommend treating it like the hand-back
  (rename, check again). Written so.
- STOP-T3: the going-back confirmation comes at going back (R1's words), so its cost happens even if nothing is then
  changed; the alternative is to confirm only on a change. Recommend as written.

## Findings

- **I-1 (Important, design risk for R5).** The wider check gives each passphrased seed's seats to `mr verify`'s card
  form as records made again from the seed and passphrase in RAM (the card form takes no passphrase; no `mr` change).
  On a card whose seat carries no fingerprint entry, mr reports such a seat "only filled" (mr spec "untied seat"), exit
  0, so for that seat the check proves less than for a seed in `--seeds` (no letter check). The spec counts "passed,
  but …" as a pass and shows its lines (§T10.2); whether mr-gui's cards always carry fingerprint entries is not checked
  here (§T21). If they do not, the alternative is an mr change letting the card form take `--passphrase <n>=` for any
  seed (the library field `VerifyRequest::passphrase` exists, parentage form only). The build's
  `ms_w1t_wide_check_passphrased` row decides it; a reviewer should weigh it.
- Not a finding, noted: practice seeds are published but not added to K10's `PUBLISHED_TEST_TAILS` (so a holder could in
  principle type practice draws into a real sitting); kept out to avoid an exception path in the refusal code.

## What the gate does not cover

As §T21: wording and decisions; that the layout fits every text; TRACE achievability (notably `mr create` minting each
practice case's card and the card form on untied seats, I-1); W2 line numbers beyond resolving; short labels and fills
under 20 characters; the toolkit manual; completeness of the base texts this delta should change (the author's
reading of base §3.7, §5, §7, §8, §15, §18).

## Left for the controller

- Coordinator catalog: a row for `spec-gate-w1t.sh` was appended to `scripts/catalog/mnemonic-refugium.tsv` and
  `scripts/scripts-catalog.py --write` regenerated `scripts/INDEX.md` and `scripts/README.md` in the coordinator
  worktree, uncommitted (another repo; the controller commits it).
- FOLLOWUPS: §T18's 15 items become `owed-to-build` lines when the build is planned; `w1-walk-glossary` and
  `w1-walk-hard-tui` are owned by Build impact 11 and 7.

Counts: 0 Critical / 1 Important / 0 Minor / 0 Nit; 3 STOPs.

## Fold 1 (Claude Opus 5.5, claude-opus-5-5; spec commit 046930f2e)

Brian's rulings on STOP-T1..T3 (2026-11-18) and the author's I-1, folded into the spec as draft 2.

- STOP-T1 ("Never written to disk if memory lock succeeded, writes them to no file if lock failed"): the waiting
  screen now has ST-W-01 (the draft verbatim, shown when `mlockall` succeeded) and ST-W-01b (the clause "mr-sitting
  writes them to no file", shown when it failed) in §T10.3, §T15.1. New row `ms_w1t_wait_text_lock`;
  `ms_w1t_waiting_goes_on` now pins the lock to succeed.
- STOP-T2 ("lock with a loud and detailed success message"): new §T5.3. Once ST-CL-06 is printed, every row before
  `End` is marked `=` and cannot be selected; Enter on a locked row shows ST-T-13 on the key line. ST-BK-05, E3 and
  the closing-result rename are removed. A pass ends on the success screen (§T9.5, ST-END-05 to ST-END-12). It shows
  a reverse-video banner, then one line per seat saying what was proved (seats filled by a record are "not proved
  here"), one line per root, the files and their paths (hand-back, `.replaced-<k>` files, I8, I9, the plates file),
  the four next steps in order, and a line saying the steps are locked. Line mode prints the same lines, except the
  lock line. The lock follows a written result whatever it is (as the brief words it). A fail shows ST-END-01 with
  the rows locked. New rows `ms_w1t_locked_after_result` and `ms_w1t_success_screen`, which replace
  `ms_w1t_back_closing_result_replaced`. `ms_w1t_end_texts` was updated.
- STOP-T3 ("Only when an answer changes"): in §T6, going to a row never asks. In §T7.3, the confirmation comes only
  when a changed answer is about to be taken (defined per answer kind) and its cost set is not empty. A per-row table
  says which edits count and what each one costs: ST-BK-02 for words already shown, ST-BK-03 for a plate made in
  this sitting, ST-BK-04 for a written hand-back. `n` wipes the new answer and keeps the old one. A method change
  counts only together with its new draws. A plate's re-check counts only when its result changes. ST-BK-01, ST-BK-03
  and ST-BK-06 were reworded, and §T7.1 and §T7.4 adjusted. New row `ms_w1t_back_browse_free`. Rows
  `ms_w1t_back_words_shown_confirm`, `_root_pass_grown_words` and `_handback_replaced` were rewritten.
- I-1, decided in §T19.4 (with Build impact 16): not every seat can be proved as draft 1 wanted. mr-gui's Mint
  request sets neither chain flag (rw `create/run.rs@2fede9e` L159-210). Its cards therefore carry the Fingerprints
  TLV (`create.rs` L1710-1712) but never the Pubkeys TLV (`create.rs` L3272-3275, `chainrun.rs` L484-487). A seat
  filled by a record is untied on such a card (`seating.rs` L1687-1698), so a passphrased seed given as records would
  only be reported "only filled". The fix is the smallest one, in the library only: `api::verify`'s card form reads
  `VerifyRequest::passphrase` as `create` reads `--passphrase`. It uses the shipped refusals (exit 1) plus `create`'s
  no-seeds text verbatim. The CLI, its texts and the manual are unchanged, and `mr-m11-passphrase-prompt` stays open.
  §T10.2 now gives passphrased seeds as `seeds` plus `passphrase`, and `keys` carries only I8's records. There is a
  mr spec §7 erratum sentence, and new row `ms_w1t_verify_card_passphrase`. `ms_w1t_wide_check_passphrased` now
  expects `verify: passed`. This finding comes from reading the code; it was not run.

For the reviewer: the success screen's wording, ST-T-13 and the reworded ST-BK texts are this fold's own words, owed
to the wording walk. Locking after a failed result is the literal reading of "once the closing check's result file is
written". It removes the in-session retry that draft 1 offered. After a fail, ST-END-02's `failed` next step sends the
holder to mr-gui.

Gate: `spec-gate-w1t: 109 texts, 60 rows, 16 build items, 7 practice cases, 51/51 required tags; 0 miss(es)`.

## Fold 2 (Claude Sonnet 5.5, claude-sonnet-5-5; spec commit 5386542a0)

Brian's T2b ruling, "Lock only on a pass".

- §T5.3 now locks only after a passing run (ST-CL-06 of a pass, then ST-CL-03). A fail locks nothing. §T9.5, §T10.2,
  §T10.3, §T14 and §T20 follow. After a fail the waiting screen stays open: run lines, ST-CL-06, ST-CL-04 (the
  reason), new ST-W-07 ("fix it in mr-gui"). It polls again with the last-read memory kept, and a new accepted
  closing file clears the old run's lines and runs again. Line mode prints ST-W-07 (line-mode ending), then ST-W-L1.
- Result-file rule (decided here): every run writes I9 to the closing-out path and replaces the run before it
  (atomic write, E-SIT-46); one file, the last run's; no numbering.
- Texts: ST-W-07 new; ST-T-13 and ST-END-12 now say "the wallet check passed" (ST-T-13 64 characters).
- Rows: `ms_w1t_locked_after_result` (lock begins at the pass), new `ms_w1t_fail_then_retry`, and
  `ms_w1t_wide_check_wrong_seat` and `ms_w1t_end_texts` adapted (their fail leg no longer reaches End unless Skip).
- For the reviewer, a consistency reading I made, not in the ruling: Skip after a fail keeps that run's `result fail`
  file, and End shows ST-END-01 with `failed` and without ST-CL-02 (ST-CL-02 says "skipped", which would contradict the
  file). Brian may rule otherwise.

Gate: `spec-gate-w1t: 110 texts, 61 rows, 16 build items, 7 practice cases, 51/51 required tags; 0 miss(es)`.

## Fold r1 (Claude Opus 5.5, claude-opus-5-5; spec commit 2985714fc)

Review r1 (`design/agent-reports/review-w1t-spec-r1.md`, committed alone as 2fa07e7ff): 1C/13I/12M/1N. Every C and I
is folded. One STOP is open (below). "Given" means I applied the review's exact fix text. "Own" means I wrote the
text myself; the reason follows each.

- **C-1** (given, plus own detail). §T10.2 gains step 3, the seat map check, with the review's (i)-(iii) text. The
  pass rule is now "every run exits 0 and step 3 finds nothing". ST-W-08 uses the review's text, and the review's
  ST-CI-09 is in §T10.4 before ST-CI-07. Own details:
  - The API is `chunked::decode_strings` and then `SeatingCard::of` (its `letters`, `fingerprint(j)` and `paths()`;
    cited at c4778669f).
  - For `hot-seat`, the check takes the letter from `<C>`, the fingerprint from `hot-key` and the path from the
    plan's `hot-seat`.
  - ST-W-08 lines are printed in ascending `<j>`, after the runs' lines. A card that does not decode is left to the
    card form's failure.
  - ST-CI-09's text is mine, in ST-CI-07's pattern.

  What the success screen now claims:
  - ST-END-05 and ST-CL-03 say only "each seat the hand-back gives a seed of this sitting holds that seed's key".
    The old "those seeds can spend" is gone.
  - Form (a) stands, because step 3 tied that seat. Form (c) still says "not proved here".
  - Root form (d) now names the seats it is proved through.
  - §T9.5 says every seat has exactly one form.

  These rows now catch the review's signet case (a seat filled from another letter's typed record):
  - `ms_w1t_wide_check_record_over_seat`: I8 gives `record @1=<M>` for seat @1, which the hand-back gives seed C.
    ST-CI-09 refuses it, so no run is made and no I9 is written. This is the review's exact exit-0 path.
  - `ms_w1t_wide_check_seat_other_letter`: the same card, with the record line left out. The card form fails
    (`no seed and no plate given`, exit 1), and ST-W-08 flags `seat @1`.
  - `ms_w1t_wide_check_seat_swapped`: D's and E's keys swapped. Only step 3 catches this: two ST-W-08 lines, then
    `result fail`. The row does not depend on the card form's exit, which was not run.
- **I-1** (given, first option): in §T19.1, Q-Z is a usage error (exit 2) in both the spec bullet and the mr-codec
  bullet. The rows stay as they were.
- **I-2** (given): new text for ST-END-11 (3)/(4) and ST-END-02 (2)/(3), with the `<unchecked>`/`<wait>` clauses.
  Own: the `<PLATE list>` fill reuses ST-PL-02's `<PLATE>` form, in plate order, because that form already names
  plates for the holder. New row `ms_w1t_success_screen_plate_skipped`.
- **I-3** (given, plus own rule): §T12.6 gains a **Cards** paragraph with the review's template and extra-seat
  rule.
  - `<k>` = 2, because every shape has at least two seats. The review's "1 for one-seed" assumed one seat, but the
    c shape has two.
  - Hot-record uses the letter form. The hot wallet's name comes from the helper's stdin.
  - Extra letters are O, G, B, M (computed; gate check 15).
  - Clash rule: a clashing extra seat takes the label `extra <j> <t>` for the least t that clashes with nothing. A
    deterministic rule keeps the library reproducible, and the hotq child is known only at generation time.
  - The rule also mints the wide-check rows' cards. Base `ms_sit_closing_ready_pass` keeps its own template.
- **I-4** (given): the ST-HOT-06 words are a secret answer, with fill `the phone wallet words typed`. The ST-HOT-02
  re-entry rule is added, and so is the ST-HOT-07/08 "keeps the kept seed" rule. New row
  `ms_w1t_back_hot_words_kept`.
- **I-5** (given, plus own detail): §T7.4 renames the I9 alongside the hand-back, and ST-BK-05 uses the review's
  text. §T9.5 now keys on "an I9 is at the closing-out path". Own details:
  - ST-END-09 gets a new form (f) for the renamed I9. (b) only names hand-backs, so it could not carry it.
  - ST-END-01 `<closing>` and ST-END-04 `<check>` now key on the closing-out path.
  - ST-Q-02 `<check>` falls back to "not done" after the rename.

  New row `ms_w1t_fail_then_change`.
- **I-6** (given ST-CL-02 text). I took the review's first option, because the given text says the card check
  takes no passphrase: §T19.3 item 6, a W2 erratum. mr-gui's list carries `guard::passphrase_seed_lines`'s
  records-only step (guard.rs@c4778669f:L3377-3383). It needs no CLI or manual change. New row
  `ms_w1t_skip_passphrased`.
  - Skip's command, run as printed, on 1cbb2fa26's build (`cargo build --locked -p mr-cli -p mr-sitting`, cargo
    1.85.0): `printf '\n<parity_child.txt ROOT>\n\n\n\n' | target/debug/mr-sitting child --network signet
    --letters B` -> `exit 0`. It asked `the root's passphrase (empty for none; not shown):` and `the root's
    passphrase again:`, then printed `root fingerprint with this passphrase: 6e47ee8e; network signet, base index
    274124` and one 24-word line (`business second salad … truck`, 24 words, on stderr in line mode).
  - Without the leading Enter, the network warning's ST-UI-01 eats the root line and the run exits 1 (`root 1 is not
    a 24-word English root`). That is why row `ms_w1t_skip_regrow` and §T18 item 14 spell out the Enter.
- **I-7** (own choice of the review's options): body, step list and divider are now rows 3 to H-F, so rows 3-23 at
  80 x 24, which matches the existing rows. ST-PL-17 wraps with a 4-space indent and has left the list of lines
  that are not re-wrapped. `ms_w1t_wrap_body` now checks the 66-column word-24 line. The widths are computed: four
  words 50, ms1 49, ST-D-02 49. Gate checks 12 and 13 cover this.
- **I-8** (own rule): "occurs" means a word-start match after case folding, and `coins` is spelled "coin". I chose
  this because "seeds"/"seed's" should match `seed` and "discard" should not match `card`. The row now expects
  `seed`, `drawn`, `hand-checkable`, `hashed`, `coins`, `pills`. Gate check 14 computes the list.
- **I-9** (given): the row text is the review's.
- **I-10** (given): the §T4 Up/Down cell.
- **I-11** (given): the §T5.2 rule, plus the 40-coins leg in `ms_w1t_forward_limit`.
- **I-12** (given). §T18 item 14 now adds no trace-runs line. Instead, `ms_w1t_skip_regrow`, `_practice_list` and
  `_glossary_all` run their printed command.
  - CI's `trace` job, run here at the fold: `python3 scripts/test_trace_quote_check.py` -> exit 0 `OK`;
    `python3 scripts/trace-quote-check.py` -> exit 0 `4609 rows with a Quote column: 3938 quote spec text, 671 cite
    none; 191 rows with a quote the spec does not hold (193 pieces: 0 new, 193 allowlisted); 0 stale allowlist
    entries; 0 unparsed`; `python3 scripts/test_trace_runs_check.py` -> exit 0 `OK`; `python3
    scripts/trace-runs-check.py` -> exit 0 `857 printed-command rows (listed "printed"): 230 run a printed command,
    626 run nothing printed, 1 name a test not found; 627 misses: 0 new, 627 allowlisted; 0 stale allowlist entries;
    69 rows listed`.
  - `trace-runs-check.py` L246 reads `TRACE_mr_v0_1.md` only.
- **I-13** (given rule, plus own grep): I grepped `crates/mr-sitting/tests` and `crates/mr-codec/tests` at 1cbb2fa26,
  plus mr-cli's I2-reader test and the `src` unit tests. Patterns: `ready`/`later`, old ST-CL/ST-END/ST-START-08/09/
  ST-UI-03 texts and constants, `word1`, `handback::Hot {`, `closing::parse_i8`, `--closing-in`, Ctrl-C. I also took
  a transitive call graph from the session helpers (144 `#[test]` fns read).
  - §T17 now lists each test with its rule: 2 withdrawn, 4 closing, 20 rewritten-text, 4 word1->letter, 7 TUI, 33
    flow-only, and `ms_cli_args_and_version`. Three were read and found unchanged.
  - The review's rule is in, extended to "passes the hand-back".
  - Corrected: `src/tui.rs` has no unit tests. No mr-cli test holds the `--hot-record` usage reason or passes a
    one-letter value.
- **Gate**: `scripts/spec-gate-w1t.sh` has four new checks:
  - 12: §T3.3 rows vs `ms_w1t_layout_80x24`/`_scroll_hint`.
  - 13: widths of the lines that are not re-wrapped.
  - 14: glossary overlay order.
  - 15: extra seeds' letters.

  Each was RED once on 1cbb2fa26's spec (`bash scripts/spec-gate-w1t.sh <old spec>`, exit 1): `MISS 12:
  ms_w1t_layout_80x24 does not state the divider on rows 3-21 (§T3.3: rows 3 to H-F-2)`; `MISS 12: … taller than 19
  rows`; `MISS 13: ST-PL-17 is 66 columns, wider than the body's 53 at W = 80`; `MISS 14: ms_w1t_glossary_overlay
  lists ['hand-checkable', 'hashed', 'coins', 'pills']; §T13.3's rule gives ['seed', 'drawn', 'hand-checkable',
  'hashed', 'pills']`; `MISS 15: extra seeds' letters: spec None, computed ['O', 'G', 'B', 'M']`. Check 15 also
  went RED on a mutation (`O, G, B, N`). §T21 was updated.
  - GREEN: `spec-gate-w1t: 113 texts, 68 rows, 16 build items, 7 practice cases, 51/51 required tags; 0 miss(es)`.
  - The coordinator's catalog row (`scripts/catalog/mnemonic-refugium.tsv` L76, coordinator repo) should gain
    "body rows vs rows, not-re-wrapped widths, glossary overlay order, extra seeds' letters". I did not edit it: it
    is outside this repo and outside my brief.

**Minors.** Fixed inline:
- M-3: ST-PF-19 gets a changed-run form (ST-PF-21).
- M-4: §T10.2 now names base §7.2's replaced sentence.
- M-7: §3.1 gains `glossary`; §3.2 now says "all six".
- M-10: W2 errata item 3 is conditioned on a `hot` block.
- M-11: the root holder's emergency key is named in §T7.2.
- M-12: `check` drives ST-PL-16 on the root's plate.
- N-1: "two passphrases typed differently".

Left for FOLLOWUPS (`deferred-minor`, owner W1T build):
- M-1: ST-W-01b/01 vs the plates file and tmpfs pages. This is ruled wording, so it goes to the wording walk.
- M-2: ST-PR-01/02 are cut at 80 columns.
- M-5: no `hot-seat` fixture or row (`ms_w1t_wide_check_hot_seat`).
- M-6: ST-CL-07 on the waiting screen (Enter, the poll while a write is pending).
- M-8: ST-G-E11's coin flips for a root.
- M-9: no text or exit code when the default practice folder cannot be created.

**STOP (open; recorded, not chosen).**
- **STOP-r1-1 ("can spend" outside the success screen).** C-1 narrowed the success screen, ST-CL-03 and ST-END-05 to
  what a pass proves. The same claim stands in three other texts:
  - ST-W-01 and ST-W-01b (R4's ruled draft, verbatim): "proving that those seeds can spend from this wallet".
  - ST-G-E19 (my glossary text): "proving that those seeds can spend from the wallet".
  - W2-C-05 (§T19.3 item 4, mr-gui): "every seed of the sitting matches its seat on the wallet card".

  A pass proves that each seat the hand-back gives a sitting seed holds that seed's key. It does not prove that
  those seeds can spend: a seat filled from a typed record, or a threshold the sitting's seeds do not meet, leaves
  that open. Options:
  - (a) Narrow all three to ST-CL-03's new wording.
  - (b) Narrow ST-G-E19 and W2-C-05 only, and leave R4's ruled draft for the wording walk.
  - (c) Keep all as they are.

  Recommendation: (b) now and (a) at the wording walk. The waiting screen's sentence is Brian's own text.

Commands: `bash scripts/spec-gate-w1t.sh` (above); the four trace commands (above); the `mr-sitting child` runs
(above); `cargo build --locked -p mr-cli -p mr-sitting`.

## Fold r2 (Claude Sonnet 5.5, claude-sonnet-5-5)

Fold commit "W1T fold r2: I-1..I-5"; gate: `spec-gate-w1t: 113 texts, 71 rows, 16 build items, 7 practice cases, 51/51 required tags; 0 miss(es)`.

- I-1: applied as given (§T12.6 Cards, the creator-role clause). Run: `mr create` (signet, 2-seat card, throwaway seeds)
  with `--role extra0=cosigner:O --role bob=cosigner:M` exit 1 `no role is the creator`; with `extra0=creator:O` and
  `bob=cosigner:M` exit 0; with `extra0=creator:O` and `dave=heir:M` exit 0.
- I-2: applied as given (§T7.4 two-rename order, undo, both-paths case; row `ms_w1t_back_rename_fails_second`). The row's
  cells are own text (the report names only "read-only seam on the hand-back rename: ST-BK-06 naming it, the I9 at its
  path again").
- I-3: applied as given for both rows. Ran `mr verify <card> --network signet --seeds "<C words>" --keys ...`: with
  `@0` only: `warning: seed 1 (letter C, fp d6221a0d) fills no seat of this card: not checked here; ...` then `mr: no
  given seed fills a seat of this card or agrees with what fills it: a wrong seed, a wrong passphrase, or another
  card's seed? ...`, exit 1; with both records the same, exit 1. Two-seed card (seeds = extra 0's words, `--keys
  @0 @1`) ends `verify: passed, but seat @1 is only filled: ...`, exit 0. The added root-e row
  `ms_w1t_wide_check_record_over_seat_only_filled` is own text for its cells (report gives fixture and ST-CI-09 words);
  not run on root-e (no plan-root-e hand-back exists yet), only on the two-seed case.
- I-4: applied as given (step 3 (iv); row `ms_w1t_wide_check_card_missing_seat`, cells own text from the report's
  parenthesis). ST-W-08's text unchanged (`<name>` kept).
- I-5: applied as given (§T5.2 wording).
- M-6: fixed inline (ST-END-11 `<unchecked>`; ST-END-02 inherits "as ST-END-11's"); the `<it/them>` and `<its check
  was/their checks were>` placeholders are own text.
- Minors left (deferred-minor, owner W1T build): M-1 (ST-W-08 (ii) text: needs a new text in the gate's set), M-2
  (ST-END-07 (d) empty `<seats>`: a choice between omit and own form), M-3 (`back_hot_words_kept` fixture words), M-4
  (ST-CI-09 line-mode note: ST-W-L1 order not stated by the report), M-5 (seat_swapped expected lines: run at build).
- Nit left: N-1 (lines over 120 columns in §T3.3, §T7.4, §T10.2, ST-CL-02 row; the touched §T7.4 and §T10.2 lines are
  also long).
- STOPs: none.

## Fold r3 (Claude Sonnet 5.5, claude-sonnet-5-5; fold commit 4cd2ff7a2)

Review: `design/agent-reports/review-w1t-spec-r3.md`. Gate: `spec-gate-w1t: 114 texts, 72 rows, 16 build items, 7 practice cases, 51/51 required tags; 0 miss(es)`.
- I-1: applied as given (§T8 paragraph; row `ms_w1t_quit_after_replaced` added). Own text: the fill of `<path>.replaced-<k>` in `<replaced>`
  (every hand-back file this session renamed, ascending by `<k>`, joined by `, `); the report said "listing each file" without a join form.
  No ST id was added for the `<replaced>` clause (kept in §T8 as the report gives it).
- I-2: applied as given (ST-BK-06b in §T15.1, §T7.4 sentence, second leg of `ms_w1t_back_rename_fails_second`). Own text: the leg's
  input cell "the same, with the undo seam (the I9's rename back) also read-only".
- I-3: applied as given (ST-PR-11 ends "(line mode: type skip)"; line-mode leg added to `ms_w1t_practice_changed_banner`).
- I-4: not touched (architect).
- Fixed inline: M-1 (§T10.2 step 3 fail-closed sentence), M-2 (ST-END-04 `<check>` fail clause; own text taken from the report), N-1 (Status line names folds r2 and r3).
- Commands run: `bash scripts/spec-gate-w1t.sh` only. All new/amended rows are owed-to-build: `practice`/`glossary` and the seams do not exist in this tree; nothing faked.
- Minors left (deferred-minor, owner W1T build): M-3 (ST-END-04 "take it to mr-gui to make the wallet card" stale after ST-CL-03: changing the text is a wording choice).
- STOPs: none.
