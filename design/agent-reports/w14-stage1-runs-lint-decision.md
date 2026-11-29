architect w14s1-runs: 1 answered; 1 prior rulings changed

# W-14 stage 1 spec (mr PR #112) under the merged TRACE runs lint

Architect and author: Opus 5.5, xhigh. Brief: coordinator `briefs/w14-stage1-runs-lint-architect.md`.
Read at `spec/w14-stage1` `2c140da1` and `origin/master` `2924b526`.

**Re-measured** (trial merge of `origin/master` into `2c140da1`: FOLLOWUPS the only conflict; then
aborted): `trace-runs-check.py` exit 1, "730 printed-command rows ...; 602 misses: 0 new, 602
allowlisted; ... 33 not listed; 0 unparsed". The 33 UNLISTED rows are all W14S1 rows (L7203-L7251).
All of the brief's figures hold.

## Answer: owed `test not found` lines, in #112; no script change

1. Each W14S1 row about a command `mr` prints is listed "printed" in `scripts/trace-runs-rows.txt`.
   Each flagged row about none is listed "not printed".
2. For each "printed" W14S1 row, #112 adds `["<cell>", "test not found: <name>"]` to
   `scripts/trace-runs-allowlist.txt`. The lines sit in one commented block that names FOLLOWUP
   `w14s1-runs-owed` (`owed-to-build`, one item per row, owning phase the W-14 stage 1 build).
3. The build's GREEN commit drops each owed line, because the test now runs the printed command.
   For a row the FOLLOWUP marks **(P)**, partial-command advice, the GREEN may instead put that row's
   `runs nothing printed` line in its place. It adds no other line.

**Why it meets (1)-(3), with no new code.**
- **(1) Spec CI green.** Each owed line is a real current miss, so the check passes.
- **(2) The build cannot ship an owed line silently.** Once the build writes the test, the
  `test not found` line is stale, and G3 fails the check until the line is dropped. If the test then
  runs nothing printed, that is a new miss and fails too. A test that never gets written keeps its
  line, but two checks catch it:
  - the phase close counts every W14S1 row by exact name;
  - the FOLLOWUP closes only when `grep -c '"test not found: w14s1_' scripts/trace-runs-allowlist.txt`
    prints 0.
- **(3) A typo'd name on a built row still fails.** A built row holds no owed line, so the typo is a
  new `test not found` miss. A typo inside a W14S1 Test cell is masked only until the build, and the
  exact-name count then fails.
- **Why not a third list class or a script rule.** Either needs a tools PR and its review. It would
  give the same guarantees: the stale rule already forces the flip that a class like "printed, owed"
  would force. The list approach is the smallest option.

**Why (P) rows need the swap; this is the 1 prior ruling changed.**
- The ruling: PR #110's allowlist rule, "only shrink[s] ... never adds one" (master `CLAUDE.md`, end-state
  decision §3).
- Definition 2 judges partial-command advice "runs nothing printed" even when the test follows it.
  That is a documented fail-closed known limit. Advice like "add the `--root-letters` values ...",
  followed by putting the advised words in a command the test types, can never be cleared. Master
  allowlists its own rows of this shape, for example `fj3_destroyed_root_letters_rerun` at
  `crates/mr-cli/tests/fj3_los.rs:2313`.
- Without the swap, a new row of that shape has no lawful entry. The build must either stall or list
  the row "not printed". The end-state's grading table rates that second choice C/I, because it hides
  an owed run, so the rule as written pushes toward a false PASS (C-class).
- The replacement is narrow. The swap is allowed only for the rows the FOLLOWUP names (P) now. The
  build's allowlist diff may add only those rows' `runs nothing printed` lines. Mechanically, (2) holds
  for (P) rows only to definition 2's limit; the `trace-runs-lint-partial-advice-exact` FOLLOWUP owns
  closing that limit.

## The listing, by reading every row

- **(R) A whole printed command or stem.** The test takes the command or stem out of the printed text,
  fills it and runs it. Definition 2 judges this.
- **(P) Partial advice.** The test puts the advised words, taken from the printed text, into the row's
  own command and runs it.
- **"not printed": no command and no advice to run one.**

| Class | W14S1 rows (prefix `w14s1_` dropped) |
|---|---|
| R, TRACE gives the run (17) | t8_line_names_letters, root_rehearsal_line_names_letters, has_no_key_root_tail_letters, proc_first_sitting_step_3, proc_first_sitting_step_7, proc_refuses_root_step_2_2, proc_restoring_two_root_plates, proc_restoring_own_letters_only, proc_rehearsing_root_step_1, at28_per_root, at28_root_off_card_not_named (unflagged), successor_rehearsal_line_per_root, part1b_per_value, at21_per_value, at47_line10_root_letters, at47_root_line_last_value, page_root_plate_stolen_step_1 |
| R, plan writes the run (4) | page_adding_a_person_step_3 (stem `mr create --addendum-to`, spec L23055), page_first_steps_root_letters (the page's `mr lost-or-stolen MR1_CARD ITEM ...`, L24180), page_kept_as_lost_root_letters (L24336: review r1 M4's fix, R3, R3's later-card values), t8_letters_rule (unflagged: J4's T8 command with FX1's plate) |
| P, TRACE gives the run (3) | proc_restoring_later_cards, later_card_line_root_run, gone_seat_why_root_letters |
| P, plan writes the run (8) | at26b_values, g31_printed_back, at34_text, at87_text, at87c_text, root_letters_needed_text, page_replacing_a_seat_flags, later_card_line_later_card (unflagged: review r1 M4's fix, RS's line on an addendum of RS with `--card <RN>`) |
| not printed (4) | create_horizon_range (the range refusals name a `--horizon` value), child_walk2b_indexes (mr child's match lines), flag_grown_none_create (a flag row: values, clap's text, help), page_journal_setup_flags (a line the holder writes in the journal; its flags are run by later_card_line_root_run) |

That gives 32 "printed" rows (29 flagged and 3 unflagged), 4 "not printed" and 32 owed lines.

**The other 34 unflagged rows stay unlisted.** They are codec vectors, header rules, flag and help
rows, and parser refusals that state a value's form. None prints a command or advice to run one.

**Plan-written runs (12 rows).** These follow Brian's rule "a RED test row runs the printed command,
not a text-only pin" (RULES.md). The stage 1 plan writes each run into its row's Rule cell and into
the test:
- on the row's own fixture;
- exiting 0 unless the printed text says otherwise.

Review r1 M4 stays Minor for the spec. Its two still text-only rows are now owed through this listing.

## What changes (inside #112)
- `scripts/trace-runs-rows.txt`: +36 lines (32 "printed", 4 "not printed"), with a comment that says
  why for the 4.
- `scripts/trace-runs-allowlist.txt`: +32 owed lines under a comment that names the FOLLOWUP.
- `CLAUDE.md`: the runs-lint sentence gains the two exceptions (spec PR owed lines; the GREEN's (P)
  swap).
- `design/FOLLOWUPS.md`: new `w14s1-runs-owed` entry with one item per row, each `owed-to-build`,
  and the closing check. It also records a later tools PR's chore: the script header and
  `write_allowlist`'s head still say "only shrinks", and `--write-allowlist` drops the block comment.

## Not decided here (for the coordinator)
- **The rule also binds the build where it changes the tests of allowlisted printed rows.** It says
  "changes such a row or its test". The stage 1 build changes the tests of 29 rows that hold a
  `runs nothing printed` line (measured: the names under TRACE's *Rows stage 1 changes* against
  `scripts/trace-runs-allowlist.txt`), so it owes each one a run or a ruling. That is a plan input,
  outside this question.
- Brian's alone: none arises.

## Applied
- **Commits on `spec/w14-stage1`, each pushed:**
  - `86dd104a`: this file, alone.
  - `3187b3e0`: merge of `origin/master` `2924b526`. FOLLOWUPS kept both sides, with 0 non-blank
    lines of either lost (HEAD 4533, master 4471, result 4579 = HEAD + master − base).
  - `1136e9be`: the change (rows list, allowlist, `CLAUDE.md`, FOLLOWUPS `w14s1-runs-owed`).
- **Rows listed: the 36 of the table above, as classed there.** The 32 R and P rows are each
  "printed" with an owed `test not found` line. The 4 others are "not printed", with the reason in
  the rows list's block comment.
- **Gate on the final tree, each run once:**
  - `test_trace_runs_check.py`: exit 0, Ran 65 tests in 0.768s, OK.
  - `trace-runs-check.py`: exit 0, "762 printed-command rows (listed "printed"): 128 run a printed command, 601 run nothing printed, 33 name a test not found; 634 misses: 0 new, 634 allowlisted; 0 stale allowlist entries; 24 rows listed "not printed"; 0 stale rows entries; advisory check: 783 rows flagged (137 by their quote, 195 by a run note, 395 by a hint, 464 by their test), 0 not listed; 0 unparsed".
  - `test_trace_quote_check.py`: exit 0, Ran 22 tests in 0.008s, OK.
  - `trace-quote-check.py`: exit 0, "4215 rows with a Quote column: 3594 quote spec text, 621 cite none; 211 rows with a quote the spec does not hold (214 pieces: 0 new, 214 allowlisted); 0 stale allowlist entries; 0 unparsed".
- **PR #112:** MERGEABLE, still draft. CI's TRACE quote check was pending when this was written. The PR
  was not marked ready and not merged.
