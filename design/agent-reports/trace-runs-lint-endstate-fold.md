fold endstate: decisions 1-5 applied; printed-command rows 750 -> 730 listed "printed" + 20 "not printed"; allowlist 622 -> 602

# PR #110 (TRACE runs lint): end-state fold, explicit selection

Architect and fold author: Opus 5.5, xhigh. Branch `tools/trace-runs-lint`.

**Commits.**
- `f0a58f2d`: the decision, `design/agent-reports/trace-runs-lint-endstate-decision.md`, committed alone.
- `5bfe41d2`: the fold, one commit, with the gate output in its message.
- This report.

**Scratch:** `/scratch/cache/trace-runs-endstate/` (`logs/`, `gate/`, `tools/`, `mut/`, `probe/`, `red/`). No test under
`crates/` was edited.

## What the fold did
- **`scripts/trace-runs-rows.txt` (new): 750 entries, plus 14 comment lines.** This is definition 1.
  - It is seeded with the decision's seed rule (`tools/seed.py`): every row the old heuristics select, all
    "printed", except the 20 named rows, which are "not printed".
- **`scripts/trace-runs-check.py`.**
  - **Header:** the claim G1-G3/N1-N3, verbatim from decision §4; definition 1 (the list); the advisory check (the
    former definition-1 signal text, unchanged); definition 2 (unchanged); and Known limits split into definition 2's
    and the advisory check's.
  - **Code:** `--rows`, `read_rows`/`json_pairs`, and `trace_rows(…, listed)` and `check(…, listed)`. With no list,
    every flagged row is taken as listed "printed" (the seed rule the unit tests use).
  - **New reports:** UNLISTED, stale rows entries, a SHARED rule for either class, and a new summary line.
- **`scripts/trace-runs-allowlist.txt`: +0/−20**, the 20 "not printed" rows' entries.
- **TRACE L3911:** the Test cell gains " (also the re-mint line row below)". Its cell was shared with L3944, which is
  listed and allowlisted.
- **`scripts/test_trace_runs_check.py`: 57 → 65 tests.**
  - `ListTests` (8 tests, 12 cases) is new.
  - The fixture repositories get a seed rows file, and the main-path tests pass `--rows`.
  - The PrintedLine/Pin docstrings now say "advisory check". The SHARED assertion has the new text.
- **`.github/workflows/trace.yml`:** both `paths` lists and the comment gain the rows list.
- **`CLAUDE.md`:** the gate sentence.
- **FOLLOWUPS:** `trace-runs-lint-marker-column` is closed (Resolved line added). In
  `trace-runs-lint-known-limit-shapes`, items (4) and (5) are restated: (4) is an advisory miss, graded Minor; (5)
  lists the 20 "not printed" rows and says why the 4 `fh_7_*` rows stay.
- **PR #110 description:** rewritten with the claim, the numbers and the gate. The live body equals
  `/scratch/cache/trace-runs-endstate/pr-body.md`, apart from the trailing newline `gh` adds.

## RED, then GREEN
- **RED.** The final test file, run on `cb03855b`'s script (`red/`), gives **21 errors**
  (`logs/red-on-cb03855b.txt`): 11 from `ListTests`, which error on `--rows` or `read_rows` (the malformed-list test
  errors before its subtests), and 10 from the existing main-path tests that now pass `--rows`. The `ListTests` fixtures prove each required behaviour:
  - **An unmarked row is not judged:** `row_plain` is neither flagged nor listed, and the run exits 0.
  - **A listed row is judged whatever the advisory says:** `row_plain` listed "printed" fails as NEW.
  - **A listed row whose test runs nothing fails unless allowlisted.**
  - **Stale entries fail:** a stale rows entry (no such row, a retired row, either class), and an allowlist entry for
    a "not printed" row.
  - **SHARED applies in either class.**
  - **A missing list, a bad line, a third class or a cell listed twice exits 2.**
  - **The advisory reports as decided:** UNLISTED gives the exact line to add, exits 1, and exits 0 with
    `--report-only`.
- **GREEN.** 65 OK.
- **Mutations:** 12 of the new code; each turns a test red (`logs/mutations.txt`):
  - the list ignored;
  - no UNLISTED;
  - the exit code ignoring UNLISTED;
  - the exit code ignoring stale rows;
  - no stale rows;
  - SHARED counting "printed" only;
  - a cell listed twice allowed;
  - any class allowed;
  - a missing list read as empty;
  - "not printed" judged;
  - the advice missing its "not printed" branch;
  - retired rows treated as live.

## Advice lens, on real rows (`probe/`)
- **The probe.** I dropped one "printed" line (`m13a_create_print_closing_checklist`) and one "not printed" line
  (`fj1_stub_plate_passes_across_chain`) from a copy of the list. Result: exit 1, two UNLISTED lines, and the dropped
  printed row's allowlist entry reported stale.
- **Following both UNLISTED lines literally:** exit 0, at the head's figures.
- **No path passes silently.** Every path to a pass that skips a row needs an explicit "not printed" line, which
  review grades as decision §2 says.
- **Two messages made exact.**
  - The stale-rows advice is now conditional: "if the row's Test cell changed, re-key the line to the new cell; if
    the row is gone or retired, drop the line". Dropping a renamed, unflagged row's line would have left it unjudged.
  - The stale-allowlist cause now reads 'or the row is gone or not listed "printed"'.

## Row counts, before (`cb03855b`) and after (`5bfe41d2`)
| | before | after |
|---|---|---|
| printed-command rows | 750 (selected by heuristics) | 730 (listed "printed") |
| run a printed command | 128 | 128 |
| run nothing printed | 621 | 601 |
| name a test not found | 1 (L3665) | 1 (L3665, kept with its entry) |
| misses / allowlisted / new | 622 / 622 / 0 | 602 / 602 / 0 |
| rows listed "not printed" | — | 20 |
| advisory: flagged (quote/run note/hint/test) | 750 (130/166/383/464), as selection | 750 (130/166/383/464), 0 not listed |
| stale allowlist / stale rows / unparsed | 0 / — / 0 | 0 / 0 / 0 |
| unit tests | 57 | 65 |
| quote check | 189 pieces allowlisted, 0 new | the same |

**Allowlist.**
- This fold: +0/−20.
- Since `f9fc0bd4`: +205/−0. Fold r5 added 225; this fold removed 20.

**The list equals the seed.** The decision's re-check (§3) prints nothing for `comm -3`, and `grep -c '"not
printed"'` gives 20.

## Gate (final tree `5bfe41d2`, each run once, `gate/`)
- `python3 -I scripts/test_trace_runs_check.py`: exit 0, "Ran 65 tests", OK.
- `python3 -I scripts/test_trace_quote_check.py`: exit 0, "Ran 22 tests", OK.
- `python3 -I scripts/trace-quote-check.py`: exit 0. "4145 rows with a Quote column: 3524 quote spec text, 621 cite
  none; 187 rows with a quote the spec does not hold (189 pieces: 0 new, 189 allowlisted); 0 stale allowlist
  entries; 0 unparsed".
- `python3 -I scripts/trace-runs-check.py --list`: exit 0. "730 printed-command rows (listed "printed"): 128 run a
  printed command, 601 run nothing printed, 1 name a test not found; 602 misses: 0 new, 602 allowlisted; 0 stale
  allowlist entries; 20 rows listed "not printed"; 0 stale rows entries; advisory check: 750 rows flagged (130 by
  their quote, 166 by a run note, 383 by a hint, 464 by their test), 0 not listed; 0 unparsed".
- **Beyond the brief, because TRACE changed and `ci.yml` reads it:**
  - `cargo nextest run --locked --workspace --all-targets --all-features`: exit 0, 4229 passed, 34 skipped. It ran
    on the fold tree before the last two Python-only message edits; no Rust or TRACE text changed after it.
  - `ci/code-docs-check.sh`: ok; its self-test: exit 0.
  - `sha256sum --check ci/shared-ci.sha256`: exit 0.

## Deviations from the decision file
1. **The rows list's header writes the class names unquoted.** Quoted, the decision's `grep -c '"not printed"'` gave
   23 (3 comment lines), not 20.
2. **The header's first paragraph no longer names the decision's path.** CI's `ci/code-docs-check.sh` fails a script
   that names a docs file. It now says "Architect end-state decision of 2026-10-27, PR #110". The claim text is
   verbatim.
3. **The message wordings are this fold's.**
   - The decision gave the UNLISTED text in outline. The built text is: `UNLISTED: TRACE L<n> <cell> [<signals>]:
     looks printed and the rows list does not hold it: add ["<cell>", "printed"] to scripts/trace-runs-rows.txt
     (then its test must run the printed command), or ["<cell>", "not printed"] if the row is about no command mr
     prints`.
   - The stale-rows message, the stale-allowlist cause and SHARED ("another listed row's too") are as above.

## STOPs
None. Brian's alone: none arises.
