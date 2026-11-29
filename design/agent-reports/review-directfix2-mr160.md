# Review: mr#160 direct fix 2 (1d307b39..089089c3), Sonnet reviewer, class D

Verdict: no Critical, no Important. Fix 89b0dbe0 is sound.

Checked (all run, in a scratch copy /scratch/cache/crlf-rev-scratch; the real worktree is untouched):
- The scratch copy had every tracked non-vendor text file (rs, md, in, json, tsv, txt, toml, py, sh) converted to CRLF,
  except the paths `.gitattributes` pins to LF (Cargo.lock, vectors, snapshots). `file` confirmed CRLF on the spec and w14s3_cli.rs.
- `cargo nextest run --locked --workspace --no-fail-fast` on it: all 28 w14s3_cli tests PASS (56 PASS lines = 28 x 2,
  because I accidentally launched two concurrent runs into one log; the Summary lines are therefore mixed, but the per-test PASS/FAIL lines are usable).
  No failure in w14s3_cli, fi10_pointer, fj1/2/3, w14s1/s2, w14s3_root, fi2_root, m9_guard or any other file this branch touches.
- Only failures: 6 tests in jf_items (jf4_export_*, jfm_export_heir_file_*). jf_items.rs is not in `git diff origin/master...HEAD`;
  they run calls.sh and similar through sh, which my blanket .sh/.json conversion CRLF-ed. Not attributable to this branch (Nit N1).
- Tests can still fail: in the CRLF copy I renamed row `w14s3_gate_child_hint_lines` in the spec; `w14s3_child_unnamed_letter_grown` failed with
  "no section-9 row w14s3_gate_child_hint_lines" (the panic in gate_row's unwrap_or_else is unchanged by the fix). No row is silently skipped:
  the only `continue` is for a block whose first line lacks `row: `, as before; with CRLF normalised, "row: " lines now match.
- Other SPEC uses in w14s3_cli.rs: only line 21 (const) and 382 (rows()); no other raw-spec parse. Other lines()/split('\n') uses are on program output.
- Code read: `SPEC.replace("\r\n","\n")` runs per rows() call (cheap); a lone `\r` is not handled, which is not a git-checkout shape.

Minor: none.
Nit N1: jf_items is CRLF-sensitive under a blanket conversion (not this branch; not investigated whether real on a Windows checkout, where CI was green per the brief).
Nit N2: the scratch copy and target (/scratch/cache/crlf-rev-scratch, /scratch/cache/crlf-rev-target) remain; a hook blocked my cleanup; delete when convenient.

Fix-commit provenance: findings from the previous round's fix commit (Sonnet implementer, 89b0dbe0): 0 C / 0 I / 0 M / 0 N (N1, N2 are not from it).

0 C / 0 I / 0 M / 2 N
