# Whole-diff review r6: JF fix-list Minors and Nits (commit 8e47c49 only)

Scope: `git show 8e47c49` (r5 fold of Nit r5-N-1): `crates/mr-cli/tests/jf_items.rs`
(`jfm_export_heir_file_socket_refused_before_output`) and the E51 note in
`design/SPEC_ERRATA_mr_v0_1.md`. No src or target cleanup touched; probes under
`target/tmp/review-r6/`, removed afterwards.

## Checks

- Normal run: the row passes (child binds `s.sock`, parent asserts the socket and the refusal).
- `MR_JF_TEST_BIND_SOCKET=1`, `=$PWD/crates/mr-cli`, `=<unrelated existing folder>`: each run
  stays the parent and passes; no stray `s.sock` anywhere (searched `.` and `/root`).
- Mutation: child's `bind` replaced by a no-op: the row FAILS ("the child's socket: NotFound").
  Reverted; working tree clean.
- Child still works (the parent passes, which needs the child's socket).
- The child condition needs variable == cwd == `CARGO_TARGET_TMPDIR/jf-items`, all canonicalised,
  with a failed canonicalisation never matching (`here.is_some()`).
- E51 note matches the code and the check performed (crates/mr-cli value, parent, no stray socket; 1,878 passed).
- `cargo fmt --check` clean; `cargo clippy --locked --all-targets -- -D warnings` clean.
- Note: `cargo nextest` is not installed in this environment; checks used `cargo test --exact` on the row.

## Findings

### Critical
None.
### Important
None.
### Minor
None.
### Nit
None.

## Verdict
GREEN (0C/0I/0M/0N).
