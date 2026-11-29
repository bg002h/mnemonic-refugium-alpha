# Whole-diff review r1: CI speedup (one test binary per crate, line-tables-only, rust-lld)

Scope: `git diff 44b6768 HEAD` (88fe75e, "tests: one integration-test binary per crate") and `git diff d38eff6 33b1caa` (ci.yml env: `CARGO_PROFILE_{DEV,TEST}_DEBUG=line-tables-only`, `CARGO_TARGET_X86_64_PC_WINDOWS_MSVC_LINKER=rust-lld.exe`). Independent adversarial review: read-only, plus local builds and tests.

## Verdict

**No Critical or Important findings.** Every test that ran before still runs, under the expected new name. The Windows linker change is confirmed by rustc source and by a green Windows CI run on this HEAD. What remains is three Minor and four Nit documentation or guard gaps.

## Findings

### Critical
None.

### Important
None.

### Minor

**m-1. The guard does not check `separate` against Cargo.toml, so a test file can drop out silently.**
- Where: `crates/mr-cli/tests/all.rs` (`every_test_file_is_listed`, `let separate = &["m14_regtest.rs"]`) and `crates/mr-cli/Cargo.toml` (`[[test]] m14_regtest`).
- The guard skips every file named in `separate`. It never checks that each of those files has a `[[test]]` target.
- Failure scenario: with `autotests = false`, if someone deletes or mistypes the `[[test]] name = "m14_regtest"` block, or adds a file to `separate` and forgets its `[[test]]`, that file stops being built or run. The guard stays green.
- Impact: m14 is only `#[ignore]`d Core rows that run through `scripts/regtest-spend/run.sh`. That script would then fail loudly with "no test target named m14_regtest", so today's exposure is limited.
- Suggested fix: have the guard read `Cargo.toml` and assert that each `separate` entry appears there as `path = "tests/<name>"`.

**m-2. The guard looks only at top-level `tests/*.rs`.**
- Before this change, Cargo's auto-discovery also built `tests/<dir>/main.rs` as a test target. With `autotests = false`, a new multi-file test of that shape is never built.
- The guard skips directories, so it would not catch this.
- Failure scenario: someone adds `tests/m16_foo/main.rs` the way the Cargo book describes. It never compiles, and CI stays green.
- Suggested fix: in the guard, flag any `tests/<dir>/main.rs`. Alternatively, add one line to CLAUDE.md saying that layout is not supported.

**m-3. Older plan sections still give the old gate filter.**
- `design/IMPLEMENTATION_PLAN_mr_v0_1.md` lines 501, 865, 1307 and the risk-table row at 1973 ("n1 nextest prefix overlap … `-E 'test(=name)'`") still say `-E 'test(=<row>)'`. Only §6 (around line 1867) and CLAUDE.md were updated.
- `test(=<row>)` now matches only `m14_regtest` rows and nothing in `cli_tests` or `codec_tests`.
- Failure scenario: a phase close that follows one of those sections gets a near-zero count. The rule that "a short or empty count is a FAIL" catches it, so the failure is loud, not silent. It is still misleading.
- Also stale: the still-open FOLLOWUPS entry `mr-build-box-nextest` (`design/FOLLOWUPS.md:545`) names `test(=<row>)` and bare `-- --exact`.
- Suggested fix: update those lines, or point them at §6.

### Nit

- **n-1.** `.github/workflows/ci.yml` comments are now stale. The env-block comment says "linking 145 test binaries"; there are now 3 integration-test binaries plus 2 unit-test binaries. The comment above the nextest step says "`cargo test` runs them one at a time", which matters much less now.
- **n-2.** `design/FOLLOWUPS.md:620` (resolved entry) and `design/PLAN_mr_guard_sweep_speed.md:753-761` still show `--test jf_items` and `--test gs_items` commands that no longer work. These are historical records, so this is informational only. Running them gives a hard "no test target" error, not a silent pass.
- **n-3.** The guard can be fooled in contrived ways: the `#[path]`/`mod` pair placed inside a block comment, or a commented-out `#[path]` line followed by a live `mod x;`. The second case is harmless, because a root-level `mod x;` resolves to `tests/x.rs` anyway. There is no realistic false negative. There is also no false positive: the CRLF normalisation (`replace("\r\n", "\n")`) handles Windows checkouts, which have no `eol` rule for `*.rs`.
- **n-4.** The commit bundles an unrelated `ci/self-hosted/README.md` hunk (the cleaner loop now also covers the `actions-runner-wallet*` directories). It is declared in the commit message and is harmless.

## Verified clean (by running or grepping, not by assumption)

1. **No test lost or duplicated.**
   - Ran `cargo test --locked --workspace --all-features -- --list` on 44b6768 (a temporary worktree built with debuginfo=0, because the first attempt filled the disk) and on HEAD.
   - Compared them as multisets: the old `tests/<f>.rs` binary plus `<row>` against the new `<f>::<row>`, with unit tests and doc tests compared as-is. The before-minus-after difference is empty. The after-minus-before difference is exactly the two `every_test_file_is_listed` tests.
   - Totals: 3,180 entries before and 3,182 after, including 31 ignored and 1 doc test. The `--list --ignored` sets are identical (31 each).
   - No helper `mod.rs` contains a `#[test]`; otherwise its tests would have been de-duplicated and the counts would differ.

2. **nextest (0.9.146, installed locally) passes.** `cargo nextest run --locked --workspace --all-targets --all-features --no-fail-fast`: **3,150 run, 3,150 passed, 31 skipped**. That is master's 3,148 + 31 plus the 2 guards.

3. **Plain `cargo test` passes with everything in one process.** `cargo test --locked --workspace --all-features --no-fail-fast` passes:

   | Binary | Passed | Ignored |
   |---|---|---|
   | `cli_tests` | 2,034 | 0 |
   | `codec_tests` | 1,068 | 1 |
   | `m14_regtest` | 1 | 30 |
   | `mr` unit tests | 33 | 0 |
   | `mr_codec` lib unit tests | 14 | 0 |

   The single doc test also passes. `cli_tests` took 358 s as one process.

4. **CI evidence (run 37472592536, headSha 88fe75e).**
   - Windows `cargo test` job is green: 3,131 run + 31 skipped, against 3,129 + 31 on master run 37467341084. The difference is +2, the guards.
   - The job env shows `CARGO_TARGET_X86_64_PC_WINDOWS_MSVC_LINKER: rust-lld.exe`.
   - The Windows test binaries are new artifacts, so they must have been linked by rust-lld, together with secp256k1-sys's cl.exe objects.

5. **rust-lld.exe resolution on rustc 1.85 (source checked at tag 1.85.0).**
   - `compiler/rustc_target/src/spec/mod.rs` `infer_linker_hints`: the stem `"rust-lld"` maps to `(Cc::No, Lld::Yes)`, so the flavor is `Msvc(Lld::Yes)`.
   - `compiler/rustc_codegen_ssa/src/back/linker.rs` `get_linker`:
     - `Msvc(Lld::Yes)` becomes `Command::lld(linker, flavor.lld_flavor())`, which passes `-flavor link`.
     - `new_path = sess.get_tools_search_paths(..)` is prepended to the child's PATH. That puts the sysroot `lib/rustlib/<host>/bin` directory, where `rust-lld(.exe)` ships, on the path. The local Linux 1.85 toolchain has `rust-lld` there.
     - `windows_registry::find_tool(.., "link.exe")` is still called on msvc targets, and its env (LIB and so on) is applied to the command, so lld-link finds the MSVC and SDK libraries.

6. **Shared-process hazards.**
   - Every `OnceLock` and `thread_local` cache (`m3_common::generated`, `m6_payload`, `m7_identity`, `m8_chunks`, `m5_rows`, `m10b_common::child`, `jf_items` DIR) is a pure function of fixed inputs, so its content does not depend on which file includes it.
   - No test calls `set_var`, `remove_var` or `set_current_dir`. The `current_dir` usage is only on a child `Command`.
   - `CARGO_TARGET_TMPDIR` subdirectory names are distinct per file. `scratch()` literal names have no duplicates across files. Its wrappers (`verify_file`, `slots_file`) use file-prefixed names, and `scratch` writes through an atomic tmp+rename.
   - The pid-suffixed names (`jf2m2-*`, `jf3-n3-*`, `pr32-*`, `jf7-s58-*`) now share one pid, but each carries a per-file prefix.

7. **The self-exec test works under both runners.** `jfm_export_heir_file_socket_refused_before_output` builds `jf_items::<row>` from `module_path!()` (`cli_tests::jf_items`).
   - It passes under nextest, under the full `cargo test` run, and alone via `cargo test -p mr-cli --test cli_tests -- --exact jf_items::jfm_…`.
   - A wrong name could not pass silently: the child would run 0 tests, and the parent's `symlink_metadata(&sock).expect(..)` would then fail.

8. **Snapshots.**
   - Insta snapshots are only in `m11_golden` and `m12_golden` (19 + 5 macro calls). All 24 were renamed to `cli_tests__…` as pure renames with 0-line diffs. No orphan old-named `.snap`, `.snap.new` or `.pending-snap` files remain.
   - There is no `with_settings`, `snapshot_suffix` or `glob!`.
   - `m11_golden_no_secret_in_snapshots` matches with `contains("m11_golden")`, which the new names still satisfy (it saw ≥ 24). `m11_golden_guard_self_test`'s hard-coded path was updated.
   - The custom goldens `gs__`, `pe__` and `m13a_fold_r5__` are file-name based and unaffected.

9. **Gate filter.**
   - Across the whole workspace (unit, integration and m14), every test's last `::` segment is unique; the only exception is the two guards.
   - Row names are Rust identifiers, so they contain no regex metacharacters.
   - So `-E 'test(/(^|::)<row>$/)'` matches exactly one test per row. A prefix-overlap probe (`file_is_listed`) matched nothing.
   - `nextest list` with the filter selected the correct tests across `cli_tests`, `codec_tests` and `m14_regtest` (bare names, matched via `^`).
   - The CLAUDE.md `cargo test --test <cli_tests|codec_tests> -- --exact <file>::<row>` form works for both crates.

10. **Nothing executable references the old names.**
    - No `.config/nextest.toml` and no `binary(...)` filters exist.
    - `scripts/regtest-spend/run.sh` uses `--test m14_regtest`, which is unchanged.
    - No test file or script uses `--test <old>` or `test(=…)`. The only hits are prose in design docs (m-3, n-2).

11. **Other.**
    - Test files carry no crate-level inner attributes (`#![...]`); only the helpers' `#![allow(dead_code)]`, which is module-level and fine.
    - proptest `source_file: Some(file!())` paths are unchanged under `#[path]`, so the `.proptest-regressions` files still resolve.
    - `m10b_common` re-exports `crate::m10a_common` (`pub(crate) use`) instead of loading it a second time.
    - The `mod` lines dropped from 7 files were unused, and their files still compile.

## Fold (author)

- m-1, m-2: fixed. `every_test_file_is_listed` now also fails when a `separate` file has no `path = "tests/<file>"` `[[test]]` in Cargo.toml, and when a `tests/<dir>/main.rs` exists. Proven to bite (working-tree mutations, reverted): a stray `zz_new.rs`, a `zzdir/main.rs`, and the m14_regtest `[[test]]` path mistyped each failed the guard with a named entry.
- m-3: fixed. Plan lines 501, 865, 1307, 1973 and FOLLOWUPS:545 now give `test(/(^|::)<row>$/)`.
- n-1: kept. The ci.yml comment states why line-tables-only was chosen when 145 binaries were linked; it stays accurate as history and a workflow edit costs an API-only commit.
- n-2: kept. Historical commands in closed plan/FOLLOWUPS records.
- n-3: kept. No realistic false negative.
- n-4: kept. Declared in the commit message.
