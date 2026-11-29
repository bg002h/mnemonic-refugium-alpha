r2 s2: 0C/0I/2M/3N

# W-14 stage 2 slim plan, review r2, slice S2 (steps 6-10, their §5 rows and §6 entries, §7 coverage map, §8, §9, §11-§13)

Reviewer: Opus 5.5 (xhigh), independent. Worktree `/scratch/code/shibboleth/mr-plan-w14-stage2`, branch
`plan/w14-stage2`, head `75dbe3ec`. Nothing tracked was edited and nothing was committed. Brief:
`coordinator/briefs/w14-stage2-plan-r2.md` (`9788143a`). I built nothing. I copied the plan target's
`mr 0.1.0-dev (7867e406)` (crates/ = `dd7cf5c7`'s) to `/scratch/cache/w14s2-plan-r2-s2/` and ran it there; that
directory is now removed.

## Measured (this review, base binary)
- **Plan row `w14s2_gift_later_no_plate_check_runs` (fold r1).** I built a QSG-like card: typed `gift-solo`
  template, `--delta-blocks 52560`, 5842e27a293e9313 / 941f11a60e10e61c. On it I built a QSGA-like addendum with
  roles `alice=creator:A`, `erin=cosigner:H`, `zed=helper`: 73254c2c98416e7d / 13a25e332d97cec6.
  - `mr verify <QSGA> --network regtest --set-id 73254c2c98416e7d --seeds "<A>,<H>" --card <QSG>`: exit 0,
    "verify: passed". With `--seeds "<H>"` alone, the same.
  - On the addendum, the kits print "mk1 plates: none", plus "if this kit is new to this set: mk1 plates: seat @0"
    for a new holder. So `dana=gift:A,H` (not new) holds no mk1 plate, and `erin=gift:H` (new) holds seat @0's plate.
    Rows at step 5 and step 6 between them pin the predicate.
  - An heir `erin=heir:H` on that addendum is refused at base: "heir erin's kit would hold every seat". The
    every-seat check is per shape, and the gift is exempt.
- **`w14s2_carry_over_no_names`' successor (r2 S2 M-2's inputs).** QMS-like card with no `name`/`fixed` lines and
  `bob=cosigner:H`: 85a1f858a1609aec / b52e3de99162f8a2, shape ids c34ab4d0 and 5e0831ee, which match TRACE. The
  successor ran with `--supersedes <QMS> --no-other-addenda --replace @1 --word1 @1=zoo`, `--keys` K0 and the new
  seat's key at round 1 (`[244c267a/270028'/1'/33']…`, seed ff×32), `--role alice=creator:A --role bob=cosigner:P`
  and `--no-other-cards-on-these-paths`. Result: exit 0, set id 97a99053b9498c8a, new shape ids cd13f20f and
  4aa299ce. The row can be built as §5 describes it.
- **QMS3 (three blocks)** builds: exit 0.
- **Preset vs typed template.** `--template-preset owner-heir` and the typed owner-heir template with
  `--delta-blocks 65536` both give 12e077a8f40017f9. That supports the gift fixtures' "measured with the template
  typed and `--delta-blocks 52560`" ids (QGF, QSG, QSGF).
- **U1 (no-plate upgrade label's `mr export`).** I encoded U1 with `md encode` (fp 0d9250da) and upgraded it with
  `--seat-map H --role alice=creator:H` (the base needs creator letters): 37bdfecde64b6342. Then I ran
  `mr export <card> --network signet --seeds "<H>" --height 323000 --time 1793000000` with no `--keys`: exit 0. The
  no-plate export on an `upgrade` card runs as printed.
- **`--shapes` preset block and the Δ line (base).**
  - Block `preset owner-heir`, `slots none`, `delta-blocks 52560`: set id 991a8997f190336a, and stdout line 6 is
    still "Δ = 65,536 blocks … from the preset". This is the r3 bug.
  - The same block without `delta-blocks`: 12e077a8f40017f9, "delta: 65,536 blocks", the line printed.
- **Step 0 merge, simulated for my slice.** I merged the plan head's spec and TRACE onto `origin/build/batch-3`
  (`1450a152`; one conflict block each, resolved with batch 3's block first). Then I ran gate steps 11 and 12's
  quote checks against the merged files. Coverage: 393 of 393 quotes found. Plan: 178 of 178 «…» found.
- **Batch 3's stop-1 class** (a RED's TRACE edit removes text the plan quotes, so gate step 12 fails). I blanked
  the Quote cells of the 11 rows D8 re-quotes. No plan «…» quote is then lost from both the spec and TRACE.
- **Cross-checks.**
  - Each step's RED list, its §5 entries and its gate rows are equal for steps 6, 7 and 8 (8/11/3).
  - The spec PR's 11 quote-allowlist entries are all assigned to a RED: 1, 2, 5, 6, 7.
  - All 17 owed runs lines are dropped by RED 8, so "nothing OWED after GREEN 8" holds.
  - Of the 61 hunks of `git diff dd7cf5c7 f15d02c1 -- spec`, every hunk but L33953 (item 11 prose) holds a map
    quote.
- **`f15d02c1` against architect w14s2-freeze** ("The plan PR's edits"). Each `~~~` new text occurs at `f15d02c1`
  and at HEAD; each replaced text is gone or survives only as the new text's prefix. MD-1's `--shape 2` is in TRACE.
  Faithful.
- **Fold r1 against architect w14s2-plan-md E9-E15** (my slice): applied. E10 and E12 are composed with S2 I-2's
  row (§9 names both printed plan rows; step 10 says 80 = 69 + 11). E13 is on map lines 48, 61 and 78. E14 and
  E15 are in FOLLOWUPS.
- **Toolkit.**
  - The toolkit's `manual` workflow does not lint `mr` ("its chapter is linted by mnemonic-refugium's CI").
    Step 9's "green CI on the toolkit PR head" can therefore pass before mr master has the flag.
  - `docs/manual/Makefile` has `audit`, and `ci/doc-flag-lint.test.sh` exists at `eddc20f7`.
  - Gate step 14 resolves `TOOLKIT_LINT_REV` with `git archive` in `TOOLKIT_REPO`, which a worktree branch
    satisfies.

## r1 Importants in this slice: closed, no new defect from the fold
- **I-1 (gate exits after GREENs 4-8).** §4 now gives exit 1 with step 14 the only FAIL, and step 10 sets
  `TOOLKIT_LINT_REV`. Gate step 14's code matches.
- **I-2 (later-card no-plate check).** The plan row exists in §4, §5, the gate rows, D3, §9 and map line 159. Its
  command and fill run as stated (measured above). Its RED and mutant are the right ones: chainrun's
  `heir_check_lines` reads gifts from GREEN 2, and step 5's row pins the with-plate form.
- **I-3 (allowlist diff base).** Step 10 now diffs from step 0's merge commit. The REDs only drop lines, so the
  check holds.

## Minor
- **M-1 [plan] A named refuge's table headings are pinned by no row (coverage lines 131 and 139).**
  - The headings are §5c's "who holds each key of refuge <k><q>:" and "who can spend refuge <k><q> alone, …"
    (L16296, L16312). They carry the name in the kit notes and on stdout. GREEN 7 names "the stdout tables'
    headings" as step-7 work (architect w14s2-r3 on r3 S2 M-1).
  - Map lines 131 and 139 map them only to `w14s2_iat_table` and `w14s2_alone_spend_table` (step 3, card X, no
    name). `w14s2_refuges_block_multi` says only "refuge 0's tables".
  - A GREEN 7 that leaves <q> out of both headings passes every row and the gate. The output is text only: the
    refuge number is still right, and no command, card or binding changes.
  - Fix: add to plan row `w14s2_wloud_flag_two_refuges` (§5 step 7): "every kit's notes and stdout each hold a line
    ending "who holds each key of refuge 1 \"Bob's gift\":" and a line holding "who can spend refuge 1 \"Bob's
    gift\" alone, counting every seed"; mutant also: <q> left out of the tables' headings". Append
    ", w14s2_wloud_flag_two_refuges" to map lines 131 and 139.
- **M-2 [plan; origin: spec TRACE] The Δ line's positive `--shapes` case is unpinned, so an over-correction passes.**
  - `w14s2_preset_delta_line_shapes_block` pins the negative case: a block with its own `delta-blocks`, no line.
    `w14s2_delta_default` pins `--template-preset`.
  - No row pins a `--shapes` block `preset …` without `delta-blocks`. Since there the preset writes the run's Δ,
    the line must print (§7 *Template presets*; measured at base: printed).
  - A GREEN 8 that prints the line only on a `--template-preset` run passes all rows, so the mutant "condition
    unchanged" is not the only plausible wrong build. The output is a missing informational line only.
  - Fix: add to §5 step 8, as plan text binding for that row's test: "the same file without its `delta-blocks
    26280` line: exit 0, set id 991a8997f190336a (measured at base with the block's `delta-blocks 52560`), stdout
    holds once «Δ = 52,560 blocks ≈ 347 … 383 days at 9.5 to 10.5 minutes per block, from the preset»; mutant also:
    the line printed only when `--template-preset` was given". Alternatively, make this a plan row
    `w14s2_preset_delta_line_shapes_block_default` (O, step 8, not printed).

## Nits
- **N-1 [plan] (r1 S2 N-1, re-graded; the fold changed its numbers).** Step 10's "80 rows (69 TRACE, 11 plan), its
  Kind counts by script from the section" still reads the six *Typed results* rows (Phase W14S2) into "the
  section". After the REDs the section holds 86 W14S2 rows. The explicit 69 + 11 points to the right reading, and
  the result is a bookkeeping table only, so it stays N (not C/I). Fix: "from the section above *Typed results*".
- **N-2 [plan]** `w14s2_shapes_name_unicode_length`: write "é" as U+00E9. A decomposed "é" (U+0065 U+0301) makes
  40 × "é" 80 scalar values, which is refused. That fails closed.
- **N-3 [plan]** §8 says MD-1 to MD-4 have "their rows GREEN at steps 7 and 8". MD-2 is six tests that change at
  steps 2 and 6, not rows. Say so.

## Checks (slice S2)
1. **Coverage.**
   - I sampled 70+ map lines against the spec and each mapped row's TRACE Rule or plan text: 7, 8, 11-24, 26,
     29-34, 38, 42-44, 48, 51, 61, 78, 99, 104, 113, 131, 139, 151-171, 196, 199, 205, 210, 212, 214-233, 241, 251,
     252, 257, 264, 265, 267-270, 275, 277, 284, 325-341, 365, 383, 388, 389. The machine passes are above.
   - Line 8's "the suggested delta is …" in the min-delta refusal: the refusal line itself reads "suggested: …".
     The run prints the "the suggested delta is" line beside it (measured), so the mapping holds.
   - No normative §11.2 sentence or hunk lacks a line. M-1 is a mapping gap; r1 S2 M-3 and M-4 remain filed.
   - Steps 6-8 print these commands: the root and later-card no-plate heir checks, the no-plate `export` (label,
     open note, closing line) and both extras forms. Each is run by a row. U1's label `export` is not run by a row
     but is measured runnable above.
2. **Step order and placement.**
   - Every step 6-8 row asserts only on code that exists by its step. Where an earlier GREEN may already make a leg
     pass (the md1-copy row's sealed leg, the bag labels' "<name> (<role>)"), each row still has a leg that fails at
     its RED, as §5 says.
   - §6: the nine step-6 tests (re-mint item, `--heir-card` refusals; three of them through golden 6's bases) and
     jf4 (note 7) sit at their steps with spec-decided values.
   - No test pins the shapes key list or any help line (grep of the tests), so "no test changes" at step 7 is right.
   - No corpus vector holds a step-6 text that changes: m10a_kit_vec_card_length's "executor for heir bob" is a
     one-role heir and is unchanged.
3. **RED rows can fail.**
   - Each step 6-8 row fails at its RED for the stated reason. The exception is the addendum pin, which passes at
     RED by design.
   - Each named mutant fails its row. The wrong builds that pass are M-1's and M-2's. A P3-reading extras build
     fails the addendum row.
4. **Gate (step boundaries in my slice).**
   - After GREEN 6 the gate exits 1; GREEN 7 exits 1; GREEN 8 exits 1 with nothing OWED; step 9 exits 0 and step
     10 exits 0 (with `TOOLKIT_LINT_REV`).
   - These follow from the 17 owed lines (last dropped at RED 8), the 11 quote entries (last at RED 7), step 16
     SKIP and gate step 14's code.
   - Step 10's two allowlist checks run as printed.
5. **Undecided points.** None new in steps 6-10. r1 S2 M-6 (the executor note for a two-role name) stays filed.
6. **Pre-answered minors.** §3 covers every deferred item that steps 6-10 touch:
   - r1 S1 M-9, M-13 and N-1;
   - r2 S2 M-2;
   - r3 S1 M-1;
   - scoped M-1;
   - stage-1 build M4;
   - the new `w14-stage2-plan-r1-deferred-minors` entry.

Design concern (ungraded): the plan has no stated way to add a leg to a TRACE row's test, so gaps on TRACE rows
(M-1, M-2) can only be closed with plan rows or plan-binding legs.
