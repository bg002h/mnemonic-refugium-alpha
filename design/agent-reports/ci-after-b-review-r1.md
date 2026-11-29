r1: 0C/2I/5M/1N

# L3 review r1: mnemonic-refugium PR #107 (`feat/ci-after-b`, head e01fa82e)

Reviewer: Opus, L3 independent whole-diff adversarial review, per
`ci-skip-constellation/briefs/l3-ab-R-r1.md`. Diff: `git diff
origin/master...e01fa82e` (`ci/run-decision-test.sh` +22,
`scripts/pr-merge-check.sh` +216, `scripts/pr-merge-check.test.sh` +173, plus
one agent report). Scratch work: `/scratch/code/shibboleth/review-ab-R-r1/`
(clones of the worktree, so the read-only worktree gained no metadata).

**The one question.** Yes, both changes can give a wrong PASS, but neither
can from today's `ci.yml`. Each needs a state today's file or GitHub does
not produce, so both are graded Important, not Critical. I-1: the reverse
row passes a docs rule wider than `pull_request`'s `paths-ignore`, provided
the push list is wide enough. I-2: `pr-merge-check.sh` cannot report the
`test` matrix check missing, because `cargo test (macos)` always satisfies
its glob. Both were demonstrated by running them. Both fixes are small; the
I-2 fix was run against the suite.

## Important

### I-1. The reverse row takes the union of the push and pull_request lists, but the run decision acts only on pull_request

`ignores` (parsed by the earlier row, `run-decision-test.sh:263-264`) holds
the patterns of **both** `paths-ignore` lists. The new row counts a docs file
as ignored when **any** pattern matches. That union is right for the forward
row ("everything ignored anywhere is docs"). It is wrong for the reverse row.
`ci/run-decision.sh` skips only on `pull_request` `synchronize`, where GitHub
applies only the `pull_request` list. A docs file that only the `push` list
ignores still starts CI on a pull request, and the decision then skips the
gated jobs. This is the hazard SPEC-after-b §2.1 adds the row to prevent.
The nkeys/nflow check requires two one-line lists but not equal ones.

Run (`/scratch/code/shibboleth/review-ab-R-r1/ma`):
- Add `'design/notes/**'` to the **push** list only.
- Append `+ ^design/notes/` to `ci/docs-only-paths.txt`.
- Commit a tracked `design/notes/x.md`.

`bash ci/run-decision-test.sh` then exits 0 with both rows `ok`:

```
ok   ci.yml's paths-ignore (design/notes/** design/agent-reports/** design/FOLLOWUPS.md design/agent-reports/** design/FOLLOWUPS.md ) ignores only docs paths
ok   every tracked file ci/docs-only-paths.txt accepts is in ci.yml's paths-ignore
```

The docs rules are now wider than the pull_request `paths-ignore`, and the
row accepts them.

Likelihood test: condition (1) fails, because the gate passes instead of
refusing. So the finding is not a Minor. It needs one ordinary edit (a
pattern added to one list, which the existing shape check allows) plus the
rule widening the row exists to catch. Graded I rather than C because
today's two lists are identical, so nothing is mis-skipped until that edit
lands. The controller may regrade under the brief's "C = a wrong PASS".

**Fix.** Insert after the nkeys/nflow check, inside the same `if`, so a
mismatch fails:

```bash
nlists=$(grep '^ *paths-ignore: \[.*\]$' "$root/.github/workflows/ci.yml" | sed 's/^ *//' | sort -u | wc -l)
[ "$nlists" = 1 ] || { failed=$((failed + 1)); echo "FAIL ci.yml's push and pull_request paths-ignore lists differ" >&2; }
```

On this repo the command gives `1` on the base clone and `2` on the
mutation (run). Alternatively, build the reverse row's patterns from the
`pull_request` line alone. Add an R2-style run-not-committed mutation proof
using the steps above.

### I-2. Step 4's matrix glob is always satisfied by `cargo test (macos)`, so a missing `test` check passes

`expected_checks` turns `cargo test (${{ matrix.os }})` into the regex
`cargo\ test\ \(.*\)`. `test-macos`'s check, `cargo test (macos)`, fullmatches
it. That check is in every completed CI run, as SUCCESS when the Mac runs
and as SKIPPED otherwise (its `if:` still creates the check). So step 4 can
never report the main `test` matrix missing. SPEC.md §4.3 says "missing
check blocks the merge", and SPEC-after-b §2.2 step 4 / row M7 treat a
missing check as a case to catch.

Run: take the base fixture (PR #106) with the
`cargo test (${{ matrix.os }})` element removed, and the base `ci.yml`
fixture:

```
  CI/cargo test (macos)  SKIPPED  ok
  ...
pr-merge-check: PASS (#106 181ca674d56944c0c114877ffde6e8b140658bdc)
rc=0
```

Likelihood test: condition (1) fails (it prints PASS). Graded I, not C: no
known GitHub behaviour drops one created job's check from a completed
rollup while keeping its siblings. Within that case, though, step 4 cannot
fail for the main test job, so it is a check that cannot fail.

**Fix (run against the suite).** In step 4, a name that is another job's
literal (untemplated) expected name may not stand in for a glob:

```python
    # Step 4.
    literal = {nm for nm, _ in expected if "${{" not in nm}
    for name, rx in expected:
        if not any(
            e.get("workflowName") == "CI"
            and isinstance(e.get("name"), str)
            and rx.fullmatch(e["name"])
            and (e["name"] == name or e["name"] not in literal)
            for e in rollup
        ):
```

Results with the fix applied in a scratch clone:
- All 15 rows still pass, including M2 (`linux`/`windows` are not literal
  names).
- The case above becomes
  `problem: missing CI check 'cargo test (${{ matrix.os }})'`, exit 1.

Add the row **M16**: base with the `cargo test (${{ matrix.os }})` element
removed; exit 1; output contains
`problem: missing CI check 'cargo test (${{ matrix.os }})'`.

## Minor (one line each)

- **M-1** The reverse row treats a `paths-ignore` entry beginning with `!`
  as a literal, so its preceding pattern still counts as ignoring the file.
  The run: both lists given `'!design/agent-reports/keep.md'`, with
  `keep.md` tracked, and the row passes. Fix: fail any pattern outside the
  supported shapes (`^[^*?[!]+(/\*\*)?$`); that also closes `sab-r1-m3`.
  Minor because GitHub's `!` semantics inside `paths-ignore` are
  undocumented, and the entry falls outside the forward row's declared
  supported shapes.
- **M-2** Both real-repo rows pass vacuously when `git ls-files` fails or
  lists nothing. The run: the R2 mutation (`+ ^README\.md$`) in a
  `git archive` export exits 0 with both rows `ok`, though it fails
  correctly in the git clone. CI's decide job always has a `fetch-depth: 0`
  checkout, so local runs only. Fix: require `git ls-files` to succeed and
  list `design/FOLLOWUPS.md` before the rows.
- **M-3** No row covers `run decision` itself SKIPPED beside another
  SUCCESS `run decision` (the `e.get("name") == "run decision" or` clause).
  Removing the clause leaves 15/15 passing (mutation X1).
- **M-4** No row covers a step-3 fetch failure after a successful
  `pr view`. The stub's single `FAKE_RC` fails both calls, so M10 never
  reaches it. Ignoring `fetch_rc` leaves 15/15 passing (X2). It still fails
  closed through "cannot parse", since gh prints error JSON.
- **M-5** No row covers step 4's `workflowName == "CI"` filter. A
  same-named check from another workflow could satisfy "missing", and
  removing the filter leaves 15/15 passing (X3).

## Nit

- **N-1** The `headRefOid` 40-hex validation is untested: relaxing it to
  `.*` leaves 15/15 passing (X7). It fails closed downstream.

## Checked, no finding

- **Reverse row, untracked or future files.** A rule widened onto a path
  with no tracked file passes at the widening PR. It cannot reach a wrong
  merge, because the decide job runs `ci/run-decision-test.sh` on every
  run's merge tree. Any later PR that adds such a file fails `run decision`
  on every run of that PR. An add-then-delete inside one push leaves the
  code tree unchanged.
- **Reverse row, other cases.** Renames: `--no-renames` in the decision;
  the row reads the current tree. `-` rules: handled by `docs_path`. A bad
  rules file: `run=true` output, non-empty, so the row fails. Empty
  `ignores`: caught by nkeys.
- **`pr-merge-check.sh`, element states.**
  - Non-`COMPLETED` status, `null`/empty/`NEUTRAL`/`STALE`/
    `STARTUP_FAILURE`/`ACTION_REQUIRED` conclusions, StatusContexts and a
    missing `__typename` all reach a problem.
  - An internal Python error exits 1 with no PASS line.
  - A `null` rollup or malformed JSON is `cannot read PR`.
- **Duplicate names.** Duplicate check names where any copy is bad fail
  closed. A matrix leg missing while another leg is present is outside step
  4's per-job granularity (spec as written).
- **`test-macos` skipped by `MAC_RUNNER`** beside `run decision` SUCCESS
  passes, as SPEC.md §4.3's wording allows (`sab-r1-design`).
- **Mutation coverage of the spec rows.** Mutations X4, X5, X6, X8 and X9
  are caught by M3, M11, M12, M2 and M9 respectively. Every spec row M1-M15
  fails when its own target logic is removed.
