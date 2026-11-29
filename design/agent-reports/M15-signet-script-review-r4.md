# M15 signet rehearsal scripts: independent review r4

Scope: fold 64ef165 (run.sh +10/-5; jade.py and README unchanged since 8d1370a). The question: after the fold, does run.sh have any Critical or Important defect (a break, a silent mis-report or a false PASS) against a synced signet node with Coldcard Mk5 / Jade? Are r3 N-I1 and N-I2 resolved, and did the fold regress anything?

## Method

- Read `git show 64ef165` and all 414 lines of run.sh at HEAD, plus jade.py.
- Offline, WORK=/scratch/m15-offline/r4 (a copy of r3's work dir with results.tsv and `reg/jade-*` removed). Read-only RPCs only. No wallet was created and no device was used.
  - `env -u FPS … bash run.sh display` gives `set FPS to the device fingerprints (seat order): no device would be checked`, rc 1.
  - `register display` with FPS="a0000000 a0000001", JADE_FPS=a0000001, a refusing stub Jade, and the Coldcard prompts answered gives rc 0. The rows are:
    - `register a0000000 ok`
    - `register a0000001 refused …`
    - `display a0000000 ok`
    - `display a0000001 n.a. not registered on this Jade`
    - `reg/jade-a0000001-0-0` contains `refused`.
  - Stale state, with `reg/jade-a0000001-0-0` = `ok` and a stub that fails `address`: display records `mismatch "jade: error: …"` and dies with `1 device address mismatch(es)`, rc 1. A registered Jade that cannot show the address is still a loud stop.
- Reasoned, not run (it would need `watch` to create a wallet):
  - The r3 trigger was `bash run.sh heir_card` with FPS unset. in_case now runs stage_register, which calls `need_fps` first. `die` exits the in_case subshell with 1. That subshell is a plain command in stage_heir_card, and stage_heir_card is a plain command in the main loop, so errexit stops the run. No stage is called in a conditional context, so errexit is never suppressed.
  - The same holds for each q13 case, but xpubs `${FPS:?}` already stops those.
  - sign_send: `[ -n "${SIGNERS:-}" ] || need_fps` stops when both are unset. heir_early passes SIGNERS=HEIR_FP, so it is unaffected.

## Critical

None.

## Important

None.

## Minor

**r4-M1. A Jade transport or unlock failure at register is recorded as `refused`, and display now turns it into a quiet `n.a.`** run.sh:213-214, 254-255; jade.py:45-47, 69-74.
- jade.py exits non-zero with one message for every failure:
  - a device refusal;
  - `create_serial` finding no Jade (`SerialException`);
  - `auth_user` returning False ("Jade not unlocked for testnet");
  - a pinserver network error.
- run.sh records each of these as `register … refused` and writes `refused` to the status file.
- Before the fold, the following display call failed and stopped the run as a (false) mismatch. The fold, as r3 asked, now records `n.a.` and continues.
- Scenario: the operator presses Enter at `jade_pause` before the PIN/pinserver unlock finishes. results.tsv then shows a Q5 `refused` for a Jade that never saw the policy, and nothing stops the run.
- Why only Minor: the note column carries the jade.py message (`SerialException…` / `not unlocked`), so a reader of the row can tell. The result column itself is wrong for Q4/Q5 tallies.
- Fix:
  - jade.py exits with a distinct code (e.g. 2) for connect/auth failures (L45-47, and exceptions raised before the command runs).
  - On that code, run.sh records `error` (or re-prompts and retries) instead of `refused`. Only a genuine device refusal writes `refused`.

**r4-M2 (residual of r3 N-I1, not a regression). FPS set but disjoint from the member's fingerprints still passes register/display with every device `n.a.`** run.sh:209-210, 252-253.
- r3's secondary fix (die when no FPS fingerprint holds a seat in the member) was not taken.
- The trigger is narrow:
  - xpubs builds the keys from FPS, and an uppercase FPS already stops in xpubs (hwilib exact-lowercase compare).
  - Unlike r3's case, every device gets an explicit `n.a. no seat in this member` row.
- Fix: after the loop, die if the member had zero non-`n.a.` rows.

## Nit

- README L28: the FPS row does not list `heir_card` (or q13) among the stages that need it. It is now loud (need_fps), so this is documentation only.

Known r1-r3 Minors/Nits were not re-checked beyond confirming the fold does not touch them. The fold changed only run.sh lines 71-72, 201, 213-214, 241, 254-256 and 279.

## r3 resolution

| r3 | Status | Evidence |
|---|---|---|
| N-I1 FPS unset: register/display/sign check nothing, exit 0 | **resolved** | `need_fps` (L72) at the start of stage_register (L201) and stage_display (L241), and in sign_send when SIGNERS is unset (L279). Offline: display with FPS unset gives rc 1 with the message, and the controller verified the same for register. The heir_card path is now stopped (reasoned above). `fps_unique` dropped `:?`. Its only callers are the three guarded sites, so `set -u` cannot silently empty the loop. Disjoint-FPS residual: r4-M2. |
| N-I2 refused Jade registration becomes a false display mismatch and stops the run | **resolved** | L213-214 write `ok`/`refused` per `$D/reg/jade-<fp>-<e>-<s>` (per case, member and fingerprint). L254-255 record `n.a.` without counting `bad` for a Jade whose status is not `ok`. A registered Jade that errors or differs is still a counted `mismatch` and stops the run (stale-ok test, rc 1). Offline refusing stub: rc 0 with the rows listed above. q13 now continues past a refusal in its first case. Transport-as-refusal classification: r4-M1. |

## r2 / r1 spot-check

The fold touched none of the lines carrying r2 C1, C2, I1-I5 or r1 C1-C5, I1-I7. Specifically:
- the jade() stderr redirect (L65) and jade_pause outside captures (L212, L258, L285);
- signtx stderr kept apart from the JSON (L291);
- the binary PSBT check (L297);
- jname < 16 (L68);
- `n.a.` for fingerprints with no seat (L210, L253);
- coldcard_file (L227-237);
- plates and create (L136-164);
- `--beyond-horizon` (L100);
- the q13 rows (L386-403);
- the import assert (L193);
- the getxpub `jq -er` (L124);
- DEFAULT stages (L407).

The offline run exercised register, coldcard_file and display end to end and showed mr = Core asserted. Everything stays **resolved**. r1 I1/I5 and r2 I4 lose the gaps r3 attached to them, apart from the residual r4-M2.

## Verdict

Ready for the device run on this question: 0 Critical, 0 Important, 2 Minor (r4-M1 transport failure recorded as `refused`; r4-M2 disjoint-FPS residual), 1 Nit. r3 N-I1 and N-I2 are resolved, with no regression found.
