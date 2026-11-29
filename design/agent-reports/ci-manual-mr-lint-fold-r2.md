fold r2: closed 1/1

# Fold r2: toolkit PR #116 lint.sh L195 (mr PR #111 unchanged), Sonnet xhigh

Brief `coordinator/briefs/ci-manual-mr-lint-fold-r2.md`; input review
`whole-diff-ci-manual-mr-lint-r2.md` (0C/1I), recommended route taken (fix the lint).
No STOP. No decision was left open by the review.

## What changed

Toolkit #116 (branch `ci/manual-mr-bin`, head `c83d115e` -> `52865b62`, one fold commit):
- `docs/manual/tests/lint.sh` l.195: `sed -n '/^Options:/,$p'` -> `sed -n '/^Options:/,/^$/p'`,
  as the review gives it. Nothing else in the lint changed (one-line diff).
- `ci/doc-flag-lint.test.sh`: three mr cases, G0 (unmutated manual passes step 4 against the
  mr stub, and fails if the lint skipped the mr lines), G1 (= control g1b: mr child drops
  `--letters`, chapter keeps it), G3 (= control g3: the chapter's `mr child` table gains
  `--root`). mr is private, so the toolkit's CI cannot build it: the cases run the lint with
  `MR_BIN` set to a stub `mr` the test builds. The stub's verbs are the mr lines of
  `cli-subcommands.list`; each verb's flags are the first-column flags of that verb's section
  in the pristine chapter (so the unmutated lint passes), and `mr --help` ends with eight
  wrapped lines that begin with a flag, as the real help does. The 12 existing cases run
  without `MR_BIN`, as before.
- mr #111 (branch `ci/manual-mr-lint`): no text change. The route's steps 3-4 are the pin bump
  (controller, after #116 merges) and leaving l.223 alone; #111's texts stay true as written.
  `ci/toolkit-manual.rev` NOT bumped (still `4091d6f8`).

## Gate (each run captured once to `/scratch/cache/ci-manual-fold2-scratch/`)

Siblings installed from the workflow's own tags into a scratch root (md 0.20.3, ms 0.20.1,
mk 0.13.0); mnemonic built from the #116 tree.
- RED, `doc-flag-lint.test.sh` against the OLD l.195: G0 ok, G1 FAIL, G3 FAIL; `13 passed, 2 failed`, rc=1.
- GREEN, same script with the fix: `15 passed, 0 failed`, rc=0.
- `ci/doc-gate-guard.test.sh`: `158 passed, 0 failed`, rc=0. The guard with the workflow's
  `--book`/`--also`: `relevant=true`.
- `make audit` (all chapters; lint 7/7 `[lint] OK`, verify-examples 62 transcripts, anchor-check
  9 danglers = baseline): rc=0. The mr lines were skipped with the WARN (no `MR_BIN`), as in CI.
- `make pdf`, `make html` (forced rebuild), `make anchor-check`: rc=0.
- Sibling global sets, old sed vs new sed, `cmp` rc=0 (byte-identical): mnemonic
  (`--allow-argv-secret --help --no-auto-repair --version`), md, ms, mk (`--help --version`
  each). Only mr differs, 11 names -> 3 (`--help --network --version`), which is the fix.
- `manual-mr` job's run blocks (extracted from f6da3f0b's ci.yml), local, mr built at f6da3f0b
  against the #116 head `52865b62`; skipped: the pin-on-master step only (cannot pass before
  the merge):
  - base: read-pin rc=0, build rc=0, lint rc=0, `[lint] OK`.
  - g1b (`mr child --letters` removed from mr): lint rc=1, `FAIL: flag --letters is documented
    for 'mr child' in 45-mr.md but the pinned binary does not define it`.
  - g3 (chapter `mr child` table gains `--root`): lint rc=1, `FAIL: flag --root is documented
    for 'mr child' ... does not define it`.

## CI (all green)

Toolkit #116 head `52865b62`, 16 workflow runs (8 push, 8 pull_request), none red:
- manual (PR): https://github.com/bg002h/mnemonic-toolkit/actions/runs/40620564894 success
  (steps `Audit manual` and `Mutation-test the flag lint` ran and passed)
- rust: https://github.com/bg002h/mnemonic-toolkit/actions/runs/40620564662 success
- release: https://github.com/bg002h/mnemonic-toolkit/actions/runs/40620564865 success
- manual-gui, technical-manual, examples, quickstart, sibling-pin-check: success
  (runs 40620564745, 40620564867, 40620564807, 40620564660, 40620564786); the push-event runs
  (40620559568 manual, 40620559623 rust, 40620559617 release, ...) are success too.

mr #111 (branch `ci/manual-mr-lint`): no code or CI change, so no mr job reruns. The last run
that executed `manual-mr` is f259e852 (success); the heads after it (a0b23be0, f6da3f0b) are
docs-only and ran `run decision` only (heavy jobs skipped, run
https://github.com/bg002h/mnemonic-refugium/actions/runs/40619282973 success). This report's
commit is docs-only too.

## For the controller

- Merge #116 first, then set `ci/toolkit-manual.rev` in #111 to the toolkit master merge commit
  (or later). Until then #111's job runs on the old pin `4091d6f8` and does not contain this fix.
- The review's ungraded design concern (no text names the local `make -C docs/manual lint
  MR_BIN=...` run) is untouched.
- Neither PR was marked ready.
