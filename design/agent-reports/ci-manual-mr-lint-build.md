# ci-manual-mr-lint build report

Brief: `coordinator/briefs/ci-mr-manual-lint.md` (supersedes
`ci-manual-mr-bin`). Implementer run. Outcome: both PRs are draft and green;
no STOP.

- mnemonic-refugium PR #111, branch `ci/manual-mr-lint`, worktree
  `/scratch/code/shibboleth/mr-ci-manual-lint`, CI head
  `63efdab658b9ed667de8b587a63c63536199ef9b`.
- mnemonic-toolkit PR #116, branch `ci/manual-mr-bin`, worktree
  `/scratch/code/shibboleth/mt-ci-mr-bin`, head
  `fd4383eb9f0a5525b36b3304b6af37105c99cbc4`.

## What changed

### mnemonic-refugium (PR #111, one commit `63efdab6`, plus this report)

- `ci/toolkit-manual.rev` (new): a comment line, then the pinned toolkit sha
  `4091d6f86178a3168a3738749b35aa7d94f44d4d` (toolkit `origin/master` on
  2026-10-27, re-fetched before writing). The job reads the one non-comment
  line and refuses anything but a 40-hex sha. The comment says a PR that
  changes `mr` flags or printed text bumps the pin (the lockstep rule).
- `.github/workflows/ci.yml`: new job `manual-mr` (name "toolkit manual lint
  of the mr chapter"). Same `needs: decide`, same `if`, same `runs-on`
  selection (`inputs.runners`), same checkout, `dtolnay/rust-toolchain@1.85.0`
  and hosted-only `Swatinem/rust-cache@v2` as the other jobs. Steps: read the
  pin; `actions/checkout@v4` of `bg002h/mnemonic-toolkit` at that sha into
  `toolkit/` (full tree, `persist-credentials: false`);
  `cargo build --locked --bin mr` (debug); then the lint step (below).
  `ci/shared-ci.sha256` covers only the code-docs check scripts, not `ci.yml`,
  so no recorded hash changed. `ci/toolkit-manual.rev` is not a docs path
  (`ci/docs-only-paths.txt`), so a change to it runs CI.
- `CLAUDE.md`: one bullet next to the lockstep rule naming the pin.
- `ci/self-hosted/README.md`: `manual-mr` added to the Linux runner's job list
  (not in the brief; the table would otherwise be wrong).
- PR #111's body says it changes `.github/`, names the toolkit pin and links
  toolkit #116.

The lint step (run block of `ci.yml`, run as `bash -e`):

```
set -euo pipefail
mr_bin="${CARGO_TARGET_DIR:-$PWD/target}/debug/mr"; test -x "$mr_bin"
manual="$PWD/toolkit/docs/manual"
tests=$(mktemp -d "$RUNNER_TEMP/manual-mr-tests.XXXXXX"); log="$tests/lint.log"
cp -R "$manual/tests/." "$tests/"
grep -E '^mr( |$)' "$manual/tests/cli-subcommands.list" > "$tests/cli-subcommands.list"
bash "$manual/tests/lint.sh" SRC_DIR="$manual/src" TESTS_DIR="$tests" \
  MNEMONIC_BIN=true MD_BIN=true MS_BIN=true MK_BIN=true MR_BIN="$mr_bin" 2>&1 | tee "$log"
grep -q 'MR_BIN unset' "$log" && exit 1
```

### mnemonic-toolkit (PR #116, one new commit `fd4383eb`)

- `.github/workflows/manual.yml` restored to `origin/master` (`4091d6f8`): the
  "Install mr" step, both `MR_BIN` lines and the two comment edits are gone.
  One comment line added after the "Install ms-cli" step: `mr` is private, and
  its chapter is linted by mnemonic-refugium's CI (job `manual-mr`).
- `design/FOLLOWUPS.md`: entry `verify-examples-skips-mr` kept. Its Surfaced
  line said the toolkit `manual` job "now sets `MR_BIN`", which is false after
  the revert; it now names mnemonic-refugium's `manual-mr`. Nothing else in the
  entry changed.
- The stopped run's report `design/agent-reports/ci-manual-mr-bin-build.md` is
  kept as history.
- PR title and body replaced (title: "ci(manual): note that
  mnemonic-refugium's CI lints the mr chapter"); the body says it changes
  `.github/`, no longer changes the lint's inputs, and links mr #111.

## Decisions made inside the brief's licence (flag for review)

1. **No sibling CLIs are installed.** The brief says to install "the CLIs the
   lint needs". `lint.sh` calls `mnemonic`, `md`, `ms`, `mk` only for their own
   lines of `cli-subcommands.list` and for the verb-completeness comparison, so
   with the list cut to the `mr` lines nothing reads them; they are passed as
   `true`. Reasons for not installing them: the job builds nothing from the
   toolkit or the three sibling repos; no pins to keep in step with
   `manual.yml`; and building them in this workflow would run foreign code
   under mr's global `RUSTFLAGS=-D warnings` and, on the self-hosted VM, share
   its `CARGO_TARGET_DIR` with a different set of flags. The lint is the
   toolkit's, unmodified; only its input list is filtered. Fail-closed: by
   `lint.sh`'s source an empty `mr --help` FAILS, and run locally an empty
   `MR_BIN` (so an empty verb list) FAILS ("no subcommands enumerated"). If Brian prefers the literal reading (install `mk`/`md`/`ms`,
   build `mnemonic`, run the unfiltered list), it is a larger job and needs
   those pins read from the toolkit's `manual.yml`; say so and I will change
   it.
2. **Whole toolkit checkout, not `sparse-checkout: docs/manual`.** A first
   local run with only `docs/manual` made the lint's lychee step fail on a link
   into `docs/codex32/` (this dev box has lychee; the CI runners do not). The
   full tree is 175 MB shallow.
3. **`lint.sh` is called directly**, not `make lint`: the Makefile's `lint`
   also runs `figures-cache-verify` (python mermaid cache check), which has
   nothing to do with `mr`.
4. markdownlint, cspell and lychee steps of `lint.sh` run only where installed.
   The CI VM has none (the job log shows three WARN skips), so they do not run
   there. They pass here when present. The `MR_BIN unset` guard in the step is
   redundant today (a missing `MR_BIN` already fails the lint through the cut
   list), kept because the brief says the job must not print it.
5. The commit message of `63efdab6` says ".github/ci.yml"; the file is
   `.github/workflows/ci.yml`. Not amended (the branch was already pushed).

## Gate

Local, from the job's own `run` blocks extracted from `ci.yml` by a YAML
parser (extractor and logs under
`/scratch/code/shibboleth/mr-ci-manual-lint-run/`), with the job's env
(`RUSTFLAGS=-D warnings`, `CARGO_PROFILE_DEV_DEBUG=line-tables-only`,
`CARGO_TARGET_DIR` outside the tree) and a workspace holding `ci/` and a
`git archive` of the toolkit at the pin as `toolkit/`.

| Command | Exit |
|---|---|
| `cargo build --locked --bin mr` | 0 |
| "Read the pinned toolkit commit" step | 0 (`sha=4091d6f8...`) |
| "Lint the toolkit manual's mr chapter against this mr" step, PATH without markdownlint/cspell/lychee (as on the CI VM) | 0 (`[lint] OK`, 0 hits of "MR_BIN unset") |
| same step with markdownlint-cli2, cspell, lychee on PATH | 0 |
| `actionlint .github/workflows/ci.yml` | 0 |
| `bash ci/run-decision-test.sh` | 0 (52 passed) |
| `sha256sum --check --strict ci/shared-ci.sha256` | 0 |
| `bash ci/code-docs-check.test.sh` / `bash ci/code-docs-check.sh` | 0 / 0 (41 passed; 394 files scanned) |
| `bash scripts/pr-merge-check.test.sh` | 0 (23 passed) |
| `python3 scripts/test_trace_quote_check.py` / `python3 scripts/trace-quote-check.py` | 0 / 0 |

Toolkit side: `actionlint .github/workflows/manual.yml` exit 0.

## Negative control

On a scratch copy of the checked-out toolkit
(`/scratch/code/shibboleth/mr-ci-manual-lint-run/ws-neg`), line 2065 of
`45-mr.md` (the `--card` row of the `mr decode` Flags table) changed to
`--zz-no-such-flag`. The same step exits **1**:

```
[lint] FAIL: flag --card for `mr decode` is not documented in its section of 45-mr.md
[lint] FAIL: flag --zz-no-such-flag is documented for `mr decode` in 45-mr.md but the pinned binary does not define it (...)
[lint] FAILED
```

A second control, the step with `MR_BIN=` empty, exits 1 as well (the lint
prints the "MR_BIN unset" WARN, then fails because no verb is left to
enumerate).

## CI results (all green)

mnemonic-refugium, head `63efdab6` (the report commit that follows is under
`design/agent-reports/`, which `ci.yml` ignores):

- pull_request run: https://github.com/bg002h/mnemonic-refugium/actions/runs/40609913162
- push run: https://github.com/bg002h/mnemonic-refugium/actions/runs/40609866205
- Every job success in both: run decision, cargo test (linux), cargo test
  (windows), clippy, fmt, doc, vendor-freshness, regtest, and the new
  `manual-mr` (job URL for the PR run:
  https://github.com/bg002h/mnemonic-refugium/actions/runs/40609913162/job/122559621988;
  it ran on the self-hosted Linux VM, built `mr`, checked out toolkit
  `4091d6f8`, printed `[lint] OK`). `cargo test (macos)` is skipped by design
  (`MAC_RUNNER` is not `true`).
- `trace` workflow: not triggered, because its path filter lists only the
  spec, TRACE and the trace scripts, none of which this PR touches. Its two
  commands ran locally, exit 0 (table above).

mnemonic-toolkit, head `fd4383eb`, all success (pull_request / push):

- manual: https://github.com/bg002h/mnemonic-toolkit/actions/runs/40609954620 / https://github.com/bg002h/mnemonic-toolkit/actions/runs/40609950284
- rust: https://github.com/bg002h/mnemonic-toolkit/actions/runs/40609954604 / https://github.com/bg002h/mnemonic-toolkit/actions/runs/40609950159
- sibling-pin-check: https://github.com/bg002h/mnemonic-toolkit/actions/runs/40609954586 / https://github.com/bg002h/mnemonic-toolkit/actions/runs/40609950214
- examples: https://github.com/bg002h/mnemonic-toolkit/actions/runs/40609954646 / https://github.com/bg002h/mnemonic-toolkit/actions/runs/40609950237
- quickstart: https://github.com/bg002h/mnemonic-toolkit/actions/runs/40609954593 / https://github.com/bg002h/mnemonic-toolkit/actions/runs/40609950150
- technical-manual: https://github.com/bg002h/mnemonic-toolkit/actions/runs/40609954587 / https://github.com/bg002h/mnemonic-toolkit/actions/runs/40609950483
- manual-gui: https://github.com/bg002h/mnemonic-toolkit/actions/runs/40609954683 / https://github.com/bg002h/mnemonic-toolkit/actions/runs/40609950307
- release: https://github.com/bg002h/mnemonic-toolkit/actions/runs/40609954602 / https://github.com/bg002h/mnemonic-toolkit/actions/runs/40609950164

## STOP

None. Both PRs stay DRAFT; nothing merged or marked ready.
