fold r1: 1 STOP, decided (A) (architect batch3-plan-stop1); r1 I-1 folded, M-1..M-6 and N-1..N-3 filed; process 433ad0f9, fold 3467870c

# mr-batch-3 slim plan, fold r1 (plan PR #120, `plan/batch-3`, at `2fe5b751`; no fold commit)

Author: Opus, xhigh, 2026-10-29. Brief `coordinator/briefs/batch-3-plan-fold-r1.md`. Input: review r1 `design/agent-reports/batch-3-plan-r1.md` (persisted `2fe5b751`; 0C/1I/6M/3N). This is the fold's own record, not a review.

## The brief's step 1 measurement reproduces
I used a scratch worktree at `2fe5b751`, `/scratch/code/shibboleth/mr-b3-fold-r1-scratch` (removed afterwards). There I wrote `b3_rerun_tip_bare_verbs_text` the natural way, in a new `b3_items.rs` with its `all.rs` line and `pr54_build::coin0` made `pub(crate)`:
- The test runs `mr lost-or-stolen <COIN0> @0 --held @1,@2 --network signet --height 323000 --time 1793000000`, finds the coin-type warning, takes `--network main` with `line.split('`')`, and reruns with that flag and the run's own tip. It also runs `decode`.
- Its TRACE row went in after L7575, and `["b3_rerun_tip_bare_verbs_text", "printed"]` went in the rows list.

Results:
- `python3 -I scripts/trace-runs-check.py`: exit 1. It printed "NEW: TRACE L7576 b3_rerun_tip_bare_verbs_text: runs nothing printed" and "631 misses: 1 new, 630 allowlisted; 0 stale allowlist entries".
- The same with `["b3_rerun_tip_bare_verbs_text", "runs nothing printed"]` added to the allowlist: exit 0. It printed "631 misses: 0 new, 631 allowlisted; 0 stale allowlist entries; … 0 not listed; 0 unparsed". So r1's mechanism works.
- At the plan head, where the rows are not yet in TRACE, I appended the four `runs nothing printed` lines now: exit 1, with "4 stale allowlist entries", one "stale allowlist entry (… the row is gone or not listed "printed")" per row. So the lines cannot land in this plan PR. Only r1's form ("its RED commit adds") passes gate step 9.
- Gate step 10 greps only `"test not found: b3_` (`plan-gate-batch-3.sh` L199), so neither form changes it.
- Unmodified head: exit 0, "630 misses: 0 new, 630 allowlisted; 0 stale allowlist entries".

## STOP: r1 I-1's fix contradicts a repo rule r1 does not name
**Question.** Under r1's fix, the build's RED commits add four net-new `["<row>", "runs nothing printed"]` lines. They are for D2's plan rows, which have no owed line. The repo rule forbids that:
- `CLAUDE.md` L44-55, on master `dd7cf5c7`:
  - The allowlist "only shrink[s]: a PR that writes or changes such a row or its test makes the test run the printed command and drops the row's entry, never adds one, with two exceptions".
  - Exception 1 is the spec PR's owed "test not found" lines.
  - Exception 2 is the build's commit that, "only for a row the FOLLOWUP marks as partial-command advice …, puts the row's "runs nothing printed" line in its place, and adds no other line."
- The same rule is in three more places:
  - the allowlist header L5 ("the list only shrinks");
  - its B3 block, L629-634 ("It adds no other line.");
  - `trace-runs-check.py`'s docstring, L221-224 ("only shrinks: … never adding one").
- The plan as written obeys the rule (D2, D4), and that is why it cannot be built (I-1).
- The four rows are not in `mr-batch-3-runs-owed` and have no owed line to replace. `CLAUDE.md` is not among this brief's files.

**Options.**
- **(A)** Apply r1's fix text verbatim (D2, §9 bullet 5, step 8), plus:
  - list the four rows in `mr-batch-3-runs-owed` as items (17) to (20), class (P), "a plan row: no owed line; its RED commit adds the line";
  - make D4 say the same: "in its place, or, for D2's four plan rows, which have none, adds it";
  - name the four rows and their reason in the allowlist's B3 block comment;
  - in a separate process commit, amend `CLAUDE.md` L44-55 and the docstring's "never adding one" with a third exception: a build plan's own (P) row, listed in that build's runs-owed FOLLOWUP, gets its line in the RED commit that writes the row.

  This needs `CLAUDE.md` and `trace-runs-check.py` added to the brief's files.
- **(B)** (A) without the `CLAUDE.md` and docstring change, on an architect ruling that a plan row the FOLLOWUP marks (P) falls under exception 2. The rule's "in its place … adds no other line" then stays literally false for four lines.
- **(C)** Keep D2 and rely on definition 2's known gap (any printed command counts). r1 rejects this ("The plan must not depend on that gap"). A natural test fails (measured above), so the builder stops at RED 6b.
- **Not viable:**
  - Adding the lines in this PR: measured stale, exit 1.
  - Listing the rows "not printed": they are about a rerun `mr` prints, and runs-owed's (P) rows are listed "printed".

**Recommendation: (A).**
- The rule text stays true.
- Each addition is recorded in a reviewed FOLLOWUP, as the w14s1 and mr-batch-2 (P) blocks are.
- The cost is one small process commit, kept apart from the fold.
- The gate script needs no change under (A) or (B).

**A side note on r1.** Its example of "batch-2 rows that pass only through a resolver gap", `p13s_hot_key_coin_runs`, is in fact allowlisted ("runs nothing printed", allowlist L622, an owed (P) line). That supports the owed-line route, and changes no option.

## Not done (held for the decision)
- I-1: no edit to the plan, the allowlist or FOLLOWUPS.
- Item 2, filing M-1 to M-6 and N-1 to N-3 as `mr-batch-3-plan-r1-deferred-minors` and in the plan's §3 table: not started, so that r1's fold stays one commit with one gate run. It is mechanical and does not depend on the decision.
- The gate (`plan-gate-batch-3.sh`) was not run, since nothing it checks changed. `git diff 2fe5b751..HEAD --stat`: this record only.

## Decided (architect batch3-plan-stop1, binding via the coordinator)
- **Ruling: (A), with two refinements.**
  - (1) `trace-runs-check.py`'s docstring is not touched. FOLLOWUPS L5335 already owns it; its "the two exceptions" becomes "the exceptions".
  - (2) The rule says "the build commit that writes a row's test", not "GREEN". The architect measured that an owed line goes stale at RED.
  - This changes one prior ruling (w14s1-runs's swap scope). It is owed to Brian as an FYI.
- **Process `433ad0f9`** (Fold list 1-2): `CLAUDE.md` L48-58, the third exception and the new wording; FOLLOWUPS L5335. The commit message is the coordinator's.
- **Fold r1 `3467870c`** (Fold list 3-13 and held item 2):
  - plan D2, D4, GREEN 6c, step 8, §7 and §9 bullet 5;
  - runs-owed's Surfaced and Classes lines, items (17)-(20), and its closing check;
  - the allowlist's B3 block comment (no entry changed);
  - `mr-batch-3-plan-r1-deferred-minors`: M-1..M-6 and N-1..N-3, titles quoted, plus its row in the plan's §3 table.

  r1's three fix texts are Fold list 3 (D2), 8 (§9) and 6 (step 8).
- **Checks:**
  - Every anchor occurred exactly once, asserted by the script. Edit 10 is scoped to the B3 Classes line: its two short anchors occur 3 times in the file, once in that line.
  - Every new text is in the architect's report, compared whitespace-normalised.
  - My script made two whitespace slips (item (16)'s indent, a blank line in the §3 table). Both were fixed before the commit.
- **Gate** (`plan-gate-batch-3.sh`, `CARGO_TARGET_DIR=/scratch/cache/batch-3-plan-target`, the fold's tree):
  - The first run failed step 2 to compile. The shared target held r1's scratch `mr-codec`, built at `/scratch/cache/batch3-plan-r1/wt` with `at5(fp_seats)`. I touched the crate sources' mtimes, with no content change, and logged a papercut.
  - The rerun:
    - PASS 2: "4336 tests run: 4336 passed, 34 skipped".
    - OWED 3: 26 PASS, 25 MISSING (the new rows).
    - PASS 1, 4-9, 11-15 (15: regtest 31 passed).
    - OWED 10: 16 owed lines, 2 quote entries.
    - "RESULT: OWED (2 steps owe build work; nothing failed)", exit 3.
  - `trace-runs-check.py`: exit 0, "630 misses: 0 new, 630 allowlisted; 0 stale allowlist entries".
- **`git diff 2fe5b751..HEAD --stat`:** `CLAUDE.md`, FOLLOWUPS, the plan, the allowlist and this record. No change to the gate script, TRACE or `trace-runs-check.py`.
- **PR #120:** its description gains one line naming `433ad0f9` (the report's "Fold needed"). It stays a draft, and no review was requested.
