# Spec batch 1 (PR 81), review r1 fold

Author: the Opus author, at high effort. Folds
`design/agent-reports/spec-batch-1-r1.md` (0 C / 3 I / 8 M / 4 N) on
`spec/batch-1` from `ebc0b73e`. The fold is in two commits:

- `1c84b6bd`: spec, plan and FOLLOWUPS;
- `caf3564c`: plan §7 only. `1c84b6bd` left out the §7 changes that I2
  and I3's fix wording asked for. No edit block or command changed: the
  extracted `sh` blocks are byte-identical to the ones the gate ran.

Only the Importants are fixed. M1 to M8 and N1 to N4 are filed, each with
its owning phase, as FOLLOWUPS `mr-spec-batch-1-r1-deferred-minors`
(status `deferred-minor`). The approved no-hot-seat wording is untouched.

## Verification, per Important

- **I1: real.**
  - `design/PLAN_mr_guard_sweep_speed.md` is phase GS. FOLLOWUPS
    `mr-guard-sweep-speed` (1) and (2) are "resolved `07587e8`".
  - The coordinator's `status/mr-create-speed-build.md` says "Next step:
    Opus agent writes design/PLAN_build_create-speed.md". That file is
    absent on master `69014623`.
  - The reviewer's measurement of the two `gh` searches stands. Both
    already return merged PRs (60, and the spec PR 76), so the step could
    not fail.
- **I2: real.** `every_test_file_is_listed` (`crates/mr-cli/tests/all.rs`,
  and its mr-codec twin) calls `std::fs::read_dir` on `tests/` at run
  time. A `touch`ed file not yet in `all.rs` therefore fails it. The
  reviewer measured this (`exit 100`, both crates). Under the new order,
  the gate's baseline is green (below).
- **I3: real.**
  - `seeds::match_word` (`seeds.rs:504-521`) returns
    `ix.prefix.get(…)` for a 4-character token. `word_index` fills
    `prefix` with every Latin-list word's first four letters, English
    included.
  - `root.rs` calls `match_word(SeedLanguage::English, …)` for pill
    draws (`:116`) and for a root's words (`:212`, `:324`).
  - The plan's rule W counted only `t[i] in ok`.

## What changed

- **I1** (plan):
  - The Status paragraph and §1 "Base" cite the create-speed build as
    `design/PLAN_build_create-speed.md` (coordinator status
    `mr-create-speed-build`).
  - Step 0's first block adds three lines:
    `grep -c '^\*\*Spec PR 76 build\*\*' design/TRACE_mr_v0_1.md` and
    `grep -c 'fi_create_root_t6_no_role_form' design/TRACE_mr_v0_1.md`
    (each expected `1`), and
    `test -f design/PLAN_build_create-speed.md && echo create-speed-plan-present`.
    A `0` or a missing line means stop and ask.
  - After that block, step 0 always stops once to ask Brian whether the
    create-speed build (not only its plan) has merged, and which PR it
    was. Its branch, TRACE row and FOLLOWUPS markers are not fixed yet,
    so this is the report's "stop and ask unconditionally" branch.
  - The `gh` searches are removed. §6 adds the always-once ask.
- **I2** (plan): step 0's baseline (`cargo nextest run … base.log` and its
  `grep`) moves to right after the Total `grep -c`, before the `touch`.
  The text says why. N0 and S0 are recorded there. The `touch`, the three
  `--check` lines and the quote check follow, unchanged. §7 records the
  order.
- **I3** (spec, plan, FOLLOWUPS):
  - Spec §5c adds "(a word, or its unique four-letter prefix, as `mr`
    reads both; …)".
  - Plan §2 item (3): the table and the "A word is" paragraph.
  - T11 and T12 comments.
  - T12 `BEGIN` adds `pfx[substr(w, 1, 4)] = 1`, and the W test is now
    `(t[i] in ok) || (length(t[i]) == 4 && (t[i] in pfx))`.
  - T13 adds `expect words-22-prefixes W "$(rep 'abil ' 22)"`.
  - "16 cases" becomes 17 in §2, step 4, T14 and §7.
  - The rule's wording is also updated in T14 and in this repo's
    `mr-published-roots-manual-lint`.
  - The thresholds are unchanged.

## Gate output (each run captured once to a file, quoted from it)

The runs used throwaway worktrees, none under `/tmp`:

- `mr-spec-batch-1-gate`: `ebc0b73e` plus the fold's three files;
- `mr-spec-batch-1-gate-fir`: master `69014623`;
- `mt-batch-1-r1-gate`: toolkit `0636f149`.

Stand-ins live under `target/standins`:

- PR 79's `plan-edits.py` and plan at `6b6ee2d5`, symlinked into place;
- a stand-in `design/PLAN_build_create-speed.md`;
- a one-line stand-in `**Spec PR 76 build**` paragraph in TRACE that
  names the no-role row.

§4's `sh` blocks were extracted from the plan by script and run in order,
leaving out only the worktree, commit, push and regtest lines. Step B used
`RED=GREEN=00000000`.

- **I1 markers:**
  - Master and this PR: `0`, `0`, `create-speed-plan-absent`.
  - Master with PR 79's own `--step R` (15 edits), `--step G` (6) and
    `--step B` (11) applied: `1`, `1`.
- **Step 0:**
  - `clippy 0.1.85 (4d91de4e48 2025-02-17)`; `inputs-present`;
    `design/SPEC_refugium_mr1.md:1`; `crates/mr-codec/src/root_procedures.in:1`.
  - With the stand-ins: `1`, `1`, `create-speed-plan-present`.
  - Every re-check `grep` printed the expected lines.
  - `base exit 0`, `3710 tests run: 3710 passed (1 slow), 32 skipped`.
  - `plan-edits: all 6 edit(s) of step R apply`; G1 `FAIL` as designed,
    then `1 of 9 edit(s) of step G cannot apply`;
    `all 5 edit(s) of step B apply`.
  - Quote check: `3649 rows … 0 new, 192 allowlisted; 0 stale`.
- **RED:**
  - `applied 6 edit(s) of step R`.
  - Total `3028` → `3042` (P 1245 → 1248, W 135 → 137, O 623 → 632).
  - Quote check: `3663 rows … 3043 quote spec text … 0 new`. B1 rows: `14`.
  - `exit 100`, `14 tests run: 2 passed, 12 failed`. The two PASS rows
    are `b1_address_shape_summary_one_shape_none` and `…_not_on_refusal`.
  - No `warning` line.
- **GREEN:** `applied 9 edit(s) of step G`; `exit 0`,
  `14 tests run: 14 passed`.
- **Close:**
  - Step B: `applied 5 edit(s)`.
  - `cargo nextest run --locked`:
    `3724 tests run: 3724 passed, 32 skipped`.
  - doc, fmt, clippy `-D warnings`, vendor, `trace-quote-check.py` and
    `test_trace_quote_check.py` all exit 0.
  - Rows: `14 passed`.
- **This branch:** `python3 scripts/trace-quote-check.py` gives
  `3649 rows … 0 new, 192 allowlisted; 0 stale allowlist entries;
  0 unparsed`, exit 0.
- **Toolkit (`0636f149`):**
  - The list: `2f5eed53…3b24dbda`, `2048` lines.
  - `applied 14 edit(s) of step T to 5 file(s)`.
  - `[root-shaped-test] OK: 17 cases` under gawk and `gawk --posix`.
  - Chapter exit 0. The longest word run under the new rule is 8 of 22,
    so headroom is unchanged.
  - Mutation: with the old W test,
    `words-22-prefixes: want a W refusal, got exit 0` (self-test exit 1).
    Restored: `OK: 17 cases`.
  - `make -C docs/manual lint` with
    `MD_BIN/MK_BIN/MS_BIN=/scratch/cache/ci-tools/bin/{md,mk,ms}` ran
    `7/7 root-shaped`: `make lint exit 0`. Step 4 WARNs that MR_BIN is
    unset.

**Not covered:**

- the Core regtest rows;
- the real readings and create-speed builds, which stand-ins replaced;
- the old step-0 order, which was not re-measured (the reviewer's
  `exit 100` is cited).

Verdict: GREEN.

## M2 fold (owner, 2026-10-11: "fix m2 now")

- **Finding:** r1's M2, plan step 1's RED reasons: "the five other
  `b1_address_*` rows `want one summary line in:`".
- **Measured** from the plan's `b1_items.rs` edit block (script over the
  plan text): of the nine `b1_address_*` rows, four call `summary_is`, the
  helper that holds that message: `presets`, `card_seats`,
  `member_values`, `default_shape`. `one_shape_none` and
  `not_on_refusal` PASS at RED; the three `compromised` rows have their
  own reasons. Confirmed: four.
- **Change** (commit `209c21fc`): "five" to "four" at
  `design/PLAN_build_batch-1.md:498`, the plan's only statement of this
  count; FOLLOWUPS `mr-spec-batch-1-r1-deferred-minors` marks M2 folded,
  the other Minors and Nits stay deferred.
- **Gate:** prose-only expected output, outside every `sh` fence; no gate
  reads it, so the §4 extraction run was not repeated.
  `python3 scripts/trace-quote-check.py`: `0 new`, `0 stale allowlist
  entries`, `0 unparsed`, exit 0.
- No re-review round (a Minor).

## I1 ruling fold (Brian, 2026-10-12: "I accept your recommendations")

- **Ruling:** (R-a) step 0's create-speed stop is answered by the
  coordinator, not Brian: the implementer reports an exact line; the
  coordinator confirms from GitHub (`gh pr list --repo
  bg002h/mnemonic-refugium --state merged --head <branch>` for the
  create-speed build's branch named in its plan, merge commit an ancestor
  of the build base) and replies with the PR number and merge sha; it asks
  Brian only if that is ambiguous. The `test -f` line stays as the first
  check. (R-b) FOLLOWUPS `mr-batch-1-create-speed-marker` (`open`, owning
  phase: batch 1 pre-build plan re-check) owes a check that can fail on a
  marker only that build's merge writes, replacing the stop.
- **Change** (commit `5adbeca9`): `design/PLAN_build_batch-1.md` §1
  (Base), §4's "Stop and ask" definition (names the one exception),
  step 0's create-speed stop (the line the implementer reports, the
  coordinator's commands and its exact reply, when it asks Brian), §6
  (the clause moved out of the ask-Brian list into a coordinator
  paragraph). §7 does not say who answers; unchanged. The new FOLLOWUPS
  entry sits after `mr-spec-batch-1-r1-deferred-minors`.
- **Gate:** prose only. Every §4 `sh` block is byte-identical (SHA-256
  over all extracted ```` ```sh ```` blocks equal at `3d633b0d` and
  `5adbeca9`), so the §4 extraction run was not repeated. The `gh` flags
  and JSON fields were checked against `gh pr list --help` and a live
  call. `python3 scripts/trace-quote-check.py`: `0 new`, `0 stale
  allowlist entries`, `0 unparsed`, exit 0.
