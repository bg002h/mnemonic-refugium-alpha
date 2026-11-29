# STOP-B2: W1 build, S3: two tests outside plan section 5 read `crates/mr-cli/src/main.rs` by name

Builder: Claude Sonnet 5.5 (claude-sonnet-5-5). Branch `build/w1-sitting`. Stopped after S3's work was done and run,
before S4 was built. S1 and S2 are committed and green (cdac0ba4b, a4e5cf482).

## What happened

S3 (spec §2.1, plan S3) moves everything of `crates/mr-cli/src/main.rs` but `main` and `run_main` into the new
`crates/mr-cli/src/lib.rs`, with `finish` (the worker body after the verb returns) and `install_panic_hook` (the
`panic::set_hook` call) as `pub fn`s there. The full workspace run (`cargo nextest run --locked -j 8 --no-fail-fast
--workspace`, file `/scratch/cache/w1-s3-full.txt`): 4784 tests run, 4782 passed, 2 failed. Both failures are source
scans that name `main.rs`:

1. `m12_fold_e45::m12_fold_usage_error_closed_list` (`crates/mr-cli/tests/m12_fold_e45.rs` L312-315): the files of
   `crates/mr-cli/src` that name `exit_codes::USAGE` or `USAGE:` are asserted to be exactly
   `["common.rs", "exit_codes.rs", "main.rs"]`; the run gives `["common.rs", "exit_codes.rs", "lib.rs", "main.rs"]`
   (`lib.rs`: `finish` tests `f.code == exit_codes::USAGE`; `main.rs`: `run_main` maps clap's exit code with
   `unwrap_or(exit_codes::USAGE)`).
2. `m13a_fold_r5::m13a_fold_r5_single_writer_source_scan` (`crates/mr-cli/tests/m13a_fold_r5.rs`): L849 expects the
   one reader of `.keep` at `["main.rs:1"]` (now `["lib.rs:1"]`, in `finish`); L860 expects `panic::set_hook(` at
   `["main.rs:1"]` (now `["lib.rs:1"]`, in `install_panic_hook`). The test stops at L849; L860 is the next assertion
   that names `main.rs` and fails for the same reason (read, not run).

Neither file is in the plan's section 5 list ("Unchanged by construction ... a failure is a STOP"). The failures are
forced by the spec: §2.1 puts `finish` and `install_panic_hook` in `lib.rs`, so these two scans cannot stay as they
are. Nothing else failed: the rest of the 4784 (the 4761 baseline plus S1's 23) pass, so the move changed no printed
byte.

## Question

Q1. May the build change exactly these three expected values (and nothing else in these two tests)?
   - `m12_fold_e45.rs` L314: `["common.rs", "exit_codes.rs", "lib.rs", "main.rs"]`;
   - `m13a_fold_r5.rs` L849: `["lib.rs:1"]`; L860: `["lib.rs:1"]`;
   and is the plan's section 5 (and the gate's CHANGE list) to gain those lines? Recommendation: yes, in S3's own
   commit (S3 has no RED commit; the guard is the suite, so the edit is the same commit as the move). If the architect
   prefers the edits as a separate commit, say so.

## State left on the branch

- S3's move and the root.rs split (`preamble`, `run_with_input`) are committed as a WIP commit (suite not green: the
  two tests above), so a resume starts from them. `cargo clippy --locked -p mr-cli --lib -- -D warnings` exits 0;
  `cargo build --locked -p mr-cli` is clean (the three `Command` argument structs were made `pub`).
- A draft of S4's crate (`crates/mr-sitting`, not yet a workspace member, never built, no RED run) is committed
  separately as a WIP commit; the next builder finishes S4 from it (root `Cargo.toml` member, `Cargo.lock`, the
  `build.rs` watch paths, `pub const GIT_COMMIT`, then the RED run of the S4 command).
