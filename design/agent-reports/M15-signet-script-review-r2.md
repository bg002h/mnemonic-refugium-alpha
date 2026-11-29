# M15 signet rehearsal scripts: independent review r2

Scope: `git diff 7dcd306 -- scripts/signet-rehearsal` at 914d9ea (run.sh 375 lines, jade.py 69, README 116). One question: will the scripts do what they and the README claim against a synced signet node with Coldcard Mk5 / Jade, and where would they break, silently mis-report or give a false PASS? Plus the r1 C1-C5 / I1-I7 resolution check.

## Method and what was run

- Offline, WORK=/scratch/m15-offline/r2 (fake depth-3 tpubs from fakekeys.py; read-only `getblockcount`/`getblockchaininfo`/`deriveaddresses`/`createpsbt`/`utxoupdatepsbt`; no wallets, no devices):
  - run.sh `xpubs card addresses` for main owner-heir (`MEMBERS="0:0 1:0"`), q13-addwait/pruned/twoseat (their env replicated from `stage_q13`) and the heir card (env replicated from `stage_heir_card`, L = tip+20 = 324735).
  - The calls watch/register would make, run by hand with the same flags: `mr member --for-spend`, `--as policy`, `--as descriptor`, each with `--beyond-horizon` / `--lockup-slot` / `--accept-deadline` where run.sh adds it. All rc 0. For every one of those members, Core `deriveaddresses` on `.[0].desc` equals `mr address` index 0, so the I1 assertion holds on correct input. Policy templates: pruned `wsh(pk(@0/<2;3>/*))`, addwait `wsh(andor(pk(@0/<2;3>/*),and_v(v:older(3),1),...))`, twoseat `thresh(2,...@0,@1,@2...)`, heir `after(324735)`. jade.py's regexes match. The `policy key` lines carry device-form xpubs, the same text as the keys file.
  - `mr address` on the heir card with `--accept-deadline` still answers at heights L-1 and L+5.
  - HWI `PSBT` round trip of a Core 31.1 `utxoupdatepsbt` output: identical, so `signed = result != psbt` is not fooled by re-serialization for that shape.
- Bash behaviour checked under a pty (`script -qc`) with set -euo pipefail:
  - `j=$(f 2>&1)`, where f calls `read -r -p`: the prompt text is captured into `$j` and is never shown.
  - `[ "$(head -c 5 file)" = psbt ]` on a binary PSBT: false.
  - A `for` loop whose last command is `[ -n "" ] && ...` does not trip set -e.
- Sources read, not recalled:
  - hwilib 3.2.0: `commands.py` L186-199 (signtx), `devices/coldcard.py` L121-196 (L195 prints `Waiting for OK on the Coldcard...` to stderr), `_cli.py` L262 (`logging.basicConfig(level=WARNING)`).
  - jadepy 1.0.41: L842 auth_user, L1116 register_descriptor, L1147-1215 get_receive_address (branch = multipath index), L1980 sign_psbt, L30 (`logger.warning('BLE scanning/connectivity will not be available')`). That warning fires on import in /scratch/venvs/jade-client because aioitertools is missing; I checked that it goes to stderr.
  - Jade firmware source /scratch/code/Jade (1.0.38-46): `docs/index.rst` L636 says "'descriptor_name' ... must be less than 16 characters long"; `main/descriptor.h:10` has `MAX_DESCRIPTOR_NAME_SIZE 16`; `main/process/sign_psbt.c` L998-1002 shows "There are no relevant inputs to be signed" and then returns the PSBT unchanged (L666: "does not necessarily indicate that signatures were added").

## Critical

**C1. Every Jade display is recorded as `mismatch` and the run dies; every Jade call waits behind a prompt nobody sees.** Locations: run.sh:63, 202, 225, 249.
- Cause:
  - `jade()` runs `pause` (a `read -p`, prompt on stderr) and then jade.py. Every call site captures it as `x=$(jade ... 2>&1)`.
  - So the prompt `>> connect and unlock the Jade ... press enter when done` goes into the variable instead of onto the terminal.
  - The same capture also takes jadepy's import-time warning, `No module named 'aioitertools'` / `BLE scanning/connectivity will not be available`, which is on stderr in this venv.
- Display failure: at L225, `$j` is `<prompt><warning lines>tb1q...`. It can never equal `$a`, so each Jade gets `record display ... mismatch` with `bad++`, and L233 dies with "device address mismatch(es)".
  - This happens even when the Jade showed the right address. The results.tsv row is false.
  - The default stage list (`... register display fund`) can therefore never reach `fund` once `JADE_FPS` is set.
  - Reproduced with a stub under a pty: `captured=[>> connect — press enter when done tb1qADDR]`, then MISMATCH.
- Register and sign: the operator sees no prompt and the script looks hung until Enter is pressed blind.
  - Register `ok` notes and refusal notes carry the prompt and warning text.
- Fix:
  - Call `pause` before the capture, not inside `jade()`.
  - Capture only stdout (`j=$("$JADE" "$HERE/jade.py" address ... 2>"$D/jade.err")`), and compare the last line or a strict `^tb1[0-9a-z]+$` match.
  - In jade.py, `logging.getLogger('jadepy').setLevel(logging.ERROR)` before the import, or install aioitertools.

**C2. A Coldcard that signs over USB is recorded as `refused` and its signature is dropped.** Location: run.sh:253-260.
- Cause:
  - `out=$("$HWI" ... signtx "$p" 2>&1 || true)` merges stderr.
  - For every Coldcard sign, hwilib `devices/coldcard.py:195` prints `Waiting for OK on the Coldcard...` to stderr.
  - `jq -e '.signed == true' <<<"$out"` then fails to parse: rc 5, reproduced with that exact text in front of `{"psbt":...,"signed":true}`.
  - The script falls into the "hwi did not sign" branch, which displays the whole JSON, signed PSBT included, as the error.
  - It then asks for a file path the operator does not have. Enter gives `record ... refused` with a note that literally says `"signed": true`, and `q` stays empty.
- Effect:
  - spend, migrate and heir_early/heir_final cannot complete on the USB route of either Mk5, which are the partition's main signers.
  - The Q5/Q4 signing rows record refusals that did not happen.
  - The r1 I6 fix is defeated by the switch from `2>/dev/null` to `2>&1`.
- Fix: send stderr to a file (`2>"$D/psbt/$n-$fp.hwi.err"`) and parse stdout only. Show the stderr file in the prompt when signing failed.

## Important

**I1. The manual (SD) signing route misreads a binary PSBT, so combinepsbt fails and the run exits.** Location: run.sh:258.
- `[ "$(head -c 5 "$f")" = psbt ]` compares `psbt\xff` to `psbt`, which is never equal (reproduced: `binary-NOT-detected`).
- A binary PSBT (the Coldcard SD output) goes to `tr -d ' \n\r'` and is put raw into the combinepsbt JSON. Core rejects it, and `c=$(cli combinepsbt ...)` exits under set -e after all the device sessions are done.
- Together with C2, the Coldcards have no working signing route except a hand-saved base64 text file.
- Fix: `[ "$(head -c 4 "$f")" = psbt ]` (or `cmp -n 5` against `printf 'psbt\xff'`). Check `[ -r "$f" ]` first and re-prompt, so a mistyped path does not kill the run (Minor in its own right).

**I2. Q13 Jade registrations are refused because the name is too long; the refusal is recorded as the signer's answer to Q13, then display dies.** Locations: run.sh:202, 225.
- The name is `m15-$CASE-$e-$s`. Jade requires fewer than 16 characters (docs L636; `MAX_DESCRIPTOR_NAME_SIZE 16`).
- The q13 names are 18 to 19 characters: `m15-q13-pruned-0-1` is 18, `m15-q13-addwait-0-1` is 19, `m15-q13-twoseat-0-1` is 19.
- So every q13 Jade register lands in results.tsv as `register ... refused`, which is exactly the Q13 measurement, with the cause buried in the note.
- Display then fails (`jade address` on an unknown name), and the q13 stage dies after its first case.
- main (`m15-main-0-0`, 12 characters) and heir (12) fit. Any longer `CASE`, or an epoch/slot of two digits each with a 6-character case, would not.
- Fix: a short name such as `m15<case-initial><e>.<s>` or a hash, capped at 15 characters with an assert, and the name written to `reg/` for the operator.

**I3. A Jade that signs nothing is recorded `sign ok`, and its unchanged PSBT counts as a signature.** Locations: run.sh:249, 263, 265; jade.py:53-56.
- Jade firmware returns the PSBT unchanged when it has no relevant inputs (sign_psbt.c L998-1002, L666).
- jade.py writes it out, and run.sh records `ok` and adds it to `parts`.
- So the README's "no signature at all" stop (README L112, run.sh:265) does not fire for the Jade route. The Q5 signing row is a false PASS. Only finalizepsbt catches it, and only when no other signer completed the threshold.
- Fix: in jade.py, `sys.exit('jade.py: signed nothing')` when `out == raw`. Better, compare the PSBT_IN_PARTIAL_SIG / TAP_SCRIPT_SIG counts before and after.

**I4. Display and register treat a device that holds no seat in the member as a failed device.** Locations: run.sh:200-208, 223-231.
- Each loop offers every fingerprint in FPS every member. In q13 pruned (slot 1 `keep off` → `wsh(pk(@0/<2;3>/*))`), the heir device has no key.
- A Jade there correctly refuses `register_descriptor` ("datavalues ... must include an entry for the Jade signer", docs L637). That is recorded as a signer refusal for Q13.
- Display then records `mismatch` and dies (L233). This was a Minor in r1; it now aborts the run because display asserts.
- Fix: take the member's fingerprints from the `policy key @i: [fp/` lines of `reg/policy-$e-$s.txt` and iterate only those (record `n.a.` for the rest).

**I5. Nothing in `reg/` can be imported by a Coldcard, so a hand-edited import failure gets recorded as the Coldcard's Q4/Q5 answer.** Locations: run.sh:188-198, 205.
- The comment says "the files in $D/reg go by SD card or QR". But both files are `2>&1` captures of mr's whole report (notes, warnings, sweep recipe).
- `desc-*.txt` has split `receive:`/`change:` descriptors, not one `<M;N>` descriptor.
- Its keys are in the card's xpub form. mr's own first line says this form "will not match a device's or an mk1 plate's xpub text" (verified offline: `tpubDC2Q4x...` vs device `tpubDCcvsk...`).
- The operator has to build the import by hand. A Coldcard refusal of a malformed or card-form file then lands in results.tsv as the Coldcard's answer to Q4/Q5, which is exactly what M15 measures.
- r1 filed this as a Minor; it is raised here on the new evidence of the card-form keys.
- Fix: write `reg/coldcard-$e-$s.txt` holding the policy template with each `@i` replaced by its `policy key @i` record (device form, `<M;N>/*` kept), checksummed with `getdescriptorinfo`. Keep mr's stderr out of the `reg/` files.

## Minor

- run.sh:318-328. heir_early checks `h < L` once at the start. Signing and device interaction follow, and broadcast is unconditional. If the tip reaches L meanwhile, the spend is accepted, recorded `FAIL`, and the early half is lost (a new heir card, funding and genesis rescan are needed). Re-check the tip right before `sendrawtransaction`, and skip the broadcast when `tip >= L`.
- run.sh:310. `HEIR_BLOCKS=20` (about 200 min) has to cover a genesis rescan of a new wallet, register/display on the devices, the faucet and 1 conf. State this in the README, or raise the default.
- run.sh:56, 172. Wallets are created without `load_on_startup=true`. After a node restart (spend, migrate and heir run on later days), `w` fails with "not loaded"; only stage_watch has the `loadwallet` fallback. Pass `load_on_startup=true`, or loadwallet in `w()`.
- run.sh:19-20. The script `cd`s to its own directory, so relative `KEYS_FROM`, `WORK` or SD file paths resolve against scripts/signet-rehearsal, not the caller's directory.
- run.sh:304-306, 347-360. The operator's `TEMPLATE`, `HAND_ARGS`, `CREATE_ARGS`, `LABELS`, `ROLESPEC` and `SLOTS` leak into `q13`/`heir_card` cases that do not set them. For example, a `TEMPLATE` exported for main would make q13 pruned/twoseat build the wrong card. Clear them in `in_case`, or `unset` per case.
- jade.py:42. `create_serial()` takes the first Jade-like serial port (VID/PID list includes generic CP210x/CH340/FTDI). The connected unit's fingerprint is never compared with `fp`, and `jade()`'s pause does not name which fingerprint or seed to load. Check the fingerprint (`get_xpub`/`get_version_info` + compute), or at least print `fp` in the pause.
- TRACE coverage, carried from r1 and not claimed by the README:
  - No stage for the "Jade 16 registrations" half of m15_signet_liana_key_label.
  - The `-tr` internal-key check is only pause text.
  - The m15_signet_signer_export_pr `m/Pr'/0'/k'` "signer test" is an xpub export only.
  - The plan's "spec's line for each seat held by a non-English seed" is not mentioned. Say "n/a: all seeds English".
- scripts/signet-rehearsal/__pycache__/jade.cpython-313.pyc is committed. Remove it and add a .gitignore (Nit).
- Secret handling: none found (tpubs only). Non-gating.

## r1 resolution

| r1 | Status | Evidence |
|---|---|---|
| C1 plates | resolved | stage_card evals each `kit mk1 plate for seat @j` `mk encode` call into `$D/plates.txt`. member/address use it; all member forms rc 0 offline for main, q13 ×3 and heir. |
| C2 create flags | resolved | L137-138: `--no-other-cards-on-these-paths`, `--role` per preset, `--seat-map` from LETTER, slot table default `--preset classic`, `--reorder-slot` for 3of5. Offline create rc 0. |
| C3 account per seat, per-COIN files | resolved | L114 `m/499h/${COIN}h/${j}h`; L106/L111/L119 `keys-coin$COIN.txt` via `.new` + mv; card reads `keys-coin1.txt` only. |
| C4 q13 rows / lockup / twoseat | resolved | The rows file holds only slot 1. addwait passes `--lockup-slot` at create and through HAND_ARGS. twoseat uses LABELS `bacon bacon gas zebra` with `--same-seed`. All three create and give `mr == Core` offline. (New I2 and I4 affect the Jade half of q13.) |
| C5 --beyond-horizon | resolved | `hand()` adds it for e ≥ 1. Member 1:0 `--as policy`/`--as descriptor`/address rc 0 offline. |
| I1 display asserts | partially | mr == Core is asserted (L221, verified equal offline). The Jade == mr assert exists, but C1 makes it always fail: false FAIL, not false PASS. |
| I2 import | resolved | One `importdescriptors` call (L180-184), `-rpcclienttimeout=0`, `all(.success)` asserted, die otherwise. |
| I3 q13 own import | resolved | Each case runs `xpubs card addresses watch register display` in `$WORK/q13-<case>` with its own wallet `m15-q13-<case>`. |
| I4 heir reachable, refusal/acceptance asserted | resolved | Own card with `after(tip+HEIR_BLOCKS)` (offline: `after(324735)`). heir_early requires rc ≠ 0 and `non-final`; heir_final requires acceptance at `tip >= L`, consistent with IsFinalTx (nLockTime < tip+1). The `grep && echo` false-return is gone. Race: Minor above. |
| I5 refusals recorded | resolved for Jade register/sign and the manual path | jade.py catches all exceptions and exits with text; run.sh records `refused`. (C2: HWI-route successes are now also recorded as refusals.) |
| I6 HWI exit 0 | partially | getxpub: `jq -er '.xpub // empty' ... || die` resolved. signtx: the `.signed == true` check is present but never sees clean JSON from a Coldcard (C2). |
| I7 default stages | resolved | DEFAULT stops at `fund`; card and plates persist per case; README L90-93 says so. |

## Verdict

Not ready for a device run: 2 Critical, 5 Important, 7 Minor, 1 Nit (the secret-handling nil is not counted). Every r1 Critical is resolved, and I1/I6 are only partly resolved. Every signer path except a hand-saved base64 file fails, because merging stderr into captured output breaks the Jade and Coldcard-USB routes (C1, C2), and the SD route misreads binary PSBTs (I1).
