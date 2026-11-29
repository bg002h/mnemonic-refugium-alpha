# REVIEW-mr1-r5 — adversarial re-review of the round-4 fold

- **Target:** `design/SPEC_refugium_mr1.md` at `d6c4b63` (the fold of
  `FUNDS-`, `PROTOCOL-` and `RECOVERY-ENCODING-mr1-r4.md`). I reviewed the
  diff with `git show d6c4b63` and read the whole spec.
- **Lenses:** (1) protocol and miniscript typing, (2) funds safety, (3)
  recovery and encoding.
- **Date:** 2026-09-27. **Reviewer:** an independent agent (Claude Opus),
  not the author.
- **Sources:**
  - md-codec `crates/md-codec/src/{encode.rs,decode.rs,tlv.rs,chunk.rs}`
    in `/home/claude/descriptor-mnemonic`.
  - The round-3/4 rust-miniscript harness `r3proto`, at md-codec's pinned
    rev `ff4732e`, in the session scratchpad. It parses each case in
    Segwitv0 with `sane()` and `insane()`. The new case files are
    `cases8.txt` to `cases10.txt`, and every typing verdict below comes
    from them.

**Counts (new findings): 0 Critical / 2 Important / 9 Minor.**

Round-4 verdicts:

| Report | Fixed | Partly fixed | Not fixed |
|---|---|---|---|
| FUNDS | 13 | 1 (N-3) | 0 |
| PROTOCOL | 6 | 1 (PM4-2) | 0 |
| RECOVERY-ENCODING | 11 | 1 (N-I1) | 0 |

---

## Part 1 — Verdicts on round-4 findings

### FUNDS-mr1-r4

| id | verdict | note |
|---|---|---|
| N-1 (I) epoch 0 invalid | **fixed** | §5 says every row must leave epoch 0 valid, with no override. A table whose last valid epoch is below the first receivable epoch is refused. A card with no valid epoch is a D refusal (§4). The §7 default scan always includes (0, 0). |
| N-2 (I) positive j has no bound | **fixed** (residue M-2) | New far-lock guardrail with `--far-slot`, and `member`/`address` print "path opens <date> (N years)". The claim that it catches "`+2` for `−2`" is false for Δ below about 2.5 years. The threshold's rate direction contradicts the stated rule. The per-row opening-date print that was asked for at `create` was not added. |
| N-3 (I) reorder sampled at two epochs | **partly** | The test now runs at every epoch, but only for a deposit at the `create` tip. Inversions are intervals in d = D(e) − deposit, and they can be narrower than Δ. Hand-out does not re-test the order. See **I-2**. |
| N-4 (I) lock-up window epoch | **fixed** (residue M-3) | Tested over the epoch range, and re-tested at `member`/`address` for a deposit at the given tip, with `--lockup-no-window`. |
| N-5 (I) 9-minute rate is optimistic | **fixed** (residue M-2) | 11 minutes on the side that must open first, 9 on the other. It is correct for the reorder and window tests. |
| N-6 (I) key check filters seatings | **fixed** | The key check now ranks seatings and never removes one. `member`/`address` refuse a mismatch (`--accept-keycheck-mismatch`). `verify --keys` is part of minting for every card. |
| N-7 `current` "whatever the slot" | fixed | |
| N-8 removed paths / `thresh` / key path | fixed | |
| N-9 `--for-spend` consents | fixed | |
| N-10 preimage bytes | fixed | |
| N-11 stale scan figure | fixed | I checked 36 epochs, 2,304 descriptors and about 7 minutes: (1,513,200 − 952,560)/16,384 = 34.2, so e_k = 35. |
| N-12 `upgrade --accept-anchor` | fixed | |
| N-13 constant `0` | fixed | |
| N-14 first receivable epoch | fixed | |

### PROTOCOL-mr1-r4

| id | verdict | note |
|---|---|---|
| PR4-1 (I) removal after add-wait | **fixed** | Removals act on the rewritten tree. Harness S10 `or_d(andor(pk(A),and_v(v:older(3),1),0),pk(C))` is SANE. S11 `and_v(and_v(v:pk(A),v:older(3)),pk(C))` is SANE. Both vectors are listed. |
| PM4-1 bit 31 | fixed | |
| PM4-2 `and_n` form | **partly** | Adopted, but the position list is both too narrow and too broad. Five d-needing positions still get the ill-typed `and_v` form, and one listed position gets an ill-typed `and_n` form where `and_v` is sane. See M-1. |
| PM4-3 constant `0` cascade | fixed | |
| PM4-4 descent wording | fixed | |
| PM4-5 K-typed Y | fixed | |
| PM4-6 65 bytes | fixed | |

### RECOVERY-ENCODING-mr1-r4

| id | verdict | note |
|---|---|---|
| N-I1 (I) payload bytes | **partly** | The preimage is now exact: `u16be(total_bits)` ‖ P, with a D rule on the payload bits. But P is named as `Descriptor::canonical_payload_bytes`, which runs md-codec's **mint-time admission policy**. See **I-1**. |
| N-I2 (I) 8 labels | fixed | m ≤ 32 entries of 3 bits each, at most 8 distinct labels, restricted growth. |
| N-I3 (I) frozen list | fixed | The owner-policy sentence now follows "requires a new version". |
| N-M1 … N-M9 | fixed | The no-op `open` is a D refusal. Classic row 15 applies only to lock-holding units. A zero-row table is written as `none`. The set-id exclusion is explicit. The opcode numbering and zigzag are pinned. Epoch 0 must be valid. The origin rule is reworded. k > n and seeds × seatings are covered. `upgrade --accept-anchor` is present. The size figures check out: 8 × 12–30 bits is 20–48 symbols, and 5 + 3m + 32 bits is 9–11 symbols. |

---

## Part 2 — New findings

### I-1 — Important — the key check, set id and §3 D rule call md-codec's *admitting* encoder, so a later md-codec rule can make engraved cards undecodable and ports can diverge

**Sections:** §3 "Canonical bytes (D)" (payload bits must equal
`Descriptor::canonical_payload_bytes`); §3 Identity; §5c key check.

**Problem.** `canonical_payload_bytes` is `encode_payload`
(`encode.rs:109-111`), which is `encode_payload_inner(d, Admission::Enforce, …)`.
That path runs these mint-time refusals:

- `validate_origin_key_consistency` (F-217);
- `validate_no_duplicate_key_slots` (F-218);
- `validate_unspendable_shape`;
- `validate_minimal_wire_version`.

md-codec's own comments (`encode.rs:155-200`) record the regression this
causes. On 2026-09-19, routing a decode-time hash through the admitting
encoder made shipped 2-of-2 cards unreadable (`md1_decode: fail
OriginKeyContradiction`). md-codec then added `encode_payload_unadmitted`,
which writes the same bytes and applies no policy, for "COMPARISON and
HASHING of cards that already exist, never for minting". The fold pins
three things to the admitting function:

- an `mr` **decode rule**;
- the key check, which is the seeds-only heir's seating test;
- the set id.

**Failure scenario.**
1. A card is issued with `mr` release R, built on md-codec vX.
2. md-codec vY adds a mint-time rule that this card's embedded template
   breaks. This has happened twice in September 2026.
3. `mr` release R+1 links vY. `decode` evaluates the §3 D rule, and
   `canonical_payload_bytes` returns `Err`. The card is refused, which
   breaks "a decoder never refuses a card that any release of the same
   version could issue".
4. Even if the error were caught, the key check and set id cannot be
   computed. `verify --set-id` and `verify --keys` fail, seeds-only
   recovery reports "no match", and `export --seeds` has nothing to
   match against.

The Go port has to choose which admission rules "canonical re-encoding"
includes. If it picks a different set, the two implementations disagree
on which cards decode.

**Fix.**
- Name `Descriptor`-level `encode_payload_unadmitted` (same bytes, no
  admission policy) as P in §3 and §5c.
- Define P as "the structural re-serialisation of the decoded payload;
  no admission rule applies".
- Put md-codec's payload wire format, not its admission rules, into §3's
  frozen list for this `mr` version.
- Add a vector whose template md-codec's current mint policy refuses but
  its decoder accepts. The F-217 shape is one example.

### I-2 — Important — the reorder test samples d = D(e) − deposit at step Δ from the `create` tip; inversion windows narrower than Δ slip through, and hand-out never re-tests the order

**Sections:** §6 "Rows keep the order of paths…" (at every epoch, "for a
deposit at the tip"); `member`/`address`, which re-test only the lock-up
window.

**Problem.** For a pair made of a relative path and an absolute path,
whether they are inverted depends only on d = D(e) − deposit time. This
was N-3's point. The fold iterates e at the `create` tip, so it checks
only the d values d₀ + kΔ. Every epoch's d later sweeps down continuously
from its `create`-time value to min-lead as the tip advances. So every
inversion window in d is eventually reached at hand-out. `create` sees
the window only if the tip's phase puts some d₀ + kΔ inside it.

**Scenario.** This is N-3's own case.

- Template: `or_d(pk(O),or_i(and_v(v:pk(R),older(26280)),and_v(v:pk(H),after(N))))`,
  with Δ = 52,560.
- Row: `set-wait:65535` on R.
- The row is inverted for 26,280 < d < 65,535, a window 39,255 blocks
  wide, which is less than Δ.

Steps:
1. `create` runs at a tip where D(e₀) − tip = 20,000, so e₀ is the first
   receivable epoch at min-lead 4,800. The sampled d values are 20,000,
   72,560, 125,120 and so on. None falls inside the window, so the row is
   accepted with no flag. About 25 % of tip phases behave like this.
2. Two months later, at tip + 10,000, `mr current --lead 9m` (43,830
   blocks) answers e₀ + 1, at d = 62,560.
3. `mr address --slot s` issues the address. Hand-out does not re-test
   the order.
4. The heir alone opens at 62,560 blocks, before the owner's recovery key
   at 65,535.
5. A deposit made later in the same epoch (d near 27,000) lets the heir
   in about 38,000 blocks (≈ 8 months) before the recovery key, with no
   consent given.

**Fix.**
- Define the `create` test over continuous d ∈ [min-lead, D(last valid)
  − tip], so the verdict does not depend on the tip. Opening times are
  piecewise linear in d, so a closed form is easy. Equivalently: for each
  pair, find the d-intervals where the row's sign differs from slot 0's
  sign at the same d.
- Also re-test the order in `member`/`address` for a deposit at the given
  tip, as the lock-up window already is. Refuse unless `--reorder-slot`,
  and print "deposit before <date> or the order inverts".

---

## Minor

### M-1 — The `and_n` add-wait positions are listed ad hoc: some d-needing positions are missing, and one listed position is wrong

The harness confirms the listed positions (N1, N2, N4, and now S1, where
the `s:`-wrapped `or_b` child is SANE). The list still leaves out these
positions, where the `and_v` form is **INVALID** ("requires its left
child be dissatisfiable") and the `and_n` form is **SANE**:

- **S2:** the Z of an `or_d` that is the X of another `or_d`,
  `or_d(or_d(pk(A),pk(B)),pk(C))`, with the wait on B.
- **S2b:** the Z of an `or_d` that is a child of `or_b`.
- **S2c:** the Z of an `andor` inside the X of an `or_d`.
- **S6:** an `or_i` child of an `or_i` that is the X of an `or_d`.
- **S8:** an `or_i` inside `and_b` inside `or_b`.

It also includes one position where the rule's `and_n` form is INVALID
and the `and_v` form is SANE:

- **T1:** `or_d(or_i(and_v(v:pk(A),pk(B)),pk(C)),pk(D))`, with the wait on
  the non-d child `and_v(v:pk(A),pk(B))`.

These are refusals under P, not wrong scripts, so no funds are at risk.
But the stated reason ("these positions need a dissatisfiable unit")
invites a port to implement the rule by type, which gives different
scripts from the literal list. "Below wrappers" is also loose: for
example, `c:` changes the type.

**Fix (frozen rule):** decide the form by the unit's own type. Use the
`and_n` form iff X, as it stands with its wrappers, is B-typed and d.
Otherwise use `and_v` with descent. This rule was SANE in every case
tried: S2–S8 and T4 by construction, T1, U1 to U5 (the Z of the top
`or_d`, `multi`, `thresh`, the top `or_i`, a non-d X holding an
`after`), and N6.

### M-2 — Far-lock guardrail: the rate is converted in the wrong direction, the delay is under-measured, and a claim is overstated

- The threshold "292,200 blocks at 9 minutes" is 5.56 years at 10
  minutes. That errs toward "not too far", contradicting §6's own rule
  that the far-lock test errs toward "too far". Use 11 minutes (239,073
  blocks).
- "A shift's delay is the same at every epoch" is false when slot 0's
  path is dominated by a relative lock at e₀ (a path with both `after`
  and `older`). There the e₀ delay D(e₀+j) − tip − v is less than jΔ, and
  every later epoch shows the full jΔ. Measure a shift's delay as jΔ.
  More generally, take the maximum over the reorder test's range.
- The claim that it "catches … `+2` for `−2`" is false at every Δ below
  about 2.5 years. The default Δ of 65,536 gives 2 × 410 d ≈ 2.2 years.
  Say that only gross errors are caught.
- N-2's per-row "each path's opening date at the first receivable epoch"
  print in `create` was not added.
- The 11/9 rule is also unclear for the open test and for a single path's
  own mixed-kind locks ("which side must open first?"). State the
  direction per test.

### M-3 — The lock-up window verdict at `create` depends on the tip's phase

With a relative owner path of wait v, any deposit made less than
min-lead + v before the heir deadline has a short window. So the
`create` test "at any epoch" becomes a test of whether d₀ at the tip
happens to be ≥ min-lead + v. The same row is accepted or refused
depending on when `create` runs. Hand-out re-tests, so no funds are at
risk. **Fix:** at `create`, test over continuous d as in I-2 and report
the minimum safe d ("deposit at least N days before the deadline").

### M-4 — `u16be(total_bits)` is safe only because of an implicit bound

md1 caps a chunk set at 64 chunks. `split` refuses more than
64 × 320 = 20,480 bits. `reassemble` reads at most 64 × (400 − 37) =
23,232 bits. Both are below 2¹⁶, and `create` must print the (0, 0) md1
card, so every payload `create` issues fits. Nothing in the spec, however,
bounds the embedded payload of an `mr1` card. The `mr1` chunk layout is
open, and a large `tr()` template could exceed 65,535 bits. Rust `as u16`
truncates, and another port may refuse. **Fix:** add a D rule: "the
embedded payload is one md1 can carry (at most 64 chunks), so
total_bits < 2¹⁶". Alternatively, use `u32be`.

### M-5 — "fewer than 5 zero padding bits" constrains the open `mr1` chunk layout

md1's own chunking slices bytes and tolerates up to 7 trailing pad bits
(`chunk.rs` comment). If `mr1` copies that layout, honest chunked cards
break the §3 D rule. **Fix:** state the rule over the reassembled stream
of the (still open) layout, or allow fewer than 8 bits, and add a chunked
vector.

### M-6 — `upgrade` must embed the canonical re-encoding, not the input bits

The §3 D rule refuses payload bits that differ from P. §3 says the layout
carries "the md1 payload bits verbatim", but an older md1 card can carry
bits that md-codec's decoder accepts and today's encoder would not write,
such as a non-minimal varint. `upgrade` of such a card either issues a
card that the D rule refuses, or must refuse the upgrade. **Fix:** say
`upgrade` embeds P (the unadmitted re-encoding, I-1), and prints when P
differs from the input bits. The policy id and stub are over the
canonical form, so they are unchanged.

### M-7 — `--accept-tip` is missing from `member`, `address` and `current`

§7 says these verbs refuse an inconsistent tip and that the refusal names
`--accept-tip`. Their synopses lack the flag, and §6 says "every refusal
names its override flag". The override also voids §6's coverage premise
(owner tip ≤ 180 days ahead). **Fix:** add the flag to the three
synopses, and have it print "an heir's default scan may not reach members
funded with this tip".

### M-8 — Decode options for cards without resolved origins are unstated

§5c implies that "supply on restore" cards exist (they "carry no seat
map"). md-codec's strict `decode_payload` refuses them
(`MissingExplicitOrigin`) unless called with `allow_unresolved_origin`.
The §3 D rule and the set id both need "the decoded payload". **Fix:**
say whether `mr1` admits such cards. If it does, name the partial decode
option. If not, make it a D refusal.

### M-9 — The status block is stale

The status block still says "This text answers the round-2 reviews and
is not yet re-reviewed" after the round-4 sentence. It reads as though
round 2 is current. Drop the stale sentence.

---

## Checks that passed

- **`and_n` add-wait form:**
  - SANE on `or_b`'s first child (N1), on its `a:` child (N2) and on its
    `s:` child (S1).
  - SANE on an `or_i` child in the X of an `or_d` (N4) and of an `andor`
    (S7), and in an `or_b` child (S5, and T4 under `a:`).
  - At the top level (N6, U4). The `and_n` form has exactly the
    dissatisfaction of X.
- **Removal on the rewritten tree.** The `or_d` X add-wait with off Z
  gives `andor(X,W,0)`, which is SANE both nested (S10) and at the top
  (M1, round 4). The `or_c` analogue gives `and_v(v:X,v:older(v))`, which
  is SANE (S11). With add-wait on the `or_b` child and off on its
  sibling, the survivor `andor(X,W,0)` stands alone and is valid.
- **Constant-0 cascade:** consistent with the D keep-only rule and the
  "all removed" cascade. The template shapes `or_d(pk(A),l:pk(B))` and
  `or_d(andor(pk(A),pk(B),0),pk(C))` are SANE (S12).
- **Epoch-0 rule.** It is deterministic from the card, so it is a sound
  D rule, and `create`/`upgrade` refuse it with no override. The scan
  always includes (0, 0).
- **11/9 rate for reorder and window tests.** The owner side is converted
  at 11 minutes and the heir side at 9, which is conservative. Comparing
  blocks with blocks needs no conversion.
- **`current` ignoring `open` locks and counting clamped negative-j
  locks** is safe. Negative j is capped at e_hi with the lead printed.
- **Key check ranks and never filters.** `member`/`address` refuse a
  mismatch, so the N-6 scenario needs an explicit override.
  `--for-spend` only warns.
- **Seeds search counts:** n!/(n−k)! and k!/(k−n)!, with at most 8
  seeds, are ≤ 40,320. The product with K! seatings is an offline hash
  test.
- **Seat-map layout:** m − 1 in 5 bits, then 3m bits, then 32 bits, which
  is 9–11 symbols for m = 3–6. At most 8 distinct labels follows from 3
  bits plus restricted growth.
- **Zigzag and LP4-ext:** the largest value is 131,070, for |j| = 65,535.
  scale's largest is 30.
- **Tip check:** 180 / 16 ≈ 11.25 years of honest drift. The 180-day
  refusal matches the heir's margin.
- **Far-lock arithmetic:** 5 years is 292,200 blocks at 9 minutes and
  157,788,000 s.
