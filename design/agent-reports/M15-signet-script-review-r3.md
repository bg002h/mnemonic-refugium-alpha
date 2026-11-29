# M15 signet rehearsal scripts: independent review r3

Scope: `git diff 7dcd306 -- scripts/signet-rehearsal` at 8d1370a (run.sh 409 lines, jade.py 74, README 116). The question: against a synced signet node with Coldcard Mk5 / Jade, where would the scripts break, silently mis-report, or give a false PASS? Also: are r2 C1, C2, I1-I5 resolved, and do r1 C1-C5, I1-I7 stay resolved?

## Method and what was run

- Offline, WORK=/scratch/m15-offline/r3, keys /scratch/m15-offline/keys.txt (fake a0000000/a0000001 tpubs). Read-only RPCs only, with no wallets and no devices.
  - `xpubs card addresses register` with FPS unset: rc 0. register prints `run.sh: line 71: FPS: parameter null or not set` and writes no device rows. `bash run.sh register` alone: rc 0. A minimal script confirms that a `${FPS:?}` failure inside `for x in $(f)` does not trip errexit.
  - `import-0-0.json` was written by `mr member --for-spend` by hand, not by stage_watch. Then `register display` ran with FPS="a0000000 a0000001", JADE_FPS=a0000001 and JADE= a stub that prints a warning on stderr and the right address on stdout:
    - rc 0. Jade rows: `register ok m15-0d6e-0.0: true` and `display ok tb1q…`. This confirms the r2 C1 fold.
  - Same run with the stub refusing (register exit 1, address exit 1):
    - results.tsv has `register refused` and then `display mismatch "jade: error: … expected tb1q…"`.
    - The run dies with `1 device address mismatch(es)`, rc 1.
- Sources read:
  - hwilib 3.2.0:
    - commands.py L161-166: the fingerprint match is an exact string compare against lowercase `.hex()`.
    - commands.py L199: `signed = result != psbt`.
    - coldcard.py L136-195: the only stderr print is L195.
    - devices/jade.py L130-160: a Jade not in READY/TEMP state cannot be unlocked without networking.
    - `requests` is not installed in the HWI uv env, but it is in /scratch/venvs/jade-client.
    - `hwi --fingerprint deadbeef getxpub` gives empty stderr and the error JSON on stdout.
  - jadepy 1.0.41:
    - L159-174: `__enter__` connects.
    - L1116: register_descriptor overwrites a record with the same name.
    - L1211-1215: descriptor_name takes (network, branch, pointer).
    - L1980: sign_psbt returns a bytearray, so `out == raw` against bytes compares content.
  - Jade firmware /scratch/code/Jade:
    - `storage_key_name_valid` (storage.c L396): isgraph characters, length < 16. So `m15-xxxx-e.s` is valid.
    - MAX_DESCRIPTOR_REGISTRATIONS 16.
  - Jade name prefixes from `sha256(CASE)[:4]`: main 0d6e, heir f85b, q13-pruned 04b0, q13-addwait 7581, q13-twoseat d5ce. All distinct.

## Critical

None.

## Important

**N-I1. Without FPS, register and display check no device and exit 0 (false PASS).** run.sh:71, 208, 251 (and 277).
- `fps_unique` expands `${FPS:?}` inside `$(...)`, and that substitution is the word list of a `for`. The `:?` exit only ends the subshell, and errexit does not apply to a `for` word list. The loop runs zero times and the stage returns 0. Reproduced above, rc 0.
- Effect:
  - register records nothing.
  - display asserts mr = Core but offers the address to no device and passes.
  - The README's "a Jade showing a different address" stop cannot fire, and results.tsv has no Q5 rows for the member.
- Plausible trigger: `bash run.sh heir_card`. Its keys default to `KEYS_FROM=$WORK/main/keys-coin1.txt`, so xpubs needs no FPS, and the README never says heir_card needs FPS. The heir member is then never registered or displayed, and the run reports nothing wrong.
  - It surfaces later only as an unrelated-looking Jade or Coldcard refusal in heir_early.
- The same silent zero applies if `member_fps` matches no line: a FPS/policy fingerprint case or format difference makes every device `n.a.`.
- sign_send's empty list does die (`no signer signed`), so signing is loud.
- Fix:
  - `local fl; fl=$(fps_unique)` as its own statement (errexit then applies), or `: "${FPS:?…}"` at the start of stage_register, stage_display and sign_send.
  - Per member, die when no fingerprint in FPS holds a seat (`mf` blank, or zero devices not `n.a.`).
  - Add heir_card to the FPS row of the README table.

**N-I2. A Jade registration refusal is recorded correctly, then display records it as an address `mismatch` and kills the run.** run.sh:212-213, 253-257, 264.
- The refusal is the data the README says is "recorded, not fatal" (Q4/Q5/Q13). But display then calls `jade address` on the unregistered name.
  - It gets `error: …`, records `display … mismatch "jade: error: …; expected …"`, and dies.
- Reproduced with the refusing stub: rows `register refused` then `display mismatch`, rc 1.
- Effect:
  - The results.tsv row claims the Jade showed a different address, which it never did.
  - The default run never reaches `fund`.
  - In q13, a refusal in the first case (pruned) aborts stage_q13 before addwait and twoseat, so those Q13 measurements are lost. The README lists Jade taproot as unconfirmed and `<2;3>`/`<34;35>` multipath as an open Q4 question, so refusals are expected outcomes, not edge cases.
- This is what remained of r2 I2's second half after the name-length cause was fixed.
- Fix: have register write each fingerprint's outcome (e.g. `$D/reg/status-$e-$s.tsv`). In display, record `n.a. "not registered: <reason>"` for a fingerprint whose register result was not `ok`, without counting it in `bad`. Keep `mismatch` and the stop for a registered Jade that returns a different address.

## Minor

- run.sh:84. `record` accepts an empty result: the operator pressing Enter at the result prompt (easy right after a `pause` Enter) writes a row with a blank result column. Seen in the offline run (`register 0,0 a0000000 <blank> ok`). Re-prompt until the answer is one of ok/refused/mismatch/n.a.
- run.sh:289, 294. When hwi crashes (empty stdout), `jq -r '.error // …' <<<""` prints nothing with rc 0, so the prompt shows `()` and the `.hwi.err` file is never shown. The refusal note then records an empty `$out`. On a JSON error, the note records the whole JSON, which can include a PSBT. Show the `.hwi.err` tail when `.error` is empty, and record `.error` rather than `$out`.
- run.sh:62, 82-86; README L102-103, 169-177. Devices are identified only by fingerprint, but every partition seed is on a Mk5, so a Jade can only hold a seed whose fingerprint a Mk5 also has.
  - `JADE_FPS` then sends every device with that seed to jade.py. Covering both the Jade and the Mk5 needs two runs with different JADE_FPS, and the README does not say so.
  - results.tsv's device column cannot tell the two apart. Jade rows carry no device or firmware marker (e.g. `sign ok` has no note).
  - Add the route (jade/hwi/manual) to the note, and document the two-run procedure.
- README L91-92, L102. In the HWI 3.2.0 uv env, `requests` is absent, so `hwi getxpub` cannot unlock a locked Jade (devices/jade.py L148-151: DeviceNotReadyError). A locked Jade also has no enumerable fingerprint, so the xpubs stage dies with "Could not find device". This is loud, but the README does not say that Jade xpubs need the Jade already unlocked (or `requests` in HWI's env).
- Nit: README L134-137 says register is "Not yet run". The r2 fold gate and this review ran it offline with the Coldcard prompts answered and a stubbed Jade.

Known r1/r2 Minors (heir race, HEIR_BLOCKS, load_on_startup, relative paths after `cd`, env leakage into in_case, jade.py fingerprint check, TRACE coverage gaps, __pycache__) are not re-reported: the fold made none worse. N-I1 is new, not a re-report: it was already present at 914d9ea (`for fp in $(tr … <<<"${FPS:?}" …)`) and r2 missed it.

## r2 resolution

| r2 | Status | Evidence |
|---|---|---|
| C1 Jade prompt and warning captured | resolved | `jade()` (L65) sends stderr to `$D/jade.err`. `jade_pause` runs outside every capture (L211, L254, L280). display takes `tail -1` of stdout. Stub run with a stderr warning: `display ok`. |
| C2 hwi signtx stderr merged | resolved | L286: stderr goes to `$D/psbt/$n-$fp.hwi.err` and stdout is parsed. coldcard.py L195 is the only stderr print on that path. (Error-display Minor above.) |
| I1 binary PSBT | resolved | L292 `head -c 4` = `psbt`. Unreadable path: L291 dies (the re-prompt is a deferred Minor). |
| I2 Jade name length | resolved | `m15-<4 hex>-e.s`, asserted < 16 (L68). The characters pass firmware `storage_key_name_valid` (isgraph, < 16). The five case prefixes are distinct. The display-after-refusal half remains as N-I2. |
| I3 Jade signs nothing | resolved | jade.py L59-60: `out == raw`, where bytearray == bytes compares content, gives exit "signed nothing", and run.sh records `refused`. |
| I4 devices without a seat | resolved, with a gap | L207-209 and L250-252 record `n.a.` for fingerprints absent from `policy key` lines. When FPS is empty, or no line matches, every device is skipped silently (N-I1). |
| I5 Coldcard import file | resolved | `coldcard_file` substitutes device-form keys into the template, keeps `<M;N>/*`, and adds a Core checksum. Offline: `wsh(or_d(pk([a0000000/499'/1'/0']tpub…/<0;1>/*),…))#ysfslqtu`. mr stderr goes to `policy-*.err`. |

## r1 resolution (still)

| r1 | Status |
|---|---|
| C1 plates | resolved (L152-162 unchanged; card/plates ran offline) |
| C2 create flags | resolved (L137-147; offline create rc 0) |
| C3 account per seat, per-COIN files | resolved (L114, L122, L125-127) |
| C4 q13 rows / lockup / twoseat | resolved (L381-397). N-I2 can stop q13 after its first case on a real refusal. |
| C5 --beyond-horizon | resolved (L99) |
| I1 display asserts | resolved for mr = Core and Jade = mr (Jade compare now effective, stub-verified). Can be bypassed with zero devices (N-I1). |
| I2 import asserted | resolved (L190-192) |
| I3 q13 own import | resolved |
| I4 heir reachable, assertions | resolved (race is a deferred Minor) |
| I5 refusals recorded | resolved at register/sign. Display turns a register refusal into a fatal mismatch (N-I2). |
| I6 HWI exit 0 | resolved (getxpub `jq -er`; signtx parses clean stdout with `.signed == true`) |
| I7 default stages | resolved |

Safety (e): guard runs before every stage except `fund`, which does not broadcast, and inside heir_*. Every broadcast follows a guard. No seed words are taken or written. fpcheck stops on a label/fingerprint change, but KEYS_FROM bypasses it (by design). Seed partition (f): SEATS, LETTER and ROLES match the README table.

## Verdict

Not yet ready for a device run: 0 Critical, 2 Important (N-I1 silent zero-device register/display; N-I2 a registration refusal becomes a fatal false `mismatch`), 4 Minor, 1 Nit. Every r2 C/I and every r1 C/I is resolved; r2 I4 and r1 I1/I5 carry the two new gaps.
