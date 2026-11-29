# Re-check: spec PR 41/42 minors fold (e681982a1, toolkit a192bca)

Verdict: GREEN. C 0 / I 0 / M 0 / N 0.

Scope: fold of whole-diff-mr-pr4142-r1.md m-1, m-2, m-3, Nit 1 (worktree
`pr39-build`, e681982a1 on 0625bc01e; toolkit a192bca, 45-mr.md).

## Per-finding status

- **m-1 closed.**
  - (a) The hook is `cfg(test)`-only. `TEST_MEMBER_SKIPS` is declared under
    `#[cfg(test)]` (export.rs ~1496), and its single read in `member_skips`
    (export.rs ~1482) is under `#[cfg(test)]`. In a non-test build the
    function reduces to the original filter_map/collect, so the shipped
    binary is unaffected. `#[allow(unused_mut)]` covers the non-test `mut`.
  - (b) The test would fail without the filter. `skipped_lines` prints
    "skipped: member (0, 2): ..." from `skips`, while the export loop
    (export.rs ~2227) skips derivation only through `skipped_member`.
    Dropping it derives member (0, 2), so a "member (0, 2) [card" label
    appears. The test asserts that `"member (0, 2) "` (with the trailing
    space) is absent, and the skip line has a colon after the `)`, so
    it does not mask the label. The test passes now: 1 passed. The thread-
    local is set and read on the same spawned thread that runs `run`. I did
    not run a mutated copy; the argument above is by reading the code.
  - (c) The unbuildability claim agrees with spec L6590-6597: types and
    sanity do not depend on lock values, the lock's kind never changes with
    the epoch, the check runs once per slot, and the written form is never
    larger. A lowering that fails at E_s only cannot be built by the shipped
    lowering.
- **m-2 closed.** The manual quotes match the printed text word for word:
  plates.rs:451 (`--keys`) and seeds.rs:1094 (`--seeds`). The sibling-keys
  text is covered by m13a_create_sibling.rs:452. The "`--keys` or
  `--sibling-keys` in place of `--seeds`" description is correct.
- **Nit 1 closed.** The manual's decode wording is correct: decode.rs:26
  prints `written_form_notes` (the note on stderr), and decode derives no
  members. The export/verify "skip every member of that slot" text is
  unchanged in substance.
- **m-3 closed with no code change.** The spec quotes the texts with
  `--keys` at L10951-10952, L10976-10977, L10908-10912 and L4474-4478. All
  four are verified.

## TRACE

- M12 156 to 157 (O 45 to 46), Total 1880 to 1881 (O 425 to 426). The M12
  row sums (0+28+8+46+17+21+37 = 157). The Total columns sum
  (99+459+91+426+202+205+399 = 1881).
- The row name `pr41m_export_loop_skips_member_level_finding` is a real
  test (main.rs). The cite L6581 is the "derives the others and names it"
  line, correct.

## Other

- No regressions seen. The diff touches only export.rs (cfg(test) hook),
  main.rs (test) and TRACE. No secrets in the new test, Debug output or
  vectors (public keys and a fixed card only).
- No new findings.
