r2: 0C/2I/1M/1N

# L3 review r2: mnemonic-refugium PR #107 (`feat/ci-after-b`, head b45352c3)

Reviewer: Opus, L3 independent whole-diff adversarial review, per
`ci-skip-constellation/briefs/l3-ab-R-r2.md`. Diff: `git diff
origin/master...b45352c3`. Scratch: `/scratch/code/shibboleth/review-ab-R-r2/`
(clones of the worktree; the worktree itself was not touched apart from this
file).

**The one question.** Yes, both, though neither from today's files.

- **I-1.** The reverse row still accepts a docs rule wider than GitHub's
  `pull_request` `paths-ignore`. It reads GitHub patterns with bash glob
  rules, which are wider for `*` and blind to a leading `!`.
  - This re-grades the deferred minors `sab-r1-m3` and `ab-R-r1-m1` up to I.
  - One spelling edit to `ci.yml` is enough to reach it. Shown by running it.
- **I-2.** The I-2 fold is incomplete. A glob can still be satisfied by a
  check that belongs to another job whose name is also templated. Shown by
  running it against a hypothetical `ci.yml`.

The I-1 fold itself (lists identical after stripping leading spaces) is
sound for what it checks; see "Checked, no finding".

## Important

### I-1. The reverse row reads `*` and `!` the way bash does, not the way GitHub does

Re-grade of `sab-r1-m3` (single `*`) and `ab-R-r1-m1` (`!`). Both are
filed as deferred-minor, and the fold rewrote the comment block that covers
them.

The row maps `**` to `*` and tests `[[ $f == $p ]]`. GitHub's filter-pattern
cheat sheet (docs.github.com, workflow syntax, "Filter pattern cheat sheet")
says otherwise on three points:
- `*` "does not match the `/` character";
- `docs/*` is "All files within the root of the `docs` directory only";
- `!` "At the start of a pattern makes it negate previous positive
  patterns".

Bash's `*` in `[[ ]]` matches `/`, and the row takes `!` as a literal
character. So for these shapes bash reads the list as ignoring more than
GitHub does. The forward row's comment says this extra width is safe for
the forward direction, and it is. For the reverse direction it is the
unsafe one.

Runs (52 passed, 0 failed, exit 0, both real-repo rows `ok`):

1. **`star`**: `'design/agent-reports/**'` becomes
   `'design/agent-reports/*'` in both lists.
   - GitHub then stops ignoring the 57 tracked files under
     `design/agent-reports/*/*` (for example
     `design/agent-reports/journeys-r7/J1.md`).
   - `ci/docs-only-paths.txt` still accepts them, so CI starts for them and
     the decision can skip the gated jobs.
   - The row prints
     `ok   every tracked file ci/docs-only-paths.txt accepts is in ci.yml's paths-ignore`.
2. **`bang`**: `'!design/agent-reports/journeys-r7/J1.md'` is appended to
   both lists.
   - GitHub re-includes `J1.md`.
   - The rules still accept it, and the row prints `ok`.

The realistic way in is a single edit. A maintainer finds that a test reads
a file under an ignored directory, and narrows `paths-ignore` to stop
ignoring it, with `!file` or by turning `dir/**` into `dir/*`. They forget
to narrow `ci/docs-only-paths.txt`. The reverse row exists to catch exactly
that miss, and it passes. A later docs-only push that changes the file then
skips the tests that read it.

Likelihood test:
- Condition (1) fails: the gate passes instead of refusing.
- One ordinary edit reaches it.

So the grade is I, not Minor. It is not C because today's patterns are
both supported shapes. This is the same grading r1 gave its I-1.

**Fix (run).** Insert before `notignored=$(cd` in
`ci/run-decision-test.sh`. Mirror it in SPEC-after-b §2.1's code block, so
the spec gate's equality check holds.

```bash
# GitHub reads *, ?, +, [ and a leading ! differently from bash (its * stops
# at /; ! negates), so a pattern of any other shape could be read here as
# ignoring a file that GitHub does not ignore.
badshape=$(printf '%s\n' "${ignores[@]}" | grep -vE '^[^][*?+!]+(/\*\*)?$' || true)
if [ -n "$badshape" ]; then
  failed=$((failed + 1)); echo "FAIL ci.yml's paths-ignore has a pattern that is not a literal path or a literal directory followed by /**:" >&2; echo "$badshape" >&2
fi
```

Results:
- On the head: 52 passed, 0 failed, exit 0.
- On `star` and on `bang`: exit 1, with the new FAIL line naming the
  pattern.
- It also refuses an empty pattern and a `**` that is not the trailing
  `/**`.

Add `star` and `bang` as run-not-committed mutation proofs R4 and R5 next
to R2/R3. With this fix, `sab-r1-m3` and `ab-R-r1-m1` can be closed.

### I-2. Step 4 still lets one templated job's check satisfy another templated job's glob

The fold excludes only names that equal another job's *untemplated* name.
If `ci.yml` has two templated jobs and one job's expansions match the other
job's glob, the second job's check stands in for the first.

Example: a PR adds `msrv` with `name: cargo test (${{ matrix.os }}, msrv)`.
`cargo test (linux, msrv)` fullmatches `cargo test \(.*\)`.

Run in a scratch clone, with this extra row against the PR's script:
- `FAKE_CIYML` = base plus the `msrv` job.
- Rollup = base, with the `cargo test (${{ matrix.os }})` element replaced
  by a SUCCESS `cargo test (linux, msrv)`.

The output:

```
  CI/cargo test (linux, msrv)  SUCCESS  ok
pr-merge-check: PASS (#106 181ca674d56944c0c114877ffde6e8b140658bdc)
```

The `test` job has no check at all.

The script reads `ci.yml` from the PR head, so the PR that adds such a job
is the one being checked. The `test` check must also be absent while every
present check is complete. That is r1's I-2 precondition. It is reachable,
for example, while a job that `needs` the other is not yet created, if
GitHub creates check runs only when a job is queued (not verified).

Likelihood test:
- Condition (1) fails: it prints PASS.
- It needs a `ci.yml` change plus that state.

Graded I, consistent with r1's I-2. It is incomplete as folded, which the
brief allows to raise.

**Fix (run).** An element satisfies a job only when it is that job's exact
expected name, or when it matches no other job's pattern. This replaces
the `literal` set:

```python
    # Step 4. A check that another job's pattern also matches belongs to
    # that job unless it is this job's exact name, so it may not satisfy
    # this job's glob.
    for i, (name, rx) in enumerate(expected):
        others = [o for j, (_, o) in enumerate(expected) if j != i]
        if not any(
            e.get("workflowName") == "CI"
            and isinstance(e.get("name"), str)
            and rx.fullmatch(e["name"])
            and (e["name"] == name or not any(o.fullmatch(e["name"]) for o in others))
            for e in rollup
        ):
```

With it, the suite plus the extra row gives 17 passed, 0 failed:
- M16 still fails as wanted, because `cargo test (macos)` matches the
  literal job's pattern;
- M2 passes;
- the new row reports `problem: missing CI check 'cargo test (${{ matrix.os }})'`.

Add the row as M17. Reword SPEC-after-b §2.2 step 4's sentence to match:
"a `name` that another job's expected name (or glob) also matches belongs
to that job unless it equals this job's expected name".

## Minor (one line each)

- **M-1** Step 3 reads `ci.yml` at the PR head, but a `pull_request` run
  uses the test-merge commit's `ci.yml`. A job that master added after the
  PR branched is not expected, so it is not reported missing before its
  check exists. Conditions: master adds a job whose `needs` is not just
  `decide`, and the script runs in the window before that job's check is
  created. The spec binds step 3 as written, so this is filed for the spec.
  The master push run after the merge runs in full.

## Nit

- **N-1** The fold's `nlists=$(grep … | … | wc -l)` runs under
  `set -euo pipefail`. When no one-line list exists, it aborts the script
  without the summary line. It fails closed, and nkeys/nflow has already
  printed its FAIL.

## Re-grade of the deferred minors the fold touched

- `sab-r1-m3`: **now I**. Folded into I-1 above.
- `ab-R-r1-m1`: **now I**. Folded into I-1 above.
- `ab-R-r1-m2` (vacuous pass without `git ls-files`): **stays Minor**. The
  only gate that counts is CI's `decide` job, which runs the suite after
  `actions/checkout@v4` with `fetch-depth: 0`, so the empty listing cannot
  arise there. The false PASS is local only.
- `ab-R-r1-m5` (no row for step 4's `workflowName == "CI"` filter):
  **stays Minor**. The fold left the clause unchanged and it is correct;
  only a regression guard is missing. The fold's own clause is killed by
  rows: M16 kills the `not in literal` part, and M1 the `== name` part.

## Checked, no finding

- **I-1 fold: identical lines mean an identical union.** nkeys = nflow = 2
  plus `sort -u` = 1 means the two matched lines are byte-identical after
  their indentation. Their union is then the `pull_request` list.
  - Lines that compare equal cannot differ in meaning in YAML.
  - Quoting or spacing differences give a false FAIL only.
  - GitHub rejects a duplicate `paths-ignore` under one trigger.
  - Other ways to reach "2 lines, neither under `pull_request`": the
    `pull_request_target` trigger, or a `run: |` line that looks like a
    key. Both leave `pull_request` ignoring nothing, so every remaining
    docs file is still in a vetted ignore list, and no wrong skip follows.
  - The push list's two-dot and the pull_request list's three-dot diff
    bases do not affect the row, which reads only the patterns.
- **`pr-merge-check.sh` against §2.2, steps 1-7.** Each step matches the
  spec text, including the abort after step 3 and the problem texts.
  - Non-`CheckRun` elements fail before `decided` matters.
  - Every `run decision` element in the rollup must itself be SUCCESS, so
    a SKIPPED job from one CI run cannot borrow a success from another run
    on the same head while its own run's decision failed.
  - Same-workflow (not `CI`-only) `run decision` matching is the spec's
    step 6 (`sab-r1-design`).
- **Test rows.** M1-M16 each fail when their target logic is removed (r1's
  mutations, plus M16 against the pre-fold step 4, controller-verified).
  M16's want text survives the shell's `\$` quoting.
