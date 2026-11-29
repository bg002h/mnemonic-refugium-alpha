r2: 0C/1I/0M/0N

# Whole-diff adversarial review r2: mr PR #111 + toolkit PR #116 (mr chapter lint in mr's CI)

Independent, read-only review (brief `coordinator/briefs/review-ci-manual-mr-lint-r2.md`)
of mr `origin/master...a0b23be0` (code head f259e852) and toolkit `origin/master...c83d115e`
(toolkit master is still 4091d6f8, the pin). Authors: Sonnet xhigh. Nothing tracked was
edited or committed. Scratch `/scratch/cache/review-ci-manual-r2-scratch/`, target
`/scratch/cache/review-ci-manual-r2-target`.

## The one question, answered

- **Verbs and table flags: red, with one exception.** A broken table flag, a flag dropped
  from `mr`, a new verb and a new flag all go red (a, b, c, d). **Exception (I-1):** eight
  flag names that `mr --help`'s procedure list prints at the start of a line count as `mr`
  global options. For those, a flag dropped from a verb, or a table row the verb never
  defined, stays green (g1b, g3). The texts the fold wrote say table flags are checked.
- **Printed text and flags outside tables: not checked.** These are tracked
  (`verify-examples-skips-mr`, `manual-lint-flags-outside-tables`), and the texts now say so.
- **The job's own mechanics: no false green found.** The pin is validated, the sha must be on
  toolkit master's first-parent history, the binary is rebuilt every run with no stale
  state, and the lint's exit status reaches the step under pipefail.
- **Second question: yes.** #116's `.github/` diff against master is one comment line, so the
  toolkit `manual` job is unchanged for the other chapters.

## Machine checks

`run-job.sh` runs the job's own `run` blocks. `step1/3/6/7.sh` were extracted from
f259e852's `ci.yml` by PyYAML and run as GitHub's default Linux shell runs them
(`bash -e <file>`), with `RUNNER_TEMP` and `GITHUB_OUTPUT` in scratch, the workflow `env`
(`RUSTFLAGS=-D warnings`, line-tables-only), and markdownlint-cli2, cspell and lychee off
`PATH`. "Check out toolkit master" is emulated exactly as actions/checkout does it with
`fetch-depth: 0`: init, fetch `+refs/heads/*` and tags from github.com, then
`checkout --force -B master refs/remotes/origin/master` (HEAD 4091d6f8; 1939 first-parent
commits). `driver.sh` runs every control in ONE workspace path and ONE `CARGO_TARGET_DIR`,
one after another, as a self-hosted runner instance does. Before each run it does
`reset --hard` + `clean -ffdx` (what actions/checkout does) and copies the toolkit clone in
fresh.

| Control | Change | Job rc | Output |
|---|---|---|---|
| base | none | 0 | `[lint] OK`; no "MR_BIN unset"; 3 tool WARNs (not installed) |
| (a) | chapter: `mr export` table row l.4686 `--exhaustive` -> `--exhaustiv` | 1 | `FAIL: flag --exhaustiv is documented for 'mr export' in 45-mr.md but the pinned binary does not define it` |
| (b) | mr: `export --history` removed (`#[arg(skip)]`), chapter unchanged | 1 | `FAIL: flag --history is documented for 'mr export' ... does not define it` |
| base-after-b | the base tree again, same workspace and target dir | 0 | `[lint] OK` (rebuilt; no stale binary) |
| (c) | mr: new verb `Audit` | 1 | ``FAIL: `mr audit` is a subcommand of the pinned binary but is missing from cli-subcommands.list`` |
| (d) | mr: new flag `units --frob` | 1 | ``FAIL: flag --frob for `mr units` is not documented in its section of 45-mr.md`` |
| **(g1b)** | mr: `child --letters` removed (`#[arg(skip)]`; `mr child --help` lists no `--letters`), chapter unchanged | **0** | `[lint] OK`. `mr child --letters B` on that mr exits 2 (`unexpected argument '--letters' found`); chapter l.5074 table row and the section prose still give it |
| **(g3)** | chapter: `mr child` table gains a row `--root <ROOT>` (child never defines `--root`) | **0** | `[lint] OK` |
| g1b + fix | (g1b) with lint.sh l.195 patched (I-1 fix) | 1 | `FAIL: flag --letters is documented for 'mr child' ... does not define it` |
| g3 + fix | (g3) with the fix | 1 | `FAIL: flag --root is documented for 'mr child' ... does not define it` |
| base + fix | none, with the fix | 0 | `[lint] OK` |
| pin 897a1ce5… (pre-fold, an ancestor) | rev file | 1 (pin step) | `ci/toolkit-manual.rev (897a1ce5…) is not on toolkit master's first-parent history: merge the toolkit manual PR first, …` |
| pin c83d115e… (#116 head, unmerged) | rev file | 1 (pin step) | same message |
| pin cabaacb4… (4091d6f8^2, a merged PR's head) | rev file | 1 (pin step) | same message |
| two sha lines / `4091d6f8` / upper-case sha | rev file | 1 (read step) | `ci/toolkit-manual.rev must hold exactly one full 40-hex commit sha, got: …` |

A discarded first try at g1 (removing `child --check`) made `mr child --help` panic, because
`--card` `requires_all = ["check", …]`. It went red only on `--card`, while `--check` and
`--letters` (no longer in the help) were still accepted. It is not counted.

Also run: the toolkit's own `ci/doc-flag-lint.test.sh`, on copies with and without the fix,
using the local md 0.20.3, ms 0.20.1 and mk 0.13.0 (the install.sh tags) and mnemonic
0.105.1. Results were identical (10 passed, 2 failed). The 2 failures (`baseline`, `R4`) are
stale-marker FAILs on 44-mk-cli.md that show up unpatched too: the local `mk` build is not
the CI pin. For all four sibling CLIs, the global set lint.sh reads is the same before and
after the fix.

## r1 findings: closure

- **I-1 closed.** The two steps match r1's YAML byte for byte. The refusal works on a
  pre-fold ancestor, an unmerged head and a second-parent PR head, and accepts 4091d6f8. The
  `CLAUDE.md` bullet, the rev comment and the job comment carry the merge-first rule. The
  residual risk is a fast-forward merge in the toolkit, which would put a PR's pre-fold
  commits on the first-parent line. The toolkit does not merge that way: every first-parent
  commit since 2026-09-25 is a merge commit except 2 tooling and release pushes, and no
  non-merge first-parent commit has ever touched 45-mr.md. Not a finding.
- **I-2 closed as texts** (the ci.yml comment, `CLAUDE.md` and #111's body say printed text
  is not checked). The gap itself is tracked, per the ruling.
- **I-3 closed as texts + FOLLOWUP.** I checked `manual-lint-flags-outside-tables`: l.2688 is
  `mr units [OPTIONS] --template-preset <name>`, and lint.sh l.262 reads only `cut -f2` of
  rows matching `` ^\|\s*` ``. The replacement text the fold wrote,
  "every flag in the first column of a verb section's flag table defined", is not true for
  the phantom globals: see I-1 below.
- **Nits:** the fold touched neither N-1's text (`ci/self-hosted/README.md`) nor N-2's
  (`manual.yml` comment, the `verify-examples-skips-mr` Surfaced line). Not re-graded.

## Builder choices graded

1. **`true` for the siblings: sound, no vacuous pass.** On the `mr` path, lint.sh reads no
   sibling binary. `leaves <x> true` (l.139-147) yields nothing, and the cut list holds only
   the 14 `mr` lines, so both completeness loops (l.168-173) compare `mr` against `mr`. The
   per-line loop (l.176-248) sees only `bin=mr`. `GLOBALS[mr]` and `PINNED[mr]` come from
   `$MR_BIN`. Steps 5-7 call no binary, and the root-shaped scan runs from the copied
   `$TESTS_DIR`. A sibling line that got into the list would FAIL at l.201-203 ("printed
   nothing"), and with `mr` skipped the lint FAILs at l.165-166. So `true` cannot make a
   check pass.
2. **Full toolkit checkout: no finding.** The fold's first-parent check needs
   `fetch-depth: 0` anyway.
3. **README and FOLLOWUPS edits: true.** `verify-examples.sh` and the Makefile name four
   `*_BIN` (Makefile l.19-20, l.50-52: `MR_BIN` is lint-only), and none of the 169 files
   under `transcripts/` is an `mr` transcript. N-1 (README counts) stays deferred.
4. Not graded.

## Mandatory checks

1. **Negative controls:** a, b, c and d are red. g1b and g3 are green (I-1). Every pin
   control is red.
2. **Pinning:** a full 40-hex sha, read and validated at run time. It cannot drift, and it
   must be on master's first-parent history at run time (master only grows). The lockstep
   path to green is runnable: merge the toolkit PR, then pin that master merge commit or
   later. 4091d6f8, a merge commit, is accepted. The path is written in `CLAUDE.md`, the rev
   comment, the job header and #111's body. A forgotten pin bump goes red for verb and table
   changes (controls b and d run on the old pin).
3. **Triggering: no finding.** `docs_path` from `ci/run-decision.sh` classes
   `crates/mr-cli/src/main.rs`, `build.rs`, `Cargo.toml`, `Cargo.lock`, `vendor/…`,
   `rust-toolchain.toml`, `ci/toolkit-manual.rev`, `ci.yml` and `CLAUDE.md` as "runs". Only
   `^design/agent-reports/` and `^design/FOLLOWUPS\.md$` are docs, on both `paths-ignore`
   lists. A skip needs a pull_request synchronize whose every new commit is docs-only, and
   BEFORE's run must have concluded success. `manual-mr` uses the same `needs`/`if` as the
   other jobs, and `pr-merge-check.sh` requires its check, because it reads job names from
   the head `ci.yml`.
4. **Runner hygiene: no finding.** base -> b -> base-after-b in one workspace path and one
   target dir goes red and then green again, so the binary is rebuilt from the checked-out
   tree each time. Each runner instance has its own `CARGO_TARGET_DIR` and runs one job at a
   time (README §2 step 6). `RUNNER_TEMP` is per job, and the lint inputs go in a fresh
   `mktemp -d`. The main checkout's `clean -ffdx` removes `toolkit/`. There is no
   `.cargo/config.toml` to move the target dir away from `${CARGO_TARGET_DIR:-$PWD/target}`.
   The pre-job and nightly cleanups only empty caches, which forces a rebuild.
5. **Toolkit #116: no finding.** `git diff origin/master...c83d115e -- .github` is the one
   comment line after l.168 of `manual.yml`. No step, `if` or guard changed, and no lint
   script, Makefile or manual text changed. The fold c83d115e only adds the
   `manual-lint-flags-outside-tables` entry, and its facts check out (above). Both PRs are
   draft and both bodies have "Changes `.github/`". #111 names the pin and links #116.

## Findings

### I-1 [pre-existing mechanism; the texts claiming the check are fold r1 (f259e852) and #111's body]: `mr --help`'s procedure list makes eight flag names `mr` "globals", so table rows using them are never checked against their verb

**Location.**
- Toolkit `docs/manual/tests/lint.sh` l.195:
  `GLOBALS[$bin]=$(eval $binv --help 2>&1 | sed -n '/^Options:/,$p' | …)`. This reads from
  `Options:` to the END of `mr --help`, so it includes the `after_help`
  (`mr_codec::error::help_procedures()`).
- The claims: the `manual-mr` header comment ("every flag in the first column of a verb
  section's flag table defined"), the `CLAUDE.md` bullet ("It checks verbs and flag-table
  flags only"), and #111's body (same).

**Measured.** In `mr --help`, the procedure text has wrapped lines that begin with a flag
(help lines 78, 85, 92, 151, 194, 258, 286, 716 and 723). lint.sh therefore takes
`--check --for-spend --from --key --letters --origin-fingerprint --private --root` as `mr`
globals. The real globals (the Options block) are only `--help --network --version`. The
reverse check's `known` set (l.259) adds the globals to every section's flags, and the
forward check (l.234-237) asks a global only to appear somewhere in the chapter. So for 6
verb-flag pairs (`child --check`, `child --letters`, `root --letters`, `root --from`,
`member --for-spend`, `create --root`), and for any row using one of the eight names, the
per-verb check is off.

**Failure scenario (g1b, the lockstep path).** An mr PR drops `mr child --letters` and
forgets the chapter. `manual-mr` is green on the unchanged pin. The chapter's `mr child`
table (l.5074) and prose still give `--letters`, and `mr child --letters …` exits 2 as
printed. The toolkit-side version is g3: a toolkit PR documents `--root` for `mr child`.
Both stay green. Today there is no live instance (base + fix is green). Which names are
exempt depends on how the procedure prose wraps, so any rewording can silently add a name
(for example a line that begins with `--seat-check`). Not Minor: this is a wrong result,
and a printed command fails.

**Fix (recommended): correct the lint, then pin.**
1. Open a toolkit PR that changes `docs/manual/tests/lint.sh` l.195. Replace
   `sed -n '/^Options:/,$p'` with `sed -n '/^Options:/,/^$/p'`, so the globals are the root
   help's Options block. That is what l.89-90 already says they are ("the flags `<bin>
   --help` itself lists"). Measured: base green; g1b and g3 red; the four sibling CLIs' global
   sets unchanged; `doc-flag-lint.test.sh` per-case results unchanged.
2. Merge that toolkit PR first (the ruled order).
3. In #111, set `ci/toolkit-manual.rev` to that toolkit master merge commit. #111's texts
   then stay true as written.
4. Leave l.223 (per-verb flags) alone: it has no live effect (for all 14 verbs, the flags
   it reads equal the Options-block flags), and verbs may use custom help headings.

**Fix (alternative, if this round must not touch the lint): make the texts true and file
the gap.**
- In `ci.yml`, after "(flags in prose, synopses and examples are not checked", insert:
  "; nor is any flag that `mr --help`'s procedure list prints at the start of a line,
  which the lint takes as a global option (toolkit FOLLOWUPS `manual-lint-help-globals`)".
- In `CLAUDE.md`, after "and not flags in synopses or examples." add: "A flag that
  `mr --help`'s procedure list prints at the start of a line (today `--check`,
  `--for-spend`, `--from`, `--key`, `--letters`, `--origin-fingerprint`, `--private`,
  `--root`) passes in every verb (toolkit FOLLOWUPS `manual-lint-help-globals`)."
  Make the same addition to #111's body.
- Add a toolkit FOLLOWUPS entry `manual-lint-help-globals`, status `open`. Where: lint.sh
  l.195. What: GLOBALS reads to EOF, so `after_help` lines that begin with a flag become
  globals. Reproduction: g1b and g3 above. Fix: step 1 of the recommended fix.

## Design concern (ungraded)

Under the ruled order, a chapter change reaches toolkit master before any CI lints it
against the matching `mr`: toolkit CI skips `mr`, and `manual-mr` refuses unmerged pins.
No text documents the local run that would check it before merge (toolkit `make -C
docs/manual lint MR_BIN=…`). So a wrong chapter edit costs a second toolkit PR, and
toolkit-only chapter edits stay unlinted until the next pin bump (r1's concern stands).
