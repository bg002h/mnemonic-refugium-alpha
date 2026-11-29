# mr-codec API build: implementer report

Outcome: DONE. Steps 0 to 11 ran as the plan prints them (`design/PLAN_build_mr-codec-api.md`, read from origin/master 030b2747). No §7 stop condition was hit. The PR is a draft and has not been merged.

Base: origin/master `030b2747` (merge of PR #103). Branch `build/mr-codec-api`. Worktree `/scratch/code/shibboleth/mr-build-codec-api`.

## Commits and gates

| Step | Commit | Gate (nextest passed / doc tests / golden compared / regtest) | Verdict |
|---|---|---|---|
| 0, P0 | `8f21a6e0` P0: baseline (empty) | 4207 / 1 / none / 31 | step-ok |
| 1, P1 | `c9d97d2a` P1: golden corpus baseline | 4207 / 1 / 15525 / none | step-ok |
| 2, P2 | `14baad8b` P2: source scans read the app tree | 4207 / 1 / 15525 / 31 | step-ok |
| 3, B1 | `8871e485` P3 B1: request types | 4207 / 1 / 15525 / 31 | step-ok |
| 4, B2 | `4543e0cb` P3 B2: Io | 4207 / 1 / 15525 / 31 | step-ok |
| 5, B3 | `cb6712bf` P3 B3: the values | 4207 / 1 / 15525 / 31 | step-ok |
| 6, B4 | `b7aef4c6` P3 B4: the printed order | 4207 / 1 / 15525 / 31 | step-ok |
| 7, B5 | `a8f39a97` P3 B5: the test hooks | 4207 / 1 / 15525 / 31 | step-ok |
| 8, C1 | `32ecf6bd` P4 C1: the move | 4207 / 1 / 15525 / 31 | step-ok |
| 9, P5 | `927bdfc2` P5: the API | 4219 / 3 / 15525 / 31 | step-ok |
| 10, P6 | `e7d36d96` P6: parity | 4228 / 3 / 15534 / 31 | step-ok |
| 11 | no commit: phase close, push, draft PR | | done |

Each gate was run once per step with the plan's values. Every line matched the expected output, including the GATE-2 lines (fmt, clippy, rustdoc, vendor-freshness, trace-quote-check and its self-test all exit 0) and the GATE-3 summary lines.

## Step detail

- **P0**: toolchain 1.85.0 lines as printed; cargo-nextest `0.9.140`; `0` commits touching `crates` or TRACE since `f8f8b786`; the baseline binary reports `mr 0.1.0-dev (f8f8b786)`. The P0-2 self-tests passed (`api-move-check` 1 pass, 15 fail cases). The baseline worktree already existed, so it was reused.
- **P1**: golden run twice. Both runs gave `mr runs: 15548; compared: 15525; differ: 0; not compared: 23` and digest `4ed7c4fe425a9b2bc9ece8e5f04ec58c5499a19443dfe86763bf786da8265893`. The digests were equal. `design/mr-codec-api/golden-P1.txt` written.
- **P2**: 6 edits of step S applied to 3 files; fmt clean.
- **B1**: 89 edits of step R to 17 files, plus new `request.rs`.
- **B2**: 76 edits of step I to 13 files, plus new `io.rs` and `terminal.rs`.
- **B3**: 10 edits of step V to 4 files.
- **B4**: 11 edits of step O to 2 files.
- **B5**: 4 edits of step H to 2 files; the diff shows exactly the four printed lines.
- **C1** (`api-move-apply.py`): clean tree before; apply list matched C1-1's list (`apply-list-ok`). C1-2: `api-move-check: ok (23686 lines moved, in order)`; crates tree `ee9fc6f2bb24656e88777baeffcacd11b0906b70` (`crates-tree-ok`); 13 `pub use` lines exactly as printed; 1 `#[doc(hidden)]` added; `lib.rs` diff exactly as printed. The C1 commit was made by the plan's block before its gate ran (the plan's order), and the gate then passed.
- **P5**: RED first. `red build exit 101` with `error[E0432]: unresolved imports mr_codec::api, mr_codec::api`, as printed. Then 20 GREEN edits to 10 files and 2 RED edits. Gate: 4219 tests, 3 doc tests.
- **P6**: RED run before the change: `Summary 9 tests run: 9 passed, 3064 skipped` (red run exit 0, as printed). Gate: 4228 tests, 3 doc tests, golden 15534 compared.

## Phase close (F-1)

- The eleven commit subjects, from `P0: baseline` to `P6: parity`, in order.
- `names exit 0`; `Summary 26 tests run: 26 passed`.
- The five moved unit tests appear under their new paths: `app::create::rootrun::tests::seats_lines_skip_hot_seat`, `app::create::shapes::tests::shapes_canonical_order`, `app::export::remedy_tests::jf2_n2_remedy_lines_once_on_terminal`, `app::verify::parentage::tests::pr51_item9_hot_on_names_other_child_text`, `app::verify::parentage::tests::pr51_item9_search_passes_over_text`.
- `0` changed lines in `Cargo.toml`, `Cargo.lock`, `vendor`, the crate manifests, `.github`, the mr1 spec or TRACE.
- `0` RNG words added outside the move commit.
- `words("bacon")` and `words("zebra")` are the only `words(...)` seeds in `api_parity.rs`.
- `STACK_BYTES`: `crates/mr-codec/tests/api.rs:2` and `crates/mr-cli/tests/api_parity.rs:1`.
- `git status`: 0 lines. `core-cache-removed` printed.

## Push and PR (F-2)

- Push: exit 0. Draft PR: https://github.com/bg002h/mnemonic-refugium/pull/104 (not marked ready, not merged).

## Not done (the plan's §11 items; the PR stays draft until each is done)

1. CI green on the head for every job of `ci.yml`, including the Windows `test` leg. `trace.yml` must be started with `gh workflow run trace.yml --ref build/mr-codec-api` (its paths filter skips this PR).
2. The whole-diff adversarial review (Opus) of the final head, persisted as `design/agent-reports/whole-diff-mr-codec-api.md`. Its brief must include Appendix P, the moves.tsv rows and spec §6.4.

## Notes

- Attribution lines for commits and the PR body were taken from the session's system reminder (`target/gate/trailer.txt`, `target/gate/pr-trailer.txt`).
- No `mr` flag, printed text, dependency, vendor, CI or spec file was changed by hand. No edit was written by hand; every change came from a plan edit block or the C1 script.
