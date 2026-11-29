fold r1: closed 3/3

# Fold r1: mr PR #111 + toolkit PR #116 (mr chapter lint in mr's CI)

Author: Sonnet 5.5, xhigh. Folds `whole-diff-ci-manual-mr-lint-r1.md` (0C/3I/0M/2N) per
Brian's 2026-10-27 ruling. Both PRs stay draft. No STOP.

- mr #111 (`ci/manual-mr-lint`): fold commit `f259e852` on `b22307c5`.
- toolkit #116 (`ci/manual-mr-bin`): fold commit `c83d115e` on `fd4383eb`.

## Findings

- **I-1 closed (mr).** `ci.yml` job `manual-mr`: the "Check out the toolkit at the
  pinned commit" step is replaced by "Check out toolkit master" (`ref: master`,
  `fetch-depth: 0`) and "The pin is a toolkit master commit; check it out" (the
  review's `run` block verbatim: `git rev-list --first-parent HEAD` to a file,
  `grep -qxF`, exit 1 with a message naming the sha, then `checkout --detach`). The
  job's header comment says the pin must be on toolkit master's first-parent history
  and that the toolkit PR merges first. `CLAUDE.md` bullet replaced with the review's
  text. `ci/toolkit-manual.rev` comment reworded as the review gave. The pin
  `4091d6f8` is unchanged: it is toolkit master's tip and on its first-parent history.
- **I-2 closed (mr).** `CLAUDE.md` and the `ci.yml` header comment state that printed
  text is not checked (toolkit FOLLOWUP `verify-examples-skips-mr`). Lint not widened.
  I did not touch the owning-phase heading of `verify-examples-skips-mr`: the review
  gives that to the controller.
- **I-3 closed (mr + toolkit).** `ci.yml` comment: "every documented flag defined"
  became "every flag in the first column of a verb section's flag table defined
  (flags in prose, synopses and examples are not checked)"; `CLAUDE.md` says the same.
  Toolkit `design/FOLLOWUPS.md` gained `manual-lint-flags-outside-tables` next to
  `verify-examples-skips-mr` (control b3 as reproduction, status `open`, owning phase
  none). The review drafted the slug `lint-usage-flags`; the brief's slug is used.
- **Nits (not fixed).** mr `design/FOLLOWUPS.md` gained
  `ci-manual-mr-lint-r1-deferred-nits` (`deferred-minor`, ownerless) listing N-1
  (`ci/self-hosted/README.md` l.64 and l.213) and N-2 (toolkit #116 `manual.yml`
  comment and the Surfaced line of `verify-examples-skips-mr`; merge #111 first).
- **PR descriptions.** Both already had a "Changes `.github/`" section naming the CI
  files; no fix needed there. I edited both bodies with `gh pr edit` so they stay
  true after the fold: #111 (master checkout, refusal rule, merge-first rule, what
  is not checked); #116 (one paragraph for the new FOLLOWUP).

## Gate (the job's `run` blocks extracted from the final `ci.yml` by PyYAML)

Harness `/scratch/cache/ci-manual-fold-scratch/run-job.sh`: fresh workspace, a
`--shared` clone of the toolkit with HEAD at master tip 4091d6f8 (the state the
"Check out toolkit master" step leaves), lint tools off PATH, `CARGO_TARGET_DIR=
/scratch/cache/ci-manual-fold-target`, `RUSTFLAGS=-D warnings`. Not run locally:
the `actions/checkout` inputs (CI ran them).

| Case | read-pin | pin-on-master | build | lint | result |
|---|---|---|---|---|---|
| pin 4091d6f8 (current) | 0 | 0 | 0 | 0 | `[lint] OK`, rc 0 |
| pin 897a1ce5ae097722dd27cc1ce88196d7e0e2985a (pre-fold, ancestor) | 0 | **1** | - | - | rc 1; message names the sha |
| pin fd4383eb9f0a5525b36b3304b6af37105c99cbc4 (#116 head, unmerged) | 0 | **1** | - | - | rc 1; message names the sha |
| pin 4091d6f8, scratch `45-mr.md` l.2696 `--template-preset` -> `--template-prest` | 0 | 0 | 0 | **1** | `FAIL: flag --template-prest is documented for 'mr units' ... the pinned binary does not define it` |

`ci/run-decision.sh` untouched, so `run-decision-test.sh` not run.

## CI (every job green; macOS skipped as normal)

- mr head `f259e852`:
  - push run https://github.com/bg002h/mnemonic-refugium/actions/runs/40616273765 success
  - pull_request run https://github.com/bg002h/mnemonic-refugium/actions/runs/40616279731 success
  - jobs in both: vendor, run decision, clippy, fmt, doc, `toolkit manual lint of the mr chapter` (all 4 new steps ran and passed on the runner: checkout master, pin-on-master, build, lint), test linux, test windows, regtest: success; test macos: skipped.
- toolkit head `c83d115e`: 16 runs (8 workflows x push and pull_request: manual,
  manual-gui, technical-manual, quickstart, examples, rust, release,
  sibling-pin-check) all success. Example:
  https://github.com/bg002h/mnemonic-toolkit/actions/runs/40616281229 (`manual`,
  pull_request) and https://github.com/bg002h/mnemonic-toolkit/actions/runs/40616278004
  (`manual`, push).

## Notes for the controller

- The brief's "mr: one fold commit; then your report alone" is followed. This report
  commit changes only `design/agent-reports/`, so CI's `decide` job skips the rest.
- `verify-examples-skips-mr` still reads "owning phase: none, ownerless residue"
  (review I-2 asks the controller to assign one).
- Merge order for these two PRs is still N-2's: #111 first (#116's comment and
  FOLLOWUPS wording are true only once #111 has merged). The new "toolkit PR
  first" rule is about PRs that change chapter text; #116 changes none, and #111
  keeps its pin at 4091d6f8, which is already on toolkit master.
