# Wave 2: what every wave-2 section author adds to `common.md`

Read `briefs/common.md` first; it binds, with these additions.

- **Starting commit: `c54b294f`** (in `/scratch/code/shibboleth/mr-j3-w2`, a worktree of the same repo):
  the lead's skeleton, then every RED and GREEN edit of wave 1 applied
  in plan order (RED: the lead's D, then sections M, L and V's R and E
  blocks; GREEN M, L, V), each step measured `step-ok` by the lead. Its
  full suite: `4068 tests run: 4064 passed, 4 failed, 35 skipped` (the four failing are V's rows homed later: `fj3_refuse_both_forms`, `fj3_flag_destroyed_one_value`, `fj3_addendum_needs_base`, `fj3_retired_hot_warning`) (the lead's run). Section M's, L's and V's
  files in `/scratch/code/shibboleth/mr-j3-parts/` are the record of
  what is there: read `L-green.md` "API for wave 2" (the computation you
  print from) and `V-green.md` (the verb, its `Run`, `Out` and the
  triage frame, `crates/mr-cli/src/lost_or_stolen/triage.rs`) before
  writing a line.
- The frame calls your functions in §5f's order; you fill **only** the
  stubs your section owns (`crates/mr-cli/src/lost_or_stolen/<your
  file>.rs`), replacing each stub's whole body. Never edit `triage.rs`,
  another section's file, or `lost_or_stolen.rs`. If you need a value
  `Analysis` does not give, compute it in your own file from L's `pub`
  items; if that needs `lost.rs`'s internals, add a `pub fn` to
  `crates/mr-codec/src/lost.rs` by an **append** edit only (never a
  replace), with a `///` line naming your step, and say so in your
  summary (the lead checks for collisions).
- Your texts go in `crates/mr-codec/src/lost_text.rs` by an append
  edit, under your heading "// ---- step <X>: <what> ----".
- Other wave-2 sections author in parallel from the same commit:
  O (`verdict.rs`), G (`gone.rs`), S (`succ.rs` and AT47's parts in
  `chain_text.rs`), H (`sweep.rs`), K (`kits.rs`,
  `handout::destination_rule`, the §7a rows), P (the pages). Apply your
  RED blocks before your GREEN blocks in your worktree; rows of the
  other wave-2 sections are not in your worktree, so your checker sees
  only yours and wave 1's.
- `CARGO_BUILD_JOBS=4` (six sections build at once).
- **Work as if expecting an interruption** (Brian's standing rule):
  update your `<X>-progress.md` after every block of work you finish
  (each row group, each edit group, each measured run), with what is
  done, your worktree's latest scratch commit, and the exact next
  command, so a fresh agent can resume your section from that file
  alone. Commit your worktree's state (detached, scratch) at each such
  point.
