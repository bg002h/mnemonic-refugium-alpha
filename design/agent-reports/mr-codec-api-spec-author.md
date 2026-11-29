# mr-codec library API spec: author's report (draft r0)

- Brief: `refugium-coordinator/coordinator/briefs/mr-codec-api-spec-author.md`.
- Branch `spec/mr-codec-api` from `origin/master` `f8f8b786`; worktree
  `/scratch/code/shibboleth/mr-spec-codec-api`. Draft PR:
  https://github.com/bg002h/mnemonic-refugium/pull/102 (no review, no merge).
- Commits before this report: `d1f35fa0` (spec, appendix, data, scripts),
  `a934b34e` (section 8.3 plate provenance).
- Not reviewed. 12 must-decides wait on Brian.

## What the spec covers

`design/SPEC_mr_codec_api.md`:

- **Code paths** (section 1.1): create = `create.rs:run` and its pipeline,
  `create/*.rs`, `keys.rs`, most of `seat.rs`, `common.rs`'s card reading,
  report and texts, and `vocab.rs`; restore = `verify.rs` +
  `verify/parentage.rs`, `export.rs` less its `--heir-file` OS code,
  `address.rs`. `moves.tsv`: 501 items move, 102 stay.
- **Architecture** (section 2): moved code as `mr_codec::app` (doc-hidden,
  `allow(missing_docs)`), the documented surface `mr_codec::api`,
  `extern crate self as mr_codec;` so moved `mr_codec::` paths resolve
  unedited; the three process-wide `OnceLock`s kept (MD-4).
- **API** (section 3): `create`, `verify`, `export`, `address`, each
  `(&Request, Network, &mut dyn Io) -> Outcome<T>`; `Outcome` holds the
  exact report and result (`stdout()`, `stderr()` byte rules); `Io` (ask,
  ask_until_empty, ask_secret, stderr_line, stdout_is_terminal, heir file,
  record_*) with `TerminalIo` (mr) and `ScriptedIo` (library);
  `MintedCard`, `WatchDescriptor`; ten request types, field-for-field
  twins of the clap structs (71, 23, 16, 17 fields for the four verbs).
- **mr rebuilt** (section 4): `take_request`/`request`/`view` on the twins,
  delegating wrappers for staying callers, `run_args`, `ReportWrite`.
- **Build order** (section 5): P0 baseline, P1 golden corpus, P2 the three
  source-scan helpers, P3 change commits B1-B5 (requests, Io, values,
  printed order, test hooks), P4 one pure-move commit C1, P5 the API, P6
  parity; the full-CI gate on every commit.
- **Pure move** (section 6): STAY sets, rules R-USE, R-PATH, R-VIS, R-DOC,
  R-LINT, R-MOD, checked by `scripts/api-move-check.py`; history via
  `git log --follow` / `git blame -C -C`; unit tests that move keep names.
- **Golden corpus** (section 7): differential replay of every `mr` run of
  the suite against the base binary (`scripts/golden/`).
- **Tests** (section 8): T1-T12 (API) and PAR-1 to PAR-9 (parity), with
  exact argv, stdin, requests and expected values from the base binary, on
  the signet test wallets bacon and zebra.
- **Provenance** (section 9, Appendix P): one row per moved item: origin
  range, covering tests and TRACE rows (per-test coverage), `git log -L`
  commits, agent reports; files' `git log --follow`; unit tests that move.

## Machine-check output (at `f8f8b786`)

```
python3 scripts/api-moves.py --base f8f8b786 --check
moves.tsv: ok                                   (501 items move, 102 stay)
python3 scripts/api-provenance.py --base f8f8b786 --check
provenance: ok
bash scripts/api-stub-check.sh                  (system cargo 1.98.1)
api stub: cargo check --locked passed
CARGO/RUSTC=~/.rustup/toolchains/1.85.0-…/bin bash scripts/api-stub-check.sh
api stub: cargo check --locked passed
python3 scripts/api-move-check.py --self-test
api-move-check self-test: ok
python3 scripts/api-spec-check.py --base f8f8b786 --tests <nextest list at base>
api-spec-check: 78 line citations, 14 tests at the base, 20 new names, 0 misses
bash scripts/golden/run.sh <base binary>        (baseline = candidate), run 1 and run 2:
Summary 4207 tests run: 4207 passed, 34 skipped
mr runs: 15548; compared: 15525; differ: 0; not compared: 23
corpus digest: b54faa889096cbec06ff4310e6b1155210e43c144ef7bcc23e2e3a62c389d091   (both runs)
bash scripts/api-coverage/run.sh
3000 cli_tests run: 2999 passed, 1 failed (m13a_fold_r2_ignored_signal_stays_ignored,
  pty/signal timing under instrumentation), 3 skipped; 2994 test runs; 2990 tests cover a moving item
P2 helper texts applied at the base (scratch worktree): the 3 scan tests and
  m13a_fold_r5_single_writer_scan_bites PASS; cargo fmt --all --check clean
python3 scripts/trace-quote-check.py
… 189 pieces: 0 new, 189 allowlisted; 0 stale allowlist entries; 0 unparsed
```

What the stub check does NOT cover: the moved code (compiles in mr-cli
today), the `todo!()` bodies, the twins' delegating wrappers (they would
collide with the methods B1 moves away), `TerminalIo`'s heir methods (need
B2's visibility change), `run_args`, anything at run time. Nothing in B1-B5
or C1 was compiled: their compile outcome is the build's.

## Must-decides (section 10; recommendation in brackets)

- MD-1 Where the code lives: mr-codec `app`+`api` / new crate / mr-cli as lib+bin [mr-codec].
- MD-2 Change three source-scan test helpers to read CLI + `app` as one, assertions kept [yes; it is a test change the brief forbids without Brian].
- MD-3 Test hooks `TEST_LOWERING`/`TEST_MEMBER_SKIPS` gated `cfg(any(test, debug_assertions))` [yes].
- MD-4 Keep the three process-wide `OnceLock`s this round [keep].
- MD-5 No separate `create_plan`; `create` is side-effect free [no separate call].
- MD-6 M0a diagnostics model not now [not now].
- MD-7 Golden corpus as differential replay, not a stored corpus [replay].
- MD-8 `address` in this round [in].
- MD-9 Requests mirror every flag, fold J included [mirror].
- MD-10 No root-mode parity test (no test wallet has letter A) [none; or a fixture root].
- MD-11 M0b's cancel flag and progress out this round [out].
- MD-12 Core import test of export's descriptors left to the GUI's A1 [A1].

## STOPs

None of the brief's hard STOPs fired: no `mr` flag or printed text needs to
change (the only text that moves is a panic's file:line location, section
1.3), no change to `SPEC_refugium_mr1.md`, TRACE or vectors, and nothing
needs randomness. One conflict with the brief is recorded, not chosen:
"every existing CLI test passes unchanged" vs. three tests that pin
`crates/mr-cli/src`'s layout (MD-2). The entropy rule meets root mode in
MD-10 (a root must have letter A; none of the seven wallets does).

## Findings that shaped the spec

- `fi_root_no_fixture_list_or_feature_in_src` forbids cargo features and
  env reads in `crates/*/src` and `[features]` in the manifests: no
  feature-gated recorder or test-hook feature is possible (MD-3, section 7).
- Three source-scan tests pin mr-cli file names and counts (MD-2).
- `common.rs`'s `parser_text` reads `crate::vocab::PARSER_WORDS`, so
  `vocab.rs` moves too (found by the `crate::` closure).
- The request types, their `impl` blocks and their users form one knot:
  the move must be one commit (section 5.5).
- `main.rs`'s in-process tests rely on two `cfg(test)` thread-locals that
  the moved code reads (section 6.6).
- The golden wrapper must not compare runs whose test is about a stream
  (pty, `/dev/full`, closed stdout), a non-regular heir file, the version
  stamp, or how much stdin `mr` reads (two listed tests); with those listed,
  the whole suite passes through it.

## Not covered

- Compile and test of B1-B5, C1, P5, P6: specified, not built.
- Whether clippy or rustdoc raise anything new on the moved code (R-LINT,
  R-DOC give the mechanical answer; the build finds out).
- The `#[ignore]`d regtest rows (need bitcoind) were not run, neither in the
  coverage run nor through the golden wrapper.
- Coverage: one test failed under instrumentation (timing), so its coverage
  may be partial; `const`/`struct` items show 0 tests by construction;
  `git log -L` does not follow code that came from another file.
- The golden wrapper reads `/proc` for the test name and is Linux-only.
- P2's helper texts were checked at the base only (no `app` tree yet).
- Parity and API expectations were printed by the base binary; no library
  call ran (the library does not exist yet).

## Files

`design/SPEC_mr_codec_api.md`, `design/SPEC_mr_codec_api_provenance.md`,
`design/mr-codec-api/{moves,coverage,coverage-tests,provenance}.tsv`,
`scripts/api-items/`, `scripts/api-moves.py`, `scripts/api-coverage/`,
`scripts/api-provenance.py`, `scripts/api-stub/{lib_stub,cli_stub}.rs`,
`scripts/api-stub-check.sh`, `scripts/api-move-check.py`,
`scripts/api-spec-check.py`, `scripts/golden/{diff-wrapper.py,run.sh}`.
A papercut row was appended to `/scratch/code/papercuts.md` (cargo
re-uplifts `target/debug/mr` from `deps/`).
