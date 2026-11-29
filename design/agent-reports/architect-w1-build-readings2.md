architect claude-opus-5-5: 18 answered; 0 prior rulings changed

# Architect: W1 build readings 18-28 and the S14-S31 scan (Claude Opus 5.5, claude-opus-5-5), 2026-11-18

Inputs: mr `build/w1-sitting` at 9070a4fdc (clone `/scratch/cache/arch-w1r2-clone`, target `/scratch/cache/arch-w1r2-target`),
`design/agent-reports/build-w1-sitting.md` L102-121, spec `design/SPEC_mr_sitting.md`, plan `design/PLAN_w1_sitting.md`, the
predecessor's ruling `design/agent-reports/architect-w1-build-readings.md` (same shape). Patch `/scratch/cache/arch-w1-readings2.patch`
(spec, plan, coverage TSV only). New errata: E-SIT-17 … E-SIT-29. E-SIT-1..16 stand, and so do Brian's rulings. Nothing here is Brian's alone.

RED rows: scratch tests in the clone (commit `scratch: architect RED rows`), then a scratch fix (`scratch: architect fixes`;
diff `/scratch/cache/arch-w1r2-scratch-fix.diff`). On 9070a4fdc (`/scratch/cache/arch-w1r2-red.txt`): `3 tests run: 0 passed, 3 failed`.
- `ms_sit_stop_at_end_prompt`: left `…hb is kept; the plates file is wiped; the closing check was not run`, right `…is wiped`.
- `ms_sit_check_screen_named`: no line `Seed C (bob, cosigner): check plate SEED C: …`. The test also pins the layout of E-SIT-17
  (`Seed C (bob, cosigner)` alone, then ` 1 cash       2 dog        3 negative   4 stem`). The code already prints that layout.
- `ms_sit_plates_write_failure`: RAM folder on a tmpfs with `nr_inodes=3` inside `unshare -rnm`. `plates.tmp` fails with ENOSPC,
  and stderr still shows ST-PL-01 (`engrave plate SEED C now from the plates file …`) with no warning.
With the scratch fix, the whole `-p mr-sitting` suite (`/scratch/cache/arch-w1r2-green.txt`) gives `60 tests run: 60 passed, 0 skipped`
(57 old tests and 3 new).

## Answers, build readings 18-28

18. **CONFIRM, E-SIT-17 (layout).** §11.2 step 1 gains the layout as built (session.rs L515-535). The words go row by row, four
    to a line. Each is `{:>2} {:<8}`, with two spaces between columns and trailing spaces cut. The ms1 string follows on one line,
    in groups of 4 joined by one space. Line mode prints the ST-NAME on a line of its own, because no T text starts this screen.
    "Four columns" (L631) allows either order. Neither mr nor the spec has an earlier grid to match (no `{:>2}` and no `chunks(4)`
    in mr-cli or mr-codec src). Row-major order is the order the numbers are read and typed. No code change.
19. **CONFIRM, REPLACE in part, E-SIT-17 (screens).** L1244 prefixed "every T text that starts a screen" but never said which
    screens exist. The S25 TUI needs the same list to know where it clears, so a closed list is given (§15, after L1245):
    - The method question and the draws are one screen: ST-M-01 starts it and the draws prompt follows unnamed. This matches the code.
    - The passphrase screen keeps L1245's example.
    - Each check is a screen of its own, because §11.2 step 2 says "`y`: the screen is cleared".
    - A step that is entered again starts its screen again. A prompt repeated after a refusal is not named.
    REPLACE: ST-PL-03 is now named. Code: session.rs L429-431 becomes `"{name}: check plate {title}: …"`, with the name taken
    from `made[plates[i].key]`. Row `ms_sit_check_screen_named` (S14 addendum). RED and GREEN shown above.
20. **CONFIRM, E-SIT-18.** §11.2 step 5 gains: any other answer to ST-PL-09 (case folded, ends trimmed) asks ST-PL-09 again,
    with no ST-UI-02. ST-UI-02 says "answer y or n", which is wrong for an a/e/s question. ST-CL-01's rule (L536) is the same
    kind. This is built at session.rs L461-484. No code change.
21. **CONFIRM for a key, ruled for the rest, E-SIT-19.** `<the keys it covers>`:
    - a key's plate: its ST-NAME-02 (as built, L468);
    - the phone wallet seed's plate: ST-NAME-05;
    - a root's plate: `<ST-NAME-01> and every seed grown from it (<L>, <L'> …)`.
    The root form covers the blocks that §5 L392-394 lets the plate cover. A list of ST-NAME-04 names would hold commas inside
    commas. Built at S17 and S19 (rows `ms_sit_root_skip_covers` and `ms_sit_transcript_hot`). No change now.
22. **CONFIRM.** §11.2 orders step 3 (ST-PL-03, "then its passphrase(s)") before step 4 ("Compare (the plate's identity first …)").
    Only a typed plate that §8.2 refuses skips the passphrase (L636-637). The case where asking first wastes typing is rare: a
    plate with a valid checksum that is not the expected one. No text, no change.
23. **REPLACE, E-SIT-20.** CONFIRM the split. Up to ST-HB-W1, ST-HB-W2's wait included, the stop prints ST-END-03, because I2 is
    not written yet. After it, the stop prints ST-END-04. But ST-END-04's clause "the closing check was not run" is false at
    ST-END-01 and for any plan with no `hot` block. Rule: the clause is printed only when I2 has a `hot` block and no I9 is
    written. Otherwise the text ends at `wiped`. End of input at ST-END-01 stays a stop, exit 1, as §3.7 L203 says.
    Code: `wipe::st_end_04(path, closing_due)` (wipe.rs L267). `stopped()` (session.rs L225) and the signal path (wipe.rs L337)
    pass it; until S19/S21 it is always `false`. S21 sets it while ST-CL-01 waits. Row `ms_sit_stop_at_end_prompt` (S14 addendum);
    row `ms_sit_stop_after_handback` (S20) keeps the clause. RED and GREEN shown above.
24. **CONFIRM (moot).** S13 built all four methods (session.rs L300-320). Reading a typed ms1 plate through `read_seeds` is a
    harmless code choice. S15 must bring §8.2's refusal texts and order (E-SIT-23) to the brought input. Note that `parse_typed`
    hard-codes "24 words" in ST-PL-03; S15 fills `<24 or 12>` from the key.
25. **REPLACE in part, E-SIT-21.** CONFIRM the wipe printing ST-HARD-02 for its first failure only (wipe.rs L196-201). A missed
    path is secret handling, which never gates; it is a FOLLOWUP below. REPLACE the silent I3 failure (session.rs L512): ST-PL-01
    tells the holder that "I3 now holds this plate" (L632), and after a failed write I3 holds nothing or the previous plate. Rule:
    1. The previous `plates` file is wiped (a failure there prints ST-HARD-02).
    2. ST-HARD-01 with `<what>` `write the plates file`.
    3. The screen ends with ST-PL-01b.
    4. The next plate tries I3 again.
    Code: a `Ram::wipe_one` and an `in_file` flag in `show_plate`. Row `ms_sit_plates_write_failure` (S14 addendum). RED and GREEN
    shown above.
26. **CONFIRM.** §3.5 L171 lists SIGINT, SIGTERM and SIGHUP for the wipe. The watcher thread (wipe.rs L289-341) does the wipe, the
    unlink, the text and `_exit(1)`. Its ST-END-04 follows E-SIT-20 (scratch fix L337). `root`, `child` and `verify` hold no RAM
    folder or lock, so there is nothing for a handler to undo there. S25 adds the TUI restore before the text.
27. **CONFIRM, E-SIT-22 (whole-bits refusal).** If all 252 bits are refused (Q9, ST-D-17), the pills draw starts again at ST-D-13a:
    all three parts, and TOSS_RULE again. No one part can fix a refusal of the whole. Built at session.rs L306-317.
28. **CONFIRM, E-SIT-22 (word block).** A refused part shows its own prompt again, and TOSS_RULE is printed once per attempt,
    before ST-D-13b (session.rs L307-309). No code change.

## Scan of S14-S31 (texts and orders the spec left open; ruled now so no builder invents them)

- **E-SIT-23 (§8.2, S15).** An input is an ms1 string if, with whitespace and `-` removed, it starts `ms1` (case folded). This is
  `mr_codec::seeds::is_ms1` (seeds.rs L297-301). It is then refused by ST-BR-05 only. Word input is checked in this order:
  ST-BR-02 (the first word not in the list, counted from 1), then ST-BR-03 (`<n>` = the words typed), then ST-BR-04.
  `words_entropy` also accepts 15, 18 and 21 words (root.rs L205), so ST-BR-03 must come before it.
- **E-SIT-24 (§11.2 step 4, §11.3; S15, S17).**
  - "Another plate" means a §11.1 plate with a payload. A creator's grown key and a brought key checked from its own backup are
    not plates, so typing one of them gives ST-PL-07.
  - In §11.3 the `<TITLE>` is `SEED <L>`, as the plan's `ms_sit_brought_plate_choice` already expects for ST-PL-04.
  - In §11.3 the typed seed is compared with that key only, so there is no ST-PL-05 or ST-PL-06 ("just engraved" would be false).
  - In §11.3, ST-PL-09's `e` makes the plate: §11.2 from step 1, as ST-PL-12's `y`. There is no step 1 for it to return to.
- **E-SIT-25 (§11.1, S17, S19).**
  - ST-PL-13's screen: ST-NAME-04, the words grid, no ms1, ST-PL-13, ST-UI-01. It is a secret screen and writes no I3.
  - Phone wallet seed screen: ST-NAME-05, the grid, ST-HOT-05, ST-UI-01.
  - With `hot-plate yes` that screen is the plate's step 1: ST-NAME-05, the grid, the ms1 string, ST-HOT-05, then ST-PL-01 or
    ST-PL-01b.
- **E-SIT-26 (§8.7, new ST-CL-07, S21).** A failed I9 write prints
  `the closing result could not be written to <path> (<os error>): fix the drive and press Enter to try again`, and Enter tries
  again, as ST-HB-W2 does. §8.7 had no failure path.
- **E-SIT-27 (§12.3, §15 header, S23).**
  - ST-V-04, ST-V-05 and ST-V-06 print exactly as §15 shows them, with no `mr-sitting: `. They are a check's results. Before this,
    §15's prefix sentence contradicted their texts.
  - `<block>` in ST-V-05 and ST-V-07 takes ST-V-02's form. ST-V-08's `<block>` is `root <n>`, `key <L>` or `phone wallet seed`,
    because a block that is absent has no person to name.
  - ST-V-04's root form reads `names letters <L>, <L'> …`, or `names no letter` (the old text would have read "names letters no letter").
  - A creator's grown key has no plate, so it is not a candidate.
- **E-SIT-28 (§12.1, new ST-V-09, S23).** End of input at ST-V-01 or at a verify passphrase prompt prints
  `mr-sitting: stopped: the plate was not checked`, exit 1, with §3.2's exit-1 list updated. E-SIT-12 had left this open, and a
  silent exit 1 looks the same as a mismatch.
- **E-SIT-29 (§3.7, S25).** The TUI reads every answer as line mode does: an input line, Backspace, Enter, and an empty line to
  end a multi-line input, echoing everything but a passphrase. Single keys are read only on §9.2's live dice screen and for
  ST-PL-17's `b`. One reader serves both modes.
- Checked, already decided (no text): ST-CL-02's `<source>` (a)-(c) (L1185); ST-HOT-02 (L1151); ST-PL-16 (§11.2 step 3).

## What the patch changes
- **Spec:** §3.2 (ST-V-09), §3.7 (E-SIT-29), §8.2 (E-SIT-23), §8.7 (E-SIT-26), §9.4 (E-SIT-22), §11.1 (E-SIT-25), §11.2 step 1
  (E-SIT-17, -21), step 4 (E-SIT-24), step 5 (E-SIT-18), §11.3 (E-SIT-24), §12.1 (E-SIT-28), §12.3 (E-SIT-27).
- **Spec §15:** the header, ST-PL-10, ST-CL-07, ST-END-03, ST-END-04, ST-V-09, and the line-mode screens paragraph. §20 gets
  E-SIT-17 … E-SIT-29.
- **Plan:** 3 rows join S14 as an addendum (`sit_core.rs`, RED on the S13 code, GREEN at S15), with their definitions. S14's
  printed RED command and step text name them. FILTER `sit_core::ms_` goes from 17 to 20.
- **TSV:** 19 rows for the new sentences; 3 quotes re-cut (§3.2 exit 1, §8.7 I9, §11.2 step 4).
The builder folds the code at S14/S15. The other errata bind the steps named. No TRACE row is written by the patch: the builder
writes the three rows' TRACE entries at S14.

## Gates (run in the clone)
- `git apply --check /scratch/cache/arch-w1-readings2.patch`: OK on a fresh 9070a4fdc. It also checks clean in the build worktree
  at 9070a4fdc; that check is read-only.
- `bash scripts/spec-gate-mr-sitting.sh` on the patched copy: `RESULT: PASS (0 misses)` (`/scratch/cache/arch-w1r2-specgate.log`).
- `python3 scripts/trace-quote-check.py` on the patched copy: `0 new, 193 allowlisted; 0 stale allowlist entries`.
- `bash scripts/plan-w1-sitting-gate.sh`: 9070a4fdc `RESULT: FAIL (12 misses; 874 coverage rows; 112 spec rows; 145 plan rows; 17 filters;
  mode plan)`; patched `RESULT: FAIL (12 misses; 893 coverage rows; 112 spec rows; 148 plan rows; 17 filters; mode plan)`. The sorted
  MISS lists are identical (`diff` empty): 7 FILTER now-counts past S2 and OWNED w1-bi-01/-03/-04/-05/-10 resolved. No new miss
  (a first run found 3 TSV quotes my edits had stranded; re-cut, rerun clean).
- Not covered: the gate does not check that a ruled future text (E-SIT-23 … -29) is tested. The rows named in the TSV and the
  step owners carry that.

## FYI Brian (holder-visible wording ruled tonight)
- The words screen layout: 4 words to a line, numbered, then the ms1 string in groups of 4. In line mode, the check prompt now
  starts with the seed's name.
- `skipping leaves plate KEEP; DO NOT LOAD unchecked: the hand-back marks Root 1 (alice, creator) and every seed grown from it (B, D) verified no, …`
- `mr-sitting: session stopped: the hand-back <path> is kept; the plates file is wiped` loses `; the closing check was not run`
  unless a closing check is still due.
- `warning: could not write the plates file (<os error>); mr-sitting goes on`, then "no plates file: engrave plate … from this screen …".
- `the closing result could not be written to <path> (<os error>): fix the drive and press Enter to try again` (ST-CL-07).
- `mr-sitting: stopped: the plate was not checked` (ST-V-09).
- `verify`: `… and names no letter; root 1 does not match it …`. `mr-sitting: this plan has no phone wallet seed`.

## For the coordinator to file (FOLLOWUPS; not in the patch)
- Secret handling (never gates): the wipe prints ST-HARD-02 for the first failed path only. A second file that also failed (for
  example `plates` after `plates.tmp`) is not named, so the holder does not know to delete it. Repro: `wipe::wipe` with a `remove`
  failing twice (wipe.rs L196-201).
- Minor: ST-V-02 says `its title must read "SEED <L>"` for a brought key even when its plate is the holder's own backup (ST-PL-12
  `n`). I2 does not record that answer. The wording is harmless, but the hand-back cannot tell the two cases apart.

## Essential files
- design/SPEC_mr_sitting.md (patched) L185-210 (§3.7), L483-500 (§8.2), L537-545 (§8.7), L573-580 (§9.4), L627-672 (§11),
  L675-701 (§12.1-§12.3), L1184-1232 (§15 PL, CL, END, V rows), L1272-1285 (line-mode screens), L1719-1731 (§20 E-SIT-17..29)
- design/PLAN_w1_sitting.md (patched) L124-125 (S14/S15), L188 (S14 RED command), L264-266 (new rows), L448-456 (definitions), L742 (FILTER)
- crates/mr-sitting/src/session.rs L222-230, L414-547; crates/mr-sitting/src/wipe.rs L100-125, L189-222, L263-341
- /scratch/cache/arch-w1r2-scratch-fix.diff (the scratch GREEN change)

Counts: 18 answered (11 readings: 7 CONFIRM [18, 20, 22, 24, 26, 27, 28], 1 CONFIRM plus ruled forms [21], 3 REPLACE in part [19, 23, 25]; 7 scan rulings E-SIT-23..29); 13 errata (E-SIT-17 … E-SIT-29); 2 new ids (ST-CL-07, ST-V-09); 3 plan rows; 0 Critical, 0 Important; 0 prior rulings changed.
