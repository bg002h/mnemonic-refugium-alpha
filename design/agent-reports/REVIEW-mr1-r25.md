# REVIEW mr1 r25: r24 fold (child letter in child entry, Core rescan passes)

Reviewer: adversarial single-agent regression review (Claude), 2026-09-28.
Scope: `git diff HEAD~1 -- design/SPEC_refugium_mr1.md` (9d071c9, "Fold r24
minors and nits") read in context of the full spec, against
`REVIEW-mr1-r24.md`. Owner rulings in §9 are fixed;
`DRAFT_refugium_rotation.md` is out of scope.

(Findings are appended as the review proceeds.)

## 1. r24 findings: status

| r24 | Status | Residue |
|---|---|---|
| M1 (shared parent letter keyed on given seeds) | **Fixed**: refusal keyed on the card (seats of letter L with different fingerprints, or `L#…` in a role); kit rule names the parent seed; vector. | — |
| M2 (stranger vector counts) | **Fixed**, and refined by the child letter: 2 / 4 / 2 seatings; warnings named; records or `--accept-unconfirmed-seeds`; `export <mr1> --card`. Counts re-derived below and correct. | — |
| M3 (Core rescan one forward pass) | **Fixed**: repeat `rescanblockchain` while `listdescriptors` ranges grow; `address` warning reworded; `-blockfilterindex=1`. | Stop test impractical by hand; fast rescan needs v25 (N-items). |
| M4 (`--exhaustive` via Core) | **Fixed**: ~1,216 imports (1,215,360 / 1000, rounded up: correct), count and time printed, wallet per import, pointer to quick scan / small `--epochs`. | — |
| M5 (in-use children 0 … 15; Q25 text) | **Fixed** in §1a, §3, §7, `create` print; Q25 split into ruling + spec note. | Remedy fails for an in-use child whose letter collides (M1 below); "restored to the owner's r21 wording" is a paraphrase (N-item). |
| M6 (`--child` accepts heir's seed) | **Fixed** by the 4-bit child letter: `--child` refuses a seed whose letter is not the child letter, which excludes H and every cold-seat seed. | Two child entries not refused by D (M2 below). |
| M7 (composition of (d) candidates) | **Fixed**: one rule, one factor per seat; two-parent vector. | — |
| N1–N7 | **Fixed** (N1 per-call edit; N2 named `createwallet`; N3 grammar; N4; N5 "as of tip", *default*; N6; N7). | N2's wsh version (N-item below). |

## 2. Findings

### Critical

None.

### Important

None.

### Minor

#### M1. The r24 M5 remedy for a BIP-85 wallet already in use at 0 … 15 fails when that child's letter is already taken on the card, and nothing tells the owner what to do then

**Where.** §1a (r24 M5): "back it up as its own seed by its own letter,
exactly as a child from 16 on (its own ms1 plate and lettered entry,
given to `create` in `--seeds`)"; §5c `--hot-child` print: "or back that
child up as its own seed with its own entry and give it in `--seeds`, so
its letter is taken and the search passes its index"; §3 `create` print
beside every entry without the child flag: "a child you use at any
index, 0 … 15 included, needs its own entry by its own letter"; §9 Q25
spec note.

**Defect.** A child from 16 on is *chosen* so its letter is free (§1a,
r23 M4). A child already in use at 0 … 15 was not: its word-1 letter is
fixed by derivation, and with k letters in use on the card (seats, the
parent, other lettered entries) it collides with probability about
k/16. Then the printed remedy is impossible: `create` refuses two given
seeds of one letter (§5c), a lettered entry by that letter names the
**seat's** seed, not the child, and no kit mechanism holds a second ms1
plate of a seat letter (kits hold "the ms1 plates of the letters its
`--role` lists"). The only other coverage, `held`, reaches the child
only if the heir is handed its plate outside every kit. (The hot-seat
search is safe here: a colliding letter is skipped anyway; the gap is
coverage.) The new child entry (with its child letter) cannot be used
either: `--bundle-account` takes only a letter or `held`, and a child
entry whose child letter is a seat's letter would *name that seat as the
hot seat* (§3, r24 M6).

**Scenario.** Owner has used Coldcard BIP-85 child 12/0 of seed A as a
phone wallet since 2024; its word 1 starts with H. The card has seats A,
B, H (heir), K (hot, child 24/1 of A). `create` prints "back that child
up as its own seed … give it in `--seeds`"; the owner does, and `create`
refuses "two seeds have letter H" (or, if the owner gives it under
`--accept-12-word` and a role, the letter check still refuses). The
owner, told by the same print that it is otherwise uncovered, has no
supported way to put it on the card; if they give up, the heir's
`export` never derives it and the phone wallet's funds are found by no
kit.

**Fix.** Say, in §1a and in both prints: "if its letter is already
taken on the card, it cannot be named by letter: sweep that wallet to a
new child from 16 on whose letter is free, and back that one up", or
admit a user-written child entry for it (`--bundle-account
<L>/<len>/<i>:<p>:<n>`) with a D/seating rule that only the entry whose
child letter matches a seat is the hot entry and any other child entry
fills no seat (see M2). Also say that a 12-word in-use child needs
`--accept-12-word <n>` (the Lightning text says so; this text does not).

**Grade.** Minor: the loss needs a pre-existing child, a letter
collision, and the owner ignoring a refusal; but the spec's own printed
advice leads there, for roughly one owner in four with such a wallet.

#### M2. Decode rules do not bound the number of child entries, so "the card names its hot seat" can name two seats, and ports diverge

**Where.** §3 decode rules (D) (r24 M6): refuse "a child entry whose
child letter equals its own (parent's) letter, or is the letter of two
seats of the seat map"; §3 "it names the hot seat: when the card has one,
it is the seat of that letter"; §5c (d) "the only child ever tried is
the one a bundle-list child entry names … Every child kept targets one
seat, the seat of the child letter"; §7 `export --child` "must match an
entry".

**Defect.** `create` writes at most one child entry (only
`--hot-child` writes one; `--bundle-account` takes a letter or `held`),
but D refuses only a *repeated* entry. A bundle list with two child
entries (different index, length, purpose, or parent) decodes, and if
both child letters name seats, the card names two hot seats; (d), the
`--child` check ("the entry's child letter"), `--hot-on` ("the child
entry whose child letter is a seat's letter there") and the new
hot-seat labelling each pick one or both, unspecified. The format's own
canonical-bytes principle ("refused, since no release writes them")
says this should be a D rule. Relatedly, D does not refuse a child
letter that names a seat that is not the sole key of a single-key path,
although "the parent's child never fills a cold seat" is now checkable
from the card alone.

**Scenario.** A hand-edited or future-port card carries `A/24/1:86:0`
(child letter K) and `A/12/0:84:0` (child letter B, a cold seat of a
2-of-3). Port 1 applies (d) to both entries: without a TLV, seat B gets
the derived child as a candidate beside seed B, so `member` refuses a
valid member. Port 2 uses only the first child entry and seats normally.
Both claim conformance with a frozen wire format.

**Fix.** Add to D: "at most one kind-2 entry has the child flag", and
"a child letter that is a seat's letter must name a seat whose
placeholder is the only key of one single-key spending path and appears
nowhere else (the §7 `--hot` test)". Add a decode vector with two child
entries, refused.

### Nit

- **N1. Core minimum for `wsh()` miniscript is v24, not v25, for this
  use.** §7 `--history` (r24 N2): "a `wsh()` miniscript template needs
  Core v25 or later, as run in §9 Q4". Verified in the release notes:
  24.0 "The `wsh()` output descriptor was extended with Miniscript
  support. You can import Miniscript descriptors for P2WSH in a watchonly
  wallet to track coins, but you can't spend from them" (#24148); 25.0
  adds spending (#24149) **and** the block-filter fast rescan for
  descriptor wallets ("Rescans for descriptor wallets are now
  significantly faster if compact block filters (BIP158) are
  available"). The rescan wallet is watch-only, so v24 suffices; v25 is
  what makes `-blockfilterindex=1` useful. Say "v24 or later (v25 for the
  fast block-filter rescan the repeated passes rely on)". The other facts
  check out: descriptor wallets are the default from 23.0 ("unless
  `descriptors=false` is set during `createwallet`"); `tr()` miniscript
  leaves from 26.0 (#27255); on master `createwallet` still accepts
  `descriptors` ("Default true, If set, must be true"), so the named form
  works on v30+; `rescanblockchain`'s `start_height` defaults to 0.
  Building a block filter index on an existing node is itself a
  multi-hour job; say so beside the suggestion.
- **N2. The repeat-rescan stop test is impractical by hand.** §7
  `--history`: "the user compares each descriptor's `range` in
  `listdescriptors` with [0, 999] and, while any grew, runs
  `rescanblockchain` again". Verified (master `scriptpubkeyman.cpp`
  `TopUpWithDB`: `new_range_end = max(next + keypool, end)`;
  `listdescriptors` prints `[first, end − 1]`): any hit at all grows its
  descriptor's range past [0, 999] (a hit at index 0 gives [0, 1000]), so
  every wallet with history needs a second pass, and the default scan has
  1,472 descriptors to compare across passes. A pass grows a range only
  when it finds a newly used index, i.e. a new transaction, so the
  equivalent one-number test is "rerun while `getwalletinfo`'s
  `txcount` rose during the last pass". Print that test (keep the
  `listdescriptors` one as its justification), and say that the first
  pass always needs a second one when it found anything.
- **N3. Q25 "restored to the owner's r21 wording" is a paraphrase, and a
  pending spec-note item is now a decode rule.** The r21 text read "whose
  child's letter is free on the card, so it needs no ms1 plate of its
  own; it is a separate seed for the hot seat only and never fills a cold
  seat"; the restored text adds "(word 1)" and "the same-seed guardrail
  treats it as a separate seed". Both match the ruling's substance (as
  the caller states it) but the status note should say "restored to the
  ruling's substance", not "wording", or quote the owner. The r21 closed
  text also carried "a kind-2 entry without it covers its seed's
  conventional children"; the spec note now reverses that and marks it
  pending: good, but say explicitly that this reverses text the r21
  closure carried. Separately, "free excludes the parent's own letter
  (r22 M3)" is listed as awaiting owner confirmation, yet r24 M6 made it
  a **decode refusal** (child letter equal to the parent's): if the
  owner rules the other way, conforming cards would be refused. Note the
  D rule's dependency in the spec note.
- **N4. Stale "the hot seat need not be named".** §5c hot-seat bullet:
  "The card names the hot seat only through its hot entry's child
  letter …, so `create` (and `upgrade`) names it at issue …. **At
  hand-out** (r20 M4) the hot seat need not be named". The "so" no longer
  follows: the card now names it, so `decode`, `member`, `address` and
  `verify` can label seat <i> as the hot seat (and `member`'s single-key
  warning could say "the hot seat's key"). Either have them print it or
  reword to "the card names it; the hand-out warning below does not
  depend on that". No remaining "the card does not mark its hot seat"
  text was found; the `--hot-on` sentence was correctly narrowed to
  "no card names the other sets its hot device serves".
- **N5. `--child` warning contradicts the child-letter drop.** §5c
  stranger vector and §7 `--child`: with `--child 2=A/24/i`, `export`
  "warns 'seed 3 has letter A but its child 24/i is not seed 2: seed 2 is
  used, as you declared; if seed 3 is the parent, drop `--child`'"
  "whatever A′'s child's letter". When A′'s child's letter is not K, the
  card's child letter already proves seed 3 is not the parent (§5c (d)'s
  drop warning), so "if seed 3 is the parent, drop `--child`" is wrong
  advice. Say: when the derived child's letter is not the child letter,
  print (d)'s drop warning instead; the "if seed m is the parent" text
  only when its child has the child letter.

## 3. Checks that passed

- **Bit arithmetic.** Child entry: kind 2 + held 1 + letter 4 + child 1
  + len 1 + index 4 + child letter 4 + purpose 2 + varint(0) 4 = 23 bits
  (19 before). 4 + 34 + 34 + 23 = 95 bits = 19 symbols exactly; 4 + 34 +
  23 = 61 bits → 13 symbols (was 57 → 12); the lettered alternatives (86
  → 18, 52 → 11) are unchanged. The §9 Q1 field list and the §10
  "10–20 symbols for a few entries" estimate still hold. The layout line
  matches the prose order.
- **New decode refusals vs other rules.** "Child letter equals the
  parent's" agrees with `create`'s search (never the parent's letter,
  r22 M3) and the owner-heir vector (child 24/0 of A has letter A, so
  i = 1). "Child letter on two seats" agrees with "the hot seat carries
  the child's own letter, which no other seat has" and cannot fire on a
  legitimate shared-letter `upgrade` card, since the child letter is
  always free there. A cheap-wallet-only entry's child letter is no
  seat's by construction. Residual: M2 (count of child entries).
- **"The card names its hot seat."** Consistent in §3, §5c seat map,
  (d), the hot-seat bullet, `--hot-on`, and §7 `--child`; no remaining
  "does not mark" text. Residual: N4.
- **Seating count.** §5c (d) ("one factor equal to its number of
  candidates") and §7 `export`'s product ("the number of candidates for
  the hot seat …, one factor for that seat") agree, and the separate
  "two candidate children" factor is gone from both.
- **Vector counts.** Stranger vector: seat A plate vs A′ = 2; A′'s child
  not K → dropped, (c) seats K from seed 2 → 2; K → hot seat {seed 2,
  A′'s child} → 2 × 2 = 4; with `--child`, 2. Two-parent vector: seat A
  {A, A′} (r19 M8) = 2; A′'s child not K → A's child alone (exactly one
  kept, no given seed of K) → 2; K → 2 × 2 = 4. All correct under the
  stated rules. Residual: N5 (warning text).
- **`--child` (r24 M6).** Letter check excludes H and every cold-seat
  seed; TLV check now confirms; the "unconfirmed" branch is limited to
  no-TLV or cheap-wallet-only entries. Consistent with (d).
- **Shared parent letter (r24 M1).** Keyed on the card, vector refused
  with only C1 given; the kit rule names the parent seed.
- **Q25.** Ruling text matches the owner's ruling as stated: BIP-85
  child of a cold seed, no ms1 plate, first index 0 … 15 whose word-1
  letter is free, separate for the same-seed guardrail for the hot seat
  only, never a cold seat. The spec note is clearly separated. Residual:
  N3.
- **Core facts** (fetched 2026-09-28: release notes 23.0, 24.0.1, 25.0,
  26.0, 30.0; master `wallet/rpc/wallet.cpp`, `backup.cpp`,
  `transactions.cpp`, `scriptpubkeyman.cpp`): `createwallet` named
  arguments and `descriptors=true`, default-descriptor from v23, `tr()`
  miniscript from v26, `listdescriptors` `range` inclusive,
  `rescanblockchain` from height 0 by default, range growth on a used
  index, block-filter fast rescan wording. The M4 arithmetic (1,215,360
  descriptors × 1000 = 1.2 × 10⁹ scripts; 1,216 imports of 10⁶) is
  right. Residual: N1, N2.
- **N1–N7 of r24** all applied as described; the heir-file edit rule is
  now per call kind and unambiguous.

Critical: 0, Important: 0, Minor: 2, Nit: 5
