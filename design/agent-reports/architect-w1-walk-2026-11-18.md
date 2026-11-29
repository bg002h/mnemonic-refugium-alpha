architect Claude Opus 5.5 (claude-opus-5-5): 21 answered (divergences 1-15, 17, 18; 13f, 14a, 15a resolved by pty); 1 prior ruling changed (E-SIT-17's one-line ms1 layout -> E-SIT-59)

Brief: briefs/architect-w1-walk-words.md (plus the coordinator's mid-task additions: divergence 17; divergence 18; "gloss").
Base mr#193 69fca21dc, my own detached worktree /scratch/cache/arch-w1-walk-wt, target /scratch/cache/arch-w1-walk-target.
Deliverables: design patch /scratch/cache/arch-w1-walk.patch (spec, plan, TRACE, coverage TSV, FOLLOWUPS, spec gate);
/scratch/cache/arch-w1-walk/{src.diff, tests.diff, red-tests-only.diff, manual.diff}. All four `git apply --check` clean on 69fca21dc.
Nothing committed or pushed. Logs and screens: /scratch/cache/arch-w1-walk/ (red*.log, suite-*.log, plant-14a.log, repro/).

## Machine-checked (paste-level facts)
- Base suite at 69fca21dc: `204 tests run: 204 passed` (suite-base.log).
- RED at 69fca21dc src: 12/12 new integration rows FAIL (red.log). With base stdin order (scratch sit_hot.rs, red-baseorder.log)
  each fails on its own text: `no line holds` ST-BR-12 / ST-PL-18 / ST-CL-01 / ST-PL-20; ST-START-08 and ST-END-03 old texts as
  `left`; `--help` prints ST-HARD-01; old ST-M-01, ST-HOT-04; TUI: `zq9hidden` on screen. Unit `ms_walk_read_word`: E0432
  `unresolved import super::read_word`, E0599 no `Ambiguous` (red-unit.log).
- GREEN: `217 tests run: 217 passed, 0 skipped` (suite-green-final.log): 204 old (53 with S33's expectation changes) + 13 new.
  `cargo fmt --check` 0; `cargo clippy --locked -p mr-sitting --all-targets -- -D warnings` 0; rustdoc `-D warnings` 0;
  trace-quote-check 0 new; trace-runs-check 0 new; spec gate `RESULT: PASS (0 misses)`.
- 14a plant (`self.ui.named(&name, "")` before ST-PL-09): `ms_walk_tui_plate_refusal_visible` FAIL "the refusal's reason is not on
  the screen" (plant-14a.log); reverted (`grep -c PLANT` 0 in src.diff).
- Plan gate, same BUILD, base design vs patched: patched misses = base's 33 build-progress misses (OWNED `resolved`, FILTER now-counts)
  + 2 of the same class (`FILTER walk::ms_walk_ 10 tests, expected 0`; `brought::tests::ms_walk_read_word 1`). Base run's extra
  "spec gate failed" is the git-less base copy (cites unresolvable), not the spec. Not run: `--built --full`, other crates' suites
  (mr-cli, mr-codec untouched), Windows/macOS CI, the toolkit `manual` job.

## Item 1. Wording - FOLD-READY
Exact texts are §15 rows of the patch (errata E-SIT-47 … E-SIT-59, SPEC L1857-1869). Per divergence:
- 1 ST-START-08: says neither file exists yet, who writes each, and that mr-gui's command gives both (E-SIT-47).
- 2 ST-HARD-01: `warning: could not <what> (<os error>): <risk>. For real funds, stop now (Ctrl-C) and run mr-sitting from the
  mr-sitting-stick on an offline computer; mr-sitting goes on`, `<risk>` per step (swap, core file, other programs). The I3-write
  use moves to new ST-HARD-03 (`the plates file could not be written (...): this plate is on the screen only`).
- 4, 4+ new ST-BR-12 on the brought screen: the plan needs no letter, it is read from the words, `any letter is fine but B, C or D,
  which this card's other seeds have: one of those ends the session, before any draw` (form (b) when nothing is taken).
- 6 (wording part) ST-M-01 gives one clause per dice method; glossary: item 4.
- 7/9 nothing compares the root fingerprint a holder saw: I2 holds none (SPEC L414-417, Q8); a `--root-record` run does not print
  it (§14.6); W2 (rw origin/main b7f02d8) compares key fingerprints from I2 only (w2spec :469, :787); the plate check recomputes it
  itself (session.rs `compare`). So the sitting's own ST-PP-09 drops the compare clause and gives the reason
  (DESIGN_refugium_os.md:331-335): `... Do not write it down: written beside the plate, it shows whether root <n> has a passphrase.
  Nothing asks for it later: the plate check and the card's seed fingerprints check this passphrase`.
- 8 ST-PP-07 `no passphrase: <who> has none` / ST-PP-08 `passphrase set for <who>` on every passphrase screen, then ST-UI-01 (TUI).
- 10 ST-GR-01 on the silent grown seed's own screen, at its turn (TUI wait; line mode reads no line).
- 11 ST-PP-02: `exactly the passphrase this seed already uses ... A new passphrase here makes another wallet, not this seed's.`
- 12 ST-HOT-04 (a) BIP-85 child, first free letter, for `<person>`'s phone wallet; (b) on the `hot ?` path, the typed words' index.
- 13a-e, 13g, 13h new ST-PL-18 (what the words and the ms1 string are; root: never loaded, regrows `B and D`), ST-PL-19 (secrets,
  what a reader can do), ST-PL-01/01b (`make plate "<TITLE>" now: ... paper, or ... steel ... the plates file, <path> (in this
  computer's RAM; wiped when the session ends); using it is optional`); every ST-PL-02 … ST-PL-10 says `<PLATE>` = `root 1's plate
  "KEEP; DO NOT LOAD"`; ST-PL-03 `either its 24 words or its ms1 string (one of the two, not both)`. The typed skip sentence keeps
  `plate <TITLE> is not checked` (no new typing burden).
- 14b ST-PL-20 `<PLATE> was not read: <reason with position or count>`; ST-PL-07 names the first word that differs.
- 15b/15c ST-PL-03 ends `Then mr-sitting asks the passphrase of root 1, then of seed B` (or `No passphrase is asked for this plate`).
- 17 ST-CL-01 says mr-gui is the other window on this computer, what the check proves (phone wallet = seed L's BIP-85 child, so
  `<from>` restores it), why both programs, `type the word ready`/`type the word later`, and what `later` costs.
- 18 ST-CL-02 (no "parentage check", "closing checklist", "gloss"; SEEDS_YOU_HOLD said where to type), ST-END-01 … 04 (what was
  written where, wiped from memory, next steps in order, keep/destroy per create's ST-RR-13 rule). "gloss": ST-CL-02 was the only
  §15 text holding it (grep of §15). ST-END-01's "clears this screen" now prints only in the TUI (it was untrue in line mode).
Why: Brian's 11-18 rule (definite words, name the thing and the next step) and his quoted words; the texts are the smallest that
answer each quote. Fold: yes (S33).

## Item 2. Defaults - FOLD-READY
- 3: hardening is §3.3 step 4 (E-SIT-48), one code site: `start::host_checks` (start.rs) calls `hardening::harden()` (once, `Once`)
  first; main.rs no longer hardens before the parse. Paths: `root`/`child` (main.rs:224), `sit` (sit.rs:237 via host_checks_sit,
  after the lock, stale wipe and every I1/path refusal), `verify` (sit.rs:346, after I1/I2/selector refusals). `--help`,
  `--version`, usage errors and every exit-2 refusal print none. All four subcommands read a secret after step 4.
- 5: a brought seed's passphrase right after ST-BR-06 (after ST-BR-10/ST-BR-08 `y`), before the next brought seed and root 1
  (E-SIT-50; §8.1 steps 2 and 4, §8.2, §10). Dependent rows: every plan-full/plan-kb stdin (sit_hot::full_lines, sit_brought).
- 14c: one reader at every `sit`/`verify` word prompt (E-SIT-51): >=4 letters read by the first 4; exactly 3: the word, else the
  unique word they begin; 3 that begin several: ST-BR-11 naming the position; else ST-BR-02. A full mistyped word whose first 4
  letters are right is corrected (Brian's "after letter 4 always"; BIP-39 bip-0039.mediawiki L73: first four letters identify the
  word; english.txt: 4-letter prefixes all unique, 103 three-letter words, 638 of 1096 3-letter prefixes unique); one wrong inside
  the first 4 is refused, never guessed. `root`/`child` keep mr's reader (parity).
Fold: yes.

## Item 3. Defects - FOLD-READY
- 14a NOT REPRODUCED (tmux 100x40, the walk binary 69fca21d): 23 words or a bad checksum leave ST-PL-07 and ST-PL-09 on one screen
  (repro/screen-09, screen-12). "No reason" fits two designed behaviours: Enter at ST-PL-09 re-asks it alone (E-SIT-18, which lists
  the answers), and `a` opens a new screen (E-SIT-17). Verdict per the triage rule: FALSE POSITIVE for "erased by the redraw"
  (shown on unmodified code; REG row fails under the plant). The REG row rides S33.
- 15a: rides the fold (two words: `ask_z` -> `ask_hidden` in `ask_plate_passes`; row `ms_walk_tui_plate_pass_hidden`, RED at base).
  Secret-handling: never gates; ridden because the change is two words and the text says "not shown".
- 13f REPRODUCED: the "see" is the last group of root 1's ms1 string (`... p9dl sm2p see`, 19 groups, 93 characters on one line,
  repro/screen-06-n2), wrapped by an 80-column terminal. Fix: at most 10 groups to a line (E-SIT-59; row asserts 10 + rest).
- 15 (the ST-PL-08 Brian saw): compare() checks the root with `Seed::from_entropy(typed, ST-PL-15's answer)`, the same function
  make_root used; the walk log has the root's empty-passphrase fp. A non-empty answer reached ST-PL-15 (15b): Brian did not know a
  passphrase prompt followed the words (13h read "words and ms1"). Not a code defect; fixed by ST-PL-03's `<next>` and ST-PL-15 hidden.

## Item 4. Divergence 6 glossary - FOLD-READY (as a follow-up)
Least cost: the one-clause meanings on ST-M-01 and the plate screen answer the walk's two findings with no holder step; a new verb
costs clap, rows and the manual lockstep, and its natural home is the navigation TUI (a help key). FOLLOWUPS `w1-walk-glossary`
(deferred; owning phase: the W1 navigation TUI after the brainstorm; term list: dice hand-checkable, dice hashed, coin flips,
Entropia pills, ms1 string (codex32), root, grown seed, brought seed, plates file, passphrase, phone wallet seed, hand-back,
closing check; screens name `mr-sitting glossary <term>`). Rejected: W1 subcommand now (cost, and the TUI redesign moves the screens).

## Item 5. Plan, TRACE, coverage, code - FOLD-READY
Plan S33 step, RED command, 13 rows (12 RED, 1 REG), definitions, FILTER lines (walk 10, read_word 1, tui 8->10), §5 S33 list (53
tests in 9 files), OWNED w1-bi-27; TRACE 13 rows; TSV 21 new lines + 34 quotes refreshed. Spec gate check 18 added (E-SIT-47 …
59 present, new ids are rows, old texts gone); two pins updated (§2.1 step 4; ST-CL-01/02 keys).
Manual (toolkit origin/master 567a8a0f, 46-mr-sitting.md): 9 quoted lines change (ST-M-01, ST-PP-02, ST-PL-01, 01b, 02, 03, 10,
ST-CL-01, ST-END-01): manual.diff. The page does not explain fills; the new `<PLATE>`, `<next>`, `<from>`, `<why>` are as §15's.

## Follow-ups filed in the patch (not gating)
- `w1-walk-hard-tui` (secret-handling): in TUI mode ST-HARD-01 prints before the alternate screen and is never seen before a secret
  (repro/screen-00-start.txt; the walk binary's `--version` shows it, `sit`'s first screen does not). Owning: navigation TUI.
- `w1-walk-glossary` (above). `w1-bi-27` (owed-to-build, the fold itself).

## Open questions
None for Brian: every point was decidable under the rulings. Out of scope as briefed: divergence 16 and the `ready`/`later` switching.

## Essential files
- design/SPEC_mr_sitting.md (patched): L106-127 (§3.3), L500-560 (§8.1-§8.3), L567-580 (§8.5), L697-711 (§10), L711-760 (§11),
  L1192-1198, L1248-1249, L1272-1279, L1287-1310, L1317-1326 (§15 rows), L1857-1869 (E-SIT-47 … 59)
- design/PLAN_w1_sitting.md (patched): L174-183 (S33), L534-562 (row definitions), L731-742 (§5 S33)
- crates/mr-sitting/src/session.rs (src.diff), crates/mr-sitting/src/brought.rs, start.rs, hardening.rs
- crates/mr-sitting/tests/walk.rs (new), tests/tui.rs tail (to_plate_pass, two ms_walk_tui rows)
- /scratch/cache/arch-w1-walk/repro/screen-06-n2.txt, screen-09-after-wrong.txt, screen-10-after-enter.txt

Counts: Critical 0, Important 0, Minor 2 (ST-END-01 line-mode claim, fixed in the fold; w1-walk-hard-tui, filed), Nit 0;
items FOLD-READY 5 of 5, STOP 0; RED rows 12 seen failing at 69fca21dc and passing; REG rows 1 (fails under its plant).
