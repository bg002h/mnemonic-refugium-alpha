r3-build: 0C/0I/0M/2N

# mr-codec API spec, review r3 (LAST), slice `build` (sections 4, 5, 12)

Reviewer: independent adversarial review (Opus, medium), read-only, at
`3212bb83` (fold `534e0599`, base `f8f8b786`). r2 fold author: Opus medium.
Scope: `git diff 507c232f..534e0599` in full, plus run-what-you-print over
this slice's printed commands and steps.

**Answer for this slice:** yes. All three r2 build Importants are fixed. The
fold added no defect in sections 4, 5 or 12. The printed commands I probed
run as printed and give the counts the spec states.

## r2 build Importants: is each fixed?

| r2 | Fixed? | Evidence (my own probe) |
|---|---|---|
| I-1 B2's ten-line rootrun quote | yes | *Finding a site* now matches with whitespace stripped. At B1 `907ca9b0`, `create/rootrun.rs` holds B2 step 3's full fingerprint statement 0 times literally and **1** time stripped. B2's other before-quotes give the same count both ways in their named files: `t24_label_warning` 1/1, `let mut e = Sink::stderr();` 1/1, `ask_until_empty(` 1/1, `let heir_target …` 1/1, `exhaustive_size_warning(a.exhaustive, &r.out)` 1/1, `let keep = if crate::out::stdout_is_terminal() {` 1/1, the three `remedy_copy_on_stderr(crate::out::stdout_is_terminal())` 3/3, and create.rs's `Sink::stderr().line(format_args!(` 1/1. A scan of every backticked quote in sections 4 and 5 at the parents of B1, B2 and B3 found no before-text that is unique literally but repeated when stripped. Section 12 points to *Finding a site*, so it inherits the rule. |
| I-2 regtest gate | yes | I ran section 5.8's command **as printed**, from a fish shell, at the replay's top at P6 `f764dcfe` (pinned PATH, my own `CARGO_TARGET_DIR`). Results: tarball `OK` (SHA-256 pin), `Bitcoin Core daemon version v31.1.0`, `Summary [72.735s] 31 tests run: 31 passed (2 slow), 0 skipped`, exit 0. `get-core.sh` and `run.sh` at `f8f8b786` match CI's `regtest` job (same script, Core 31.1, `MR_REQUIRE_BITCOIND=1`), so a skipped row cannot pass. |
| I-3 (= moves I-3) B4 rule refs | yes | Every base ref of `Report::write`'s doc is still present after B4 `a755717d`, in `mr-cli/src/common.rs`: M11 r2 N-n-2 1, n-5 1, E45 1, M13a r5 7 (base 1/1/1/7). At P6 the refs are split by crate: N-n-2 is in `app/common.rs` with `printed()`, and n-5, E45 and M13a r5 are in mr-cli's `ReportWrite`. Section 4.3's `ReportWrite` text equals B4's code byte for byte. |

## Printed commands run (this slice)

- Section 5.5 step 3, `python3 scripts/api-move-check.py 4562e504` (the replay's C1), printed `api-move-check: ok (23686 lines moved, in order)`, rc 0. This is the folded count.
- Section 5.8 regtest: see I-2 above.
- `ci/regtest/get-core.sh`: a new `run.XXXXXX` per call, so running it twice (at P4 and at P6) into the same cache dir works; `run.sh` refuses an empty bin dir.

## Minor

None.

## Nit

- N-1 [fold] Section 5.8 does not say to remove `/scratch/code/shibboleth/mr-build-core` after the regtest runs. `get-core.sh` leaves each run's extract plus the cached tarball (about 90 MB each) for its caller to delete, so the P4 and P6 runs leave it all on disk. This wastes disk only; no result changes.
- N-2 [fold] "must print `31 tests run: 31 passed`": nextest can print `31 tests run: 31 passed (2 slow), 0 skipped`, as it did here. The quoted text is still a substring of that line, so a grep for it matches, but a grep that includes the trailing comma does not.

## Re-grade of deferred minors whose text the fold touched

The fold rewrote the regtest sentence of section 5.8, which build M-1's text also sits in (the gate omits CI's `RUSTFLAGS="-D warnings"` and `MR_REQUIRE_SHELLS`). M-1 is still Minor: CI green on the head before draft catches both. The fold did not touch build M-2 (B5's stale comment) or N-1. None is now C or I.

## Design concern (ungraded)

- The P4 and P6 gates now depend on network access to bitcoincore.org (or a warm cache). The spec makes a failed fetch a STOP, so this fails closed, but it is a scheduling dependency.
