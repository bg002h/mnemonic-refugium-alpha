architect trace-runs-endstate: 5 answered; 1 prior rulings changed

# PR #110 (TRACE runs lint): the explicit-selection end state

Architect and fold author: Opus 5.5, xhigh. Brief: coordinator `briefs/trace-runs-lint-endstate.md` (Brian agreed the
plan 2026-10-27: stop the phrasing race, make selection explicit, one review against the claim below). Read at
`cb03855b`. Scratch: `/scratch/cache/trace-runs-endstate/` (`logs/`, `tools/`).

**Re-measured at `cb03855b`, each run once (`logs/head-list.txt`):** `trace-runs-check.py --list` exit 0, "750
printed-command rows (130 by their quote, 166 by a run note, 383 by a hint, 464 by their test): 128 run a printed
command, 621 run nothing printed, 1 name a test not found; 622 misses: 0 new, 622 allowlisted; 0 stale allowlist
entries; 0 unparsed"; unit tests 57 OK; quote check exit 0 (189 pieces allowlisted); allowlist +225/-0 since
`f9fc0bd4`. All of the brief's figures hold.

**Prior rulings.** Fold r2's rulings 1-3 and decision C govern definition 2 (how a row's test is judged) and stand.
**Changed (1): B3's first C/I bullet.** A row "unselected while it pins a printed command with no entry" is now
**Minor**: it is an unlisted row, and the fix is to list it. This is the plan Brian agreed (the advisory check's
misses are Minor). Every other B3 class keeps its grade. Fold r5's architect decision (the test signal as part of
definition 1) is superseded; it was not a binding ruling.

## 1. The definition: a list keyed on the Test cell, `scripts/trace-runs-rows.txt`

**Format.** One JSON pair per line, `["<Test cell, backticks dropped>", "printed" | "not printed"]`, sorted, with `#`
comment lines, like the two allowlists.

**What it means.**
- **Printed-command rows:** the live rows of TRACE's Quote tables whose Test cell the list holds as "printed".
  Nothing else selects a row.
- **Stale entry:** an entry whose Test cell no live row holds (the row is gone, retired or re-keyed). It fails.
- **Malformed list:** a missing file, a line that is not such a pair, or a Test cell listed twice. Exit 2.
- **Shared Test cell:** a listed Test cell that two live rows hold makes both rows UNPARSED, whichever the class.
  This is review r1 I2's rule, kept, so an entry cannot cover a second row.

**Why a list, not a TRACE column.**
- **TRACE is shared and its table form is fixed.** It has 217 Quote tables in 6 header shapes (measured);
  `trace-quote-check.py` parses it, every phase reads it, spec PRs edit it (#112's `722401e0` is in flight).
- **A column touches all 217 headers and all 4,126 live rows; a cell mark about 730 rows.** Either conflicts with
  in-flight TRACE work and changes the form authors copy. A list is one new file keyed on the Test cell exactly as
  `trace-runs-allowlist.txt` already is (SHARED and stale rules reused); a rename turns the old key stale, so it
  cannot drop a row silently.
- **A column adds only visibility inside TRACE**, which `grep <test> scripts/trace-runs-rows.txt` gives too.

**One TRACE cell.** The Test cell `jf3_r1_upgrade_remint_line_follows_the_keys_that_prove_plates` is held by two
live rows: L3944, which is selected and allowlisted, and L3911, which is not. Keying by Test cell would make both
UNPARSED. L3911's cell gains the mark " (also the re-mint line row below)", which test-name extraction ignores
because it is in brackets. L3911 holds no quote-allowlist entry, so the quote check is unchanged.

## 2. The heuristics' new role: an advisory check that FAILS on an unlisted flagged row

**What it does.**
- The quote, run-note, hint and test signals are unchanged, and are renamed "the advisory check".
- A live row it flags that the list does not hold, in either class, is reported:
  `UNLISTED: TRACE L<n> <cell> [<signals>]: … add ["<cell>", "printed"], or ["<cell>", "not printed"] if the row is
  about no command mr prints`
- That report exits 1 (`--report-only`: 0).
- A "not printed" line silences the flag, and its row is not judged.

**Why it fails rather than warns.** Brian's first priority is no false PASS. Today a new flagged row whose test runs
nothing fails CI; a warning would let a forgotten listing pass. Failing costs one line per false flag, and the report
names it. It is not the phrasing race again: the advisory decides what is reported, never what is judged, its recall
is claimed nowhere, and on the head every flagged row is listed, so it has no false FAIL by construction.

**Review grades.**
| Finding | Grade |
|---|---|
| Advisory miss: a row it does not flag, unlisted, that pins a printed command | **Minor** (list the row) |
| Advisory false flag | By design ("not printed"); Minor if the advice is unclear |
| A "not printed" line this PR or a later one writes, whose row is about a command mr prints and whose test runs none | **C/I** (an entry that hides an owed run, graded like an allowlist entry) |
| A "printed" row that owes no run | **Minor** (fails closed; moving it to "not printed" drops its allowlist entry) |

**The 24 rows fold r5 called over-selected.** I read every test's PINNED hits (`tools/why_pinned.py`,
`logs/over24-why.txt`) and every Rule cell.
- **20 → "not printed".** Their allowlist entries are dropped.
  - 18 are absence checks. Each hit is a `lacks(…)` or an `assert!(!t.contains(r))` loop over words that must not
    appear, and no row prints a command it runs. The `fi_*` rows' printed pointer is `see "…" in `mr --help``, which
    is not an `mr <verb>` command, and FI-10's own rows check it.
  - 2 are setup rows: `fj1_stub_plate_passes_across_chain` and `fj1_stub_surplus_only_without_any_cards_stub`.
    `z_plate` (`fj1_read.rs:672`) types `mk encode` to mint a foreign plate whose stub no card has, so no kit prints
    that command.
- **4 stay "printed", with their entries.** These are the `fh_7_pr67/69/70/71_*` rows, L5568-L5571. Fold r5
  mislabelled them. Each quotes "one wrong-card case of each superseded PR followed by the procedure". That
  procedure is "the procedure `mr --help` prints" (spec L8899-8913), and the test types its `md` steps itself
  (`fh_items.rs:446`, `:138`). They are the same shape as `fh_6c_*` (L5566-L5567), which run-note selection takes
  and which are allowlisted.

**The 1 row naming a test not found** (L3665, `jf2_m3r1_m3_ordinal_ranked_over_printed_plates`): it stays "printed",
with its entry.
- Its test is a unit test under `src/` (`crates/mr-cli/src/member.rs:1079`), and the lint reads only
  `crates/*/tests`. The test checks `#k` ranking and runs no `md` command.
- The row is about the `--seat '@i=…#k'` directive inside the `md` command mr prints, so it owes a run. The entry is
  the honest record of that debt.

## 3. Seeding, and how a new row gets listed

**The seed.** The list holds exactly the 750 rows `cb03855b` selects:
- 730 are "printed";
- 20 are "not printed" (§2);
- nothing is added or removed beyond these.

**Effect on the allowlist.** 622 → 602 (−20, +0).

**Re-checkable.** These two commands must print nothing:
```
comm -3 <(sed -n 's/^L[0-9]* [A-Z ]*\(runs\|PIN\|NOT FOUND\) \(.*\) \[.*/\2/p' logs/head-list.txt | sort) \
        <(python3 -c 'import json;[print(json.loads(l)[0]) for l in open("scripts/trace-runs-rows.txt") if l.startswith("[")]' | sort)
grep -c '"not printed"' scripts/trace-runs-rows.txt   # 20
```

**A new row.** Its author lists it in the PR that writes it: "printed" when it is about a command mr prints, and then
its test must run it (the allowlist only shrinks). If they forget and the advisory flags the row, CI fails with
UNLISTED and the line to add; if the advisory does not flag it, nothing fails (N1 below, Minor). A renamed or
retired row's line goes stale and fails.

## 4. The claim (header and PR description; the next review grades against this and nothing wider)

> **What this check guarantees.**
> (G1) The printed-command rows are the live rows of TRACE's Quote tables whose Test cell
> `scripts/trace-runs-rows.txt` lists as "printed" (definition 1). The list decides; no heuristic does.
> (G2) Each such row's tests are judged by definition 2. The check fails unless one of them runs a printed command or
> the row's miss is in `scripts/trace-runs-allowlist.txt`.
> (G3) It fails on a stale or malformed list or allowlist entry, on a listed Test cell that two live rows hold, on a
> listed "printed" row that names no test or cannot be read, and on a row the advisory check flags that the list
> does not hold.
> **What it does not guarantee.**
> (N1) That the list holds every row about a command mr prints. A row the advisory check does not flag, and that
> nobody listed, is not judged.
> (N2) That every "printed" row owes a run. The seed is the rows the old heuristics selected, so some hold an entry
> they do not owe; this fails closed.
> (N3) That definition 2 is exact: see its Known limits, including that any printed command counts, not only the
> row's own.

## 5. Fold r5's test-body heuristic: keep it, as part of the advisory check (and as the seed's source)

**Not a tie, so the "smallest code" rule does not apply.** Of the seed's 730 "printed" rows, 209 were selected by the
test signal alone (187 run nothing printed; the 20 "not printed" rows came from this group too).
- It is the only signal that sees a row whose TRACE text names no command, so it is the only guard against a
  forgotten listing when a build PR's test pins a printed command the row's text does not name.
- Removing it deletes about 70 lines of code, about 25 header lines and the 20 `PinTests` fixtures. Keeping it costs
  no new code: it is built, fixture-pinned and mutation-tested (fold r5's 14 mutations).

## What changes (fold: one commit, then the report)
- `scripts/trace-runs-check.py`: header = the claim, definition 1 (the list), the advisory check (the former
  definition 1), definition 2 (unchanged), split Known limits; code: `--rows`, `read_rows`, `trace_rows(…, listed)`,
  UNLISTED, stale rows entries, summary line. New `scripts/trace-runs-rows.txt` (750 lines); allowlist −20; TRACE
  L3911 one Test-cell mark; tests: RED `ListTests` first, fixture repositories get a rows file.
- `.github/workflows/trace.yml` paths and comment, `CLAUDE.md` gate sentence; FOLLOWUPS `trace-runs-lint-marker-column`
  closed, `trace-runs-lint-known-limit-shapes` (4)/(5) restated; PR #110 description: the claim and the numbers.

Brian's alone: none arises.
