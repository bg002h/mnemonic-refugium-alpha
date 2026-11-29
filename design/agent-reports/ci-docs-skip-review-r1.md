r1: 0C/0I/1M/0N

# L3 delta review r1: mnemonic-refugium PR #106 (feat/ci-docs-skip, head 97662120)

Cursory delta review per the brief (`ci-skip-constellation/briefs/l3-mnemonic-refugium-r1.md`).
Settled items were not re-reviewed.

## Deltas checked

1. **`ci/run-decision.sh` vs refugium-wallet `6a4ab2c6`.** `diff` shows the only functional
   change is the docs-path source: `CODE_DOCS`/`is_code_doc` and the fixed glob are replaced by
   `load_docs_rules` + `docs_path`, plus the call to `load_docs_rules` in `pr_synchronize`
   (after the merge check, before the per-commit path loop) and the skip reason text. The rest
   is comments and the g13 references dropped.
   - Precedence: `-` rules are tested first, so they win over `+` (tested).
   - Anchoring: both rules are `^`-anchored. The FOLLOWUPS rule is also `$`-anchored, with an
     escaped dot.
   - CRLF: `${line%$'\r'}` strips it (tested).
   - Fail-open: a missing or unreadable file, an unparseable line, no `+` rule, and a bad ERE
     (rc 2 from `=~`) all `decide_run` (tested). The read loop is a redirect, not a pipe, so
     `decide_run`'s exit is not lost in a subshell.
   - Odd lines: leading whitespace or a bare `+ ` makes the line unparseable, so it runs. A
     trailing space only narrows a rule.

   No way found for a code file to be called docs.
2. **`ci/docs-only-paths.txt` vs `paths-ignore`.** The sets are equal: `design/agent-reports/**`
   matches `^design/agent-reports/` and `design/FOLLOWUPS.md` matches `^design/FOLLOWUPS\.md$`,
   on both push and pull_request. `git grep` outside `design/` finds no reader of either path
   in crates, scripts or ci, apart from fixture data in the test scripts and comments in
   `CLAUDE.md` and `coordinator/`, which no gated job reads.
3. **`ci.yml`.**
   - Gating: all six gated jobs have `needs: decide` and
     `if: ${{ !cancelled() && needs.decide.outputs.run != 'false' }}`. `test-macos` keeps its
     original condition, ANDed in parentheses.
   - Failures: a failed Decide step leaves `run` empty, so the jobs run and the run goes red. A
     failed later step in `decide` turns the run red even when jobs were skipped, so the result
     is never a wrong green. A cancelled run cancels every job.
   - Pushes: every `push` (including `master` and `ci/staging`) and every `workflow_dispatch`
     decides run. Only `pull_request synchronize` can skip.
   - `vendor-freshness` has no `needs` and no new `if`, so it stays ungated.
   - Unexpanded name: when `cargo test (${{ matrix.os }})` is skipped it keeps that name.
     Nothing in the repo matches check names except `scripts/push-via-staging.sh`, which reads
     only the runs of a `ci/staging` push (always full) and, on an unprotected branch, also
     accepts `skipped`. Nothing breaks.
4. **`ci/code-docs-exempt.txt`.** `^design/plan-fold-j3-parts/` is not run by any workflow.
   `^ci/run-decision-test\.sh$` runs only in the ungated `decide` job. Neither is run by a
   gated job.
5. **PR description.** It carries the §4.3 rule verbatim (checked against SPEC lines 295-297)
   and states that `.github/workflows/` and `ci/` change.

## Critical
None.

## Important
None.

## Minor
- M-1: The real-repo check in `ci/run-decision-test.sh` proves only that paths-ignore ⊆ the docs
  rules (over tracked files), not that the sets are equal as §4.1 requires. A later widening of
  `ci/docs-only-paths.txt` past `paths-ignore` would pass CI, and the only thing stopping it is
  the file's "no wider" comment. The sets are equal today. A possible fix: also assert that
  every tracked file `docs_path` accepts is matched by some paths-ignore pattern.

## Nits
None.
