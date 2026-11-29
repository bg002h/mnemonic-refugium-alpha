r4: 0C/0I/1M/1N

# PR130 scoped re-review r4: fold r4 + master integration (Sonnet 5.5 xhigh, one slice)

Head `173be905` (remote `372dbd02` plus the part-2 report commit). Own detached worktree `rev-pr130-r4`
(removed afterwards), Rust 1.85.0, `cargo nextest run --locked`, never `--release`, nothing under /tmp.
Scratch (scripts, logs, regenerated receipt): `/scratch/cache/rev-pr130-r4-scratch/`.

Answer to the one question: every commit is faithful to its source and every check it adds or re-pins can fail
(each shown to fail below). One Minor: the mutations README still says the lane worktrees are "retained".

## Mandatory checks

### 1. Merge `afab8d65` [merge]: PASS
- Parents `18ef8a57` and `c51d1898` (master, PR131). `git show --remerge-diff afab8d65` touches only
  `design/FOLLOWUPS.md`.
- Independent recomputation: `git merge-tree --write-tree 18ef8a57 c51d1898` auto-merges everything except
  FOLLOWUPS.md; the merge commit's tree differs from that result in FOLLOWUPS.md only. So every other path is
  the clean three-way result. Correction to the brief's "every other path equals one parent": that holds for
  all paths except `design/TRACE_mr_v0_1.md`, which both sides changed (master: 1 row, PR130: 9 rows) and which
  equals the clean auto-merge; no conflict was involved.
- FOLLOWUPS.md, ordered-line proof (python, difflib, base `11b851a6`): the branch side inserted 6 lines at base
  line 6392 (an existing entry) and a 13-line block at the end; master inserted a 96-line block at the end
  (7 `###` entries, matching the merge message's "seven blocks"). `merged == base[:6392] + branch_6 +
  base[6392:6409] + master_96 + branch_13 + base[6409:]` is TRUE (6524 lines, byte for byte). Master's block comes
  first, then the branch's, as the integration brief required. Every line of each parent occurs in the merge at
  least as often as in that parent (0 lines lost); no conflict markers; no duplicated block. The one duplicate
  heading (`mr-fold-j2-spec-r4-deferred-minors`) is in the base and both parents already (2 in each), not from
  the merge.

### 2. Re-pin `a468a250` [re-pin]: PASS
Method (script `repin_check.py`, using the inventory's own `rust_fns` from `scripts/trace-runs-check.py`, run over
all 127 rows at four revisions):
- Set of rows whose body differs between base `11b851a6` and master `c51d1898` = {`w14s2_fixed_address_refusal`,
  `w14s2_fixed_gift_destination_runs`, `w14s2_fixed_owner_destination_runs`, `w14s2_fixed_unknown_destination_runs`}.
  Set of rows whose pin changed in `a468a250` = the same four. Sets equal.
- For each of the four: head body bytes == master body bytes; old pin == sha256(base body); new pin ==
  sha256(master body); base body != master body.
- For all 127 rows: sha256(head body) == the head pin, and head body == master body (0 exceptions).
  `git diff c51d1898 173be905 -- crates/mr-cli/tests/w14s2_fixed_advice.rs` is empty.
- It can fail: with the pre-re-pin JSON checked out, `python3 -I scripts/w14s2-plan/inventory.py --phase
  implementation` prints `FAIL: preserved test body changed: w14s2_fixed_gift_destination_runs`; with the head JSON
  it prints `{"paragraphs": 105, "plan_legs": 7, "preserved_tests": 127, "schema": 44, "tests": 23}`. JSON restored.

### 3. Fold r4 `9fc5b50b` (Haiku high) [fold-r4]: PASS
- Production diff: none. The fold changes `crates/mr-codec/tests/w14s2_plan.rs` (+30, 0 removed) and
  `design/FOLLOWUPS.md` (+10) only.
- Fix text: the single ```rust block of the r3 report's I-1 section, extracted by script, equals the 30 added
  lines EXACTLY (not only whitespace-normalised; indentation included). Placement is as r3 asked: after the F-2
  loop, inside `w14s2_plan_invalid`, before its closing brace (hunk context). No test function added.
- It can fail. Hand-break `graph.rs:130` (the RootChild `matches!(o, Root | Unsupported)` list), restored after
  each (`git diff` of `crates/` empty at the end):
  - G5 (`| PlanSeedOrigin::Independent`), head test file: `w14s2_plan_invalid` FAILS (22 run, 21 passed, 1 failed,
    exit 100) at `w14s2_plan.rs:147` (the `invalid_at` helper).
  - G6 (`| PlanSeedOrigin::HotChild { .. }`): same, exit 100.
  - Differential: with the PRE-fold test file (`9fc5b50b^`) the same two mutants give 22 passed, exit 0. So the new
    block, not an earlier assertion, is what kills them. Unmutated head: 22 passed.
- FOLLOWUPS block `w14-stage2-plan-build-r3-deferred-nits`: format matches the neighbouring entries; the "(0 C / 1 I
  / 0 M / 2 N)" counts equal the r3 report's first line; the four quoted strings (both Nit headings, N-1's body
  sentence, N-2's body tail) are each substrings of the r3 report (whitespace-normalised). Status
  `deferred-minor`, owning phase none.
- Deferred minors in touched text: the only deferred Minor with a fix text aimed at `w14s2_plan_invalid` is r2-s1
  F-7 (M-2, `normalize.rs:321:38`). Fold r4's lines do not change it; it stays Minor.

### 4. Mutants and receipt `db15c17c`, `372dbd02` [regen]: PASS
For each of the eight records, comparing `18ef8a57` (51ed0859 records) with `173be905` (script `mut_check.py`):
| id | patch +/- lines vs 51ed0859 | hunk header | control (log) | mutant (log) | my own re-run |
|---|---|---|---|---|---|
| collaborator-exhaustion-never | identical | same | PASS, exit 0 | FAIL, exit 100 | 1 failed, decisive text reproduced |
| quorum-all-seats | identical | 157 -> 160 | PASS | FAIL | same |
| collapsed-known-empty | identical | 255 -> 258 | PASS | FAIL | same |
| missing-map-identity | identical | 249 -> 252 | PASS | FAIL | same |
| no-epoch-zero | identical | same | PASS | FAIL | same |
| root-child-index-only | identical | same | PASS | FAIL | same |
| regrow-first-nonempty | identical | same | PASS | FAIL | same |
| needs-parent-or-letter-order | identical | same | PASS (2 tests) | FAIL (2 tests) | 2 failed, both reproduced |
- Patch bodies (every `+`/`-` line) are unchanged; only hunk offsets of three moved. `runner.py` is unchanged since
  `aa2f020a` (its CASES substitutions are the source of the patches). 9 passing control executions and 9 assertion
  failures overall, as the README states.
- Receipt fields: `base_commit` is `22f3c258` in all eight; each record's artifact sha256s match its gz content;
  the decisive/assertion texts differ from the old ones only in `file:line:col` numbers (identical after masking);
  `root-child-index-only` assertion text is byte-identical. The packaged copies under
  `w14-stage2-plan-implementation-evidence/mutations/<id>/` equal the source-record gz contents (5 files x 8).
- INDEPENDENT RE-EXECUTION: I applied each of the 8 patches (`git apply`) to the head in my worktree, separate
  `CARGO_TARGET_DIR`, and ran the receipt's discriminator tests with `--all-targets --all-features`: all 8 compile
  and fail (exit 100), each with the receipt's decisive assertion text present in my log (line numbers masked);
  `crates/` restored afterwards (diff vs `173be905` empty).
- `receipt.json` vs `18ef8a57`: top-level keys identical; `version`, `baseline`, `private_red`, `proof` unchanged;
  `runtime_files` changed in 15 values with an identical key set (869): the PR131 files (`handout.rs`, mr-cli
  tests/snapshot) and the files folds r2/r3 touched (`plan_analysis/paths.rs`, `plan_analysis/tests.rs`,
  `w14s2_plan.rs`, `jf_items.rs`); `mutations` changed in `base_commit`, `control`, `mutant`, `decisive_assertion`
  and (for three) `patch`. Nothing else.
- Audit: `python3 -I scripts/w14s2-plan/evidence.py design/agent-reports/w14-stage2-plan-implementation-evidence/receipt.json`
  exit 0, `{"mutants": 8, "private_red": 3, "proof_sections": 8, "public_red": 20}` / `Mechanical evidence audit
  only: independent review owns proof, assertion quality and mutant cause.`
- `assemble.py` re-run on a copy pointed at my worktree and a scratch OUT dir (the committed script hard-codes the
  build worktree and writes in place): its audit printed the same JSON, and its LAST LINE was
  `Packaged and mechanically audited real evidence; proof and mutant cause still require independent review.`
  The regenerated `receipt.json` is BYTE-IDENTICAL to the committed one, and all 49 gz files it repacked are
  byte-identical to the committed ones (the 2 committed gz it does not write are the audit logs; the
  `-final` log's content equals today's audit output).

### 5. README [regen]: Minor, not Important
`design/agent-reports/w14-stage2-plan-mutations/README.md` line 6, "All three isolated worktrees are restored to the
candidate and retained.", is now false: the part-2 agent removed `mr-w14s2-plan-mutants-{a,b,private}` as the brief
told it (`git worktree list` shows none; they had to be removed anyway because `runner.py` asserts the lane path
is absent). Dependence check: nothing reads or hashes the sentence. `grep` over `scripts/`, `ci/`, `.github/`,
`crates/`, `design/*.md|tsv|json` finds no reader of this README; neither `receipt.json` nor any mutation
`receipt.json` mentions it; the gate script and `evidence.py`/`assemble.py` do not open it; the PLAN's step 6 asks
for isolated worktrees at run time, not retention. No wrong output or failing command follows, so it is Minor
(documentation only), but a reader looking for the worktrees finds none, and a re-run that follows the text would
keep lane worktrees that make `runner.py` assert.

Exact replacement for line 6 (rewrap freely):
```
The three isolated lane worktrees (`mr-w14s2-plan-mutants-{a,b,private}`, detached at the base commit) were
removed after the run; the patch, discovery and logs in each directory below are the record. `runner.py`
asserts that a lane worktree path is absent, so remove any left over before a re-run.
```
Per RULES the Minor is filed, not folded; if a later commit touches the PR anyway, take this text.

## Findings

### C: none. I: none.

### M-1 [regen] README "restored to the candidate and retained" is stale
See check 5. Likelihood-test conditions: fails closed (nothing reads it); no printed command fails; documentation
only. Author: Sonnet xhigh integration agent (flagged it itself for the coordinator).

### N-1 [fold-r4] FOLLOWUPS r3 N-2 quote does not carry the discrepancy
`w14-stage2-plan-build-r3-deferred-nits` item N-2 quotes only the tail "only the report text is off." (a valid
substring, as the brief asked), so a reader of FOLLOWUPS cannot see that the r3 report's `C047..C105` -> `C048..C106`
claim was off by one against the 104 -> 105 rows. Wording only. Author: Haiku high.

## Verified, not findings
- Merge message "seven blocks from PR131": 7 `###` entries counted.
- Regen commit message counts (9 controls, 9 failures, README line 3 names `22f3c258`): confirmed.
- Part-2 report's claim "receipt: only `runtime_files` and `mutations` changed, 29 mutation artifacts repacked":
  confirmed (the receipt commit lists 30 files = 29 gz + receipt.json).
- Production Rust: `crates/mr-codec/src/handout.rs` is the only src file changed since `18ef8a57` and equals master
  `c51d1898` byte for byte (checked), so no new mutation gate run is owed (as Settled says).

## Fold accounting (RULES)
Findings from the previous round's fix commit: fold r4 `9fc5b50b` (Haiku, high): 0C/0I/0M/1N (N-1). From the
integration commits (`afab8d65`, `a468a250`, `db15c17c`, `372dbd02`, Sonnet xhigh): 0C/0I/1M/0N (M-1).
No Haiku miss: nothing in text the Haiku fold had in scope is a C/I.

## Ungraded design note
`runner.py` and `assemble.py` hard-code `ROOT=/scratch/code/shibboleth/mr-w14s2-plan-analysis-build`, so neither can
be re-run from another checkout without editing a copy (I did that for the read-only reproduction above).
