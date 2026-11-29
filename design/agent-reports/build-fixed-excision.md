# Build report: FIXED excision (W54, W70)

Branch `build/fixed-excision` (worktree `/scratch/code/shibboleth/mr-fixed-excision-build`), from `origin/plan/fixed-excision`. Plan `design/PLAN_fixed_excision.md`; gate `scripts/plan-fixed-excision-gate.sh` (mode `implementation`). Build PR: mnemonic-refugium #146 (draft, base `plan/fixed-excision`). Manual PR: mnemonic-toolkit #139 (draft, `docs/manual-fixed-excision`, one commit, only `docs/manual/src/40-cli-reference/45-mr.md`).

## Steps

| step | commit | result |
|---|---|---|
| P1 RED | `0a22ef48` | tests, snapshots, test data; red rows FAIL, control, fixture and refix PASS; plant step ok |
| Q6 | `dc5b7358` | `ci/code-docs-exempt.txt` entry for `scripts/plan-fixed-excision-check.py` (own commit) |
| Q1 | `0a62932d` | `w14s2_cli` FIXED allowance 0 |
| P2 GREEN | `d864c2b9` | FIXED excised; W-LOUD refuses with why line, no override; `--accept-creator-cannot-spend` unknown argument (exit 2) in `create` and `upgrade`; a `fixed` shapes line refused as an unknown block key (exit 1) |
| P3 docs | `f9d95fe4` | docs, the ten plan section 6 minors |
| proof | `a6af4e82` | `scripts/prove-fixed-excision.sh` |

## Proof, base versus head

The script runs the real `mr` on the pre-excision FIXED inputs. Base (`origin/plan/fixed-excision`): 3 PASS, 8 FAIL of 11 (the three controls pass, the eight excision rows fail). Head: 11 PASS, 0 FAIL of 11. Logs: `/scratch/cache/fixed-excision-build/prove-base.log`, `prove-head.log`.

## Gate

See the final-head line at the foot of this report (added after the last run). The P3 run: control 8/8, delete 0/0, fixture 15/15, red 49/49, refix 34/34, red-green 4469 tests seen, `m14_regtest_migration_per_member` skipped (named in the skip list), 38 PASS lines. Allowlists `scripts/trace-quote-allowlist.txt` and `scripts/trace-runs-allowlist.txt` unchanged from `5ed5b66f`.

## Mutation gate

`coordinator/scripts/mutation-gate.sh` on `a6af4e82` vs `origin/plan/fixed-excision`: 41 mutants, pass 1 caught 25, missed 8, unviable 8; pass 2 (the 8 against the whole workspace) killed 6. **Final: caught 39, MISSED 2, timeout 0, unviable 0**, 47 min.

Survivors, both in `crates/mr-cli/src/common.rs:780` (`one_value_flag_before`, the journeys r8 R8-18 "takes one value" hint appended to clap's unexpected-argument line):
- `replace || with &&` (col 32) and `replace - with /` (col 46, `n - 1` to `n / 1`).
- Both change behaviour only for `--flag --dashed-token EXTRA` (a one-value repeatable flag, then a dash-leading token, then an extra value): the hint would then be printed or not. No test pins that shape. Pre-existing logic; the excision only added `|| value.starts_with('-')` to the same line (so the hint is not printed for the removed flag after `--role X`). That added guard is not a survivor: removing it makes `w14s2_create_flag_accept_creator_cannot_spend` fail (checked by scratch mutation, restored).
- Grade: Minor. Fails closed (error text only), no funds rule, no TRACE row; the line is unequal in the hint text only. Filed in FOLLOWUPS-style prose here: owning phase none (cross-cutting residue), `deferred-minor`.

## Toolkit manual (PR 139)

`docs/manual/tests/lint.sh` exit 0 against the build-head `mr`. Not run: `make audit` (no root target; lives in `docs/manual/Makefile` and needs the full toolchain) and the non-mr cases of `ci/doc-flag-lint.test.sh` (need pinned binaries; mr cases G1 and G3 passed). `ci/toolkit-manual.rev` is not moved.

## Deferred

- Pin move (FOLLOWUPS item 12): a later fourth commit after the toolkit PR merges. Until then the refugium `manual-mr` job lints the old chapter against the new `mr` and is expected RED on the build PR.
- The 7 spec Minors stay unfixed (deferred-minor).

## Plan and TRACE inconsistencies found, and rulings

Ruling source: `coordinator/design/agent-reports/architect-fixed-excision-build-stop.md`.

| Q | inconsistency | ruling |
|---|---|---|
| Q1 | `residue-src`: one uppercase FIXED in `w14s2_cli.rs`, plan allowance 2 | retitle the last citation, allowance 0 (`0a62932d`) |
| Q2 | `w14s2_refuges_block_multi`: "(bob) alone" vs built "(alice and bob) alone" | accept the build, correct TRACE |
| Q3 | `w14s2_carry_over_no_names`: `alice=creator:A,H` after `--replace @1` | accept `creator:A,<L'>` (code uses `B`), correct TRACE |
| Q4 | revert target: spec `8b41e843`, byte-exact target `d04e90c9` | accept as built |
| Q5 | flag position `index + 2` (via `run_create`) vs `index + 1` | accept both, each right for its helper |
| Q6 | `ci/code-docs-exempt.txt` needs an entry for `scripts/plan-fixed-excision-check.py` | accept, own commit (`dc5b7358`) |
| Q7 | `no_override_line` helper: W_LOUD_WHY contains "override" | accept |

P3 finding (not in the plan): the r1-N1 spec edit stranded TRACE row `w14s2_upgrade_flag_accept_creator_cannot_spend`'s quote (checked by `trace-quote-check.py`). The plan does not say to update the quote. Resolved by updating the row's quote text, not by adding an allowlist entry (the allowlists must stay unchanged). Also noted: `.github/workflows/ci.yml` and `trace.yml` lose lines versus the plan branch (the FIXED-specific steps, per the plan), `ci/code-docs-exempt.txt` gains the Q6 entry; this is stated in PR 146.

## Final-head gate

`scripts/plan-fixed-excision-gate.sh implementation` on head `624d08b3`, with the toolkit manual from `docs/manual-fixed-excision` (including its line-join fix commit): `GATE implementation: PASS`, 40 PASS lines, exit 0. An earlier run on the same head failed `manual-residue` because the `fixed` unknown-block-key sentence wrapped across two lines in the toolkit manual; the toolkit fix commit joined it. Not run: `make audit`, non-mr `doc-flag-lint`. The refugium `manual-mr` job stays RED until `ci/toolkit-manual.rev` moves after the toolkit PR merges (FOLLOWUPS item 12).

## Findings

0 Critical, 0 Important, 1 Minor (the two common.rs survivors, one finding), 0 Nit.
