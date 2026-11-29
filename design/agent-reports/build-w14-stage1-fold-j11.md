# W-14 stage 1 build fold J11: the implementer's report

Model: Sonnet 5.5 (xhigh effort per the brief). Brief:
`coordinator/briefs/w14-stage1-fold-j11.md`. Authority: the architect's Q2b
"Commits" steps 1 to 4. Stops: none.

## Commits

| Step | Repo / branch | Commit |
|---|---|---|
| 1 RED | mnemonic-refugium / build/w14-stage1 | `619fb123` |
| 2 GREEN | mnemonic-refugium / build/w14-stage1 | `55329541` |
| 3 bookkeeping and gate | mnemonic-refugium / build/w14-stage1 | `f2f262b7` |
| 4 toolkit chapter | mnemonic-toolkit / build/w14-stage1-manual | `f21714c3` |
| report | mnemonic-refugium / build/w14-stage1 | the commit holding this file |

Start heads were `01cbd762` (mr) and `3b7d29b4` (toolkit), both trees clean.
Both branches pushed; PRs #114 and #117 stay draft.

## Expected vs actual

Step 1 RED (scripts `q2_spec.py`, `q2_errata.py`, `q2_docs.py`,
`q2_tests.py`, `q2_followups.py . red`, each exit 0):
- git: expected "7 files changed, 248 insertions(+), 7 deletions(-)"; actual
  the same (stat from `git diff --stat`).
- suite: expected "4304 tests run: 4297 passed, 7 failed"; actual
  `4304 tests run: 4297 passed, 7 failed, 34 skipped`. The seven names are
  the answer's: `w14s1_j11_line_per_root`,
  `w14s1_j11_line_root_without_own_letters`,
  `w14s1_proc_restoring_one_command_per_plate`,
  `fj2_root_outputs_gain_only_j2_lines`,
  `fi_help_prints_the_thirteen_procedures_word_for_word`,
  `fh_1_help_prints_the_procedure_word_for_word`,
  `fj3_proc_rpi_restoring_when`.
- fmt (pinned 1.85.0): exit 0.

Step 2 GREEN (`q2_green.py`, exit 0):
- diff against base: `10 files changed, 300 insertions(+), 29 deletions(-)`
  (as `red-green.patch`).
- suite: expected "4304 tests run: 4304 passed, 34 skipped"; actual the same.
- pinned fmt, clippy (`--locked --all-targets -- -D warnings`), rustdoc
  (`-D warnings`): exit 0, 0, 0. `cargo test --locked --doc`,
  `ci/code-docs-check.sh`, `ci/repro/vendor-freshness.sh`: exit 0, 0, 0.

Step 3 (`q2_book.py . 619fb123 55329541`, exit 0; plan Step 7.2 block, all
exits 0):
- nextest: `4304 tests run: 4304 passed, 34 skipped`.
- W14S1 rows by exact name: filters line `77 77 12`;
  `77 tests run: 77 passed, 4261 skipped` (TRACE holds 77; was 74).
- the 12 by exact name: `12 tests run: 12 passed, 4326 skipped`.
- regtest (Core 31.1): `31 tests run: 31 passed, 0 skipped`.
- quote-check: `4222 rows with a Quote column: 3599 quote spec text, 623 cite
  none; 187 rows with a quote the spec does not hold (189 pieces: 0 new, 189
  allowlisted); 0 stale allowlist entries; 0 unparsed`.
- runs-check: `767 printed-command rows (listed "printed"): 166 run a printed
  command, 600 run nothing printed, 1 name a test not found; 601 misses: 0
  new, 601 allowlisted; 0 stale allowlist entries; 30 rows listed "not
  printed"; 0 stale rows entries; advisory check: 796 rows flagged (137 by
  their quote, 214 by a run note, 408 by a hint, 496 by their test), 0 not
  listed; 0 unparsed`.
- api-stub exit 101, `0`, `46 error[E0034]`, `15 error[E0592]` (as the plan).
- identity scripts, the three script test suites (`OK` x3), the decide
  job's checks (52 / 41 / `code-docs check: ok (411 files scanned, 1151 docs
  files)` / 23), vendor-freshness: as the plan table. `w14s1-runs-owed`
  closing check: `0` and the nine (P) rows.
- `mr --version` during the gate: `mr 0.1.0-dev (55329541-dirty)`.

Step 4 (`q2_manual.py .`, exit 0; plan Step 8 checks with the GREEN `mr`):
`flags-checked` with no `<` line; `pages: 26 checked, 0 differ`; `manual-mr
exit 0`, `0`, `[lint] OK`; `guard-test exit 0`; `mnemonic-build exit 0`;
`audit exit 0` with `[lint] OK`, `[verify-examples] OK (62 transcripts
pass)`, `OK anchor-check: 9 danglers in current run match baseline (no new,
no shrunk)`; `flag-lint-test exit 0`, `15 passed, 0 failed`; `pdf exit 0`;
`html exit 0`; `git status --short`: only
`docs/manual/src/40-cli-reference/45-mr.md` modified.

## CHOICES

Nothing the answer decides was chosen. These points follow the brief or the
plan, or are mechanical; none changed a measured number:
1. Plan Step 7.2's block was extracted mechanically from the plan; its only
   edit is `PATH=<pinned 1.85.0 bin>:$PATH` on the fmt, clippy and rustdoc
   lines (the brief's toolchain rule). nextest and the doc tests ran on the
   system cargo.
2. Doc tests: the plan's table prints one line "3 passed"; the block prints
   two lines, `2 passed` and `1 passed` (3 in all, the same as the base
   build report's "3 passed"). Treated as not a difference.
3. The 12-by-name skipped count is 4326, the plan's 4323 plus the three new
   tests (total 4338); the passed count is the brief's 12.
4. Step 4: the plan's two `plan-edits` lines were left out of the Step 8
   block, because the toolkit worktree already holds the plan's 38 edits
   (`3b7d29b4`); the answer's `q2_manual.py` is the only edit.
5. RED and GREEN suite runs used `cargo nextest run --locked --no-fail-fast`
   (the answer gives counts, not flags); the Step 7.2 run, with the plan's
   `--workspace --all-targets --all-features`, gave the same 4304 / 34.
6. The bookkeeping commit message used `target/gate/close-j11-msg.txt`, not
   the plan's `close-msg.txt`, to leave the earlier file as it was.
