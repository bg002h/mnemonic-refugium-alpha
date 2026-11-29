# Architect: W1T plan review r3, design questions I-2 and I-3. Claude Opus 5.5 (claude-opus-5-5)
Model: Claude Opus 5.5, id claude-opus-5-5. Brief: coordinator `briefs/architect-w1t-plan-r3.md`. Head 5472122ee (plan/w1t-tui), read only.
Probes: `git archive` copy `/scratch/cache/arch-w1t-r3-probe` (test runs), local clone `/scratch/cache/arch-w1t-r3-gate` at 5472122ee
(fix texts applied, gate run, local fold commit; never pushed), target `/scratch/cache/arch-w1t-r3-target`.
Fix-texts file in `fold-check.sh` format (I-1 as the reviewer gave it, then mine): `/scratch/cache/arch-w1t-r3-tools/fixtexts-with-i1.txt`;
mine alone: `/scratch/cache/arch-w1t-r3-tools/fixtexts-mine.txt` (both generated from `/scratch/cache/arch-w1t-r3-tools/fixes.py`).

Verdict: I-2 option (a), no rename; I-3 split ST-PR-04 into the unit row, with a two-cell spec erratum. 14 fix texts; with I-1, `fold-check.sh` PASS (15 fixes) and `GATE PASS`.

## I-2 ruling: option (a). `Hot.word1` keeps its name and `String` type; the four closing tests are listed red S2 → S4

**Ruling.** No rename and no retype. `handback::Hot.word1` stays `pub word1: String` (crates/mr-codec/src/sitting/handback.rs:72) for the
whole build; from S2's GREEN it holds the child's letter as a one-character string. Spec 1411 says only "`handback::Hot`'s word field becomes
the child's letter"; `child: char` was the plan's own choice, so dropping it changes no spec text. Nobody edits `crates/mr-sitting/tests/closing.rs:266`
at any step: once the field holds the letter, the unedited helper passes the letter form. S2 lists the four tests as red from its GREEN
through S3. S4's GREEN makes them pass again. Section 5's S25 parenthesis says the helper already takes the letter.

Why (a), not (b) or (c):
- (b) rejected: a `child: char` retype at S2 breaks the compile of every S1-rewritten site as well as closing.rs:266. The S1 rows have to
  compile against `word1: String` at S1, and S2's GREEN would then have to edit them a second time, which section 2 forbids ("rewritten
  in that step's RED commit ..., never edited to pass", plan line 50).
- (c) rejected: moving S3-S4 ahead of S2 renumbers steps that the gate's CLOSE/FILTER lines and many cross-references name. That is
  too large for a transcription fold, and the retype compile break would still be there.
- (a) is the smallest change: two sentences, one parenthesis and one S4 clause. Its cost is a field name that no longer describes its
  content. That is a naming Nit, not a defect: `verify.rs:122`, the only production reader that treats it as a word, is rewritten by S2
  (S2 already says "`verify` ... read the letter"), and a stale `word1_letter(&x.word1)` call fails closed (`Word1NotInList`). It does not give a wrong letter.

**Site list checked at the head** (`grep -rn 'word1' crates/mr-codec/src/sitting crates/mr-codec/tests/sitting.rs crates/mr-sitting crates/mr-cli/tests/w1p0_root_record.rs`
and `grep -rn 'handback::Hot\|Hot {'` over the same files). The reviewer's list is complete and correct, with one addition and one note:
- reads of the hand-back field in tests: `mr-sitting/tests/closing.rs:266`; `sit_hot.rs:196,396,496,564`.
- `handback::Hot { .. }` literals in tests: `mr-codec/tests/sitting.rs:313,372,399,1275`; `mr-cli/tests/w1p0_root_record.rs:1092`
  (its `word1: h.word1.clone()` is at 1096; `h` is that file's own `HotChild` struct, line 1044, not the hand-back field).
- production: `handback.rs:72` (field), `:429-433` (parser default), `:463` (parser), `:613` (writer); `mr-sitting/src/session.rs:968-972`
  (the builder, `word1: child...`); `mr-sitting/src/verify.rs:122`. The reviewer did not list these, but S2's GREEN owns them.
- `crates/mr-codec/src/app/create/rootrun.rs` (phase 0's reader) parses the hand-back (`handback::parse_with_lines`, line 1256) and
  reads no `word1`. Every other `word1` in the tree belongs to mr's `--word1` flag or to `seeds::Seed::word1()`, not to this field.
- closing.rs:266 is the only site that passes the hand-back's hot field to `mr` (`grep -rn 'hot-record' crates/mr-sitting/tests` gives that
  one call plus text constants). `ms_rr_hot_record_route` (w1p0_root_record.rs:1104) and `ms_rr_*` in mr-codec/tests/sitting.rs:1304 pass
  the seed's own word (`child.word1()`) to `--hot-record`, so they stay green at S2 as long as S1's rewrite leaves those command words alone
  (only the `HandBack` literal takes the letter).

**Probe: the four tests under S2's effect.** In `/scratch/cache/arch-w1t-r3-probe`, unmodified:
```
cargo nextest run --locked -p mr-sitting --test sitting_tests -E 'test(=closing::ms_sit_closing_ready_pass) | test(=closing::ms_sit_closing_ready_fail) | test(=closing::ms_sit_closing_tmp_link_removed) | test(=closing::ms_w1b_valve_unlocks)'
        PASS [   4.587s] (1/4) mr-sitting::sitting_tests closing::ms_sit_closing_ready_fail
        PASS [   4.693s] (2/4) mr-sitting::sitting_tests closing::ms_w1b_valve_unlocks
        PASS [   4.699s] (3/4) mr-sitting::sitting_tests closing::ms_sit_closing_tmp_link_removed
        PASS [   4.777s] (4/4) mr-sitting::sitting_tests closing::ms_sit_closing_ready_pass
     Summary [   4.780s] 4 tests run: 4 passed, 209 skipped
```
Plant of S2's effect (closing.rs:266's `hot.word1` replaced by the child's letter,
`(b'A' + mr_codec::seeds::word1_letter(0, &hot.word1).expect("word")) as char`, which is what the field holds from S2), same command, `--no-fail-fast`, exit 100:
```
        FAIL [   0.570s] (1/4) mr-sitting::sitting_tests closing::ms_sit_closing_tmp_link_removed
        FAIL [   0.599s] (2/4) mr-sitting::sitting_tests closing::ms_w1b_valve_unlocks
        FAIL [   0.632s] (3/4) mr-sitting::sitting_tests closing::ms_sit_closing_ready_pass
        FAIL [   0.640s] (4/4) mr-sitting::sitting_tests closing::ms_sit_closing_ready_fail
     Summary [   0.644s] 4 tests run: 0 passed, 4 failed, 209 skipped
    mr: `--hot-record` value 1: its word is not in the BIP-39 English list; nearest: jar, job, joy
```
This confirms the reviewer's point: today's `mr create` refuses the letter form, so all four tests fail from S2 to S4. S2's text now
lists them. That they pass again at S4 is owed to the build: it cannot be run before S4's `split_value` exists. The
`w1t-plan-r3-i2` line below owns that check. The probe file was restored afterwards.

**Gate.** No change to section-5 (FILTER) checks: the ruling adds, moves or deletes no test, so every FILTER count stays as it is.
Check 4 does need the new id: it requires the plan's OWNED/NOTOWNED/MINOR lists to equal FOLLOWUPS' `w1t-*` ids
(gate line 201-203), so the FOLLOWUPS line comes with an `OWNED` and a `CLOSE` line (fix FU-a, FU-b). Run: see "Gate run" below.

## I-3 ruling: the binary row asserts ST-PR-05 … ST-PR-07, ST-G-02 and a quit; ST-PR-04's exit 2 is the unit row's, on the loader's `sit::Refusal` code

**Ruling (the reviewer's option, pinned to the code's existing refusal type).** `ms_w1t_exit_codes` (tests/w1t_line.rs, binary) runs
`practice full-9` (ST-PR-06), `practice one-seed --dir <folder holding a file>` (ST-PR-05), `--dir <missing>` (ST-PR-07), `glossary gloss`
(ST-G-02), each exit 2, and a quit: `practice one-seed` in line mode with stdin closed at its first prompt, exit 1. ST-PR-04 cannot be
reached through the binary because no library case is on `main` (spec 731). Its exit 2 is asserted by `ms_w1t_practice_mainnet_refused`
(unit): the case loader returns `sit::Refusal(<ST-PR-04 text>, 2)`, the type `sit` already uses for a refusal and its exit code
(crates/mr-sitting/src/sit.rs:10-12 `pub struct Refusal(pub String, pub u8)`). `practice` prints the refusal and exits with its code,
exactly as `sit::sit` does (sit.rs:92-95 `Err(Refusal(text, code)) => { say(&text); code }`), so the unit row reads the value `main` returns.
The row's Expected cell claims ST-PR-04's exit, so leaving it unchanged would be a false PASS. The two spec rows' Expected cells therefore
get an erratum (I3-e, I3-f), and with it no row claims an assertion it cannot make.

Alternatives, one line each:
- A test-only env seam that injects a `main` plan into the binary: rejected. It puts a mainnet-plan path into a production binary.
- Moving `ms_w1t_exit_codes` to a unit row: rejected. It loses the end-to-end exit check, and FILTER counts per file would change (gate edit).
- Dropping ST-PR-04's exit from every row: rejected. Spec 731 keeps the check ("the check stands"), and its exit code would go unasserted.

**Product points ruled (overnight grant; FYI Brian).**
- FYI-1: the "quitting exit 1" leg of `ms_w1t_exit_codes` is `practice one-seed` in line mode with stdin closed at its first prompt, which
  is line mode's stop (ST-END-03, exit 1, as `ms_w1t_practice_list`'s printed-command leg). I did not add a TUI Ctrl-Q leg: a line-mode
  binary row has no TUI, and the pty rows `ms_w1t_quit_*` already assert the TUI quit's exit 1.
- FYI-2: two W1T spec §T16 Expected cells change (I3-e, I3-f). Neither changes a printed text or a holder step.
- FYI-3 (I-2): the hand-back field keeps the code name `word1` while holding the child's letter. This is internal, prints nothing,
  and was a tie on correctness; I picked it as the smaller change.

**The S34 parenthesis**, corrected (fix I3-a): "(its ST-PR-05 and ST-PR-07 legs and its quit leg, `practice one-seed` in line mode with
stdin closed at the first prompt, need the case's plan to load first; ST-PR-04's exit 2 is asserted by `ms_w1t_practice_mainnet_refused`)".
On the empty library, ST-PR-06 (S34) and ST-G-02 (S24) pass. ST-PR-05 needs the plan id and ST-PR-07 follows the network check (spec 730-733
order), so both need the plan to load, as does the quit. The row therefore still fails after S34 and passes at S35.

**TSV note (no fix).** `design/PLAN_w1t_tui-coverage.tsv` lines 582 and 1603 list `ms_w1t_exit_codes` beside `ms_w1t_practice_mainnet_refused`
for ST-PR-04. Gate check 2 only checks that those names exist, and the line stays true for the sentence as a whole. I left it alone.

## Exact fix texts (old string occurs once at 5472122ee; checked by count and by `fold-check.sh`)

Each block below is `fold-check.sh` format (anchor = old; block text has no trailing newline). File `/scratch/cache/arch-w1t-r3-tools/fixtexts-mine.txt`
holds exactly these. `fixtexts-with-i1.txt` adds the reviewer's I-1 text first; it touches the same line 151, and the fixes do not overlap.
IDs: I2-a … I2-d (I-2), I3-a … I3-g (I-3; I3-e and I3-f are the spec erratum), FU-a … FU-c (the FOLLOWUPS lines and the plan's OWNED/CLOSE lines).

```

# I2-a
@@ file design/PLAN_w1t_tui.md
@@ anchor
`Hot.word1` is left as is; S2's GREEN renames and retypes it to `child: char`.
@@ old
`Hot.word1` is left as is; S2's GREEN renames and retypes it to `child: char`.
@@ new
`Hot.word1` keeps its name and its `String` type through the whole build (no rename, so every site that reads or builds it, `crates/mr-sitting/tests/closing.rs:266` included, compiles at every step); from S2's GREEN it holds the child's letter, one character `A`-`P` (§T17: the word field becomes the child's letter), and S1's rewritten tests compare it with the letter as a string.
@@ end

# I2-b
@@ file design/PLAN_w1t_tui.md
@@ anchor
phase 0's reader takes the same parser. Closes `w1t-bi-01`.
@@ old
phase 0's reader takes the same parser. Closes `w1t-bi-01`.
@@ new
phase 0's reader takes the same parser. Closes `w1t-bi-01`. Tests this step lists: from this GREEN the hot field holds the letter, so the helper `mr_create` of `crates/mr-sitting/tests/closing.rs` (line 266, not edited) passes `--hot-record B/24/<i>=<letter>`, which `mr create` refuses until S4 (`its word is not in the BIP-39 English list`); `ms_sit_closing_ready_pass`, `ms_sit_closing_ready_fail`, `ms_sit_closing_tmp_link_removed` and `ms_w1b_valve_unlocks` fail from this GREEN through S3 and pass again at S4's GREEN (both shown in the build report). `Part-of: w1t-plan-r3-i2`.
@@ end

# I2-c
@@ file design/PLAN_w1t_tui.md
@@ anchor
**S4.** GREEN: `hotrecord::split_value` returns
@@ old
**S4.** GREEN: `hotrecord::split_value` returns
@@ new
**S4.** GREEN (the four `closing.rs` tests S2 lists pass again; `Closes: w1t-plan-r3-i2`): `hotrecord::split_value` returns
@@ end

# I2-d
@@ file design/PLAN_w1t_tui.md
@@ anchor
(`mr_create`'s `--hot-record` takes the letter form)
@@ old
(`mr_create`'s `--hot-record` takes the letter form)
@@ new
(`mr_create`'s `--hot-record` has taken the letter form since S2 without an edit: `hot.word1` holds the letter)
@@ end

# I3-a
@@ file design/PLAN_w1t_tui.md
@@ anchor
(it needs the library's plans to get past ST-PR-04)
@@ old
(it needs the library's plans to get past ST-PR-04)
@@ new
(its ST-PR-05 and ST-PR-07 legs and its quit leg, `practice one-seed` in line mode with stdin closed at the first prompt, need the case's plan to load first; ST-PR-04's exit 2 is asserted by `ms_w1t_practice_mainnet_refused`)
@@ end

# I3-b
@@ file design/PLAN_w1t_tui.md
@@ anchor
code: the subcommand, the case loader,
@@ old
code: the subcommand, the case loader,
@@ new
code: the subcommand, the case loader (it returns ST-PR-04 as `sit::Refusal(<text>, 2)`; `practice` prints a refusal and exits with its code as `sit::sit` does, `crates/mr-sitting/src/sit.rs:92-95`),
@@ end

# I3-c
@@ file design/PLAN_w1t_tui.md
@@ anchor
| ST-PR-04 … ST-PR-07 exiting 1 |
@@ old
| ST-PR-04 … ST-PR-07 exiting 1 |
@@ new
| ST-PR-05 … ST-PR-07 or ST-G-02 exiting 1 |
@@ end

# I3-d
@@ file design/PLAN_w1t_tui.md
@@ anchor
| no case loader | a main-network case accepted |
@@ old
| no case loader | a main-network case accepted |
@@ new
| no case loader | a main-network case accepted; the refusal's exit code not 2 |
@@ end

# I3-e
@@ file design/SPEC_w1t_mr_sitting_tui.md
@@ anchor
| ST-PR-04 … ST-PR-07 and ST-G-02 exit 2; quitting exit 1 |
@@ old
| ST-PR-04 … ST-PR-07 and ST-G-02 exit 2; quitting exit 1 |
@@ new
| ST-PR-05 … ST-PR-07 and ST-G-02 exit 2; quitting exit 1 (ST-PR-04's exit 2: row `ms_w1t_practice_mainnet_refused`, as no library case is on `main`) |
@@ end

# I3-f
@@ file design/SPEC_w1t_mr_sitting_tui.md
@@ anchor
| ST-PR-04 naming `one-seed` and `main` |
@@ old
| ST-PR-04 naming `one-seed` and `main` |
@@ new
| ST-PR-04 naming `one-seed` and `main`; the refusal's exit code 2, the code `practice` exits with |
@@ end

# I3-g
@@ file design/PLAN_w1t_tui.md
@@ anchor
Closes `w1t-bi-10` and `w1t-bi-12`.
@@ old
Closes `w1t-bi-10` and `w1t-bi-12`.
@@ new
Closes `w1t-bi-10`, `w1t-bi-12` and `w1t-plan-r3-i3`.
@@ end

# FU-a
@@ file design/PLAN_w1t_tui.md
@@ anchor
OWNED w1t-i4-line-skip-red
@@ old
OWNED w1t-i4-line-skip-red
@@ new
OWNED w1t-i4-line-skip-red
OWNED w1t-plan-r3-i2
OWNED w1t-plan-r3-i3
@@ end

# FU-b
@@ file design/PLAN_w1t_tui.md
@@ anchor
CLOSE w1t-i4-line-skip-red S26
@@ old
CLOSE w1t-i4-line-skip-red S26
@@ new
CLOSE w1t-i4-line-skip-red S26
CLOSE w1t-plan-r3-i2 S4
CLOSE w1t-plan-r3-i3 S35
@@ end

# FU-c
@@ file design/FOLLOWUPS.md
@@ anchor
- `w1t-bi-15` (owed-to-build; owner W2 owner in refugium-wallet
@@ old
- `w1t-bi-15` (owed-to-build; owner W2 owner in refugium-wallet
@@ new
- `w1t-plan-r3-i2` (owed-to-build; closed by W1T plan S4's GREEN commit): `handback::Hot.word1` keeps its name and `String` type and holds the child's letter from S2; `ms_sit_closing_ready_pass`, `ms_sit_closing_ready_fail`, `ms_sit_closing_tmp_link_removed` and `ms_w1b_valve_unlocks` fail from S2's GREEN (their helper `mr_create`, `crates/mr-sitting/tests/closing.rs:266`, passes the letter, which `mr create` takes only from S4) and pass at S4's GREEN, both shown in the build report: design/agent-reports/architect-w1t-plan-r3.md I-2, plan `design/PLAN_w1t_tui.md` S2, S4. Owning phase: W1T build.
- `w1t-plan-r3-i3` (owed-to-build; closed by W1T plan S35's GREEN commit): `ms_w1t_exit_codes` runs the binary for ST-PR-05 … ST-PR-07 and ST-G-02 (exit 2) and a quit of `practice one-seed` (exit 1); ST-PR-04's exit 2 is asserted by `ms_w1t_practice_mainnet_refused` on the case loader's `sit::Refusal` code (W1T spec §T16, both rows' Expected cells as the r3 fold amends them): design/agent-reports/architect-w1t-plan-r3.md I-3, plan `design/PLAN_w1t_tui.md` S34. Owning phase: W1T build.
- `w1t-bi-15` (owed-to-build; owner W2 owner in refugium-wallet
@@ end

```

### Spec erratum (W1T spec §T16, the Expected cells; fixes I3-e, I3-f, shown above)
- `ms_w1t_exit_codes`: "ST-PR-04 … ST-PR-07 and ST-G-02 exit 2; quitting exit 1" → "ST-PR-05 … ST-PR-07 and ST-G-02 exit 2; quitting exit 1
  (ST-PR-04's exit 2: row `ms_w1t_practice_mainnet_refused`, as no library case is on `main`)".
- `ms_w1t_practice_mainnet_refused`: "ST-PR-04 naming `one-seed` and `main`" → "ST-PR-04 naming `one-seed` and `main`; the refusal's exit code 2,
  the code `practice` exits with".
The rows' Run and Covers cells are unchanged. TRACE copies these cells verbatim at S33, so the build picks them up with no other edit.

### FOLLOWUPS `owed-to-build` entries (fix FU-c; inserted before the `w1t-bi-15` line, with OWNED and CLOSE lines FU-a, FU-b)
- `w1t-plan-r3-i2`: closed by S4's GREEN (`Part-of:` at S2, `Closes:` at S4; S2 and S4 text name it).
- `w1t-plan-r3-i3`: closed by S35's GREEN (S35's "Closes" sentence names it, fix I3-g).

## Gate run (clone `/scratch/cache/arch-w1t-r3-gate`, 5472122ee + I-1 + my 14 fixes, local commit 7c08e933b, never pushed)
- `bash scripts/plan-w1t-tui-gate.sh` (plan mode) exit 0, last lines:
  `RESULT: PASS (0 misses; 1781 coverage rows; 1515 spec lines; 147 texts; 118 spec rows; 6 plan rows; 21 items; 8 filters; mode plan)` / `GATE PASS`.
  The 8 FILTER lines are each `-> 0 (want 0)`. Spec gate (check 1) passes on the erratum spec.
- Control: the same tree without FU-a/FU-b (the OWNED/CLOSE lines) gives exit 1,
  `MISS: w1t- ids differ from FOLLOWUPS: plan-only [], FOLLOWUPS-only ['w1t-plan-r3-i2', 'w1t-plan-r3-i3']`, `GATE FAIL`. So FU-a/FU-b are required,
  and check 4 does catch an id missing from the plan.
- `bash coordinator/scripts/fold-check.sh /scratch/cache/arch-w1t-r3-gate 5472122ee /scratch/cache/arch-w1t-r3-tools/fixtexts-with-i1.txt`
  exit 0: `fold-check: gate ok` / `fold-check: PASS (15 fixes, 3 files changed, 1 commands)`.
- The gate script needs no change for either ruling (no test added, moved or deleted; FILTER counts unchanged).

## Open questions
None left for Brian. The product points ruled under the overnight grant are FYI-1 … FYI-3 above.

## Essential files
- /scratch/cache/wt-mr-w1t-plan/design/PLAN_w1t_tui.md:42-51, 66-80, 148-152, 313, 323, 364-372 (S25 bullet), 446-480 (OWNED/CLOSE)
- /scratch/cache/wt-mr-w1t-plan/design/SPEC_w1t_mr_sitting_tui.md:726-739, 1288, 1302, 1411
- /scratch/cache/wt-mr-w1t-plan/crates/mr-sitting/tests/closing.rs:213-270, 359-362, 399-402, 503-513, 553-560
- /scratch/cache/wt-mr-w1t-plan/crates/mr-sitting/src/sit.rs:10-12, 88-96
- /scratch/cache/wt-mr-w1t-plan/crates/mr-codec/src/sitting/handback.rs:64-72
- /scratch/cache/wt-mr-w1t-plan/scripts/plan-w1t-tui-gate.sh:195-205
- /scratch/cache/arch-w1t-r3-tools/fixtexts-with-i1.txt (whole; the fold's input)

Counts: 2 rulings (I-2, I-3); 14 fix texts (11 plan, 2 spec erratum, 1 FOLLOWUPS); 2 FOLLOWUPS owed-to-build lines; 3 FYI; 0 open questions; 0C/0I/0M/0N new findings.
