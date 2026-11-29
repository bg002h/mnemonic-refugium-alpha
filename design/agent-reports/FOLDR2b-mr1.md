# FOLDR2b-mr1: scoped re-review of the round-2b fold

- **Target:** `design/SPEC_refugium_mr1.md` at `1df0c8b`, the fold answering `FOLDR2-safety-mr1.md` and `FOLDR2-encoding-mr1.md`.
- **Date:** 2026-09-27. **Reviewer:** an independent agent (Claude Opus) that did not write the fold.
- **Two questions only:**
  1. Does the fold close FR2S-1, FR2S-2, FR2S-3, FR2S-6 and FR2E-1?
  2. Did the changed text add a defect? The checks are listed below.
- **Scope:** only the text that `1df0c8b` changed, plus the passages that text depends on:
  - §4 seating rule and `--try-seatings`
  - the §7 tip check
  - the §7 Recovery notes
  - the §5 epoch axis
  - the §3 frozen list

**Counts (new findings): 0C / 1I / 2M / 1N**

## Verdicts

| ID | Verdict | Note |
|---|---|---|
| FR2S-1 (C) | **partly** | The refusal now prints the remapped `--keys` next to the renumbered template, and says the old keys must never be used. That was the first bullet of the finding's fix. The finding's second bullet was not taken: `create` does not print a role table (`@i` → key prefix → path and lock). Its third option, where `create` accepts typed order and translates the bindings itself, was not taken either. The failing step in the scenario is still reachable: the owner presses up-arrow, replaces only the template, and keeps the old `--keys`. Nothing then detects that the heir key sits on the unconditional path. The warning makes this less likely but does not stop it. **Residual: Important.** Cheapest close: `create` always prints the role table before issuing, or it translates the bindings itself. |
| FR2S-2 (I) | closed | The recovery verbs no longer fall back to canonical order when declared fingerprints can't be checked. They enumerate the undecided slots instead, so the funded seating is reachable from default `export`. The enumeration itself is unbounded and underspecified: see FR2B-1. |
| FR2S-3 (I) | closed | `--network` exists. Each network has its own anchor and regtest has none, so the below-anchor refusal no longer blocks the signet rehearsal. The fold does not say whether `--accept-tip` overrides the below-anchor refusal on mainnet. That matters little, because a mainnet tip below the anchor is always an error. Residue: FR2B-3. |
| FR2S-6 (M) | closed | The absence note no longer claims that `--beyond-horizon` is the only cause. It now also names a tip ahead of the real one. Residue: FR2B-4. |
| FR2E-1 (C) | closed | §3 now freezes "the epoch-axis formula and the last-valid-epoch rule (minimum over kinds)". The 500,000,000 and 2³¹−1 caps are in the same §5 paragraph, and they determine each kind's last valid epoch, so they are frozen by reasonable reading. Naming them explicitly would remove any doubt (Nit, not filed). |

## Question 2: what the changed text added

**Does anything that decides a member now vary by network? No.**
- The anchor "decides no member and no card byte", as §7 already states.
- Template lock values come from the card.
- The seating sort key is the 33-byte compressed public key, which does not depend on the network.
- The keyless stub is the template id, which does not depend on the network.
- The frozen list is unaffected.

What does vary by network is only how output is rendered, and the fold under-specifies that (FR2B-3).

**Remapped-keys refusal text.** The refusal text is correct. Rerunning with the remapped keys can still be refused by the seating check: renumbering changes which slot is "lowest @i" under canonical order within a shared origin. That refusal is loud and names the three fixes, so it is not a defect. The residual risk is covered in the FR2S-1 row above.

### FR2B-1: Important: the new fingerprint fallback enumerates "every seating of the slots left undecided" with no bound, and the text does not say what happens beyond `--try-seatings`' K

**Section:** §4, heir side ("export every seating … as `--try-seatings` does"); §7 `export --try-seatings [K]`.

**What changed.** The fold moves seating enumeration into default `export` and into `member --for-spend`. It is triggered whenever the plates lack a declared fingerprint. That is the ordinary case for privacy-preserving plates, which RC2-2 already identified.

**What the text does not decide:**
- **Does K apply?** `--try-seatings` caps at K shared slots (default 4, i.e. 24 seatings). The fallback says only "as `--try-seatings` does". It does not say whether default `export` (no `--try-seatings` flag) applies the default K.
- **What happens beyond K?** This is unspecified even for `--try-seatings` itself. The options are refuse, truncate, or emit everything.
  - A truncating implementation scans a subset and reports nothing found. The absence note (§7 Recovery) does not list truncated seatings as a cause.
  - That is a silent miss, and two conforming implementations would diverge in scan coverage.
- **How are seatings counted across groups?**
  - "Up to K shared slots … i.e. 24 seatings" assumes a single origin group. The fallback can leave several groups undecided, and the seating count is then the product of their factorials.
  - The text also does not say whether the sorted-group dedupe ("listed once") applies to the fallback.
- **Is the enumeration feasible?** Take a non-sorted `multi` of 7 shared-origin keys with privacy-preserving plates. That gives 5,040 seatings × 1,408 descriptors, about 7.1 billion scripts at N = 1000. The text says "export every seating" with no refusal, and no printed script count or time before emitting.

**Fix:**
1. Say that the fallback is `--try-seatings` with its default K, including the pre-emit count and time.
2. Define K as the total number of undecided slots, with seatings counted as the product over groups after the sorted-group dedupe.
3. Beyond K, refuse loudly. The refusal names the seating count and the flag to raise K. Never truncate silently.
4. Add "seatings not tried" to the causes in the absence note.

### FR2B-2: Minor: "export every seating" is ill-defined for `member --for-spend`

**Section:** §4 heir side, which lists `member --for-spend` among the recovery verbs that "export every seating".

`member --for-spend` emits one wallet, for signing. Everywhere else, §4 says a seating found by `--try-seatings` reaches `member --for-spend` through explicit `@i=` bindings. The text does not say whether `member --for-spend` without bindings, when a fingerprint is missing, emits N wallets or refuses.

**Fix:** without bindings, `member --for-spend` refuses and names `export --try-seatings`. With explicit bindings it proceeds, as §4 already says.

### FR2B-3: Minor: `--network` selects the address format but not the extended-key serialization; the 10-minute extrapolation does not fit testnet

**Section:** §7 `--network`.

**Extended-key serialization.**
- Bitcoin Core decodes extended keys against the active chain's prefix (`tpub` on test chains) and rejects `xpub` there.
- `export`, `member --as descriptor/policy` and the `importdescriptors` JSON emit keys inside descriptors. If `--network` changes only addresses, the signet rehearsal fails at import.
- The failure is loud, but it re-blocks exactly the rehearsal FR2S-3 was meant to unblock.

**Tip tolerance on testnet.** The tolerance extrapolates at 10 minutes per block. Testnet's minimum-difficulty rule lets block production run far ahead of that, so honest testnet tips can land outside the tolerance and be refused. `--accept-tip` covers this.

**Fix:**
- `--network` also selects the extended-key version bytes in every emitted descriptor or policy.
- Say that the tolerance check is signet and mainnet only, or that it warns only on testnet.

### FR2B-4: Nit: the absence note reads as an exhaustive list of causes

**Section:** §7 Recovery, "names the causes".

The note lists `--beyond-horizon` and a tip ahead of the real one. Two other causes are not listed:
- indices at or past N, with the low indices spent (the top-10 % warning cannot see these);
- seatings not tried (FR2B-1).

**Fix:** "causes include …", adding both.
