# M15 signet rehearsal draft: independent review

Scope: scripts/signet-rehearsal/{run.sh,jade.py,README.md} (uncommitted). Question: do they do what their comments and README claim against a synced signet node and Mk5 / Jade?
Method: read all three files; ran `mr` (/scratch/cargo-target/mr-m15/debug/mr) against two synthetic depth-3 tpubs at m/499'/1'/{0,1}' (own generator, no devices, no wallets, no run.sh stages) with the node tip (height 324710, mediantime 1790985704); read HWI 3.2.0 `_cli.py`/`commands.py` and jadepy. Scratch files live in the session scratchpad, not the repo.

Verified-by-run facts used below (mr output shapes are fine where not listed): `mr member --as policy` stdout has `policy template: ...` and `policy key @i: [fp/499'/1'/i']tpub...` lines (jade.py regexes match). `--for-spend` stdout is a 2-element importdescriptors array (receive `.[0]`, change `.[1]`, range [0,999], timestamp 0), so `.[0].desc` is right. `mr address` prints `address (receive, index N): tb1q...`. The card is the single `mr1...` line under `card:`; `grep -Eo 'mr1[0-9a-z]+'` finds exactly it. `mr create` accepts `[fp/499h/1h/kh]tpub` records with `h` notation. Node: chain signet, not IBD, estimatesmartfee works (so fee estimation is not a finding today).

## Critical

**C1. member/address/--as policy refuse xpub records, so stages 3, 4, 5 (and everything after) cannot run.** run.sh:95,98,117,118,137 pass `--keys-file $WORK/keys.txt` (records from stage_xpubs). Reproduced: `mr member ... --for-spend` -> `member --for-spend takes mk1 plates as keys; a [fingerprint/path]xpub record is a key only in create, upgrade and verify`; `address` and `--as policy` -> `seat @0, letter B: no seed and no plate given`. Fix: after stage_card, mint one chunked plate set per seat (`mk encode --xpub X --origin-fingerprint FP --origin-path "m/499'/1'/J'" --policy-id-stub STUB`, STUB from create's `(0, 0) stub:` line; `mk` 0.13.0 is on PATH) into `$WORK/plates.txt` as `@J=<strings joined by spaces>` lines (this exact shape was accepted by member/address), and use plates.txt in stages 3-5, q13. mk prints extra lines (`group size`, `note`): grep `^mk1` and join. Without this the README flow is unrunnable.

**C2. `mr create` cannot succeed as drafted (run.sh:84-85).** Beyond the slot table the comment mentions, it also hard-requires (each reproduced as a refusal): `--no-other-cards-on-these-paths` (or `--sibling`), one `--role name=creator|heir|cosigner:LETTERS` per participant (letters, not indices: `--role owner=creator:B --role heir=heir:P`), and a seat letter source (`--seat-map B,P` or `--word1`/`--seeds`). A working owner-heir call: `mr create --network signet --template-preset owner-heir --keys-file keys.txt --height H --time T --preset classic --no-other-cards-on-these-paths --role owner=creator:B --role heir=heir:P --seat-map B,P` (rc 0). Fix: derive `--seat-map` from SEATS labels via a label->letter table (README table), default `--no-other-cards-on-these-paths` for a rehearsal, and take roles from a per-preset table or `CREATE`. README's Env list (`FPS MEMBERS CARD PRESET`) hides all of this.

**C3. stage_xpubs puts every seat at the same account (run.sh:70 `k=${ACCT:-0}`).** mr requires seat j at m/499'/1'/j' (reproduced: `record 2 is at m/499'/1'/0', not at this seat's path m/499'/1'/1'`). Any preset with >1 seat fails at create. Fix: `k=${ACCT:-$j}`. Related: `: > keys.txt` (line 66) is truncated on every run, so the comment's "rerun with COIN=0" (line 63, TRACE m15_signet_signer_export_pr) destroys the COIN=1 keys.txt create needs; write `keys-coin$COIN.txt` and only symlink/copy the COIN=1 one. The q13 `twoseat` instruction (ACCT 0 then 1) cannot work with one global ACCT and a truncated file.

**C4. stage_q13 cannot test what it claims (run.sh:204-216).**
- Slot 0 is implicit in a rows file: row 1 of the file is slot 1. `q13_rows` prepends `keep keep`, which becomes slot 1 and is refused (`slot 1: the row is all keep ... for nothing`, reproduced for all three cases incl. twoseat). The tested row would also be slot 2, not `MEMBERS=0:1`. Fix: the file holds only the tested row (`keep off` / `add-wait:3 keep` / twoseat needs a non-all-keep row too). Verified: file `keep off` creates, `address`/`--as policy` give `wsh(pk(@0/<2;3>/*))`.
- `add-wait:3 keep` makes slot 1 a lock-up: create needs `--lockup-slot`, and every `address`/`member` for it needs `--lockup-slot` (reproduced: `slot 1 is a lock-up`). Neither is passed.
- twoseat: fpcheck (run.sh:69) compares per-label fingerprints; same device under labels bacon and zebra -> `wrong seed loaded?` exit 1 once zebra's fp was recorded. Needs a LABELS override. Also all C1-C3 apply (roles, `--same-seed` accepted but `--role` with the one seed on both seats is refused: `heir's kit would hold every seat`).

**C5. Members at epoch >= 1 are refused by address and --as policy (run.sh:93 example MEMBERS `1:0`; stages 3,4,5,8).** Reproduced: `epoch 1 is beyond the heir's default scan: e_hi = 0` for `mr address` and `member --as policy` (`--for-spend` is fine). The migrate stage (epoch e -> member of e+1) therefore has no `mr address` / registration source. Fix: pass `--beyond-horizon` for epoch >= 1 (or `create --horizon 31`), through a `HAND` extra-args variable also usable for `--lockup-slot`/`--open-slot`.

## Important

**I1. stage_display cannot fail (false PASS), run.sh:137-143.** mr, Core and Jade addresses are only `echo`ed; `$a` vs `deriveaddresses` is never compared, and jade.py's address is never compared to `$a`. Result is whatever the operator types in `record`. Fix: `[ "$a" = "$c" ] || exit 1`, and for Jade `[ "$j" = "$a" ]` (log both on mismatch, record "MISMATCH"). The README claims a three-way check.

**I2. Import failure is logged, not stopped (run.sh:97).** `jq -c '[.[].success]' | log` prints `[false,false]` and the stage continues. Also `timestamp: 0` rescans from genesis on a 24 GB node once per member: bitcoin-cli's default 900 s client timeout can fire mid-rescan (error returned, rescan continues, success unseen). Fix: assert `all(.[].success)`, use `-rpcclienttimeout=0` for importdescriptors, import all members in one call (mr's own recipe says so).

**I3. q13 never imports its cards (run.sh:216).** stage_display reads `import-$e-$s.json` (line 138) which q13 does not write: stale from the main card (wrong descriptor: Core address compared against a different card) or jq error. Fix: run stage_watch (with the case's flags) in each case; keep per-case file names (`import-$case-0-1.json`), as `reg/` files are also overwritten per case.

**I4. Heir stage cannot reach its acceptance half (run.sh:184-192).** Preset lock is after(1260000) (heir 1 older(65535)); signet tip is 324710, so "rerun once tip >= L" is about 935k blocks away. Only slots 15/16 (open, after(1), need `--open-slot`) are spendable now, and they never show the -26 refusal. Fix: for this stage mint a card from an explicit template with a deadline at tip+N (`mr create 'wsh(or_d(pk(@0),and_v(v:pkh(@1),after(TIP+N))))' ... --accept-deadline` as min-lead allows), or drop the claim. Also: line 191 `grep -q ... && echo` returns 1 when the broadcast succeeded (stage_heir returns 1, aborting the run before q13), and greps the append-only m15.log, so a stale line from an earlier run reports "as expected" falsely. Fix: grep only this run's output (capture to a var), `|| true`.

**I5. A signer refusal aborts the run instead of being recorded (run.sh:120,157; jade.py:46,54).** Refusals are the data Q4/Q5/Q13 want. A JadeError traceback (exit 1) in `jade register ... | log` (pipefail) or in `jade sign` kills the script before `record`. Fix: `if ! jade register ...; then outcome=refused` and record it with the error text; same for sign. In jade.py catch `JadeError` and print `{"ok":false,"error":...}`.

**I6. HWI always exits 0 (hwilib/_cli.py `main` prints JSON, no sys.exit).** (a) run.sh:72: a failed getxpub gives `{"error":...}`, `jq -r .xpub` prints `null` with rc 0, so `@0=[fp/...]null` lands in keys.txt (create then fails loudly, but the cause is hidden); use `jq -er .xpub`. (b) run.sh:158: `signtx` returns the unchanged PSBT with `"signed": false` when the device signs nothing (unregistered wallet, no matching key); `jq -er .psbt` succeeds, so the unsigned PSBT is treated as that device's signature, and `record` still asks the operator. Completion is caught only by finalizepsbt. Fix: require `.signed == true`, else fall to the manual path; also `2>/dev/null` hides HWI stderr.

**I7. "Run all stages" is not runnable (README L10; run.sh:220-222).** `bash run.sh` runs `xpubs card watch ...`: `CARD` is only settable by the operator before launch (the `pause` at line 86 cannot set it), so `watch` aborts on `${CARD:?}`; `spend`/`migrate`/`heir` need addresses that exist only after `display`+`fund`. Fix: after stage_card set `CARD=$(grep -Eo 'mr1[0-9a-z]+' "$WORK/card.txt" | tr '\n' ' ')` when unset (q13 already does), make the default STAGES stop after `fund`, and say so in README.

## Minor

- run.sh:23 `"$(dirname "$0")/jade.py"` is evaluated after `cd "$(dirname "$0")"` (line 14): fails with "can't open file" for `bash scripts/signet-rehearsal/run.sh` (relative dirname). Save `HERE=$(pwd)` after the cd.
- run.sh:95-96 stage_watch sends mr's stderr to recipe-*.txt: when `mr member` fails, set -e exits with the refusal text invisible. `|| { cat recipe-...; exit 1; }`.
- run.sh:137 `grep -Eo 'tb1[0-9a-z]+' | head -1` under pipefail can SIGPIPE; anchor on `^address (receive, index`.
- Change addresses are never derived (`mr address --change` exists) though stage_spend/migrate demand `CHANGE`; print change index 0 in stage_watch/display.
- run.sh:92 `createwallet ... || true` also swallows RPC failure and the "wallet exists but unloaded" case (then importdescriptors fails "does not exist or is not loaded"); add `loadwallet` fallback.
- run.sh:159 `base64 -w0 < "$f" 2>/dev/null || cat "$f"`: base64 never fails, so a text/base64 PSBT file is double-encoded and combinepsbt errors. Detect magic (`psbt\xff` binary vs `cHNidP8` text).
- run.sh:171-175 SPEND_FROM is not checked to be a member != (0,0) (TRACE m15_signet_rehearsal) nor MIGRATE_TO an epoch e+1 address; accept `mr address` args instead of free addresses.
- run.sh:121 each device is offered every member's registration, including members whose policy lacks that device's seat (pruned case): a "refused" row there is not a signer refusal. Skip devices whose seat is not in the policy.
- reg/policy-*.txt and desc-*.txt are raw mr stdout (headers, notes, split-chain `receive:`/`change:`), not a Coldcard-importable file; the pause text says "from reg/". Say what the operator must extract, or emit the Coldcard file.
- results.tsv rows have 5 columns (fpcheck, line 57) and 6 (record, line 129).
- run.sh:109-110 comment "jadepy, not installed" contradicts jade.py and README (jade_client is installed).
- README Env line omits CREATE, JADE_FPS (mentioned only below), SPEND_FROM, DEST, CHANGE, MIGRATE_FROM/TO, HEIR_FROM/FP/LOCKTIME, Q13_CASES, ACCT, COIN, WORK, CORE (nix store path default is machine-pinned).
- jade.py:43 `auth_user` returns False on a wrong PIN and is ignored; jade.py:42 `create_serial()` takes the first Jade on USB (no `--port`/`JADE_PORT`, so two Jades in JADE_FPS cannot be targeted; the fingerprint is never checked against the connected unit); the unknown-command check (line 56) runs after PIN entry; missing args raise IndexError. Unverified: whether Jade accepts the `'` hardened marker in `policy key` origins (docs L603-638 not checked here).
- stage_xpubs/fpcheck do not confirm `$fp` is actually enumerated (a typo in FPS gives hwi "Could not find device" JSON, see I6a).
- Secret-handling: none found beyond tpubs in logs (non-gating).

## TRACE coverage (m15_*)

- m15_signet_signer_export_pr: stage_xpubs, but COIN=0 rerun clobbers keys.txt (C3) and nothing checks the export path against what the device reports.
- m15_signet_rehearsal: stages 3-8 exist but die at C1/C2/C3/C5; spend/migrate not tied to member != (0,0) / epoch e+1 (Minor).
- m15_signet_liana_key_label: `-tr` internal-key check is only pause text; no step shows the internal key/xpub; the "Jade 16 registrations" half has no stage (nothing registers a 17th wallet or reads the refusal).
- m15_signet_q4_signers: covered only if MEMBERS include high-M members (needs C5 fix); no probe for the max M.
- m15_signet_q5_per_member_registration: stage_register, subject to C1, I5.
- m15_signet_q13_pruned_addwait_multiseat: C4.
- Plan M15 bullet "the spec's line for each seat held by a non-English seed": not present anywhere (README seeds are all English; state "n/a" explicitly or add a case).

## Verdict

Not runnable as drafted: five Critical defects (records vs plates, missing create flags, single-account xpub export, q13 row/lockup handling, beyond-horizon epochs) stop the flow before any device is exercised, and the display/import/sign stages would then report PASS without comparing or asserting (I1, I2, I6).
