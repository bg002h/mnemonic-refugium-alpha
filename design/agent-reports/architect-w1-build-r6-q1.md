(draft; first line set at the end)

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

