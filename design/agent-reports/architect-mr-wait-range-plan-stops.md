architect claude-opus-5-5: 4 answered; 0 prior rulings changed

Architect: Claude Opus 5.5 (claude-opus-5-5), 2026-11-19. Brief: coordinator `briefs/architect-mr-wait-range-plan-stops.md`
(standing brief `briefs/architect-standing.md`). Plan head cd9ecf0ff (plan/mr-wait-range, mr#200). Each ruling is a product
point taken under the overnight grant (Brian 2026-11-18): **FYI for Brian** (all four). Plant copy
`/scratch/cache/arch-mwr-plan/plant` (`cp -a` of `/scratch/cache/au2-mwr`, which was not edited); its final state holds
every text below (the fourth far-lock case, the `E88` guard loop, the `debug_assert!` and its row). Fix texts (fold-check
format, 31 fixes in 5 files): `/scratch/cache/arch-mwr-plan/fixtexts.txt`. Logs cited as `<name>.txt` are under
`/scratch/cache/arch-mwr-plan/`.

## STOP-P1 (`mwr-r2-m2`): the far-lock row's fourth case — RULED: option (a), a spec text with a measured fixture

**Answer.** §17 *Rows* gains a fourth case of `e88_far_lock_time_axis_height_sets`: the first template with `older(65535)`,
`wsh(or_d(pk(@0),and_v(v:pk(@1),and_v(v:after(1260000),older(65535)))))`, height delta 52,560, row `keep shift:+1`, epoch 0,
slot 1, tip (1,250,000, 1,700,000,000), expected line ending `(block 1,315,535, 65,535 blocks (409 to 501 days))`, plus its
`example:` line. FOLLOWUPS `mwr-r2-m2` becomes `resolved`.

**Why.** The review's fixture cannot be used: `older(100000)` is refused by `Evaluator::new` ("older(100000) sets bits outside
the 16-bit value field and the type flag, or has a zero value", probe1.txt), since a block `older()` is at most 65,535. With
the moved `after()` at 1,312,560, the `older()` sets the opening only if tip + v > 1,312,560, so the tip has to be above
1,247,025. At tip 1,250,000 neither lock has been reached, and v = 65,535 is a table N (§17 item 1, "65,535 blocks (409 to 501
days)"). Measured in the plant copy (probe2.txt): `@1 path is estimated to open between 2025-01-20 and 2025-03-06 (block
1,315,535, 65,535 blocks (409 to 501 days))`. The gap is real: the plant's three cases are all on the time axis (au2-mwr
m9_guard.rs:6221-6257). A plant that takes the height axis's H from the moved `after()` (planted/plant-P1.diff, against
handout.rs:470) still PASSes all three (p1-gap.txt). With the fourth case it FAILs at m9_guard.rs:6268 with `(block 1,312,560,
62,560 blocks (391 to 478 days))` (p1-red.txt). The unplanted plant copy PASSes it (p1-green.txt). A fixture the plan fixed
alone (option b) would leave the spec's row short of a case its row 5 decides; option (c) leaves the wrong-implementation
cell's "H = `after`'s on a block `older()` case" with no test.

**Changes.** Spec §17 *Rows* (the far-lock bullet) and one new `example:` line; plan §3 GREEN cell, §4, DISP, §10; coverage
map (the changed bullet and the new example line); FOLLOWUPS `mwr-r2-m2`. Fold: yes (transcription).

## STOP-P2 (`mwr-r1-m1`): the manual's <W> under 160 blocks — RULED: fold the spec text; the manual follows it

**Answer.** Build impact (6) writes the placeholder as "\<N\> blocks (\<A\> to \<B\> \<unit\>)", with \<unit\> "days", "hours"
or "minutes" as item 1 picks it. In the L2226-2229 parenthesis, "the block count and a day range under a year too" becomes
"the block count and a range at 9 and 11 minutes a block, in days from 160 blocks, hours from 7 and minutes below, under a
year too". FOLLOWUPS `mwr-r1-m1` becomes `resolved`. This was a tie with spelling "(days, hours or minutes)" inside every
placeholder. I took the shorter placeholder: the manual defines \<unit\> once, where the form first appears (L2226-2229, the
`member --for-spend` list), and the definition matches item 1.

**Why.** Item 1 (SPEC_refugium_mr1.md:38058-38061) picks days when N × 540 s ≥ 86,400 (N ≥ 160), hours when ≥ 3,600 (N ≥ 7),
else minutes. Table rows 1, 6, 7, 144 and 159 print minutes or hours. "\<A\> to \<B\> days" and "a day range" therefore state
a wrong unit for N < 160 at every site that uses the placeholder (§5f L5705-5754, L6103-6118 and L7620 of `45-mr.md@e43333df`,
read at that rev). The site that prints "1 block (9 to 11 minutes)" (`jf2_37_one_block_is_singular`) is an example where the
old placeholder is wrong. E88's own summary already says "in days, hours or minutes by A" (SPEC_ERRATA_mr_v0_1.md:15812), so
the new text agrees with the erratum.

**Changes.** Spec §17 Build impact (6): the lead-in and the L2226-2229 bullet. Plan DISP `mwr-r1-m1` (step S7), §10. Coverage
map (the two units). FOLLOWUPS. Fold: yes. The toolkit text itself is written at S7 (`mr-wait-range-bi-6`).

## STOP-P3 (`mwr-r1-m2`): STAGE2's guard over `E88` — RULED: yes, the guard runs over `E88` too

**Answer.** The §17 corpus-base-hash bullet now reads "… already) and checked by `STAGE2`'s guard (no card string, no header
bits), so it hashes 409 files …". At S6 item 2 the build writes the guard's loop as `for n in STAGE2.iter().chain(E88.iter())`.
FOLLOWUPS `mwr-r1-m2` becomes `resolved`.

**Why.** Correct results first. §3 *Horizon*'s guarantee that "every card ... stays byte-pinned" (w14s1_codec.rs:719-726) holds
only for files the hash covers or the guard checks. Without the guard, an `E88` file that held a card would be unpinned and
unchecked. Measured in the plant copy: planting `"header_bits"` into `m10a_hotcold_vec_time_older2016_tie_refused.json` PASSes
the plant's unguarded test (p3-gap.txt). With the chained loop it FAILs with "m10a_hotcold_vec_time_older2016_tie_refused.json
holds header bits" (p3-red.txt), and with the file restored it PASSes (p3-green.txt). The four regenerated files hold 0 `mr1`
and 0 `header_bits` (grep), so the guard costs one line and changes no expected value. The `BASE` value and the 409 count are
unchanged.

**Changes.** Spec §17 *Tests that change*. Plan S6 item 2, DISP `mwr-r1-m2` (S6), §10. Coverage map. FOLLOWUPS. Fold: yes.

## STOP-P4: `blocks_wait_text` below N = 1 — RULED: a `debug_assert!` with a plan row; no clamp, no release check

**Answer.** The body's first line is `debug_assert!(blocks >= 1, "blocks_wait_text: blocks >= 1, got {blocks}");`. Spec item 1
adds "and its body checks it with a `debug_assert!` call, so a test run panics where a site passes less (a release build adds
no check)". A plan row `e88_blocks_wait_text_below_one_asserts` (m9_guard.rs, `#[cfg(debug_assertions)]`,
`#[should_panic(expected = "blocks_wait_text: blocks >= 1")]`, body `let _ = mr_codec::hot::blocks_wait_text(0);`) is written
at S2 and goes GREEN at S3. Counts at the finished build become: workspace 5,035; mr-codec all() 1,328; mr-codec e88_ 5.

**Why.** Item 2's "No site passes N < 1" (SPEC_refugium_mr1.md:38101) is a claim about every site, and with the precondition
alone nothing checks it: a site that slipped would print a wait of zero or fewer blocks. The assert makes the whole suite
check it, because test profiles keep debug assertions (CLAUDE.md, opt-level 2). Measured: with the assert planted, the plant
copy's full workspace run gives `5034 tests run: 5031 passed (42 slow), 3 failed, 34 skipped`. The 3 failures are the
captured-base tests the spec gate expects to fail (`fj1_guard`, `fj2_guard`, `fj3_kits`; no `g_unstage_e88` in the plant),
and the assert message appears 0 times (p4-full.txt), so no site in the suite passes N < 1. A release `mr` and the wallet's
release build are unchanged, because they get no panic. The alternatives fail on correct results or crash: a clamp prints "1
block" for a reached height; a hard `assert!` aborts a release `mr` or GUI. The mutation gate would flag an untested assert,
hence the row. Each plant against the row was run (plant copy): GREEN, both rows PASS (p4-green.txt). Body without the assert:
`FAIL ... note: test did not panic as expected` (p4-red.txt). Message changed: `FAIL ... panic did not contain expected string`
(p4-msg.txt). Check `> 1`: the table row FAILs, panicking at hot.rs:660 (p4-gt1.txt). Check `>= 0`: the row FAILs, did not
panic (p4-ge0.txt).

**Changes.** Spec §17 item 1. Plan S2, S3, §3 (lead-in and a new rows-table row), §8 (5,035; two FILTER finished counts), §10.
Coverage map (item 1's unit). E88's justification names this report for all four. Fold: yes.

## Gates (every text applied, scratch clone `/scratch/cache/arch-mwr-plan/clone`, commit f625e1416 on cd9ecf0ff)

- Plan gate (`bash scripts/plan-mr-wait-range-gate.sh`, plan mode), in fold-check's gate.txt: `plan-mr-wait-range-gate: 156
  map quotes, 11 rows, 16 sites, 89 tests, 0 miss(es)`. Before the map fixes it gave 12 misses, every one on a changed or new
  unit (gate1.txt).
- Spec gate (`bash scripts/spec-gate-mr-wait-range.sh /scratch/cache/arch-mwr-plan/plant`, run from the clone with the spec
  texts applied; fold-check red-1.txt): 296 PASS lines, 0 FAIL, including `PASS runs: only the three captured-base tests fail`,
  `PASS runs: 91 of 94 passed by exact name` and `gate: PASS`.
- Plant rows (red-2.txt: the far-lock row, the plan row, the table row and the `w14s1` guard by exact name): `4 tests run: 4
  passed, 1325 skipped`.
- fold-check (`coordinator/scripts/fold-check.sh /scratch/cache/arch-mwr-plan/clone cd9ecf0ff
  /scratch/cache/arch-mwr-plan/fixtexts.txt`, FOLD_CHECK_OUT `/scratch/cache/arch-mwr-plan/foldcheck`), exit 0:
  `fold-check: PASS (31 fixes, 6 files changed, 3 commands)`. The sixth file is this report, admitted by `allow:`.

## Notes

- `mwr-r2-m2`'s own Owed text cites the unusable `older(100000)` fixture. Its status note records that the fixture is refused.
  The Owed line is kept as written (history).
- The plan's `e88_` FILTER expression also matches the plan row. That is intended: the finished count is 5.
- Not covered: the toolkit manual's new words, which only S7 writes (the spec gate checks only that the cited lines exist). Also
  not covered: whether a test outside the suite reaches a site with N < 1 (only the suite was run with the assert).

## Essential files

- /scratch/cache/arch-mwr-plan/fixtexts.txt (all)
- design/SPEC_refugium_mr1.md:38052-38063, 38227-38234, 38275-38290, 38313-38327 (at cd9ecf0ff)
- design/PLAN_mr_wait_range.md:8-9, 21-30, 62-74, 95-97, 116-135, 163-166, 255-288, 297-311
- crates/mr-codec/tests/w14s1_codec.rs:717-835; /scratch/cache/au2-mwr/crates/mr-codec/src/handout.rs:450-503, hot.rs:659-677
- /scratch/cache/arch-mwr-plan/plant/crates/mr-codec/tests/m9_guard.rs:6221-6278 (the row with the fourth case, the plan row)

Counts: 0 Critical, 0 Important, 0 Minor, 0 Nit (4 STOPs ruled; 0 open questions).
