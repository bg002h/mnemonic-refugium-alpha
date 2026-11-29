**⚠ Important: s6 M-2 is an Important finding of this FIX (row R5: the printed `--min-lead 1` reruns to epoch 0 where the run's `36h` floor gives epoch 1); it rides the FIX. STOP P-1 open (place of the `--card` values).**

# Author report: FIX xr current chain (s5 I-1 + s6 I-3)

Branch `fix/xr-current-chain` from fe4e09b8fb08da7f902b0bb88944c34a12882e0b; worktree
/scratch/cache/wt-mr-fix-current-chain. Brief `briefs/xr-fix-mr-4-author.md` (coordinator).

## Log (appended as I go)

- RED on base (rows `current_chain_address.rs`, `current_chain_current.rs`, installed in
  scratch): 4 run, 0 passed, 4 failed. Answers printed/set: address 23/34, create 12/17,
  member 23/34, current slot 2 18/29 (matches the grader's 23/12/18/23 vs 34/17/29/34).
- GREEN with the code delta (scratch, uncommitted): the 4 rows pass (4 run, 4 passed).
- One copy of the peer-picking rule: `mr_codec::chain::set_peers` (generic over `Borrow<Card>`),
  called by `export.rs` (its old inline copy removed), by `app::common::set_peer_strings`
  (address in mr-codec; current and member in mr-cli through the `common::*` re-export) and by
  `create.rs` (the `--addendum-to` card plus its set peers). `CardCall.chain` is the new field.
- s6 M-2 row (`current_chain_current_row_command_keeps_min_lead`): `current --min-lead 36h
  --lead 30d --slot 1` at height 1,259,800 prints row 2's command with `--min-lead 1`; run as
  printed with `L` = `1d` it answers "shape 0: slot 2: epoch 0" ("lead achieved 1 day"); the
  same command with `--min-lead 36h` answers "shape 0: slot 2: epoch 1". A different epoch:
  per the brief this is an **Important** of this FIX and rides it (CardCall's
  `min_lead_days: Option<u32>` becomes `min_lead: Option<&str>`, `current` passing its own text).
- **STOP P-1 (order of `--card` in the printed command).** Ruling (a) says every printed
  `mr current` command "ends with" the `--card` values (as `export`'s spend lines, and as both
  executed patches print them, after `--accept-tip`). Ruling (b) inserts the `--card` clause
  right after "this card's strings (…)," with "then", in a sentence that closes "in `mr
  current`'s synopsis order", whose synopsis puts `[--card <mr1> …]` right after `<mr1>`. The
  two rulings place `--card` differently. The FIX gives both options' exact texts; its gate runs
  option A (last, the executed patches). The coordinator rules before the build.
- Whole suite under the fix (both crates, rows installed): "4554 tests run: 4554 passed, 34
  skipped"; clippy `--all-targets -D warnings` clean; `cargo fmt --check` clean; the CI doc job
  (`RUSTDOCFLAGS="-D warnings" cargo doc … --document-private-items`) clean. So "Tests that
  change" is none: no existing row pins the one-card text on an addendum set, nor `current`'s
  `--min-lead` in days.
- Spec grep: §7 `member` and `create` hold no sentence listing the printed `mr current`
  command's arguments; `create`'s receiving-epoch line is described in §6 (L25921-25924), so the
  FIX amends it there (S3). §7 `current` (L31949-31951) points at `address`'s lines. S4 is item 2.
- Toolkit manual at 3982c148: M1 (L2433-2436), M2 (L2459-2460, the report's text), M3
  (L2556-2557, item 2), M4 (L3123-3124, `create --addendum-to`). L2435's example is a card alone:
  unchanged.
- Not in scope, noted: `upgrade`'s sweep line (`create/uprun.rs:814`) prints `mr current` too, but
  an upgraded card has no addendum.
- E78 is the next free errata number at the base and on origin/spec/w14s5a-mr (its last is E77);
  sibling FIX-xr documents may claim it: renumber at landing.
- Wordings I wrote where the report gives none (listed in FIX §12 for confirmation): S2's
  "but for the `--card` values, which come last" (option A only), S3, S4, S5 (E78), M1, M3, M4,
  the TRACE section's prose and phase name XR4, the test file and row names (suite naming,
  prefix `current_chain_`).
- Catalog row owed in the coordinator repo (`scripts/catalog/mnemonic-refugium.tsv`; I do not
  edit that repo):
  `mnemonic-refugium	xr-current-chain-fix-gate.sh	scripts/xr-current-chain-fix-gate.sh	Gate for design/FIX_xr_current_chain.md: old texts at the base, RED rows red then green in a scratch worktree, trace checks; suite and self-test by name; env FIX, FIX_BASE, GATE_DIR, GATE_LOG_DIR, TOOLKIT_REPO, MANUAL_REV.	bash scripts/xr-current-chain-fix-gate.sh [all|text|red|green|suite|self-test]`
- `ci/code-docs-exempt.txt` gains the gate script's line (as for the s2b and creator-warn FIX
  gates); `bash ci/code-docs-check.sh` ok.
- Gate, first runs: the code blocks failed `git apply` ("corrupt patch") because assembling the
  document stripped a diff's last context line (a blank source line); fixed by keeping each
  diff's trailing newline. Then `trace-runs-check.py` reported four rows "runs nothing printed":
  a `Cmd::new("<verb>")` run in the test body (or a helper ending `.go()`, read as RETTYPED)
  makes every variable derived from its output a typed command. The rows now run their printing
  command through a helper calling `run(&c.0)`, and `printed_current` takes the command with
  `.split('`')`; the check then finds all five running the printed command. Papercut filed.
- Final gate run on the committed document: `text` PASS (12 old texts, each once), `red` PASS
  (R1-R5 each fail as printed: 23/34, 12/17, 23/34, 18/29, 0/1), `green` PASS (each "1 passed";
  trace-quote-check 0 new; trace-runs-check 0 new, the five rows run the printed command);
  `suite` PASS ("4554 tests run: 4554 passed, 34 skipped", failing set = section 6's empty list,
  fmt and clippy clean); `self-test` PASS (a broken expected line turns `red` FAIL).

## Findings

- **Important (s6 M-2, rides this FIX).** `current`'s printed row commands cut `--min-lead` to
  whole days (`36h` → `1`); row R5 shows the rerun answers a different epoch (0, a one-day lead,
  for the run's own floor's 1). Fixed in the FIX by printing `current`'s own text.
- **STOP P-1.** Rulings (a) and (b) place the `--card` values differently (end of the command vs
  right after the card's strings, in synopsis order). The FIX's blocks are option A (last, the
  executed patches and `export`'s form); option B's consequences are listed in FIX §12. The
  coordinator rules before the build.
- **Confirm (wordings the report does not give):** S2's "but for the `--card` values, which come
  last", S3 (§6, `create`'s line: the only sentence listing that command's arguments), S4, E78,
  M1, M3, M4; names `set_peers`, `set_peer_strings`, `CardCall::min_lead` (renamed from
  `min_lead_days`), phase XR4, the rows' file and test names.
- Tests that change: none (whole suite green under the fix).

## Paths

- FIX: `design/FIX_xr_current_chain.md`; gate: `scripts/xr-current-chain-fix-gate.sh`
  (exempt-listed in `ci/code-docs-exempt.txt`); logs: /scratch/cache/xr4-logs,
  /scratch/cache/xr4-gate-logs; scratch tree /scratch/cache/wt-xr4-gate (detached, applied).

Counts: Critical 0 · Important 1 (s6 M-2) · Minor 0 · Nit 0 · STOP 1 (P-1)
