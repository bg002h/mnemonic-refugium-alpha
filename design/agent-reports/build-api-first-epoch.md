# Build report: `api::first_receivable_epoch` (API §3.10)

Branch `build/api-first-receivable-epoch` from spec branch head 00ce189c. Built from the section alone.

## Commits
- 7e1e84ac RED: test file, all.rs line, request, re-export, call, body `unimplemented!`.
- 2f46abd6 GREEN: body, TRACE rows (APIFE), phase row, Total 3,749 (A 525), tally sentence, trace-runs-rows.txt line.
- 20149969 FOLLOWUPS: `rw-receive-first-epoch` closed, naming 2f46abd6.
- the last commit: this report.

## RED / GREEN
- RED (7e1e84ac): `Summary [ 0.063s] 13 tests run: 0 passed, 13 failed, 1228 skipped`, each "not implemented: api::first_receivable_epoch".
- GREEN (2f46abd6): `Summary [ 0.187s] 13 tests run: 13 passed, 1228 skipped`; `GATE: PASS (175 of 175 checks pass)`; `--self-test`: `SELF-TEST: PASS (5 of 5 plants caught)`.

## Plants (scratch, restored; `git status` clean after each)
- off-by-one at the boundary (`eval.rs` `(t - a + d - 1) / d` to `(t - a + d) / d`): `13 tests run: 12 passed, 1 failed` (api_first_epoch_late_start_sweep). A first plant, `a >= target` to `a > target`, is an equivalent mutant (e_k is 0 either way): `13 passed`; replaced by the one above.
- wrong shape's evaluator (`set_evaluator(&cards, 0, 0)`; it also hit `run`): `11 passed, 2 failed` (second_refuge_sweep, shapes).
- `min_lead` ignored (`Lead::from_days(30)`): `11 passed, 2 failed` (min_lead, none).
- lead's time half wrong (`seconds: seconds / 2` in `Lead::from_days`): `12 passed, 1 failed` (time_lock).

## Gate (logs in /scratch/cache/build-first-epoch-logs/gate/, CI's RUSTFLAGS="-D warnings")
- nextest whole workspace, `--all-features -j 8`: `4571 tests run: 4571 passed, 34 skipped` (no timeouts).
- doc tests pass; clippy, fmt, `cargo doc` (RUSTDOCFLAGS -D warnings), vendor-freshness and its test: exit 0.
- trace-quote-check (0 new, 0 stale), trace-runs-check (0 new, 0 stale) and both self-test scripts: pass.
- api-stub-check: passed. API inventory: `PASS: 10 W14S2API rows`, and its test.
- spec gate and `--self-test`: pass. decide-job self-tests (run-decision, shared-ci hashes, code-docs check and test, pr-merge-check test): pass.
- regtest (Core 31.1 via ci/regtest/get-core.sh): `31 tests run: 31 passed`.
- manual-mr: pin 3753b5c7 is on toolkit master's first-parent history; `mr` built; the lint's markdownlint (0 errors) and root-shaped test passed, but the lint exited 1 at "cspell reported issues" with "Files checked: 0, Issues found: 0" (local cspell installed; CI runners have none, and this change touches no flag or printed text). Not a result of this change.
- Not run: test-windows, test-macos (other platforms), the mutation gate (coordinator's).

## Where the section left a choice
- N-1: seat checks for the chain rows are three combined constants (`D_THEN_A_SC`, `S_THEN_A_SC`, `A_THEN_S_SC`); no separate D/S constants, so none is unused.
- N-2: `api_first_epoch_none` asserts all four `addr` checks (epoch 9,488 and 9,489 at the largest lead; epochs 0 and 9,488 at the far tip).
- N-3: TRACE sub-block intro is one sentence naming `rw-receive-first-epoch` and the test file.
- Request placed after `TipRequest` in `request.rs` (the section's words; the stub has it at the end).
- A retired by S: the section's list says `kits_updated` None, its command row gives `2b69ebdc6a83abfc`; the retire check precedes the digest check, so the test asserts both give the AT6 line.
- `api_first_epoch_none`, second tip: the two warning lines are asserted by their `warning: ` prefix and count (4 lines), as their text is not printed in the section.
- Test-file helpers `Fx`, `Row`, `Below`, `check_row`, `addr_fx`, `value`, `tip_text`, `at1`, `has_line` are mine; `first`/`addr` follow the section's signatures.
- The push upstream was unset (the machine's push.default is upstream); pushed by explicit refspec.

STOPs: none

PR: (see the final return)

Counts: Critical 0, Important 0, Minor 0, STOPs 0.
