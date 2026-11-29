wd r1 fold: 4 I applied; 0 STOPs; STOP-A recorded

# W-14 stage 2 whole-diff r1 fold: record (Sonnet xhigh)

Brief `briefs/w14s2-wd-r1-fold.md`. Heads checked before work: mr `3a10b9c7`, toolkit `4948653c`. Sources: S1 `0005a31d`, S2 `3a10b9c7`.

## Commits

- mr fold `02cea90e` (tree `aa6e417f`; the mutants ran on exactly this tree), FOLLOWUPS `73978df7`, this record on top. Branch `build/w14-stage2`.
- toolkit `66f99509` on `build/mr-w14-stage2-manual` (PR #120), pushed.

## Per item

- **S2 I-1**: done. `qle` and both appended legs; the two TRACE Rule cells appended. Measured values equal the report's (set id `3fce416aa5810fa5`, digest `79bb216c75ab7e94`, 2386-09-29 to 2424-08-18, block 20,900,000).
- **S2 I-2**: done. New leg in `w14s2_wregrow_addendum` (W-LOUD, not W-REGROW); TRACE Rule cell appended; coverage-map line 62 now names `w14s2_wregrow_addendum` (every-seat leg) and keeps `w14s2_wregrow_two_roots` (lowest such path).
- **S1 I-1**: done. `Signs::Over` replaced by `Signs::Tree { ev, view, path }`, `SpendPath`/`Refuge` take `'c`, `to_card` takes `p: &Path`, the reviewer's expressions as given. New row `w14s2_alone_spend_over_cap` (TRACE after `w14s2_alone_spend_table`; Quote "when S(p)'s seats satisfy path j (§6's counting reading)", spec L16328; test and helper `oc_run` in `w14s2_cli.rs`). Its output equals the report's four expected values on the first run. TRACE Counts W14S2 88 to 89 (O 53 to 54), Total 3,742 to 3,743, one prose paragraph added.
- **S1 I-2**: done in the toolkit (two lines re-wrapped). PR #120 checks at `66f99509`: 25 pass, 6 skipping, 0 failing (`manual` pass, 12m40s).

## One addition the brief did not list

Gate step 12 requires every TRACE row of the "W-14, stage 2" section to be in the plan's gate-rows table, so I added `| w14s2_alone_spend_over_cap | 3 | new | 1 |` to `design/PLAN_build_w14-stage2.md` (after `w14s2_alone_spend_table`). Without it step 12 fails; step 3 now counts the row (266 rows).

## STOP-A (architect, after the owner's pause)

Code: `crates/mr-codec/src/kits/refuges.rs`, `SpendPath::satisfied_by` and `SpendPath::fewest`, the `Signs::Tree` arms. `Evaluator::min_signers_within` returns `None` (or `Err`, swallowed by `.ok()`) when the tree has more than `MAX_PATHS` (4,096) lock sets. Then `satisfied_by` is false for every holder (every cell is "with …" or "never", no "needs … yet <name> alone" line) and `fewest` is `path.keys.len()` (`<m>` = every key of the path). No handling was added and no row reaches it; whether `member_paths` already refuses first on such a tree was not checked. The spec decides no text for it.

## Mutants (each run once, on the fold's tree in a detached worktree; `git diff --stat` 1 file each; worktree and target removed)

- MA (`first` to `0`, both `late_paths` calls; 2 lines): `w14s2_late_unlock_refused` and `w14s2_late_unlock_after_2140_refused` FAIL (on the QLE legs: exit 0 where 1 is asserted).
- MC (`is_subset` to `any(contains)` in `creator_refuges`): `w14s2_wregrow_addendum` FAILS (card minted, exit 0).
- MO (`Signs::Tree` arms read as the old `Over`): `w14s2_alone_spend_over_cap` FAILS (alice's row).

## Gate (`TOOLKIT_LINT_REV=66f99509d013efb08ba27166aeedb81a5bd79ac6`, `scripts/plan-gate-w14-stage2.sh`)

Run in four `GATE_STEPS` chunks (1-3, 4-7, 8-13, 14-16), each to its own log, because one foreground call is capped at 10 minutes. Result: PASS 1-15, SKIP 16 ("crates/ has moved").
- 2: 4450 tests run, 4450 passed, 34 skipped (the S2 report's whole-suite base was 4449; +1 new test).
- 3: 266 rows, 266 PASS at their counts. 4: 3 doc tests. 5, 6, 7: fmt, clippy, doc pass. 8: vendor-freshness OK.
- 9: quote check 0 new, 189 allowlisted, runs check 0 new, 628 allowlisted. 10: no owed line. 11: 393 entries. 12: 81 TRACE W14S2 rows, all in the 266. 13: 5 checks.
- 14: toolkit lint at `66f99509`. 15: regtest 31 passed.
- `python3 -I scripts/trace-quote-check.py` and `scripts/trace-runs-check.py`: exit 0 after the FOLLOWUPS commit too; neither allowlist changed.

## Not filed

S1 "Outside W-14 stage 2 (ungraded)" (FIXED prints "no migration" while the closing checklist still says "migrate on spend") and S2 section 11 (bidi format characters in a refuge name) are not in the brief's item list; the controller may want them filed.
