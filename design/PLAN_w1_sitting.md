# PLAN: W1 phases 1-3 — `mr-sitting`, `mr_codec::sitting` I1/I3/I8/I9 and `verify_code`, the parity suite, ST-C-02

Slim build plan for `design/SPEC_mr_sitting.md` §1 phases 1, 2 and 3 (`mr-sitting` with `sit`, `verify`, `root`, `child`;
the I1, I3, I8, I9 readers and writers; the parity suite and E79's ST-C-02), at spec head f29e37731 (review loop closed r3,
0 Critical / 0 Important; the W2 transcription of §W2-23 item 18 applied after it, commit f29e37731). Step order, RED
rows with expected output, a spec-sentence coverage map, the tests that change, and a gate. The spec decides every text,
exit code and expected output; where plan and spec disagree the plan is the defect. Plan author: Claude Sonnet 5.5
(claude-sonnet-5-5), 2026-11-18.

Status: for review. Open questions to the coordinator are section 10 (STOP-1 … STOP-6); the plan is written to the
recommendation of each and says which step it touches, so none changes the step order.

**Class A + B.** `scripts/review-class.sh` on this change's paths gives A (`crates/mr-cli/src/`: the lib split and ST-C-02's
`crates/mr-codec/src/error.rs` is class C by path, A by text) and B (`Cargo.lock`); `crates/mr-sitting/src/` reads C by path and
is overridden upward to **B** by judgement: `mr-sitting` makes seeds from typed draws, prints them, writes the plates file, the
hand-back's fingerprints and xpubs, and checks the phone wallet's parentage. The whole-diff review
(`agent-reports/whole-diff-mr-w1-sitting.md`) is mandatory, by a model other than the builder; the coordinator runs
`coordinator/scripts/mutation-gate.sh <worktree> origin/master` before it (not part of this plan's gate).

## 1. Inputs, base and tools

- Spec: §2-§13 (phases 1-3's parts), §15, §16/§17 cites, §18 rows (all but the 32 phase-0 rows), §19 "The mr-sitting
  phases", §20, §21 items 1, 3-12, 14, 15, 18 (item 18 is W2's: §4.2, §5, §8.5, §15, §18, §20 as transcribed), §23.
  Phase 0 (§14, built, mr PR #186) is not re-planned: `design/PLAN_w1_phase0.md`.
- Rulings B1-B52 (`coordinator/status/brainstorm-seed-utility.md`) bind; the W2 spec's §W2-23 items 16-18, §W2-24 STOP-5,
  §W2-25 E-W2-9 … E-W2-11 (refugium-wallet `origin/main:design/SPEC_w2_mr_gui_sitting.md`).
- Code base: mr master 6e93ca316 (phase 0 merged: `crates/mr-codec/src/sitting/` holds `mod.rs`, `text.rs`, `handback.rs`;
  `crates/mr-codec/tests/sitting.rs` holds `ms_rr_handback_reader` and `ms_rr_handback_strict`; `child.rs`, `rootrun.rs`,
  `create.rs` carry phase 0). The build branch is cut from `plan/w1-sitting` (master plus the spec delta plus this plan);
  one PR carries all three (STOP-5). `BASE` in the gate is `6e93ca316`.
- Toolchain: `$HOME/.cargo/bin` first in PATH; `cargo --version` = 1.85.0 (`rust-toolchain.toml`); always `--locked`;
  `cargo nextest run --locked`, never `--release`; the worktree and `CARGO_TARGET_DIR` under `/scratch`, never `/tmp`.
  Capture each gate run once to a file and grep it. Tools the rows need, checked at S0: `unshare -rnm true` (exit 0),
  `prlimit --memlock=8388608 true` (exit 0), `script` (util-linux), `python3`, a host network device other than `lo`
  (rows `ms_net_signet_warns`, `ms_net_main_*` read the host's `/sys/class/net`; a host with only `lo` FAILS them, never skips).
- Baseline measured at plan time on 6e93ca316 plus the spec delta: `cargo nextest list --locked --workspace`: 4761 tests
  listed. The finished build lists 4761 + 178 + N tests (138 non-family rows: 23 codec, 1 mr-cli, 114 mr-sitting; 40 parity matrix cases; N = the lines of `crates/mr-sitting/tests/parity_refusals.list`).
- Gate: `bash scripts/plan-w1-sitting-gate.sh [--built [--full]]` (section 9). Coverage map:
  `design/PLAN_w1_sitting-coverage.tsv` (837 rows, every quote checked against the spec).
- Existing repo scripts that stay green and are NOT edited: `scripts/trace-quote-check.py`, `scripts/trace-runs-check.py`
  (both read `design/TRACE_mr_v0_1.md` only). `ci/code-docs-exempt.txt` gains this plan's gate pattern (section 5).

## 2. Phases and step order (one implementer, one worktree)

The spec numbers the phases 1 (package and binary), 2 (the I1/I3/I8/I9 module) and 3 (parity suite, ST-C-02). The plan
builds **phase 2 first**: `sit` reads I1 at §3.3 step 4, writes I3 at every plate screen, reads I8 and writes I9 at the
closing check, and `verify` prints the verify code, so the binary's rows cannot pass without the codec; the codec's rows need
nothing of the binary. Phase 1 follows in capability layers (S3-S25), each layer's rows RED first and written only
where everything a row asserts on already exists; phase 3 last (S26-S29), since the parity suite runs against the finished
`root` and `child` and ST-C-02 touches the shared `create` text. Toolkit manual and pin: S30-S31.

Every RED commit is tests, test data, the TRACE rows and (S1, S4) a compiling skeleton, never a production
behaviour; every GREEN commit makes exactly its RED set pass and leaves the whole `cli_tests` and `codec_tests` suites
unchanged apart from the tests a step lists. A RED row is run with the printed command and seen to fail for the stated
reason (section 3) before its GREEN commit is written; the failing output goes in the build report. Every RED and GREEN
commit message ends with the three trailers of RULES and names the builder's model and id. A RED commit appends its rows
(and each plan leg of section 4) to `design/TRACE_mr_sitting.md` in the four columns Row | Covers | Run | Expected; a
spec row's cells are copied verbatim from §18.2.

**S0.** Preflight, no commit. Read `CLAUDE.md` and `AGENTS.md`. `bash scripts/plan-w1-sitting-gate.sh` is PASS on the
starting head (plan mode); a FAIL means an input moved: stop and report. Run the tool checks of section 1. Record the
baseline listed count.

**S1.** RED, codec (phase 2): `crates/mr-codec/src/sitting/{plan,payload,closing}.rs` as compiling skeletons (the public
items of §2.2: `plan::{parse, write}` with the plan value type (it carries `key_a_line: Option<u32>`, the 1-based number of the `key A`
block's first line, `None` when the plan has no `key A` block (ST-PLAN-15 leaves at most one); set by `parse`, never written by
`write`) and the §4.3 checks inside `parse`, `payload::{parse, write}` (`write` returns `Result<Vec<u8>, FileError>`, spec §6, E-SIT-3),
`closing::{parse_i8, write_i8, parse_i9, write_i9}`, every body `unimplemented!()`; `mod.rs` gains `pub mod plan; pub mod
payload; pub mod closing;` and `pub fn verify_code(plan_sha256: &str, block_id: &str, fp_field: &str) -> String` as
`unimplemented!()`); fixtures `crates/mr-sitting/tests/fixtures/{plan-full,plan-c,plan-c-main,plan-k,plan-kb,plan-root,
plan-hotq,plan-none2}.txt` as §18.1 and §4.4 give them (a directory with no `Cargo.toml` yet, read by `include_str!`),
`crates/mr-codec/tests/sitting.rs` gains the 23 codec rows of section 3. The skeleton exists so the RED is a panic, not a
compile error that reddens every codec test. Nothing but the three new files and `mod.rs` changes under `sitting/`.

**S2.** GREEN, codec: I1's parser and writer with §4.3's checks and the ST-PLAN texts, I3, I8 and I9, `verify_code`
(§12.4); `plan::parse` sets `key_a_line` (section 4 leg 18). The `hot ?` grammar of §4.2 as transcribed (item 18). `Part-of: w1-bi-25`; closes `w1-bi-01`.

**S3.** GREEN only, mechanical (phase 1, §21 item 3): `crates/mr-cli/src/lib.rs` (the `mod` lines of `main.rs`, each `pub`;
`parse_cli`, `card_out_of_variadics` as `pub fn`; `pub fn finish(result, report) -> u8`; `pub fn install_panic_hook()`),
`main.rs` keeps `main` and uses `mr_cli::…`; `root::run` split into `pub fn preamble`, the shipped prompt and read, and
`pub fn run_with_input` (§13.1). No RED row: a pure move cannot fail first, and the guard is the existing suite — the whole
`cli_tests`, `codec_tests` and `api_parity` run unchanged but the three source-scan lines of section 5 (the same counts as at S0 plus S1's rows), `git diff` of every
golden and `.snap` empty, `cargo doc` clean. `crates/mr-cli/src/lib.rs` starts with `#![allow(missing_docs)]` (precedent:
`crates/mr-codec/src/app/mod.rs` line 1): the `pub mod` lines make 35 `missing_docs` warnings that `-D warnings` would fail, and adding `///` lines to
flattened argument fields risks `--help` bytes. Add no doc comment in S3. S3's last check: `cargo clippy --locked -p mr-cli --lib -- -D warnings` exits 0. Phase 1's rows exercise the new surface RED-first (S4: `ms_root_dice_hand*`,
`ms_closing_i8_parse`). Closes `w1-bi-03`. (STOP-6 asks the coordinator to confirm the no-RED exception.)

**S4.** RED, binary skeleton and the infrastructure layer (phase 1): `crates/mr-sitting` per §2.1 (member in the root
`Cargo.toml`; `Cargo.toml` with the §2.1 dependencies, `autotests = false`, `[[test]] name = "sitting_tests"`;
`src/main.rs` whose `main` is `unimplemented!()`; `src/{hardening,net,closing,hot,wipe,version}.rs` as `unimplemented!()` bodies
with their `#[cfg(test)] mod tests` holding the unit rows; `tests/all.rs` listing `rootchild`, `common/mod.rs` (the
harness: the `unshare -rnm sh -c 'mount -t sysfs sysfs /sys && exec <bin> <args>'` wrapper of §13.3, a fresh
`XDG_RUNTIME_DIR` under `/dev/shm`, `TMUX` and `STY` removed from every child's environment (only `ms_logger_detected` sets them), the binary never started under a `script` ancestor (S0 check, run as printed, prints `no script ancestor`, exit 0: `bash -c 'p=$$; while [ "$p" -gt 1 ]; do [ "$(cat /proc/$p/comm)" = script ] && { echo "script ancestor"; exit 1; }; p=$(sed "s/.*) //" /proc/$p/stat | cut -d" " -f2); done; echo "no script ancestor"'`), stdin and stderr capture, a pty helper on `libc::openpty`); `Cargo.lock` regenerated by
one `cargo build` without `--locked`, whose diff is the `mr-sitting` package entry only (no new crate; `vendor/` untouched;
`bash ci/repro/vendor-freshness.sh` passes). The stamp (K23): `crates/mr-sitting` has no `build.rs`; `crates/mr-cli/src/lib.rs`
gains `pub const GIT_COMMIT: &str = env!("MR_GIT_COMMIT");` (`crates/mr-cli/build.rs` sets `MR_GIT_COMMIT` for every target of
its package, the lib included, so the const is the stamp `mr --version` prints), and `crates/mr-cli/build.rs`'s watched paths
gain `"crates/mr-sitting/Cargo.toml"` and `"crates/mr-sitting/src"` after `"crates/mr-codec/src"` (the CHANGE line of section 5),
so an edit to `mr-sitting` alone re-runs it and both binaries print `-dirty`. The crate is Linux-only (M13): non-Linux targets compile §2.1's stub (ST-START-10, exit 2; no row: CI's `test-windows` and `test-macos` build it). Rows:
the infrastructure rows of section 3 at S4.

**S5.** GREEN: `main` spawns the worker first, hardening runs on it (§2.1, §3.3 step 1), clap for the four subcommands and
the exit scheme (§3.1, §3.2), `--version` (§3.1: clap's `version` is `<CARGO_PKG_VERSION> (<mr_cli::GIT_COMMIT>)`, a `&'static str` built once in a
`OnceLock<String>`) and `version::made_by_commit(mr_cli::GIT_COMMIT)` (§5: I2's commit field), stick detection and the network test (§3.4: `stick`, `netnames`, `Retest`), the logging-terminal
check (§3.6), the line-mode/TUI choice stub (§3.7), `root` and `child` through `mr_cli` (§13.1, §13.2) with `--from dice-hand`.
`Part-of: w1-bi-04`, `w1-bi-05`; closes `w1-bi-10`. `closing::argv` (§7.1: I8's `arg` lines
through `mr_cli::parse_cli`, its `--network` equal to the plan's), making `ms_closing_i8_parse` pass.

**S6.** RED, `sit` start layer: `tests/start.rs`, `tests/net.rs` (listed in `all.rs`), the S6 rows. **S7.** GREEN: `sit`'s
§3.3 steps 2-7 (lock, input reads through `mr_codec::sitting`, the refusals with the `<file> <path> line <n>: ` prefix and
exit 2, network test, `verify`'s §3.3 step 4 too (I1, then I2, the same prefix and exit 2; `verify` then stays `unimplemented!()` until S23, so `ms_handback_pairing` stays RED), logger check, mode choice) up to ST-START-06, then the stop of §3.5 on end of input.
`Part-of: w1-bi-04`.

**S8.** RED, the drawn-key session: `tests/sit_core.rs`, the S8 rows. **S9.** GREEN: §8.1 steps 1, 4 (drawn), 6, 7, 9 for
one drawn key on coins: the RAM folder and I3 (§3.5, §6), passphrases (§10), the plate show/check/skip (§11.1-§11.2),
I2's atomic write (§5, `networked no`), ST-END-01/02. `Part-of: w1-bi-07`. and §9.5's refusals for coins (Q9's all-equal text with the prompt again, ST-D-17's published-vector test, an empty input
prompting again), which S13 reuses.

**S10.** RED, lifecycle: the S10 rows (they extend `start.rs`, `net.rs`). **S11.** GREEN: the stale wipe, RAM-none path,
the signal and panic wipes, ST-HARD-02, the re-test before each secret screen and `networked yes`; ST-PLAN-W1 (§4.3 item 4; its `<n>` is the plan value's `key_a_line`, set by `plan::parse` since S2; the binary prints the warning after the plan is read, before the network test); S7 prints no ST-PLAN-W1. Closes `w1-bi-04` and `w1-bi-05`.

**S12.** RED, the other draw sources: `tests/sit_draws.rs`, the S12 rows. **S13.** GREEN: §8.3 method, §9.2-§9.4 (§9.5 was built at S9).

**S14.** RED, brought seeds: `tests/sit_brought.rs`, the S14 rows, and the three `sit_core.rs` rows of the readings-2 ruling
(E-SIT-17, -20, -21; RED on the S13 code). **S15.** GREEN: §8.2, §11.1 brought plates, §11.3, and those three rows.

**S16.** RED, roots, grown keys, the plate checks' branches: `tests/sit_roots.rs`, the S16 rows. **S17.** GREEN: §8.4,
§10 (B51's one asking condition and E-W2-9's emergency key), §11.2 steps 3-5 for roots. Closes `w1-bi-22` and `w1-bi-26`. `Part-of: w1-bi-07`.

**S18.** RED, the phone wallet: `tests/sit_hot.rs`, `crates/mr-sitting/tests/fixtures/w2-hot-vectors.txt` (a byte copy of
refugium-wallet `design/fixtures/w2-hot-vectors.txt`, sha256 in section 8; signet test seeds only), the S18 rows.
**S19.** GREEN: §8.5 both paths (`hot <L>`: `history::search_above`; `hot ?`: ST-HOT-09, ST-HOT-06, the search by entropy
over `Seed::bip85_child(length, i)`), I2's `hot` block, ST-HOT-05, the phone wallet plate. Closes `w1-bi-07`, `w1-bi-25`
(the codec half is S2). Texts: E-SIT-35 (ST-HOT-02, ST-HOT-06's refusals, `HOT SEED <C>`).

**S20.** RED, closing check: `tests/closing.rs`, the S20 rows. **S21.** GREEN: §8.7, §7.1's use of `closing::argv`, §7.2 through `mr_cli::parse_cli`
and `api::verify`, per E-SIT-37 (answers, I8's refusal order, the parentage form's lines). Closes `w1-bi-08`, `w1-bi-23`.

**S22.** RED, `verify`: `tests/verify.rs`, the S22 rows. **S23.** GREEN: §12 in full, with E-SIT-38's order and prompts. Closes `w1-bi-09`, `w1-bi-24`.

**S24.** RED, TUI: `tests/tui.rs` on the pty helper, the S24 rows. **S25.** GREEN: §3.7's TUI, §9.2's live dice screen,
ST-PL-17's toggle, per E-SIT-36, E-SIT-38 (`verify`'s TUI), E-SIT-39, E-SIT-40 and E-SIT-41. Closes `w1-bi-06`. After it, the four S25 REG rows
(section 3), each shown failing under its plant.

**S26.** RED, phase 3: `crates/mr-sitting/tests/parity.rs` (the matrix and the preflight row, section 3),
`crates/mr-sitting/tests/parity_refusals.list` (one TRACE row name per line, selected by §13.3's refusal-row rule, each under a comment line giving its refused command and exit code), `crates/mr-cli/tests/w1p3_texts.rs`
(listed in `all.rs`; `ms_create_root_passphrase_line_text`), the §5 test changes for ST-C-02, TRACE rows. The parity
rows pass at once (both binaries run one body); they are shown failing once on a scratch mutant (section 3, REG-MUT).
**S27.** GREEN: ST-C-02 in `error.rs` (K16, `root_passphrase_line`). `Part-of: w1-bi-12`. **S28.** Goldens: re-bless
`fj1_base/runs.json` (3 lines) and `fj2_base/runs.json` (9 lines) only, nothing else, in their own commit; `--built` fails
if any other `runs.json` or `.snap` is in the diff. Closes `w1-bi-12`. **S29.** The parity job: a `.github/workflows/ci.yml`
job whose first step is `unshare -rnm true` and fails if it fails (§13.3, AW 9), then `cargo nextest run --locked -p
mr-sitting -E 'test(/^parity::/)'` (a `.github/` change: the PR description says so; runner sysctls are Brian's alone;
the build brief authorises it, STOP-4). Closes `w1-bi-11`, `w1-bi-14` (TRACE file complete).

**S30.** Toolkit manual lockstep, in the toolkit repo (`/scratch/code/shibboleth/mnemonic-toolkit`, a worktree on a new branch
cut from toolkit master, one commit, never pushed by the build): `docs/manual/src/40-cli-reference/45-mr.md` (the
passphrase-line sentence at the "**The passphrase line**" paragraph takes ST-C-02) and the new page
`docs/manual/src/40-cli-reference/46-mr-sitting.md` (synopsis, flags, the §15 texts a holder answers; §21 item 15; the
page's name and the lint's scope are STOP-6 (c); its form, paragraph and list of texts are E-SIT-42); `docs/manual/tests/cli-subcommands.list` and `lint.sh` are not
edited (their `crate_of` knows five binaries; extending the lint to `mr-sitting` is a toolkit FOLLOWUP the build files).
The toolkit PR's own CI (its `manual` job and the doc-flag-lint mutation self-test) is green on its head before S31.
**S31.** After the toolkit PR merges (the coordinator merges it): `ci/toolkit-manual.rev` set to that toolkit master commit.
Closes `w1-bi-15` and `w1-bi-12`'s manual part; the FOLLOWUPS lines read `(resolved S31)`.

**S32.** The whole-diff review s1 fold (I-1, I-2, M-5; E-SIT-45, E-SIT-46; Brian 2026-11-18): RED, the S32 rows (section 3:
`start.rs`, `sit_core.rs`, `closing.rs`, `wipe.rs`'s unit tests), each seen failing at 670797c8e (or, for
`ms_runtime_foreign_folder`, which names a new function, under its plant); then GREEN in one commit: `wipe.rs`
(`foreign_folder`, `st_link_01`, `remove_link`, `Stale`, `wipe_stale`, `write_atomic`, `Ram::put`, `Ram::wipe_one`, `Lock::take`'s
`O_NOFOLLOW`), `sit.rs` (step 3's texts and acknowledgement, ST-RAM-01's third `<why>`), `session.rs` (`ack_links` after ST-HB-W1,
ST-CL-06 and before a plate's screen). No toolkit manual change: the page lists the texts a holder answers (E-SIT-42), and
ST-LINK-01 is answered by ST-UI-01, which it lists.

**S33.** The W1 walk fold (Brian's walk 2026-11-18; E-SIT-47 … E-SIT-59; architect-w1-walk): RED, the S33 rows (section 3:
`tests/walk.rs`, listed in `all.rs`; `tui.rs`'s `ms_walk_tui_plate_pass_hidden`; `brought.rs`'s unit `ms_walk_read_word`) with
section 5's S33 test changes, each RED row seen failing at 69fca21dc; `ms_walk_tui_plate_refusal_visible` is REG (walk 14a did not
reproduce) and is shown failing under its plant. Then GREEN in one commit: `hardening.rs` (ST-HARD-01's `<risk>` and next step,
`harden` once), `main.rs` (no hardening before the parse), `start.rs` (`host_checks` hardens first), `sit.rs` (ST-START-08),
`brought.rs` (`read_word`, `Refusal::Ambiguous`, `plate_reason`), `session.rs` (ST-M-01, ST-BR-12, the brought passphrase at step 2,
ST-PP-02, ST-PP-07 … ST-PP-09, ST-GR-01, ST-HOT-04's forms, ST-PL-01 … ST-PL-10 with `<PLATE>`, ST-PL-18 … ST-PL-20, the ms1
layout, `ask_plate_passes` hidden, ST-CL-01, ST-CL-02, ST-END-01, ST-END-02), `wipe.rs` (ST-END-03, ST-END-04, `Ram::file_path`).
Closes `w1-bi-27` with the toolkit manual lockstep (S30's page: every quoted text that changes; a toolkit PR as S30, the pin as S31).

**Final.** `bash scripts/plan-w1-sitting-gate.sh --built --full` to a file (once), grep `MISS|RESULT|GATE`; the mutation
gate and the whole-diff review follow (class B). Report the matched counts of every printed filter quoted against TRACE.

## 3. Rows (RED first)

Rows are in the spec's §18.2 (columns Covers, Run, Expected: the plan does not restate them, except where it adds a plan
leg, section 4) and the plan rows defined below the table; a test function carries the row name exactly. The TRACE file is
`design/TRACE_mr_sitting.md`. **TRACE rows: the Rule cell and its plan legs are binding.**

Kinds: RED = fails at the RED commit for the stated reason; REG = passes at master and after (seen passing at the RED
commit, kept to catch the mutant); REG-MUT (family) = a family of test functions `<row>_<case>` that passes at its RED
commit because both binaries run one body, and is shown failing once on a scratch mutant (a scratch copy of
`crates/mr-sitting/src/main.rs` that prints one extra stderr byte before `finish`; the output goes in the build report).
"stub" below means the skeleton's `unimplemented!()` (exit 101). Where a row's decisive command is not named by §18.2
(`ms_logger_detected`, `ms_start_hardening_real`'s sibling checks), the plan names it in the row's definition.

Printed RED commands (each run once per RED commit, output to a file; the `-p mr-sitting` ones exist from S4):
S1: `cargo nextest run --locked -p mr-codec -E 'test(/^sitting::ms_(plan|payload|closing|verify_code|exit_codes|fixtures)_/)'` ;
S4: `cargo nextest run --locked -p mr-sitting -E 'test(/^rootchild::/) | test(/^(hardening|net|closing|version)::tests::ms_/)'` ;
S6: `cargo nextest run --locked -p mr-sitting -E 'test(/^start::/) | test(/^net::ms_net_main_(refused|wrong_sentence)$/)'` ;
S8: `cargo nextest run --locked -p mr-sitting -E 'test(/^sit_core::/) | test(/^net::ms_net_none_silent$/)'` ;
S10: `cargo nextest run --locked -p mr-sitting -E 'test(/^start::ms_(start_stale_wipe|ram_none_warns|sit_wipe_on_sigterm)$/) | test(/^net::ms_net_(signet_warns|main_override)$/) | test(/^wipe::tests::/) | test(/^sit_core::ms_plan_letter_a_warns$/)'` ;
S12: `cargo nextest run --locked -p mr-sitting -E 'test(/^sit_draws::/)'` ;
S14: `cargo nextest run --locked -p mr-sitting -E 'test(/^sit_brought::/) | test(/^sit_core::ms_sit_(check_screen_named|stop_at_end_prompt|plates_write_failure)$/)'` ;
S16: `cargo nextest run --locked -p mr-sitting -E 'test(/^sit_roots::/)'` ;
S18: `cargo nextest run --locked -p mr-sitting -E 'test(/^sit_hot::/) | test(/^hot::tests::/)'` ;
S20: `cargo nextest run --locked -p mr-sitting -E 'test(/^closing::ms_/)'` ;
S22: `cargo nextest run --locked -p mr-sitting -E 'test(/^verify::/)'` ;
S24: `cargo nextest run --locked -p mr-sitting -E 'test(/^tui::/)'` ;
S26: `cargo nextest run --locked -p mr-cli -E 'test(/^w1p3_texts::/) | test(/(^|::)fi_create_root_passphrase_line_every_root_run$/)'` and
`cargo nextest run --locked -p mr-sitting -E 'test(/^parity::/)'` (REG-MUT).
S32: `cargo nextest run --locked -p mr-sitting -E 'test(/^start::ms_start_(stale_link_removed|stale_link_eof|stale_file_removed|lock_link_removed)$/) | test(/^sit_core::ms_sit_hand_back_tmp_(link_removed|file_unlinked|folder)$/) | test(/^closing::ms_sit_closing_tmp_link_removed$/) | test(/^wipe::tests::ms_ram_(put_tmp_link|wipe_one_link)$/)'`
S33: `cargo nextest run --locked -p mr-sitting -E 'test(/^walk::ms_walk_/) | test(/^tui::ms_walk_tui_plate_pass_hidden$/) | test(/^brought::tests::ms_walk_read_word$/)'`
(with `ms_walk_tui_plate_refusal_visible` under its plant: `-E 'test(/^tui::ms_walk_tui_plate_refusal_visible$/)'`)
(with `ms_runtime_foreign_folder`'s RED under its plant: `-E 'test(/^wipe::tests::ms_runtime_foreign_folder$/)'`).
At each step every failure must be a row of the printed set (or a test of section 5's list for that step); any other
failure is a STOP (never edit the test to pass). The rows of a step that sit in the sitting files of an earlier step
(`start.rs`, `net.rs`) are the step's own; the earlier step's rows stay green.

<!-- rows:begin -->
| Row | Kind | File | Step | RED failure (stated reason) | Wrong implementation it catches |
|---|---|---|---|---|---|
| `ms_closing_files_roundtrip` | RED | mr-codec sitting.rs | S1 | `closing::parse_i8` panics | I9 `result` other than `pass`/`fail` accepted; I8 `arg` lines re-joined on one line |
| `ms_exit_codes_pinned` | REG | mr-codec sitting.rs | S1 | none: `(SUCCESS, FAILURE, USAGE) == (0, 1, 2)` holds at master | a changed constant (the gate runs the row after S2 as the mutant check) |
| `ms_fixtures_not_published` | REG | mr-codec sitting.rs | S1 | none: passes at master (every §9.6 string is outside `PUBLISHED_TEST_TAILS`) | a §9.6 string replaced by a published vector |
| `ms_payload_roundtrip` | RED (plan row) | mr-codec sitting.rs | S1 | `payload::parse` panics | the writer adding a trailing empty line or a second plate block; `ms1` written with grouping spaces |
| `ms_payload_titles_fit` | RED | mr-codec sitting.rs | S1 | `payload::write` panics | a 19-byte title accepted; titles cut instead of refused; a lower-case title; a refusal that panics instead of returning `Err` at line 5 |
| `ms_plan_block_rules` | RED | mr-codec sitting.rs | S1 | `plan::parse` panics | ST-FILE-06 at the bad line instead of the block's first line; a repeated `person` ignored; `keys B` read as `key B` |
| `ms_plan_coin_mismatch` | RED | mr-codec sitting.rs | S1 | `plan::parse` panics | the coin test skipped on `signet`, or applied to the hot-path lines only; a wrong-coin hot-path given ST-PLAN-10; ST-PLAN-10 deferred after §4.3's checks |
| `ms_plan_example_parses` | RED | mr-codec sitting.rs | S1 | `plan::parse` panics `not implemented` | a parser that drops `hot-plate` or reorders blocks, so `write(parse(b)) != b`; a hot block parsed as 4 keys |
| `ms_plan_existing_question_mark` | RED | mr-codec sitting.rs | S1 | `plan::parse` panics | `make existing` accepted for `key K` |
| `ms_plan_grown_letter_a` | RED | mr-codec sitting.rs | S1 | `plan::parse` panics | a root child with letter A accepted (A is a root's letter) |
| `ms_plan_grown_seed_reserved` | RED | mr-codec sitting.rs | S1 | `plan::parse` panics | `make grown seed B` accepted as a root-less grown key |
| `ms_plan_hot_floor_15_refused` | RED | mr-codec sitting.rs | S1 | `plan::parse` panics | `hot-floor 15` accepted (range 0..15), or refused with a text that is not ST-FILE-09 |
| `ms_plan_hot_holder_own_seed` | RED | mr-codec sitting.rs | S1 | `plan::parse` panics | ST-PLAN-20 naming one person twice, or not checked when the parent is a `key ?` |
| `ms_plan_hot_parent_missing` | RED | mr-codec sitting.rs | S1 | `plan::parse` panics | `hot E 12` accepted when no key E exists; `hot-parent` matched on person only |
| `ms_plan_hot_paths` | RED | mr-codec sitting.rs | S1 | `plan::parse` panics | the hot-path order unchecked; the fifth path compared with the wrong seat |
| `ms_plan_hot_question_grammar` | RED (plan row) | mr-codec sitting.rs | S1 | `plan::parse` panics | `hot ? 12` accepted; a `hot-floor-by-letter` line still read; `hot B 12` accepted with no `hot-floor`; the writer emitting a length after `hot ?` |
| `ms_plan_line_order` | RED (plan row) | mr-codec sitting.rs | S1 | `plan::parse` panics | a swapped `role`/`person` pair accepted, or refused as ST-FILE-05 (a repeat) instead of ST-FILE-10 |
| `ms_plan_magic_and_version` | RED | mr-codec sitting.rs | S1 | `plan::parse` panics | `refugium-plans 1` read as a newer version; `refugium-plan 2` as a bad magic |
| `ms_plan_mask_rules` | RED | mr-codec sitting.rs | S1 | `plan::parse` panics | the four mask checks in another order (file order of the line named), or one left out (`letters none` used by no key accepted) |
| `ms_plan_root_numbering` | RED | mr-codec sitting.rs | S1 | `plan::parse` panics | root numbers `1, 3` accepted; ST-PLAN-14 checked before ST-PLAN-26 |
| `ms_plan_text_rules` | RED | mr-codec sitting.rs | S1 | `plan::parse` panics | an eight-case `<what>` table with one text swapped; line numbered 0-based or at the file end instead of the bad line |
| `ms_plan_unique_letters_seats_roles` | RED | mr-codec sitting.rs | S1 | `plan::parse` panics | seat uniqueness checked within one key only; ST-PLAN-19 keyed on person alone |
| `ms_verify_code_vector` | RED | mr-codec sitting.rs | S1 | `verify_code` panics | a separator or trailing newline missing from the hashed bytes; lower-case hex; the wrong 8-digit slice |
| `ms_cli_args_and_version` | RED (plan row) | mr-sitting rootchild.rs | S4 | binary exits 101 (stub) | `verify --key A --hot` accepted; `--version` without the commit8; `sit` accepted without `--hand-back`; a `--help` that exits 2 |
| `ms_closing_i8_parse` | RED | mr-sitting closing (unit, src/) | S4 | `closing::argv` is `unimplemented!()` | a hand-rolled word splitter instead of `mr_cli::parse_cli`; `--network main` accepted for a signet plan |
| `ms_logger_detected` | RED | mr-sitting rootchild.rs | S4 | no ST-LOG-01 | `TMUX` empty read as set; the `script` ancestor walk stopping at the parent |
| `ms_made_by_stamp` | RED (plan row) | mr-sitting version (unit, src/) | S4 | `made_by_commit` is `unimplemented!()` | K23's stamp written as is (`unknown`, `<commit8>-dirty`), so the shipped I2 reader refuses the hand-back (ST-FILE-09); an upper-case or 7-digit stamp passed through |
| `ms_net_retest_new_name` | RED | mr-sitting net (unit, src/) | S4 | `Retest::check` is `unimplemented!()` | the rule firing on every re-test, or only on the first |
| `ms_net_unreadable_fail_closed` | RED | mr-sitting net (unit, src/) | S4 | `netnames` is `unimplemented!()` | an unreadable `/sys/class/net` read as no network |
| `ms_root_dice_hand` | RED | mr-sitting rootchild.rs | S4 | `mr-sitting root` exits 101 (stub) | the 237 bits taken from the first 237 rolls of a different mapping; the dropped last bit kept |
| `ms_root_dice_hand_counts` | RED | mr-sitting rootchild.rs | S4 | exits 101 (stub) | ST-D-07 with N=252; 120 rolls accepted with the last dropped |
| `ms_root_dice_hand_equals_coins` | RED | mr-sitting rootchild.rs | S4 | exits 101 (stub) | a dice-hand run that prints its own preamble; `run_with_input` handed the rolls as dice, not coins |
| `ms_root_dice_hand_letters_none_mixed` | RED | mr-sitting rootchild.rs | S4 | exits 101 (stub) | ST-R-01 printed before the `--letters none` mixing refusal; the roll read first |
| `ms_root_dice_hand_exact_bits` | REG (plan row) | mr-sitting rootchild.rs | S4 | passes at the head; fails under the s2 mutant F7 (`rootchild.rs:76` boundary moved off 237 bits) | a dice-hand root that reaches exactly 237 bits refused or asked for one roll more (s2 I-5) |
| `ms_start_hardening_real` | RED | mr-sitting rootchild.rs | S4 | binary exits 101 (stub) | hardening run before the worker spawn (spec §2.1/§3.3 order); the warning not printed once |
| `ms_start_hardening_warning` | RED | mr-sitting hardening (unit, src/) | S4 | `harden` is `unimplemented!()` | an `mlockall` failure that aborts; ST-HARD-01 printed with the wrong `<what>`; printed twice |
| `ms_stick_detection` | RED | mr-sitting net (unit, src/) | S4 | `stick::detect` is `unimplemented!()` | markers alone, or the property alone, taken as the stick; `/proc/modules` absent read as a failure |
| `ms_file_refusals_exit_2` | RED (plan row) | mr-sitting start.rs | S6 | `sit` and `verify` exit 101 | a refused plan or hand-back exiting 1; the `<file>` word wrong (`plan`, `hand-back`); the prefix missing or `line` 0-based |
| `ms_line_mode_history_off` | RED | mr-sitting start.rs | S6 | no first-line ST-START-05 | the history-off line printed in TUI mode too, or after ST-START-06 |
| `ms_net_main_refused` | RED | mr-sitting net.rs | S6 | `sit` exits 101 | the network test run after the first draw prompt; `no` taken as consent |
| `ms_net_main_wrong_sentence` | RED | mr-sitting net.rs | S6 | `sit` exits 101 | a sentence match that ignores the last word; the match rule's trim missing |
| `ms_sit_start_screen_names` | RED (plan row) | mr-sitting start.rs | S6 | `sit` exits 101 | a brought key listed as ST-NAME-02 |
| `ms_start_closing_flags` | RED | mr-sitting start.rs | S6 | `sit` exits 101 | ST-START-08 raised only after a secret is read; ST-START-09 as a clap text |
| `ms_start_file_refusals` | RED | mr-sitting start.rs | S6 | `sit` exits 101 | the hand-back existence test run after the start screen; `--closing-out` not tested |
| `ms_start_lock_held` | RED | mr-sitting start.rs | S6 | `sit` exits 101 (stub), expected 2 and ST-START-02 | the lock taken after the stale wipe; a refusal that exits 1 |
| `ms_handback_roundtrip` | RED | mr-sitting sit_core.rs | S8 | no hand-back to read | a hand-back whose block order is not header, roots, keys, hot |
| `ms_net_none_silent` | RED | mr-sitting net.rs | S8 | no session, exit 1 | a network text printed on `lo` only; `networked yes` written |
| `ms_payload_one_block` | RED | mr-sitting sit_core.rs | S8 | no I3 file while the plate screen is shown | the file appended instead of replaced; folder mode 0755; `ms1` of the wrong entropy |
| `ms_sit_all_equal` | RED | mr-sitting sit_core.rs | S8 | no Q9 text | 252 `H` accepted as drawn; the prompt not shown again |
| `ms_sit_bad_yn_answer` | RED (plan row) | mr-sitting sit_core.rs | S8 | no ST-UI-02 | `x` taken as `n` |
| `ms_sit_coins_count` | RED | mr-sitting sit_core.rs | S8 | no ST-D-12 | an off-by-one count text; the count of non-whitespace characters, not flips |
| `ms_sit_drawn_coins` | RED | mr-sitting sit_core.rs | S8 | `sit` stops after ST-START-06 (end of input, exit 1), expected exit 0 and the §9.6 words | the fingerprint taken without the typed passphrase, or from the letter-less entropy; a `tpub` re-encoded; `verified` written `no` |
| `ms_sit_engrave_no_resends` | RED | mr-sitting sit_core.rs | S8 | no ST-PL-02 | `n` re-drawing the key, or an I3 appended |
| `ms_sit_eof_stops` | RED | mr-sitting sit_core.rs | S8 | exit 101 | end of input read as an empty answer |
| `ms_sit_handback_atomic` | RED | mr-sitting sit_core.rs | S8 | no hand-back written | a hand-back written in place (no `.tmp` rename); mode 0644; `made-by` missing the commit8 |
| `ms_sit_handback_write_failure` | RED (plan row) | mr-sitting sit_core.rs | S8 | no ST-HB-W2 | a failed write that ends the session; ST-HB-W1 printed before the write; the hand-back folder removed by the test not re-created |
| `ms_sit_passphrase_prompts` | RED | mr-sitting sit_core.rs | S8 | no ST-PP-01 | the mismatch text shown but only one prompt again; the passphrase echoed |
| `ms_sit_plate_mistyped` | RED | mr-sitting sit_core.rs | S8 | no ST-PL-07 | a mistyped word accepted; ST-PL-09 not shown |
| `ms_sit_published_drawn` | RED | mr-sitting sit_core.rs | S8 | no ST-D-17 | the published test made without the 15 `T` offset (a tail compare on the wrong bits) |
| `ms_sit_skip_ack` | RED | mr-sitting sit_core.rs | S8 | no ST-PL-10 | the acknowledgement matched case-sensitively; `verified yes` kept |
| `ms_sit_skip_ack_wrong` | RED | mr-sitting sit_core.rs | S8 | no ST-PL-11 | a near-miss sentence accepted |
| `ms_sit_transcript_drawn` | RED (plan row) | mr-sitting sit_core.rs | S8 | ordered transcript absent | ST-END-01 after the hand-back line |
| `ms_sit_check_screen_named` | RED (plan row) | mr-sitting sit_core.rs | S14 | ST-PL-03 printed without `Seed C (bob, cosigner): ` | the name printed on ST-PL-03's first showing only, or on ST-PL-04 |
| `ms_sit_plates_write_failure` | RED (plan row) | mr-sitting sit_core.rs | S14 | ST-PL-01 printed after a failed I3 write; no ST-HARD-01 | ST-PL-01b printed but the earlier plate's `plates` left in place |
| `ms_sit_stop_at_end_prompt` | RED (plan row) | mr-sitting sit_core.rs | S14 | ST-END-04 ends with `; the closing check was not run` | ST-END-03 printed; end of input at ST-END-01 read as its Enter (exit 0) |
| `ms_hard_wipe_failure_text` | RED (plan row) | mr-sitting wipe (unit, src/) | S10 | `wipe` is `unimplemented!()` | ST-HARD-02 missing the path; the exit code changed by the wipe failure |
| `ms_net_main_override` | RED | mr-sitting net.rs | S10 | refused at ST-NET-02 (exit 1) | a case-sensitive sentence match; ST-NET-05 answer `yes` accepted only lower-case |
| `ms_net_signet_warns` | RED | mr-sitting net.rs | S10 | no ST-NET-01 and `networked no` | the warning with the names unsorted or without `lo` removed |
| `ms_plan_letter_a_warns` | RED | mr-sitting sit_core.rs | S10 | no ST-PLAN-W1 | the warning raised as a refusal; ST-BR-10 text used |
| `ms_ram_none_warns` | RED | mr-sitting start.rs | S10 | no ST-RAM-01; ST-PL-01 printed | a `refugium-sitting` folder created outside tmpfs |
| `ms_sit_wipe_on_sigterm` | RED | mr-sitting start.rs | S10 | the folder remains after SIGTERM | a handler that exits before the wipe; exit 0 |
| `ms_start_stale_wipe` | RED | mr-sitting start.rs | S10 | no ST-START-01; the stale file not zeroed | unlink without overwrite; the wipe after the input files are read |
| `ms_net_eof_at_warning_stops` | RED (plan row) | mr-sitting net.rs | S10 | the start screen printed after end of input at ST-NET-01's ST-UI-01 | end of input at ST-UI-01 read as Enter; the stop printed without ST-END-03 |
| `ms_sit_start_screen_hotq` | RED (plan row) | mr-sitting start.rs | S10 | `start_names` panics (`unimplemented!`), exit 101 | the brought form printed with a guessed or empty letter; the parent named by `hot-holder` alone |
| `ms_start_closing_flags_first` | RED (plan row) | mr-sitting start.rs | S10 | ST-START-07, ST-START-03 printed in place of ST-START-09, ST-START-08 | the closing-flag check after a path check |
| `ms_start_unreadable_inputs` | RED (plan row) | mr-sitting start.rs | S10 | the S7 texts `cannot be read (<os error>)` and `the session lock: <os error>` | an unreadable file reported as ST-FILE-01 or exit 1; the lock's path missing |
| `ms_sit_dice_hand_too_few` | RED | mr-sitting sit_draws.rs | S12 | no ST-D-07 | the roll count text counting bits, not rolls |
| `ms_sit_dice_hand_too_many` | RED | mr-sitting sit_draws.rs | S12 | no ST-D-08 | extra rolls silently dropped |
| `ms_sit_drawn_dice_hand_equals_coins` | RED | mr-sitting sit_draws.rs | S12 | method `1` unsupported: no ST-D-01 | 5 and 6 mapped to two bits; the dropped second bit kept |
| `ms_sit_drawn_dice_hashed` | RED | mr-sitting sit_draws.rs | S12 | method `2` unsupported | the hash taken over the raw digits with separators; the first 252 bits of the wrong digest |
| `ms_sit_drawn_pills_equals_coins` | RED | mr-sitting sit_draws.rs | S12 | method `4` unsupported | TOSS_RULE printed after ST-D-13b; the 22 words placed after the last flips |
| `ms_sit_draws_bad_character` | RED | mr-sitting sit_draws.rs | S12 | no ST-D-16 | the character echoed; 1-based position off by one |
| `ms_sit_method_default` | RED | mr-sitting sit_draws.rs | S12 | no ST-M-01 | `5` accepted as dice; Enter read as method 2 |
| `ms_sit_pills_counts_and_words` | RED | mr-sitting sit_draws.rs | S12 | no ST-D-14 | a non-word accepted; the draw numbered from 0 |
| `ms_sit_brought_12_no` | RED | mr-sitting sit_brought.rs | S14 | no ST-BR-09 | a hand-back written after the refusal; the RAM folder left |
| `ms_sit_brought_12_yes` | RED | mr-sitting sit_brought.rs | S14 | no ST-BR-08 | a 12-word seed given a 32-byte I3 ms1 |
| `ms_sit_brought_24` | RED | mr-sitting sit_brought.rs | S14 | no ST-BR-01 | the letter read from the wrong nibble; a passphrase prompt that is not ST-PP-02 |
| `ms_sit_brought_clash` | RED | mr-sitting sit_brought.rs | S14 | no ST-BR-07 | the clash found after the first draw prompt |
| `ms_sit_brought_first` | RED | mr-sitting sit_brought.rs | S14 | ST-M-01 printed first | brought seeds asked in plan order among the draws |
| `ms_sit_brought_letter_a` | RED (plan row) | mr-sitting sit_brought.rs | S14 | no ST-BR-10 | ST-BR-10 raised as a refusal |
| `ms_sit_brought_plate_choice` | RED (plan row) | mr-sitting sit_brought.rs | S14 | no ST-PL-12 | `n` making a payload; ST-PL-14 missing; a `y` plate titled other than `SEED K` |
| `ms_sit_brought_refusals` | RED | mr-sitting sit_brought.rs | S14 | no ST-BR-02 | a refusal that echoes the typed word; the prompt not repeated |
| `ms_sit_transcript_brought` | RED (plan row) | mr-sitting sit_brought.rs | S14 | ordered transcript absent | ST-BR-06 after ST-PP-02 |
| `ms_sit_grown_emergency_passphrase` | RED | mr-sitting sit_roots.rs | S16 | no ST-PP-05 for E | ST-PP-05 for every grown `creator` key (person unchecked: F asked); any person ending `-emergency` (F asked); no ST-PP-05 for E |
| `ms_sit_grown_passphrase` | RED | mr-sitting sit_roots.rs | S16 | no ST-PP-05 | a prompt for D or the phone wallet seed (B51 broken) |
| `ms_sit_plate_wrong_passphrase` | RED | mr-sitting sit_roots.rs | S16 | no ST-PL-08 | ST-PL-07 for a passphrase mistake |
| `ms_sit_root_fp_screen_only` | RED | mr-sitting sit_roots.rs | S16 | no K12 line | the root fingerprint written to I2 |
| `ms_sit_root_grown` | RED | mr-sitting sit_roots.rs | S16 | no `root 1` block | the root plate after its children; `child` fingerprint without the key's passphrase |
| `ms_sit_root_skip_covers` | RED | mr-sitting sit_roots.rs | S16 | no `verified no` | `verified no` on the root only |
| `ms_sit_transcript_root` | RED (plan row) | mr-sitting sit_roots.rs | S16 | the ordered transcript is absent | ST-PL-13 omitted for the creator's grown key; K11 missing after a root passphrase; ST-PL-13 before the root's plate; ST-PL-15 prefixed twice |
| `ms_sit_wrong_plate_checked` | RED | mr-sitting sit_roots.rs | S16 | no ST-PL-05 | the identity test after the key test |
| `ms_sit_wrong_plate_not_yet` | RED | mr-sitting sit_roots.rs | S16 | no ST-PL-06 | ST-PL-05 text for an unchecked plate |
| `ms_plan_hot_seat_optional` | RED | mr-sitting sit_hot.rs | S18 | no hand-back | a `hot-seat` line written when the plan has none |
| `ms_sit_hot_basic` | RED | mr-sitting sit_hot.rs | S18 | no ST-HOT-04 | the search not skipping taken letters |
| `ms_sit_hot_brought_12_words` | RED (plan row) | mr-sitting sit_hot.rs | S18 | no search at 12 | a 12-word child searched at length 24 |
| `ms_sit_hot_brought_child` | RED | mr-sitting sit_hot.rs | S18 | no ST-HOT-09 | ST-HOT-06 asked before ST-HOT-09; the index found by floor, not by entropy |
| `ms_sit_hot_brought_letter_taken` | RED | mr-sitting sit_hot.rs | S18 | no ST-HOT-08 | the parent's own letter allowed |
| `ms_sit_hot_brought_made_before` | RED | mr-sitting sit_hot.rs | S18 | ST-HOT-06 shown after `y` | `y` taken as a word to record |
| `ms_sit_hot_brought_none` | RED | mr-sitting sit_hot.rs | S18 | no ST-HOT-03 | an empty line read as a refusal and asked again |
| `ms_sit_hot_brought_not_child` | RED | mr-sitting sit_hot.rs | S18 | no ST-HOT-07 | a non-child accepted at index 0 |
| `ms_sit_hot_brought_other_answer` | RED (plan row) | mr-sitting sit_hot.rs | S18 | no repeat of ST-HOT-09 | an unknown answer taken as `n` |
| `ms_sit_hot_brought_parent_passphrase` | RED (plan row) | mr-sitting sit_hot.rs | S18 | no search with the passphrase | the child searched from the bare parent; `hot-parent-passphrase no` |
| `ms_sit_hot_brought_refusals` | RED (plan row) | mr-sitting sit_hot.rs | S18 | no ST-BR-0x | an ms1 string accepted at ST-HOT-06 |
| `ms_sit_hot_exhausted_no` | RED | mr-sitting sit_hot.rs | S18 | no ST-HOT-03 | a `hot` block written after `n` |
| `ms_sit_hot_other_length` | RED | mr-sitting sit_hot.rs | S18 | no ST-HOT-02 | the other length searched with the first floor reset |
| `ms_sit_hot_taken_read_letters` | RED | mr-sitting hot (unit, src/) | S18 | `taken` is `unimplemented!()` | read letters omitted from the set |
| `ms_sit_hot_words_screen` | RED | mr-sitting sit_hot.rs | S18 | no ST-HOT-05 | ST-HOT-05 printed on a non-secret screen |
| `ms_sit_plate_order` | RED | mr-sitting sit_hot.rs | S18 | plate order wrong or absent | the phone wallet plate before the keys |
| `ms_sit_transcript_hot` | RED (plan row) | mr-sitting sit_hot.rs | S18 | ordered transcript absent | ST-NAME-05 missing at the phone wallet screen |
| `ms_sit_closing_bad_command` | RED (plan row) | mr-sitting closing.rs | S20 | no ST-CI-05 | clap's whole error pasted instead of its first line |
| `ms_sit_closing_bad_files` | RED | mr-sitting closing.rs | S20 | no ST-CI-01 | ST-CI-03 missed when `--passphrase` is in the middle of the words |
| `ms_sit_closing_later` | RED | mr-sitting closing.rs | S20 | no ST-CL-02 | an I9 written for `later` |
| `ms_sit_closing_later_no_plate` | RED | mr-sitting closing.rs | S20 | no ST-CL-02 form (b) | form (a) for a creator's grown key |
| `ms_sit_closing_ready_fail` | RED (plan row) | mr-sitting closing.rs | S20 | no ST-CL-04 | `result pass` written after a failing check |
| `ms_sit_closing_ready_pass` | RED | mr-sitting closing.rs | S20 | no ST-CL-01 | I9 written before the check; the seeds value missing the holder's other seeds |
| `ms_sit_stop_after_handback` | RED (plan row) | mr-sitting closing.rs | S20 | no ST-END-04 | ST-END-03 text (no hand-back kept) |
| `ms_handback_pairing` | RED | mr-sitting verify.rs | S22 | exits 101 | plan-sha256 not compared; a prompt printed before the refusal |
| `ms_verify_ambiguous` | RED | mr-sitting verify.rs | S22 | exits 101 | the first candidate taken |
| `ms_verify_grown_mismatch` | RED | mr-sitting verify.rs | S22 | `verify` exits 101 | ST-V-04 key form for a grown key; a code printed |
| `ms_verify_hot_letter_a` | RED | mr-sitting verify.rs | S22 | exits 101 | a hot child of letter A reported as ST-V-06 |
| `ms_verify_hot_match` | RED | mr-sitting verify.rs | S22 | exits 101 | the phone wallet matched against the parent's fingerprint |
| `ms_verify_hot_mismatch` | RED (plan row) | mr-sitting verify.rs | S22 | `verify` exits 101 | hot identity by letter, no compare |
| `ms_verify_key_match` | RED | mr-sitting verify.rs | S22 | `verify` exits 101 | the verify code printed on a mismatch |
| `ms_verify_key_mismatch` | RED (plan row) | mr-sitting verify.rs | S22 | `verify` exits 101 | fingerprint not compared |
| `ms_verify_no_block` | RED | mr-sitting verify.rs | S22 | exits 101 | ST-V-06 exit 2 |
| `ms_verify_root_match` | RED | mr-sitting verify.rs | S22 | `verify` exits 101 | the code over the wrong fingerprint order |
| `ms_verify_root_mismatch` | RED (plan row) | mr-sitting verify.rs | S22 | `verify` exits 101 | identity by mask, no child compare |
| `ms_verify_selector_absent` | RED | mr-sitting verify.rs | S22 | exits 101 | ST-V-05 instead of ST-V-08; exit 1 |
| `ms_verify_selector_disagrees` | RED | mr-sitting verify.rs | S22 | exits 101 | a selector overriding the content |
| `ms_verify_writes_nothing` | RED | mr-sitting verify.rs | S22 | exits 101 (the folders are unchanged, vacuously: the row also asserts exit 0 of a verify) | a RAM folder or lock file created by `verify` |
| `ms_tui_dice_hand_bits_toggle` | RED (plan row) | mr-sitting tui.rs | S24 | no ST-PL-17 | ST-PL-17 shown in line mode |
| `ms_tui_dice_keys` | RED | mr-sitting tui.rs | S24 | no ST-D-02 | Backspace not removing a roll; ST-D-05 digit counted |
| `ms_tui_restores_terminal` | RED | mr-sitting tui.rs | S24 | no alternate screen | termios not restored on Ctrl-C; ST-END-03 printed inside the alternate screen |
| `ms_tui_screen_layout` | RED (plan row) | mr-sitting tui.rs | S24 | no ST-UI-03 as last line | `*` echoed for a passphrase; ST-NAME missing from line 1 |
| `ms_tui_root_dice_hand_bits` | REG (plan row) | mr-sitting tui.rs | S25 | none: written after S25 GREEN; shown failing under its plant | a root's ST-PL-17 built as a drawn seed's (plant: `false` for the `Kind::Root` test at session.rs's `pl17_lines` call) |
| `ms_tui_session_end` | REG (plan row) | mr-sitting tui.rs | S25 | none: written after S25 GREEN; shown failing under its plant | a hold that does not wait (plant: `Tui::hold` returns after ST-UI-01 without reading a line) |
| `ms_tui_signal_restores` | REG (plan row) | mr-sitting tui.rs | S25 | none: written after S25 GREEN; shown failing under its plant | the signal path leaving the terminal raw (plant: no `restore_terminal()` in `wipe::stop_on_signal`) |
| `ms_tui_verify_after_restore` | REG (plan row) | mr-sitting tui.rs | S25 | none: written after S25 GREEN; shown failing under its plant | `verify`'s result printed inside the alternate screen (plant: `sit::verify` prints before `drop(tui)`) |
| `ms_create_root_passphrase_line_text` | RED | mr-cli w1p3_texts.rs | S26 | K16's old text printed | ST-C-02 put in `mr child` only; the shipped sentence kept in one of the two root runs |
| `ms_parity_child` | REG-MUT (family) | mr-sitting parity.rs | S26 | none (as ms_parity_root) | `child` with `--check` reading a different stdin |
| `ms_parity_preflight` | RED (plan row) | mr-sitting parity.rs | S26 | `unshare -rnm true` not run first | a suite that skips when unshare fails |
| `ms_parity_refusals` | REG-MUT (family) | mr-sitting parity.rs | S26 | none (as ms_parity_root) | a refusal printed by one binary without the `mr: ` prefix |
| `ms_parity_root` | REG-MUT (family) | mr-sitting parity.rs | S26 | none: both binaries run one body; shown failing once on a scratch mutant | a `root` path that prints one extra stderr byte; a changed exit code |
| `ms_start_stale_link_removed` | RED (plan row) | mr-sitting start.rs | S32 | `precious` gone (the wipe followed the link) | the link followed; ST-START-01 printed for a link; no acknowledgement read |
| `ms_start_stale_link_eof` | RED (plan row) | mr-sitting start.rs | S32 | ST-START-01 and the start screen printed, `precious` gone | the end of input at ST-LINK-01's ST-UI-01 read as Enter |
| `ms_start_stale_file_removed` | RED (plan row) | mr-sitting start.rs | S32 | no ST-LINK-01; ST-START-01 printed | a file at the path zeroed (its other name's bytes lost) or kept |
| `ms_start_lock_link_removed` | RED (plan row) | mr-sitting start.rs | S32 | the lock file made at the link's target | the lock opened through the link; no ST-LINK-01 |
| `ms_runtime_foreign_folder` | RED (plan row) | mr-sitting wipe.rs | S32 | does not compile (no `foreign_folder`); under the plant `m.uid() != euid` -> `false`: "another user's folder" | a foreign folder wiped as a stale one |
| `ms_sit_hand_back_tmp_link_removed` | RED (plan row) | mr-sitting sit_core.rs | S32 | `victim` overwritten with the hand-back; the hand-back a link | the link followed; ST-LINK-01 without its acknowledgement; ST-LINK-01 before ST-HB-W1 |
| `ms_sit_hand_back_tmp_file_unlinked` | RED (plan row) | mr-sitting sit_core.rs | S32 | `victim` truncated and overwritten through the hard link | the leftover opened with `truncate`; ST-LINK-01 printed for a file |
| `ms_sit_hand_back_tmp_folder` | RED (plan row) | mr-sitting sit_core.rs | S32 | ST-HB-W2's `<os error>` is `Is a directory (os error 21)` | the folder removed with its contents |
| `ms_sit_closing_tmp_link_removed` | RED (plan row) | mr-sitting closing.rs | S32 | `victim` overwritten with I9 | I9's write not given E-SIT-46's rule; no acknowledgement after ST-CL-06 |
| `ms_ram_put_tmp_link` | RED (plan row) | mr-sitting wipe.rs | S32 | `victim` overwritten with the payload | `Ram::put` writing through a link at `plates.tmp` |
| `ms_ram_wipe_one_link` | RED (plan row) | mr-sitting wipe.rs | S32 | `victim` zeroed | the one-file wipe zeroing through a link at `plates` |
| `ms_wipe_dir_swapped_for_link` | RED (plan row) | mr-sitting wipe.rs | S32 | the target's files zeroed and deleted (the folder swapped for a link after the check) | `wipe` following a link swapped in after its check (s2 I-1) |
| `ms_runtime_dir_foreign_folder_refused` | RED (plan row) | mr-sitting wipe.rs | S32 | does not compile (no `runtime_dir_as`) | `runtime_dir` accepting a folder another user owns; the third ST-RAM-01 reason (s2 I-3) |
| `ms_sit_hand_back_tmp_link_eof` | REG (plan row) | mr-sitting sit_core.rs | S32 | passes at the head; fails with the acknowledgement not read (exit 0 where 1) | ST-LINK-01's acknowledgement at `hb.tmp` never read (s2 I-2) |
| `ms_sit_plates_tmp_link_removed` | REG (plan row) | mr-sitting sit_core.rs | S32 | passes at the head; fails with `session.rs:1640` (I3 `ack_links`) removed | a link at `plates.tmp` written through, or its ST-LINK-01 missing before the plate's screen (s2 I-2) |
| `ms_walk_start08_paths` | RED (plan row) | mr-sitting walk.rs | S33 | ST-START-08's old text (`give --closing-in <file> and --closing-out <file>`) | a refusal that names files the holder cannot have yet |
| `ms_walk_hardening_secret_paths` | RED (plan row) | mr-sitting walk.rs | S33 | ST-HARD-01 on `--help` and on a refused plan; `root`'s line ends `; mr-sitting goes on` with no risk | hardening before the parse; a warning with no next step |
| `ms_walk_brought_letter_and_passphrase` | RED (plan row) | mr-sitting walk.rs | S33 | no ST-BR-12; K's ST-PP-02 after root 1's draws | a brought seed's passphrase at its plan-order turn; a screen that does not say the letter is read |
| `ms_walk_two_brought_order` | REG (plan row) | mr-sitting walk.rs | S33 | passes at the head; fails if every `key ?` is read before the first brought seed's passphrase (E-SIT-50), or if the second ST-BR-12 does not name the first seed's letter | a second brought seed's screen before the first one's passphrase; an earlier brought letter missing from ST-BR-12's `<letters>` |
| `ms_walk_passphrase_and_grown_lines` | RED (plan row) | mr-sitting walk.rs | S33 | ST-M-01's old text; no ST-PP-07; K12's compare clause; no ST-GR-01 | a silent empty passphrase; a silent grown seed; a fingerprint line that asks for a compare |
| `ms_walk_hot_found_text` | RED (plan row) | mr-sitting walk.rs | S33 | `phone wallet seed: child <i> of seed B …` | ST-HOT-04 without BIP-85 and the free letter |
| `ms_walk_root_plate_screen` | RED (plan row) | mr-sitting walk.rs | S33 | no ST-PL-18, ST-PL-19; `engrave plate KEEP; DO NOT LOAD now`; the ms1 string on one line | a plate screen that does not say what the words are; an unquoted title; a wrapped ms1 tail |
| `ms_walk_plate_refusal_reasons` | RED (plan row) | mr-sitting walk.rs | S33 | ST-PL-07's `a character is mistyped` for 23 words and for another seed | a refusal with no reason or place |
| `ms_walk_word_prefixes` | RED (plan row) | mr-sitting walk.rs | S33 | 3-letter words and a mistyped 5th letter refused (ST-PL-07) | prefixes not read; an ambiguous prefix read as a word |
| `ms_walk_closing_and_end_texts` | RED (plan row) | mr-sitting walk.rs | S33 | ST-CL-01, ST-CL-02, ST-END-01, ST-END-02's old texts | jargon (parentage check, closing checklist, gloss); no next steps |
| `ms_walk_stop_texts` | RED (plan row) | mr-sitting walk.rs | S33 | ST-END-03 and ST-END-04's old texts | a stop that says nothing of the plates made |
| `ms_walk_read_word` | RED (plan row) | mr-sitting brought.rs (unit) | S33 | does not compile (no `read_word`, no `Refusal::Ambiguous`) | a reader that corrects inside the first 4 letters; 2 letters read |
| `ms_walk_tui_plate_pass_hidden` | RED (plan row) | mr-sitting tui.rs | S33 | `zq9hidden` on the screen (ST-PL-15 read with `ask_z`) | a plate check's passphrase shown as it is typed |
| `ms_walk_tui_plate_refusal_visible` | REG (plan row) | mr-sitting tui.rs | S33 | none (14a did not reproduce at 69fca21dc); under its plant (a cleared screen before ST-PL-09) the reason is gone | a refusal erased by the TUI's redraw |
<!-- rows:end -->

Where a row's command is not named by §18.2, the plan names it: `ms_logger_detected` runs `mr-sitting root --network signet
--letters B --from coins` inside the §13.3 wrapper (only `lo`: no ST-NET text). With `TMUX=/x`, then with
`STY=1.x` (every other run of the suite has `TMUX` and `STY` removed from its environment), stdin = one empty line (ST-UI-01 after
ST-LOG-01), then the §9.6 root-1 coins, an empty line, and two empty lines (the root passphrase twice); expected, after removing
ST-HARD-01 lines, the first stderr line is ST-LOG-01 with `tmux`, then `screen`, the next is ST-UI-01, exit 0. Once as `script -qec
'<wrapper command>' /dev/null` (`-e`: `script` exits with the child's code) with stdin = one empty line only (on a pty, answers typed
ahead of `mr root`'s passphrase prompts are lost: the full stdin hangs at the second one); expected, `script`'s output (stdout, stderr
and the pty's echo of stdin), with `\r` and ST-HARD-01 lines removed, holds ST-LOG-01 with `script` exactly once,
before the first ST-UI-01 and before `mr root`'s coin prompt, and its last line ends with `mr: coins: give exactly 237 flips (H/T), you
gave 0` (the coin prompt, which has no newline, precedes it on that line), exit 2 (RED at S4: stub). The `hot ?` rows run `plan-hotq.txt` with SEED B's words as the brought seed (§18.1's
vector file), the empty passphrase twice (ST-PP-02, ST-PP-03), `n` at ST-HOT-09, then the child's words (S18); every
`sit` row runs in line mode inside the §13.3 wrapper with `XDG_RUNTIME_DIR` a fresh folder under `/dev/shm` unless it says
otherwise (`ms_net_signet_warns` and the three `ms_net_main_*` rows run outside the wrapper on the host's devices; `ms_tui_*` run inside the wrapper with stdin and stderr on the pty; every other binary row, `ms_net_none_silent` included, runs inside the wrapper).

Rows that the plan adds (a plan row covers a spec sentence no §18.2 row covers; each is defined here and appended to
TRACE like a spec row; the coverage map names the sentence):

- `ms_plan_hot_question_grammar` (§4.2 as transcribed, item 18). `plan-hotq.txt` parses and `write` returns its bytes;
  `hot ? 12` gives ST-FILE-09 at that line with a reason starting `hot ? 12: `; a `hot-floor-by-letter` line added gives
  ST-FILE-04 `unknown line hot-floor-by-letter`; `plan-full.txt` without its `hot-floor` line gives ST-FILE-06 at the `hot`
  block's first line; `hot B` (no length) gives ST-FILE-09 at that line; `plan-hotq.txt` with `hot-floor none` after its `hot-parent` line gives ST-FILE-04 `unknown line hot-floor`; `plan-full.txt` with `hot-parent alice creator` after its `hot-holder` line gives ST-FILE-04 `unknown line hot-parent`.
- `ms_plan_line_order` (§4.1, ST-FILE-10). `plan-c.txt` with its `role` and `person` lines swapped gives ST-FILE-10 at the
  later line, reason `person must come before role in this block`; a repeated `person` stays ST-FILE-05.
- `ms_payload_roundtrip` (§6, §2.2). One block each for `plate root 1`, `plate key C`, `plate hot`: `write(parse(b)) == b`; the
  `ms1` line is the bare string (no grouping spaces); `payload::write` of a value with a lower-case title is refused; a file holding the `plate key C` block twice gives ST-FILE-07 `unknown block plate` at the second block's first line.
- `ms_cli_args_and_version` (§3.1, §3.2). `mr-sitting --version` prints `mr-sitting <version> (<stamp>)`, exit 0: the
  test asserts its stdout equals `mr --version`'s stdout (`common::mr_bin()`, the same tree) with the leading `mr ` replaced by
  `mr-sitting ` (`mr-sitting 0.1.0-alpha.1 (unknown)` in a `git archive` copy, `(<commit8>)` in a clean checkout, `(<commit8>-dirty)`
  in a dirty one); `verify --key A --hot` and `verify --key A --root 1` exit 2 with clap's
  conflict text; `sit` without `--plan` or `--hand-back` exits 2; `sit --plan plan-full.txt --hand-back <new path> --closing-in <file>` exits 2, stderr's first line `error: the following required arguments were not provided:` and a later line naming `--closing-out`; each subcommand's `--help` exits 0.
- `ms_file_refusals_exit_2` (§3.2, §2.2, §15 ST-FILE `<file>`). For each ST-PLAN id's fixture of the codec rows (one
  file per id) `mr-sitting sit --plan <file> --hand-back <new path>` prints `mr-sitting: plan <path> line <n>: <the codec
  row's reason>` and exits 2 with no prompt and no folder made; `verify` with a hand-back that has one bad line prints
  `mr-sitting: hand-back <path> line <n>: …`, exit 2.
- `ms_sit_handback_write_failure` (§8.1 step 7). After the last plate check the test removes the hand-back's folder: ST-HB-W2
  (with the OS error) and the session waits; the test re-creates the folder and presses Enter: ST-HB-W1 once, ST-END-01.
- `ms_hard_wipe_failure_text` (§3.5, ST-HARD-02; unit). `wipe` with a removal that fails: ST-HARD-02 naming the path;
  the returned exit code is the stop's (1 after ST-END-03), unchanged.
- `ms_sit_brought_letter_a` (§8.2, ST-BR-10). A brought seed whose entropy starts with nibble `a` (words computed in the
  test with `Seed::from_entropy`): ST-BR-10, then the session goes on; no refusal.
- `ms_sit_brought_plate_choice` (§11.1, §11.3, ST-PL-12, ST-PL-14). plan-k.txt, brought 24: ST-PL-12 `y`: payload title
  `SEED K`, check as §11.2; second run `n`: ST-PL-14, no payload ever written, a check from the backup passes (ST-PL-04).
- `ms_sit_transcript_root` (§8.1, §8.3, §10, §11.1, §15 line mode; E-SIT-30, E-SIT-31). plan-root.txt, stdin: Enter; `3`;
  the §9.6 root-1 coins; empty line; `r` twice; `x` twice; Enter; `y`; the root-1 words; empty line; `r`; `x`; Enter; Enter;
  `y`; D's words (`bip85::grown` of the root-1 master with `r`, coin 1, letter D); empty line; Enter. Exit 0, and these
  whole stderr lines in this order (other lines may come between): `Root 1 (alice, creator): ` + ST-M-01; Q35's whole
  line; `Root 1 (alice, creator): ` + ST-PP-01 (`alice`); ST-PP-03; K11; K12's line for the root-1 entropy and `r`;
  `Seed B (alice, creator), grown from root 1: ` + ST-PP-05 (`B`, `1`, `alice`); ST-PP-01 (`alice`); ST-PP-03; ST-PP-06
  (seed B); `Root 1 (alice, creator)`; ST-PL-01 (`KEEP; DO NOT LOAD`); ST-PL-02 (same); `Root 1 (alice, creator): ` +
  ST-PL-03 (same, 24); `Root 1 (alice, creator): its passphrase, as alice types it to sign (empty for none; not shown):`;
  `Seed B (alice, creator), grown from root 1: its own passphrase, if it was given one (empty for none; not shown):`;
  ST-PL-04 (`KEEP; DO NOT LOAD`); `Seed B (alice, creator), grown from root 1`; ST-PL-13 (`1`, `alice`); ST-UI-01;
  `Seed D (carol, heir), grown from root 1`; ST-PL-01 (`SEED D`); ST-PL-02 (same); `Seed D (carol, heir), grown from
  root 1: ` + ST-PL-03 (same, 24); ST-PL-04 (`SEED D`). No line starts `Seed D (carol, heir), grown from root 1: ` +
  ST-PP-05 or ST-PP-01, and no line starts with an ST-NAME twice (`Root 1 (alice, creator): Root 1`, `…root 1: Seed B`).
- `ms_sit_transcript_drawn`, `ms_sit_transcript_brought`, `ms_sit_transcript_hot` (§15 order, §3.7 line
  mode). The plan-c, plan-kb (brought K, `y`), plan-full runs: stderr holds,
  as an ordered subsequence, the §15 texts of each screen with the test's fills — drawn: ST-NAME-02, ST-M-01, ST-D-11, ST-PP-01, ST-PP-03, ST-PL-01,
  ST-PL-02, ST-PL-03, ST-PL-04, ST-HB-W1, ST-END-01, ST-END-02; brought: ST-BR-01, ST-BR-06, ST-NAME-03, ST-PP-02, ST-PL-12;
  hot: ST-NAME-05, ST-HOT-04, ST-HOT-05. Each screen's first line starts with its ST-NAME and `: ` (§15's last rule).
- `ms_sit_start_screen_names` (§15 ST-START-06, ST-NAME-01…03, ST-UI-01). plan-full.txt (plus brought K): stderr's start
  screen is `plan 3f9a0c1e on signet: this sitting makes or reads, in this order:` then one ST-NAME line per root, key and
  phone wallet seed in §8.1 order (brought first, as ST-NAME-03), then ST-UI-01.
- `ms_sit_bad_yn_answer` (§3.7). `x` at ST-PL-02: ST-UI-02 and the question again; then `y` is taken.
- `ms_sit_hot_brought_other_answer` (§8.5 `hot ?` path "any other answer: ST-HOT-09 again"). `maybe` at ST-HOT-09: ST-UI-02, then ST-HOT-09
  printed again (§3.7), then `n` goes on.
- `ms_sit_hot_brought_12_words` (§8.5 "at the typed length"). The 12-word child of SEED B at index 0 (computed in the test with
  `Seed::bip85_child`, word 1 `educate`, letter E per the vector file): ST-HOT-04 `child 0 of seed B at 12 words, letter E`; I2
  `hot B 12 0 educate`.
- `ms_sit_hot_brought_refusals` (§8.5, §8.2's rules). At ST-HOT-06: word 5 `zzzz`; 23 words; a checksum-bad 24; an ms1
  string: ST-BR-02 `word 5`; ST-BR-03 `this has 23`; ST-BR-04; ST-BR-02 for the ms1 string; each followed by ST-HOT-06 again; `zzzz`
  never on stderr.
- `ms_sit_hot_brought_parent_passphrase` (§8.5 "with its passphrase from RAM", §5 `hot-parent-passphrase`). SEED B brought
  with passphrase `own-pass-B`, child 24/5 of that seed (words computed in the test): ST-HOT-04; I2 `hot B 24 5 <word 1>`,
  `hot-parent-passphrase yes`, `hot-key` fingerprint = that child's; with the bare seed's child 24/5 typed instead: ST-HOT-07.
  (The vector file's `B-with-passphrase` line does not record the passphrase; this row does not use it.)
- `ms_sit_closing_bad_command` (§7.1, ST-CI-05). I8 whose `arg` lines hold `--bogus`: ST-CI-05 with clap's first line
  (`error: unexpected argument '--bogus' found`), then ST-CL-01 again.
- `ms_sit_closing_ready_fail` (§8.7, ST-CL-04, §7.2). The ms_sit_closing_ready_pass setup with I8's `--hot-parent-fp`
  naming key D's fingerprint (I8 carries no words: `sit` fills `SEEDS_YOU_HOLD`): the parentage form's lines, I9 `result fail`, ST-CL-06, ST-CL-04, then ST-END-01, ST-END-02, exit 0.
- `ms_sit_stop_after_handback` (§15 ST-END-04). End of input at ST-CL-01 after I2 is written: ST-END-04 naming the kept
  hand-back, the plates folder gone, exit 1.
- `ms_tui_screen_layout` (§3.7). On a pty: each screen's line 1 is its ST-NAME, its last line ST-UI-03; a typed passphrase
  shows no character, not `*`; ST-UI-03 absent in line mode.
- `ms_tui_dice_hand_bits_toggle` (§9.2, ST-PL-17). On the words screen of a dice-hand seed key `b` toggles ST-PL-17's lines
  (each word's 11 bits and its rolls); line mode never prints them.
- The four S25 REG rows (architect r7; written after S25 GREEN, each shown failing once under its plant, the output in the
  build report; "after the restore" = the bytes after the last `ESC[?1049l`, since `Term` does not model the alternate screen):
  - `ms_tui_verify_after_restore` (§3.7 E-SIT-38, §12.3). A plan-c session in line mode, then `verify` on a pty three times: the
    C words and an empty passphrase give ST-V-02 and ST-V-03 after the restore, no ST-UI-03 anywhere, termios after = before,
    exit 0; passphrase `x` gives ST-V-04's key form after the restore, exit 1; Ctrl-C at ST-V-01 gives ST-V-09 after the
    restore, exit 1.
  - `ms_tui_root_dice_hand_bits` (§9.2 E-SIT-41, ST-PL-17). plan-root.txt on a pty, method 1, the first 119 §9.6 dice-hand
    rolls (ST-D-04 at 237), every passphrase empty: the root's words screen shows the 24 lines built in the test from `0000`,
    `mask_of_letters(B, D)`'s 15 bits, the first 237 roll bits and the checksum (`word 1: … from letter A and the mask`,
    `word 2: … from the mask and rolls 1-2`, `word 24: … and the checksum`).
  - `ms_tui_session_end` (§3.7 E-SIT-33/36, ST-PL-04, ST-END-01/02). The C answers as keys on a pty: after the plate check
    the screen shows ST-PL-04 and ST-UI-01 and, settled, no ST-HB-W1; Enter gives one unnamed screen whose line 1 is ST-HB-W1
    and which shows ST-END-01; Enter gives ST-END-02 after the restore, termios after = before, exit 0.
  - `ms_tui_signal_restores` (§3.7 "every exit path", §3.5). SIGTERM to `sit` on a pty at the method screen: the leaving
    sequence after `ESC[?1049h`, ST-END-03 after the restore, termios after = before, exit 1.
- The S32 rows (whole-diff review s1 I-1, I-2, M-5; E-SIT-45, E-SIT-46; the ST-LINK-01 and ST-UI-01 texts are §15's, built in
  the test from the paths it made):
  - `ms_start_stale_link_removed` (§3.5, E-SIT-45). `refugium-sitting` in `XDG_RUNTIME_DIR` a link to another folder holding
    `precious`; `sit` plan-c.txt with an empty line and then the C answers: `precious` keeps its bytes; stderr's first two lines
    are ST-LINK-01 (`a link to <that folder>`) and ST-UI-01; no ST-START-01; the link is gone; exit 0.
  - `ms_start_stale_link_eof` (§3.5, §3.7, E-SIT-45). As above with stdin empty: stderr is exactly ST-LINK-01, ST-UI-01,
    ST-END-03; `precious` keeps its bytes; the link is gone; exit 1.
  - `ms_start_stale_file_removed` (§3.5, E-SIT-45). `refugium-sitting` a hard link to a file `precious` elsewhere; as the first
    row: `precious` keeps its bytes; stderr's first two lines ST-LINK-01 (`a file`) and ST-UI-01; no ST-START-01; exit 0.
  - `ms_start_lock_link_removed` (§3.5, E-SIT-45). `refugium-sitting.lock` a link to a path that does not exist; as the first
    row: nothing is made at the target; stderr's first two lines ST-LINK-01 (`a link to <target>`) and ST-UI-01; exit 0.
  - `ms_runtime_foreign_folder` (§3.5, E-SIT-45; unit). A `refugium-sitting` folder in a /dev/shm folder:
    `wipe::foreign_folder(dir, euid + 1)` is `true`, `wipe::foreign_folder(dir, euid)` is `false`.
  - `ms_sit_hand_back_tmp_link_removed` (§3.5, §5, E-SIT-46). `<hand-back>.tmp` a link to a file `victim` in another folder;
    plan-c.txt, the C answers and one more empty line: `victim` keeps its bytes; the hand-back is a regular file that parses;
    ST-HB-W1, ST-LINK-01 (`a link to <victim>`), ST-UI-01 and ST-END-01 are consecutive lines; exit 0.
  - `ms_sit_hand_back_tmp_file_unlinked` (§3.5, E-SIT-46). `<hand-back>.tmp` a hard link to a file `victim`; plan-c.txt and the
    C answers: `victim` keeps its bytes; no ST-LINK-01; the hand-back parses; exit 0.
  - `ms_sit_hand_back_tmp_folder` (§3.5, ST-HB-W2, E-SIT-46). `<hand-back>.tmp` a folder holding a file; plan-c.txt and the C
    answers: the first ST-HB-W2 reads `the hand-back could not be written to <hand-back> (<hand-back>.tmp is a folder): fix the
    drive and press Enter to try again`; the folder's file is kept; exit 1 (the end of input at the retry is ST-END-03).
  - `ms_sit_closing_tmp_link_removed` (§3.5, §7.2, E-SIT-46). The ms_sit_closing_ready_pass setup with `<closing-out>.tmp` a
    link to a file `victim`; `ready`, then two empty lines: `victim` keeps its bytes; I9 is a regular file; ST-CL-06, ST-LINK-01,
    ST-UI-01 and ST-CL-03 are consecutive lines; exit 0.
  - `ms_ram_put_tmp_link` (§3.5, E-SIT-46; unit). `Ram::create` in a /dev/shm folder, `plates.tmp` a link to a file `victim`
    beside it, `Ram::put("plates", …)`: `victim` keeps its bytes; the result's `Some` is ST-LINK-01 naming `plates.tmp`.
  - `ms_ram_wipe_one_link` (§3.5, E-SIT-21, E-SIT-46; unit). `Ram::create`, `plates` a link to a file `victim`,
    `Ram::wipe_one("plates", …)`: `victim` is not zeroed; the link is gone; no ST-HARD-02; the result is ST-LINK-01 naming
    `plates`.
- The S33 rows (Brian's walk 2026-11-18; E-SIT-47 … E-SIT-59; every text is §15's, exact; `<rt>` the run's runtime folder):
  - `ms_walk_start08_paths` (§3.3 step 3, ST-START-08, E-SIT-47). `sit plan-full.txt` with no closing flags: stderr is ST-START-08
    alone; exit 2.
  - `ms_walk_hardening_secret_paths` (§3.3 steps 1 and 4, ST-HARD-01, E-SIT-47, E-SIT-48). Under `prlimit --memlock=8388608`:
    `--help` exit 0 and no `warning: could not` on stderr; `sit` with a missing plan exit 2 and none; `root --network signet --letters
    B,D --from coins` with the §9.6 root coins exit 0 and exactly one `warning: could not lock its memory in RAM (` line, ending
    `): this computer can write the seeds in mr-sitting's memory to its disk (swap). For real funds, stop now (Ctrl-C) and run
    mr-sitting from the mr-sitting-stick on an offline computer; mr-sitting goes on`.
  - `ms_walk_brought_letter_and_passphrase` (§8.1 step 2, §8.2, ST-BR-12, ST-PP-02, ST-PP-07, E-SIT-49, E-SIT-50). plan-full.txt,
    the hot child found at once, `later` (`sit_hot::full_stdin`, K's passphrase lines right after its words): ST-BR-12 form (a)
    with `B, C or D`, ST-BR-01, ST-BR-06 (`K`), ST-PP-02 for dave, `no passphrase: seed K has none`, then root 1's ST-M-01, in that
    order; exit 0.
  - `ms_walk_two_brought_order` (§8.1 step 2, §8.2, ST-BR-12, ST-PP-02, ST-PP-07, E-SIT-49, E-SIT-50; REG). plan-kk.txt (plan-id
    0000005a, two `key ?` blocks, dave and erin), K's words then B's, empty passphrases: ST-BR-12 form (b), ST-BR-01, ST-BR-06 (`K`),
    ST-PP-02 for dave, `no passphrase: seed K has none`, then the second ST-BR-12 form (a) with `K` alone (the ` or `-join of one
    letter), in that order. Plants: every `key ?` read before the first `make_brought`; the `taken.extend` of earlier brought letters
    removed (`session.rs`, `read_brought`).
  - `ms_walk_passphrase_and_grown_lines` (§8.3, §8.4, §10, ST-M-01, ST-PP-07, ST-PP-09, ST-GR-01, E-SIT-52, E-SIT-53, E-SIT-57).
    The same run: ST-M-01; ST-PP-07 for root 1, seeds B, C and K; ST-PP-09 for root 1 with an 8-hex fingerprint and no K12 compare
    clause; ST-GR-01 for seed D on its ST-NAME-04 screen; exit 0.
  - `ms_walk_hot_found_text` (§8.5, ST-HOT-04 (a), E-SIT-56). The same run: ST-HOT-04 form (a) with the child's index and letter
    (`search_above` in the test), `alice`.
  - `ms_walk_root_plate_screen` (§11.2 steps 1-4, ST-PL-01 … ST-PL-04, ST-PL-18, ST-PL-19, E-SIT-54, E-SIT-59). The same run:
    root 1's ST-PL-18 (`B and D`), ST-PL-19, ST-PL-01 with `<rt>/refugium-sitting/plates`, ST-PL-02, ST-PL-03 (`Then mr-sitting asks
    the passphrase of root 1, then of seed B`), ST-PL-04, in that order; the ms1 string on two lines, 10 groups then the rest.
  - `ms_walk_plate_refusal_reasons` (§11.2 steps 3-5, ST-PL-07, ST-PL-20, E-SIT-55). plan-c.txt; at the check 23 of C's words,
    `a`, the §9.6 K words and an empty passphrase, `a`, C's words: ST-PL-20 `it has 23 words; this plate has 24`, ST-PL-07 naming
    word 1, ST-PL-04, in that order; the 23 words never on stderr; exit 0.
  - `ms_walk_word_prefixes` (§8.2's reader, ST-PL-20, E-SIT-51). plan-c.txt; at the check C's words with `cas` for word 1, `a`,
    then C's words typed as their first 4 letters, words 6, 9, 15, 16, 19, 21 as 3 letters and word 3 as `negaxyz`: ST-PL-20
    `word 1 is the start of more than one BIP-39 English word: give at least its first 4 letters`, then ST-PL-04; exit 0.
  - `ms_walk_closing_and_end_texts` (§8.7, ST-CL-01, ST-CL-02, ST-END-01, ST-END-02, E-SIT-58). The plan-full run: ST-CL-01 with
    `<from>` (b), ST-CL-02 with `<source>` (b), ST-END-01 in its line-mode form (no `clears this screen`), and ST-END-02 the last
    stderr line; exit 0.
  - `ms_walk_stop_texts` (ST-END-03, ST-END-04, E-SIT-58). `sit plan-c.txt` with empty stdin: the last line ST-END-03, exit 1;
    the plan-full lines and `later` with no last Enter: the last line ST-END-04 with its phone wallet clause, exit 1.
  - `ms_walk_read_word` (§8.2's reader, E-SIT-51; unit). `read_word`: `abandon`, `aban`, `abandpn` -> abandon; `abnadon`, `ab`,
    `acts` -> none; `act` -> act; `loy` -> loyal; `cas` ambiguous; `parse` of C's words with `cas` -> `Ambiguous(1)`, with `lo`
    for word 6 -> `Word(6)`.
  - `ms_walk_tui_plate_pass_hidden` (§11.2 step 3, ST-PL-15, walk 15a). plan-c.txt on the pty to ST-PL-15, then `zq9hidden`
    typed: the screen does not show it.
  - `ms_walk_tui_plate_refusal_visible` (§11.2 step 5, ST-PL-20, walk 14a; REG). plan-c.txt on the pty, 23 of C's words at the
    check: the screen shows ST-PL-20 with ST-PL-09. Plant: `self.ui.named(&name, "")` just before step 5's ST-PL-09 loop.
- `ms_parity_preflight` (§13.3 "first step runs `unshare -rnm true`"). The parity binary's first test runs it and fails the
  suite with a visible message if the exit code is not 0; no row skips.
- `ms_verify_root_mismatch` (§12.3 root, ST-V-04 root form). plan-root.txt and the I2 of `ms_sit_root_grown` (root passphrase empty); `verify --root 1` with root 1's words and root passphrase `r`: ST-V-04 in the root form, no ST-V-03, exit 1; RED at S22 (exits 101). Mutant: identity by mask, no child compare.
- `ms_verify_key_mismatch` (§12.3 key, ST-V-04 key form for a drawn key). plan-c.txt, the I2 of `ms_sit_drawn_coins`, the §9.6 words and passphrase `x`: ST-V-04 key form naming `key C (bob, cosigner)`, no ST-V-03, exit 1. Mutant: fingerprint not compared.
- `ms_verify_hot_mismatch` (§12.3 hot). plan-full's I2 and a 12-word seed made in the test from 16 bytes whose top 4 bits are the hot child's letter and which is not the hot child: ST-V-04 in the phone wallet seed's form, no ST-V-03, exit 1. Mutant: hot identity by letter, no compare.
- `ms_made_by_stamp` (§5 `made-by`, §3.1, K23; unit in `src/version.rs`). `made_by_commit(stamp)` returns `ee692025` for `ee692025`;
  `00000000` for `ee692025-dirty`, `unknown`, `EE692025`, `ee69202` and the empty string. RED at S4 (`unimplemented!()`), GREEN at S5.
  Mutant: the stamp passed through as is.
- `ms_sit_start_screen_hotq` (§15 ST-START-06, E-SIT-6). `sit --plan plan-hotq.txt --hand-back <new> --closing-in <new>
  --closing-out <new>` in the wrapper, stdin empty: stderr is exactly `plan 0000003a on signet: this sitting makes or reads, in
  this order:`, `Brought seed (dave, cosigner)`, `Phone wallet seed (dave), from brought seed (dave, cosigner)`, ST-UI-01, ST-END-03; exit 1.
- `ms_start_closing_flags_first` (§3.3 item 4, E-SIT-16). `plan-c.txt` with `--closing-in <new>` and `--closing-out <an existing
  file>`: stderr exactly ST-START-09, exit 2; `plan-full.txt` without closing flags and with an existing `--hand-back`: exactly
  ST-START-08, exit 2.
- `ms_start_unreadable_inputs` (§3.3 item 4, §3.5 Lock, ST-FILE-11, ST-START-11, E-SIT-15). In the wrapper: `sit --plan <a folder>`:
  exactly `mr-sitting: plan <path>: cannot read the file: Is a directory (os error 21)`, exit 2; `verify --plan plan-c.txt
  --hand-back <a folder>`: exactly `mr-sitting: hand-back <path>: cannot read the file: Is a directory (os error 21)`, exit 2; with
  `refugium-sitting.lock` a folder in `XDG_RUNTIME_DIR`, `sit` on plan-c.txt: exactly `mr-sitting: the session lock <path> cannot be
  taken: Is a directory (os error 21)`, exit 2 (a folder, not a file mode: the wrapper's user namespace overrides modes).
- `ms_net_eof_at_warning_stops` (§3.7 end of input, E-SIT-12). `sit` on plan-c.txt outside the wrapper on the host's devices, stdin
  empty: stderr exactly ST-NET-01 with the host's sorted names, ST-UI-01, ST-END-03; exit 1 (no start screen).
- `ms_sit_check_screen_named` (§15 line mode, E-SIT-17). The C answers: a stderr line is exactly `Seed C (bob, cosigner): ` then
  ST-PL-03 for plate `SEED C`; exit 0.
- `ms_sit_plates_write_failure` (§11.2 step 1, E-SIT-21). `XDG_RUNTIME_DIR` a tmpfs mounted in the wrapper with `nr_inodes=3`
  (the folder, the lock and `refugium-sitting/` take them; `plates.tmp` fails, ENOSPC), the hand-back in another folder, the C
  answers: stderr holds ST-HARD-01 `warning: could not write the plates file (<os error>); mr-sitting goes on` and ST-PL-01b for
  plate `SEED C`, never ST-PL-01; exit 0.
- `ms_sit_stop_at_end_prompt` (§15 ST-END-04, E-SIT-20). The C answers without the last Enter (end of input at ST-END-01):
  the last stderr line is exactly `mr-sitting: session stopped: the hand-back <path> is kept; the plates file is wiped`; the
  hand-back exists; exit 1.

Parity matrix (§13.3; its input choice settles FOLLOWUPS `w1-spec-r1s-m15`): `ms_parity_root_<source>_<mask>_<network>` with
source `coins|dice|pills` (the §9.6 root-1 coins; the §9.6 126 dice-hand rolls as `--from dice`; the 22 §9.6 pill
words as `--from pills`), mask `b|bdk|ball|none` (`--letters B`; `B,D,K`; `B,C,…,P`; `none`), network `signet|regtest|main`: 36
tests. `ms_parity_child_<case>` with case `nocard|card|check|chain`: 4 tests. `ms_parity_refusals_<trace row>` one per line of
`parity_refusals.list`. Every case runs both binaries in the wrapper with identical stdin and compares exit codes and bytes of stdout and
stderr (clap's exit-2 errors by exit code only), after removing ST-HARD-01 lines from `mr-sitting`'s stderr.

## 4. Plan legs (cases the spec decides on a sentence a TRACE row covers, that the row's Rule cell does not pin)

Each leg is appended to its row's Expected cell by the RED commit that writes the test; its state is stated at the RED.

1. `ms_sit_drawn_coins` leg 1 (§11.2 steps 1-4, ST-PL-03, ST-PL-04): the run's stderr holds ST-PL-03 and, after the check,
   ST-PL-04 `plate SEED C checked: it matches`. RED at S8 (no session). Mutant: ST-PL-04 before the compare.
2. `ms_sit_coins_count` leg 1 (§15 ST-D-11): the prompt before the 251-flip answer is ST-D-11. RED. Mutant: the hashed-dice prompt.
3. `ms_sit_drawn_dice_hashed` leg 1 (§9.3, ST-D-09, ST-D-10): the prompt is ST-D-09; with 97 digits: ST-D-10 `you gave 97`
   and the prompt again. RED at S12. Mutant: a threshold of 99 (`>=`/`>` off by one).
4. `ms_sit_drawn_pills_equals_coins` leg 1 (§9.4): stderr holds ST-D-13a, then TOSS_RULE, ST-D-13b, ST-D-13c in that order. RED.
   Mutant: ST-D-13c before the words.
5. `ms_sit_passphrase_prompts` leg 1 (§10, ST-PP-03, ST-PP-06): ST-PP-03 follows ST-PP-01 each time (twice after the
   mismatch); with `x` typed twice: ST-PP-06 (K18's text for seed C) after it. RED at S8. Mutant: ST-PP-06 for an empty passphrase.
6. `ms_sit_skip_ack` leg 1 (§11.2 step 5, ST-PL-10): ST-PL-10 follows ST-PL-09's `s`, naming plate `SEED C`. RED. Mutant: the
   sentence for the wrong plate.
7. `ms_sit_root_grown` leg 1 (§10, K11): with a non-empty root passphrase `r`, T22's root form (K11) follows it, once;
   with an empty one, none. RED at S16. Mutant: K11 for an empty passphrase.
8. `ms_sit_plate_wrong_passphrase` leg 1 (§11.2 step 3, ST-PL-15, ST-PL-16): the root check asks ST-PL-15 for the root, then
   ST-PL-16 for key B only (D is asked none, B51). RED. Mutant: ST-PL-16 for D.
9. `ms_net_signet_warns` leg 1 (§3.4 "When"): ST-NET-01 is printed once for the session although the network test runs
   before each secret screen (the names do not change). RED at S10. Mutant: ST-NET-01 at every re-test.
10. `ms_sit_hot_brought_letter_taken` leg 1 (§8.5 "taken" on the `hot ?` path): with `plan-hotq.txt`'s `hot-taken none` replaced by
   `hot-taken D` (a copy the test writes), `C5WORDS` (child 24/5, letter D) at ST-HOT-06 gives ST-HOT-08. RED at S18. Mutant: ST-HOT-08 only for the parent's letter.
11. `ms_sit_root_grown` leg 2 (§8.4 'root master with the root's passphrase'): plan-root.txt with root passphrase `r` (twice) and the rest as the row: I2 `child B <i> <fp>` and `child D <i> <fp>` equal `bip85::grown` of the master of (§9.6 root-1 entropy, passphrase `r`) on coin 1 at B and D (computed in the test), and key D's `fingerprint` and `record` equal that child's; at least one differs from the empty-passphrase run's. RED at S16. Mutant: grown from the root master with an empty passphrase.
12. `ms_sit_drawn_coins` leg 2 (§10, §5 `fingerprint` 'with its own passphrase'): the C answers with passphrase `x` twice (and `x` at ST-PL-15): ST-PP-06, I2 `fingerprint` and `record @1` = those of `Seed::from_entropy(English, §9.6 entropy, "x")` (computed in the test), not the empty-passphrase ones. RED at S8. Mutant: the fingerprint taken without the typed passphrase.
13. `ms_sit_brought_24` leg 1 (§10, §5 `fingerprint` 'with its own passphrase'): the §9.6 brought 24 with passphrase `y` twice (and `y` at ST-PL-15): ST-PP-06, I2 `fingerprint` and `record @1` = those of `Seed::from_entropy(English, that seed's entropy, "y")` (computed in the test), not the empty-passphrase ones. RED at S14. Mutant: the fingerprint taken without the typed passphrase.
14. `ms_verify_root_match` leg 1 (§12.3 root, §8.4): the I2 is leg 11's (root passphrase `r`), and `r` is typed at ST-PL-15: ST-V-02, and ST-V-03's code over that I2's `<fpB>,<fpD>`. RED at S22. Mutant: the children regrown from the root master with an empty passphrase.
15. `ms_sit_plate_mistyped` leg 1 (§11.2 step 3, a typed plate that does not read): plan-c, at plate `SEED C` the §9.6 words with word 24 replaced by the first other list word with the same top 3 bits (computed in the test: `scale` for `swear`; the checksum then fails), then an empty line: ST-PL-07 naming `SEED C`, then ST-PL-09; no ST-BR text and no ST-PL-15 between ST-PL-03 and ST-PL-07; never ST-PL-04; then `a` and the good words: ST-PL-04. RED at S8. Mutant: words decoded to entropy without the checksum.
16. `ms_verify_key_match` leg 1 (§12.1): before the good words, the §9.6 words with word 24 swapped as in leg 15, then the §9.6 words with `zzzz` at word 5: ST-BR-04, ST-V-01 again, ST-BR-02 `word 5`, ST-V-01 again, then the match; `zzzz` never on stderr. RED at S22. Mutant: the checksum-free decoder.
17. `ms_sit_handback_atomic` leg 1 (§5 `made-by`): I2's `made-by` is `mr-sitting <version> (<c>)` with `<c>` = the stamp `mr-sitting --version` prints when it is 8 lowercase hex, else `00000000`; the shipped `mr_codec::sitting::handback` reader parses the I2. RED at S8. Mutant: the stamp written as is.
18. `ms_plan_example_parses` leg 1 (§4.3 item 4, the plan value): `key_a_line` is `None` for `plan-full.txt`; for `plan-c.txt` with
   `key C` replaced by `key A` it is `Some(<n>)`, `<n>` the 1-based number of the `key A` line (the test finds it in the bytes), and
   `write` of that value returns those bytes. RED at S1 (`plan::parse` panics). Mutant: `key_a_line` left `None`; the block's last line.
19. `ms_plan_coin_mismatch` leg 1 (§4.3 Order and Lines, E-SIT-1, E-SIT-2; every leg 19-27 asserts `FileError.line` and the
   whole reason): the row's file gives line 9, `path m/270028h/0h/1h has coin 0h, but network signet uses 1h`; `plan-full.txt`
   with its first hot-path `m/86h/0h/0h` gives ST-PLAN-23 at line 40 (`(each /1h/0h)`); `plan-root.txt` with `letters B,D,F` and
   key D's seat `@2 m/270028h/0h/2h` gives ST-PLAN-10 at line 20, not ST-PLAN-11. RED at S1. Mutant: in the row's cell.
20. `ms_plan_mask_rules` leg 1: `letters B,D,F`: ST-PLAN-11 line 6 (`root 1 lists letter F, but no key grows from root 1 at F`);
   `letters B`: ST-PLAN-12 line 19 (`key D grows from root 1, whose letters do not list D`); `plan-none2.txt` with key D's
   `grown root 1`: ST-PLAN-13 line 10 (`root 2 (letters none) grows no key`); `plan-root.txt` with key D's `grown root 2`:
   ST-PLAN-14 line 19 (`key D grows from root 2, which this plan does not have`); `plan-root.txt` with `letters B,F`: ST-PLAN-12
   line 19, not ST-PLAN-11 line 6. RED at S1. Mutant: in the row's cell.
21. `ms_plan_unique_letters_seats_roles` leg 1, each `plan-c.txt` plus one block (`person`, `role`, `make draws`, a seat): `key C`,
   carol, heir, `@2 m/270028h/1h/2h`: ST-PLAN-15 line 11 (`letter C is given to two keys`); `key D`, carol, heir,
   `@1 m/270028h/1h/2h`: ST-PLAN-16 line 15 (`seat @1 is given twice`); `key D`, bob, cosigner, `@2 m/270028h/1h/2h`: ST-PLAN-19
   line 11 (`bob has two keys for role cosigner: one key per person and role`); `key C`, carol, heir, `@1 m/270028h/1h/2h`:
   ST-PLAN-15 line 11, not ST-PLAN-16. RED at S1. Mutant: ST-PLAN-16 before ST-PLAN-15; the first block's line.
22. `ms_plan_existing_question_mark` leg 1: `plan-k.txt` with `make draws`, and with `key K`: ST-PLAN-17 line 8 each (`make existing needs key ?, and key ? needs make existing`). RED at S1.
   Mutant: the `key` line (5).
23. `ms_plan_grown_seed_reserved` leg 1: `plan-c.txt` with `make grown seed B`: ST-PLAN-18 line 8 (`make grown seed is not built yet (W-14 stage 5a)`). RED at S1. Mutant: ST-FILE-09.
24. `ms_plan_hot_holder_own_seed` and `ms_plan_hot_parent_missing` leg 1: `hot-holder carol`: ST-PLAN-20 line 36 (`the phone
   wallet's parent is alice's seed, not carol's: a phone wallet grows only from its holder's own seed`); `hot E 12`: ST-PLAN-21 line 35 (`the phone wallet's parent, seed E, is not a key of this plan`); `plan-hotq.txt` with `hot-parent erin cosigner`: ST-PLAN-22 line 13 (`hot-parent erin cosigner names no brought key of this plan`). RED at S1. Mutant: the `hot` line for ST-PLAN-20.
25. `ms_plan_hot_paths` leg 1: 84 before 86: ST-PLAN-23 line 40 (`the hot-path lines are m/86h, m/84h, m/49h, m/44h (each /1h/0h), in that order, then the
   hot seat's path if hot-seat is given`); `plan-full.txt` with `hot-seat @5 m/270028h/1h/5h` before
   `hot-floor` and a fifth `hot-path m/270028h/1h/6h`: ST-PLAN-24 line 45 (`the last hot-path must be hot-seat's path
   m/270028h/1h/5h`); that file with four hot-paths: ST-PLAN-24 line 35; with the fifth `m/270028h/1h/5h`: parses;
   `plan-full.txt` with three hot-paths: ST-PLAN-23 line 35; with a fifth `m/44h/1h/0h`: ST-PLAN-23 line 44. RED at S1.
   Mutant: a short list accepted; a fifth line accepted without `hot-seat`.
26. `ms_plan_root_numbering` and `ms_plan_grown_letter_a` leg 1: `plan-none2.txt` with `root 2` made `root 3`: ST-PLAN-26 line
   10 (`root numbers run 1, 2, 3 and so on, in order`; key D's `grown root 2` then names no root: ST-PLAN-26, not ST-PLAN-14); with `key B` made `key A`: ST-PLAN-27 line 18 (`key A cannot grow from a root: a root's children are B to P`).
   RED at S1. Mutant: in the rows' cells.
27. `ms_payload_titles_fit` and `ms_payload_roundtrip` leg 1 (§6, E-SIT-3): `payload::write` of a `plate key C` value on signet
   titled `KEEP; DO NOT LOAD!!` (19) returns `Err` line 5, reason `title KEEP; DO NOT LOAD!!: title is at most 18 characters,
   with no lower-case letter`; titled `Seed C`: `Err` line 5, `title Seed C: title is at most 18 characters, with no lower-case letter`; `payload::parse` of each file `write` would
   have made gives the same `FileError`. RED at S1 (`payload::write` panics). Mutant: a panic for `Err`; `parse` accepting what
   `write` refuses.

## 5. Tests that change (a rule per file)

`CHANGE` lines are machine-checked: the needle is on that line of the file at 6e93ca316.

```text
CHANGE crates/mr-cli/tests/fi6_create_root.rs 114 it is your secret alone
CHANGE crates/mr-cli/tests/fi7_kits.rs 202 it is your secret alone
CHANGE crates/mr-cli/tests/fj1_base/runs.json 82 it is your secret alone
CHANGE crates/mr-cli/tests/fj1_base/runs.json 118 it is your secret alone
CHANGE crates/mr-cli/tests/fj1_base/runs.json 154 it is your secret alone
CHANGE crates/mr-cli/tests/fj2_base/runs.json 5 it is your secret alone
CHANGE crates/mr-cli/tests/fj2_base/runs.json 10 it is your secret alone
CHANGE crates/mr-cli/tests/fj2_base/runs.json 15 it is your secret alone
CHANGE crates/mr-cli/tests/fj2_base/runs.json 20 it is your secret alone
CHANGE crates/mr-cli/tests/fj2_base/runs.json 25 it is your secret alone
CHANGE crates/mr-cli/tests/fj2_base/runs.json 30 it is your secret alone
CHANGE crates/mr-cli/tests/fj2_base/runs.json 35 it is your secret alone
CHANGE crates/mr-cli/tests/fj2_base/runs.json 40 it is your secret alone
CHANGE crates/mr-cli/tests/fj2_base/runs.json 45 it is your secret alone
CHANGE ci/code-docs-exempt.txt 61 plan-w1-phase0-gate
CHANGE crates/mr-cli/build.rs 75 "crates/mr-codec/src",
CHANGE crates/mr-cli/tests/m12_fold_e45.rs 314 ["common.rs", "exit_codes.rs", "main.rs"],
CHANGE crates/mr-cli/tests/m13a_fold_r5.rs 849 assert_eq!(uses(".keep"), ["main.rs:1"]
CHANGE crates/mr-cli/tests/m13a_fold_r5.rs 860 assert_eq!(uses("panic::set_hook("), ["main.rs:1"]);
CHANGE scripts/trace-runs-check.py 249 MAIN_RS = Path("crates") / "mr-cli" / "src" / "main.rs"
CHANGE scripts/test_trace_runs_check.py 1632 (src / "main.rs").write_text(text, encoding="utf-8")
CHANGE .github/workflows/trace.yml 33 - 'crates/mr-cli/src/main.rs'
CHANGE .github/workflows/trace.yml 47 - 'crates/mr-cli/src/main.rs'
```

- Rewritten in the RED commit of S26 (never in the GREEN commit): `fi6_create_root.rs` L114 and `fi7_kits.rs` L202 (`passphrase_line`)
  read ST-C-02's text (RED: K16 printed); `fi_create_root_passphrase_line_every_root_run` (L1799) is the printed S26 test, its
  expected line the new `passphrase_line`. The goldens `fj1_base/runs.json` (L82, L118, L154) and `fj2_base/runs.json` (L5, L10 …
  L45): re-blessed in S28's own commit, only these 12 lines, by the line's one sentence changing to ST-C-02's.
- `fj1_guard.rs`, `fj2_guard.rs` and `w1p0_stop7_texts.rs` (`ms_stop7_first_card_unchanged`) read these goldens and map their
  base lines; they are NOT edited by design: S28's check is the whole `cli_tests` run after the re-bless; a failure there is a STOP
  (a miss of this list), never an edit.
- `ci/code-docs-exempt.txt` (as phase 0's whole-diff s1 I-5): after L61 it gained, in the plan commit (not a build step), the hand-run gate
  pattern's three lines, a comment that CI does not run `scripts/plan-w1-sitting-gate.sh` and `^scripts/plan-w1-sitting-gate\.sh$`; `bash
  ci/code-docs-check.sh` exits 0 with it (the CHANGE line checks the anchor at 6e93ca316).
- `crates/mr-cli/build.rs` (S4): two watched paths added after L75 (the stamp, S4); its stamp rules are unchanged.
- S3's own commit (STOP-B2, architect 2026-11-18): the source scans that name the moved file follow `finish` and
  `install_panic_hook` into `lib.rs`, each guard otherwise unchanged. `m12_fold_e45.rs` L314 becomes `["common.rs", "exit_codes.rs",
  "lib.rs", "main.rs"]` (`finish`'s `exit_codes::USAGE` test; `run_main`'s clap code); `m13a_fold_r5.rs` L849 and L860 become
  `["lib.rs:1"]`. `scripts/trace-runs-check.py` reads `enum Command` from `crates/mr-cli/src/lib.rs` (L249, and its three comment
  lines L60, L269, L1344), its test writes `lib.rs` (L1632, docstring L1626), and `.github/workflows/trace.yml`'s two path lines
  name `lib.rs` (a `.github/` change: the PR description says so). Nothing else in these files changes.
- `crates/mr-codec/tests/all.rs` already lists `sitting.rs`, and gains `sitting_s2.rs` (the s2 review's I-4 reader rows); `crates/mr-cli/tests/all.rs` gains `w1p3_texts` (S26);
  `crates/mr-sitting/tests/all.rs` lists each new file at the step that adds it (its own `every_test_file_is_listed` row, the
  mr-cli pattern; plan row not needed: it is a fixture test of that file).
- Unchanged by construction (the full suites are the check; a failure is a STOP): every `mr-cli` and `mr-codec` test not listed
  above; `api_parity.rs`; the phase-0 files `w1p0_*.rs`; `design/TRACE_mr_v0_1.md` (not edited; `python3
  scripts/trace-quote-check.py` passes: `--built` runs it).
- S33 (the W1 walk fold): the tests below hold a text or a stdin order E-SIT-47 … E-SIT-59 change; each is changed only to
  the new text of §15 (or, for a plan with a brought seed, its passphrase lines moved right after its words, E-SIT-50; in the TUI one
  Enter more after ST-PP-07 and ST-GR-01), and `common::ST_PL_01_C` becomes ST-PL-01's prefix up to its `<path>`. Any other test
  that fails at S33 GREEN is a STOP. Seen failing at the S33 GREEN with the old expectations (53 tests), passing with the new:
  - `closing.rs`: `ms_sit_closing_bad_command`, `ms_sit_closing_bad_files`, `ms_sit_closing_later`, `ms_sit_closing_later_no_plate`, `ms_sit_closing_ready_fail`, `ms_sit_closing_ready_pass`, `ms_sit_stop_after_handback`
  - `net.rs`: `ms_net_eof_at_warning_stops`
  - `sit_brought.rs`: `ms_sit_brought_12_yes`, `ms_sit_brought_24`, `ms_sit_brought_first`, `ms_sit_brought_plate_choice`, `ms_sit_transcript_brought`
  - `sit_core.rs`: `ms_payload_one_block`, `ms_sit_bad_yn_answer`, `ms_sit_check_screen_named`, `ms_sit_drawn_coins`, `ms_sit_engrave_no_resends`, `ms_sit_eof_stops`, `ms_sit_hand_back_tmp_link_removed`, `ms_sit_handback_write_failure`, `ms_sit_plate_mistyped`, `ms_sit_plates_write_failure`, `ms_sit_skip_ack`, `ms_sit_skip_ack_wrong`, `ms_sit_stop_at_end_prompt`, `ms_sit_transcript_drawn`
  - `sit_draws.rs`: `ms_sit_method_default`
  - `sit_hot.rs`: `ms_sit_hot_basic`, `ms_sit_hot_brought_12_words`, `ms_sit_hot_brought_child`, `ms_sit_hot_words_screen`, `ms_sit_plate_order`, `ms_sit_transcript_hot`
  - `sit_roots.rs`: `ms_sit_plate_wrong_passphrase`, `ms_sit_root_fp_screen_only`, `ms_sit_root_grown`, `ms_sit_root_skip_covers`, `ms_sit_transcript_root`, `ms_sit_wrong_plate_checked`, `ms_sit_wrong_plate_not_yet`
  - `start.rs`: `ms_ram_none_warns`, `ms_sit_start_screen_hotq`, `ms_sit_start_screen_names`, `ms_sit_wipe_on_sigterm`, `ms_start_closing_flags`, `ms_start_closing_flags_first`, `ms_start_stale_link_eof`
  - `tui.rs`: `ms_tui_dice_hand_bits_toggle`, `ms_tui_restores_terminal`, `ms_tui_root_dice_hand_bits`, `ms_tui_session_end`, `ms_tui_signal_restores`
- Goldens: none re-blessed but the 12 lines of S28. `--built` fails if the diff holds a `.snap` or any other `runs.json`.
- New files: `crates/mr-codec/src/sitting/{plan,payload,closing}.rs`, `crates/mr-cli/src/lib.rs`, the crate `crates/mr-sitting`
  (its `tests/fixtures/*`), `crates/mr-cli/tests/w1p3_texts.rs`, `design/TRACE_mr_sitting.md` (grown, not new), the toolkit page.

## 6. Test seams

- A hand-back or plan is a file in a temp dir; every `sit` run's `XDG_RUNTIME_DIR` is a fresh folder under `/dev/shm`
  (tmpfs, so the RAM-folder rule is met) except `ms_ram_none_warns` (unset). No row reads the network except `ms_net_*`, which
  read the host's `/sys/class/net` on purpose; nothing else outside the temp dirs is read or written. `TMUX` and `STY` removed from every child's environment (only `ms_logger_detected` sets them), the binary never started under a `script` ancestor (S0 check, run as printed, prints `no script ancestor`, exit 0: `bash -c 'p=$$; while [ "$p" -gt 1 ]; do [ "$(cat /proc/$p/comm)" = script ] && { echo "script ancestor"; exit 1; }; p=$(sed "s/.*) //" /proc/$p/stat | cut -d" " -f2); done; echo "no script ancestor"'`).
- Every binary row's stderr assertion (first line, exact text, ordered subsequence) is made after removing ST-HARD-01 lines (`warning: could not … ; mr-sitting goes on`), §13.3's rule, except `ms_start_hardening_real`, which asserts it once on the raw stderr: on any host whose `ulimit -Hl` is below the worker's 64 MiB stack (this one: 8192) every run prints it first. The TRACE Run cell of each such row says 'stderr less ST-HARD-01 lines'.
- Hardening has one seam: `harden(mlockall: impl Fn() -> io::Result<()>)`-shaped, reached only by the unit row
  `ms_start_hardening_warning`; the binary has no flag for it (§18.2 says so). The wipe and the network test likewise take their
  filesystem root and removal function as parameters in unit rows (`ms_stick_detection` on a fake root,
  `ms_net_unreadable_fail_closed`, `ms_hard_wipe_failure_text`).
- The closing check's `mr create` run for `ms_sit_closing_ready_pass` is made by the test with the `mr` binary of the same
  workspace (`common::mr_bin()` builds `mr` once per test process: `Command::new(env!("CARGO")).args(["build", "--locked", "-p", "mr-cli", "--bin", "mr", "--message-format=json"])` with the test's `CARGO_TARGET_DIR`, takes the `executable` of the `mr` artifact from its JSON, and panics with the build's stderr if it fails; no test finds `mr` by path), from the hand-back's fields, as mr-gui would.
- TUI rows use the pty helper of `common/mod.rs`; no row depends on the host terminal.
- Terminal echo of line mode's passphrase prompts cannot be driven by a piped test: the `ask_secret`-style no-echo call is a
  review check, not a row (as phase 0's section 6).
- Fixture seeds are signet test seeds only (RULES); `w2-hot-vectors.txt` is a byte copy, hash-checked by the gate.

## 7. FOLLOWUPS (`design/FOLLOWUPS.md` w1-bi-01 … w1-bi-27)

Owned by the build, closed by a named GREEN commit on the build branch: the commit's message carries `Closes: <id>` and the commit
changes the line's `(owed-to-build)` to `(resolved <step>)`, e.g. `(resolved S2)`; a line closed in parts carries `Part-of: <id>` in the
earlier commits and is changed by the closing step only. Plan mode passes only while every OWNED line is open (S0); `--built`
accepts either form; the Final `--built --full` requires every OWNED line `(resolved <step>)`:

```text
OWNED w1-bi-01
OWNED w1-bi-03
OWNED w1-bi-04
OWNED w1-bi-05
OWNED w1-bi-06
OWNED w1-bi-07
OWNED w1-bi-08
OWNED w1-bi-09
OWNED w1-bi-10
OWNED w1-bi-11
OWNED w1-bi-12
OWNED w1-bi-14
OWNED w1-bi-15
OWNED w1-bi-22
OWNED w1-bi-23
OWNED w1-bi-24
OWNED w1-bi-25
OWNED w1-bi-26
OWNED w1-bi-27
```

- `w1-bi-01` -> S2. `w1-bi-03` -> S3 (no RED; section 2). `w1-bi-04` -> parts S5, S7, closed S11. `w1-bi-05` -> parts S5, closed S11.
  `w1-bi-06` -> S25. `w1-bi-07` -> parts S9, S17, closed S19. `w1-bi-08` -> S21. `w1-bi-09` -> S23. `w1-bi-10` -> S5.
  `w1-bi-11` -> S29 (`.github/`, STOP-4). `w1-bi-12` -> code S27, goldens S28, manual S31. `w1-bi-14` -> S29 (the file is complete; each
  RED commit appended its rows). `w1-bi-15` -> S30 (page), S31 (pin). `w1-bi-22` -> S17. `w1-bi-23` -> S21 (its rows are spread:
  `ms_plan_grown_letter_a` S1, `ms_start_hardening_real` and `ms_closing_i8_parse` S4, `ms_sit_closing_later_no_plate` S20). `w1-bi-24` -> S23
  (`ms_sit_plate_wrong_passphrase` S16, `ms_verify_grown_mismatch` S22). `w1-bi-25` -> codec S2, sitting S19. `w1-bi-26` -> S17.
- Checked and NOT owned: `w1-bi-02` (withdrawn); `w1-bi-13` (the release archive ships `mr-sitting`: a `.github/` release-workflow change after
  this build merges; STOP-4); `w1-bi-17` (W1-R, after a release archive ships `mr-sitting`); `w1-bi-18` (plate-titles build);
  `w1-bi-01a`, `-16`, `-19`, `-20`,
  `-21` (phase 0, resolved).

```text
NOTOWNED w1-bi-01a
NOTOWNED w1-bi-02
NOTOWNED w1-bi-13
NOTOWNED w1-bi-16
NOTOWNED w1-bi-17
NOTOWNED w1-bi-18
NOTOWNED w1-bi-19
NOTOWNED w1-bi-20
NOTOWNED w1-bi-21
```

Deferred minors (`w1-spec-*`): listed, not planned; the build's whole-diff review reads them. Of them, FOLLOWUPS' own owner cells name
"W1 build" for `r1s-m2`, `m5`, `m7`, `m8`, `m11`, `m16` (decided by the build as STOP-2 recommends) and "W1 build (TRACE file)" for
`r1s-m9`, `m10`, `m15` (`m15` is settled by section 3's parity inputs; `m10` by `ms_sit_hot_other_length`'s computed branch;
`m9`: the build gives the `ms_net_*` rows' stdin the one extra ST-UI-01 line, in the TRACE Run cell).

```text
MINOR w1-spec-m1
MINOR w1-spec-r1a-m1
MINOR w1-spec-r1p-m1
MINOR w1-spec-r1p-m2
MINOR w1-spec-r1p-m3
MINOR w1-spec-r1p-m4
MINOR w1-spec-r1p-m5
MINOR w1-spec-r1p-m6
MINOR w1-spec-r1p-m7
MINOR w1-spec-r1p-m8
MINOR w1-spec-r1p-m9
MINOR w1-spec-r1p-n1
MINOR w1-spec-r1p-n2
MINOR w1-spec-r1p-n3
MINOR w1-spec-r1s-m1
MINOR w1-spec-r1s-m10
MINOR w1-spec-r1s-m11
MINOR w1-spec-r1s-m12
MINOR w1-spec-r1s-m13
MINOR w1-spec-r1s-m14
MINOR w1-spec-r1s-m15
MINOR w1-spec-r1s-m16
MINOR w1-spec-r1s-m2
MINOR w1-spec-r1s-m3
MINOR w1-spec-r1s-m4
MINOR w1-spec-r1s-m5
MINOR w1-spec-r1s-m6
MINOR w1-spec-r1s-m7
MINOR w1-spec-r1s-m8
MINOR w1-spec-r1s-m9
MINOR w1-spec-r1s-n1
MINOR w1-spec-r1s-n2
MINOR w1-spec-r1s-n3
MINOR w1-spec-r2p-m1
MINOR w1-spec-r2p-m2
MINOR w1-spec-r2p-m3
MINOR w1-spec-r2p-m4
MINOR w1-spec-r2p-n1
MINOR w1-spec-r2s-m1
MINOR w1-spec-r2s-m2
MINOR w1-spec-r2s-m3
MINOR w1-spec-r2s-m4
MINOR w1-spec-r2s-m5
MINOR w1-spec-r2s-m6
MINOR w1-spec-r2s-m7
MINOR w1-spec-r2s-n1
MINOR w1-spec-r2s-n2
MINOR w1-spec-r3p-m1
MINOR w1-spec-r3p-m2
MINOR w1-spec-r3p-m3
MINOR w1-spec-r3p-n1
MINOR w1-spec-r3p-n2
MINOR w1-spec-r3s-m1
MINOR w1-spec-r3s-m2
MINOR w1-spec-r3s-m3
MINOR w1-spec-r3s-m4
MINOR w1-spec-r3s-m5
MINOR w1-spec-r3s-m6
MINOR w1-spec-r3s-m7
MINOR w1-spec-r3s-n1
MINOR w1-spec-r3s-n2
```

## 8. Filters and the finished build's counts

Machine-read by the gate: `FILTER <package> <count at the finished build> <count now> <nextest expression>`. A short or zero count is a
miss; `--built` also requires every non-family row of section 3's table to be exactly one test of its package. A package absent from
the workspace counts 0 now. Counts: codec 23; `mr-cli` 1 new (+1 existing, rewritten); `mr-sitting` 114 non-family rows and
test functions plus the parity matrix (36 + 4 `ms_parity_root_*`, `ms_parity_child_*`) plus `ms_parity_refusals_*` (one per line of
`parity_refusals.list`, a `FILTERLIST` line).

```text
FILTER mr-codec 23 0 test(/^sitting::ms_(plan|payload|closing|verify_code|exit_codes|fixtures)_/)
FILTER mr-cli 1 0 test(/^w1p3_texts::/)
FILTER mr-cli 1 1 test(/(^|::)fi_create_root_passphrase_line_every_root_run$/)
FILTER mr-sitting 8 0 test(/^rootchild::ms_/)
FILTER mr-sitting 16 0 test(/^start::ms_/)
FILTER mr-sitting 6 0 test(/^net::ms_/)
FILTER mr-sitting 25 0 test(/^sit_core::ms_/)
FILTER mr-sitting 8 0 test(/^sit_draws::ms_/)
FILTER mr-sitting 9 0 test(/^sit_brought::ms_/)
FILTER mr-sitting 9 0 test(/^sit_roots::ms_/)
FILTER mr-sitting 16 0 test(/^sit_hot::ms_/)
FILTER mr-sitting 14 0 test(/^verify::ms_/)
FILTER mr-sitting 10 0 test(/^tui::ms_/)
FILTER mr-sitting 8 0 test(/^closing::ms_/)
FILTER mr-sitting 1 0 test(/^parity::ms_parity_preflight$/)
FILTER mr-sitting 13 0 test(/^(hardening|net|closing|hot|wipe|version)::tests::ms_/)
FILTER mr-sitting 40 0 test(/^parity::ms_parity_(root|child)_/)
FILTER mr-sitting 11 0 test(/^walk::ms_walk_/)
FILTER mr-sitting 1 0 test(/^brought::tests::ms_walk_read_word$/)
FILTERLIST mr-sitting crates/mr-sitting/tests/parity_refusals.list test(/^parity::ms_parity_refusals_/)
```

The vector file's hash (the gate checks the copy at S18 and, at plan time, the original in the refugium-wallet checkout when present):

```text
VECTORS crates/mr-sitting/tests/fixtures/w2-hot-vectors.txt 1b6ceaabb88cbd8b2486fb5ce4128bece2708dd966ae335feece10def1c75707
```

The full gate (`--built --full`) runs, to files under `GATE_LOG_DIR`: `cargo fmt --check`; `cargo clippy --locked --workspace --all-targets
--all-features -- -D warnings`; `cargo nextest run --locked --workspace --all-targets --all-features --no-fail-fast` (expect 4761 +
the new total listed, 0 failed); `cargo test --locked --workspace --doc --all-features`; rustdoc with `-D warnings` (CI's doc job);
`bash ci/repro/vendor-freshness.sh`; `bash ci/code-docs-check.sh`; `python3 scripts/trace-quote-check.py`; `python3 scripts/trace-runs-check.py`.
CI's other jobs (`test-windows`, `test-macos` build the member's non-Linux stub; `regtest` needs Bitcoin Core) run on the PR; the toolkit's
`manual` job runs on the toolkit PR; the coordinator runs the mutation gate.

## 9. The gate and its coverage map

`design/PLAN_w1_sitting-coverage.tsv`: one row per normative sentence of §2-§13 (phases 1-3's parts), one per printed text of §15
that this plan builds, per §18.1 fixture bullet and §18.2 row, and per phase-1-3 line of §19 and §21 (quote, section, "row" |
"covered by <row or step>" | "not this plan's: <owner>"). `bash scripts/plan-w1-sitting-gate.sh` checks: the spec gate passes; every
quote occurs in the spec; every row, step and FOLLOWUPS id an owner cell names exists; all 112 phase-1-3 spec rows and every plan row
are in the plan's table and the map; the FILTER counts; every CHANGE needle; the OWNED, NOTOWNED and MINOR lists against FOLLOWUPS;
the vector hash; and with `--built` the exact-one-test check per non-family row, `FILTERLIST` counts, the diff allow-list (no `.snap`,
no `runs.json` outside the 12 S28 lines, `.github/` only `workflows/ci.yml` and the CHANGE-listed `workflows/trace.yml`, `Cargo.lock` adding the `mr-sitting` package only,
`vendor/` untouched), the crate files (`sitting/` holds exactly mod, text, handback, plan, payload, closing), `mr_cli`'s lib surface
(`pub fn parse_cli`, `card_out_of_variadics`, `finish`, `install_panic_hook`; `root::preamble`, `root::run_with_input`; the gate
does not check S4's `pub const GIT_COMMIT`: `mr-sitting` does not compile without it),
`trace-quote-check.py`, and with `TOOLKIT_DIR` the toolkit's `lint.sh` against the built `mr`.

The gate does NOT check: that a RED test fails for the stated reason or that a named wrong implementation is caught (the build shows
each RED run; the whole-diff review reads the mutants); that a test's expected output equals the spec's; that the manual's words equal
the spec's (the lint checks flags only); that the coverage map's owner for a sentence is the best one (it checks existence, not
fitness; a sentence mapped to a group of rows is covered only as far as those rows' expected cells pin it); the parity refusal list's
completeness (STOP-2 e); that a step's order is the best one; the toolkit PR's own CI; the mutation gate.

## 10. STOPs and questions (undecided; the spec, rulings and W2 items do not decide; none changes the step order)

All six ruled: `design/agent-reports/architect-w1-plan-stops.md` (Claude Opus 5.5, claude-opus-5-5); the text below is the question record.

- **STOP-1, item 16: ST-PP-05 and the root holder's grown emergency key (Brian 2026-11-17, §W2-25 E-W2-9).** E-W2-9 gives the intent
  ("the root holder's grown emergency key (person `creator-emergency`) is asked its own passphrase too, like the Creator's own grown
  key") but not the sentence of §8.4/§10/ST-PP-05 nor the test row's name; the emergency key's `role` is not named, and ST-PLAN-19 allows
  one key per (person, role). Not transcribed at step 0; FOLLOWUPS `w1-bi-26` records it as blocked. Options: (a) the architect writes
  the condition sentence (person form, role) and the row name; (b) the builder derives them (not allowed: a name and a wording).
  Recommendation (a). Touches S16/S17 (one test row and the condition at §8.4's asking test); no other step.
- **STOP-2, small spec gaps the plan stepped around (recommendations; no row asserts them).** (a) A line a block's form does not take
  (`hot-floor` under `hot ?`, `hot-parent` under `hot B 12`): which ST-FILE; recommend ST-FILE-04 `unknown line <key>`. (b) ST-HOT-09's other
  answer: item 3 says "ST-HOT-09 again", §3.7 says ST-UI-02 and the question again; recommend both (ST-UI-02, then ST-HOT-09).
  (c) `w2-hot-vectors.txt` line `B-with-passphrase fp=22cd8186 child24/5 …` omits the passphrase; ask the rw owner to record it; the
  plan's row computes in the test. (d) A second `plate` block in I3: refusal undecided; recommend ST-FILE-07; no row. (e) `parity_refusals.list`: §13.3
  leaves "refusal rows about `mr root` or `mr child`" to the build; recommend the rows of `fi3_root_child.rs` and `w14s3_cli.rs` whose test
  runs `mr root` or `mr child` and asserts a non-zero exit, each with a one-line reason in the list's comments. (f) §21 has no item 18
  (FOLLOWUPS `w1-spec-r1s-n1`): the transcription's FOLLOWUPS line `w1-bi-25` stands in; a spec fold may add it. (g) Stale prose left in §4.4's
  closing paragraph ("`hot ?` with `hot-parent` and `hot-floor-by-letter`") and in the transcribed §8.5's "Taken" bullet's wording (mine; step 0).
  (h) The deferred minors the build decides, recommended: `r1s-m2` clap `requires` both-or-neither, exit 2; `m5` compare module names with `_` and `-`
  equal and the `.ko*` suffix stripped; `m7` upper-case before `root_from_draws`; `m8` strip whitespace before SHA-256 as the root path does; `m11`
  name the first differing of `plan-id`, `plan-sha256`, `network`, in that order; `m16` ST-END-03, since no hand-back is yet written at a re-test.
- **STOP-3, non-Linux targets (M13: Linux only).** CI's `test-windows` and `test-macos` build the workspace; the member's `libc`
  calls (`mlockall`, `prctl`, `statfs`) do not compile there. Options: (a) cfg-gate the crate and give non-Linux a `main` that prints
  one line and exits (text and exit code undecided); (b) `--exclude mr-sitting` in the two jobs (a `.github/` change). Recommendation
  (a): `mr-sitting: this program runs on Linux only (it is made for the mr-sitting-stick)`, exit 2, no test on non-Linux. Touches S4.
- **STOP-4, `.github/` and the release archive.** S29's parity job is a `.github/workflows/ci.yml` change the spec requires (§21 item 11);
  RULES allows it inside a normally reviewed PR if the description says so, but the build brief must authorise it. `w1-bi-13` (the
  release workflow ships `mr-sitting`) is outside phases 1-3 and not planned. Recommendation: authorise S29 in the build brief; the
  coordinator files the release-workflow change after the merge.
- **STOP-5, base and PR.** Phase 0's STOP-4 ruled (a): the build branch is cut from the design branch (the spec delta and the plan live
  there), one PR, merged never rebased. Recommendation: the same, from `plan/w1-sitting`.
- **STOP-6, plan decisions to confirm.** (a) S3 has no RED row (a pure move; guard = the unchanged suites). (b) Placement: a row whose Run names only
  `sitting::…` calls is a codec row; a row with an exit code or a binary is an `mr-sitting` row; the ST-PLAN texts are codec rows and
  exit 2 is the plan row `ms_file_refusals_exit_2`. (c) The manual page is `46-mr-sitting.md` and the toolkit lint is not extended
  (FOLLOWUP filed by the build). (d) The matrix test names and the parity inputs of section 3.
