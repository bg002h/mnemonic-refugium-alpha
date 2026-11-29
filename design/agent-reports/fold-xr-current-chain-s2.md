# Fold of whole-diff s2 into the mr current-chain build (test-only)

Branch `fix/xr-current-chain` (mr#170, draft), base head 80549b8d. Brief
`briefs/xr-fix-mr-4-fold-s2.md`; report folded: `whole-diff-xr-current-chain-s2.md` (I-1 to I-4,
K1 to K4, N-1, N-2). No production code changed. Logs: `/scratch/cache/xr-current-chain-fold-s2-logs/`.

## What changed
- `crates/mr-cli/tests/current_chain_address.rs`: rows R7 to R10 appended after R6, named
  `current_chain_` plus the report's name without `kill_`:
  R7 `current_chain_member_min_lead_printed_as_given` (K1, I-2),
  R8 `current_chain_create_successor_line_has_no_card` (K2, I-4),
  R9 `current_chain_export_spend_line_carries_only_its_set` (K3, I-3),
  R10 `current_chain_create_addendum_line_carries_the_set_peers` (K4, I-1).
  The report's texts as written, except: the `eprintln!("KILL ...")` debug lines are dropped; the
  member run is moved into a helper `member_with_flags` (the document's convention: the
  `Cmd::new(..)` run sits in a helper); doc comments reworded to drop "(mutant ...)"; `cargo fmt`.
- `design/TRACE_mr_v0_1.md`: four rows in the XR4 section, and its intro line says which rows run the
  printed command. `scripts/trace-runs-rows.txt`: R7, R8 "not printed"; R10 "printed"; R9 no line.
- `design/FIX_xr_current_chain.md`: the tests diff block regenerated from the file (checked: the
  block was byte-identical to the old file before); section 4 note; section 5 new subsection with
  the R7-R10 table and a `gate:red`/`gate:expect` pair for R10; section 6 count (4559); section 7
  coverage map (four rows) and "Not covered" paragraph; section 8 TRACE rows and runs-list block;
  section 10 sentence.
- `design/FOLLOWUPS.md`: four `deferred-minor` entries at the end: `xr-current-chain-set-peers-j-ne-i`
  (s2 N-1), `xr-current-chain-test-doc-first-command` (s2 N-2), `xr-current-chain-manual-min-lead-units`
  (s1 N-1), `xr-current-chain-spec-address-synopsis-shape` (s1 N-2). `xr-current-chain-fix` untouched.

## Decisions (the brief delegated them; reviewer, please check)
1. K2 (R8) TRACE form: it gets a TRACE row (§6, L25926) and the runs-list line `"not printed"`.
   Why: the FIX has no "line not printed" form (its "A card of another set ... is not printed" is a
   spec sentence, listed under "Not covered by a row"); the runs-list header's own class "not
   printed" is the one for a row the advisory check flags that runs no printed command, and the check
   flags R8 (hint). R7 is the same ("not printed"); R9 is not flagged, so it has no list line. The
   alternative, "printed" plus an allowlist line, is barred (the allowlist only shrinks).
   Note this stretches the header's wording ("about no command mr prints"): R7 to R9 are about a
   printed line whose test reads it and does not run it. A stronger fix (run the printed command in
   R7) would change the report's test body; I did not.
2. R7's spec quote. The report says "the `member` `--min-lead` text", and the spec has no
   member-specific sentence; I quoted §7 `address` L31767 "then the run's `--min-lead` when it is not
   the default 30 days" (the rule `member`'s line shares through `handout`), Rule cell says `member`.
3. RED rows: only R10 is RED at FIX_BASE (ran: R7, R8, R9 pass at the base, `base-rows.txt`: 3 passed,
   R10 failed `left: "slot 0: epoch 12"`), so only R10 has `gate:red`; R7-R9 are mutant-kill pins
   (section 5 says so).

## Each row fails under its mutant (scratch worktree `/scratch/cache/wt-mr-fold-s2-mut`, own `target/`)
Command (all): `cargo nextest run --locked -p mr-cli -j 8 -E 'test(/(^|::)<name>$/)'`.
- R7 under `member.rs:245:42` (`!=` to `==`): `left: false` / `right: true` (current_chain_address.rs:228),
  `1 test run: 0 passed, 1 failed`.
- R9 under `chain.rs:1082:17`: panicked at current_chain_address.rs:275:13, `1 test run: 0 passed, 1 failed`;
  under `chain.rs:1083:17`: same line, `1 test run: 0 passed, 1 failed`.
- R8 under `create.rs:2490:21` (guard to `true`, that site only): panicked at current_chain_address.rs:247:9
  (the line carries `--card`), `1 test run: 0 passed, 1 failed`.
- R10 under the I-1 plant (`.chain(Vec::<usize>::new())`): `left: "slot 0: epoch 12"` / `right: "slot 0: epoch 17"`,
  `1 test run: 0 passed, 1 failed`.
- GREEN at the head: `4 tests run: 4 passed` (`new-rows.txt`).
Caution recorded: my first R8 run reported a pass because my mutation script's one-site assert
rejected a pattern that matches three guards (L2300, L2456, L2490) and ran unmutated; the log
`red-r8.txt` is from the corrected run (pattern anchored on `let chain_peers ... match &chain {`).
A `sed` over all three guards also fails R8 (not the gate's mutant); only the L2490 site was used.

## Gate on the final head (each once to a file in the logs directory)
- `bash scripts/xr-current-chain-fix-gate.sh` (text, red, green): PASS (`final-gate-default.txt`; R1-R6 and R10 red then green).
- `... suite`: `4559 tests run: 4559 passed, 34 skipped` (4555 before, +4), failing 0 (`gate-suite.txt`).
- `... self-test`: PASS (`gate-self.txt`).
- `cargo fmt --check`, `cargo clippy --workspace --all-targets --locked -- -D warnings`, `trace-quote-check.py`
  (`0 new`, `0 unparsed`), `trace-runs-check.py` (`852 printed-command rows ... 222 run a printed command ... 0 new ... 0 not listed`):
  results in `final-*.txt` (see the commit message).
- Note: the gate's `suite` stage runs on whatever tree `GATE_DIR` holds; run it after the default stages
  (my first `suite` run read a stale tree and printed 4554; discarded).

## Findings
None Critical or Important. Minor: decisions 1 and 2 above are judgement calls the brief left open.

0 Critical, 0 Important, 2 Minor, 0 Nit
