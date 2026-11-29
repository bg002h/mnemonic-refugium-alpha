# REVIEW-mr1-r6 — adversarial re-review of the round-5 fold

- **Target:** `design/SPEC_refugium_mr1.md` at `a2f99ad` (the fold of
  `REVIEW-mr1-r5.md`). I reviewed the diff with `git show a2f99ad` and read
  the whole spec.
- **Date:** 2026-09-27. **Reviewer:** an independent agent (Claude Opus),
  not the author.
- **Sources:**
  - md-codec `crates/md-codec/src/{encode.rs,decode.rs,tlv.rs,chunk.rs,identity.rs,header.rs,validate.rs,lib.rs}`
    in `/home/claude/descriptor-mnemonic` at `18b4a76`.
  - md1 BIP `bip/bip-mnemonic-descriptor.mediawiki` and
    `design/SPEC_v0_11_wire_format.md` / `SPEC_v0_13_wallet_policy.md`
    (unknown-TLV rule and its history).
  - The rust-miniscript harness `r3proto` (rev `ff4732e`, Segwitv0,
    `sane()` / `insane()`) in the session scratchpad. I re-ran
    `cases8.txt`–`cases10.txt`; every verdict matches r5. The new cases are
    `cases11.txt`–`cases13.txt` (concatenated in `cases_r6.txt`). Every
    typing verdict below comes from them.

**Counts (new findings): 0 Critical / 1 Important / 9 Minor.**

Round-5 verdicts: 7 fixed, 3 partly fixed (fixed with a residue that is
a new finding), 0 not fixed. One more fixed another way.

---

## Part 1 — Verdicts on round-5 findings

| id | verdict | note |
|---|---|---|
| I-1 (I) admitting encoder | **fixed** (residue M-6) | §3, §5c and the set id now name `encode_payload_unadmitted`. I checked `encode.rs:198`: it runs `encode_payload_inner(d, Admission::SkipPolicy, None)`, so it skips F-217, F-218, the unspendable-shape rule and the minimal-version rule. It still runs the structural checks (`validate_placeholder_usage`, multipath consistency, tap tree), and `decode_payload_with_opts` runs the same three, so any payload that decodes also re-serialises. On a decoded descriptor, canonicalisation does nothing: `validate_placeholder_usage` already refuses first occurrences out of order (`validate.rs:27-34`). The frozen list now names only the wire format. The F-217 vector was added. Residue: md-codec's *string* encoders (`encode_md1_string`, `chunk::split`) still admit, and `decode` and `member --as md1` go through them (M-6). |
| I-2 (I) reorder sampled at the tip | **fixed** (residues M-2, M-3, M-4) | The test now covers continuous deposit time t per epoch, and `member`/`address` re-test the order. I re-checked N-3's scenario. At the `create` tip with D(e₀) − tip = 20,000, epoch e₀+1 has d ∈ [min-lead, 72,560], which contains the inversion window (26,280, 65,535), so the row is refused. Residues are in the precise statement of the procedure. |
| M-1 `and_n` positions | **partly** | The position list is gone and a type rule replaces it. But "B and d" is the wrong predicate: X must also be **e**. See **M-1** below. |
| M-2 far-lock | **fixed** (residues M-3, M-5) | 239,073 blocks is correct: 5 × 365.25 × 1440 / 11 = 239,072.7. A shift counts as jΔ. The claim is toned down. Per-row opening dates are printed. The 11/9 direction is stated per test. Residues: to-deadline delay still depends on the tip's phase (M-5), and the reorder direction is circular for mixed kinds (M-3). |
| M-3 lock-up window depends on the tip | **fixed another way** | It is not tested over continuous d. Instead, the tip dependence is stated, `create` prints the smallest safe gap, and hand-out re-tests the window. Hand-out still guards funds, so this is acceptable. |
| M-4 `u16be(total_bits)` | **fixed** | The D rule is `total_bits` ≤ 20,480. I checked `chunk.rs:252-259`: `split` refuses when ⌈8·bytes/320⌉ > 64, that is bytes > 2,560, so the bound is exact. |
| M-5 padding under 5 bits | **partly** | Deferred to Q11, and the chunked vector was added. No upper bound on the padding is stated, and md-codec's reader needs one (M-8). |
| M-6 `upgrade` embeds P | **fixed** (residue M-7) | P is embedded and the difference is printed. I checked `identity.rs`: the template id and the policy id both re-serialise through `write_node(…, d.wire_version())`, so the claim "unchanged" is true. The text still says "byte-identical" in two places (M-7). |
| M-7 `--accept-tip` | **fixed** | Present in the `member`, `address` and `current` synopses, with the heir-scan warning. |
| M-8 strict decode | **fixed** | Default `DecodeOpts` is used, and `MissingExplicitOrigin` is a D refusal. This matches `decode.rs:144-153`. §5c was updated. |
| M-9 status block | **fixed** | |

---

## Part 2 — New findings

### I-1 — Important — an unknown md1 TLV passes every `mr1` decode rule and is ignored, so an older release or a port reads a newer card as an older one

**Sections:** §3 Versioning ("refuses … an unknown md1 payload version; it
never parses a newer card as an older one"); §3 Canonical bytes; §3
frozen list ("only the payload wire format (what `decode_payload` reads
and `encode_payload_unadmitted` writes) is frozen"); §7 `upgrade`.

**Problem.** md1 extends by **adding TLV tags without a version bump**.
The md1 BIP says to "preserve unknown TLV tags verbatim". md-codec does
exactly that:

- `tlv.rs:273-284` buffers an unknown tag into `TlvSection::unknown`.
- `TlvSection::write` re-emits it (`tlv.rs:197`).

The same history shows that such tags can change which keys and scripts
a card means. md v0.13 added `Pubkeys` (0x02) and `OriginPathOverrides`
(0x03) as "purely additive — no v0.11 wire-format change". A v0.11
decoder "skips the unknown TLVs gracefully (recovering template + paths
only)", so it derives the wrong origin for every overridden `@N`.

For `mr1`, the result is:

- the version check does not fire, because the header version is
  unchanged;
- the §3 D rule passes, because P re-emits the unknown TLV bit for bit;
- the key check and the set id hash it and match;
- members are then derived as if the TLV were absent.

The frozen-list sentence does not prevent this. "What `decode_payload`
reads" depends on which md-codec the release links, and nothing in the
spec pins a set of TLV tags.

**Failure scenario.**
1. md-codec vZ adds tag 0x04 with meaning that changes derivation, in the
   way 0x03 did. `mr` release R+1 links vZ and understands it.
2. A user with an md1 card minted by md vZ that carries 0x04 runs
   `mr upgrade` with R+1. P embeds 0x04. The witness and stub checks pass
   under vZ, and the card is issued and engraved.
3. Years later the heir runs `mr` release R (md-codec vX, pre-0x04), or
   the Go port built against the BIP before 0x04 existed. The card
   decodes and the D rule passes. `export` derives members as if 0x04
   were absent, so with different origins or paths.
4. The default scan finds nothing, and `export` says "not proof of
   absence". The funds are not lost, but recovery with that tool fails
   silently. Two conforming implementations of one `mr` version derive
   different members from the same card.

The same thing happens without `upgrade` if a later release of the same
`mr` version starts writing any new md1 TLV in `create`, for example a
label TLV.

**Fix.**
- Add a D rule: the embedded payload's TLV section may contain only the
  tags this `mr` version admits. Name them: Fingerprints 0x01, Pubkeys
  0x02 and OriginPathOverrides 0x03. UseSitePathOverrides 0x00 is already
  refused by §4's use-site rule. A decoder refuses any other tag,
  including tags md-codec keeps in `unknown`.
- Make `upgrade` refuse an md1 card carrying any other tag, naming it.
- In the frozen list, replace "what `decode_payload` reads" with this
  closed tag set plus the md1 wire format as of a named md-codec version.
- Add a vector: an `mr1` card whose payload carries an unknown TLV, which
  must be refused.

---

## Minor

### M-1 — The add-wait rule "B-typed and d" gives a malleable member when X is d but not e; the rule should be "B-typed and e"

The harness shows that for every B, d, **non-e** unit, the rule's
`and_n` form is **INSANE-ONLY (malleable)**, while the `and_v` form is
**SANE**. This holds in every position tried:

| case | template | `and_n` (rule) | `and_v` |
|---|---|---|---|
| V1 | `or_i(thresh(2,pk(A),s:pk(B),sln:after(900000)),pk(C))`, wait on the `thresh` | malleable | SANE |
| V2 | Z of a top `or_d`: `or_d(pk(C),thresh(2,…,sln:after(…)))` | malleable | SANE |
| V4 | `or_i` child in the Z of an `andor` | malleable | SANE |
| W7 | `or_i` child in the Z of a top `or_d` | malleable | SANE |
| V10 / W5 | `or_i(j:multi(2,A,B),pk(C))` | malleable | SANE |
| W9 | `or_i(and_b(pk(A),a:sha256(H)),pk(C))` | malleable | SANE |

- `thresh(2,pk(A),s:pk(B),sln:after(N))` is the common "two keys, or one
  key after a deadline" branch. A unit holding it can take add-wait
  under §5a, because it has no `older()`. Today the rule makes that
  add-wait a refusal (P).
- No funds are at risk, since the row check refuses the member. But the
  rule is frozen per version, and §5a claims "the rule gave a sane member
  in every case tried", which is now false.

**Why e is the right test.** In rust-miniscript's malleability rules,
`andor(X,Y,0)` with Y = `t:v:older(v)`:

- is e iff X is e;
- is s iff X is s;
- is non-malleable iff X is non-malleable and e;
- keeps X's B, o, n, d and u.

So for an e-typed X, the `and_n` form is a **type-exact** replacement,
and it is sane wherever X was sane. For a non-e X, I found no sane
template in which the unit's position needs d:

- V3, W1–W4, W6, X1 and X2 are malleable before any rewrite;
- so the `and_v` form loses nothing there.

**Fix:**
- Use the `and_n` form iff X, with its wrappers, is B-typed and **e**
  (e implies d).
- State the type-exactness argument in §5a.
- Add V1 and V10 as vectors: a non-e d unit that takes the `and_v` form.
- Correct the "every case tried" sentence.

### M-2 — Reorder test: "any path" must include slot 0's paths, and the arithmetic must be exact

- **Breakpoints.** The inversion predicate compares a member pair and
  the slot-0 pair, so it changes at either pair's slope changes and
  crossings. In N-3's own case, the inversion interval (D − 65,535,
  D − 26,280) is bounded by one breakpoint from the member and one from
  slot 0. Both ends of the range are clean.
  - An implementation that reads "any path" as the member's paths only
    evaluates one point inside [D − 65,535, D − min-lead]. That point
    lands inside the window only by luck.
  - **Fix:** say "any path of the member **or of slot 0** of the same
    epoch".
- **Exactness.** With the 9 and 11 minute conversions, breakpoints are
  rationals, and a floating-point implementation can disagree with
  another at an exact tie.
  - **Fix:** specify integer arithmetic. Seconds are blocks × 540 or
    × 660. Compare cross-multiplied, and treat a tie as "not before", as
    the text already implies.

### M-3 — Reorder test: the conversion direction is circular for mixed kinds

§6 says: "reorder test: the path that opened first at slot 0 at 11
minutes, the other at 9". But which path opened first at slot 0 is the
very thing the conversion decides. Two readings are possible:

- **Decide the order first, then convert.** Deciding needs some rate
  first.
- **Convert first, then decide the order.** Here the first path is slowed
  to 11 minutes on the baseline side too. The slot-0 order can then flip
  within the ±10 % band, and a real inversion is not tested at all.

This is the opposite of "errs toward reordered". For example, take a
height `after` for the heir and a time `older` for the owner. With
`set-wait` from 180 to 190 days on the owner's wait, the real inversion
is d ∈ (180, 190) days. That lies inside the ±18-day conversion band, so
one reading misses it, and another port may catch it.

It is owner policy and limited to mixed-kind templates, so it is Minor.
Ports still diverge.

**Fix:** state the test per **ordered** pair (P, Q). There is an
inversion at t if slot 0 has P before Q with P's blocks at 9 minutes and
Q's at 11, and the member has Q before P with Q's blocks at 9 minutes and
P's at 11. Both are linear in t, so M-2's procedure still applies. Also
say how the deposit's own clock maps a future height to a time: the tip's
`--time` plus blocks at that side's rate.

### M-4 — Reorder test: the deposit range's upper end is ambiguous, can be unbounded, and is empty under `--accept-deadline`

- "The last tip at which the deadline guardrail still lets **that epoch's
  member** be handed out" can mean member (e, s) or slot 0 of epoch e.
  With a shift or to-deadline row, the two readings give different
  ranges and different verdicts.
- When member (e, s) has no absolute lock (to-wait on every `after`, or
  an `off` that removes every `after` branch), the range never ends.
  - At t past D(e), slot 0's own heir path is already open, and every
    order it "loses" to the member counts as an inversion.
  - Example: to-wait `v = 52,560` on the heir with the owner at
    `older(26,280)` keeps the owner first for every deposit. It is still
    refused for t > D(e) − 26,280, a comparison against a slot-0 wallet
    that could not be handed out then.
  - The result is over-refusal, and routine `--reorder-slot` then also
    blanket-consents at hand-out.
- `member` / `address` with `--accept-deadline` hand out a member whose
  range [given tip, last tip] is **empty**. The order re-test then tests
  nothing, although `--accept-deadline` consents only to the deadline.

**Fix:**
- Define the end as member (e, s)'s last hand-out tip, capped by slot 0's
  of the same epoch. That cap also bounds the no-absolute-lock case.
- Say that the hand-out re-test always includes a deposit at the given
  tip, as upgrade's epoch 0 already does.

### M-5 — Far-lock: a to-deadline delay still depends on the tip's phase, and a path's combined delay is unspecified

- The delay is measured "at the first receivable epoch … for a deposit
  at the tip". For to-deadline j > 0 on a path whose slot-0 lock is
  `older(v)`, the delay is d₀ + jΔ − v, where d₀ = D(e₀) − tip ∈
  [min-lead, min-lead + Δ). This is I-2's phase problem in the typo
  guard.
- Example: Δ = 65,536, min-lead = 30 days = 4,800 blocks at 9 minutes,
  `to-deadline:+3` on an heir `older(4320)`. The delay is d₀ + 192,288.
  It is refused iff d₀ ≥ 46,785, so about 36 % of `create` tips refuse
  the same row and 64 % accept it.
- "A shift by j > 0 counts as j·Δ" does not say how it combines with
  another unit's change on the same path, such as a shift in the root
  unit plus a set-wait in the branch.
- **Fix:**
  - Measure a to-deadline delay at d₀ = min-lead + Δ, the largest gap of
    the first receivable epoch, so it errs toward "too far", as §6 says.
  - Define a path's delay as the maximum over its locks of each lock's
    own delay, with a shift's lock counted as jΔ.

### M-6 — `decode` and `member --as md1` still reach md-codec's admitting encoder, one layer out from I-1

md-codec's only string encoders admit:

- `encode_md1_string` calls `encode_payload` (`encode.rs:327-329`);
- `chunk::split` calls it too (`chunk.rs:246`).

§2 has `create` **and `decode`** print the (0, 0) md1 card. §4 has
`member --as md1` emit it.

Take a card whose template a later md-codec mint rule refuses (the F-217
shape that §3's new vector covers). A later `mr decode` then errors when
it prints the card, and `member --as md1 --epoch 0 --slot 0` fails.

`export` and `member --for-spend --as descriptor|policy` do not go
through these encoders, so recovery is not blocked. But `decode` is a
recovery verb, and a port may treat the error as fatal. This is the
class md-codec's own F-639 note describes.

**Fix:**
- `decode` prints the (0, 0) md1 card from P. Use the public
  `codex32::wrap_payload(P, total_bits)` for a single string. For a
  chunked card, use `mr`'s own split with `compute_md1_encoding_id`,
  which does not admit.
- If the card cannot be printed, `decode` warns and does not fail.
- Extend the F-217 vector to assert that `decode` succeeds and prints the
  card.

### M-7 — `upgrade` still says "byte-identical" beside "embeds P, not the input bits"

The §7 `upgrade` text now has three statements:

- it "proves member (0, 0) is **byte-identical** to the given md1
  wallet";
- it "refuses … whose member (0, 0) is not **byte-identical** to it";
- it "embeds P … when P differs from the input bits, `upgrade` says so".

For an old card with a non-minimal varint, or a v8 header on a non-Liana
tree, one port refuses the upgrade and another issues it. The members
are identical either way, so no funds are affected.

**Fix:** replace both "byte-identical" with "decodes to the same
descriptor (same template id and policy id); P equals the input bits, or
the difference is printed". The §4 sentence "at (0, 0) it is
byte-identical to the embedded card" is correct as it stands, because
the embedded card is P.

### M-8 — The padding after P needs an upper bound that md-codec's reader accepts

- The §3 rule is now "zero bits up to the chunk-layout boundary defined
  in Q11". Q11 says only that the boundary "is not assumed to be under 5
  bits".
- The `mr` decoder cannot know `total_bits` before decoding. It must pass
  `decode_payload` the whole remaining run, and md-codec's TLV reader
  accepts at most **7** trailing zero bits as padding (`tlv.rs:217-304`,
  `reject_non_zero_pad`'s `bits <= 7` band).
- A layout that leaves 8 or more bits after P gets refused or misparsed
  before the D rule can run.
- The single-string case also lost its explicit bound: at most 4 bits, to
  the next 5-bit symbol.

**Fix:**
- State in §3 that the run passed to `decode_payload` ends at most 7 bits
  after P. That is at most 4 bits for a single string. Q11's layout must
  keep it.
- Or define exactly which bit run the `mr` decoder hands to md-codec.

### M-9 — Consistency

- `member` and `address` apply `--min-lead` (§6: deadline refusal,
  lock-up re-test, and the end of the reorder re-test range), but their
  synopses lack `[--min-lead L]`.
- §6's lock-up paragraph says only "`create` refuses … `--lockup-slot`
  / `--lockup-no-window`". The `upgrade` synopsis carries both flags, and
  the reorder and far-lock paragraphs name `create` and `upgrade`. Name
  `upgrade` there too.
- §9 Q10 still says "Rounds 3 and 4 add new *default*s". Round 5's fold
  adds the 11-minute far-lock threshold (Q16) and the typed add-wait
  rule.
- The far-lock threshold is "239,073 blocks **or more**" but "**more
  than** 157,788,000 s". This is harmless, but pick one.

---

## Checks that passed

- **`encode_payload_unadmitted` bytes = `encode_payload` bytes** for every
  descriptor the latter accepts. `Admission` only gates refusals
  (`encode.rs:142-150`, `242-253`).
- **Template id and policy id** are recomputed from the decoded
  descriptor, not from the input bits. So embedding P in `upgrade` leaves
  the mk1 stub unchanged, and no plate is invalidated.
- **Header versions:** md-codec accepts v4 and v8 (`header.rs:37`) and
  writes the minimal version. A non-minimal v8 is refused by the D rule
  and re-encoded by `upgrade`, as intended.
- **`total_bits` ≤ 20,480** is equivalent to `split` accepting the
  payload, and fits `u16be`.
- **Key check and set id** are both over `u16be(total_bits)` ‖ P,
  zero-padded to a byte, and consistent across §3 and §5c.
- **Reorder decision procedure:** apart from M-2 to M-4, opening times
  are continuous and piecewise linear in t with finitely many
  breakpoints. So evaluating the ends, the breakpoints and one interior
  point per piece is exact, and the verdict no longer depends on the
  tip's phase.
- **Hand-out re-tests:** `member`/`address` re-test the order over
  [given tip, last tip] with the hand-out's own `--min-lead`, which
  closes I-2's gap for later deposits, including presigned moves built
  with `mr address`. `--for-spend` is correctly exempt.
- **Far-lock arithmetic:** 239,073 blocks and 157,788,000 s are correct.
  A shift's delay is at most jΔ at every epoch, so jΔ is the maximum. A
  typo of 2Δ at Δ = 65,536 is 131,072 blocks, 2.24 years at 9 minutes,
  which is below the threshold, as now stated.
- **Harness, rules unchanged by the fold:** S1–S12, T1 and T4 verdicts
  reproduce. The `or_d`-X and `or_c`-X rewrites and removal on the
  rewritten tree (S10, S11) stay sane. Under the typed rule, T1's non-d
  child takes the `and_v` form (SANE), and S2, S2b, S2c, S6, S8 and T4
  take `and_n` (SANE). An e-typed X under the `and_n` form was SANE in
  every case: V5 `and_b(pk,s:pk)`, V6 `multi`, V7 key-only `thresh`, V8
  `n:pk`, and X3 at a leaf's top.
- **Strict decode:** consistent across §3, §5c and `upgrade`.
- **CLI:** `--accept-tip` and `--reorder-slot` appear in every verb that
  §6 and §7 say refuses with them. `member --for-spend` lists
  `--reorder-slot` among the consents it does not need.
