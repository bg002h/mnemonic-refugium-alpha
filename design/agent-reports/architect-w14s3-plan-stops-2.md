**⚠ Important (fixed here): the first report's edit list fails the plan gate (statuses `resolved`); this list replaces it.**
architect w14s3-plan-stops-2: 8 answered; 0 prior rulings changed

# Architect follow-up: fold questions on the W-14 s3 plan STOPs Q1, Q2

Worktree `/scratch/cache/w14s3-plan` @ be6885f7. Supersedes the edit list of `architect-w14s3-plan-stops.md`; its Q1 (b) and Q2 (b) rulings stand. The folder applies the 27 edits by running the block below, unchanged, from the worktree root (`python3 -I <file>`). It refuses unless every anchor occurs exactly once. Then run `bash scripts/plan-w14s3-gate.sh plan`.

## Answers
1. **Statuses.** Coverage L201 becomes `applied:G5` (m3) and L204 `applied:G3` (m6). FOLLOWUPS Status stays `deferred-minor` now. The build's G5 and G3 commits set it to `closed`, as `-r1-m1` (`applied:G4`) does. Why: check.py L207 allows only `applied:(P1|G\d|B)` or `parked:`. L331-334 want `deferred-minor` before the step and `closed` at it (neither id is in OWED, L45). The code lands at G5 (the flag) and G3 (`mr child`), so those are the closing steps. Dry run: `followups G5` now reports both `deferred-minor ... want closed`, so the gate will enforce the close. Edits E10, E12, E21, E22, E25 and E26 (Disposition lines, no status change).
2. **PLAN "Open questions (STOP)".** The header becomes "Decided questions", and each "Recommendation:" line becomes a "Ruled (b)" line (E15-E17). Line 8's pointer is updated (E9), and the minors list moves m3 and m6 to "Applied" (E18, E19).
3. **Plan L158 "G11 exit 1".** Keep it. That column is "Wrong build it catches", so it names a wrong build: spec 8.1 L464 requires G11 exit 2. Only append the no-root case (E14).
4. **Spec 8.1 new row.** There is no new row. Extend `w14s3_child_exit_rule` (spec L459, E7) with the ruling's exact case. Why: a new 8.1 row breaks the hard-coded counts. Those are check.py L132 (23/25/4), gate.sh L109-110, L117 and L129 (27, 23), the self-test L56-57 (27) and the plan's 23/27/"eight G3 rows" at 9 sites. Each is a script or plan edit that would re-earn the gate. `exit_rule` is already the 4.2 exit-code row at the same step (G3), and Q2 is a 4.2 exit case. The RED/GREEN evidence is the same test with one more case. This changes edit detail only, not the ruling (exit 1, the same text).
5. **Plan G3 table new row.** None, for the same reason. The `w14s3_child_exit_rule` row (plan L153) gains the fixture and the wrong build (E13). G3's step text gains "and FOLLOWUP `w14s3-spec-r1-m6`" (E10).
6. **Spec L464 separator.** Yes: one space after "help text.", then the sentence, then ` |` (E4).
7. **Manual owed line.** Add no new FOLLOWUPS entry. Any `### \`w14s3-spec-*\`` entry would need its own FU coverage row (check.py L155-156, L235-237). The manual work is already item (17) of `w14s3-build-impact`, which is `owed-to-build` and closed at B by `followups B`. E27 appends the exact instruction to that item's line. E20 adds it to the plan's Manual lockstep section, which step M reads. I did not open the toolkit's `45-mr.md`. The first report cited its refusals list near L7421, so step M finds the line by its content.
8. **Coverage Q row.** Confirmed as proposed, with target `w14s3_child_exit_rule` (see 4) (E23). E24 adds a second Q row for Q1's new sentence ("G11 is for `--root` runs only").

## Other fixes to the first list (found while dry-running)
- The spec edits go straight into this plan PR, not into `PLAN_w14s3-edits.tsv` for P1. `coverage` runs in every mode and needs each Q quote in the spec now (check.py L186-188). E8 records this in the plan's header.
- The first list's 4.2 item 3 rewrite ("then master's refusals:" → "then the nothing-to-walk refusal …, then master's refusals:") would break coverage L77's quote "The hint lines (3.2), then master's refusals". E6 appends a sentence after T23 instead.
- The new 3.2 bullet goes before "- **AT27, a later card**", not inside the "No fingerprint, default walk" bullet, because edits.tsv T1 rewrites that bullet at P1 (E5).
- The code (`requires = "root"` in create.rs; the refusal in child.rs) is build work. The plan's G5 text names `requires` (E11). G3's "3.2's texts" already covers the refusal.

## Dry run (copy at /scratch/cache/w14s3-plan-dryrun, deleted after; real worktree untouched, `git status` clean)
`applied 27 edits to 4 files`. `git diff --stat`: FOLLOWUPS 4, coverage 6, plan 30, spec 17 changed lines (36 insertions, 21 deletions).
`bash scripts/plan-w14s3-gate.sh plan` rc=0: PASS plan-no-code-blocks, check-selftest, rows, steps, coverage, trace-quote, trace-runs, build-mr, edits-pre, followups-p0, spec-gate-default, spec-gate-selftest; `GATE plan: PASS`.
`python3 -I scripts/test_plan_w14s3_check.py` rc=0: `self-test: all plants caught`, 0 FAIL lines.
Extra: `coverage` reports "219 lines, quotes, targets and rows all resolve"; `rows` reports "8.1 23, gate 25, plan 4".

## Edit set (apply.py; E-numbers in order; `\t` is a tab, `\n` a newline)
```python
# Run from the worktree root: python3 -I apply.py. Each anchor must occur exactly once.
S, P, C, F = "design/SPEC_w14_stage3_root.md", "design/PLAN_w14s3.md", "design/PLAN_w14s3-coverage.tsv", "design/FOLLOWUPS.md"
E = [
 # E1-E4 Q1 spec
 (S, "no co-signer's seat is grown in this run\"\n",
     "no co-signer's seat is grown in this run\"; G11 is for `--root` runs only: without `--root` the flag is a parse error (the argument parser's missing-requirement text naming `--root`, exit 2, before any prompt), as `--root-first-card`.\n"),
 (S, "and no co-signer seat is root-made (STOP 11).", "and no co-signer seat is root-made (STOP 11); without `--root`, see 3.3."),
 (S, "    note writes it (D4; MD18 (b)).\n",
     "    note writes it (D4; MD18 (b)).\n12. **`--accept-grown-cosigner` without `--root`**: the parser's `requires`, as\n    `--root-first-card` (architect w14s3-plan-stops Q1).\n13. **Empty walked set**: the nothing-to-walk refusal (architect\n    w14s3-plan-stops Q2).\n"),
 (S, "G11 exit 2; G6 warning exit 0; `create --help` lists `--accept-grown-cosigner` with 3.3's help text. |",
     "G11 exit 2; G6 warning exit 0; `create --help` lists `--accept-grown-cosigner` with 3.3's help text. `create --accept-grown-cosigner` without `--root`: exit 2, stderr contains 'the following required arguments were not provided' and '--root', no prompt. |"),
 # E5-E7 Q2 spec
 (S, "- **AT27, a later card** (stdout, a failure; replaces\n",
     "- **Nothing to walk** (exit 1, a plain `Failure` on stderr; with a card, no\n  `--letters`, the walked set empty):\n  \"mr: nothing to check: every seat of this card is letter A or the hot seat, and no root grows either: bring another card of this Refugium, or run without a card and give `--letters`\"\n- **AT27, a later card** (stdout, a failure; replaces\n"),
 (S, "T23 (some walked seat fails and none matches, STOP 3; exit 1).",
     "T23 (some walked seat fails and none matches, STOP 3; exit 1).\n   The nothing-to-walk refusal (3.2; the walked set empty, exit 1) comes\n   ahead of both of master's."),
 (S, "includes a no-fingerprint `--letters` letter (exit 1) and a mixed letter (exit 1). |",
     "includes a no-fingerprint `--letters` letter (exit 1) and a mixed letter (exit 1); and a card whose seats are letter A and the hot seat only, the hot seat fingerprinted, no `--letters`: stderr has the nothing-to-walk text, no per-seat or per-letter line, not 'nothing to check: this card carries no fingerprints', exit 1. |"),
 # E8-E20 plan
 (P, "(closed at r3, landed by PR 158):", "(closed at r3, landed by PR 158;\nQ1 and Q2's texts added by this plan's PR):"),
 (P, "the two points it cannot decide are\nQ1 and Q2 under \"Open questions (STOP)\".",
     "the two points it could not decide,\nQ1 and Q2, the architect decided (\"Decided questions\")."),
 (P, "   Closes items (4), (5).\n", "   Closes items (4), (5) and FOLLOWUP `w14s3-spec-r1-m6`.\n"),
 (P, "warning, G6, G10b, G11, the flag's help text,", "warning, G6, G10b, G11 and the flag's `requires = \"root\"` (3.3), the flag's help text,"),
 (P, "   Closes item (9).\n", "   Closes item (9) and FOLLOWUP `w14s3-spec-r1-m3`.\n"),
 (P, "| the 4.2 table, one run per cell | exit 0 with a failed letter; a no-fingerprint named letter counts as matched | G3 |",
     "| the 4.2 table, one run per cell; a card of letter-A and hot seats only, no `--letters` | exit 0 with a failed letter; a no-fingerprint named letter counts as matched; an empty walk prints no nothing-to-walk text | G3 |"),
 (P, "G5 not overridable; G11 exit 1; flag missing from help | G5 |",
     "G5 not overridable; G11 exit 1; flag missing from help; a no-root run without the parser's missing-requirement text naming `--root` (master: 'unexpected argument'; option (a): G11's text) | G5 |"),
 (P, "## Open questions (STOP)\n", "## Decided questions (were STOP; `design/agent-reports/architect-w14s3-plan-stops.md`)\n"),
 (P, "  Recommendation: (a), no new row. Both exit 2 and fail closed; this plan builds (a) unless told otherwise.\n",
     "  Ruled (b): the flag is `requires = \"root\"`; spec 3.3 G11 and 4.3 step 6. Built at G5, row `w14s3_create_g5_g6_root_form`.\n"),
 (P, "  Recommendation: (b), as a spec text decision before the build; this plan builds (a) unless told otherwise.\n",
     "  Ruled (b) with a replaced text: spec 3.2's nothing-to-walk refusal, exit 1 (4.2 item 3). Built at G3, row `w14s3_child_exit_rule`.\n"),
 (P, "`-r1-m4` (T1) and `-r1-n1` (T2) in P1;", "`-r1-m3` (Q1, G5); `-r1-m6` (Q2, G3); `-r1-m4` (T1) and `-r1-n1` (T2) in P1;"),
 (P, "Parked to Fold J (held): `-3`. `-r1-m3` and `-r1-m6`: Q1 and Q2.", "Parked to Fold J (held): `-3`."),
 (P, "flag-coverage lint (`ci/doc-flag-lint.test.sh`) must see it.",
     "flag-coverage lint (`ci/doc-flag-lint.test.sh`) must see it. The `mr child` refusals list gains\n3.2's nothing-to-walk text, last (it exits 1)."),
 # E21-E24 coverage tsv (\t is a tab)
 (C, "FU\tw14s3-spec-r1-m3\tFOLLOWUPS\tparked:STOP Q1 of PLAN_w14s3 (answer before the build)", "FU\tw14s3-spec-r1-m3\tFOLLOWUPS\tapplied:G5"),
 (C, "FU\tw14s3-spec-r1-m6\tFOLLOWUPS\tparked:STOP Q2 of PLAN_w14s3 (answer before the build)", "FU\tw14s3-spec-r1-m6\tFOLLOWUPS\tapplied:G3"),
 (C, "to print its words unchecked\t3.2\tw14s3_child_exit_rule\n",
     "to print its words unchecked\t3.2\tw14s3_child_exit_rule\nQ\tmr: nothing to check: every seat of this card is letter A or the hot seat, and no root grows either: bring another card of this Refugium, or run without a card and give `--letters`\t3.2\tw14s3_child_exit_rule\n"),
 (C, "no co-signer's seat is grown in this run\t3.3\tw14s3_create_g5_g6_root_form\n",
     "no co-signer's seat is grown in this run\t3.3\tw14s3_create_g5_g6_root_form\nQ\tG11 is for `--root` runs only\t3.3\tw14s3_create_g5_g6_root_form\n"),
 # E25-E27 FOLLOWUPS
 (F, "Exit 2 either way; conditions: (1) the flag given (2) without `--root`.\n",
     "Exit 2 either way; conditions: (1) the flag given (2) without `--root`.\n- **Disposition:** decided by the architect (`design/agent-reports/architect-w14s3-plan-stops.md` Q1 (b)): the flag is `requires = \"root\"`, the parser's text, exit 2 (spec 3.3 G11, 4.3 step 6). Closed by step G5 of `design/PLAN_w14s3.md`.\n"),
 (F, "name letters in `--letters`\".\n",
     "name letters in `--letters`\".\n- **Disposition:** decided by the architect (`design/agent-reports/architect-w14s3-plan-stops.md` Q2 (b)): spec 3.2's nothing-to-walk refusal, exit 1, replaces the text above (with a card, a named letter on no seat prints T17, so `--letters` alone is wrong advice). Closed by step G3 of `design/PLAN_w14s3.md`.\n"),
 (F, "(lockstep PR, `ci/toolkit-manual.rev` bump): `owed-to-build`.",
     "(lockstep PR, `ci/toolkit-manual.rev` bump; the `mr child` refusals list gains 3.2's nothing-to-walk text, last): `owed-to-build`."),
]
src = {}
for f, a, n in E:
    t = src.setdefault(f, open(f, encoding="utf-8").read())
    c = t.count(a)
    if c != 1:
        raise SystemExit("anchor found %d times in %s: %r" % (c, f, a[:60]))
    src[f] = t.replace(a, n)
for f, t in src.items():
    open(f, "w", encoding="utf-8").write(t)
print("applied %d edits to %d files" % (len(E), len(src)))
```

## Open points: none. Fold: yes (the block above, then the plan gate; the fold commit carries the gate output).

## Essential files
- scripts/plan-w14s3-check.py:129-145, 176-227, 302-344
- design/PLAN_w14s3.md:3-8, 84-99, 151-158, 204-205, 218-244, 248-252
- design/SPEC_w14_stage3_root.md:159-166, 200-208, 318-330, 352-354, 457-464, 1010-1013
- design/PLAN_w14s3-coverage.tsv:28, 48, 77, 201, 204
- design/FOLLOWUPS.md:6981, 7035-7061

Counts: 0 Critical, 1 Important (first edit list fails the gate; fixed by this list), 0 Minor, 0 Nit; 8 questions answered; 27 edits; 0 prior rulings changed.
