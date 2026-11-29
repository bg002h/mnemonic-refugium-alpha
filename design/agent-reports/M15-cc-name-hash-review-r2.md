# M15 Coldcard name hash: review r2

Reviewer: independent adversarial reviewer (r2). Target: branch `m15-cc-name-hash` at 0123cd0 (the fold of r1 I1). The whole diff is `git diff ae91c65..HEAD -- scripts/signet-rehearsal`; the fold itself is `3dee99c..0123cd0` (selftest.sh only, +4/-2). The review was read-only. No device was touched and no RPC was made. Mutants ran on copies under `/scratch/m15-offline/rev-name-r2/<mutant>/`, with outputs in `<mutant>.out`.

**Verdict: 0 Critical, 0 Important, 0 new Minor, 1 new Nit. Green on the r1 I1 question.**

Already machine-verified by the controller and not re-derived here: bash -n, base selftest 85/85, and the migrate TO-member mutant (84/85). I re-ran the base on the copy as well: 85/85.

## Resolution of r1 I1: CLOSED

The fold gives each stage test real member files, so `cc_name_for` returns a non-empty, member-specific name. Each test also writes a decoy member with different content (spend: 2:0; migrate: the TO member 2:0) and asserts `[ -n "$want" ]`. An empty-equals-empty pass can no longer happen, and a name taken from the wrong member's file differs from the right one.

Mutation results. Each mutant changes one line of run.sh, and each is killed by its own stage test:

| mutant | run.sh change | result | killed by |
|---|---|---|---|
| spswap | 615: `cc_name_for "$s" "$e"` (1:0 becomes 0:1) | 84/85 | t_stage_spend_signs_by_member_name |
| spto2 | 615: `cc_name_for 2 0` (the decoy member) | 84/85 | t_stage_spend_signs_by_member_name |
| spnone | 615: `cn=` (no name) | 83/85 | t_stage_spend_signs_by_member_name (also t_stage_dies_when_the_wallet_name_is_refused) |
| migto | 636: the TO member's name | 84/85 | t_stage_migrate_signs_by_source_member_name |
| migswap | 636: `cc_name_for "${f#*:}" "${f%:*}"` | 84/85 | t_stage_migrate_signs_by_source_member_name |
| mignone | 636: `cn=` | 84/85 | t_stage_migrate_signs_by_source_member_name |
| heir10 | 665: `cc_name_for 1 0` | 84/85 | t_stage_heir_early_signs_by_heir_card_name |
| heirmain | 665: `CASE=main D=$WORK/main cc_name_for 0 0` (the wrong case) | 84/85 | t_stage_heir_early_signs_by_heir_card_name |
| heirnone | 665: `cn=` | 84/85 | t_stage_heir_early_signs_by_heir_card_name |

r1's two I1 mutants (spendnoname, which is spnone here, and migto) are now killed by the intended tests. spend_control runs through the same line 615 (`stage_spend` in a subshell), so the spend mutants cover it too.

## Whole diff: new Critical or Important

None.

- **run.sh (unchanged since 3dee99c).** r1's Settled section still holds:
  - The name is computed after `coldcard_file`, from the same bytes that `cp` copies to `reg/<name>.txt`.
  - Spend (615), migrate (636, the FROM member) and heir_early (665, inside the `CASE=heir D=$WORK/heir` subshell) each hash the file of the member they spend.
  - When there is no file, the name is empty and signing falls back to plain hwi. That fallback fails closed through spk validation (r1 m1 and m2, deferred).
- **selftest.sh.**
  - The fold touches only the two stage tests. `ccfile` writes under `$D/reg`, the same path `cc_name_for` reads. `want` is computed after the stage runs, but no stage rewrites `coldcard-*.txt` (only `stage_register` calls `coldcard_file`), so the order is harmless.
  - `t_register_warns_when_the_name_is_taken` now runs a first register to create the file, then checks the duplicate-name warning against the real name. It is sound.

## Minor

None new. r1 m1-m5 are deferred and were not made worse by the fold, because the fold changes only tests.

## Nits

- **n4 (new). The heir test's expected value restates the hash formula (selftest.sh, t_stage_heir_early_signs_by_heir_card_name, the last line).** The expected value is computed as `{ printf 'heir\n'; cat file; } | sha256sum | cut -c1-6`. That is the implementation copied into the test, so a test-and-code drift in the same direction would go unseen. It does not hide a defect: the regex test and `t_cc_name_changes_with_the_script` pin the formula's properties independently, and the heir mutants above are killed. Optional fix: compare against `(CASE=heir D=$WORK/heir; cc_name_for 0 0)` and keep one property check for CASE binding, as r1's `nocase` mutant does through this test today.

## Verdict

r1 I1 is closed. Counts: 0 Critical, 0 Important, 0 new Minor, 1 new Nit. Green.
