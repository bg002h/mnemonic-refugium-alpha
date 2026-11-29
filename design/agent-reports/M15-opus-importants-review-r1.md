# M15 opus-importants review r1 — commit 7e47516

Reviewer: independent adversarial (Opus), read-only. Scope: `git diff origin/claude/project-thread-o0042a..HEAD`
(scripts/signet-rehearsal/run.sh, selftest.sh). Probes ran in /scratch/m15-offline/rev/ against the
private-signet node using stateless RPCs only (decodepsbt, combinepsbt, finalizepsbt, descriptorprocesspsbt
via sw-hwi). No stage was run and nothing was broadcast.

## Important

### I-1: the spend_control check accepts any one signature per input, so an `ok` control is still possible when the owner never signed (run.sh:380-392)

The new guard has two parts: `failed` (a signer whose `q` is empty) and `unsigned` (inputs with zero
signatures of any kind). Neither one checks that **each listed signer's key actually signed**. On the
addwait member the descriptor is
`wsh(andor(pk(owner 9a6a2580), tv:older(3), and_v(v:pkh(heir 5d388376), after(1260000))))`. A PSBT that
carries only the heir's signature has `unsigned=0`, and the finalizer leaves it incomplete because the
owner's signature is missing, not because the nSequence is. That is the "incomplete for the wrong reason"
case Important #2 was meant to close.

Realistic route: the manual-file fallback. When hwi does not sign, the operator is asked for the path of
the signed PSBT, and the earlier `pause` prompt has just shown them `$D/psbt/$n.psbt`, which is the
**unsigned** file. If they hand that file back, `q` is non-empty, so the signer is not in `failed`. The
heir signs over USB, so every input has one signature, and the control records `ok`.

**Proof 1, real Core 31.1 JSON.** I signed `/scratch/m15-sw/run1/q13-addwait/psbt/spend.psbt` with one key
at a time through sw-hwi:
```
5d388376 signed only: unsigned=0 complete=false seq=3
9a6a2580 signed only: unsigned=0 complete=true seq=3
unsigned psbt: unsigned=1
```
**Proof 2, end-to-end through `sign_send`.** run.sh was sourced with `RUN_SH_SOURCED=1`. The hwi wrapper
returns `signed:false` for the owner and runs sw-hwi for the heir, and the operator answers with the
unsigned file. `record` was stubbed to print, because the operator answer is irrelevant here:
```
rc=0 BCAST_RC=98
sign:spend  -  9a6a2580  OPERATOR
sign:spend  -  5d388376  ok  hwi
control:spend  -  -  ok  finalizer: incomplete without the required nSequence
```
This PSBT even **has** nSequence 3. The row's claim, "incomplete without the required nSequence", is
false: the cause is the owner's missing signature. The same false `ok` comes from `SIGNERS=<heir fp>`,
and from any signer whose output adds no signature for its key.

The selftest cannot see this. The `decodepsbt` stub returns one signature per input whatever was signed,
so no test covers "some signatures present, but not from the key the older() branch needs".

**Fix.** Check each signer, not each input. For every `fp` in SIGNERS that produced a `q`, require that
every input whose `bip32_derivs` list a key with `master_fingerprint == fp` carries a
`partial_signatures` entry for one of those pubkeys. If not, add `fp` to `failed`. I verified this jq on
real JSON. It returns 0 when `fp` signed and 1 when only the other key signed, in all four combinations:
```
jq --arg fp "$fp" '[.inputs[] | ([.bip32_derivs[]? | select(.master_fingerprint==$fp) | .pubkey]) as $mine
  | select(($mine|length)>0 and ([$mine[] as $k | (.partial_signatures//{}) | has($k)] | any | not))] | length'
```
For `-tr` cards, use `taproot_bip32_derivs` with `taproot_script_path_sigs[].pubkey` and
`taproot_key_path_sig`. Add a selftest whose decodepsbt stub returns derivations for two fingerprints and
a signature for only one of them. Also document in the README that SIGNERS for spend_control must include
the holder of the older() branch key. With that in place, a heir-only SIGNERS becomes documented operator
input rather than a silent false `ok`.

## Minor

### m-1: a refusal by a signer whose key the older() branch does not use now fails the control (run.sh:383-386)
Under default SIGNERS (all of FPS), a heir device that refuses, or has no key in the member, puts its fp
in `failed`. The control then dies with result `FAIL`, even though the owner signed and the evidence
would be valid. The note says "incomplete proves nothing", so the row is honest, but the result column
reads as FAIL, the same as "script does not enforce older()". The workaround is `SIGNERS=<owner fp>`. I
rate this Minor because it fails safe and no wrong `ok` comes from it. Fix: record `n.a.` (inconclusive)
instead of `FAIL` for the signer-failure and unsigned branches, and keep `FAIL` for "finalized without
nSequence". Also document the SIGNERS workaround. The per-signer check in I-1 keeps this behaviour unless
SIGNERS is narrowed.

### m-2: the README still describes the old control contract (README.md:77-81, 50-52)
"records a `control:spend` row (`ok`, or `FAIL` if it finalized)" omits the two new FAIL causes. "A
signer refusal is recorded, not fatal" is now false for spend_control. SIGNERS is also absent from the
variable table, although spend_control now depends on it (see m-1 and I-1).

## Nit

- n-1 (run.sh:372 vs 383): if every signer fails, the earlier `die "$n: no signer signed"` fires before the
  new block, so a control with total signer failure writes no `control:` row, while a partial failure does.
  This is inconsistent but harmless.
- n-2 (run.sh:390): if `cli decodepsbt` fails, `set -e` with pipefail exits on the assignment and writes no
  control row; only bitcoin-cli's stderr shows. This matches the neighbouring `combinepsbt` and
  `finalizepsbt` calls, so it is not new in kind.

## Checked and found sound

- The decodepsbt field names match `bitcoin-cli help decodepsbt` on 31.1: `partial_signatures` (object,
  line 50), `taproot_key_path_sig` (string, line 97), `taproot_script_path_sigs` (array, line 98).
  `// {}` and `// []` handle absent fields. On real JSON the expression gives 1 for an unsigned wsh input
  and 0 for a signed one.
- `failed` is scoped to the EXPECT_INCOMPLETE branch, so spend, migrate and heir are unaffected. A
  manual-file answer counts as signed whenever the file is non-empty, which is exactly the I-1 hole.
- heir_final tests: the messages now match with `grep -F` on the full path-qualified text, so the
  `work-heir_hex` self-match is gone. The positive test asserts tip == L (110), that a send happened, and
  a `heir-final 0,0 a0000000 ok txid` row. The mutations were pre-verified per the brief, and I did not
  re-derive them.

## Resolution of the two Importants

1. **heir_final selftest vacuous / positive path untested: CLOSED.** The fixed-string messages cannot
   match the WORK path, both prechecks have their own test that asserts nothing was mined or sent, and the
   acceptance path is tested.
2. **spend_control "ok" for any incomplete finalize: PARTIALLY CLOSED.** A signer with no output, and an
   input with zero signatures, now FAIL. A signer that "returns" a PSBT without its own signature (a wrong
   or unsigned file on the manual path, or a narrowed SIGNERS) still yields a false `ok`, proved
   end-to-end above (I-1).

## Verdict
Not green: 0 Critical, 1 Important (I-1), 2 Minor, 2 Nit.
