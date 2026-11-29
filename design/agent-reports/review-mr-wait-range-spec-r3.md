r3: 0C/0I/0M/1N
Claude Sonnet 5.5 (claude-sonnet-5-5), reviewer, medium. Scope: git diff 5e30c443e..b96e7bf8f (whole artifact) at b96e7bf8f; r1/r2 findings, architect rulings and FOLLOWUPS mwr-r1-*/mwr-r2-* settled.

## Commands run (as printed), own worktree /scratch/cache/review-mwr-r3, plant copy, base copy of au2-mwr-base
- `bash scripts/spec-gate-mr-wait-range.sh PLANT` rc=0: 293 PASS, "py checks: 0 failed", "94 tests run: 91 passed, 3 failed" (the three captured-base tests), "gate: PASS".
- `--red BASE PLANT` rc=0: both behaviour rows fail ("after 12 days", "less than 1 hour"), table row E0432; "gate --red: PASS".
- `--self-test PLANT` rc=0: "self-test: PASS (5 of 5 caught)".
- `MR=<build> bash scripts/api-first-epoch-spec-gate.sh` rc=1: 159 of 173 pass; the 14 FAILs are all "quote ... text not on that line" (known-stale, FOLLOWUPS mwr-r1-arch-m1), no other kind.
- E89 RED/GREEN, as §3.10's test cell and Build impact (8) print it: re-expected `api_first_epoch_none` (Ok((0, None)), code 0, stdout the tip line, stderr = AT1 note, plus the tip check's two warning lines at the second tip, no `mr:` line): RED on base code ("Err(Failure { code: 1, message: "no epoch of this set ..."), 1 failed"); GREEN after body `Result<Option<u64>, Failure>` without `.ok_or`, wrapper `Ok(e) => finish(report, Ok(0), e)`: `-E 'test(/api_first_epoch_/)'` 16 passed.
- Hand-recomputed every <N> blocks (<A> to <B> <unit>) in the table, examples, manual lines and §6 (A = floor(N*540/unit), B = ceil(N*660/unit)): all agree. Counts: 71+4+3+7+3+1 = 89 tests by kind; 57+23+2+6 = 88; 4+... six vector files; five .snap; seven golden files; 409 files for the corpus hash (the plant's w14s1 test passes with b74eb821...).
- Manual lines (45-mr.md@e43333df L2226-2229, 2492-2497, 2567, 3093, 3665, 5705-5709, 5738, 5749, 5753, 6103-6104, 6118, 7620) read at that rev: each quoted old text is on its line.

- E89 with code only (no test change), full `cargo nextest run --locked --workspace --no-fail-fast` on my worktree: 5029 run, 5028 passed, 1 failed: `api_first_epoch::api_first_epoch_none` (the one test E89 re-expects); no other test depends on the old refusal.

## Findings
- N-1 (SPEC_mr_codec_api.md §3.10 *What it runs*, intro to the step list, fold of 3a6ca9425/b96e7bf8f era): "step 8 answers no epoch with `None` and refuses on no request, errata E89" reads as if step 8 refuses on some request; the Refusals paragraph says it refuses only on an `Error` of `try_first_receivable_epoch` that no request reaches. Fix wording: "step 8 answers no epoch with `None`; its `Error` (which no request reaches) would refuse".

Origin: the E89 text is architect-authored (Opus 5.5 medium) and Haiku-transcribed; r3 findings from the previous round fix commit (b96e7bf8f, FOLLOWUPS only): 0. From the r2 fold 3a6ca9425: the one Nit above (1 of 1).

(Design concern, ungraded: the lead warning prints "refresh each UTXO within <A> to <B> days" while the test fires at 540 s; a holder who reads the upper bound refreshes up to (B-A) days late. Settled by architect §Q1; no action.)

C / I / M / N: 0 / 0 / 0 / 1
