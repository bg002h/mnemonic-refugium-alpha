r1 trust: 1C/6I/4M/1N

# W-14 design review r1, lens: trust (T1 …)

Reviewer: Opus (xhigh brief), read-only. Design `design/DESIGN_w14_refugium_roles_seeds.md`
draft r4 at 89b52fd7 (base origin/master 6b210222). Line numbers are the design's at
89b52fd7; "spec Ln" is master's spec. Settled rulings were not re-litigated; where a fix
touches a ruling's scope it is offered as a must-decide.

## Known-item grades (only those in the trust lens)

| Item | Grade | Why |
|---|---|---|
| builder r4 6.5 (a root's whole `--root-letters` value omitted) | **I** | Worse than NIT: the omitted root's seats stop being root-made, so the creator's closure (§5.5) and the alone-spend table drop them, and the new card prints no index line for that root; every later instruction (AT34, the later-card line, "Adding a person" step 3) copies from the **newest** card's notes, so the omission is permanent and `mr lost-or-stolen root` later misses those seats. Folded into T2. |
| builder r4 6.11 (two "root 1" index lines after a new-root successor) | **I** | Worse than MISSING: the next card's copy instruction fails as printed (MD38 (a): "root 1 is given twice"), and a holder who keeps the old line can, with the old (compromised) plate, grow a fresh seat from a replaced root with no warning. Finding T6. |
| §9 MD38 | **M** | Items 1 and 2 change no trust result (item 1 (a) turns 6.11's duplicate into a fail-closed usage refusal). Item 3 (ii)'s reason "a wrong plate … taken as the `none` root is caught by AT28's run with that root's plate" holds only for a passphrase typo: a wrong plate typed with conviction at `create` is typed again at AT28 and passes, and the yearly line keeps passing (needs: a reserve `none` root, and a third plate typed for it; the regrow lines then name the wrong plate). MD35 (b) accepted the unchecked first growth; only the stated reason is too strong. |
| builder r4 2.6, 2.10, 2.11, 2.12, 5.2, 6.7, 6.8, 6.9, 6.10; §9 MD39 | — | Outside the trust lens (cites, sites, recovery and rehearsal commands); not graded here. |

## Critical

### T1 — A grown seed whose parent's seat was replaced escapes the closure and `T_c` (§4.9 L1548-1552; §5.5 L1683-1688) — fold r2 f5f4fdd6

**Claim.** The closure and the thief's keys follow parents **seat by seat on the card
read**, but parentage is between **seeds**; when a parent's seat is replaced on a
non-theft successor and its grown child is kept, nothing counts the parent's plate, so a
stolen root (or the old parent plate) regrows a kept seat that `mr lost-or-stolen` does
not replace and that the alone-spend table says nobody else can sign.

**Scenario.** Base card: root 1 grows alice's B (@0) and bob's D (@1); an addendum adds
dana's gift K (@5, `gift-solo`), grown from D (§2.8). Bob dies; "Replacing a seat"
replaces @1 with a new seed D' on a successor that keeps @5 (MD23 (c) allows it; the
successor takes `--grown @5=D`, which G26 accepts because D is on a retired card given,
L403). D's plate stays in bob's papers (spec L22896-22897: "a letter stays used while its
plates are kept, retired seats included"). Then:
- *Root stolen.* `mr lost-or-stolen <live card> root --root-letters B,D --grown @5=D …`.
  T_c = root-made **live** seats = {@0} (D is retired: spec L22288-22290 makes no live
  seat root-made from a retired letter). The new rule adds a seat grown "from the seed of
  a seat already in `T_c`": K's parent D has no seat in T_c, so K is **not** added.
  AT47's successor keeps @5; the thief regrows D from the root and K from D and spends
  dana's gift at its date. The design's own threat-table row (L1568-1569, "every seat
  grown from a root-made **seed**") says K must go; the mechanism does not do it.
- *D's old plate stolen.* Naming D needs the retired card positionally (spec L23138-23139);
  on the live card D fills no seat, so T_c(live) is empty and K is again not added.
- *No theft at all.* The successor's alone-spend table: bob cannot be a role (a letter on
  no seat is refused, spec L20796-20800), and the creator's closure takes "every seat
  grown from a root-made **seat**" (L1686-1687): D is no seat of the successor, so K is
  in nobody's closure but dana's. The table prints the gift as dana's alone, while the
  creator (root) and whoever holds plate D can spend it.

**Fix (exact text).**
1. §4.9 *The thief's keys*: replace "after today's seats, add every seat of `c` that a
   `--grown` value names as grown from the seed of a seat already in `T_c` (by its
   letter), or from `root` when `root` is named plain; then once more over the seats just
   added (the second level, L192)" with: "after today's seats, add every seat of `c`
   whose seed a `--grown` value names as grown from a **compromised seed**: a seed a plain
   item names (by its letter, whether or not it fills a seat of `c`; a seed only a
   retired card carries is named by giving that card positionally), a root-made seed when
   `root` is named plain (any letter of `--root-letters`, retired or live), or `root`
   itself when `root` is named plain; then once more with the seeds just added as
   parents (the second level, L192). `mr lost-or-stolen` reads each `--grown @<i>=<P>`
   by the letter of the positional card's seat @<i>, and on each card `c` the grown seed
   fills every seat of that letter."
2. §5.5 *Closure*: replace "plus every seat grown from a seed p lists, and every seat
   grown from one of those (…); plus, for a `creator` role, every root-made seat (…) and
   every seat grown from a root-made seat" with "plus every seat whose seed is grown,
   directly or through one grown seed, from a seed p lists; plus, for a `creator` role,
   every root-made seat (…) and every seat whose seed is grown, directly or through one
   grown seed, from a root-made seed; a parent is followed by its letter in the parent map
   whether or not it fills a seat of this card". And add after the table: "For each
   parent letter that fills no seat of this card and grows the seed of a seat of it,
   every kit's notes print: 'seed <K> (seat @<j>) is grown from seed <P>, which fills no
   seat of this card: whoever still holds a plate of <P> can regrow <K> and sign for seat
   @<j>'."
3. §4.8 *Successor replacements*: a new warning (new id), on `--supersedes` when a
   replaced seat's seed is the parent (found or `--grown`) of a kept seat's seed:
   "warning: seat @<i>'s seed <P> is replaced, and seat @<j>'s seed <K>, which this
   successor keeps, is grown from <P>: every plate of <P> still regrows <K>. Replace seat
   @<j> too (`--replace @<j>`), or keep every plate of <P> as safe as plate <K> until you
   do"; and §4.9's threat-table "ms1 seed plate" row, lost and declined: "…; a successor
   when convenient replacing that seat and every seat grown from its seed".

## Important

### T2 — Later-card parentage is unchecked typed input re-printed as the only record; one omission or wrong letter silently narrows every later closure and `T_c` (§2.4 L422-427; §4.6 L1076-1077; §4.9 L1539-1543, L1579-1586) — fold r3 e488eafa (the "only widen" claim), r4 d3d893d1 ("newest card")

**Claim.** §2.4 says "An unchecked declaration can only widen a closure". It can narrow
it: a `--grown` value left out, or one naming the wrong parent letter, removes the link,
and the design makes the newest card's notes the source every later run copies.

**Scenario.** Base card (root 1: B, D); addendum A1 grows dana's K from D (detected,
bob's D given); A1's notes: "grown-from: D grown from root 1 (seat @1); K grown from D
(seat @5)". A CLI holder makes addendum A2 for an unrelated co-signer and copies
`--root-letters B,D` but forgets `--grown @5=D` (or types `@5=E`; G26 accepts any letter a
seat has, G2 prints "not checked"). A2's grown-from line is re-printed "from its `--grown`
input, `--root-letters` and its own detection" (L1076-1077): K is gone (or now "grown
from E"). Later the root is stolen; the page `something-is-lost-or-stolen-first-steps`
and AT34 send the holder to "the kit notes of this set's newest card" (A2): `T_c` gets
{B, D}, never K; AT47 keeps @5; the thief regrows K through D and spends dana's gift.
Every later card copies A2's line, so the loss is permanent. The same holds for a root's
whole `--root-letters` value left out (builder r4 6.5). Master's O31 limit (spec
L22295-22296) was milder: its root lines were copied from the first card's notes, which
no later run rewrites.

**Fix (exact text).**
- §2.4, replace "An unchecked declaration can only widen a closure." with "An unchecked
  declaration is trusted as typed: a value left out, or one naming a wrong parent,
  narrows the closure, the guardrail and `lost-or-stolen`'s `T_c` with no refusal, so a
  later card takes the grown-from line whole (<new id a>) and prints it back (<new id b>)."
- New **<new id a>** (usage, exit 2, before any prompt), on `--addendum-to` and
  `--supersedes`: "`create` on a later card needs `--grown`: one `--grown
  @<i>=<root | P>` per value of the line \"grown-from: …\" in the kit notes of this set's
  newest card, or `--grown none` when that line says no seat of this set is grown"
  (`none` taken alone); the GUI passes `none` when it plans no grown seat.
- New **<new id b>** (stdout, right after AT87c and AT26b): "grown-from given: <values
  | none>; root values given: <values | none>. If the lines \"grown-from: …\" and \"root
  <n>: …\" in the kit notes of this set's newest card name a seat or a root not here,
  stop and run `create` again with every value: a value left out is lost from this card's
  notes and from every later kit's".
- §4.9 *Pages*, first-steps text: "… and, if your kit notes have a line \"grown-from:
  …\", each `--grown` value of that line in the notes of **every** card of this set you
  hold (each value once)".

### T3 — The regrower of an independent parent seat is undefined, so the guardrail misses a parent and its child (§2.4 L416-420; §2.5 L436-438; §8.2 L2167) — fold r2 f5f4fdd6

**Claim.** §2.5 refuses two seats "when their regrowers are equal (both known)" and says
"a parent seat and its child … are one signer", but step 4 gives a regrower only to
"every grown seat", and §8.2 makes it `Option<Regrower>`. An independent seat seed that
grows a child is not grown, so its regrower is `None` and the pair falls back to
fingerprints.

**Scenario.** Advanced: alice's independent B (@0) grows carol's co-signer seed C (@1);
`wsh(multi(2,@0,@1,@2))`, dave at @2; `--accept-grown-cosigner` taken for G5. C's
regrower is B, B's is `None`; `same_seed` → fingerprints differ → no G8, so alice alone
meets the 2-of-3 with no same-seed refusal, while the same set with B and C both grown
from a root is refused (G8). An implementer following step 4 literally ships the miss.

**Fix (exact text).** §2.4 step 4, append: "A seat whose seed is the parent of a grown
seat of this run (found or declared) and has no parent itself gets its own seed as its
regrower; every other seat that is not grown has none (today's rule decides)." §8.2:
"`regrower` is `Some` for every grown seat and every parent seat, `None` otherwise."

### T4 — "Grown ⇒ same signer" refuses every quorum whose co-required seats grow from one root: master's root-mode journeys and Guided's MD7 (a) creator with two or more quorum keys; the design neither counts it nor says what Guided does (§2.5 L436-441; §2.3 L358; §7.7 L2135; §8.8) — fold r2 f5f4fdd6

**Claim.** Under §2.5 a `thresh`/`multi` holding two seats grown from one root is G8.
Master's root-mode fixture j3 (`crates/mr-cli/tests/root_fixtures/mod.rs` `j3`:
`alice=creator:B,C,D,E,F,G,H`, shapes `multi(2,@0,@1,@2)` and `multi(3,@0,@1,@2,@4,@5)`,
all seats root children; `fj2_base/runs.json` j3 and j3b exit 0 today) becomes a refusal
(j3b too: B, C of root 1 in one `multi`). In Guided, MD7 (a) grows every creator seat from
the root, and the GUI spec makes the same-seed guardrail a refusal "in Guided always"
(GUI §4.6.3 item 3, L3390-3392), while its load schedule plans "the creator's signing
seeds" in one quorum (GUI L4200). So a Guided creator who holds two keys of a 2-of-3
cannot mint; if the GUI instead passes `--same-seed`, one plate (the root) is the whole
quorum, which the per-person alone-spend table cannot show (alice is "alone" either
way). §8.8 has no row for the changed fixtures, and §7 has no rule.

**Fix.** A new §9 item (it bounds MD7 (a), a ruling): **MD40 — creator seats in one
quorum.** (a) **Rec**: "In Guided, a creator seat co-required with another creator seat
in one `thresh`, multi or conjunction gets an ordinary seed with its own plate; MD7 (a)
grows the creator's other seats from the root"; §7.7's "How many independent seeds"
default adds "and one for each of your own keys in a quorum beyond the first"; CLI keeps
G8 as written. (b) Guided grows them from the root and asks G8's consent (`--same-seed`)
with G8's text. Either way §8.8 gains: "root-mode fixtures whose co-required seats are one
root's children: j3, j3b (`root_fixtures/mod.rs`), and every journey built on them: refused
by G8; re-recorded with `--same-seed` or with ordinary seeds at those seats".

### T5 — Detection finds a seat with no known key fact "grown" from every given parent (§2.4 L394-396) — r1 8ad7d480 or earlier (bae22626)

**Claim.** "@i is grown from P iff every one of the seat's known key facts matches g" is
vacuously true for a seat with no fingerprint (absent or `00000000`) and no xpub, which
a later card has for any seat its shapes do not use (spec L20483-20516, "need no key").

**Scenario.** Own-root addendum (root 1 given) to a base card where carol's independent
heir seed X sits at @2 with a declared `00000000` fingerprint (warned, not refused,
spec L2867); no shape of the addendum uses @2. Step 1 computes g = grown(root 1, X);
step 2 finds @2 "grown from root 1" with no fact compared. G1 prints it, the grown-from
line records "X grown from root 1", the root index line gains X, and carol's kit gets
the regrow line "besides your plate X, plate root 1 and its passphrase regrow it" —
false; a holder who relies on it and loses plate X loses the seed. Were X a co-signer's,
G5 would refuse a correct set. Conditions: a later card given a parent, a seat it does
not use, `00000000` on that seat; the output is wrong, not a refusal.

**Fix (exact text).** §2.4 step 2, first sentence: "A seat with no known key fact in this
run (no fingerprint, or `00000000`, and no xpub at its path) is never found grown: it is
grown only by a `--grown` declaration (G2)."

### T6 — After a root theft, the new-root successor re-prints the replaced root as "root 1", and the own-root check accepts that root again (§4.6 L1056-1060; §4.8 L1318-1320) — fold r4 d3d893d1

**Claim.** A new-root successor (the stolen-root flow, O22) must give `--root-letters`
for the old root, and §4.6 prints "one index line per `--root-letters` value", so its
notes hold the old root's line and the new root's, both "root 1" (builder 6.11). The
own-root check counts a match on "a seat of a chain card given", retired cards included.

**Scenario.** Root 1's plate is photographed (compromised, still in hand). The urgent
successor replaces every root-made seat with a new root's children. Later the creator adds
a grandchild on an addendum: the notes show two "root 1" lines; copying both is refused
(MD38 (a)), so the holder keeps one. Keeping the old line and typing the old plate: AT87c
refuses its letters (they fill no live seat) and its own text says "give the retired card
that has it with `--card`"; given that, the own-root check matches on the retired seats,
G21/G22 pass, and the new seat is grown from the compromised root. G20 prints only on
`--supersedes`, so no warning. AT28 then passes with the same plate. The thief regrows
the new seat.

**Fix (exact text).**
1. §4.6, after "**One line per root**": "A `--supersedes` run in the new-root form prints no
   index line for its `--root-letters` values: the roots they name are replaced (O22),
   and their letters stay only in part 1b and AT26b; it prints the new root's line."
2. §4.8 *The own-root check*: "'A listed letter matches' counts only a seat of the live
   chain (the live base card and each addendum of it given), never a seat only a retired
   card has. A root whose listed letters match only retired seats is refused, exit 1, no
   override: 'root <n>'s children on this chain were all replaced by a successor: a
   replaced root never grows a seed again (O22; after a loss or theft, O26). Type the root
   plate the newest card's notes name, or grow from a seed of this set'."

### T7 — Two roots are two regrowers on the first card but one on every later card, so a successor (AT47's urgent one included) refuses a shape the first card accepted (§2.4 L416-420; §5.5 L1686) — fold r2 f5f4fdd6 (not updated by r4 d3d893d1's per-root values)

**Claim.** With both roots given, detection gives "root 1" and "root 2" as regrowers, so
`multi(2, B(root 1), E(root 2), @2)` passes G8. A later card without the roots reads
root-made seats from `--root-letters` and, by step 4 and §5.5 ("roots are one regrower,
MD19 (a)"), gives them one regrower, "a root of this set". The successor re-runs the
guardrail on every shape it writes (`app/create.rs:3244`, `:3261`), so the carried shape
is G8-refused.

**Scenario.** A creator keeps two keys of a 2-of-3 on two roots in two places (two roots
are a supported set: j3b). Carol's co-signer device is stolen; AT47 prints the successor
command with part 1b `--root-letters 1:B --root-letters 2:E`; it fails as printed with G8
("grown from one plate …"), in the urgent flow. The creator holds both plates, so
closure-wise "one person" is right, but the guardrail is per plate (§2.5).

**Fix (exact text).** §2.4 step 4, replace "Every seat declared grown from `root` when no
root is given shares one regrower, \"a root of this set\"" with "On a run without the
roots, a seat whose letter is in root <n>'s `--root-letters` value has regrower \"root
<n>\" (the bare list's, \"root 1\"), as when root <n> is given; only a `--grown @<i>=root`
seat, which names no root, takes \"a root of this set\", one regrower with every root
(MD19 (a))"; §5.5's closure keeps every root in the creator's closure, unchanged.

## Minor

- **M1** (G7, §2.6 L463, r2 f5f4fdd6): "the giver can take this gift back: whoever holds plate <P> … can regrow seed <L> and spend it" states no time; the grown gift opens to the giver only at the gift's date, together with the recipient, so a giver can read it as revocable before the date and pick `gift` over the revocable `owner-heir` (G17 says the same "take back" for a different power). Additive fix within the ruled label: "… can regrow seed <L> and spend it from the gift's date on, as <name> can".
- **M2** (G5/G8, §2.6 L461 and §2.5): a grown co-signer that shares a regrower with another co-required seat passes G5 with `--accept-grown-cosigner` and is then refused by G8 (needs `--same-seed` too); G5's "override:" line alone does not let the run pass. Fails closed, both refusals name their override.
- **M3** (§2.2 G12, master's heir checks): "an heir that spends today" and "an heir that holds every seat" read the heir's role letters, not the closure, and §2.2/§5.5 do not say which; an heir whose seed is the parent of a creator or quorum seat passes both (conditions: Advanced seat-seed parent, its child on a seat that spends today); the alone-spend table shows it.
- **M4** (AT22's added way out, §4.8 L1436-1439): printed inside the new-root form, which most often follows a root theft, it offers "your old root" conditioned on "no loss or theft"; the own-root re-run then prints G20, so the guard is a warning only.

## Nit

- **N1** (§2.5, §8.2): `same_seed_quorum`'s reason text (`crates/mr-codec/src/app/create.rs:796-803`, "equal master fingerprints" / "the same letter") is not re-texted for regrower groups; only the refusal's clause (G8) is, so the quorum line prints "equal master fingerprints" for root siblings whose fingerprints differ.

## Outside the lens (ungraded)

- §5.1 permits a second chain in one Refugium, and nothing keeps a root to one chain: given to a second chain's first card (T25's attestation is the only guard), it regrows the same child at each letter, and `lost-or-stolen root` on one chain's cards never marks the other's.
