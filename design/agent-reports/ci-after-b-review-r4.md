r4: 0C/0I/0M/0N

# L3 review r4: mnemonic-refugium PR #107 (`feat/ci-after-b`, head f82e05ef)

Reviewer: Opus, L3 independent whole-diff adversarial review, per
`ci-skip-constellation/briefs/l3-ab-R-r4.md`. Diff: `git diff
origin/master...f82e05ef96f686ea5ef2925d3d9b0127386e2e39`. Scratch:
`/scratch/code/shibboleth/review-ab-R-r4/` (a clone `base/` at the head,
mutation clones `m-P*/`, runners in `bin/`, outputs in `*.out`). The
worktree was not touched apart from this file.

**The one question.** No. Neither change, as folded, gives a wrong PASS
outside SPEC-after-b §6's accepted limits and the settled items.

From the r3 fold: 0 of 0 findings.

## Critical

None.

## Important

None.

## Minor

None.

## Nit

None.

## Checked, no finding

### 1. The pin

The row passes only when exactly two lines start with `paths-ignore:`
(after whitespace) and both equal the pin byte for byte. Mutations, each
committed in a scratch clone of the head and run with `bash
ci/run-decision-test.sh` (runner `bin/mut.sh`, outputs `P*.out`):

| # | mutation | row | GitHub | wrong PASS? |
| --- | --- | --- | --- | --- |
| P1 | `pull_request_target:` inserted between `pull_request:` and its list, so `pull_request` is bare | exit 0 | `pull_request` ignores nothing | no, see below |
| P2 | `pull_request: {paths-ignore: [design/x.md]}` (flow mapping, not counted), pin moved under `pull_request_target` | exit 0 | `pull_request` ignores `design/x.md` only | no, see below |
| P3 | as P2 but with a quoted key `"paths-ignore":` | exit 0 | as P2 | no, see below |
| P4 | CRLF line endings | exit 1 (pin FAIL, count FAIL, reverse FAIL) | n/a | no |
| P5 | trailing `# c` on the `pull_request` line | exit 1 (pin FAIL) | same list | no (false FAIL) |
| P6 | `paths: [src/**]` beside `paths-ignore` on `pull_request` | exit 0 | rejects the workflow: no CI run, so no checks, so `pr-merge-check` FAILs | no |

P1-P3 are the class r2 already checked ("Checked, no finding", the
`pull_request_target` and `run: |` cases), and I agree with its reasoning.
The pin is a literal string, so it still bounds `ci/docs-only-paths.txt` to
the two vetted patterns, wherever in `ci.yml` the pin line sits. The run
decision can then skip only for `design/agent-reports/**` and
`design/FOLLOWUPS.md`. The forward row and `ci/code-docs-check.sh` vet
those files as read by no code. The only effect of a narrowed `pull_request`
filter is that an all-docs PR starts CI. Today the run decision already
skips for those files whenever the PR diff holds code. P2 and P3 also need
a second, deliberately placed pin line. GitHub accepts `paths-ignore` only
under `push`, `pull_request` and `pull_request_target`, and it rejects a
duplicate key, so no other spelling is valid.

YAML anchors or aliases cannot narrow the list without dropping a pin line
(nkeys != 2). A block list adds a counted `paths-ignore:` line that is not
the pin. A tab indent passes the pin but fails `nflow` and empties
`ignores`.

Given the pinned list, the reverse row is exact. The pinned list is
`design/agent-reports/**` (bash `design/agent-reports/*`, whose `*` matches
`/` inside `[[ == ]]`) and the literal `design/FOLLOWUPS.md`. GitHub selects
the same set of paths, so a docs file outside it prints the FAIL. At the
head the row prints `ok`, 52/0 (`head.out`, the baseline the mutations
started from).

The comment's claim "the run decision skips only on pull_request" is true:
`ci/run-decision.sh` returns run=false only from `pr_synchronize`. Push,
`workflow_dispatch` and every other event run.

### 2. Step 4 (`take`)

- **Randomized oracle.** `bin/matchfuzz.py` runs the PR's own `check()`,
  extracted verbatim from the heredoc. It covers 4000 random `ci.yml` job
  sets (literal, templated, all-`.*` and duplicate names) against random
  all-SUCCESS rollups. Each case compares the number of `missing` problems
  with a brute-force maximum matching over the spec's candidate rule.
  Result: 0 mismatches (`matchfuzz.out`). So PASS holds exactly when every
  job gets a distinct qualifying element.
- **Why no other path exists.** Two jobs' candidate sets are either equal
  or disjoint. An element in both sets must equal both jobs' literal names,
  because each job's exclusion clause removes it otherwise. So the names are
  equal, and equal names give equal patterns and equal candidate sets. The
  matching therefore reduces to counting copies per name. A wrong PASS needs
  an element to qualify for a job it does not belong to. That happens only
  through the name collisions §6 item 5 accepts, through a second workflow
  named `CI` (`sab-r1-design`), or through an element whose job's own
  pattern does not match it: a reusable-workflow `caller / callee` or a
  nameless matrix leg `id (leg)`. In the last case the producing job is
  itself missing, so the result is FAIL. The only way around that needs two
  runs on one head (a `ci/**` head branch: push plus pull_request), the
  skipped shape satisfying the producer, an all-expression job name, and
  that job's own checks absent. That is four conditions together, none
  reachable from today's `ci.yml`.
- A regression of `take` toward first-fit gives false FAILs only, given
  the equal-or-disjoint property. Dropping `owner[k] = i` reverts to the
  pre-fold `any()`, which M18 catches.

### 3. Rest of the diff

- `pr-merge-check.sh` bash part: every failure path (`pr view` error, bad
  JSON, fetch error, Python exception) exits non-zero with no PASS line.
- PyYAML and GitHub disagree on duplicate keys, merge keys (`<<`) and
  1.1 booleans (`name: yes`). In each case either GitHub rejects the
  workflow (no checks, FAIL) or the script fails to parse (FAIL). None
  makes PyYAML see fewer jobs than GitHub runs.
- Step 6's `decided` requires a `run decision` SUCCESS, and any
  non-SUCCESS `run decision` element is itself a problem. The match is by
  workflow name, as spec'd (`sab-r1-design`).
- `pr-merge-check.test.sh`: a FAIL output never contains `PASS`, so the
  PASS rows (M1, M2, M19) cannot pass on a FAIL. M10, M13 and M15 reach
  their stated paths.
- gh's rollup page size (more than 100 contexts) cannot be reached with
  today's 8-9 checks.
- The agent-report files in the diff are docs only.

Not re-run (machine-checked by the controller, per the brief):
pr-merge-check 19/0, R2-R7, the spec gate and `ab-verify.sh`.
