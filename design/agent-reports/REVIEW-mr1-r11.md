# REVIEW mr1 r11 — fold of r10 (commit fa278a8)

Status: complete. **0 Critical, 3 Important, 6 Minor, 3 Nit.**

Scope: `git show fa278a8` on `design/SPEC_refugium_mr1.md`, read in
context: §1a (BIP-85 convention), §2 (stub downgrade, accepted stub,
set-aside), §3 (header, own-wallet field, bundle list, versioning, set id,
card digest), §4 (seating rule), §5c (seeds search), §5d (both forms,
rules, heir's scan), §6 (own-wallet rows, open test, deadline and horizon
guardrails, unengraved sets), §7 (`create`, `upgrade`, `verify`,
`decode`, `member`, `address`, `current`, `export`, coverage), §9 Q1,
Q21, Q25, §10.

Severity bar: Important only when the problem can lose funds, open a path
early, make recovery fail, or make two implementations diverge.

## Part 1 — r10 findings

| r10 | Verdict | Note |
|-----|---------|------|
| I1 raised horizon leaves shorter engravings | **Fixed, with new problems** | All four parts adopted: (a) new engraving in every kit before a hand-out beyond 10 years, then the old one destroyed; (b) the card digest; (c) §7 coverage now reads "the engraving the owner handed out from"; (d) became a refusal (`--kits-updated`). New problems: the digest preimage is ambiguous (r11 I1); the gate is over-broad (r11 M1); the flag's statement contradicts the keys-changed case (r11 M2). |
| I2 accepted stub depends on inputs | **Fixed for the first template change; gaps remain** | When the predecessor has no accepted stub, the tool now writes the predecessor's (0, 0) stub whatever it is given. Two gaps remain. A table- or delta-only successor does not inherit the stub (r11 I2). `--accept-stub` given without plates, and the retirement `verify --keys` that applies only to §5c per-seat plates, leave plate-based cards unchecked (r11 I3). |
| I3 accepted stub in set id | **Fixed** | Out of the set-id preimage (flag cleared, 32 bits omitted: well defined). A rotation in place inherits it, and `--drop-accepted-stub` drops it. The in-place test is now input-independent. |
| M1 labelled entry misses children | **Fixed** | One rule for every kind-2 entry. `export` derives a label's children from the seed the search matched. |
| M2 passphrase-less children | **Fixed** | §1a, §3 and the checklist line say it, and `create` prints it. |
| M3 8-seed cap vs `held` | **Fixed by bounding `held`, with a wrong hint** | See r11 M6. |
| M4 consent covers later epochs | **Fixed by design choice** | `create` now tests every epoch to E_s over every deposit tip. The decision method for a continuous tip is not stated for the open test (r11 M4). |
| M5 `export` dedupes same-id cards | **Fixed** | Cards are merged only when their digests are equal. Both test vectors are added. |
| M6 marks differ between engravings | **Fixed** (procedurally) | The digest plus "destroy the old engraving". The tool can't see an old engraving the owner hands out from; that is inherent. |
| N1 downgrade names accepted stub | **Fixed** | §2 downgrade list. |
| N2 unneeded consent bit | **Fixed, underspecified** | `decode`/`verify` take no tip, so "receivable epoch" is undefined there (r11 M5). |

## Part 2 — new findings

### Important

#### I1. The card-digest preimage is ambiguous about padding, so two ports compute different digests for the same card
§3 defines the preimage as "the card's whole canonical data bit run: the
epoch header with every field present on the card, then P and its
padding, ..., zero-padded to a byte", with no length prefix. The card
has **two** padding runs: the header is "padded to a 5-bit boundary"
(§3 Layout) before P, and P is padded to the next symbol boundary (0–4
bits) or, for a chunked card, by Q11's padding (≤ 7 bits). The
parenthetical names only P's padding.

- Port A hashes the bits exactly as they are carried: header, header pad,
  P, P pad, then pads to a byte.
- Port B re-serialises from the decoded fields and follows the
  parenthetical: header, P, P pad, then pads to a byte. It has no header
  pad.
- Port C reads "zero-padded to a byte" as replacing "its padding": header
  pad, P, then pads to a byte.

Once the header length is not a multiple of 5, which is most cards, A and
B hash different bit strings. B and C also differ in length whenever a
multiple of 8 lies between |header‖P| and the 5-bit boundary: for example
when |header‖P| = 16, one port hashes 2 bytes and the other 3. So the
digests differ.

The same content engraved as a single string and as a chunked card
also pads P differently, so its digest depends on the physical form, even
though the digest is meant to identify "what the card says".

**Scenario.** The owner mints with the reference `mr`, which hashes the
carried bits, and records digest `9c41…` in every kit. Years later the
heir uses a port that re-serialises. `export` labels the card with a
different digest, and its "nothing found" cause says "if this kit's
recorded card digest differs from this card's, this is not the engraving
the owner last recorded". `verify --digest 9c41…` fails on the genuine
card. So the heir distrusts the right card, or looks for a
"newer" engraving that does not exist. On the owner side, `--kits-updated
<recorded digest>` is refused by the port ("any other value is refused").
The two implementations diverge on a frozen value (§3 Versioning freezes
the construction).

**Fix.** Define the preimage from the decoded content, independent of the
padding and the physical form:
`SHA-256("mr1/card" ‖ u32be(Lh) ‖ u32be(total_bits) ‖ H ‖ P ‖ zero bits
to a byte)`, where H is the epoch header's field bits **without** its
5-bit alignment pad, Lh is its length in bits, and P is `total_bits`
long. All padding is canonical zeros that decode already enforces, so
excluding it loses nothing. The length prefixes remove any
concatenation or padding ambiguity. Then state that a chunked and a
single-string engraving of the same content share a digest. Add test
vectors: a header whose length ≡ 1 mod 5, one where |H‖P| ≡ 0 mod 8, and
a chunked card once Q11 closes.

#### I2. A table- or delta-only successor does not say it inherits the accepted stub, so plates kept since the last template change are set aside by one reading
The fold writes the accepted stub on a **template change** (§5d second
bullet) and inherits it on a **rotation in place** (§5d first bullet, §3
"a rotation in place inherits it"). The third case is a successor on
disjoint chains that keeps P, because only the table or a delta changed.
Of that case the spec says only: "A table-only change keeps P and the
stubs, so it costs one new card per kit and no plate" (§5d). Whether
"the stubs" includes the predecessor's **accepted** stub is not stated.
The template-change rule does not fire, and the inheritance rule is
scoped to in-place.

**Scenario.** A single-owner 2-of-3 has seeds A, B, C and one mk1 plate
per seat.
1. P1 → P2 is a template change, so P2 carries accepted stub X = stub(P1),
   and every plate bears X.
2. The owner changes the slot table: `create --supersedes P2 --seeds
   A,B,C`, making P2b on disjoint chains.
   - Port 1 reads "keeps the stubs" as carrying X.
   - Port 2 writes no stub, since there is no template change and it is
     not in place.
3. With Port 2's P2b, seed A's location burns, and the heir runs `export
   --seeds B,C --keys <plates A, B, C>`. The plates are extra (the seeds
   cover B and C), and every plate matches neither stub(P2) nor a stub
   P2b does not carry, so all are set aside before seating (§2). A's
   xpub is then unavailable and no member can be derived.

This is r10 I2's loss again, through the one path the fold did not cover.
Port 2's owner, handing out with `--seeds`, never meets the stub refusal.
The two ports produce different cards (digests) from the same inputs.

**Fix.** State one rule in §3 and §5d: **every supersede that keeps P
copies the predecessor's accepted stub** (a rotation in place and a
table- or delta-only successor alike), and `--drop-accepted-stub` is the
only way to drop it. A template change writes one by the §5d rule. Also
state that the retirement steps' `verify --keys <kept plates>` applies to
every successor. Add a test vector: P1 → P2 (template) → P2b (table), with
plates bearing stub(P1) seated by P2b with the warning.

#### I3. `--accept-stub` and `--drop-accepted-stub` without plates are unchecked, and the retirement `verify --keys` applies only to §5c per-seat plates
When the predecessor already carries an accepted stub, `create` requires
the kept plates or `--accept-stub old|older`. With records (the normal
input for a multi-owner card whose co-owners' plates are elsewhere) the
owner must guess. The contradiction check applies only to "the given
plates". The safety net in §5d is scoped to "When mk1 plates per seat
exist (§5c)", which is the single-owner seeds-only case. §6's
"`verify --keys` is part of minting" names "the minted plates", and a
template change that keeps every key mints none. `--drop-accepted-stub`
has the same hole: it "refuses when a plate it is given bears the stub",
and none is given.

**Scenario.** A plate-based 2-of-3 with co-owner Bob.
1. P1 → P2 is a template change, so P2 accepts X = stub(P1), and Alice's
   and Carol's plates bear X.
2. Bob later rotates in place on P2, and his new plate is minted with
   Y = stub(P2). His old plate stays in the kits until the old key set is
   swept (§5d).
3. The owner changes the template again: `create --supersedes P2 --keys
   <records> --accept-stub older`, believing every kept plate predates P2.
4. P3 accepts X, so Bob's new plate (Y) matches neither stub. While Bob's
   old plate is still in the kits, the heir holds extra plates. Bob's
   new plate is set aside, and the §4 rule seats his old key, or fails.
   The default `export` derives scripts that never held funds. Nothing in
   the retirement steps caught it, because this is not a §5c per-seat
   bundle.

The spec's own refusal "plates bearing two different old stubs" shows that
this two-group state is expected. Without plates, the tool cannot see it.

**Fix.**
(a) Whenever the successor writes, inherits or drops an accepted stub,
the retirement steps printed by `create --supersedes` include `mr verify
<successor> --keys <every plate in the kit>`. It must pass, warning on
accepted-stub plates, before the first deposit. This applies to every
card with plates, not only §5c per-seat plates.
(b) When the predecessor carries an accepted stub, `--accept-stub` is
accepted only together with `--keys` holding a plate for **each** kept key
(plates are public xpub material in every kit). Without plates, `create`
refuses and says why.
(c) `--drop-accepted-stub` gets the same requirement.

### Minor

- **M1. `--kits-updated` fires on every card with a horizon field. It is
  sound but over-broad, and a precise rule needs one more header bit
  group.**
  *Soundness.* Every engraving's horizon is ≥ 10 years (absent = 10;
  lowering needs `--beyond-horizon`). The owner's gate e_hi(10 y, tip − 180
  d) is ≤ the heir's e_hi(10 y, later tip + 180 d), so the gate never
  lets through a hand-out that a 10-year engraving would miss. The gate
  is sound.
  *Over-breadth.* The harm exists only when a **shorter-horizon engraving
  of the same set id** may be the only one in some kit. That happens only
  after an in-place horizon raise. The gate also fires in two other
  cases, where it is pure friction:
  - a card minted with its horizon from the start;
  - a disjoint-chain successor, which has a new set id, no older
    engraving, and retirement steps that already put it in every kit
    before its first deposit.

  Those are exactly the long-sleep cards (§10) that hand out beyond 10
  years on every deposit. The refusal prints the digest it wants, so the
  flag becomes rote or gets baked into an owner's script. When a real
  in-place raise happens, the flag is typed from habit and protects
  nothing. The gate is also too coarse the other way: after a raise from
  25 to 30 it fires from 10 years, where the old engraving still covers
  everything up to 25.
  *Precise rule.* Add an optional **horizon floor** (1 flag bit + 5 bits,
  inside the horizon field, outside the set id, covered by the digest).
  - `create --supersedes`, making a rotation in place that raises the
    horizon, writes floor = the predecessor's floor if it has one, else
    the predecessor's horizon (10 when it had none). Any other `create`
    writes none.
  - Decode rules (D): the floor must be less than the horizon, and a
    floor of 10 … 30 is encoded as its value.
  - Gate: `member` and `address` refuse an epoch e > e_hi(floor, tip −
    180 d) unless given `--kits-updated <digest>`. A card with no floor is
    never gated.
  - Optionally, `create --supersedes` may drop the floor on a later
    in-place re-engraving when given `--kits-updated <digest of the
    predecessor>`, the owner's statement that the floor's engraving is
    gone everywhere.

  Without a new field, the fallback is to keep today's rule but state it
  as deliberate. A "rotated from a shorter horizon" state cannot be read
  from card bytes, so the gate cannot be narrower.
- **M2. The meaning of `--kits-updated` contradicts the keys-changed
  case.** §6 says the flag is "the owner's statement that every kit holds
  this engraving and each older one was destroyed". §5d says that when
  keys changed as well as the horizon, "the old engraving is kept for the
  sweep ... and destroyed when the sweep is proven". Such an owner cannot
  truthfully pass the flag until the sweep is proven, which may be long
  after the first far hand-out. The harm the gate prevents (a kit
  holding **only** the shorter engraving) needs only "every kit holds this
  engraving". **Fix:** word the statement as "every kit holds this
  engraving (any older one kept only for a sweep, marked)". Keep
  "destroy" as a separate retirement step.
- **M3. A change to the bundle list or seat map alone is unclassified
  in §5d.** The set id also excludes m,
  the seat map, the key check and the bundle list (§3). So a
  bundle-list-only `create --supersedes` (the way §5d tells an owner to
  "update those lists when a set is superseded") is a rotation in place
  by the set-id test. But §5d's re-engraving branches name only "key check;
  the horizon; the accepted stub; the own-wallet field". Neither the
  keep-for-sweep nor the destroy branch applies, so ports print different
  retirement steps. An old engraving with a stale bundle list left in a
  kit hides the newly listed set from that heir. **Fix:** make the
  no-key-change branch "any field outside the set id changed and no key
  changed", which names the bundle list and seat map. For a bundle-list
  change, require the new engraving in every kit before the first deposit
  to any set it newly names.
- **M4. The whole-range open test at `create` has no stated decision
  method.** §6 runs the open test "for every deposit tip in that epoch's
  hand-out range (as the reorder test below defines it)". That imports the
  range but not the reorder test's exact piecewise decision (axis,
  breakpoints, half-unit midpoints). The open test compares with t +
  threshold and with slot 0's path ± threshold, at its own 9/11-minute
  rates. A port that samples the tip per epoch can miss an opening that
  another finds. The consent bit then differs (different cards), or,
  worse, the bit is set for one opening and silently consents to another
  that was missed. That is the M4 hole the fold meant to close.
  **Fix:** state that the open test over the range uses the reorder
  test's exact decision, with the threshold offsets among the
  breakpoints, and that "its verdict must equal this one". Add the
  later-epoch vector with an opening that holds on a deposit interval
  narrower than Δ.
- **M5. The r10 N2 warning needs a tip that `decode` and `verify` don't
  take.** The warning is "consent bit set on row s, which this release
  finds open at no receivable epoch". But "receivable" and the deposit
  range are defined from a given tip (§6), and neither verb has
  `--height/--time`. Ports will pick different ranges. One that uses
  "now" also warns falsely on a correct card whose only opening lay in
  epochs that are no longer receivable ("check this is the card you
  engraved" would then alarm an heir). **Fix:** for this warning, test
  every epoch 0 … E_s over each epoch's whole deadline-bounded hand-out
  window, independent of any tip. That is a superset of `create`'s
  range, so a bit that `create` wrote never warns.
- **M6. The `held` 8-seed advice is partly impossible, and running in
  groups is unspecified.** `create` prints "keep the seeds this entry must
  cover, with the card's own seeds, to 8 or fewer, or name the others by
  label". Labels are seat-map labels 0 … 7, the card's own seats, so a
  hot-wallet or Lightning seed that is not a seat **cannot** be named by
  label. It is also unstated whether `export --seeds <extra seeds only>`,
  whose key-check search then matches nothing, still derives `held`
  accounts. That would be the natural way for an heir with 9+ seeds to
  cover them. **Fix:** drop "or name the others by label", or restrict it
  to seat seeds. State that `export` derives `held` accounts from every
  given seed even when the §5c search finds no assignment, so an heir
  can run `export` once per group of ≤ 8 seeds, and print that.

### Nit

- **N1.** `--kits-updated` must equal a digest the tool computes from the
  card it is reading and prints in its own refusal, so it is a typed
  confirmation, not a check. Say so in §6, so no one reads it as
  verifying the kits.
- **N2.** `--accept-stub old|older` reads backwards: `old` is the newer
  (predecessor's own) stub. r10 proposed `predecessor|inherited`, which is
  clearer. Also consider a template change that **reverts** to P1: `older`
  (X = stub(P1)) equals the new card's own stub, so the D rule forbids
  writing it. There, plates bearing X and plates bearing stub(P2) are
  **both** valid with `old`, so the "refuses plates bearing two different
  old stubs" rule should exempt a group whose stub equals the new card's
  own.
- **N3.** §6 says `create` and `upgrade` run the marked-row open test over
  "the first receivable epoch to E_s", and elsewhere "(and, for `upgrade`,
  epoch 0)". Say that `upgrade`'s whole-range test includes epoch 0 for
  marked rows too.

## Verified, no finding

- **Set-id preimage.** Clearing the stub flag and omitting the 32 bits is
  well defined and one-pass. b and the predecessor id still enter, and
  both are inherited in place, so an in-place card keeps its chains.
- **Digest scope.** It excludes codex32 checksums and chunk headers, so
  chunk-set-id randomness does not split one engraving. Given I1's fix, it
  covers every field outside the set id. A 64-bit truncation is ample for
  an owner-held, non-adversarial identifier.
- **Gate arithmetic.** The owner's e_hi(10 y) at tip − 180 d vs the heir's
  +180 d: the margins cancel, as for the main guardrail. `--for-spend` is
  rightly exempt. `export` output is `"active": false`, so it is not a
  hand-out path around the gate.
- **BIP-85 path.** `m/83696968'/39'/0'/{12,24}'/{i}'` is BIP-85's BIP39
  application with English as language 0. Treating every kind-2 entry
  alike removes the label/`held` asymmetry, and scan cost stays small
  (≤ 8 × 33 accounts per entry).
- **Consent over every epoch.** Moving the whole-range test to `create`
  (rather than r10's suggested hand-out re-test) is sound, given M4's
  exactness. A missed opening with the bit clear is still caught at
  hand-out, and the stderr line still names every short path of a
  consented row.
- **Same-id cards in `export`.** Dedupe only on equal digests, each card
  scanned at its own horizon and key check: correct, and the vectors match.
