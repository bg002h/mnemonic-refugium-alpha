r1: 0C/3I/0M/2N

# Whole-diff adversarial review r1: mr PR #111 + toolkit PR #116 (mr chapter lint in mr's CI)

Independent, read-only review (brief `coordinator/briefs/review-ci-manual-mr-lint-r1.md`)
of mr 6b210222...bf1023a1 (code 63efdab6) and toolkit 4091d6f8...fd4383eb.
Authors: Sonnet xhigh. Nothing tracked was edited. Scratch:
`/scratch/cache/review-ci-manual-scratch/`; builds `/scratch/cache/review-ci-manual-target{,/b,/b3,/c}`.

## The one question, answered

- **Flags and verbs, pinned chapter: red, as wanted** (a misspelled table flag,
  a flag dropped from `mr`, a new verb unlisted or without a section, an empty
  `MR_BIN`: controls a, b, c, c2, e). **Exception:** a dropped or renamed flag
  stays green while the chapter still prints it outside a flag table (b2, b3;
  I-3).
- **Printed text: never red** (control d; I-2).
- **False green from the job itself:** its green is true for the pinned commit,
  but the pin may be a toolkit commit master does not publish as is (pre-fold or
  unmerged); the published chapter is then linted by no CI (I-1).
- **Second question: yes**; #116 leaves the toolkit `manual` job identical (check 5).

## Machine checks: the job's own `run` blocks

`run-job.sh` extracts `jobs.manual-mr.steps` from the PR's `ci.yml` (PyYAML) and
runs the pin and lint steps under `bash -e`: `RUNNER_TEMP`/`GITHUB_OUTPUT` in
scratch, `CARGO_TARGET_DIR` = the variant's, markdownlint-cli2/cspell/lychee off
`PATH` (as on the VM), workspace = `ci/toolkit-manual.rev` + `git archive` of
toolkit 4091d6f8 as `toolkit/`. Each `mr` built with the job's
`cargo build --locked --bin mr` under `RUSTFLAGS=-D warnings`.

| Control | Change | Exit | Output |
|---|---|---|---|
| base | none | 0 | `[lint] OK` |
| (a) | `mr units` table row `--template-preset` -> `--template-prest` (l.2696) | 1 | `FAIL: flag --template-prest is documented for 'mr units' ... the pinned binary does not define it` |
| (b) | `units --shape` deleted from mr | 1 | `FAIL: flag --shape is documented for 'mr units' ... does not define it` |
| (b2) | (b) plus its table row deleted; the prose at l.2678-2682 still documents `--shape` | **0** | `[lint] OK` |
| (b3) | mr renames units `--template-preset` to `--preset`; only the table row is updated | **0** | `[lint] OK`. The synopsis l.2688 `mr units [OPTIONS] --template-preset <name>`, run on that mr, exits 2 (`unexpected argument '--template-preset'`) |
| (c) | new verb `Frobnicate` in mr | 1 | ``FAIL: `mr frobnicate` is a subcommand of the pinned binary but is missing from cli-subcommands.list`` |
| (c2) | (c) plus `mr frobnicate` listed, with no section | 1 | ``FAIL: `mr frobnicate` has no section in 45-mr.md`` |
| (d) | `mr export` worked-example output line l.4957 reworded | **0** | `[lint] OK` |
| (e) | lint.sh with the cut list and `MR_BIN=` | 1 | `WARN: MR_BIN unset`, then `FAIL: no subcommands enumerated` |

Also: `eval true --help` prints 0 bytes (bash 5.3). `git fetch --depth=1
<toolkit> fd4383eb` (#116 head, not on master) returns a `commit`. `docs_path`
classes `crates/mr-cli/src/main.rs`, `build.rs`, `Cargo.toml`, `Cargo.lock`,
`vendor/...`, `rust-toolchain.toml`, `ci/toolkit-manual.rev`, `ci.yml` as
"runs". Prototype `scan-usages.py` (every `mr <verb> ... --flag` in 45-mr.md
against that verb's `--help`): 298 usages, 0 stale at 63efdab6; flags l.2688 on b3.

## Builder choices graded

1. **`true` for the siblings: sound.** No check on lint.sh's `mr` path reads
   another binary: steps 1-3 call tools; in step 4 `leaves <x> true` adds no
   verbs and the cut list (14 `mr` lines) makes both completeness directions
   `mr`-only; the per-line loop, `GLOBALS`/`PINNED` and the reverse check run
   only for `bin=mr`; steps 5-7 call no binary. With `mr` skipped the lint
   fails (e), so `true` cannot make a check pass.
2. **Full checkout: no finding** (matters only where lychee is installed).
3. **FOLLOWUPS edit true** (`verify-examples.sh` and the Makefile target name
   four `*_BIN`; no `mr` transcript among 128). README edit incomplete (N-1).
4. Not graded.

## Mandatory checks

1. **Negative controls:** a, b, c, c2, e red; b2, b3, d green (I-3, I-2).
2. **Pinning:** a full sha in `ci/toolkit-manual.rev`, read at run time, 40-hex
   enforced; the pin cannot drift, toolkit master can drift from it. Lockstep
   path to green exists (pin the toolkit PR's head; checkout fetches any sha
   GitHub holds). Documented only partly: nothing on merge order or on toolkit
   folds after the pin (I-1).
3. **Triggering: no finding.** `decide` skips only when every commit touches
   `^design/agent-reports/` or `^design/FOLLOWUPS\.md$` and BEFORE's run
   passed; a failed `decide` leaves `run` empty, so the job runs;
   `scripts/pr-merge-check.sh` reads job names from the head `ci.yml`, so
   `manual-mr` gates merge unwired; with a sha pin a docs-only skip hides nothing.
4. **Runner hygiene: no finding.** Per-instance `CARGO_TARGET_DIR` (README §2
   step 6), one job at a time; `mr` rebuilt from this checkout just before the
   lint, and checkout re-stamps every changed file, so `debug/mr` cannot be
   another tree's; no cargo `[features]`; `toolkit/` removed by the main
   checkout's `git clean -ffdx`; lint inputs in a fresh `mktemp -d`.
5. **Toolkit #116: no finding beyond N-2.** `manual.yml` differs from 4091d6f8
   by one comment line (every step, `if` and guard unchanged); other workflows'
   `manual.yml:` citations (79, 92-96, 147-168, 156-161) precede the insertion
   after l.168; `manual.yml` is in neither `shared-ci.sha256` nor `shared-drift.sh`.
6. **PR bodies:** both have "Changes `.github/`", both draft; #111 names the pin
   and links #116.

## Findings

### I-1 [PR]: the pin is not tied to a published toolkit state; the shipped chapter can go unlinted with both CIs green

**Location:** the `manual-mr` step "Check out the toolkit at the pinned
commit", the `CLAUDE.md` bullet, and the comment in `ci/toolkit-manual.rev`.

**Scenario (the documented path).** mr PR X changes a flag; toolkit PR Y
updates 45-mr.md; X pins Y's head c1 ("the toolkit commit holding the matching
manual change") and `manual-mr` is green. Y then takes a review fold c2 touching
45-mr.md and merges with it. Nothing asks X to re-pin (and RULES forbid adding a
commit to X once offered), so X merges pinned to c1. Toolkit master publishes
c2's chapter; the toolkit `manual` job skips `mr` and mr CI never sees c2. If
the fold breaks a flag or verb, every CI stays green. If Y is closed unmerged,
X keeps passing (GitHub still serves the sha).

**Precedent:** 4 of the last 6 toolkit mr-chapter PRs had 2+ chapter commits
(#106, #107, #110, #111). #111's first commit 897a1ce5 ("manual: mr create
--no-other-retired-cards") is exactly what the rule pins; its fold changed the
chapter again (+7/-1). 897a1ce5 is an ancestor of master, so an ancestor check
would still accept it. Not Minor: nothing fails closed.

**Fix in `ci.yml`.** Replace the "Check out the toolkit at the pinned commit"
step with:

```yaml
      # Full history of toolkit master, so the pin can be checked against it.
      - name: Check out toolkit master
        uses: actions/checkout@v4
        with:
          repository: bg002h/mnemonic-toolkit
          ref: master
          fetch-depth: 0
          path: toolkit
          persist-credentials: false
      # The pin must be a state toolkit master published (a commit on its
      # first-parent line), so the chapter linted is the one the toolkit
      # shipped, review folds included. rev-list goes to a file: a
      # `| grep -q` SIGPIPEs under pipefail (lint.sh's own note).
      - name: The pin is a toolkit master commit; check it out
        env:
          PIN: ${{ steps.rev.outputs.sha }}
        run: |
          set -euo pipefail
          fp="$RUNNER_TEMP/toolkit-first-parent.txt"
          git -C toolkit rev-list --first-parent HEAD > "$fp"
          if ! grep -qxF -- "$PIN" "$fp"; then
            echo "ci/toolkit-manual.rev ($PIN) is not on toolkit master's first-parent history: merge the toolkit manual PR first, then pin toolkit master (its merge commit or later)" >&2
            exit 1
          fi
          git -C toolkit checkout -q --detach "$PIN"
```

Run locally (the `run` block, on a `--shared` clone of the toolkit, HEAD =
master 4091d6f8; the `actions/checkout` inputs were not run): pin 4091d6f8 rc 0
(HEAD moves to it); 897a1ce5 (pre-fold, an ancestor) rc 1 and fd4383eb
(unmerged) rc 1, both with the message above.

**Fix in `CLAUDE.md`.** Replace the added bullet with:

> - A PR that changes `mr` flags or printed text also bumps the one-line pin
>   `ci/toolkit-manual.rev`. Merge the toolkit PR holding the matching manual
>   change first, then set the pin to toolkit `master` (that merge commit or
>   later) before the mr PR is offered for merge. CI's `manual-mr` job refuses
>   a pin that is not on toolkit master's first-parent history, and lints that
>   commit's `45-mr.md` and the `mr` lines of `cli-subcommands.list` against
>   the `mr` the PR builds. It checks verbs and flag-table flags only, not
>   printed text (toolkit FOLLOWUPS `verify-examples-skips-mr`) and not flags
>   in synopses or examples.

**Fix in the rev file and job comment.** In `ci/toolkit-manual.rev`'s comment:
"Toolkit commit" -> "Toolkit master commit (on master's first-parent history)",
and "bumps this line to the toolkit commit holding the matching manual change"
-> "merges its toolkit manual PR first, then bumps this line to toolkit master".
In the job's header comment, after "pinned in ci/toolkit-manual.rev", add
", which must be on toolkit master's first-parent history".

### I-2 [pre-existing; tracked as toolkit `verify-examples-skips-mr`]: no CI checks printed-text lockstep

**Location:** lint.sh's scope (verbs and flags only), and the PR's `CLAUDE.md`
bullet, which implies printed text is covered.

**Scenario.** An mr PR rewords a line `mr` prints that 45-mr.md quotes (the
`mr export` worked example from l.4952, refusal texts, the `after_help`
procedure list). Control (d) stays green. The one question asks about exactly this, and RULES
makes printed text lockstep. The gap was not opened by these PRs. It is filed,
but as "owning phase: none, ownerless residue", so it batches to the end
indefinitely.

**Fix in these PRs.** The I-1 `CLAUDE.md` text (it says printed text is not
linted), and add to the `manual-mr` header comment: "It does not check printed
text: a change to what `mr` prints is not caught (toolkit FOLLOWUPS
`verify-examples-skips-mr`)."

**Fix for the gap.** The controller assigns `verify-examples-skips-mr` an
owning phase, replacing "owning phase: none, ownerless residue" in its
heading.

### I-3 [pre-existing lint scope; PR comment overstates it]: a flag that mr drops or renames stays green while the chapter still prints it outside a flag table

**Location:**

- toolkit `docs/manual/tests/lint.sh` step 4: the reverse check reads only the
  first column of `| `--flag` |` rows;
- the PR's `ci.yml` comment, "every documented flag defined".

**Scenario (b3).** mr renames `units --template-preset` to `--preset`; the
toolkit PR updates the table row only; forward (`--preset` is in the section)
and reverse (the row's flag is defined) both pass; `manual-mr` exits 0. But the chapter still prints the synopsis `mr units [OPTIONS]
--template-preset <name>` (l.2688), and it exits 2 as printed. The prose at
l.2673 is stale too. RULES: "a printed command that fails, stays C or I however
rare". Control b2 shows the same for a dropped flag. There is no live instance
today: 0 stale among 298 usages.

**Fix in the PR's `ci.yml` comment.** Replace "every documented flag defined"
with "every flag in the first column of a verb section's flag table defined
(flags in prose, synopses and examples are not checked)".

**Fix in toolkit `design/FOLLOWUPS.md`.** New entry, owning phase picked by the
controller:

> ### `lint-usage-flags` — flag-coverage's reverse check reads only flag-table first columns
>
> - **Surfaced:** 2026-10-27, review whole-diff-ci-manual-mr-lint-r1. Control
>   b3: `mr units --template-preset` renamed, table row updated, synopsis
>   `mr units [OPTIONS] --template-preset <name>` left; lint green; the
>   synopsis exits 2.
> - **Where:** `docs/manual/tests/lint.sh` step 4, reverse direction.
> - **What:** a removed or renamed flag stays green wherever a chapter prints
>   it outside a flag table. Fix: for every `<bin> <verb>` invocation in a
>   code span or fenced line, each `--flag` after it on that span or line must
>   be defined by that verb's `--help` or be a global option. A prototype
>   (`/scratch/cache/review-ci-manual-scratch/scan-usages.py`) checked 298
>   usages in 45-mr.md at mr 63efdab6, gave 0 false positives, and caught b3.
> - **Status:** `open`

## Nits

**N-1 [PR]:** `ci/self-hosted/README.md` l.64 "the Linux runner takes six jobs
per push" is now seven with `manual-mr`; l.213 "seven jobs, or eight" was already
low and is now 9 or 10 counting `decide`.

**N-2 [PR, #116]: merge order.** #116's `manual.yml` comment ("its chapter is
linted by mnemonic-refugium's CI (job `manual-mr`)") and its FOLLOWUPS Surfaced
line are true only once mr #111 has merged. Merge #111 first.

## Design concern (ungraded)

Toolkit-only edits to 45-mr.md after the pin, such as toolkit #108, are linted
by no one until the next pin bump, which then fails an unrelated mr PR. A
scheduled mr workflow that lints toolkit master against mr master, in its own
concurrency group, would surface them within a day. `manual-mr` also has no
self-test of its own, and the toolkit's `doc-flag-lint.test.sh` has no `mr`
case.
