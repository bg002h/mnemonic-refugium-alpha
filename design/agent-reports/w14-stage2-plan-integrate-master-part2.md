# PR130 integration, part 2: regenerated mutants, re-archive, gate, push, CI (Sonnet xhigh)

Brief: `coordinator/briefs/w14-stage2-plan-integrate-master-regen.md` (steps 5-7 of
`w14-stage2-plan-integrate-master.md`). Worktree `/scratch/code/shibboleth/mr-w14s2-plan-analysis-build`,
branch `build/w14-stage2-plan-analysis`. Rust 1.85.0, `--locked`, no `--release`, nothing under /tmp.

Result: head `372dbd02cfa4be3363bf85e87580c7e6e61e3ccd`, pushed (f1338672 -> 372dbd02, fast-forward),
PR130 still draft, CI all green. STOPs: none.

## Step 1: regenerate the eight compiled mutants

- BASE = `22f3c25827eeb889ca12acd2e086a5a90fbf5d4e` (fold r4 report head; its runtime files equal the
  integrated runtime).
- Pre-existing state the brief did not mention: the three lane worktrees
  `mr-w14s2-plan-mutants-{a,b,private}` already existed at 51ed0859 (retained by the original run, clean,
  only ignored `target/`), and the runner asserts the lane path is absent. I removed them with
  `git worktree remove` (judgement call: same names and role as the lanes the brief says to create and
  remove; their commit is in history). The eight old mutant directories were also deleted from the work
  tree first (`rm -r`, tracked, recoverable by git) because the runner asserts each is absent;
  `retry-substitutions` could not be used (it would rename onto the four `-attempt01-additive` dirs that
  already exist). The `-attempt01-additive` directories are untouched.
- Ran `python3 -I runner.py 22f3c258... {private,a,b}` in parallel (logs
  `/scratch/cache/pr130-regen/lane-*.log`). No patch failed to apply; no substitution changed.
- Result: 8 of 8 `PASS control`, 8 of 8 `KILLED compiled`. 9 passing control executions
  (needs-parent-or-letter-order runs two tests) and 9 assertion failures across the eight runs, matching
  the README's counts. Each decisive assertion is the intended one (collaborator: "exhaustion one before the
  answer cannot be Never"; quorum: 16 vs 8; collapsed and missing-map: "must withhold paths"; no-epoch:
  Selected(0) vs NoQualifyingEpoch; root-child: expected InvalidRoot got Regrow; regrow: NoHeldSeatOrRegrowPath
  vs Regrow path 2; needs: [201,200] vs [200,201] and neutral [403,402] vs [402,403]). Every receipt has
  `base_commit` 22f3c258, control exit 0, mutant exit 100.
- Lane worktrees were clean and at BASE after the runs, then removed (`git worktree list` shows none).
- README: line 3 `Runtime candidate51ed0859.` -> `Runtime candidate22f3c258.` The brief says "first
  line"; line 1 is the title, so I took the first line that names the runtime candidate (line 3).
  Not changed (brief did not say): the README sentence "All three isolated worktrees are restored to the
  candidate and retained" is now untrue, since the brief removes them. Coordinator to decide.
- Commit `db15c17c` `test: regenerate the eight compiled plan mutants on the integrated runtime 22f3c258`
  (52 files, README plus the eight directories).

## Step 2: re-archive

`python3 -I design/agent-reports/w14-stage2-plan-implementation-evidence/assemble.py` printed
`{"mutants": 8, "private_red": 3, "proof_sections": 8, "public_red": 20}` (audit before write), then wrote.
Diff: `receipt.json` top-level `runtime_files` (15 values changed: the PR131 and fold files) and `mutations`
only; `version`, `baseline`, `private_red`, `proof` byte-identical; the other `.gz` files outside
`mutations/` unchanged. Repacked: 29 files under `.../w14-stage2-plan-implementation-evidence/mutations/`
(this is expected here; the integration brief's "receipt.json only" rule was written before the mutants were
regenerated).

## Step 5: full gate (logs `/scratch/cache/pr130-integrate-gate/part2-gate*` and `.../part2/`)

- Gate script, every step PASS: toolchain, inventory, inventory-selftests, evidence-selftests, spec-bindings,
  trace-legs, preserved-compiled, compiled, outcomes, signature, evidence, full-linux, preserved-outcomes,
  whitespace. Last lines: `PASS: implementation gate. Logs: /scratch/cache/pr130-integrate-gate/part2-gate`
  then `Not covered: independent review, proof validity, mutant cause, remote platform CI or later GUI behavior.`
- `cargo nextest run --locked`: `Summary [95.957s] 4500 tests run: 4500 passed, 34 skipped`.
- `cargo test --locked --doc`: exit 0 (`test result: ok. 3 passed`). `cargo fmt --check`: exit 0, empty.
  `cargo clippy --locked --all-targets -- -D warnings`: exit 0.
- `bash ci/repro/vendor-freshness.sh`: `vendor-freshness: OK`.
- `python3 scripts/trace-quote-check.py`: 0 new, 189 allowlisted, 0 stale, 0 unparsed.
- `scripts/regtest-spend/run.sh .../bitcoind-31.1/bin` (Core rows): `Summary [45.083s] 31 tests run: 31 passed, 0 skipped`.
- W14S2PLAN TRACE rows by exact name `-E 'test(/(^|::)<row>$/)'`: 18 matched, 18 passed, against 18
  W14S2PLAN rows in `design/TRACE_mr_v0_1.md` (also the summary row's 18). My first attempt built the filter
  wrong (a `sed` rewrote the `|` in `(^|::)`), ran 0 tests and exited 4; its log is kept as
  `part2/trace-rows-first-attempt-bad-filter.log`; the corrected run is the one counted.

## Step 6: commit

`372dbd02` `test: re-archive the public-plan receipt on the integrated head` (30 files), body carries the
gate steps, nextest Summary, Core rows and the 18/18 TRACE count.

## Step 7: push and CI

`git push origin build/w14-stage2-plan-analysis`: `f1338672..372dbd02`. `gh pr checks 130 ... --watch`: the
first run exited "no checks reported on the branch" (GitHub had not registered the run yet); restarted once.
Result (head 372dbd02, PR still draft, not merged): cargo clippy pass 1m3s; cargo doc pass 28s; cargo fmt
pass 8s; cargo test (linux) pass 6m20s; cargo test (windows) pass 7m15s; cargo test (macos) skipping;
regtest (Bitcoin Core 31.1) pass 4m17s; toolkit manual lint of the mr chapter pass 2m0s; TRACE quote check
pass 36s; run decision pass 20s; vendor/ satisfies Cargo.lock pass 18s. 10 pass, 1 skipping, 0 fail.

## Notes for the coordinator

- Fold r4 (9fc5b50b) is re-reviewed together with the integration commits after this part, per the brief.
- Working tree is clean; untracked files none. This report file is uncommitted.

STOPs: none.
