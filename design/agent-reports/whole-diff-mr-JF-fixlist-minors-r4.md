# Whole-diff review r4: JF fix-list Minors and Nits, review r3 fold (Sonnet 5.5)

Scope: 1400ddf..4d23c1b (43401d3 tests, 4d23c1b docs), mnemonic-refugium.
Reviewer model: Sonnet 5.5. Shared checkout, no code changed (mutations reverted).

VERDICT: GREEN (0 Critical, 0 Important, 0 Minor, 2 Nit); 1,878 passed, 0 failed, 30 ignored.

## Gates
- 3 rows by exact name (`cargo test --locked -p mr-cli --test <bin> -- --exact <name>`):
  `jfm_export_heir_file_unwritable_refused_before_output`, `jfm_export_heir_file_socket_refused_before_output`
  (jf_items) and `m13a_fold_r5_single_writer_source_scan` (m13a_fold_r5): 3 of 3 ok.
- `CARGO_INCREMENTAL=0 cargo test --locked --workspace --no-fail-fast` once, captured in
  target/tmp/review-r4/suite.txt: 102 result lines, 1,878 passed, 0 failed, 30 ignored, exit 0
  (matches TRACE). The 3 rows show `ok` in it.
- `cargo fmt --check` ok; `cargo clippy --locked --all-targets -- -D warnings` clean.
- Host: uid 0, `/usr/bin/setpriv` present, so the unwritable row takes its setpriv branch (no silent early return).
- Disk: 4.8 GB free at start; `target/debug/incremental` removed (it was already absent).

## r3 Nits: each really fixed (mutations, all reverted)
- r3-N-1 unwritable row (jf_items.rs ~4471-4492):
  - `ro` 0555 -> 0755 in the refused half: row FAILS (export exits 0).
  - Removing the `chown(&ro, 65534)`: row FAILS (a root-owned 0555 folder gives a different result than the user's own).
  - `ro` root-owned at 0777, no chown: row FAILS (as the fold says; the r3 repro was not real).
  - The 0755 control writes the file (exit 0, file is a regular file, removed afterwards).
- r3-N-1 socket row (jf_items.rs ~4367-4412):
  - The child binds `s.sock` in cwd; with the child's bind removed the parent fails at "the child's socket: NotFound", so the check is not vacuous.
  - Recursion: the child returns at the env check before spawning anything; it runs with `--exact <name> --test-threads=1`, so it cannot spawn again or hang (bind and return).
  - Selected exactly. Running the whole binary with the filter `jfm_export_heir_file` (4 runs, 6 tests, parallel) passed every time, as did `socket` as a filter and `--exact` alone.
  - The socket stays on disk after the child (no unlink on drop) and the parent removes it at the end.
- r3-N-2 source scan (m13a_fold_r5.rs ~569-610):
  - Spelling removed from export.rs: FAILS ("export.rs: o.custom_flags(...) " count != 1).
  - Same spelling duplicated in export.rs (a second geteuid): FAILS.
  - Same spelling planted (as a string const) in units.rs: FAILS (the scan trips).
  - Unmodified tree: ok.

## Hands-on probes (built target/debug/mr; all files under target/tmp/review-r4/probe, removed afterwards)
Valid inputs taken from the unwritable row's command line (export mr1... `--network testnet --height 1000000 --time 1900000000 --keys <plate0> <plate1>`).
- (a) Unix socket: exit 1, stdout 0 bytes, "mr: the `--heir-file` path is a socket, which no file write reaches: give a file's path with `--heir-file`".
- (b) new file in a 0555 folder owned by 65534, run via setpriv as 65534: exit 1, stdout 0 bytes, "cannot write the heir file (`--heir-file`): Permission denied (os error 13); give a path you can write with `--heir-file`"; nothing created. After chmod 755: exit 0, h.txt created 0600 owned by nobody.
- (d) the user's own 0400 file (owner 65534): exit 1, stdout 0 bytes, same refusal; text "kept" and mode 400 unchanged.
- (c) FIFO (mode 644): no reader: `timeout 10` kills it (exit 124), stdout 0 bytes, nothing created or changed; with a `cat` reader: exit 0, the reader receives the 20,057-byte heir file, mode stays 644, mr's own stdout 20,887 bytes. Behaves as E51 says in substance (see Nit r4-N-1 on wording).
- Every refusal printed nothing to stdout.

## Critical
None.

## Important
None.

## Minor
None.

## Nit
- **r4-N-1** (design/SPEC_ERRATA_mr_v0_1.md ~6070-6072, E51 r2 fold): "A FIFO with no reader still waits at the write, after the output, as a shell's `>` waits." Probe (c): with no reader the process waits with 0 bytes on stdout, because the heir write (export.rs:977) runs before the report lines are emitted; so it waits before any output, and nothing has been printed when it is interrupted. The behaviour is fine (arguably better); only "after the output" is inaccurate. Repro: `mkfifo f; timeout 10 mr export ... --heir-file f >o; wc -c o` gives 0. Fix: "before any output is printed".
- **r4-N-2** (jf_items.rs ~4377): the socket row's child is selected by `MR_JF_TEST_BIND_SOCKET` being set at all; if a developer exports it in their shell, the parent test returns early at the top and passes without testing anything. Also the unwritable row, if it fails after `ro` is chmod 0555, leaves a 0555 folder holding a file until the next run (the next run resets only `base`, so a non-root rerun's `remove_dir_all` of `ro/heir.txt` can fail). Neither affects a green run. Optional fix: in the parent branch `std::env::remove_var`-style assert that the variable is unset, or test for value "1" and the child's cwd; restore `ro` to 0755 before the asserts that can fail.

## Docs
E51 r3 fold, TRACE's r3 paragraph and the FOLLOWUPS r3 bullet and commit line match the code and the observed results (3 tightened rows, no new rows, 1,878 passed / 0 failed / 30 ignored / 102 result lines, six spellings in export.rs only, tests `43401d3`). The E51 claim "checked once at a 183-byte path" and the planted-in-units.rs check are consistent with what I reproduced (the units.rs plant fails the scan).
