# Whole-diff review r5: JF fix-list Minors and Nits (commit 0b82221, diff 4940e69..0b82221)

VERDICT: GREEN, 0 Critical / 0 Important / 0 Minor / 1 Nit.

Scope: the fold of r4-N-1 and r4-N-2 only. No source touched; the one test-file mutation was reverted (git status clean).

## Checks

1. E51 FIFO sentence (SPEC_ERRATA_mr_v0_1.md ~6071): CORRECT. `export.rs` ~977 calls `write_heir` inside the `--heir-file` block, before the final `r.line(history_advice)` and the per-card lines; `Report` is buffered and `report.write()` runs only after `run` returns (`main.rs` ~330-332). So a FIFO with no reader blocks before any stdout line. Text matches.
2. Socket row child selection:
   - Run by exact name with the variable unset, `=1`, `=/home/claude` (an unrelated existing folder), and `=<an existing scratch folder>`: all pass as the parent (child gate needs canonical(var) == canonical(cwd)).
   - No recursion: the child's cwd is the jf-items folder and the variable is exactly that folder, so it binds and returns; the parent never sets a value naming its own cwd.
   - Mutation: replacing the child's `bind("s.sock")` with a no-op makes the parent FAIL (panic at the `expect("the child's socket")` metadata, jf_items.rs:4405). Reverted.
3. Unwritable row stale cleanup: reproduced as uid 65534 via setpriv with `stale/ro` at 0555 containing a file: opening `ro` then the base then `rm -rf` empties it; omitting the `ro` chmod leaves `ro/heir.txt` ("Permission denied"), confirming the fold fixes the stale case. (In my probe the final `rm` of the base itself failed only because my scratch parent was root-owned; the test's parent is the test's own folder.) Row passes with and without the variable exported.
4. `cargo fmt --check` ok; `cargo clippy --locked --all-targets -- -D warnings` clean. Full suite not rerun (no change).

## Findings

- Nit r5-N-1 (jf_items.rs:4381-4385): the gate compares the variable to the parent's own cwd, which under cargo is `crates/mr-cli`. A stray `MR_JF_TEST_BIND_SOCKET=<repo>/crates/mr-cli` still makes the parent act as the child (it binds a stray `crates/mr-cli/s.sock`, then passes untested). Repro: `MR_JF_TEST_BIND_SOCKET=$PWD/crates/mr-cli cargo test -p mr-cli --test jf_items -- --exact jfm_export_heir_file_socket_refused_before_output` (ok, and leaves `crates/mr-cli/s.sock`; I removed it). Needs a deliberate value; far less likely than the fixed `1`. Optional hardening: also require the cwd's file name be `jf-items`, or use a second marker. Not blocking.

Verdict: GREEN (0C/0I/0M/1N).
