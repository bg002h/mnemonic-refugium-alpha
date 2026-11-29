r3: 0C/2I/0M/0N

# L3 review r3: mnemonic-refugium PR #107 (`feat/ci-after-b`, head 88dd7ca2)

Reviewer: Opus, L3 independent whole-diff adversarial review, per
`ci-skip-constellation/briefs/l3-ab-R-r3.md`. Diff: `git diff
origin/master...88dd7ca2d999d23e40d8d69ab10bbcbf3b3fe2df`. Scratch:
`/scratch/code/shibboleth/review-ab-R-r3/`, which holds local clones of the
worktree. The worktree was not touched apart from this file. Scripts are in
`review-ab-R-r3/bin/` and run outputs in `review-ab-R-r3/*.out`.

**The one question.** Yes, both changes can, though neither can from
today's files.

- **I-1.** The r2 `badshape` fix is incomplete. A list item can pass the
  shape regex and still be read by bash as ignoring more than GitHub
  ignores. This happens in two ways: a quoted item that holds a comma, and
  a bash extglob `@(…)`. Both were shown by running them.
- **I-2.** Step 4 lets one rollup element satisfy two jobs. Two jobs with
  the same expected name are therefore satisfied by one check. Shown by
  running it.

From the r2 fold: 1 of 2 (I-1, an incomplete r2 I-1 fix). I-2 predates the
r2 fold: the pre-fold `any(...)` had the same gap, and the fold kept it.

## Important

### I-1. `badshape` checks the items after the comma split and the quote stripping, and its denylist misses bash's extglob

`ignores` is built by splitting the flow list on `,` and then stripping at
most one quote from each end. `badshape` then tests those pieces against a
denylist, `^[^][*?+!]+(/\*\*)?$`. Two shapes get through it.

GitHub's "Filter pattern cheat sheet" lists `*`, `**`, `?`, `+`, `[]` and
a leading `!` as special. It does not list `@`, `(`, `)`, `|` or `,` (I
checked the docs.github.com workflow-syntax page).

1. **A comma inside a quoted item.**
   - Mutation: both lists become
     `['design/agent-reports/**, design/FOLLOWUPS.md']`, two items merged
     into one quoted string. This is a one-edit slip.
   - GitHub reads this as one pattern, which ends in the literal text
     `, design/FOLLOWUPS.md`. It ignores no tracked file.
   - The row splits it into `design/agent-reports/**` and
     `design/FOLLOWUPS.md`, and each piece passes `badshape`.
   - Run (`review-ab-R-r3/comma2.out`): exit 0, 52 passed, 0 failed. It
     prints `ok   every tracked file ci/docs-only-paths.txt accepts is in
     ci.yml's paths-ignore`.
2. **Extglob.**
   - Inside `[[ == ]]`, bash matches as if `extglob` were on. I checked
     this on bash 5.3.15: `[[ design/agent-reports/x.md == design/@(agent-reports|notes)/* ]]`
     is true.
   - `@`, `(` and `|` are not in the denylist.
   - Mutation: both lists become
     `['design/@(agent-reports)/**', 'design/@(FOLLOWUPS.md)']`. GitHub
     reads these literally, so it ignores nothing.
   - Run (`review-ab-R-r3/extglob2.out`): exit 0, 52 passed, 0 failed, with
     the reverse row `ok`.

In both cases GitHub's `pull_request` filter ignores nothing. CI therefore
starts for every docs-only push. `ci/docs-only-paths.txt` still accepts
those files, so the run decision skips the gated jobs for a change to a
file that CI does start for. That is the hazard §2.1 says the row exists to
stop, and the row prints `ok`.

Likelihood test:
- Condition (1) fails: the row passes instead of refusing.
- One edit reaches case 1.

So the grade is I. It is not C, because today's lists are well-formed.

The realistic narrowing spellings (`*`, `!`) are now blocked, and so are
`?`, `+` and `[]`. So in practice the files that skip are still ones the
maintainer calls docs. The row's own claim is false all the same, and the
brief asks exactly this.

**Fix (run).** Check each item as written, from the raw `ci.yml` line,
before the quotes are stripped. Use an allowlist instead of a denylist.
This replaces the comment and the `badshape=` line. The `if` that follows
is unchanged.

```bash
# GitHub reads *, ?, +, [ and a leading ! differently from bash (its * stops
# at /; ! negates), and bash's [[ == ]] also reads @(a|b) and \, so a
# pattern of any other shape could be read here as ignoring a file that
# GitHub does not ignore. The shape is checked on each item as written, before
# the split on , and the quote stripping above: a quoted item that holds a
# comma is one pattern to GitHub but two here.
badshape=$(sed -n "s/^ *paths-ignore: \[\(.*\)\]$/\1/p" "$root/.github/workflows/ci.yml" | tr ',' '\n' |
  grep -vE "^ *('[A-Za-z0-9._/-]+(/\*\*)?'|\"[A-Za-z0-9._/-]+(/\*\*)?\"|[A-Za-z0-9._/-]+(/\*\*)?) *\$" || true)
```

The patch is at `review-ab-R-r3/fix.patch`, and the runner is
`review-ab-R-r3/bin/run2.sh`. Results with the patch applied:

- head: 52 passed, 0 failed, exit 0;
- comma, extglob, R4 (`dir/*`) and R5 (`!file`): each exits 1 with the
  `not a literal path …` FAIL line naming the item;
- a plain `[design/agent-reports/**, design/FOLLOWUPS.md]` and a
  double-quoted list still pass (52/0).

The FAIL output now prints the raw items, quotes included, for example
`'design/agent-reports/*'`. R4's and R5's expected texts are still
substrings of it.

Three other edits go with the fix:
- Mirror the change in SPEC-after-b §2.1's code block and in the
  reference, or the spec gate's equality check fails.
- Add mutation rows R6 (comma) and R7 (extglob), run but not committed.
- Correct the FAIL message's "not a literal path" text, which now also
  covers quoting. Optional.

### I-2. Step 4 lets one check satisfy two jobs, so two jobs with the same name need only one check

Step 4 asks, for each job separately, whether *any* element qualifies.
Nothing stops the same element from counting for two jobs. When two jobs
have the same expected name, each one's exact-name clause accepts the same
check.

Reproduction: the scratch rows M18 and M19, appended to
`scripts/pr-merge-check.test.sh` in a clone (`review-ab-R-r3/bin/m18.sh`).

- M18: `FAKE_CIYML` is the base plus `fmt-extra: {name: cargo fmt}`, and
  the rollup is the base, which has one `cargo fmt` check. Against the PR
  head it prints `pr-merge-check: PASS (#106 181ca674…)`. `fmt-extra` has
  no check, which §4.3 calls missing.
- M19: the same, plus a second `cargo fmt` element. It passes on both the
  head and the fix. This is the control row.

The case is reached when a PR copies a job block and forgets to rename it.
The script reads the PR head's `ci.yml`, so the PR that adds the duplicate
is the one being checked. The copy's check must also be absent while every
present check is complete, which is r1's and r2's I-2 precondition.

Likelihood test:
- Condition (1) fails: it prints PASS.
- It needs a `ci.yml` change plus that state.

Graded I, the same grade r1 and r2 gave the same precondition.

**Fix (run).** Give each job its own element with a bipartite matching.
Two same-named jobs then need two checks. A templated job still needs only
one leg (M2), and the per-job granularity r1 accepted is kept. This
replaces step 4's loop:

```python
    # Step 4. A check that another job's pattern also matches belongs to
    # that job unless it is this job's exact name, so it may not satisfy
    # this job's glob. Each job needs a check of its own: one check cannot
    # satisfy two jobs (two jobs with the same name need two checks).
    cands = []
    for i, (name, rx) in enumerate(expected):
        others = [o for j, (_, o) in enumerate(expected) if j != i]
        cands.append([
            k for k, e in enumerate(rollup)
            if e.get("workflowName") == "CI"
            and isinstance(e.get("name"), str)
            and rx.fullmatch(e["name"])
            and (e["name"] == name or not any(o.fullmatch(e["name"]) for o in others))
        ])
    owner = {}

    def take(i, seen):
        for k in cands[i]:
            if k not in seen:
                seen.add(k)
                if k not in owner or take(owner[k], seen):
                    owner[k] = i
                    return True
        return False

    for i, (name, _) in enumerate(expected):
        if not take(i, set()):
            problems.append("missing CI check '%s'" % name)
```

The patch is at `review-ab-R-r3/step4fix.patch`. With it, M1-M17 plus M18
and M19 give 19 passed, 0 failed (`review-ab-R-r3/mc-fix.out`). Further
edits:
- Add M18 as a committed row.
- Add a step 4 sentence to SPEC-after-b §2.2: "each job needs a rollup
  element of its own; one element satisfies at most one job".

**A residue the fix cannot close (record in §6).** A matrix leg whose
expanded name equals another job's literal name is indistinguishable by
name. For example, an `os: macos` leg added to `test` gives a check named
`cargo test (macos)`, the same as `test-macos`'s. That leg's check then
satisfies `test-macos`. Today's matrix is `linux` and `windows`, so this
cannot happen today. Closing it would need job identity, which the rollup
names do not carry. I propose adding it to §6 item 5 as an accepted limit
next to `ab-R-f2-falsefail`.

## Minor

None.

## Nit

None.

## Checked, no finding

- **Other `badshape` escapes.**
  - `\`: GitHub and bash both read it as an escape. A false-PASS spelling
    (`agent-reports\x`) failed the reverse row (`bslash.out`).
  - `{a,b}`: brace expansion does not run inside `[[ ]]`, and the comma
    split breaks the item into pieces that match nothing. Fails closed.
  - A trailing `/`, a leading `./`, and a bare directory without `/**`
    match no file in either reading.
  - YAML `''` and double-quoted escapes only narrow bash's reading, so
    they give a false FAIL.
  - Under the fix, all of these fall outside the allowlist.
- **Step 4, other rollups.**
  - A `.*` name (`${{ matrix.name }}`) can take an element that no other
    pattern matches, such as a reusable workflow's `caller / callee` or a
    nameless matrix job's `id (leg)`. But the job that produced that
    element then fails as missing, because its own pattern does not match
    its check. Fails closed.
  - A second workflow also named `CI` is the workflow-name identity class
    already filed as `sab-r1-design`.
  - Every element is still vetted by step 6, whichever job it satisfies.
- **Today's files.**
  - Head suites: run-decision 52/0 (`head.out`), pr-merge-check 17/0
    within the 19-row run.
  - No duplicate job names, and no matrix leg collides with a literal
    name.
  - `test-macos` SKIPPED by `MAC_RUNNER` is settled (`sab-r1-design`).
