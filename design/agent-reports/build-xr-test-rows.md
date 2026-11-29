# build-xr-test-rows (mr-8 direct fix, test-only)

Base: origin/master 361c41359d732e1c40194914baa29ab6df21c242 (the required sha). Branch
fix/xr-test-rows-mr8 (the brief's name collided with the merged mr#168 branch; the coordinator
renamed). Last row commit: e698f7be9a6f44093f9bd0a0c00a871256827e60. Report commit is the branch head after it.
PR: #174 (draft)

## Rows (plant applied in the worktree, run, reverted with git checkout; never committed)
| finding | row | plant | RED line | GREEN |
|---|---|---|---|---|
| s12 I-1 | w14s2_alone_table_counts_creators_regrowable_seat (w14s2_cli.rs) | P8 refuges.rs | left: "    alice \| signs nothing" | 1 passed |
| s13 I-2 | m3_walk_wrapper_descent (m3_walk.rs) | W2 walk.rs | left: [(Branch, "pk(@0)"), (Branch, "and_v(v:or_d(pk(@1),pk(@2)),older(100))")] | 1 passed |
| s15 I-1 | fj1_succ_retired_by_sibling (fj1_succ.rs) | chainrun-sibling-at6-deleted | left: Some(0) right: Some(1) | 1 passed |
| s16 I-1 | pr45_parentage_forged_hot_seat_key_refused (pr45_build.rs) | P1 | left: Some(0) right: Some(1) (pr45_build.rs:2956) | 2 passed |
| s16 I-1 | pr45_parentage_forged_account_key_refused (pr45_build.rs) | P2 | left: Some(0) right: Some(1) (pr45_build.rs:2969) | 2 passed |

Under P1 only the hot-seat row failed (account row passed); under P2 only the account row failed.
The grade stated no RED line for s16 and s15's was the same Some(0)/Some(1); logs in
/scratch/cache/fix-test-rows-logs/ (s12-, s13-, s15-, s16-*-red/green.log).

Notes and decisions to check:
- s12 and s15 TRACE rows were not supplied as files; I wrote them (s15 from the grade's fix text; s12 quoting
  spec "and, when p is the creator, every root-made seat but the hot seat", L16257, class O, W14S2, placed
  before the L16328 row). The s12 row name drops the `xr_s12_rg1_` prefix per the common brief (suite naming).
- s16 rows keep the `pr45_` names exactly as the grade's patch and TRACE rows name them (the common brief says
  no `xr_` prefix; `pr45_` is the grade's own TRACE name, so I kept it). Rename is the coordinator's call.
- s16 rows appended at the end of pr45_build.rs (patch did not apply); TRACE patch applied cleanly.
- s13 TRACE row from trace_row_wrapper_descent.txt inserted after the L4210 row.
- The s15 patch's xr15_chain_sibling_retired file is not included (only fj1_succ_retired_by_sibling asked).
- No production, spec or manual line changed.

## Gate (logs in /scratch/cache/fix-test-rows-logs/)
- nextest --workspace --all-targets --all-features --no-fail-fast -j 8: 4589 tests run: 4589 passed (9 slow), 34 skipped
- doc tests: ok; clippy -D warnings: exit 0; rustdoc -D warnings: exit 0
- trace-quote-check + tests, trace-runs-check + tests, API inventory + tests: exit 0
- decide-job: run-decision-test, shared-ci sha256, code-docs check + test, pr-merge-check test: exit 0
- fmt: first run exit 1 (m3_walk.rs line wrap in the s13 row); fixed with cargo fmt, folded into the s13 commit
  (fixup + autosquash), fmt --check then exit 0 and m3_walk_wrapper_descent re-run passed. The full suite was not
  re-run after this whitespace-only change.
- Not run: regtest job, manual-mr job (toolkit checkout), Windows/macOS jobs (no flag or printed text changed).

## STOPs
None. Counts: Critical 0, Important 0, Minor 0.

## Fold of the whole-diff review
Review: whole-diff-directfix-xr-test-rows-mr8.md. I-1: row m3_walk_and_b_a_wrapper_descent added and its TRACE row;
both wrapper rows' descriptions say which wrappers they cover. I-2: pr45_parentage_forged_account_key_refused loops
BIP 86, 84, 49, 44. M-3: its TRACE row quotes "four accounts equal the card's and the record's" (L19668); trace-quote-check
accepted it. M-1, M-2 filed in FOLLOWUPS.md (deferred-minor). No plant applied. Code/FOLLOWUPS head before this section: 21661483.
Results: nextest 3 tests run: 3 passed, 4621 skipped; fmt exit 0; clippy -D warnings exit 0; trace-quote-check exit 0
(0 new, 0 stale, 0 unparsed); trace-runs-check exit 0 (0 new, 0 stale, 0 not listed, 0 unparsed).
