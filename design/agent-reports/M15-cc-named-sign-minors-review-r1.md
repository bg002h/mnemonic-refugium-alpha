# M15 cc-named-sign Minors fold, review r1 (commit 745d344, branch claude/m15-named-sign-minors)

Reviewer: independent adversarial reviewer. Read-only. Scope: `git diff 305ba85..HEAD` in scripts/signet-rehearsal.
Selftest: `bash /abs/path/selftest.sh` gives 68/68. Invoked by a relative path from the repo root
(`bash scripts/signet-rehearsal/selftest.sh`) it gives 67/68 (see M1).

**Verdict: 0 Critical, 0 Important, 4 Minor, 3 Nit.** Every r1 (M1-M8, N2-N6) and r2 (m1-m3, n1-n2) finding is addressed.
The sign_send fallback is correct: a device refusal always arrives as a JSON object with an `error` that is not
"Miniscript wallet not found", so it never reaches hwi. Only that exact message, or output that is not a JSON object,
falls back.

## Minor

### M1. New selftest fails when selftest.sh is invoked by a relative path from another directory
- selftest.sh:546-554 (`t_sign_cc_py_without_json_falls_back_to_hwi`) calls `ccsrc` twice in one test, which sources run.sh twice.
- run.sh:19 computes `HERE=$(cd "$(dirname "$0")" && pwd)`. When sourced, `$0` is the selftest's own relative path.
  By the second `source`, cwd has moved into `$HERE`, so the relative `cd` fails: `run.sh: line 19: cd: scripts/signet-rehearsal: No such file or directory`.
- Scenario: CI or a developer runs `bash scripts/signet-rehearsal/selftest.sh` from the repo root and gets 67/68 (reproduced).
  The `garbage` iteration never runs, so that branch is unproven in this mode.
  The README form (`bash selftest.sh` from the directory) and absolute paths pass.
- Fix: split into two tests, or have selftest.sh make `$0` absolute (`HERE` is already absolute there; use `source "$HERE/run.sh"` with `BASH_SOURCE`, or set `HERE` before sourcing).

### M2. `t_register_refuses_cc_wallet_for_several_members` has a vacuous negative assertion
- selftest.sh:509: `! grep -q "press enter"`. `read -p` prints its prompt only on a terminal, so this can never fail.
- The test also passes on any non-zero exit of stage_register whose output mentions "CC_WALLET".
- Scenario: move the `CC_WALLET` die in run.sh:262 after the first member's pause. The stage still dies in the second iteration, the die text is still printed, and the test stays green.
- Fix: assert that no `reg/` file or results.tsv row for member 0:0 was written, or that the stubbed `pause` was never called.

### M3. `t_stage_dies_when_the_wallet_name_is_refused` does not check why the stage died
- selftest.sh:534-537: any early failure of stage_spend, with no `name-spend` file written, passes it.
- It is not vacuous in practice. The sibling positive test (`t_stage_spend_signs_by_member_name`) shows the stage reaches `sign_send`.
  The `( ... ) && return 1` shape disables errexit, so the `|| exit 1` is what is being tested.
- Fix: also `grep -q "must be 1-30"` on `$out`.

### M4. The wallet-listing failure hides its cause
- run.sh:~103 (`cc_existing_warn`): `2>/dev/null || true` discards the helper's stderr and exit status.
- The warning ("could not list ... --list failed") cannot distinguish a broken `CC_PY` from a locked device or a different firmware reply.
- Fix: send stderr to `$D/reg/cc-list-$1.err` and name that file in the message.

## Nit

- **N1.** selftest.sh:~499-503: `for bad in ... ""` followed by `[ -z "$bad" ] && continue` is dead code. An empty `CC_WALLET` means "unset" under `${CC_WALLET:-}`. Neither a space nor a non-ASCII character is in the table.
- **N2.** run.sh sign_send: the no-JSON fallback also fires when the helper was killed after the stxn was sent. hwi then re-sends `stxn`, and the device may show a second approval. The helper itself always prints JSON, so only a kill or an interpreter failure triggers this. Accepted.
- **N3.** `msls` reply format (a JSON string versus a list) is checked only against the fake in test_cc_named_sign.py. The code handles both, and a failure only produces the "could not list" warning. Confirm once on a device.

## Checked and found clean

- **Fix coverage.** r1 M1 (stage name tests), M2 (CC_WALLET charset and several-member refusal), M3 (plain-assignment `|| exit 1`), M4 (README and pause say SD only), M5 (limit 30 in the helper and README), M6 (no-JSON fallback, labelled), M7 (README and pause tell the operator to delete earlier enrollments), M8 (README section), N2/N3 (documented in the docstring and README), N4 (`Miniscript wallet not found`), N5 (the offline check now uses plain python3 and no longer skips), N6 (documented). r2 m1 (per-device try/except, empty serial skipped), m2 (`--list` warning and pause text), m3 (the "not enumerated as a Coldcard" label), n1 (`-le 30`), n2 (close test).
- **set -e pitfalls.** `ccn=$(cc_name_for ...) || exit 1` and the cn/n/cn assignments are correct: die exits the substitution, and `|| exit 1` stops the stage.
  heir_early runs in a `( )` subshell whose non-zero exit trips `set -e` in the parent. `cc_existing_warn` ends with `return 0` on every path. `[ -z "$names" ] || say` is safe.
- **cc_name_for charset.** `[A-Za-z0-9_-]{1,30}` accepts every default name (`m15-<hex4>-e<E>s<S>`, at most 16 characters at the current sizes). The only other input is `CC_WALLET`, which appears nowhere outside run.sh, selftest.sh and README (no existing caller passes a dot or a slash).
- **jq duplicate check.** `index($n)` on the array is an exact element match: `b` is not found in `["a","bb"]` or `["a","abc"]`.
- **unittest tests.** They are not vacuous. `Dev.sent[0]` is compared byte-for-byte with the stxn layout, and the close and open-order assertions are exact.
- **README.** Matches run.sh: default `CC_PY`, `.cc.err` path, route labels, register-time listing, the heir re-run name.
