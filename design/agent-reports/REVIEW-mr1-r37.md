# REVIEW mr1 r37: r36 fold (region rule, key check, network-aware foreign keys)

Target: `design/SPEC_refugium_mr1.md` at cc6c548 ("Fold r36 findings (exact region rule, key check, network-aware foreign keys)").
Prior review: `REVIEW-mr1-r36.md`. Owner rulings in §9 are fixed, including E28 §1: a common rate, flagged when the condition holds for any ρ in 540..660 s/block.

Grading: a finding is Important only if (a) a user following printed instructions can reach it and it leads to lost funds, a re-issued stolen key or failed recovery, or (b) it is a spec defect that the build would implement wrongly.

(Written incrementally.)

## Part 1: r36 findings, fix check

| r36 | Fixed? | Notes |
|---|---|---|
| I-1 | Yes | The region rule (L4750-4817) replaces "read off their vertices". The reorder "Exact decision" (L5024-5032), the own-wallet whole-range test (L4874-4881), the E28 readings (L5278-5282) and build item (7) all point to it. It is exact (Part 3). The vector recomputes (Part 3). See N-1 below: under default flags `create` never reaches the vector's range. |
| M-1 | Yes | Only carried seats count. A dropped seat is checked and named. See N-2: the vector names no template. |
| M-2 | Yes | `--network`'s version is used, with depth, parent and child 0. md-codec's function is quoted correctly (Part 3). Plate- and seed-seated seats already have "its network" checked (L6036). An older sentence in §7 `--network` still assumes the TLV has a serialisation: see M-2 below. |
| M-3 | Yes, with a new defect | The key check `kc:` is printed by `member --as policy`, by `verify --keys` for each plate, and by `verify` for each TLV seat. §7a step (4) is updated. The check is 32 bits, so it can be ground, and the device never shows it: see M-1 below. |
| N-1 | Yes | The vector is relabelled. The claim ("within 2016·ρ at no ρ") is correct: 2400 > 2016. |
| N-2 | Yes | 1,250,000/2016 = 620.0397 and 1,200,000/2016 = 595.238. 1,150,000/2016 = 570.437. |
| N-3 | Yes | |
| N-4 | Yes, with a new ambiguity | The three prints now say "one-sided, at 660 s". The printed "after N days" can now be read as dated at 660 s, which errs late: see M-3 below. |
| N-5 | Yes | count = max(2, ⌈len/45⌉). I brute-forced every len from 1 to 2,880. The only failure is len = 1 (count 2, last chunk empty), and chunked content always holds the header and P, so it is never 1 byte (Part 3). |
| N-6 | Yes | The heir vectors give `--time 1787000000`, and a card-only seat carries the card's fingerprint and resolved path. |

## Part 2: findings

### M-1 (Minor) §7 `member --as policy`, §7a step (4): the key check is 32 bits and the device never shows it, so it does not catch the substitution r36 M-3 aimed at

**Section:** §7 `member`, "Key comparison" (L6081-6108). §7a Sweep step (4) (L6784-6790). `verify` (L5919-5922).

**Defect.** `kc:` is the first 4 bytes of SHA-256(pubkey ‖ chain code). The spec says "a key check that differs is a different key: stop". It says nothing about the converse, but the printed advice ("compare key checks, never xpub text") is the only cross-participant check the kit gives for a card-only seat. There are two gaps.

1. **It can be ground.** An attacker who controls a key K′ keeps K′ and varies only the 32-byte chain code c′ until SHA-256(K′ ‖ c′) matches a target `kc`. That takes about 2³² tries. Each try costs at most two SHA-256 compressions over the 65-byte input. That is seconds to minutes on one GPU. The attacker keeps full control of K′ and every child: the chain code is theirs too. So a tampered card, or a tampered copy of a single card-only seat's Pubkeys entry, passes the participants' comparison.
2. **It is printed by the host, not by the signer.** The device shows only xpub text (the spec says so). A compromised host running `mr` can put a substituted xpub in the policy and still print the *genuine* `kc:`, computed from the card. The user's device check ("xpub text against their own run's printed text") compares the device with the same compromised output. No grinding is needed.

**Failure scenario.** Carol, an heir, has no plate for `@2`. Her run carries `@2` card-only. Her laptop's `mr` output is tampered: the `@2` xpub text is the attacker's K′ in master form, and the printed `kc:` is the genuine one. Bob reads his `kc:` for `@2` from `verify --keys` with C's genuine plate on a clean machine. The two match. Carol's device shows K′'s xpub, which matches her run's printed text. She registers the policy, and verifies receive addresses against a policy in which the attacker holds `@2`. That is one seat of the threshold, not a direct loss, hence Minor. But the check r36 M-3 added exists to stop exactly this.

**Fix.**
- Widen `kc:` to at least 16 hex digits (64 bits), or 20 (80 bits) if it is read aloud in groups, so that grinding a chain code is infeasible. Add a tag, SHA-256("mr1/kc" ‖ …), so the value cannot be mistaken for another hash (see N-3).
- State the key check's threat model. It detects a wrong or tampered **card or plate** when each participant's host is honest. It does **not** detect a compromised host, because the signer never displays it.
- For card-only seats, give a device-visible check. The master-form xpub text that `mr` puts in the policy is a deterministic function of (key, chain code, network). Print it for **every** seat, plate-seated ones included, as the "card form". Participants can then compare the **card form** text by phone, and the device-screen text of a card-only seat equals that card form. Alternatively, say plainly that card-only seats are not verified against a compromised host, and advise seating every seat from its plate before registering.

### M-2 (Minor) §7 `--network`: "the TLV xpubs' serialisation" does not exist, so the `--for-spend` wrong-network warning cannot be implemented

**Section:** §7, `--network` paragraph (L5349-5352): "On a card with a Pubkeys TLV the wrong network still derives the right scripts but descriptors with the wrong origin paths, which signers refuse, so `member --for-spend` warns when the TLV xpubs' serialisation disagrees with `--network`."

**Defect.** A Pubkeys TLV entry is 65 bytes: chain code (32) then public key (33) (md-codec `derive.rs`, `xpub_from_tlv_bytes`). It has no version bytes. §3 says "the card does not [depend on the network]". The r36 M-2 fold adds that `xpub_from_tlv_bytes` is "always mainnet". So there is nothing for this warning to compare. A build that compares md-codec's reconstruction (`NetworkKind::Main`) with `--network` warns on **every** signet, testnet and regtest run with `--for-spend`, the §7a rehearsal included. A build that finds nothing to compare never warns. Either way, a wrong `--network` on a card whose seats are all card-only is not detected: the coin type changes the rebuilt origin paths, and the scripts do not change.

**Failure scenario.** The §7a signet rehearsal prints "TLV xpubs disagree with --network" on every run. The heir learns to ignore it. Later, on mainnet, a real wrong-network warning (if the build does detect it from plates) is ignored the same way. On a TLV-only card, a mainnet sweep run with `--network signet` by mistake produces signet-coin-type origins that the signer refuses. That is a dead end, not a loss.

**Fix.** Replace the sentence: "On a card with a Pubkeys TLV the wrong network still derives the right scripts but origin paths with the other coin type. The TLV carries no network, so `mr` detects this only through a seed or plate, whose network is checked (§7 `member`), or through an address the user checks against the one they funded. `member --for-spend` prints the network and coin type it used." Drop the warning, or tie it to a given seed or plate whose network disagrees.

### M-3 (Minor) §5c, §7 `member`/`address`: "one-sided, at 660 s for the path" can be read to date "after N days" at 660 s, which errs late for a thief warning

**Section:** §5c hot-path warning (L3996-4001), hand-out "key @i alone spends" (L4005-4009, L6021-6026), and `create`'s template `older()` warning (L5188-5191). The parenthetical reads "one-sided, at 660 s for the path and the threshold alike". Compare §6 L4743 ("printed dates stay at 9 minutes") and L5186 ("a printed date errs early").

**Defect.** For the **test** (whether to warn), 660 s is the most-warning rate. A block wait cancels against 2016 · 660, and a time lock gets the largest threshold. That is correct. But the warning **prints** "<now|after N days>", and the parenthetical attaches 660 s to "the path", whose opening time is exactly what N reports. A build that computes the path's opening once, at 660 s, and prints it reports the thief's window up to 20% late. For `older(2000)` it prints 15.3 days where 540 s gives 12.5 days. That is the unsafe direction for "a thief of the hot device can take deposits there".

**Failure scenario.** The kit notes (the warning "goes into the kit notes") say that the hot key alone spends "after 15 days". The owner, whose phone was stolen, plans a sweep on day 13. With blocks at 9 minutes, the thief could spend from day 12.5.

**Fix.** Say "the test is one-sided at 660 s for the path and the threshold; N, like every printed date and duration, is at 9 minutes (§6), rounded down".

### N-1 (Nit) §6 region-rule vector: `create` under default flags never reaches its deposit range

The vector says "`create` refuses the row without `--reorder-slot`". Its range T … T + 63,000 is "given directly to the decision". With `create`'s default `--min-lead` of 30 days, Q's `after(h + 1100)` (7.6 days out) fails the deadline guardrail. The reorder range then collapses to the tip, where t = T and the constraint t > T + 100ρ fails. A build that writes this as a `create` test gets a different refusal, or none. A range end of T + 63,000 needs ⌈144·L⌉ = 995 blocks of lead, L in (6.9028, 6.9097] days. **Fix:** label it a vector of the decision function, or state the flags. A `create`-reachable variant with an integer lead: Q = `and_v(v:pk(@1),and_v(v:after(<h + 2360>),older(4195476)))`, with `--min-lead 6`. The range end is h + 2360 − 864 = h + 1496, which is T + 897,600. At the member, Q before P iff ρ > 600.064 and t > T + 1360ρ. The closure's vertices are (T + 816,087.04, 600.064), (T + 897,600, 600.064) and (T + 897,600, 660), all ties. The centroid, ≈ (T + 870,429.0, 620.043), inverts.

### N-2 (Nit) §7 `member`: the r36 M-1 vector names no template

"A fully keyed card whose slot switches `off` the only branch holding `@0`" gives no template or row. The preceding vector, `wsh(multi(2,@0,@1,@2))`, has no branch to switch off. **Fix:** name one, for example `wsh(or_d(multi(2,@0,@1),and_v(v:pk(@2),older(52560))))` with a row that switches `off` the `multi` branch. The member is then `and_v(v:pk(@2),older(52560))`, and `@0` and `@1` are dropped. Run with `--seeds A`: refused, with `@0` named "not in this member".

### N-3 (Nit) "key check" reuses the name of a removed feature

"The key check is removed from the header" (L3216), "Without the key check, a seed…" (L3850), §9 Q14 ("the key check is removed") and L1467 and L1563 all refer to the retired `"mr1/keycheck"` seat-map check. r36 M-3 introduces a new, unrelated "key check" (`kc:`). A reader of Q14 can take the new one for the removed one. **Fix:** rename it, for example "key digest" (`kd:`), or qualify every older mention as "the header's former key check".

### N-4 (Nit) §7 `member`: the key check's byte order is the reverse of the TLV's, and no vector value is given

SHA-256(pubkey ‖ chain code) is specified. The Pubkeys TLV stores chain code ‖ pubkey. An implementation that hashes the TLV bytes directly gets a different value everywhere a TLV is involved. Its `member` and `verify` output agree with each other, but not with an independent tool that hashes a plate. **Fix:** add a literal vector. For BIP 32 test vector 1's master key (pubkey `0339a360…9c85c2`, chain code `873dff81…37d508`), SHA-256(pubkey ‖ chain code) begins `9df6fb7a`. The TLV-order hash begins `61d908f6`, which must **not** be produced. If M-1's tag and width are adopted, recompute it.

## Part 3: checks of the touched text (task 2)

### Region rule (§6 "Opening times", L4755-4817)

- **Exactness, every dimension.** Let P̄ be the relaxed set: every constraint closed, every strict one relaxed to ≤. If R is non-empty, pick y in R, and let x be any point in the relative interior of P̄. Then z = x + ε(x − y) lies in P̄ for a small ε > 0, since y is in P̄ and x is relatively interior. So x = (z + εy)/(1 + ε), with a positive weight on y. For a strict f < b, f(x) = (f(z) + ε·f(y))/(1 + ε) < b, because f(z) ≤ b and f(y) < b. Closed constraints hold by convexity. So R contains relint(P̄). The average of **all** vertices of a polytope lies in its relative interior, whether it is a 2-D polygon, a segment (the midpoint) or a point (the vertex itself). So "vertices plus centroid" is exact. When R is empty, no tested point passes the strict test. The spec's own proof sketch says the same.
- **Degenerate cases.**
  - A closure that is a segment: the deposit fixed at the tip (t = T, the create or hand-out open test), or a ρ pinned by two closed constraints. It is decided at its midpoint. Correct.
  - A point closure: the vertex test alone. Correct.
  - A 2-D closure whose strict interior is empty along a boundary. An example is a closure bounded by a strict line that coincides with a closed line in the opposite sense: t ≤ a and t > a. Then R is empty, and every vertex and the centroid fails the strict test. Correct.
  - A strict constraint that is identically 0 < 0 (a piece compared with itself) empties R. Every tested point fails. Correct.
  - A constraint with a zero normal and a positive constant is vacuous. Correct.
  - The box (the range and 540 ≤ ρ ≤ 660) keeps every closure bounded, so the vertex set is finite and the centroid exists.
- **LP equivalent.** Maximising ε with the strict constraints as ≤ −ε is exact. ε stays bounded on the bounded box. The closed-only fallback covers the case with no strict constraints. Correct.
- **Deposit bounds.** R is dense in R̄ when R is non-empty, so the infimum and supremum of t over R are attained at vertices of R̄. With E28's rounding (infimum down, supremum up), "deposit before" errs early. Correct.
- **Decomposition into a union of convex regions.**
  - **Open test:** (within ∧ not-within) ∨ earlier-by. "Within" is a conjunction of closed constraints. "Not within" is ∃k, a disjunct per piece k of slot 0. "Earlier by" is ∃k ∀i, a disjunct per k. The DNF has at most |slot-0 pieces| · 2 disjuncts per path pair. It is well-defined.
  - **Reorder test:** slot 0's order is fixed at 600 s, so "P first at slot 0" is a union of t-intervals, open at tie points and closed at range ends. This is what the rule's "interval of t a test fixes … strict at an end where slot 0's P and Q tie" says. The member's "Q before P" is ∃j ∀i Q_i < P_j, one disjunct per piece j of P. Well-defined.
  - **Own-wallet whole-range test:** the open test's DNF over each epoch's deposit range. The test is existential over t and ρ, so a union of regions is the right shape. No universal quantifier over t arises, so no complement is needed. Well-defined.
  - Every piece is affine in (t, ρ): a constant, T + (H − h)ρ, t + vρ, t + 512v, t, and t + 2016ρ. Every comparison is therefore a linear constraint.
- **r36 vector, recomputed in exact rationals** (Python `fractions`).
  - Q's `older(4195476)` = 2²² + 1172, which is 1,172 · 512 = 600,064 s.
  - Slot 0 at 600 s: P₀ = t + 540,000 < Q₀ = max(T + 660,000, t + 600,064) for every t. At the member: Q < P iff 1100ρ < t − T + 1000ρ and 600,064 < 1000ρ, which gives t > T + 100ρ and ρ > 600.064.
  - The closure's vertices are (63,000, 75008/125), (300032/5, 75008/125) and (63,000, 630), relative to T. At each vertex P − Q = 0, a tie.
  - The centroid is (930032/15, 228766/375) ≈ (62,002.133, 610.0427). P − Q there is 14,968/15 = 374,200/375 ≈ 997.867 s. The spec's fraction is correct but unreduced.
  - At t = T + 62,000 the inversion needs ρ in (600.064, 620). At ρ = 615: Q = 676,500 and P = 677,000. Correct.
  - The infimum of t is T + 60,006.4, which rounds down to 60,006 s. Correct.
  - Reachability under default flags: see N-1.

### Key check (§7 `member`, `verify`)

- The definition is unambiguous: SHA-256 over the 33-byte compressed key ‖ the 32-byte chain code, first 4 bytes, as 8 hex digits.
- It is printed per carried seat by `member --as policy`, per plate by `verify --keys` and per TLV seat by `verify`, and §7a step (4) uses it.
- It is independent of the network, depth, parent and child, as claimed. The plate's key and the TLV's key are the same key at the origin path, so the two values agree whenever (a0) seating passes.
- Defects: M-1 (32 bits, and printed by the host), N-3 (the name) and N-4 (byte order and the missing literal value).

### Card-only foreign keys and `--network` (M-2 fold)

- md-codec `crates/md-codec/src/derive.rs` `xpub_from_tlv_bytes` builds `NetworkKind::Main`, depth 0, `Fingerprint::default()` and `ChildNumber::Normal{index:0}` from TLV bytes [0..32] (the chain code) and [32..65] (the key). The spec's description is accurate.
- mk1 (mk-codec, `consts.rs` L118) carries a compact 73-byte xpub: 4 version bytes, 4 parent fingerprint, 32 chain code, 33 key. Its generator emits both `NetworkKind::Main` and `NetworkKind::Test` plates. A plate therefore carries a network, and §7 `member` checks "its network" for plate- and seed-seated seats. Re-serialising a card-only seat with `--network`'s version (`xpub` 0x0488B21E; `tpub` 0x043587CF for signet, testnet and regtest) makes every key in one policy share one version, which is what Ledger requires. It is consistent with both codecs.
- The residual defect is the older `--for-spend` warning sentence: M-2.

### M-1's carried-seat rule (r36 M-1 fold)

- Counting only seats in the member's renumbered key vector matches Ledger's `n_internal_keys ≥ 1` and BitBox02's `has_our_key` / `validate_keys` (every listed key used).
- A dropped seat is still checked and named, and the refusal names the dropped seeded seats. Correct.
- The vector is underspecified: N-2.

### Chunk-count rule (Q11)

- Brute force over len 1 to 2,880 with count = max(2, ⌈len/45⌉), chunk ⌈len/count⌉ and the last chunk taking the rest: every chunk is 1 to 45 bytes and count ≤ 64 for every len ≥ 2. The only failure is len = 1 (last chunk 0 bytes).
- The chunked content is the header bits, their pad, P and a byte pad. The header alone exceeds 8 bits, so len ≥ 2 always, and no finding follows.
- Pinning the count removes r36 N-5's two-encoder ambiguity.

### 660 s one-sided prints (N-4 fold)

- For the **decision**, 660 s is the most-warning rate:
  - A time lock m warns when m − t ≤ 2016ρ, which is loosest at 660.
  - A block wait v warns when vρ ≤ 2016ρ, whatever the rate.
  - A height H warns when (H − h)ρ ≤ 2016ρ, whatever the rate.
  - For a mixed path, the maximum of these is within at 660 whenever it is within at any rate.
- It matches §5c's heir test.
- The heir vectors check out at tip time 1,787,000,000:
  - `after(1700000000)` is past.
  - `older(2400)` exceeds 2016, so it is not "today", and the path passes.
  - `older(2000)` is at most 2016, so it is "today", and the path is refused.
- The **printed** N is the defect: M-3.

### Q6 band note

m < s, m ≤ 2016 · 660 and s > 2016 · 540 imply that ρ = max(m/2016, 540) satisfies clause 1. The band statement is correct as a sufficient condition.

## Totals

Critical: 0, Important: 0, Minor: 3, Nit: 4
