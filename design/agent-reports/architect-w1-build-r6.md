**⚠ Important 1 (S26-1, parity refusal row dropped; fix ruled and run)**
architect claude-opus-5-5: 63 answered (8 Q1 rulings, 55 readings); 0 prior rulings changed

# Architect (Claude Opus 5.5, claude-opus-5-5): W1 build resume 6, S18-S31 pre-rulings

Head e2fbe3b8e (mr build/w1-sitting). Copy /scratch/cache/arch-w1-r6 (detached). Logs /scratch/cache/arch-w1-r6-logs/.
Baseline: spec gate on e2fbe3b8e `RESULT: PASS (0 misses)`.

## Working notes (appended as found)
- 06:16 builder at 569d43df6 (S17 GREEN); "Readings (Resume 6)" L211-219: 5 readings, "Rows waiting: none". Ruled in Q2 below.
- Scan notes: K9 HotChildExhaustedAll cannot arise (hot-floor 15 is ST-FILE-09, §4.3 item 6; search_above returns it only at
  floor 15). §6 L416-417 already says `HOT SEED <L>` "with its own letter" (the child's), §11.1 L641 reads `<L>` (parent letter in
  ST-NAME-05): aligned to `<C>`. FileError's Display is the reason without `line <n>: ` (mr-codec sitting/mod.rs L12-27).
  parentage.rs@4e927cc7 L303-330: the form asks `ask_secret` only (twice when hot-parent-passphrase yes; once more if L fills no seat).

## Q1. S18-S31 scan: what a builder would still choose, ruled (E-SIT-35 … E-SIT-42)

Method: every S18-S26 row of plan §3 (L304-350) and its §18.2 Expected cell, the plan's row definitions (L413-446), the spec
sections the steps build (§3.7, §5, §7, §8.5-§8.7, §9.2, §11, §12, §13, §15, §21 item 15) with E-SIT-1..34, and the shipped
code the texts come from (K9 `error.rs@4e927cc7` L1388-1420, `history.rs` L660-694 `search_above`, `api.rs` L253-262,
`app/verify/parentage.rs` L299-330, mr `main.rs` L413-431). No ruling changes built code (S1-S17), so no RED row is owed now;
each ruled text is owned by its step's rows (TSV owners). Patch L-cites below are the patched spec.

**S18/S19, the phone wallet seed. E-SIT-35 (§8.5 L555-560, §11.1 L688, ST-HOT-02 L1239).**
- ST-HOT-02 is one line: K9's `Display` text (no `mr: `), then ` Try <the other length> words? (y/n)`; another answer: ST-UI-02,
  then the whole line again. Asked once a session: after `y`, a refusal at the other length is ST-HOT-03 alone (no second K9
  text: its "try the other length" would be false); a find is ST-HOT-04 at the other length. `HotChildExhaustedAll` cannot
  occur (`hot-floor 15` is ST-FILE-09, §4.3 item 6; `search_above` returns it only at floor 15).
- ST-HOT-06 takes ST-BR-02, -03, -04 only (E-SIT-23's order), each then ST-HOT-06 again; an ms1 string is ST-BR-02 like any
  other non-word (its first group is word 1); no ST-BR-05 … ST-BR-10 (ST-HOT-08 checks the letter; a 12-word child asks no
  ST-BR-08: row `ms_sit_hot_brought_12_words` expects ST-HOT-04 at once).
- The plate title is `HOT SEED <C>`, the child's own letter: §6 L416-417 already said "with its own letter" and rows
  `ms_verify_hot_match`/`_letter_a` use `<C>`; §11.1's `<L>` sat beside ST-NAME-05's parent `<L>` and would be misread.
- Decided already, no text: line-mode screen names (§15 last paragraph: ST-HOT-09, else ST-HOT-06, else ST-HOT-04/-02);
  E-SIT-25's words screen; ST-PL-10's cover (ST-NAME-05, E-SIT-19); no passphrase prompt at the hot plate (§11.2 step 3).

**S20/S21, the closing check. E-SIT-37 (§8.7 L574-583, ST-CI-01 L1269).**
- ST-CL-01: ASCII case folded, ends cut; other: ST-CL-01 again, no ST-UI-02 (as E-SIT-18).
- I8 refusal order at each `ready`: ST-CI-01 (unreadable, §4.1/§7.1 grammar), ST-CI-02 (header, first differing of plan-id,
  plan-sha256, network), ST-CI-03 (`--passphrase` or `--passphrase=…` anywhere), ST-CI-04 (no adjacent `--seeds`,
  `SEEDS_YOU_HOLD`; K14 prints `--seeds "SEEDS_YOU_HOLD"`, hotrun.rs L1311), ST-CI-05 (`parse_cli`), ST-CI-02 `network`.
  ST-CI-01's reason = the ST-FILE text after `<path> ` (`line <n>: ` included; `FileError`'s `Display` lacks it).
- "Show its lines": what `mr verify` prints, in its order (Io stderr lines, `report.printed()` both streams, then
  `mr: <message>`), all on stderr (`sit` has no stdout). Prompts print nothing: `ask_secret` (the only question parentage.rs
  asks) gets seed L's passphrase from RAM each time; any other question, end of input. ST-CL-03 iff exit 0.

**S22/S23, `verify`. E-SIT-38 (§12.2 L746-750, §3.7 L213-214, §15 L1346-1347).**
- Order: candidates first (none: ST-V-06 even with a selector), then a selector not among them (ST-V-05), then several and no
  selector (ST-V-07). Passphrases after that, for the one block compared: root ST-PL-15 (ST-NAME-01) and ST-PL-16 (ST-NAME-04)
  per grown key §10 asks; key ST-PL-15 (ST-NAME-02, or ST-NAME-04 for a creator's own grown key); phone wallet seed none.
- Line mode: ST-V-01 unnamed. TUI: no ST-UI-03 ("Ctrl-C stops the session and wipes its plates file" is false in `verify`),
  Ctrl-C is ST-V-09, and ST-V-02 … ST-V-09 print after the restore (else the alternate screen's exit erases the result).

**S24/S25, the TUI. E-SIT-36, E-SIT-39, E-SIT-40, E-SIT-41 (§3.7 L199-214, §9.2 L608-621).**
- E-SIT-36: E-SIT-33's rule made a closed list: add ST-HOT-03, ST-HOT-04 (`hot <L>`'s screen has no answer at all), ST-PL-04,
  ST-PL-05, ST-PL-06 (step 3 restarts its screen, E-SIT-19). ST-HB-W1 … ST-END-01 is one unnamed screen (no clear, no wait),
  so ST-CL-03/04 stay in view under ST-END-01 with no extra Enter.
- E-SIT-39: a screen = `ESC[2J ESC[H`, its ST-NAME (if any), the texts line mode prints for it without the prefix, answers
  where typed (a passphrase shows nothing), multi-line answers kept until the input ends, the input line, ST-UI-03. Backspace
  never crosses a line end. No paging. Before §3.3 step 7 everything is line mode; ST-RAM-01 heads the start screen; a
  re-test is its own unnamed screen; mid-TUI E texts are screen lines; run-ending texts (and the last wipe's ST-HARD-02,
  which the restore's `ESC[2J ESC[3J` would erase) print after the restore.
- E-SIT-40: the live dice screen = ST-NAME, ST-D-01 (no line suffix), ST-D-02 in place (`bits: 0 of <N>; last rolls:` at
  first), one status line (ST-D-04 at N, ST-D-05 after a digit then, ST-D-03, ST-D-06; cleared by the next counted or removed
  roll), ST-UI-03. Space and mouse reports change nothing. A §9.5 refusal after Enter clears the rolls and is the status line.
- E-SIT-41: ST-PL-17 shows when the words screen opens (§11.2 step 1 lists it; a hidden start would need a new hint text), `b`
  toggles, Enter goes on, other keys nothing; roots too. The form had no source for bits no roll made, so: `from letter <L>
  and rolls 1-<last>` (word 1), `from letter A and the mask` / `from the mask and rolls 1-<last>` (a root's words 1-2),
  `from rolls <first>-<last> and the checksum` (word 24).

**S26-S29.** Nothing open: ST-C-02 is §15's text in K16's place (`error.rs@4e927cc7` L625-630); the matrix names and inputs
are plan L470-476 (STOP-6 (d), ruled); goldens S28 are counted. The preflight's failure message is CI-visible only (the
builder's). **S30/S31. E-SIT-42 (§21 item 15).** The page follows `44-mk-cli.md`'s form (`# … reference`, `## <sub>`,
`### Synopsis`, `### Flags`), one fixed paragraph (exact text in the patch), `### What it asks` from a closed list of 34
`sit` ids + 3 `verify` + ST-R-01, `## Exit codes` = §3.2. ST-C-02's manual span (45-mr.md, toolkit master L7607) is §15's.
S31 is a pin: nothing to rule.

Not changed, flagged for Brian (wording; WORDING_REVIEW row, not this fold): ST-V-04's phone form says "a wrong passphrase …
(2) check the passphrase", but the phone wallet seed has none and `verify` asks none (§8.5, B51). Suggested text:
`this plate has letter <L>; the phone wallet seed does not match it: another set's seed. Next: (1) type the plate again from the steel`.

FOLD-READY: Q1

## Q2. Builder readings (Resume 6), build report L211-219 at 569d43df6

- R6-1 empty root draws block (white space only): the prompt again, no text. **CONFIRMED**: §9.5 "Empty input (the prompt
  again)"; built at session.rs L395-398 (569d43df6).
- R6-2 a root's coins upper-cased; refusal = `public_text` of K3's error, no `mr: `; dice-hand's refusal = `dice_hand_coins`'s
  message; no TOSS_RULE again after a root pills refusal. **CONFIRMED**: §9.1, E-SIT-31 ("K3's error text with no `mr: `");
  `dice_hand_coins` (rootchild.rs L56-101) prints ST-D-16/-07/-08 with N 237 and `RootDrawsNotMixed`, §13.1's order (E-SIT-13/14).
  TOSS_RULE: a root's pills input is one part, and E-SIT-31's "the prompt again" is Q37's line; a tie with reprinting it,
  ruled for the smaller output (as E-SIT-22's refused part). Nit, not ruled now: 237 equal bits from mixed rolls 1 and 5 get
  the coins wording of `root_from_draws`, as `mr-sitting root --from dice-hand` does (§13.1 B52: every line after the rolls is
  `--from coins`'s); harmless and odds about 2^-237.
- R6-3 `bip85::grown` failing is an `expect` (internal error). **CONFIRMED**: no spec text; the walk-2b window cannot run out
  in practice; the panic hook wipes (§3.5).
- R6-4 ST-PL-13's screen runs the re-test and writes no I3; the previous `plates` stays until the next plate. **CONFIRMED**:
  E-SIT-25 "no I3"; the stale payload is an already-checked plate's (secret handling only: never gates; not filed, the next
  plate or the end wipe replaces it).
- R6-5 a non-creator grown key's own plate check asks no passphrase and compares with the empty one. **CONFIRMED**: §11.2 step 3
  ("a grown key §10 gives none … no passphrase prompt"), §8.4.

### Q2 check 06:36: builder at 7f91405e8 (S18 RED 611a7463c, S19 GREEN), build report L225-246
S19 was built before this fold; its code (session.rs@7f91405e8 L456-597) already matches E-SIT-35: ST-HOT-02 is
`{e} Try {other} words? (y/n)`, repeated whole after ST-UI-02 (L585-586, `ask_yn_screen` L472-485); a refusal at the other
length returns `None`, so ST-HOT-03 alone (L590-593, L529-531); the plate is `HOT SEED <C>` with `m.letter` the child's (L275-277, L533). No code change from E-SIT-35.
- S18-1 hot rows pass `--closing-in/--closing-out` and answer `later` before the end's Enter (read by ST-END-01 until S21).
  **CONFIRMED** (§3.1: the flags are required with a `hot` block; after S21 the same line is ST-CL-01's `later`).
- S18-2 line mode: the step-5 screen starts `<ST-NAME-05>: ` + ST-HOT-04/-02/-09. **CONFIRMED** (§15 last paragraph).
- S18-3 ms1 at ST-HOT-06 is ST-BR-02 `word 1`. **CONFIRMED** = E-SIT-35.
- S18-4 `ms_sit_hot_other_length` computes child 15's freedom. **CONFIRMED** (§18.2 L1559's own "else ST-HOT-03").
- S19-1 the person in ST-HOT-05/-06/-09 and ST-NAME-05 is `hot-holder`. **CONFIRMED** (§4.2 `hot-holder`; ST-PLAN-20 makes it the
  parent's person).
- S19-2 taken = `hot-taken` ∪ every made key's letter. **CONFIRMED** (= §8.5's set; roots are no keys); now through E-SIT-43.
- S19-3 ST-HOT-04 named only when it starts the screen. **CONFIRMED** (§15 last paragraph; E-SIT-19's "not named again").
- S19-4 ST-HOT-02's repeat after ST-UI-02 is unnamed. **CONFIRMED** (= E-SIT-35, the whole line).
- **Row waiting: `ms_sit_hot_taken_read_letters`, the signature of `hot::taken`. RULED, E-SIT-43**: in
  `crates/mr-sitting/src/hot.rs`, `pub fn taken(plan: &Plan, read: &[char]) -> BTreeSet<u8>`: nibbles (`A` = 0 … `P` = 15, the
  type `history::search_above` takes), the plan's `hot-taken` ∪ the letter of every `key <L>` block ∪ `read` (the letters read
  for its `key ?` blocks). `Session::taken` calls it with the brought keys' letters. Test (unit, `hot::tests`):
  `taken(&plan_full, &['K']) == {1, 2, 3, 10}`. Code change (fold): the test, then the scratch GREEN diff
  `/scratch/cache/arch-w1-r6-taken-green.diff` (hot.rs `taken`; session.rs `taken` body calls it), RED then GREEN.
  RED on 7f91405e8 + the test with `taken` an `unimplemented!()` stub (`/scratch/cache/arch-w1-r6-logs/taken-red.txt`,
  `cargo nextest run --locked -p mr-sitting -E 'test(/^hot::tests::/)'`): `FAIL … hot::tests::ms_sit_hot_taken_read_letters`,
  `panicked at crates/mr-sitting/src/hot.rs:14:5`, 1 run 1 failed.
  GREEN with the diff (`/scratch/cache/arch-w1-r6-logs/taken-green.txt`, whole `cargo nextest run --locked -p mr-sitting`):
  `95 tests run: 95 passed, 0 skipped` (the builder's 94 and this one); `cargo clippy --locked -p mr-sitting --all-targets
  -- -D warnings` exit 0.

### Fold of Q1 and the Q2 patch
- The coordinator folded Q1 as 086bbd022 (origin/build/w1-sitting), fixing two coverage-TSV quotes (L410, L590) that my
  edits of §11.1 (`HOT SEED <C>`) and ST-HOT-02's row had stranded: my pre-check covered only the 29 new rows, and my plan-gate
  run on the patched copy was killed before it ended (I had edited the copy under it). Own miss; caught by the fold's gate.
- Q2 delta (E-SIT-43 only): `/scratch/cache/arch-w1-r6-q2.patch` against 086bbd022: spec §8.5 (taken bullet), §18.2 row
  `ms_sit_hot_taken_read_letters` (Run and Expected cells), §20 E-SIT-43; TSV +1 row. `git apply --check` OK on a fresh
  086bbd022. Spec gate on the patched copy: `RESULT: PASS (0 misses)`. All 929 TSV quotes found in the patched spec (python
  check of the gate's rule 2 quote test: `misses 0`).

### Q2 check 07:08: builder resume 7 at 1398a044a (S20 RED 98b4b1b7e, S21 GREEN 4fb92a3c8, S21 fix 0b57dd961/1398a044a)
The builder read this report's draft E-SIT-37 before the fold and built to it; the fix pair brings ST-CL-01's cut to
"spaces and tabs" and the form's lines to every `printed()` line (closing.rs@1398a044a L181-188), as E-SIT-37 says.
- S20-1 `ms_sit_closing_later` on plan-full overlaps `_later_no_plate` (form (b)). **CONFIRMED** (plan-full is the only `hot`
  fixture with a plate-less parent; both expected cells hold).
- S20-2 `ms_sit_closing_ready_fail`: "I8 naming another seed's words" read as `--hot-parent-fp` naming key D's fingerprint.
  **CONFIRMED, plan text replaced** (the plan row is the defect: I8 holds no words, §7.1 keeps `SEEDS_YOU_HOLD` and `sit` fills
  it). Plan L431-432 now reads "with I8's `--hot-parent-fp` naming key D's fingerprint (I8 carries no words: `sit` fills
  `SEEDS_YOU_HOLD`)". Any exit other than 0 is ST-CL-04 and `result fail` (E-SIT-37), so the leg is sound.
- S20-3 no row puts a second hot-holder seed into the seeds value. **CONFIRMED as a gap, Minor** (FOLLOWUP for the coordinator,
  below): §7.1's "then those of every other plan key whose person is `hot-holder` and whose passphrase is empty" has no
  asserting leg; a miss there gives a false ST-CL-04 (safe side, no wrong PASS).
- S20-4 `_bad_command`'s I8 has `--seeds SEEDS_YOU_HOLD` and `--bogus`, so any order reaches ST-CI-05. **CONFIRMED**.
- S20 test argv for `mr create` (FOLLOWUPS `w1-spec-r3s-m1`): test-side, not holder text. **CONFIRMED** as the builder's.
- S21-1 ST-CL-01 cut and folded; ST-CI-01 `line <n>: <reason>`. **CONFIRMED** = E-SIT-37 (after 1398a044a).
- S21-2 ST-CL-02's `<source>`: (b) a creator's grown parent, (a) a parent with its own plate, else (c). **CONFIRMED** (ST-CL-02's
  row; a brought parent with ST-PL-12 `y` has its own plate, `n` is (c)).
- S21-3 "show its lines" without seed-print lines: **REPLACED by the builder's own fix 1398a044a** (every `printed()` line, the
  seed-print channel's included, as E-SIT-37). Seed-print lines on the offline screen are secret handling only: never gates.
- S21-4 I8 header `network` and the command's `--network` both ST-CI-02 `network`. **CONFIRMED** = E-SIT-37's order.

### Q2 check 07:21: builder resume 8 at cf04decbe (S21 re-check 0b57dd961/1398a044a, S22 RED 797758cd8)
- R8 re-check: S18/S19 match E-SIT-35, S21 brought to E-SIT-37 (RED in `ms_sit_closing_bad_files`: a no-break space before
  `ready` gives ST-CL-01 again). **CONFIRMED**; the withdrawn S21-3 reading stays withdrawn.
- S22-1 `ms_verify_ambiguous` on a real two-root plan-none2 session (root 2's coins = root 1's with the last flip toggled).
  **CONFIRMED** (the row asks root 1's words to match both roots' masks; `letters none` twice gives that).
- S22-2 `ms_verify_hot_letter_a` picks the first A-lettered child in the test and sets `hot-floor <i-1>`. **CONFIRMED** (the row
  says "chosen in the test"; the floor makes `search_above` land on it).
- S22-3 `ms_verify_writes_nothing` snapshots names, sizes and mtimes. **CONFIRMED** (B38; a write moves at least one).
- S22-4 `ms_handback_pairing` edits `bob` to `bab` in the plan copy. **CONFIRMED** (one byte changed, as §18.2 asks).
- **Row waiting: `ms_verify_grown_mismatch`. RULED, E-SIT-44 (row replaced).** The builder is right: its key B is the creator's
  own grown key, which has no plate (§11.1) and is no candidate (§12.3, E-SIT-27), so B's words give ST-V-06. The row was put
  on B by review r3 I-1 (review-w1-sitting-r3.md L32-39) to keep B51 (no passphrase for D); E-SIT-27 came later and made it
  unrunnable. E-SIT-27 stands: `verify` on a block with no plate would print "its title must read "SEED B"" for a plate that
  does not exist. ST-V-04's grown `<regrow>` ("engraves and checks a fresh plate, and destroys this one") is about a grown key
  that has a plate, so the row moves to key D (carol, heir), whose only possible mismatch is another seed D:
  Run: plan-root I2 of the session with root passphrase `r` (key B passphrase `x`), the words of `bip85::grown(root 1's master with no
  passphrase, coin 1, letter D)`, no selector. Expected: ST-V-04 grown form for key D (`key D (carol, heir)`, `<regrow>` naming
  root 1); no passphrase prompt; no ST-V-03; exit 1.
  Test: `/scratch/cache/arch-w1-r6-grown-test.patch` (appends `ms_verify_grown_mismatch` to `tests/verify.rs`, using
  `sit_roots::{root_session, grown}`; `git apply --check` OK on 797758cd8's tree). RED on 797758cd8
  (`/scratch/cache/arch-w1-r6-logs/grown-red.txt`, `cargo nextest run --locked -p mr-sitting -E
  'test(/^verify::ms_verify_grown_mismatch$/)'`): the sit setup exits 0, then `Run { code: 101, … mr: internal error (a bug) at
  crates/mr-sitting/src/sit.rs:272 …}` (the `verify (S23)` stub); `1 test run: 0 passed, 1 failed`. GREEN is S23's.
  For the coordinator: FOLLOWUPS `w1-bi-24` says the row runs "on key B"; it now runs on key D (E-SIT-44); the B half of
  w1-bi-24 (`ms_sit_plate_wrong_passphrase`) is unchanged.

### Q2 check 07:45: builder at da86453e6 (S23 GREEN bd586153d, S24 RED da86453e6)
S23 readings (Resume 8):
- (1) an empty block at ST-V-01 is ST-BR-03 `this has 0`, then ST-V-01. **CONFIRMED**: §12.1 gives ST-V-01 §8.2's refusals and
  one parser (`brought::parse`) serves both; §9.5's "the prompt again" is about draws.
- (2) ST-V-07 with 3+ candidates `a, b or c`. **CONFIRMED** (ST-V-07's own "joined by ", " and a final " or "").
- (3) root candidates by `seeds::mask_of` on 32-byte plates only. **CONFIRMED** (§9: every root is 24 words).
- (4) the hot candidate's letter from I2's `hot` word 1 (`seeds::word1_letter`). **CONFIRMED** (§12.2 "from its word 1").
- (5) a key compared at I2's record paths; ST-NAME-04 and a prompt only for a grown key §10 asks. **CONFIRMED** (§12.3, E-SIT-38).
- (6) end of input at the logger's ST-UI-01 goes on. **CONFIRMED** (E-SIT-12).
- (7) no network re-test before ST-V-01. **CONFIRMED** (§8.6's re-test is before `sit`'s secret screens; ST-V-01 shows none).
S24 readings (Resume 9):
- (1) Enter `\r`, Backspace `\x7f`, Ctrl-C `\x03`. **CONFIRMED, and widened (no erratum, code only)**: the TUI also takes `\n` as
  Enter and `\x08` as Backspace, since terminals send either; the rows send the common ones.
- (2) rows read the screen through `Term` ("line 1" = first row after `ESC[2J ESC[H`). **CONFIRMED** (E-SIT-39's clear).
- (3) the start screen ends with ST-UI-03; no `*` or passphrase byte on screen. **CONFIRMED** (E-SIT-39, §3.7).
- (4) ST-PL-17 lines `word 1: <bits> from letter C and rolls 1-4`, `word 2: … from rolls 4 (2nd bit)-6`, `word 24: … from rolls
  125 (2nd bit)-126 and the checksum`, no padding. **CONFIRMED** = E-SIT-41.
- (5) Backspace after the stop gives `bits: 250 of 252`. **CONFIRMED** (§9.2 "before and after stop").

### Q2 check 08:10: builder at ef82c3c59 (S25 GREEN)
- (1) whole redraw `ESC[H ESC[J` after the first `ESC[2J ESC[H`. **CONFIRMED** (same screen, E-SIT-39).
- (2) a multi-line answer's lines leave the screen when its input ends. **CONFIRMED**; E-SIT-39's sentence was two-way ("each
  answer stays … and each line of a multi-line answer stays until the input ends") and now reads: a one-line answer stays
  where it was typed (a passphrase's as an empty row); the lines of a multi-line answer stay until its input ends, then leave
  the screen (typed words leave the screen sooner; no holder step).
- (3) a one-line answer stays as a row, a hidden one empty. **CONFIRMED** (same sentence).
- (4) ST-PL-12's repeat after ST-UI-02 unnamed in line mode too. **CONFIRMED** (§15 last paragraph lists ST-PL-12 and "a prompt
  repeated after … ST-UI-02 … is not named again"; the old prefix was the defect).
- (5) ST-BR-06's hold skipped when ST-BR-08 follows. **CONFIRMED** (E-SIT-33: the screen's last answer is then after it).
- (6) `\r`/`\n`, `0x7f`/`0x08`, a bare ESC or control sequence discarded. **CONFIRMED** (= the S24-1 widening).
- (7) after a refusal of the draws the status line is its text. **CONFIRMED** = E-SIT-40.
- (8) the start screen's answer leaves an empty row. **CONFIRMED** (= (3)).
- Not rowed (builder's list: the holds, ST-HB-W2's retry screen, the closing check on the end screen, `verify`'s TUI, a root's
  live dice and ST-PL-17 `the mask`, the signal and panic restores). Open for the coordinator, not ruled here: whether S25 gets
  pty rows for the two with a result at stake, `verify`'s TUI (ST-V-02/ST-V-04 must be on the terminal after the restore) and a
  root's ST-PL-17 (`from letter A and the mask`). No row was given to them by the spec or plan; the whole-diff review should
  weigh it.

## Patches and gates
- Q1: `/scratch/cache/arch-w1-r6.patch` on e2fbe3b8e (folded by the coordinator as 086bbd022, with its two TSV quote fixes).
  Spec gate on my patched copy: `RESULT: PASS (0 misses)`.
- Q2: `/scratch/cache/arch-w1-r6-q2.patch` on 086bbd022 (origin/build/w1-sitting at fold time): E-SIT-43 (§8.5 taken bullet,
  row `ms_sit_hot_taken_read_letters`), E-SIT-44 (row `ms_verify_grown_mismatch`), E-SIT-39's answer sentence reworded, plan
  L431-432 (`ms_sit_closing_ready_fail`'s I8), §20 three entries, TSV +2 rows. `git apply --check` OK on a fresh 086bbd022.
  The row keeps "key B passphrase `x`", which the spec gate's fold-r3 check 16 (spec-gate L471-482) pins; a first wording
  without it failed that check (`RESULT: FAIL (1 misses)`), fixed. Spec gate on the patched copy: `RESULT: PASS (0 misses)`.
  TSV quotes (gate rule 2's test, run alone): 930 rows, 0 misses.
- Plan gate, plan mode, 086bbd022 (`/scratch/cache/arch-w1-r6-logs/plan-base2.txt`): `RESULT: FAIL (18 misses; 928 coverage
  rows; 112 spec rows; 148 plan rows; 17 filters; mode plan)` = 11 FILTER now-counts of built steps + 7 OWNED ids resolved
  (build progress). Q2 with E-SIT-43 only (`plan-q2.txt`): `RESULT: FAIL (18 misses; 929 coverage rows; …)`, sorted MISS
  lines identical (`diff` empty: no new miss).
- Final Q2 copy (E-SIT-43, -44, E-SIT-39 wording, plan L431-432; `plan-q2b.txt`): `RESULT: FAIL (18 misses; 930 coverage rows;
  112 spec rows; 148 plan rows; 17 filters; mode plan)`; sorted MISS lines identical to 086bbd022's (`diff` empty): no new miss.

### Q2 check 08:31: builder at aae12fe45 (S26 RED), build report "Readings (Resume 10, S26)"
- (1) `as_sitting` adds `--network main` where a run has none and `--letters B,D` to every `child` run without letters, and
  leaves `w14s3_child_no_card_usage` out because "`mr-sitting child` requires `--letters`". **REPLACED (code change, test
  side).** `mr-sitting child` flattens `mr_cli::child::ChildArgs` (main.rs@aae12fe45 L144-151), whose `--letters` is optional
  ("default: with card, the letters the plate names", child.rs L38-44). Run: `mr-sitting child --network signet` (empty
  stdin, unshare) reads the root and exits 1 with `mr: root 1 is not a 24-word English root …`, as `mr --network signet
  child` does: nothing requires the flag. Adding it changes every `child` refused run that relies on the default letters and
  drops a row §13.3 lists ("every refusal row … one parity case each"). Rule: `as_sitting` adds `--network main` only; the row
  is listed, its recorded run `child --network signet`, stdin ROOT5 (w14s3's `flips(5)` root, `--letters none`) and four empty
  lines, exit 2 (SPEC_w14_stage3_root.md `w14s3_gate_none_nocard_usage`).
  Scratch (git archive of aae12fe45, `/scratch/cache/arch-w1-r6-s26`): RED, the row added with the builder's `as_sitting`
  (`/scratch/cache/arch-w1-r6-logs/nocard-red.txt`): `FAIL … parity::ms_parity_refusals_w14s3_child_no_card_usage`,
  `w14s3_child_no_card_usage run 0 (recorded exit 2): no longer refused` (the added `--letters B,D` grows B and D, exit 0).
  GREEN with the `--letters` lines removed (`parity-green.txt`, `cargo nextest run --locked -p mr-sitting -E
  'test(/^parity::/)'`): `69 tests run: 69 passed, 118 skipped` (the builder's 68 and this row; the other 27 refusal rows and
  the 4 child cases pass unnormalised). Whole change for the builder: `/scratch/cache/arch-w1-r6-parity-fix.diff` (parity.rs,
  parity_refusals.list, the fixture's new ROW block with ROOT5 broken by ` zzz ` as the file's other roots).
- (2) `ms_parity_child_*` inputs (FX1's root and J1 card, main). **CONFIRMED** (plan L473 names the cases; main because the
  card is).
- (3) matrix stdin = draws, empty line, two empty passphrases; the §9.6 dice-hand rolls as `--from dice`. **CONFIRMED** (plan
  L471-472).
- (4) `PARITY PREFLIGHT FAILED: …`. **CONFIRMED** (CI-visible only).
- (5) recorded runs carry mr-cli's existing test roots on main. **CONFIRMED**: §13.3's matrix requires `main`; they are the
  repo's published test vectors (no funds), not new seeds; RULES' "signet only" is about new test seeds.
- fi2_scan fix (`ROOT_WORDS` behind ` zzz ` breaks). **CONFIRMED** (test data only; flagged by the builder for the review).
- E-SIT-44's row on the S23-built code: the test patch applied to aae12fe45's tree (`/scratch/cache/arch-w1-r6-s26`),
  `cargo nextest run --locked -p mr-sitting -E 'test(/^verify::/)'` (`grown-green.txt`): `14 tests run: 14 passed` (the
  builder's 13 and this row). So the fold is the test alone; S23's code already gives ST-V-04's grown form for key D.

## Stop
Stopped at about 150k context after the S26 readings (08:43; builder at aae12fe45, next S27). Q1 is complete and folded;
every reading recorded up to S26 is ruled. S27-S31 readings, if any, need a fresh dispatch.

## What the fold applies (code; RED then GREEN, own commits)
1. E-SIT-43: `hot::taken` + `hot::tests::ms_sit_hot_taken_read_letters` (`/scratch/cache/arch-w1-r6-taken-green.diff`; the test
   is in the RED shown above with `taken` stubbed).
2. E-SIT-44: `ms_verify_grown_mismatch` (`/scratch/cache/arch-w1-r6-grown-test.patch`), TRACE row from the patched §18.2 row.
3. S26-1: parity `as_sitting` without `--letters`, row `w14s3_child_no_card_usage` listed (`/scratch/cache/arch-w1-r6-parity-fix.diff`).
4. Design: `/scratch/cache/arch-w1-r6-q2.patch` (spec, plan, TSV) on 086bbd022.

## FYI Brian (holder-visible wording ruled)
- `no free letter among seed B's children of this length: … Try 24 words? (y/n)` is asked once; a second miss prints only
  `no phone wallet in this sitting: the cold keys finish`.
- TUI: `press Enter to go on` also after the phone wallet line, `plate … checked: it matches` and `this is plate …`; the
  hand-back, the closing check and the end prompt share one screen; `verify`'s TUI drops `Ctrl-C stops the session and wipes
  its plates file` and prints its result after the full screen closes.
- Live dice: `bits: 0 of 252; last rolls:` at first. ST-PL-17: `word 1: <bits> from letter C and rolls 1-4`, a root's
  `from letter A and the mask`, `word 24: … and the checksum`.
- Manual page paragraph: `The offline program of a Refugium sitting: `sit` makes or reads a plan's seeds and checks their
  plates, `verify` checks one plate against the hand-back, and `root` and `child` do the jobs of `mr root` and `mr child`. Linux only.`
- WORDING_REVIEW suggestion, not changed: ST-V-04 says "a wrong passphrase … (2) check the passphrase" for blocks with no
  passphrase (the phone wallet seed, and a grown key with a plate such as key D, both asked none). Suggested phone form:
  `this plate has letter <L>; the phone wallet seed does not match it: another set's seed. Next: (1) type the plate again from the steel`.

## For the coordinator to file (not in the patch)
- FOLLOWUPS `w1-bi-24`: "run on key B" now holds for `ms_sit_plate_wrong_passphrase` only; `ms_verify_grown_mismatch` runs on
  key D (E-SIT-44).
- Minor: no row puts a second hot-holder seed with no passphrase into the closing check's seeds value (§7.1); a miss would
  give a false ST-CL-04 (safe side). Owner: W1 sitting build, a leg of `ms_sit_closing_ready_pass` on a fixture where the
  hot-holder holds two seeds.
- Open (coordinator or review): pty rows for `verify`'s TUI result after the restore and a root's ST-PL-17 `the mask`
  (S25 built both from the text, untested).
- Nit: in `sit`, a dice-hand root whose 237 bits are all equal from mixed rolls 1 and 5 gets `root_from_draws`'s coins
  wording (same as `mr-sitting root --from dice-hand`, §13.1 B52); odds about 2^-237.

## Essential files
- design/SPEC_mr_sitting.md (086bbd022 + q2 patch): L196-214 (§3.7 E-SIT-36/-38/-39), L546-563 (§8.5 E-SIT-35/-43),
  L577-586 (§8.7 E-SIT-37), L611-624 (§9.2 E-SIT-40/-41), L749-753 (§12.2 E-SIT-38), L1614 and L1629 (§18.2 rows
  `ms_sit_hot_taken_read_letters`, `ms_verify_grown_mismatch`), L1805-1815 (§20 E-SIT-35..44)
- /scratch/cache/arch-w1-r6-q2.patch; /scratch/cache/arch-w1-r6-taken-green.diff; /scratch/cache/arch-w1-r6-grown-test.patch;
  /scratch/cache/arch-w1-r6-parity-fix.diff
- crates/mr-sitting/tests/parity.rs@aae12fe45 L33-47 (`as_sitting`), L296-375 (refusal cases)
- crates/mr-sitting/src/session.rs@7f91405e8 L456-468 (`Session::taken`)

Counts: Q1 8 scan rulings (E-SIT-35..42, folded); Q2 55 readings ruled (50 CONFIRMED, 3 REPLACED: S20-2 plan text, S21-3 by
the builder's own fix, S26-1 code; 2 waiting rows RULED: E-SIT-43, E-SIT-44), 1 errata wording (E-SIT-39); 10 new errata
(E-SIT-35..44); 3 RED rows run (taken, grown_mismatch, no_card_usage: each fails as stated, then passes); 0 prior rulings
changed; Critical 0, Important 1 (S26-1: the parity suite dropped a §13.3 refusal row and altered the `child` refused runs),
Minor 1, Nit 1.
