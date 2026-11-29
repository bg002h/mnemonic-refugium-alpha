**⚠ 1 Important of my own (I-1): the toolkit manual still says `--held` "compares it as written" at ~L5430 (the architect gave no text for it); with STOP 2 (no plural form in the manual's Q3 block), both need the coordinator's wording.**

# Fold report: whole-diff slices 1 and 2 and the architect's c3 rulings into mr#172 / toolkit#152

(appended as the fold goes; the summary, STOPs and counts line are at the end)

## Step 0: base
`merge-master.sh /scratch/cache/wt-mr-fix-codec-refusals origin/master`: merged
361c41359d732e1c40194914baa29ab6df21c242 (commit 81ee14ea); FOLLOWUPS.md and trace-runs-rows.txt
append-vs-append conflicts resolved by the script; "mutation SKIPPED: merge changed no branch code".
The script printed no gate lines of its own (the log is 4 lines); the gate results below are my own runs.

## Step 1: RED commit 44199997
Rows of `q1-rows.rs`, `q3-rows.rs` (appended to `crates/mr-cli/tests/fj3_zero_fp.rs`) and `q2-rows.rs`
(appended to `crates/mr-cli/tests/fj1_kits_fp.rs`), FIX section 11 with block D-tests, RED rows 27-36.
`cargo nextest run --locked -p mr-cli -E 'test(/::(<the ten rows>)$/)'` (log red-q.log):
`Summary [   0.299s] 10 tests run: 2 passed, 8 failed, 3364 skipped`. Failing lines:
- fj3_zero_fp_lost_both_zero_other_seed_not_held: `no "shape 1: never spendable again: its funds are lost" in:`
- ..._not_held_rev: `no "then make a successor replacing seats @0\n" in:`
- ..._same_seed_rerun: `no "seat @3 (letter B): counted as gone: " in:`
- fj1_kits_fp_spelling_addendum_hot_parent_wrong_fp_refused, ..._right_fp_refused, ..._bundle_letter_fp_refused,
  ..._held_letter_fp_refused: `left: Some(0)` / `right: Some(1)` (the card is minted)
- fj3_zero_fp_lost_gone_line_names_seat: `no "seat @3 (letter B): counted as gone: its ms1 plate and a signer holding it are destroyed; if a root made B...` in:
- controls pass: fj1_kits_fp_spelling_addendum_hot_parent_bare, fj3_zero_fp_lost_gone_line_letter_form.

## Step 2: GREEN commit 78b66c48 (+ fix-up 276dfc07)
The three architect diffs applied with `git apply` (all three, in one command, on 44199997).
Per item (files; lines as in the diffs):
- Q1 (s1 C-1): `crates/mr-codec/src/lost.rs` (`SeedKey::zero_seat`; `holds(.., positional)`; `fills_when`'s strict
  `00000000` seat; `seed_key`), with the two doc comments (s1 N-2: `holds` and the new field, as in `q1-held.diff`).
  Spec: `design/SPEC_refugium_mr1.md` §5f *Seats and seeds of an ITEM* (the `00000000` clause); FIX 2.1 prose and
  coverage-map row (old/new from the architect); FIX 8 item 3 (b) last two sentences.
- Q2 (s1 I-1): `crates/mr-codec/src/error.rs` (`ListedFingerprintNoSeat`), `crates/mr-codec/src/kits.rs`
  (`check_roles`, the refusal before `used`); `m9_guard.rs` fixture; spec §5c grammar and refusal order; the kits
  vector `m10a_refuse_listed_fingerprint_no_seat` (the corpus entry in `corpus_m10a.rs`, file, manifest entry) and the kind
  in `m10a_kits.rs`'s list, tracing to `fj1_kits_fp_spelling_bundle_letter_fp_refused`.
- Q3 (s1 I-2): `crates/mr-codec/src/lost_text.rs` (`counted_as_gone_seat`), `crates/mr-cli/src/lost_or_stolen/gone.rs`
  (`seats_apart`); `fj3_zero_fp_lost_destroyed_same_seed_rerun` updated; spec §5f item 5.
- TRACE (`design/TRACE_mr_v0_1.md`): ten rows, one per new row, each quoting the new spec sentence; the six `L#fp`
  rows re-quoted ("unshared letter that fills a cold seat may also be written"), the keep-path row re-quoted, the
  same-seed-rerun row given the new rerun piece. `trace-runs-rows.txt` needed no line (0 new).
- FIX document: section 11 (new), RED rows 27-36, coverage map, section 6/7/8/10; gate script: blocks D-*.
Departures from the given texts or diffs:
1. `q3-gone-line.diff` puts `seats_apart` between `seats_text` and its doc line `/// Seats as "@0, @1 and @2", ascending.`;
   the line stays on `seats_text` (doc-comment slip, no behaviour).
2. The spec old/new texts are single lines; the spec file is wrapped, so each is rewrapped at 72 columns
   (`textwrap`; a code span may break across lines, as elsewhere in the file). `trace-quote-check` normalises white space.
3. The vector: my first version was a hand-made JSON; the suite (below) failed three tests for it. The fix-up
   commit puts it in the generator (`corpus_m10a.rs`; the file and `manifest.json` are byte-identical to
   `mr vectors --out`'s) and adds the file to `STAGE2` of `w14s1_hdr_cards_unchanged_at_31_or_less` (21 to 22; the
   test's own comment says STAGE2 holds kits refusal vectors with no card string and no header bits, which this is);
   a fourth test that changes. Which test the vector's `trace_rows` names is my pick (`fj1_kits_fp_spelling_bundle_letter_fp_refused`,
   the row whose TRACE row quotes the new refusal; no mr-codec test pins the new text).
4. FIX block structure: the FIX's gate extracts differences of states; the fold's changes are blocks D-spec, D-code,
   D-tests, D-update, D-trace, E-tests, E-update, E-trace, F-followups (names mine; the architect's diffs are the body of
   D-code and D-update). `built` now reverse-applies them last first and checks the tree is restored; all `git apply`s in the
   script use `-C1` (master's own appends after the Z-followups and C-trace hunks on a merged branch).

## Step 3: slice 2 commit 10a259cf
`fj3_zero_fp_hot_cold_guard_one_shape` and `fj3_zero_fp_two_zeros_two_letters` appended to `fj3_zero_fp.rs` as the
report's fix texts give them (`rustfmt`ed). Run on the head (log s2-head.log): `2 tests run: 2 passed, 3374 skipped`.
Can-fail runs:
- I-1 under plant C1 (`hot::hot_cold_guard(&ev, &hc_keys,` -> `&seat_keys,`), log s2-plantC1.log:
  `FAIL fj3_zero_fp_hot_cold_guard_one_shape` (`left: Some(1)`/exit differs: the card is created), the other passes.
- I-2 under `.../mutants.out/diff/crates__mr-codec__src__app__create.rs_line_3378_col_54.diff` (`patch -p0`, hunk at 3385, offset 15), log s2-mutant.log:
  `FAIL fj3_zero_fp_two_zeros_two_letters`, stderr `mr: seat @3's seed alone spends now, and the same seed sits in a multi-key quorum at seat @1: ... pass `--hot-cold-seed` to accept`.
Both restored with `git checkout`.
M-2: `fj3_zero_fp.rs` held THREE `println!("{t}")` (one in row 16, two in row 17), not two; all three removed (block E-update).
RED rows 37, 38 (item E) measured on the gate base (all blocks reversed): both FAIL (`left: Some(0)`; the `mr: seat @3's seed alone spends now ...` refusal),
because the base code reads `00000000` as a fingerprint; they pass on the head.
FIX blocks E-tests, E-update, E-trace; two TRACE rows (quotes: "the hot/cold guardrail, parent confirmation"; "it identifies no seat and is not compared").

## Step 4: FOLLOWUPS (commit e75d481c)
Four `deferred-minor` entries (owner "ownerless (Minor batch)"), block F-followups: `l-fp-unshared-kit-notes-compare-seedref` (s1 M-1, with the reproduction),
`tlv-handout-refusal-seats-list-format` (s1 N-1), `slice2-m1-check-roles-used-arms-unpinned` (s2 M-1), `code-docs-exempt-gate-script-lines` (s2 N-1). Entry names are mine (the form needs one).
s2 M-1, reworded for the code after Q2 and measured (logs mut-*.log; `cargo nextest run --locked -p mr-codec -p mr-cli -E 'test(/kit|fj1|addendum|m10a|m9|jf|hot/)'`):
base `2154 tests run: 2154 passed`; the three survivors' expressions still exist, 11 lines lower (`kits.rs:2590:55`, `2591:21`, `2591:64`), and each mutant
(`==`->`!=`, `||`->`&&`, `==`->`!=`) still gives 2154 passed; dropping the `chain_hot` clause of `seated` (`kits.rs:2570`) also 2154 passed.
The architect's C-A is not filed (its own FIX, mr-9). Not folded: the FOLLOWUPS entry `hot-parent-own-fp-remedy-text` (from review r1 M-1) asks a remedy text for a hot parent written with its own
fingerprint in the hot-child run; Q2's new refusal gives that remedy for `create`'s kits check only; I did not touch the entry (not in the brief).

## Step 5: toolkit manual (toolkit worktree, branch docs/xr-codec-refusals-manual)
Merged toolkit master f42e686d (clean, no conflict; merge commit 56188068, trailer added). The architect's three old/new
texts applied to `docs/manual/src/40-cli-reference/45-mr.md` (commit 5113de91): Role tokens (Q2, now ~L3527), the `--held`
paragraph (Q1, now ~L5452; the old "compared as written" two sentences replaced), the counted-as-gone block (Q3, inserted after the
"adding `--held @<i>`" block, ~L5754, with the lead-in sentence and the printed block with `<others>`).
Checks (logs toolkit-*.log, final-manualmr.log), pinned md 0.20.4 / mk 0.13.0 / ms 0.20.2 (`/scratch/cache/xr-pinned-clis/bin`), `mnemonic` built from the toolkit tree,
`mr` = the binary built from this mr head (copied to `xr-codec-refusals-fold2-logs/bin/mr`):
- `make audit` (MR_BIN set): rc 0, no "MR_BIN unset" (a first run with the machine's newer mk 0.14.0 failed the `(unreleased: mk-cli after ...)` marker lint: wrong CLIs, not the change).
- the `manual-mr` job's form (mr lines of cli-subcommands.list, `MNEMONIC_BIN=true` etc., against the toolkit worktree rather than the pinned toolkit commit; the rev file is not bumped): rc 0, 0 "MR_BIN unset". With cspell on PATH it fails "cspell: Files checked: 0" (the copied tests directory has no cspell config: an artefact of running it here; the job's runners have none), so the PATH was cut as CI has it.
- `ci/doc-flag-lint.test.sh` 15 passed; `ci/doc-gate-guard.test.sh` 158 passed; `ci/apt-cache.test.sh` all scenarios passed; `make pdf`, `make html` built.
Pushed with `git push origin HEAD:refs/heads/docs/xr-codec-refusals-manual` (0a5f2b43..5113de91). PR #152 body updated (list of changed passages).

## Step 6: gate on the mr head 276dfc07 (code and docs; this report is the commit after it)
Logs under /scratch/cache/xr-codec-refusals-fold2-logs/ (final-*.log, gate-base3.out, final-gatebuilt.log):
- FIX gate `scripts/xr-codec-refusals-fix-gate.sh`: `built` on the build head: `GATE: PASS (built)` (38 RED rows, all pass; the 21 blocks reverse-apply last first and the tree is restored).
  `apply red green each` can only run on a tree at the FIX's base (blocks not applied), so it ran in a scratch worktree
  `/scratch/cache/wt-xr-gate-base` (branch scratch/xr-gate-base, local only) made from 276dfc07 with every block reverse-applied:
  `GATE: PASS (apply red green each)` (38 rows: red 26 FAIL with the stated texts and 12 PASS; green all 38 PASS; each A, B, C PASS). Remove the worktree and branch when no longer wanted.
- whole suite `cargo nextest run --locked --workspace --all-targets --all-features --no-fail-fast -j 8`: `Summary [ 332.915s] 4622 tests run: 4622 passed, 34 skipped`
  (the first run on e75d481c, before the vector fix-up: `4622 tests run: 4619 passed, 3 failed`: corpus_drift_gate, m3_frozen_list_corpus_gate, w14s1_hdr_cards_unchanged_at_31_or_less).
- `python3 -I scripts/test_w14s2_api_inventory.py` + `cargo nextest list ... | w14s2-api-inventory.py`: rc 0; `cargo test --locked --workspace --doc --all-features`: rc 0.
- `cargo fmt --all --check` rc 0; `cargo clippy --locked --workspace --all-targets --all-features -- -D warnings` rc 0; `RUSTDOCFLAGS="-D warnings" cargo doc --locked --workspace --no-deps --document-private-items --all-features` rc 0.
- trace checks: `trace-quote-check.py` (0 new, 0 stale, 0 unparsed), `trace-runs-check.py` (0 new, 0 stale; "1 name a test not found" is on master too), `test_trace_quote_check.py`, `test_trace_runs_check.py`: rc 0.
- `decide` job's steps: `ci/run-decision-test.sh`, `sha256sum --check --strict ci/shared-ci.sha256`, `ci/code-docs-check.test.sh`, `ci/code-docs-check.sh`, `scripts/pr-merge-check.test.sh`: rc 0.
- `vendor-freshness`: `ci/repro/vendor-freshness.sh` and `.test.sh`: rc 0.
- `manual-mr`: run against the toolkit worktree (above), rc 0.
Not run: `regtest` (needs the pinned Bitcoin Core 31.1 download and a bitcoind; I did not start or touch one), `test-windows`, `test-macos` (no such hosts here).
`ci/toolkit-manual.rev` is unchanged.

## STOPs
1. Manual `45-mr.md` ~L5430 (and FIX section 8 item 3 (a)): "a declared `00000000` is no fingerprint here, but `--held` compares it as written, below" still
   says "compares it as written", the wording the architect retired for the `--held` rule (c3 Q1). The architect gave old/new texts for L5445 only. Left as it is in the manual (pushed) and in the FIX; the coordinator rules the text.
2. The manual's Q3 insert has the singular form only ("seat <others> also has letter <L>"); the architect's manual instruction gave no sentence for the several-seats form
   ("seats @j and @k also have"), which the spec carries. Left; the coordinator rules whether to add it.
No other open points; the choices I made that are mine to report are in the departures above (rewrap, vector via generator and STAGE2, block names, FOLLOWUPS names, trace row of the vector, `-C1`).

## Observations (not counted)
- FIX historical prose still holds the old wording at the places whose old text is block history (B-spec, B-trace, section 2.2/2.3 prose and the old `holds` comment in the B-code block): the D blocks supersede them in the tree; section 11 says so.
- `hot-parent-own-fp-remedy-text` (FOLLOWUPS, review r1 M-1): Q2's new text is the remedy `create`'s check gives for a hot parent written with its own fingerprint; the entry's `hotrun::parent_checks` refusal is a different text in the hot-child run. Not touched.

Findings of my own: I-1 manual ~L5430 stale wording (STOP 1); M-1 manual Q3 block lacks the several-seats form (STOP 2); N-1 s2 M-2 said two `println!`, the file held three (all removed); N-2 `q3-gone-line.diff` detached a doc line from `seats_text` (kept on it).

0 / 1 / 1 / 2
