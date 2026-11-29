# Re-check: spec PR 37/38 minors fold (77b8af45f) against review e785bf73b

Worktree `refugium-pr37`, branch `pr37-build`. Read-only except this file.

## Verdict: GREEN (0 C / 0 I / 0 M / 2 N)

## Per finding

**M-1 (flaky guard scratch race): FIXED.**
- `m11_common::scratch` (`tests/m11_common/mod.rs:407-426`) writes `.{name}.{pid}.{counter}.tmp` in the
  same directory, then `rename`s it onto `name`. Same directory means same filesystem. On Linux
  `rename(2)` is atomic and replaces the destination, so a reader sees one writer's whole file.
- On Windows, `std::fs::rename` replaces an existing file (`MOVEFILE_REPLACE_EXISTING`, or POSIX-semantics
  rename on newer toolchains). Rust's own `File::open`/`fs::read` open with `FILE_SHARE_DELETE`,
  and `mr` reads with `std::fs`, so a concurrent reader does not cause a sharing violation. The
  residual risk is a foreign opener without SHARE_DELETE (an antivirus scan) giving a transient
  `PermissionDenied` on the `expect` (N-1 below). It is not a regression, because the old
  truncating `write` failed more often.
- `m13a_fold_r2`, `m13a_fold_r3` and `pe_items` now go through `scratch`. `pe_items` still
  imports `Path` (it compiled and ran in the suite).
- Guard (`m13a_guard/mod.rs:436-487`): the baseline run fails the case if it exits 0 unless the label
  is in `BASELINE_ACCEPTED` = {"create --role name", "upgrade --role name"}. The exemption is
  narrow (an exact label match on two cases) and justified: `zzzz` is a valid free-label role name,
  and `m13a_fold_r5.rs:98` already exempts the same two labels. The secret-valued runs of those cases
  are still required to be refused (`o.status.code() == Some(0)` fails) and `shown()` still scans them,
  so the exemption cannot hide a leak there. The guard is strictly stronger than before (a new
  baseline-accepted failure mode), not weaker.
- I ran `m13a_fold_r5` (22 passed, incl. `guard_every_verb`) and `m13a_fold_r4` (13 passed, incl.
  `guard_every_verb`). No other case's baseline is accepted.

**M-2 (test gaps): FIXED.** All four ran green on their own (`--exact`):
- `pr37_create_history_print_compromised_takes_neither_clause` matches spec L7353-7354 ("its line
  for a compromised card ... takes none"). It first proves, with the same run and no
  `--compromised`, that both clauses print, then asserts `lacks` for both with `--compromised`.
  It would fail without the code: removing `if !hit` at `create.rs:2636` prints the clauses after the
  compromised line, so the `lacks` assertion fails.
- `pr37_create_kit_note_lockup_no_suffix_when_window_refused` matches spec L11713-11715. It asserts
  `--lockup-no-window` is named, ", checked to epoch " is kept and the suffix is absent. It would fail
  if the `&& !window_needed` guard at `kits.rs:2410-2412` were dropped, because the suffix would then print.
- `pr38_create_ms1_restore_note_cosigner_kit` and `..._hot_child_only_kit` match spec L11909 ("once in
  the notes of every kit that holds an ms1 plate"). The hot-child row also asserts the plates line
  starts "hot child 24/" with no `;` or `, `, i.e. it is the only plate. This is a positive-coverage
  test of `check`, which is correct as a coverage fill. They are not RED against the existing code,
  which is expected for coverage rows.

**N-1/N-2 (TRACE Line cells): FIXED.** Spot-checked against the spec file at the branch head: L3985, L11465,
L12668, L12670, L12638, L12676, L12679, L5394, L7249, L7344, L7357, L11706 each hold the quoted text. The
four new rows' lines (L7354, L11714, L11909) also hold their quotes. The unchanged L11906 rows still match.
The log lists 10 distinct line pairs for 12 rows, which is consistent (L12670 is shared by three rows).

**N-3 (doc comments): FIXED.** `kits.rs:2063-2083`: `digest_line` and `bag_label` each carry their own doc
comment, and the bag-label comment is no longer glued onto `digest_line`'s.

**TRACE counts: CORRECT.** M13a 349 to 353 with O 131 to 135 (0+121+22+135+55+5+15 = 353). Total 1,800 to
1,804 with O 389 to 393 (99+449+82+393+202+194+385 = 1,804). The four new row names are real test fns
(each ran) and are not duplicated anywhere in TRACE. An independent parse of TRACE before and after the
commit moves only M13a, by +4 O.

## New findings
- N-1 `tests/m11_common/mod.rs:424` -- the `expect("rename scratch file into place")` can flake on Windows
  if a foreign process (an AV scanner) holds the destination without SHARE_DELETE. Optional hardening is a
  short retry loop. Not blocking.
- N-2 `tests/m11_common/mod.rs:418-424` -- a panic between write and rename leaves a `.name.pid.n.tmp`
  file in `CARGO_TARGET_TMPDIR`. It is harmless because the directory is under target.

Mutation check was by code reading, not by editing sources.
