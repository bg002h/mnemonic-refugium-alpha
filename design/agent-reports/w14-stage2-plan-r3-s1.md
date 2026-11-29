r3 s1: 0C/0I/2M/0N

# W-14 stage 2 slim plan, review r3 LAST, slice S1 (fold r2's diff)

Reviewer: Sonnet 5.5 (xhigh), brief `coordinator/briefs/w14-stage2-plan-r3.md`. Plan worktree `/scratch/code/shibboleth/mr-plan-w14-stage2` at `1e6af3fa`, read-only (I added only this file). Scratch `/scratch/cache/w14s2-plan-r3-s1/` (own clone, own target dirs), removed with `git worktree remove` and `rm -r --`. No background process left. No C anywhere.

Scope read: `git diff 7e788050..dadfbb15` in full (step 0, RED 1's tests-that-change sentence, the §6 note after `tests-end`, §3's two rows, the FOLLOWUPS edit and new entry) and the fold record `w14-stage2-plan-fold-r2.md`.

## What I ran

All on a fresh scratch clone, `origin/master` = `a0866aa3` (batch 3's merge), `origin/plan/w14-stage2` = `1e6af3fa`, git 2.55.0, global `rerere.enabled=true` on this machine (the printed command turns it off).

1. **Step 0, as printed, end to end.**
   - `git worktree add -b build/w14-stage2 <dir> origin/master`, then `git merge-tree --write-tree`: 7 conflicted files, exactly the plan's list (FOLLOWUPS, SPEC_ERRATA, SPEC_refugium, TRACE, WORDING_REVIEW, trace-runs-allowlist, trace-runs-rows). `scripts/trace-quote-allowlist.txt` merges clean: 200 lines, sorted, master's 194 plus the 11 (numstat 11/0).
   - `git -c rerere.enabled=false -c merge.conflictStyle=diff3 merge --no-ff origin/plan/w14-stage2`: 7 `UU`, each file one block (4 marker lines). Base section: 0 lines in six files, 1 line in FOLLOWUPS ("- **Tier:** `v0.1-blocker` (if graded Important)"). The block's ours side opens with "- **Tier:** `v0.1-blocker` (if graded C or I)" and ends with `mr-batch-3-toolkit-pdf-fix-deferred-minors`' Status and Tier; theirs opens with the base's Tier line, then a blank line, then "### `w14-stage2-build-impact`". All as the plan says.
   - Resolution as printed (delete the four marker lines; in FOLLOWUPS also the base line and theirs' first line), `git add` of the seven files: master's entry ends "Status deferred-minor / Tier v0.1-nice-to-have", a blank line, then this branch's entries.
   - Check 1 (`diff <(...) <(...)`): prints nothing, rc 0. Check 2: prints exactly "-- **Owning phase:** W-14 stage 2 spec."
   - Renumber: highest `## E` on master is 61, so N = 62. Added lines holding E61, by `git diff -U0 origin/master -- <file>` on the uncommitted merge: 26 / 1 / 4. Master's own E61 lines after a sed over those line numbers: 13 / 1 / 2, unchanged. No added E61 line holds another digit or a second E61. TRACE, WORDING_REVIEW and the API spec name none. `trace-quote-check.py` rc 0 (200 pieces, 0 new, 0 stale); `trace-runs-check.py` rc 0 (0 new, 0 stale). Commit made.
   - "The spec has not moved": `git diff origin/plan/w14-stage2 HEAD -- design/SPEC_refugium_mr1.md` = 525 added / 53 removed lines = master's batch 3 hunks (499 / 27, `git diff --numstat <merge-base> origin/master`) plus 26 / 26 renumbered. md-codec in `Cargo.lock` is rev `6cf6599a...`. Toolkit `origin/master` is `ef99021a`.
   - **Gate once on that tree** (`scripts/plan-gate-w14-stage2.sh`, own target dir): `RESULT: OWED`, rc 3, nothing failed. PASS 1, 2 (4361 passed, 34 skipped), 4-9, 11-15; OWED 3 (265 rows, 185 PASS, 80 MISSING); OWED 10 (17 lines, 11 entries); SKIP 16 ("crates/ has moved from dd7cf5c7"); step 12: 178 / 178 quotes, table 182 = 182; step 14 PASS at toolkit `ef99021a` (master's `ci/toolkit-manual.rev` already holds it); step 15 regtest 31 / 31 on Core 31.1. This is word for word what step 0 states.
2. **One wrong resolution caught by the printed check.** Keeping the merge-base line (a copy of "- **Tier:** `v0.1-blocker` (if graded Important)" after master's last Tier line, in two placements): check 1 prints `< +- **Tier:** \`v0.1-blocker\` (if graded Important)`, rc 1, in both. Restoring the right resolution gives rc 0. (The r2 reviewer's own grep, `ungraded (likely Important...)`, would have printed 0 on master and on those wrong merges alike: fold record item 1 holds.)
3. **The stage2probe re-measure bullet, as printed.** Six detached worktrees of step 0's commit, one probe each, own `CARGO_TARGET_DIR` each, the gate's step 2 command, control = the gate's step 2 run (0 failures). The printed `grep | sed | sort -u` extracts the names cleanly (the summary block repeats each FAIL line; `sort -u` folds them).

   | probe | failures beyond the control | plan says | vs §6's table |
   |---|---|---|---|
   | d | 24 | 24 | 23 d-tagged + `b3_items::b3_rerun_tip_export_runs`; none missing |
   | b2 | 95 | 95 | 94 of 95 b-tagged (`jf2_30_pre_genesis_height_one_undated` unseen, as the plan says) + the b3 test |
   | k | 42 | 42 | the 42 k-tagged, none beyond |
   | t2 | 22 | 22 | 22 of 28 t2-tagged; six unseen (the "six in-line needles") |
   | c2 | 24 | 24 | the 24 c2-tagged, none beyond |
   | p | 4 | 4 | 4 of 7 p-tagged; three unseen (the "three grep-found preset lists") |

   The only test beyond §6's table, in any probe, is `b3_items::b3_rerun_tip_export_runs` (d and b2), as the §6 note says. `ax()` is used by that test alone.
4. **AX's values (fold record item 6 and the §6 note).** A scratch test in a worktree of step 0's commit: `Cr::preset("owner-heir")`, main, tip (900000, 1749571767), plus `--delta-blocks 52560`. Prints set id `ebc472716a8bd4ff`, digest `fc518cffeb2ddfee`; `export` with AX's tip prints "epochs 0 … 5 (the default scan: ...); deadlines from height 1,260,000 (≈ 2031-08-08) to height 1,522,800 (≈ 2036-02-06)"; with the signet tip and `--network main`: "epochs 0 … 0 ...; deadlines from height 1,260,000 (≈ 2042-11-07) to height 1,260,000 (≈ 2042-11-07)"; `--epochs 0..0`: unchanged. Every figure in the §6 note is right.
5. **TRACE edit that RED 1 asks for.** I changed the `b3_rerun_tip_export_runs` row's Rule cell values (epochs 0 … 5, heights, band dates) in a scratch copy: `trace-quote-check.py` and `trace-runs-check.py` both still rc 0 (0 new). So the RED 1 edit trips no check.
6. **Fold record items 1-7.** 1: true (one base line; the Grade / Owning phase / Status lines sit outside the block). 2: true (default style moves one shared line out of five blocks, FOLLOWUPS two). 3: true (multiset check empty on the right merge, non-empty on a wrong one; the lost master line shows as `--`). 4: true (7 files, 200 entries, N = 62, 26 / 1 / 4, 13 / 1 / 2). 5: true (table above). 6: true (item 4 above). 7: only placement.
7. **Counts and citations in the other touched paragraphs.** §3's rows: r1 entry lists S1 M-1 to M-6, N-1, N-2 and S2 M-1 to M-6, N-1 to N-3; the row's "every item but S1 M-6" matches; the r2 row's 8 items match the new FOLLOWUPS entry. All 8 quoted titles of the new entry occur in `w14-stage2-plan-r2-s1.md` / `-s2.md` (script, whitespace collapsed); 4 M and 4 N as the report headers say. `1450a152` equals `a0866aa3` on `crates` and `Cargo.lock` (empty `git diff --stat`).

## r2 S1 Importants: closed?

- **I-1 (FOLLOWUPS conflict): closed.** The printed merge and resolution give batch 3's entries intact and this branch's entries after them; both checks hold; a stale-line resolution is caught (run 2).
- **I-2 (`b3_rerun_tip_export_runs`): closed.** RED 1's sentence, the §6 note (outside the `tests-begin` / `tests-end` markers, so gate step 12 still reads 182 = 182) and the standing step 0 re-measure are all present; the measured numbers reproduce.
- **I-3 (renumber reads the uncommitted merge): closed.** The working-tree diff gives 26 / 1 / 4; N = 62.

No new C or I from the fold.

## Minor

- **M-1 [fold-r2] Step 0: `git add` of the seven files comes before the renumber's `sed`, and the commit sentence does not say how to take the `sed` edits.** The fold added "Then `git add` the seven files." The renumber then edits three of those files, unstaged. A plain `git commit -m "w14-stage2: merge master; renumber ..."` commits the merge resolution only; the E61 to E62 edits stay in the working tree and would be swept into RED 1's commit. The next bullet ("shows only master's batch 3 hunks and the renumbered lines") would show no renumbered lines, so a careful builder sees it; `git commit -a` or `git add -A` avoids it. Not every run (needs plain `git commit`, one unusual choice), so Minor. Fix (step 0, renumber bullet): after "`trace-runs-check.py` exit 0." insert "`git add` the three files again (the `sed` edited them after the first `git add`)."
- **M-2 [fold-r2] The §6 note names the TRACE row's Rule cell but not AX's other copy.** TRACE's *Fixtures* entry for AX (L7551 on the merge) holds "set id 5a2f7f0faf61e19f, digest 167a17b395d5471c, ... epochs 0 … 4", and the Rule cell's "RED (today, measured)" text holds "(≈ 2042-11-07)"; "takes the same values in its Rule cell" leaves both stale or open. Documentation drift only: no check reads either (run 5), and the stage leaves the other 105 changed tests' TRACE text alone. Fix (§6 note, last sentence): append "AX's *Fixtures* entry in TRACE takes the same set id, digest and 'epochs 0 … 5'; the row's 'RED (today, measured)' text stays as measured." Values for the band forms, if the plan should give them (the spec's 570 s / 630 s rule, reproducing the plan's own `height_band` examples to the day; not run through `mr`): AX tip, height 1,260,000: 2031-12-11 and 2032-08-17; height 1,522,800: 2036-09-09 and 2037-11-15; signet tip (323,000; 1,793,000,000), height 1,260,000: 2043-09-28 and 2045-07-10.

Design concern (ungraded): none beyond r2's, which the standing re-measure bullet now meets. The bullet leaves six 5 GB target dirs and worktrees under `/scratch/cache` for the builder to remove; harmless.
