# REVIEW mr1 r36 — r35 fold (per-device registrability, 2016·ρ threshold)

Target: `design/SPEC_refugium_mr1.md` at 0ad9cd0 ("Fold r35 findings (per-device registrability, common-rate threshold 2016*rho)").
Prior review: `REVIEW-mr1-r35.md`. Owner rulings in §9 are fixed, including E28 §1 (common rate, flagged if the condition holds for any ρ in 540..660 s/block).

Grading: Important only if a user following printed instructions can reach it and it causes lost funds, a re-issued stolen key or failed recovery, or it is a spec defect the build would implement wrongly.

(Written incrementally.)

## Part 1: r35 findings, fix check

| r35 | Fixed? | Notes |
|---|---|---|
| I-1 | Yes | Per-device registrability is folded (§7 `member`, L5871-5917; presets note L5301). The source claims check out (Part 3). It introduces three new defects: dropped-key seats (M-1), the network version (M-2) and cross-participant xpub verification (M-3). |
| M-1 | Yes | "The whole condition is evaluated at one ρ" (L4627-4632). The first new vector discriminates. The second no longer does under 2016·ρ (N-1). |
| M-2 | Yes | The `or_d(andor(pk(A),pk(B),pk(C)),pk(D))` example is carriable. Removing Z gives `and_v(v:pk(A),pk(B))`, which is B but not d, so `or_d` refuses it. I checked this by hand against the miniscript typing rules. |
| M-3 | Yes, but the method it points to is not exact | The t-only procedure is confined to the height axis. The time axis defers to "read off the (t, ρ) regions' vertices", which is not exact when conditions are strict. See **I-1**. |
| M-4 | Yes | The threshold is 2016·ρ. The trade-off statement is correct (Part 3). The far-lock text is stale (N-3). |
| M-5 | Yes | |
| M-6 | Yes | Verified at ff4732e: `Wpkh::max_weight_to_satisfy` = 73 + 34 + (varint_len(2) − varint_len(0) = 0) = 107. `Wsh::max_weight_to_satisfy` = varint_len(elems) − 1 + varint_len(script) + script + max_sat_size, so it too excludes the 1-byte stack count. 164 + fn = full input weight − 1. |
| M-7 | Yes | Recomputed: 2400·660 = 1,584,000 > 1,330,560, so it passes. 2000·660 = 1,320,000 ≤ 1,330,560, so it is refused. 2400·540 = 1,296,000. With the threshold also at 660, §5c's "Other rows … necessarily open" still follows: at ρ = 660 the open test's clause 1 holds with the same threshold. |
| N-1 | Yes | |
| N-2 | Yes | |
| N-3 | Yes | 4 + 1 + 20 + 6 + 6 = 37 bits, and 64·45 = 2,880. The slice formula is correct for the minimal count ⌈len/45⌉ (brute-forced over every len for counts 2 to 64: the last chunk is always 1 to 45 bytes). The count rule itself is unstated (N-5). |
| N-4 | Yes | |
| N-5 | Yes | 1,150,000/2016 = 570.44 and 1,250,000/2016 = 620.04. The row is open for ρ in [570.44, 620.04), and not at 540 or at 660. Correct. |
| N-6 | Yes | |

## Part 2: findings

### I-1 (Important) §6: "read off their vertices" is not exact when a condition is strict, and the reorder test is

**Section:** §6 "Opening times" (L4668-4676, "each condition holds on a union of convex regions of (t, ρ), read off their vertices"). The r35 M-3 rewrite of the reorder test's "Exact decision" (L4871-4885, "decided, with its deposit bounds, from those regions' vertices"). The own-wallet paragraph (L4727-4737, "the verdict is read off the vertices of the (t, ρ) regions"). Build impact item (7) in the status history, which asks the build to "confirm … use the (t, ρ) vertex method".

**Defect.** Several of these conditions are strict: "a tie is not before" (L4686), "earlier than slot 0 by more than the threshold", and slot 0 "not within". A region cut out by two or more strict half-planes can be non-empty while every vertex of its closure lies on a strict boundary. There the condition is a tie, so a vertex reading says "does not hold". The height-axis procedure avoids this with its piece **midpoints** ("the midpoint of each piece (in half-units)"). The (t, ρ) method has no midpoint or centroid step, so it is not exact. The spec says it is ("an implementation that decides otherwise must reach this verdict").

The opposite reading, taking the closure with ≤, is not exact either. It flags ties, for example a row that sets P and Q to the same lock, which "a tie is not before" excludes. Neither reading of "vertices" matches the stated verdict.

The reorder test's "Q before P" is ∃j ∀i Q_i < P_j, with one strict half-plane per piece of Q, so it meets this directly. The open test's "earlier by more than the threshold" clause (∃k ∀i m_i + 2016ρ < s_k) has the same shape. Clause 1 (member within, closed, and slot 0 not within, one strict constraint per region) is safe: a non-empty region with a single strict half-plane always contains a vertex of the closed polytope.

**Failure scenario (reorder, checked in exact arithmetic).** The tip is (h, T). Path P is `and_v(v:pk(@0),and_v(v:after(<time, long past>),older(b)))`. Path Q is `and_v(v:pk(@1),and_v(v:after(h+1100),older(<1172 × 512 s>)))`. Both mix kinds, so both sit on the time axis. At slot 0, P's `older` is 900 blocks, so at 600 s P opens first (P0 = t + 540,000 < Q0 = t + 600,064). The row is `set-wait:1000` on P's `older`, which lengthens P's wait by 100 blocks. For the member:

- Q = max(T + 1100ρ, t + 600,064) and P = t + 1000ρ.
- Q < P ⇔ ρ > 600.064 **and** t > T + 100ρ. These are two strict half-planes.

Take the epoch's receivable range ending at t = T + 63,000. The inversion region is the open triangle ρ > 600.064, T + 100ρ < t ≤ T + 63,000. Its three vertices are (T + 63,000, 600.064), (T + 60,006.4, 600.064) and (T + 63,000, 630). **All three are exact ties**, so a vertex reading gives "not before". But at (T + 62,000, ρ = 615), Q = T + 676,500 < P = T + 677,000: the order inverts, by 500 s. The inversion holds for ρ in (600.064, 620) at that deposit, **which includes the real block rate**. At 540, 600 and 660 it does not hold.

`create` then passes, without `--reorder-slot`, a row that lets Q, a different key, open before P for deposits in that part of the epoch. That is the reorder guard's whole purpose. The same miss occurs at hand-out in "deposit before <date> or the order inverts". A build that follows the spec and build-impact item (7) literally implements the miss.

**Fix.** In "Opening times", replace "read off their vertices" with an exact rule that honours strictness. For each convex region (a conjunction of closed and strict linear constraints in (t, ρ), plus the box of the deposit range and 540 ≤ ρ ≤ 660), evaluate the condition at **every vertex of the region's closure and at the centroid of those vertices**, in exact rationals. The region is non-empty iff one of those points satisfies every constraint.

This works for a closure with interior, whose centroid is an interior point that satisfies every strict constraint. It works for a segment, where the centroid is the midpoint. It works for a point. It is the 2-D analogue of the height axis's piece midpoints. A strictness-aware LP (maximising a slack ε > 0) is equally exact.

Point the reorder "Exact decision" and the own-wallet paragraph at this rule. Correct build-impact item (7). Add the vector above: range end T + 63,000, not open at 540, 600 or 660 or at any vertex, and **reorder refused** without `--reorder-slot`. Deposit bounds printed from such a region keep E28's outward rounding.

### M-1 (Minor) §7 `member --as policy`: "at least one seat comes from a given seed or plate" counts a dropped key's seat

**Section:** §7 `member`, L5902-5907: "offers the policy for registration whenever **at least one seat** comes from a given seed or plate … It refuses only when **no** seat comes from a seed or plate". Compare L5876-5877 ("The policy checks every such seat, a dropped key's included"), and §5a "Keys a slot drops" (the member policy is renumbered and "possibly smaller").

**Defect.** A dropped key's seat is seated and checked, but it is not in the member's BIP 388 key vector. BitBox02's `validate_keys` requires every listed key to be used, and Ledger's `count_distinct_keys_info` must equal `n_keys`. Its seed therefore gives no signer an internal key. If the only seeded or plated seats are dropped ones, the rule offers the policy "for a signer holding one of those seats", and every such signer refuses it: Ledger with `EC_REGISTER_WALLET_POLICY_HAS_NO_INTERNAL_KEY`, BitBox02 because `has_our_key` is false.

**Failure scenario.** On a fully keyed card, a slot's row switches `off` the branch holding `@0` (Alice's key). Alice runs `mr member … --seeds A --for-spend --as policy` for that slot. Seat `@0` is seated from seed A, but the member policy does not carry it. Every remaining seat is card-only. `mr` offers the policy for "a signer holding" seat A. Her device refuses it, and the printed message ("seats <…> come from the card …") names every carried seat without saying that her own seat is not in this member. This is a confusing dead end, not a loss: she cannot sign this member anyway.

**Fix.** "…whenever at least one seat **that the member's policy carries** (a key its paths use, after renumbering) comes from a given seed or plate; a seat whose key the member drops does not count, and is named as 'not in this member'". Add a vector: the single seeded seat is dropped, and the policy is refused.

### M-2 (Minor) §7 `member --as policy`: "the card's network version (md-codec's form)" — the card has no network, and md-codec's form is always mainnet

**Section:** §7 `member`, L5889-5891: "the TLV's key and chain code with the card's network version, depth, parent fingerprint and child number 0 (md-codec's form)".

**Defect.** §3 (L1836-1839) says the card does not depend on the network ("a mainnet and a signet card with the same content are the same bytes"). §7 (L5187-5189) says `--network` selects the extended-key serialisation (`xpub` or `tpub`). md-codec's `xpub_from_tlv_bytes` (crates/md-codec/src/derive.rs:56-63) hard-codes `NetworkKind::Main`. Ledger checks the version bytes of **every** key, external keys included (`register_wallet.c`: `read_u32_be(key_info.ext_pubkey.version, 0) != BIP32_PUBKEY_VERSION` rejects the whole policy with "Wrong network?"). A card-only seat carried "in md-codec's form" on signet is therefore an `xpub` inside a `tpub` policy.

**Failure scenario.** The §7a signet rehearsal, which the signer gates (Q4, Q5) require on the user's own devices, runs `member --network signet --as policy` on a partially or fully keyed card with one card-only seat. The Ledger testnet app refuses the whole registration. The rehearsal fails for a reason that mainnet would not show, or the build "fixes" it by using mainnet serialisation everywhere.

**Fix.** "…with `--network`'s extended-key version (`xpub` or `tpub`), depth 0, parent fingerprint 0 and child number 0 (md-codec's reconstruction, re-serialised for `--network`)". Add a signet vector.

### M-3 (Minor) §7 `member --as policy`: two participants' policies show different xpub text for the same seat, and nothing tells them how to verify it

**Section:** §7 `member`, L5908-5913 ("the two policy strings differ; that is harmless, since derivation ignores the parent fingerprint"). This interacts with the signer's registration screen: both Ledger (`ui_display_register_wallet_policy` with `keys_info`) and BitBox02 (`confirm`, advanced mode) display every key's xpub for the user to verify.

**Defect.** The fold is right that derivation is unaffected. But the card-only form changes depth, parent fingerprint and child number, so its base58 `xpub…` text differs **entirely** from the same seat's text in a participant's policy that seats it from a plate. It also differs from the text of that seat's mk1 plate, which is the only record a kit carries for it. Checking cosigner xpubs on the device screen against an independent record is the reason to register at all. Here the independent record never matches, and the spec gives no printed guidance.

**Failure scenario.** Co-signer Bob registers a string in which seat `@2` comes from his copy of C's mk1 plate. Heir Carol registers a string in which `@2` is card-only. When they compare keys by phone, as multisig practice asks, their devices show different xpubs for `@2`. Either they abort the recovery, or they learn that "a mismatch on `@2` is expected". That habit defeats the check that would catch a substituted key on a tampered card or in a tampered mr output.

**Fix.** For each card-only seat, have `member --as policy` print: the exact xpub text it put in the policy; a line saying it will **not** match that seat's mk1 plate or another participant's policy, by design; and a comparison value that does not depend on how the seat was filled (for example the 33-byte public key and the chain code, or their hash). Say which of these the device screen shows. State in §7a step (4) that key verification compares that value, not the xpub text.

### N-1 (Nit) §6 "Short locks": the second M-1 vector no longer tests M-1

L4818-4821: `and_v(v:pk(@1),and_v(v:after(1700000000),older(2100)))`, tip time 1,787,000,000, row `set-wait:2400`. Under r35's fixed 2016·660 threshold this separated the joint reading from the separate one (member within at 540, slot 0 not within at 660). Under the folded 2016·ρ threshold the member's binding `older(2400)` is more than 2016 blocks, so it is within at **no** ρ. The row is "not open" under both readings, and the vector no longer "pins" the one-ρ rule, as the text claims. **Fix:** relabel it as the 2016·ρ block-cancel vector, or replace it with a second vector that discriminates. The first vector (1,200,000 → 1,250,000 s) already discriminates.

### N-2 (Nit) §6: "ρ ≥ 620.0" is a rounded bound stated as exact

In L4816, "the member is within 2016 · ρ only for ρ ≥ 620.0". The exact bound is 1,250,000 / 2016 = 620.0397, so at ρ = 620.0 the member is not within. (The slot-0 bound, 1,200,000 / 2016 = 595.238, is also rounded.) The N-5 example uses "≈", which is fine. **Fix:** "ρ ≥ 1,250,000/2016 ≈ 620.04 … ρ < 1,200,000/2016 ≈ 595.24".

### N-3 (Nit) §6 far-lock: "matching the threshold's 11 minutes" is stale

L4928-4930: "A shift by j > 0 counts as a delay of j·Δ (a height Δ on the time axis at 660 s, *default*, matching the threshold's 11 minutes)". The short-delay threshold is no longer at 11 minutes. It is 2016·ρ (r35 M-4). The 660-s choice stands on its own ("the direction that errs toward 'too far'"). **Fix:** drop "matching the threshold's 11 minutes", or say "the most it adds over 9 to 11 minutes". Q16's wording is fine.

### N-4 (Nit) One-sided "within the short-delay threshold" prints do not name their rate

§5c now fixes the heir "spends today" test at a single 660 s, but three other one-sided uses cite "the short-delay threshold (§6)", whose §6 definition is now the two-sided open test's 2016·ρ under "for some ρ":

- `create`'s hot-path warning (L3923-3925);
- `member`/`address`'s "key @i alone spends <now|after N days>" (L3929-3932, L5864-5866);
- `create`'s warning for a template `older()` under the threshold (L5037-5038).

For a pure block wait the rate cancels. For a time lock, or a block wait sharing a path with a time lock, the verdict depends on the rate. **Fix:** "one-sided, at 660 s for the path and the threshold, as §5c's heir test".

### N-5 (Nit) §9 Q11: the chunk count is not pinned

The slice formula (⌈len / count⌉, with the last chunk taking the rest, at least 1 byte) is valid for every len only when count is the minimum, ⌈len / 45⌉ (checked by brute force over len 1 to 2,880 and count 2 to 64). A larger count can leave the last chunk empty: len 100 and count 64 give 63·2 = 126 > 100. The spec never says how the count is chosen, so two encoders could chunk the same content differently, and the two cards would have the same chunk-set id but different strings. **Fix (provisional):** "count = max(2, ⌈len / 45⌉); any other count refused at decode (`ChunkSizes`)".

### N-6 (Nit) §5c heir-test vectors give no tip; the foreign key's origin path is unstated

- L3287-3291: the heir vectors call `after(1700000000)` "already past" without a tip. The deposit time sets both the time-axis verdict and the first receivable epoch. **Fix:** give `--height`/`--time`, for example the §6 vector's tip time 1,787,000,000.
- L5891-5892: a card-only seat carries "the card's origin fingerprint when the card has one (no origin otherwise)". A BIP 388 key origin is `[fingerprint/path]`. **Fix:** "the card's origin for that seat (its fingerprint and path)", so that Core's PSBTs and the policy agree on each key's origin.

## Part 3: checks of the touched text (task 2)

- **Signer sources (I-1 fold), fetched today.**
  - **Ledger** `app-bitcoin-new` develop, `src/handler/register_wallet.c`. Every key gets a version check against `BIP32_PUBKEY_VERSION` and a point-on-curve check. A key is `PUBKEY_TYPE_INTERNAL` only if `has_key_origin` holds, its fingerprint equals the device's master fingerprint, and `memcmp` against the derived xpub at the origin path succeeds. Otherwise it is EXTERNAL. The NUMS key is UNSPENDABLE. The only refusal is `n_internal_keys < 1` (V2). `parse_policy_map_key_info` (`src/common/wallet.c`) does not check depth, parent fingerprint or child number against the origin path length. So a key of depth 0, parent 0 and child 0 behind any `[fp/path]`, or behind no origin, is accepted as external. A card-only seat whose origin fingerprint is the device's own fails the `memcmp` and becomes external, not an error. The spec's "a signer holding one of them cannot register this policy" therefore holds when it is that signer's only seat.
  - **BitBox02** master, `policies.rs`. `is_our_key` compares `serialize(None)` (the full xpub: depth, parent fingerprint and child number included) only for a matching `root_fingerprint`. `validate` requires `has_our_key` and no duplicate `pb::XPub`, and `validate_keys` requires every key to be used. Foreign xpubs' depth, parent and child are never checked. The only depth-0/parent-0/child-0 test is the informational `taproot_is_unspendable_internal_key`, and its chain-code hash uses leaf keys' `public_key` only, so card-only seats do not change it.
  - The fold's description of both devices is accurate. Remaining defects: M-1 (dropped keys), M-2 (network version, since Ledger checks every key's version) and M-3.
- **2016·ρ trade-off (Q6, §6 L4636-4650).** Verified. At ρ = 660 it equals the old rule. Below 660 the smaller threshold helps the "earlier by" clause and slot 0's "not within". The only loss is on the member's "within" side at some ρ < 660 where the old rule held but the rule fails at 660. That forces a block lock (a block wait or a height) more than 2016 blocks from the deposit at 660 s, as stated. The statement omits one consequence. Between two time locks the test now flags any m < s with m ≤ 2016·660 and s > 2016·540, a 2.8-day band (12.6 to 15.4 days) in which moving a deadline earlier by any amount is "open". Under the old rule only straddling 15.4 days was. That is consistent with "for any ρ" and not a defect, but a sentence in Q6 would help owners read `--open-slot` refusals.
- **(t, ρ) vertex method.** Every piece is affine in (t, ρ): a constant, t + vρ, T + (H − h)ρ, t + 512v, t, and the threshold offsets. Each condition is a finite union of convex polygons, as stated. The "Q before P" phrasing (every piece of Q below some piece of P) is equivalent to max Q < max P. The far-lock rule (ends plus crossings, at a fixed t) is exact. The decision rule "read off their vertices" is not exact under strict inequalities: see **I-1**. Clause 1 of the open test is safe (one strict constraint per region). The "earlier by" clause and the reorder test are not. Treating t as real rather than an integer second errs toward refusing and is harmless.
- **660 s heir test.** 660 s is the most-refusing rate for the one-sided test: time locks cancel less, and block waits cancel against 2016 · 660. For heights on the time axis with a deposit at the tip, (H − h − 2016)ρ ≤ 0 does not depend on ρ. Consistent with §5c's "Other rows are necessarily open" (Part 1).
- **164 + `max_weight_to_satisfy`.** Verified at rust-miniscript ff4732e, `src/descriptor/segwitv0.rs` L70-84 and L266-272 (Part 1).
- **Recomputed vectors.** 570.44 / 620.04 (N-5 example), 595.24 / 620.04 (first M-1 vector, N-2), 1,296,000 / 1,330,560 / 1,320,000 / 1,584,000 (M-7), 2,880 = 64·45, 37-bit header. All correct except the rounding in N-2.

## Totals

Critical: 0, Important: 1, Minor: 3, Nit: 6
