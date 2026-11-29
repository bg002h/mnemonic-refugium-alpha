C=0 I=0 M=0 N=0

Reviewer: independent, read-only. Worktree `/scratch/code/shibboleth/mnemonic-refugium-recheck-s58-r2` at 62762496. Scope: 50ea00b8..62762496 (RED b3f6a022, GREEN 921be0f4, errata 62762496) and toolkit manual 1f360099.

## Critical

None.

## Important

None.

## Minor

None.

## Nit

None.

## Verified

- read_card_any_network is unchanged in behaviour. `common.rs` moves the lone-`mr1` check, the same predicate (`trim().eq_ignore_ascii_case("mr1")`, first match) and the same format string, into `lone_mr1`, which returns `Failure::fail(..)` (exit 1). It is called at the same point, after `card_strings`. Probe: `mr decode mr1` and `mr decode mr1 mr1qqqq` give "string 0 is `mr1` alone: ..." and exit 1.
- `repair` (built at 62762496; probes run with bash):
  - `repair mr1`, `repair "mr1 "` and `repair MR1` give "string 0 is `mr1` alone: ...", exit 2.
  - `repair mr1 mr1qqqqqqqqqqqqqqqqq` and `repair "mr1 mr1qqq"` give "string 0 is `mr1` alone", exit 2.
  - `repair mr1qqqq mr1` gives "string 1 (strings count from 0, as in `mr repair`) is `mr1` alone", exit 2.
  - `repair mr1-` is not a lone `mr1`. It takes the under-13 tail: "0 symbols after mr1; ... the string has 3 characters, `mr1` included, fewer than any card string has: ...", exit 2. This matches spec L8212-8214.
  - `repair ""` gives "does not start with the prefix mr1", exit 2, unchanged.
- Exit 2 is right. Spec L15224 says "`repair` keeps §3's 0, 5 and 2". `repair.rs` header says "exits 0, 5 or 2". `exit_codes::REPAIR_FAILED` is 2, and the existing repair refusals use it. The lone-`mr1` refusal sits before `repair_card`, the same place the readers refuse before decoding, so no correction runs. A lone `mr1` among valid strings fails the whole set, which is the readers' behaviour too.
- RED, with b3f6a022 built from `git archive` into its own target dir: `jf7_s58` ran 8 tests, 7 passed and 1 failed. The failure is `jf7_s58_a_a_lone_mr1_keeps_its_own_refusal` at `jf7_s58.rs:189`, "missing `is `mr1` alone`" in the repair under-13 text ("0 symbols after mr1; ... 3 characters"). The `decode` pass of the loop already passed, so the row fails for the stated reason, in `repair`. The `create_sibling` row passes at RED, as the TRACE says ("a guard").
- TRACE, by script: every phase row's D..A columns sum to its Rows. The Rows sum to 2,409 and each column sum matches the Total row (99, 810, 125, 521, 226, 213, 415). JF7 is 68 and P is 810. All 8 `jf7_s58_` names appear once as a `fn` and once as a TRACE row. The L8213 cite is correct for the `mr1-` row.
- The manual sentence (`45-mr.md`, per 1f360099) quotes the lone-`mr1` text byte for byte against the binary, and "`repair` exits 2" matches. The over-93 and under-13 tail claims match the binary, as verified in r1 and unchanged here.
- Cleanup: the RED source dir and its target dir are deleted. The probe was the built binary only. The worktree is clean (`git status` empty). No edits, commits or stashes. `/scratch/code/shibboleth/review-target-s58-r2` remains as build output.
- Not rerun: the full suite (settled green at 3085).
