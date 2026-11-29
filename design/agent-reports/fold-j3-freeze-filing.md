# Fold J J3: freeze filing (agent report)

Branch `spec/fold-j3`. Implementer-agent run; no SPEC or TRACE edits.

## FOLLOWUPS entries added (design/FOLLOWUPS.md, line numbers at `3268efae`)

- L3800 `mr-fold-j3-r4-renumbered-shape-mapping` (I-1), `open`, `v0.1-blocker`, owner: J3 plan.
- L3811 `mr-fold-j3-r4-member-renumbered-paths` (I-2), `open`, `v0.1-blocker`, owner: J3 plan.
- L3822 `mr-fold-j3-r4-heir-page-destination` (I-3), `open`, `v0.1-blocker`, owner: J3 plan.
- L3833 `mr-fold-j3-spec-r4-deferred-minors` (M-1 to M-4, N-1), `deferred-minor`, owner: J3 plan.
- L3646 one `Freeze (r4)` line inside `mr-fold-j3-build`, pointing at the three Important entries (nothing else in that entry changed).

Each Important entry carries the report's first **Failure.** paragraph verbatim (the report has no one-line failure; for I-1 the "wrong EMERGENCY verdict" closing sentences are quoted too) and the fix text by reference to `design/agent-reports/fold-j3-spec-r4.md` (section, Fix (SPEC) / Fix (TRACE)). Minor lines are the report's own lines, verbatim.

Judgment calls to check: the entry layout follows the J2 precedent (`mr-fold-j2-r4-at21-eight-shapes`); the item numbers in the `Freeze (r4)` line ((3), (5), (4), (6), (13)) are my mapping of each fix to Build impact items, and say item (13) exists only if the plan adopts I-2.

## Gate

`python3 scripts/trace-quote-check.py`: exit 0 ("197 rows with a quote the spec does not hold (199 pieces: 0 new, 199 allowlisted); 0 stale allowlist entries; 0 unparsed").

## Commits and PR

- Report persist (earlier): `8fe30496`.
- FOLLOWUPS commit: `3268efaeea2b7d72ab4331563fe1105bdcc8fd54`, pushed.
- PR: #92 (draft), https://github.com/bg002h/mnemonic-refugium/pull/92, base master, head `spec/fold-j3`.
- `git diff --stat origin/master...HEAD | tail -1` at `3268efae`: 30 files changed, 11162 insertions(+), 142 deletions(-). One file is outside `design/`: `scripts/trace-quote-allowlist.txt` (the task brief said only `design/` changes; the PR body says so accurately).

## Checks on `3268efae`

- pass: TRACE quote check, cargo clippy, cargo doc, cargo fmt, vendor/ freshness, regtest (Bitcoin Core 31.1).
- skipping: cargo test (macos).
- FAIL: cargo test (linux) and cargo test (windows), each 2 of ~3700 failed:
  `mr-cli::cli_tests fh_items::fh_1_help_prints_the_procedure_word_for_word` and
  `mr-cli::cli_tests fi10_pointer::fi_help_prints_the_thirteen_procedures_word_for_word`.
  Both tests read `design/SPEC_refugium_mr1.md` (§5c procedure texts) and compare it word for word with `mr --help`; J3 rewords those spec texts, so `mr --help` no longer matches. This is the spec running ahead of the build (J3 Build impact items (6) and (12) own it), not a defect in the PR's files. The full CI ran at all only because `scripts/trace-quote-allowlist.txt` is outside the `design/**` paths-ignore. I did not fix it (no SPEC/TRACE/code edits in scope); the owner decides whether to accept a red CI on a spec-only draft PR or to take another route.
- The PR body first said "CI is the TRACE quote check only"; it was corrected after the run showed otherwise.

## State

Mergeable: MERGEABLE, mergeStateStatus CLEAN, draft. Head `3268efae` before this report; final head SHA is the commit that adds this file (see the return message).
