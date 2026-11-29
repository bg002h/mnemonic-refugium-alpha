# REVIEW mr1 r35 — build errata E1–E28 fold + Q25 owner ruling

Target: `design/SPEC_refugium_mr1.md` at 066df51 ("Fold build errata E1-E28 and close Q25 consequences as owner ruling").
Scope: faithfulness of the E1–E28 fold, internal consistency of the E28 common-rate reformulation of §6 open/reorder/far-lock tests, and residual "pending" Q25 wording.

Owner rulings in §9 are fixed, and so is E28 §1's common-rate rule ("flag if the condition holds for some rate in 540 … 660 s"). The build implements the errata, so each finding is judged against the errata text in `errata.md` (the build thread's copy).

Grading: Important means a user who follows printed instructions can reach it and it leads to lost funds, a re-issued stolen key or failed recovery, or it is a spec/code divergence the build would implement wrongly.

(Written incrementally.)

## Part 1: errata fold checklist

| Erratum | Folded? | Notes |
|---|---|---|
| E1 | Partly | The vector list is replaced, but §5a's malleability paragraph (L2700-2703) still names the uncarriable K-typed `andor` Y as its example. The replacement vector gives no shape and no expected outcome. See M-2 and N-1. |
| E2, E3, E4 | Yes | The A1/N1 units, `c:` as `pkh()`, and the `andor` pair's Y descent all match. |
| E5 | Yes | The Liana key is `@0`, the card's keys start at `@1`, and it has no origin. This agrees with §5a's renumber-and-map rule. |
| E6 | Faithful to the erratum, but the rule is wrong | See **I-1**. The fold also drops two checks the build makes and leaves the mismatch outcome unstated. See M-5. |
| E7, E8, E9, E12 | Yes | |
| E11, E13, E14 | Yes, as *provisional* under Q11 | |
| E16 | Yes, with a nit | See N-2. |
| E17, E18, E19 | Yes | |
| E20 | Yes | §4's decode order matches E20's seven steps, with the E24 self-reference rule in step 3. |
| E21, E22, E23 | Yes | |
| E24 | Yes | There is no pad or prefix, the grammar warning is kept, the stay-in list is complete (version plus eight flags: 0-3, 5, 6, 9, 10), only kind-0 entries are compared, and the hash stays *open* under Q1 with its provisional form recorded as "not rulings". |
| E25 | Yes, as *provisional* under Q11 | The exact chunked pad is in §3. The layout, capacity and atomic repair are only in Q11. See N-3. |
| E26 | Yes, mostly | The readings block matches E26. Small omissions are covered in N-4. |
| E28 §1 | Yes, with internal inconsistencies | See M-1, M-3, M-4 and N-5. |
| E28 §2 | Yes, with one inconsistency | See M-6. |
| E28 §3 | Yes | §5 first receivable epoch. |
| Q25 "pending" wording | Removed | Every Q25 "pending" marker outside the status history is gone (§3 L1617, §5c L3996 and L4202, §7 L5913, §9 Q25). Two unrelated "pending the owner" markers remain (L1919 residue, L3211 r23 M6 scope). See N-6. |

## Part 2: findings

### I-1 (Important) §7 `member --as policy`, E6: one card-only seat blocks registration, and a keyed card was built to recover without plates

**Section:** §7 `member`, "Key information in `--as policy`" (L5718-5732), and the §7 presets note ("given the seated xpubs").

**Defect.** The fold, following E6, withholds the policy from registration when **any** seat is card-only: "`member --as policy` names such seats and does not offer the policy for registration until their seeds or plates are given." The stated reason is "Ledger and BitBox02 compare both and would find none of their keys." That reason holds only for the signing device's **own** keys. I checked it against source:

- Ledger `app-bitcoin-new` `src/handler/register_wallet.c` (develop). A key is compared byte for byte (`memcmp(&key_info.ext_pubkey, &pubkey_derived, …)`) only when its origin fingerprint equals the device's master fingerprint. Every other key is typed `PUBKEY_TYPE_EXTERNAL` after a network-version check and a point-on-curve check. Registration fails only if `n_internal_keys < 1`.
- BitBox02 `policies.rs` (master). `is_our_key` derives and compares only keys whose `root_fingerprint` is the device's. `validate` requires `has_our_key` (at least one) and no duplicate xpubs. A foreign xpub's depth, parent fingerprint and child number are never checked.

So a policy registers on a device as soon as **that device's** seat is seated from its seed or plate. Card-only seats of other participants, whose parent fingerprint is 0 (and whose depth and child are 0, per md-codec's `xpub_from_tlv_bytes`), do not stop it.

The keyed-card design depends on exactly this case. A fully keyed card "needs no mk1 plates to recover and mints no extra plate" (§7 `upgrade` L5597, §5c L3295-3299), because "the card, in every kit, already carries every seat's xpub". Extra plates exist for one case, stress-2 C1: "losing one ms1 plate … would lose every member while the quorum still exists". On a keyed card the TLV is what replaces them.

**Failure scenario.** An owner upgrades a fully keyed md1 `wsh(multi(2,@0,@1,@2))` with `--role alice=creator:A,B,C`. `upgrade` prints "this card carries every xpub: no extra plate". Years later ms1 C is lost; A and B are a quorum. §7a's recipe says to sign "on the signers that registered the member's policy (`mr member --as policy`)". Alice runs `mr member … --seeds A,B --for-spend --as policy`. Seat `@2` is filled only from the TLV, so `mr` names it and does not offer the policy. Her Ledger (seed A) would have registered it, since `@0` is internal. The printed recipe dead-ends, and the funds are recoverable only by leaving it: importing seeds into a software wallet, which §7a never describes. The same dead end hits an heir or co-signer on a partially keyed card whose plate for a keyed seat is lost. That is failed recovery through printed instructions, on the one card type the spec says needs no plates.

**Fix.** Decide registrability per signing device, not per policy:

- The policy is offered for registration whenever at least one seat is seated from a given seed or plate, with its full xpub and origin fingerprint. The device registering it must hold one of those seats.
- A card-only seat is carried as a foreign key (TLV key and chain code, the card's network version, the card's origin fingerprint when the card has one) and is named: "seats <…> come from the card: a signer holding one of them cannot register this policy; give its seed or plate".
- Refuse only when no seat is seeded or plated.
- Say that another participant's registration of the same member may carry different key information for these seats (a different policy string). That is harmless, because derivation ignores the parent fingerprint.
- Add a vector: fully keyed 2-of-3, seeds A and B, `--as policy`, offered for registration with `@2` named as card-only.
- Mirror the change in the build's `Bip388Policy::for_registration` (E6, FOLLOWUPS `mr-bip388-seated-xpubs`).

### M-1 (Minor) §6 open test: the text does not say that both clauses hold at one ρ

**Section:** §6 "Opening times" (L4535-4545) and "Short locks" (L4655-4660).

**Defect.** A member is open when a path "opens within the short-delay threshold of the tip **while the same path at slot 0 … does not**, or opens earlier … by more than the threshold." The common-rate sentence lists "within the threshold" as a condition on its own: 'A condition ("opens earlier by more than the threshold", "the order inverts", "within the threshold") holds when it holds for some ρ'. That supports a reading in which "member within" and "slot 0 not within" are each existentially quantified over ρ separately. E28's own justification ("a lock compared with itself … cancels at every ρ") only works if the whole conjunction is evaluated at a **single** ρ.

**Failure scenario.** Template path `and_v(v:pk(@1),and_v(v:after(1700000000),older(2100)))` (legal: an absolute time lock with a relative block lock), tip time 1,787,000,000, row `set-wait:2400` on that unit. The pair is on the time axis. Member = t + 2400ρ, slot 0 = t + 2100ρ, T = 1,330,560.

- Joint reading: member within needs ρ ≤ 554.4, and slot 0 not within needs ρ > 633.6. No ρ satisfies both, so the row is not open. This is correct, because the row lengthens a wait.
- Separate reading: the member is within at 540 and slot 0 is not within at 660, so the row is "open".

The separate reading is r1's false positive again, and it contradicts L4665 ("adding a lock … never opens a path earlier"). A Go port that reads §6 rather than the build could implement it.

**Fix.** "The open test's whole condition, both clauses together, holds when it holds at one common ρ; so do the reorder and far-lock conditions." Add this vector (not open) beside `m9_guard_rates_open`.

### M-2 (Minor) §5a: E1's uncarriable example survives in the malleability paragraph

**Section:** §5a member row check, L2700-2703: "a removal inside the X of an `or_d`, including an `andor` there whose surviving pair has a K-typed Y and so becomes the never-dissatisfiable `and_v(v:X,Y)`".

**Defect.** An `andor` Y is K-typed only when its leaves are bare `pk_k`/`pk_h` (for example `c:andor(pk(A),pk_k(B),pk_k(C))`). E1 establishes that md1 cannot carry these: they are refused at parse. The fold fixed the vector list but kept this example, which is the only shape the paragraph gives for why `mr units` and `decode` mark units.

**Failure scenario.** A port author or vector writer builds the K-typed-Y case from this paragraph and gets a parse refusal where a P refusal and a unit mark were expected.

**Fix.** Use the carriable case: "an `andor` there whose surviving pair has a V-typed Y (e.g. `andor(X,v:pk(B),v:pk(C))`), which becomes the never-dissatisfiable `and_v(v:X,Y)`". Or cite E1's `m3_walk_vec_remove_in_or_d_x` shape. Also say whether the `c:andor(…pk_k…)` parse-refusal vector (`m3_walk_vec_c_andor_x`) stays in the list.

### M-3 (Minor) §6: the own-wallet and reorder "exact decision" paragraphs still describe the fixed-rate procedure

**Section:** §6 own-wallet rows (L4610-4618) and the reorder test's "Exact decision" (L4734-4749).

**Defect.** Both paragraphs say every opening time is piecewise linear **in t** "with integer breakpoints", a relative block lock on the time axis being "t plus 540, 600 or 660 s per block", and that evaluating the range ends, the breakpoints and piece midpoints "decides the test exactly". Under the ruled common rate this is false. The member's pieces are affine in (t, ρ), so breakpoints in t move with ρ and are rational. A condition can also hold only at an interior ρ, for example when m(ρ) = max(A, aρ) against s(ρ) = bρ with a > b, where s − m peaks at ρ = A/a. The own-wallet paragraph cites "common rate ρ" and keeps the t-only procedure. The reorder paragraph appends "(at the common rate ρ … read off the (t, ρ) regions' vertices)" after "so every such point is an integer", which contradicts it.

**Failure scenario.** A port that implements the procedure as written evaluates ρ = 540 and ρ = 660 on t-breakpoints and misses an inversion or opening that holds only at an intermediate rate. A marked row passes `create` without `--open-slot`, and the consent bit is not set for a path that opens early.

**Fix.** In both paragraphs, replace the t-only procedure with a pointer to the "Opening times" method: "on the time axis the member's pieces are affine in (t, ρ); the decision is read off the vertices of the (t, ρ) regions (above), and on the height axis the t-only procedure below is exact". Keep the integer-breakpoint text for the height axis and for slot 0's 600-s order only.

### M-4 (Minor) §6, Q6: the fixed 2016 · 660 s threshold does not err toward "open" in the clause that matters

**Section:** §6 L4543-4545 ("the short-delay threshold stays 2016 · 660 s on the time axis at every ρ (*default*), so it errs toward 'open'"), L4657, and Q6. This echoes E28 §1's "Recommended default for (2)", which says scaling to 2016·ρ "would be … slightly less conservative".

**Defect.** For the clause "opens earlier than slot 0 by more than the threshold" (m + T < s), and for the slot-0 side of clause 1 (s − t > T), a **larger** threshold flags **fewer** rows. At ρ < 660, a fixed 2016 · 660 s is larger than 2016·ρ, so it errs toward "not open" there. Only the member side of clause 1 errs toward "open". Scaling never flags less, because 2016·ρ ≤ 2016 · 660 at every ρ in range. The rationale behind the *default* is inverted for the main clause.

**Failure scenario.** A path `and_v(v:pk(@1),and_v(v:after(D),older(b)))` with D a time lock, and a row `shift:-j` on the time deadline, so the member binds on `older(b)`. Slot 0 opens at D, and the member opens at t + bρ, with D − (t + 540b) between 1,088,640 and 1,330,560 s. At 9-minute blocks the heir's path opens 12.6 to 15.4 days earlier than slot 0. The fixed threshold passes the row, and the scaled one would refuse it. The effect is within the threshold's own fuzz, so it is not a loss, but the owner's *default* was chosen on a false premise.

**Fix.** Correct the sentence ("a fixed 660-s threshold errs toward 'open' only for the member's within-threshold clause; toward 'not open' for the earlier-by clause"). Then put question (2) back to the owner with the correct direction, or scale the threshold as 2016·ρ, which is at least as conservative in every clause.

### M-5 (Minor) §7 `member --as policy`, E6: build checks missing from the fold, and the equality rule is scoped to the wrong card

**Section:** §7 `member` L5718-5732.

**Defect.** E6 records three behaviours that the fold does not carry:

1. An empty origin requires the BIP-32 master form (depth 0, parent 0, child 0).
2. Every given seat is checked, a dropped key's included.
3. A seat whose xpub fails the check is **refused** (`m3_render_policy_seated_xpub_mismatch_refused`). The spec says only "checked against the card".

Separately, "on a card made with `--no-fingerprints`, the master fingerprint its seed or plate gives, which must equal the card's where the card has one" scopes the equality to the one kind of card that has no fingerprint, so the equality is vacuous. E6 applies it to every card.

The fold also does not say that this check is stricter than (a0) seating, which by §5c does not compare depth, parent fingerprint, child number or network. So a seat that (a0) seats can be refused by `--as policy`, and a reader would take that for a contradiction.

**Failure scenario.** A port that follows the spec accepts a mismatched seat or a non-master empty-origin xpub into a policy that the build refuses. The two implementations then produce different policy strings for the same inputs.

**Fix.** Add: "a seat with an empty origin must be in master form; every given seat is checked, a dropped key's included; a mismatch is refused; the seat's master fingerprint must equal the card's whenever the card has one; these checks are the policy's, stricter than (a0) seating, which does not compare them".

### M-6 (Minor) §7 spending cost: the self-check compares two different quantities

**Section:** §7 "Spending cost", L5503-5513.

**Defect.** A path's weight is "41 non-witness bytes × 4 plus its satisfaction witness". The no-`thresh` self-check still says the largest path "equals `max_weight_to_satisfy()`". The new `thresh` backstop says the largest path "may not exceed **164 +** `max_weight_to_satisfy()`". One of the two is off by 164 WU. E28's own figures (424 against 164 + 331 = 495) show that the comparison is with 164 + the function.

**Failure scenario.** A port implements the no-`thresh` check literally and refuses every member as a "bug", because every path is 164 WU over the function.

**Fix.** "checks that its largest path equals 164 + `max_weight_to_satisfy()` (within that function's 1-WU stack-count convention)".

### M-7 (Minor) §5c heir "spends today" test: its rate is not stated now that per-side rates are gone

**Section:** §5c L3201-3206: "open is §6's open-test threshold: the path spends now, or opens within the short-delay threshold (2016 blocks, or the time equivalent) of the deposit". This refusal has **no override**.

**Defect.** Under the old rule, slot 0 converted at 11 minutes, so this one-sided slot-0 test had a defined rate. The fold makes the open test a two-sided common-ρ test with an existential. For a one-sided slot-0 test, "holds for some ρ" means ρ = 540, which flips verdicts.

**Failure scenario.** An heir path `and_v(v:pk(@H),and_v(v:after(1700000000),older(2400)))` is on the time axis because of the time `after()`. At 540 s it opens 1,296,000 s after the deposit, within 2016 · 660 = 1,330,560 s, so `create` refuses the heir's kit with no override. At 600 or 660 s it passes. This blocks issue and does not lose funds, but a port and the build may disagree on the verdict.

**Fix.** State the rate for this test: 660 s, as the old slot-0 side had, or the ρ quantifier explicitly, with the consequence. Add a vector.

### N-1 (Nit) §5a vector list: E1's replacement vector names no shape and no outcome

The replacement reads "a removal inside an `or_d`'s X that leaves X non-dissatisfiable, in a shape md1 carries". It does not give the template or the expected refusal: a P refusal from the member row check, which reports rust-miniscript's type error, per E1. It also sits next to "the refused removal inside the X of an `or_d`", which may be the same vector. **Fix:** give the template of `m3_walk_vec_remove_in_or_d_x` and "refused (P, member row check)". Drop the duplicate if it is one.

### N-2 (Nit) §5b: "as S is read" for preset `none` with S ≠ 1

L2855-2856 says that rows form with S = 1 "is refused (D, §3) as S is read, and so is preset `none` with S ≠ 1". E16 refuses the latter "as the preset id is read", because the id comes after S. Since E8 pins refusal order, **fix:** "…as S is read; preset `none` with S ≠ 1 is refused as the preset id is read".

### N-3 (Nit) E25: the capacity refusal and the chunk-version width appear only in Q11

"at most 2,880 content bytes, which `create` and `upgrade` must check up front" appears only in §9 Q11. §7 `create` and `upgrade` do not list the refusal, which is TRACE `m13a_create_card_over_capacity_refused`. The 37-bit header lists "version 0, chunked flag, a 20-bit chunk-set id …, count − 1 and index, 6 bits each" without the version's 4-bit width. The count-1 refusal and the slice formula (⌈len/count⌉, last takes the rest, `ChunkSizes`) are also absent. All of these are provisional, but they are pinned by vectors. **Fix:** add the capacity refusal to §7 `create` and `upgrade`, and add the 4-bit width, the count ≥ 2 rule and the slice formula to Q11.

### N-4 (Nit) §6 readings block: small E26 and E28 omissions

- The consent-bit warning's range ("every epoch 0 … E_s, deposits from 0 with no upper end") is missing.
- The member row check says "`create` runs it at epoch 0 and E_s, and at the first receivable epoch when a tip is given". §5a already runs every check at those three epochs, and `create` always has a tip, so "when a tip is given" reads as though `create` could skip the first receivable epoch. Name the writer routes (`writer_table` and `writer_policy`) as E26 does, or drop the qualifier.
- "Deposit bounds are the infimum and supremum" does not say how a rational vertex is printed. E28 fixes it: the closure's infimum is rounded down and the supremum rounded up. The bound is printed text that vectors pin, so state the rounding.

### N-5 (Nit) §6 "Opening times": no example of a condition holding only at an interior ρ

The far-lock sentence ("ρ = 540, 660 and each rate where two pieces cross") is right. But nothing in the spec says that a condition can hold only strictly inside 540 … 660. That is the reason vertex enumeration is needed, and M-3 turns on it. **Fix:** one sentence with the max(A, aρ) against bρ example, or cite `m9_guard_exact_integer`.

### N-6 (Nit) Two unrelated "pending the owner" markers next to the Q25 closure

L3211 ("Other rows (r23 M6; scope *default*, decided in the r23 fold, pending owner confirmation, r24 N5)") and L1919 (the new residue, "pending the owner") are not Q25 consequences, so the task's check passes. However, Q25's new text says "the decisions of r22 to r30 included". A reader can take that to cover r23 M6 as well. **Fix:** narrow Q25's phrase to "the consequences recorded in this item", or say at L3211 that r23 M6 is outside Q25 and still open.

## Part 3: common-rate reformulation, consistency check (task 2)

- **Common ρ is applied where the owner ruled:** the open, reorder and far-lock tests, and the consented hand-out print. The lock-up window keeps per-side rates (11 minutes for the earliest path, 9 for the others). Printed dates stay at 9 minutes. Slot 0's reorder order stays at 600 s. The ranges map at 600 s. The *default* markings (threshold and j·Δ at 660 s) are consistent across §6, Q6 and Q16.
- **The "decided exactly" claim holds as stated in "Opening times".** Each opening is the max of affine pieces. "A before B by more than c" becomes ∃ piece of B above every piece of A, which is a union of convex (t, ρ) regions. "Within the threshold" (all pieces ≤ t + T) and slot 0's "not within" (∃ piece > t + T) combine into a union of convex regions **when both clauses are taken at one ρ** (M-1). The far-lock maximum of a difference of maxima of affine functions of ρ lies at the ends or at a crossing, and the text lists exactly those.
- **Two paragraphs contradict it:** the own-wallet paragraph and the reorder test's "Exact decision" (M-3). The rationale for the 660-s threshold is inverted (M-4). The one-sided slot-0 heir test has no rate (M-7).
- **Frozen list:** §3 now says "the guardrails of §6 (including their block rates) are owner policy, not frozen", which is consistent.
- **Monotone property:** with the joint reading, a lock shared by both sides cancels at every ρ, and an added lock only raises the member's max at every ρ. So L4665 ("adding a lock … never opens a path earlier") holds.

## Totals

Critical: 0, Important: 1, Minor: 7, Nit: 6
