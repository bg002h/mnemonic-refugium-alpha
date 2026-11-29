# M15 opus-importants review r2: fold 169566d

Reviewer: independent adversarial reviewer (Opus), read-only. Scope: `git diff origin/claude/project-thread-o0042a..HEAD -- scripts/signet-rehearsal`, with the focus on the fold `1a2834f..169566d` (run.sh:387-414, selftest.sh:28-29 and 240-271).

I ran the probes in `/scratch/m15-offline/rev2/` and used stateless RPCs only: `decodepsbt`, `combinepsbt`, `finalizepsbt`, `descriptorprocesspsbt`, `getdescriptorinfo`, `deriveaddresses`, `createpsbt` and `validateaddress`. I signed through sw-hwi. I ran no stage, broadcast nothing and made no repo edits.

- `chk.sh` holds the fold's fingerprint loop. It differs from run.sh:395-404 only in indentation and the shellcheck comment.
- `mk.sh` builds the wsh probe from `/scratch/m15-sw/run1/q13-addwait/psbt/spend.psbt`, which is the control PSBT: nSequence 0xfffffffd, nLockTime 0.
- `tr.sh` builds the tr probe.

## Critical
None.

## Important
None.

## Minor

### m-1: a real `-tr` card can never pass the control, because the unspendable internal key counts as a key that "did not sign" (run.sh:395-401)

The fingerprint list includes every `taproot_bip32_derivs` entry, and that includes the internal key. mr's tr presets use `tr(UNSPENDABLE(liana),…)`. That key is an xpub with no origin, so Core lists it with the xpub's own fingerprint, path `m/2/0`, and `leaf_hashes: []`. No signer holds it, and no script-path signature can be made with it. So it always lands in `nosig`.

**Proof (real Core 31.1).**
- I used the descriptor `tr(<the Liana NUMS tpub seen in /scratch/m15-offline>/2/0,{and_v(v:pk(owner 9a6a2580/2/0),older(3)),and_v(v:pk(heir 5d388376/2/0),after(1260000))})`, and gave the PSBT a hand-set witness_utxo for its address.
- `descriptorprocesspsbt` produced three `taproot_bip32_derivs`. One of them is `{"master_fingerprint":"7c461e5d","path":"m/2/0","leaf_hashes":[]}`.
- With both keys signed, the finalizer leaves the PSBT incomplete, which is the correct control. The fold's check still returns `nosig=[7c461e5d]`, so the result is `control:spend FAIL key(s) of 7c461e5d did not sign`.

**Impact.** This is a false FAIL on every tr older() control. It fails safe, and no planned run takes this path, because q13 addwait is `PRESET=owner-heir` (wsh). The fold's comment and its tr selftest still claim tr support. The tr fixture (selftest.sh:250) has no internal-key entry, so the test cannot see this.

**Fix (verified).** For tr, count only derivations that have a leaf hash, in both the enumeration and the `$t` filter:
- enumeration: `(.bip32_derivs[]?, (.taproot_bip32_derivs[]? | select((.leaf_hashes // []) | length > 0)))`
- `$t`: `select(.master_fingerprint == $fp and ((.leaf_hashes // []) | length) > 0)`

With this change, tr and wsh both give `none→[both fps]`, `owner→[heir]`, `heir→[owner]` and `both→[]`. A real internal-key signer is still covered: its key-path signature makes the finalizer complete, and that ends in the existing FAIL "finalized without the nSequence". Add an internal-key entry with `leaf_hashes: []` to the tr fixture, and add a tr all-signed ok test.

### m-2: an owner-only signature is a conclusive control but now FAILs, with no workaround (r1 m-1, made worse) (run.sh:392-410)

The fold requires every fingerprint in the derivations to sign, so the heir must sign too. On addwait, `andor(pk(owner), tv:older(3), and_v(v:pkh(heir), after(L)))`, the owner's signature alone already proves the point:
- The owner branch cannot finalize without older(3).
- The heir branch has no heir signature.

So the PSBT can only be incomplete because of older().

**Proof (real JSON).** With only the owner signed, the PSBT is incomplete, and `chk.sh` returns `nosig=[5d388376]`. The row reads `FAIL … did not sign; incomplete proves nothing`. That note is false here.

Before the fold, r1 m-1's workaround `SIGNERS=<owner fp>` produced a correct `ok`. Now nothing does.

**Does it block the addwait control on real devices?** It does not block when both seats can sign: a Coldcard EDGE 6.6.1X/QX or a Jade 1.0.41 with the card registered (the sw-hwi live run is `ok` with both). It does block in two cases:
- the heir seat is a release Coldcard (1.5.3Q / 5.6.3), which the README expects to refuse miniscript;
- a device declines to sign the heir key while nLockTime < L.

I have not verified on hardware whether EDGE or Jade decline in that second case.

**Fix.** Add an explicit `CONTROL_FPS`, defaulting to every fingerprint in the derivations. The operator can narrow it to the holder of the older() branch key. Record the narrowing in the row's note, and document it in the README. This stays explicit operator input, so the heir-only I-1 hole does not reopen.

## Nit

- **n-1 (run.sh:393, 395):** the fingerprints are read from the combined signer outputs (`$c`), not from the PSBT the wallet built (`$p`). A signer or manual file that strips the owner's `bip32_derivs` hides that fingerprint. The heir-only case then falls back to the per-input `unsigned` check, which is the I-1 hole. Jade (`sign_psbt` returns the PSBT with signatures added), HWI and Coldcard keep the derivations, so this is theoretical. Fix: take the fingerprint list from `cli decodepsbt "$p"`, or add `"$p"` to the `combinepsbt` parts.
- **n-2 (selftest):** two mutations survive 29/29:
  - `.taproot_key_path_sig == null` → `true`: no fixture has a key-path signature. This is harmless, because a key-path signature finalizes, which is a FAIL anyway.
  - `| any | not` → `| all | not` on the wsh clause: equivalent when each fingerprint has one key per input. With the same seed in two seats (the twoseat layout), `any` accepts one of the device's two keys. Real signers sign both, so no false `ok` follows on any planned run.
- **n-3:** the README contract (r1 m-2, deferred) now misses a third FAIL cause as well: "key(s) of X did not sign". I note it only because the deferral grew.

## Checked and found sound

- **I-1 routes are closed on real JSON:**
  - heir-only → `nosig=[9a6a2580]`
  - unsigned file as the owner's manual answer → owner's fingerprint in `nosig`
  - both signed → `[]`
  - none → both fingerprints
- **jq:**
  - `$t[] as $k | …` keeps `.` as the input object.
  - `index($k) != null` parses as `(index($k)) != null`, and array `index` works on real data.
  - `any` on an empty array is false, and the `length > 0` guards stop that from producing a vacuous FAIL.
  - A missing `taproot_key_path_sig` reads as null.
  - Multi-input PSBTs are checked per input. The control has one input anyway (`[.[0]]`, `add_inputs:false`).
- **A tr key-path signature counted for every fingerprint** cannot give a false `ok`: a key-path signature finalizes, so `hex` is non-empty and the result is the existing FAIL.
- **set -e / pipefail:**
  - `dec=$(cli decodepsbt …)` exits on failure; this is r1 n-2's class and not new.
  - A jq failure inside `[ "$(jq …)" = 0 ] || nosig+=` yields `""`, which is ≠ 0, so the fingerprint goes into `nosig` (fails safe).
  - A jq failure in the `for` word list yields no fingerprints, and an empty or invalid `dec` makes `unsigned` empty, which is ≠ 0, so the result is FAIL.
  - `${nosig[*]}` is only reached when the array is non-empty.
- **Selftest:** 29/29 here. Mutation `(.bip32_derivs[]?, .taproot_bip32_derivs[]?)` → `(.bip32_derivs[]?)` is killed (28/29). Mutation `.taproot_key_path_sig == null` → `false` is killed (28/29).

## Resolution
- **I-1 (r1; spend_control accepts a signature from another key): CLOSED.** Every fingerprint in the derivations must sign each input that lists it. The heir-only answer, a narrowed SIGNERS and the unsigned manual file all FAIL on real Core JSON.
- **Original Important 1 (vacuous heir_final selftest, untested positive path): CLOSED** (r1). The fold does not touch it.
- **Original Important 2 (spend_control `ok` when a signer failed): CLOSED.** No false `ok` remains on any planned run. The remaining issues are false FAILs (m-1 on tr, m-2 on an owner-only signature) and fail safe.

## Verdict
Green on this question: 0 Critical, 0 Important, 2 Minor, 3 Nit.
