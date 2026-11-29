r1-fold: 1 C / 16 I folded (api I-1 as an open must-decide, MD-13); 17 M / 7 N deferred

# mr-codec API spec: the r1 fold, and its replay

Author: the fold agent (Opus, medium), 2026-10-18. Spec branch
`spec/mr-codec-api`, from `d4982d61`; fold commit `8516fbdb`. Inputs:
`design/agent-reports/mr-codec-api-spec-r1-{api,build,moves,tests}.md`.
Rulings MD-1 to MD-12 (a) unchanged; no `mr` flag, printed text, card or exit
code changes; no change to `SPEC_refugium_mr1.md` or TRACE; no randomness.

## STOPs

- **STOP-1 (api I-1): the fix needs a decision.** The reviewer's fix has
  `api::verify` and `api::address` lower-case `set_id`, `digest` and
  `kits_updated` before the call. The calls take `&VerifyRequest` /
  `&AddressRequest`, and both requests hold secrets and have no `Clone`, so
  the API cannot hand the run a lower-cased request without changing the
  signatures or copying secrets. Recorded as spec section 10 **MD-13
  (open)**: (a) the four calls take their request by value and the two
  calls lower-case in place, plus T13 `api_verify_digest_upper_case`;
  (b) `&mut` requests, lower-cased in place; (c) no code: section 3.6's
  precondition stands (the caller lower-cases); (d) copy the request,
  secrets included. **Recommend (a).** The rest of the finding (the "What a
  field holds" precondition for every other field) is folded into section
  3.6. Section 12 already STOPs the build while a must-decide is open.

No other STOP: nothing in the fold changes `mr` behaviour, the mr1 spec,
TRACE or a vector, or needs randomness.

## Per finding

| Id | Folded how | Deviation and why |
|---|---|---|
| api I-1 | §3.6 "What a field holds" paragraph; MD-13 | STOP-1 above |
| api I-2 | §3.6: `card_order`, `key_owner`, `shape_flag_order` meanings, the reviewer's text | `shape_flag_order` scoped to successors (`supersedes` set): as written ("a request that sets one and leaves it empty has no defined outcome") it made PAR-1 and T8, the create journey itself, undefined |
| api I-3 = tests C-1 | T12 is two doc tests in the stub's `api` module doc (so `api.rs` gets them verbatim) and §8.1: `no_run` (compiles) and `compile_fail` (same lines, no network) | tests C-1's text (with the `use` line). Checked in the replay: with `create`'s network parameter removed, both doc tests FAIL ("Test compiled successfully, but it's marked `compile_fail`") |
| build I-1 | §5.8: the pinned PATH, a per-session version check, `--no-fail-fast`, CI green (Windows leg) on the head before draft; §5 intro: every command on it | adds that regtest needs Core ≥ 26 (this machine's Core 25 fails 29/31 rows on their version check) |
| build I-2 | `cli_stub.rs` copies `*f` in `TipArgs::request` and `GuardArgs::request`; both stubs drop `clippy::all`; `api-stub-check.sh` puts 1.85.0 first on PATH itself and runs `cargo clippy -D warnings` and `RUSTDOCFLAGS=-D warnings cargo doc --document-private-items`; §4.1 says it | the stub's `api` module's outer `///` became `//` (`mixed_attributes_style`, as the reviewer found). The check passes, and with one `clone_on_copy` put back it exits 101 |
| build I-3 | B1 step 4: the five `seat.rs` links, the reviewer's text | none |
| build I-4 | B1 step 5: the two lines shortened; §6.3 R-FMT (a reflowed moved line is a STOP; the replay found no other) | the reviewer's text assumed `seating_card` and `seat_check_usage` were already in `export.rs` L24's and `seat.rs` L17's `use` lists; they are not, so step 5 adds them |
| build I-5 | stub and §3.3: `ScriptedIo`'s fields `said` and `terminal_out` | none; the replay's P5 gate shows `m13a_fold_r5_single_writer_source_scan` passing with `app/io.rs` scanned |
| build I-6 | §5.6/§5.7: P5 and P6 are one commit each, the RED output in the message | none |
| build I-7 | §5 "Finding a site": quoted text, not a moved line number, decides; §12 reworded; B5's sites by text | none |
| moves I-1 | `api-move-check.py` `hunks()` keeps the file on `+++ /dev/null` | none; the self-test's pure move now deletes `create/shapes.rs` with no remnant |
| moves I-2 | `api-move-check.py` compares each origin file's moved lines as an ordered sequence; `//!` lines compared unless they are the exact R-MOD header in a remnant; every `lib.rs` line checked; §6.3 Order and `//!` rules | the reviewer proposed comparing item by item via `api-items`; an ordered per-file line sequence catches the same swaps, drops and relocations without a second parser |
| moves I-3 | `api-provenance.py`: ranges `A..B`/`A...B` (A and B inclusive, `rev-list --ancestry-path`) and subfolders; regenerated; §9 | none |
| moves I-4 | `api-moves.py` keys `RENAMED` by `(file, kind, name)`; notes "B1 step 3", "B2 step 4"; `moves.tsv` regenerated (501 move, 102 stay; only notes changed) | none |
| moves I-5 | §5.1 step 2 builds `api-items` first; `api-moves.py` exits 2 printing that command when the binary is missing | none |
| tests I-1 | `golden/run.sh`: target dir from `cargo metadata`; third argument, the minimum `compared` (default 1); §5.8 passes golden-P1's count; §12 STOP | none |

## What the replay found, folded into the step text

The replay applied every step as the folded spec prints it; where a step
failed, the spec text was fixed and the step redone. None of these changes
`mr`'s behaviour.

- **B1**: `verify/parentage.rs`'s `use super::VerifyArgs;` (E0412 without
  it) and its `use crate::create::{CreateArgs, …}` (a private import of
  `create`) needed their own rule; the rename counts are now given for all
  nine twin names; the wrappers' exact text, the new blocks' placement and
  each file's two new `use` lines are printed (§4.1).
- **B2**: `finish` reaches 8 parameters (`clippy::too_many_arguments`: an
  `#[allow]` line); rootrun's `format!("{}", …)` is `useless_format` (the
  `String` is passed as it is); a parameter named `stdout_is_terminal` puts
  `,stdout` into `export.rs`, which `m13a_fold_r5_single_writer_source_scan`
  refused at the gate (the B2 commit was redone with `on_terminal`); the
  twelve calls that pass `io` and the unused imports are listed. (This also
  touches build M-3, deferred.)
- **B3**: the three record calls' places by text, and their imports.
- **C1**: made by the new `scripts/api-move-apply.py` (the move is 501
  items, not a hand job). Two rule gaps: the staying `upgrade.rs` names
  `crate::create::uprun::UpgradeRaw` (r1-build M-5's "no staying file names
  a submodule" did not hold), so R-VIS covers names the remnants' glob
  re-export skips and module lines; and moved docs that link private items
  trip rustdoc's `private_intra_doc_links` in a library, so R-LINT admits
  `#![allow(rustdoc::private_intra_doc_links)]` (`api-move-check.py` admits
  that line). §5.5 prints the script's exact output at the base; another
  list is a STOP.
- **P5**: the API's re-exports document the moved methods of `Report` and
  `SeedView`, so rustdoc then reports three moved links broken (two
  `` [`Report::write`] ``, one `` [`SeedArgs::read`] ``), which C1's pass
  could not see; P5 step 3 unlinks them.
- **Tests**: `CreateRequest`, `VerifyRequest` and `SeedRequest` implement
  `Drop`, so `..Default::default()` is E0509 for them; §3.6 and §8.2 say to
  assign fields.
- **Golden digest**: it covers outputs that hold the checkout's paths, so it
  differs between checkouts (stable within one); §5.2 and §7 say so.

## The replay

Worktree `/scratch/code/shibboleth/mr-api-r1fold-replay` (kept), branch
`replay/mr-codec-api-r1fold` (local, not pushed), from `f8f8b786`; baseline
binary `/scratch/code/shibboleth/mr-api-baseline/target/debug/mr` (kept, as
P0 step 3 makes it). Every gate on 1.85.0 (`cargo 1.85.0`, `clippy 0.1.85`,
`rustfmt 1.8.0-stable`). In each gate, fmt, clippy `-D warnings`, rustdoc
`-D warnings`, vendor-freshness, trace-quote-check (0 new, 189 allowlisted,
0 stale) and test_trace_quote_check all exit 0.

| Step | Commit | nextest | doc tests | golden (min 15525) |
|---|---|---|---|---|
| stand-in for the spec merge (design/, scripts/) | `4e2d948f` | | | |
| P0: baseline | `ce0f61d7` | 4207 passed, 34 skipped | 1 | (not yet) |
| P1: golden corpus baseline | `06854066` | 4207 | 1 | 15548 runs, 15525 compared, 0 differ, 23 not compared |
| P2: source scans read the app tree | `9d8321b7` | 4207 | 1 | 15525, 0 differ |
| P3 B1: request types | `907ca9b0` | 4207 | 1 | 15525, 0 differ |
| P3 B2: Io | `fe5e86cd` | 4207 | 1 | 15525, 0 differ |
| P3 B3: the values | `582e9b8b` | 4207 | 1 | 15525, 0 differ |
| P3 B4: the printed order | `992f3fb3` | 4207 | 1 | 15525, 0 differ |
| P3 B5: the test hooks | `301d16b3` | 4207 | 1 | 15525, 0 differ |
| P4 C1: the move | `c6f5a94a` | 4207 | 1 | 15525, 0 differ |
| P5: the API | `82766392` | 4218 passed | 3 | 15525, 0 differ |
| P6: parity | `368d7b92` | 4227 passed | 3 | 15557 runs, 15534 compared, 0 differ |

golden-P1 corpus digest (this checkout): `3f6a1d7a629ff0e58c531e57e1ff33db4e3aa19d85ace9af6a4184c2a89b216e`, both P1 runs and every gate to C1.
At C1 the five moved unit tests run in `mr-codec` by their names
(`app::create::rootrun::tests::seats_lines_skip_hot_seat` and the four
others of Appendix P.3); `git blame -C -C` on `app/create.rs` names
pre-move commits (top: `3f8d8421` 502 lines). P5's RED: `error[E0432]:
unresolved imports` of `mr_codec::api`. P6's RED: `9 tests run: 9
passed`. P5's T8 to T11 found exactly section 8's values.

Replay tools and every gate log are untracked in the worktree's
`replay-tools/` (`gate.sh`, `b1.py` … `p5.py`, `gate-logs/<step>/`,
`c1-apply.log`).

## Scripts can fail (outputs)

`api-move-check.py` on the real C1 and on four mutations of it (each an
amended copy of C1, `git checkout --detach`, never on the branch):

```
### the real C1 (c6f5a94a)
api-move-check: ok (23650 lines moved, in order)
exit 0
### a swapped line pair (app/create.rs 1761 and 1769) (mutated C1 23f63f4b)
removed from crates/mr-cli/src/create.rs, not added in order to crates/mr-codec/src/app/create.rs: r.line(format!("md1 card, in the stored numbering: {stored_text}"));
added to crates/mr-codec/src/app/create.rs, not removed in order from crates/mr-cli/src/create.rs: r.line(format!("template, in the stored numbering: {stored_text}"));
removed from crates/mr-cli/src/create.rs, not added in order to crates/mr-codec/src/app/create.rs: r.line(format!("template, in the stored numbering: {stored_text}"));
added to crates/mr-codec/src/app/create.rs, not removed in order from crates/mr-cli/src/create.rs: r.line(format!("md1 card, in the stored numbering: {stored_text}"));
api-move-check: FAIL (4 problems)
exit 1
### an edited //! line (app/create/shapes.rs line 1) (mutated C1 d2f7ec56)
removed from crates/mr-cli/src/create/shapes.rs, not added in order to crates/mr-codec/src/app/create/shapes.rs: //! `create --shapes <file>` (spec §7 `create` *Shapes and root mode*, §3
added to crates/mr-codec/src/app/create/shapes.rs, not removed in order from crates/mr-cli/src/create/shapes.rs: //! `create --shapes <file>` (spec §8 `create` *Shapes and root mode*, §3
api-move-check: FAIL (2 problems)
exit 1
### a deleted line in lib.rs (pub use network::Network;) (mutated C1 d46c95c2)
removed from lib.rs: pub use network::Network;
api-move-check: FAIL (1 problems)
exit 1
### an added line (app/keys.rs, after its first fn) (mutated C1 6ddd8871)
added to crates/mr-codec/src/app/keys.rs, not removed in order from crates/mr-cli/src/keys.rs: const ADDED: u8 = 0;
api-move-check: FAIL (1 problems)
exit 1
```

Its self-test: `api-move-check self-test: ok (1 pass case, 12 fail cases)`.

Provenance: `whole-diff-mr-M13a.md` names its scope as `2f793a1..30767ad`.
It was in the reports column of 3 rows before the fold and is in 103 now;
the row `create.rs const TEMPLATE_PRESETS` (commit `3f8d8421`, in that
range) had no report and now has `whole-diff-mr-M13a.md`. Rows naming no
report: 109 before, 39 after. `--check` passes on the regenerated files.

Golden gate (`scripts/golden/run.sh` at P6):

```
### compared 0 (a filter that matches no test; no minimum given)
     Summary [   0.003s] 0 tests run: 0 passed, 4261 skipped
mr runs: 0; compared: 0; differ: 0; not compared: 0
golden: compared 0, fewer than the minimum 1
exit 1
### a short count (one test's run against golden-P1's 15525)
     Summary [   0.037s] 1 test run: 1 passed, 4260 skipped
mr runs: 1; compared: 1; differ: 0; not compared: 0
golden: compared 1, fewer than the minimum 15525
exit 1
### probe (b): CARGO_TARGET_DIR=/scratch/code/shibboleth/mr-api-r1fold-alt-target, the checkout's target/debug/mr present, a baseline that always differs (appends a line)
     Summary [   0.041s] 1 test run: 1 passed, 4260 skipped
mr runs: 1; compared: 1; differ: 1; not compared: 0
  DIFFERS: api_parity::api_parity_verify_wrong_digest: mr --network signet verify mr1q2qgytesqqs2pprl6hkvsyppqqxpxpgnxjakqqn88sqhsjdx5fvq46wyrwc8kym3hjfgx6uc --digest 0000000000000000
exit 1
```

(The alternate target dir was removed with `cargo clean` afterwards.)

## Machine checks on the fold commit

`api-moves.py --check`: `moves.tsv: ok`; `api-provenance.py --check`:
`provenance: ok`; `api-move-check.py --self-test`: ok (1 pass, 12 fail);
`api-stub-check.sh`: `api stub: cargo check, clippy -D warnings and doc -D
warnings (1.85.0) passed`; `api-spec-check.py --base f8f8b786 --tests
<nextest list at the base>`: 78 line citations, 14 tests, 20 new names, 0
misses; `trace-quote-check.py`: 0 new / 189 allowlisted / 0 stale;
`test_trace_quote_check.py`: OK.

## Not covered

- MD-13 is open: no code for upper-case `set_id`/`digest`/`kits_updated`;
  under option (a) P5 and P6 change (signatures, T13, `run_args`) and need
  a re-replay of those two steps.
- The regtest rows (`scripts/regtest-spend/run.sh`) at P4 and P6: this
  machine's Core is 25.0 ("Bitcoin Satellite v0.2.4"); 2 of 31 rows pass and
  29 refuse on their Core ≥ 26 check, the same before and after the move.
  Needs a Core ≥ 26 or CI's `regtest` job.
- CI on the replay head (the Windows `test` leg included): not pushed.
- The replay's stand-in commit (`4e2d948f`) holds `design/` and `scripts/`
  as they were when the replay began: its `api-move-check.py` lacks the
  rustdoc R-LINT admission and it has no `api-move-apply.py`; every script
  run above used the spec branch's final copies. Reviewers probing the
  replay should run the spec branch's scripts.
- The T1 to T11 and PAR-1 to PAR-9 bodies are the replay's (§8 gives them as
  prose); they are in the replay's P5 and P6 commits.

## Observations for r2 (not findings of r1, not changed)

- The stubs' doc comments carry old step names ("B1-2: moves every
  field…", "rule B1-4", "B2-3's `io`") that B1 and B2 copy verbatim into
  `mr-cli` and `request.rs`.
- B4 removes `Report::write`'s doc comment, and `ReportWrite::write`'s doc
  (section 4.3's text) keeps n-5 and E45 but drops "review M11 r2 N-n-2" and
  "review M13a r5".
- `export.rs`'s comment "`cfg(test)` only: member-level written-form
  findings…" above `TEST_MEMBER_SKIPS` is stale after B5.

## MD-13 addendum (2026-10-18)

Brian ruled MD-13 (a), plus a rule: every secret field in a request is
heap-held. Spec commit `56ece33b` ("spec: mr-codec API: MD-13 (a) +
heap-held request secrets").

- **What changed.** The four `api` calls take their request by value;
  `api::verify` lower-cases `set_id` and `digest`, and `api::address`
  `kits_updated`, before the run (stub and section 3.1). There is a new test
  T13 `api_verify_digest_upper_case` (the restore set's digest in upper case
  passes). `run_args` passes `a.take_request()`. T12 and section 3.5 pass by
  value. Section 3.6 states the heap-held-secrets rule and section 12 adds
  it as a STOP. The six existing secret fields keep their twins' heap types
  (`Vec<String>`, `Option<String>`), which the request's `Drop` scrubs. The
  moved code reads them unchanged, and none is inline. They are not
  `Zeroizing` wrappers, though, so if the rule means the wrapper type
  literally, they need a further ruling.
- **Replay.** The old P5 (`82766392`) and P6 (`368d7b92`) are replaced on
  C1 `c6f5a94a`: P5 is now **`d12baed7`** and P6 is now **`fd21864f`**.
- **Gate counts** (pinned 1.85.0, every part green). P5: nextest 4219 passed
  and 34 skipped (12 `api.rs` tests); 3 doc tests; golden 15548 runs,
  15525 compared, 0 differ. P6: nextest 4228 passed; RED run 9/9 passed;
  golden 15557 runs, 15534 compared, 0 differ.
