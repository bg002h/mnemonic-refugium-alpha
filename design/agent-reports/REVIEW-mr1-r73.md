# REVIEW-mr1-r73: the second amendment (E47 and E48 final at `e808d37`, two owner rulings)

**Scope.** Working tree against local commit `ecfa2a2`
(`git diff ecfa2a2 -- design/SPEC_refugium_mr1.md`: 305 '+' lines, 59
'-' lines). It folds E47 and E48 as final at build head `e808d37`
(`origin/claude/project-thread-o0042a`, fetched), two owner rulings
(Brian 2026-10-01 01:17: the refusal texts stay; `00000000` decides
nothing), and two coordinator defaults (§5c: a given `mr1` card's
Pubkeys TLV keys count as evidence; "any card given" includes md1
cards, every seat cold, forward order only). The fold record is
`design/agent-reports/FOLD-e48.md` "Amendment (e808d37)".

**Checked against:**
- the errata at `e808d37`, `git diff bfd0721 e808d37 --
  design/SPEC_ERRATA_mr_v0_1.md` (E47 "How its keys address seats",
  the collision test, each seat's identified key, the candidate keys,
  "A given md1 in the hot/cold guardrail", the cross-card print; E48
  (6), (14) and the r3–r11 log);
- the build at `e808d37`:
  - `crates/mr-cli/src/create/sibling.rs`: `seat_keys`, `real`,
    `upgraded_md1`, `undecided_alike`, `keys_agree`,
    `set_aside_upgraded`, `collision_check`, `letter_reuse`;
  - `crates/mr-cli/src/create/uprun.rs`: `seat_keys`,
    `card_slot_fingerprint`, `hot_seat_check`;
  - `crates/mr-cli/src/create/hotrun.rs`: `guard_failure`, the remedy
    constants;
  - `crates/mr-cli/src/create.rs`: `crosscard_impossible`, the
    `00000000` warning;
  - `crates/mr-codec/src/history.rs`: `seat_holds`, `filled_forward`,
    `filled_reverse`;
  - `crates/mr-codec/src/error.rs`: every quoted text;
  - `crates/mr-codec/src/plates.rs`: `satisfies`, `check_satisfies`;
- build FOLLOWUPS at `e808d37`: `mr-m13a-allowlist-refusal-texts`
  (resolved by the owner ruling at `7c0720e`) and `mr-spec-errata-e47`.

**Counts: 0 Critical / 4 Important / 3 Minor / 2 Nit.**

## Verified (no finding)

- **Refusal and print texts quoted in the amendment** match `error.rs`
  and `sibling.rs` word for word:
  - `HotChildOnSiblingSeats`, `HotChildSeatUndecided`,
    `HotChildOnMd1Seat`, `HotChildOnMd1Seats`, `UpgradedMd1SeatsUndecided`
    ("`--sibling` md1 <prefix> has the payload … bind each with `@i=`,
    or leave the card out", seats joined with "and");
  - the placement refusals ("give every key of that path, or bind each
    with `@i=`", "cannot each be the key of a seat of their own on
    <card> …; one of them is not that card's key", "… keys seat @i in
    its Pubkeys TLV with another key: a `--sibling-keys` key must be the
    card's own key for its seat", "… is at <path>, which is no seat's
    origin path on …");
  - both set-aside notes, and the collision text naming "seat @0 or @1".
- **`upgrade` remedies.** `UPGRADE_REMEDY` and `UPGRADE_HOT_ON_REMEDY`
  match the new "The guardrail's remedies" bullet exactly. So does the
  set of refusals they replace (the four forward refusals and
  `HotOnNewerChild`/`HotOnSharesIndex`). `HotChildSeatUndecided` keeps
  its own "bind each" tail, and the bullet does not claim otherwise.
- **The collision test** (§7 L8932 ff.) matches `collision_check`:
  1. every known key (placed or TLV) against every new seat;
  2. then the (fingerprint, path) test, run on `real` fingerprints only;
  3. then (letter, path) for an unknown seat;
  4. else the undecidable refusal.
- **The placement rule** (§7 L8979 ff.) matches `seat_keys`: the three
  identification steps, the fill, the partial and matching refusals,
  and the path, seat, count and repeat refusals. m-2 is the one
  omission.
- **The binding check timing** (*Keys* L9581; status (x); Build impact
  (11)) matches `uprun::seat_keys`: `check_satisfies` runs always, and
  `check_bindings` runs only when every `card_slot_fingerprint` is
  known.
- **The md1 in the guardrail** (§5c L6589 ff.):
  - read by real fingerprint, else identified key, else candidate keys
    (`hotrun.rs:616`, `seat_holds`);
  - `<prefix>` is the policy id prefix, else the template id prefix
    (`md1_id`);
  - nothing prints where nothing decides;
  - the set-aside md1 is not read, and a mirror wallet's is.
- **The cross-card print**: `crosscard_impossible` skips `real`
  fingerprints, `has_sibling_keys` and any identified (TLV) key, and
  returns `None` when seeds are given. This matches L7414–7424.
- **The E47 amendment's provenance.** `git diff 23b6c35 bfd0721` of the
  errata is the single hunk that appends E48 (no E47 change), so E47's
  changes since PR 17 are exactly the r4–r10 ones.
- **Other provenance.**
  - PR 17 is unmerged (`origin/master` is `96f7e8a`), so "not yet
    merged" is accurate.
  - FOLLOWUPS `mr-m13a-allowlist-refusal-texts` is resolved by the owner
    ruling, and its status line records the `00000000` reading agreed
    the same day.
- **The 59 '-' lines** were each read:
  - The replaced lines are the E48 status header, the source block, the
    ruling list, (g), (q), the (x) tail, and Build impact (1) and (11).
  - The E47 Build impact (3) line keeps its words and is extended.
  - §2's E29 line keeps its words ("on it" becomes "on such a record").
  - The cross-card print, the allowlist line and the collision line keep
    their words and are extended.
  - `--sibling-keys`' "Its keys map …" is replaced, and its quoted
    refusal is kept.
  - The *Keys* timing sentence is replaced as E48 (14) reads.
  - The hot seat's "§9 Q38" citation is replaced by the ruling.
  - "The md1 given back" is rewritten. Every earlier case survives: the
    keyed copy, both notes, the bundle list, the unknown-key case with
    both refusal texts, and the differing key. The old "payload equal
    means 'is the md1'" case is deliberately split into the two notes
    (E48 r3 n-2).
  - No vector or requirement was lost.

## Important

### I-1. Ruling (2) is written more broadly than the build applies it, and it contradicts §4, §7 *Keys* and `upgrade`'s given-back test. Build impact (3) is inaccurate. This also answers open note 2.

**Where.**
- §2 L3259–3266: "it identifies no seat and is never compared, so
  `--sibling-keys` placement, …, and `upgrade`'s hot-seat check **and
  seating rule** read a declared or carried `00000000` as no
  fingerprint".
- Status "Owner rulings" L2828–2829 ("it identifies no seat and is
  never compared").
- Status E47 amendment Build impact (3) L2870–2871 ("ruling (2):
  matches the build's readers named in §2").

**Problem.** The build reads `00000000` as none only through `real()`.
That covers placement, the collision test, the letter-reuse warnings,
the history readers (guardrail, confirmation, `--hot-on`), the
cross-card print and `upgrade`'s `hot_seat_check`. FOLLOWUPS records
that reading, scoped that way, as the one agreed.

Everywhere else a declared `00000000` is compared as bytes:

1. **§4's seating rule** is md's own test, which an heir's tools run.
   `plates::satisfies` is
   `slot.fingerprint.is_none_or(|f| key.fingerprint == Some(f))`, raw.
   So a slot declaring `00000000` (step (1)) is satisfied only by a
   plate carrying `00000000`, and a plate with the real fingerprint is
   "conflicting fingerprint" outside the recovery verbs. The E47 warning
   and §9 Q38 rely on this ("`mr verify --seeds` and `mr export
   --seeds` cannot match the seat's seed by it").
2. **`upgrade`'s seating rule and binding check.**
   - The new *Keys* sentence (L9581–9582) says each binding's check
     tests that "its fingerprint is the one the md1 declares, if any".
     `uprun::seat_keys` runs `check_satisfies` with the md1's raw
     `md1.fingerprint(i)`. A key with its real fingerprint, bound to a
     seat whose md1 declares `00000000`, is refused there.
   - `card_slot_fingerprint` returns the md1's declared `00000000` as
     the minted card's slot fingerprint.
   - §4 L4489–4492 and *Keys* L9578–9580 refuse a seating "through a
     `00000000` fingerprint, declared by the md1". That case exists only
     because the rule compares it.

   The only `00000000` that `upgrade`'s rule reads as "not yet known" is
   a key's carried one, on a card that adds the TLV, before the letters.
3. **`upgrade`'s given-back test** compares the raw `fps`:
   - `upgraded_md1`'s keyed-copy check "no declared fingerprint that
     differs";
   - `undecided_alike`'s "tell apart" (`x.is_some()`, all distinct).

   A copy that declares `00000000` where the md1 declares F is not set
   aside. A group with one `00000000` seat and one real one is "told
   apart" and set aside. Read under §2's "never compared", the spec
   gives the opposite in both cases.

So the spec now says two incompatible things about `upgrade` with a
declared `00000000`, and the Build impact's "matches" is false for the
seating rule and binding check. §2 also leaves out a reader that does
apply the ruling: the cross-card-impossible print, which cites §2 at
L7421.

**Recommendation on open note 2.** Yes, §4 needs a sentence, but in the
opposite direction from "the slot declares no fingerprint". §4's rule is
md's test, and `mr` cannot change what an heir's md-based tools compare.
Make the ruling's scope explicit, and keep step (1) comparing the
declared bytes. If the owner instead meant "never compared" to reach §4,
that is a change to md's seating semantics and a build change (§4, the
binding check, the given-back test). It would then need a Build impact
entry and a decision card, not a *default*.

**Proposed fix.**
- §2, replace "it identifies no seat and is never compared, so … (§5c,
  §7 `create` and `upgrade`)" with:

  > in `mr`'s own cross-card and history tests it identifies no seat
  > and is not compared: `--sibling-keys` placement, the collision test,
  > the hot/cold guardrail, parent confirmation and `--hot-on`, the
  > letter-reuse warnings, the cross-card-impossible print and
  > `upgrade`'s hot-seat check read a declared or carried `00000000` as
  > no fingerprint (§5c, §7 `create` and `upgrade`). §4's seating rule
  > is md's own test, which an heir's tools run, and compares a declared
  > `00000000` as it compares any fingerprint: a slot that declares it
  > is satisfied only by a key whose plate carries it (§4 step (1)), so
  > `verify --seeds` and `export --seeds` cannot seat a seed by it (§9
  > Q38), and `upgrade`'s binding check and seating rule compare it so
  > (only a key's carried `00000000` waits for a seed, §7 `upgrade`
  > *Keys*). `upgrade`'s test of the md1 given back compares declared
  > fingerprints as the payload's bytes, `00000000` included (§7
  > `upgrade`).
- §4 step (1), after "takes the one key that satisfies it", add:

  > (a slot that declares `00000000` is satisfied only by a plate that
  > carries `00000000`: §2's ruling that `00000000` decides nothing
  > governs `mr`'s cross-card and history tests, not this rule, which is
  > md's own)
- §7 `upgrade` "The md1 given back":
  - after "with no declared fingerprint that differs", add "(compared
    as declared, `00000000` included)";
  - after "only when every seat of the group declares one and all of
    them differ", add "(`00000000` counts as declared here: the
    test compares payloads)".
- Status "Owner rulings" (2): change "it identifies no seat and is
  never compared" to "it identifies no seat and is not compared in
  `mr`'s cross-card and history tests".
- E47 amendment Build impact (3): "matches the build's readers named in
  §2 (`real()` in `sibling.rs` and `history.rs`, `hot_seat_check`); §4's
  rule, `upgrade`'s binding check and seating rule, and its given-back
  test compare the declared bytes, as §2 now says; §9 Q38's warning is
  unchanged."

If the owner's words are to be read literally, flag that to the owner
instead.

### I-2. §5c "The keys the guardrail reads" drops the `--hot-on` route on candidate keys. It refuses, "no override", a run the build accepts.

**Where.**
- §5c L6578–6586 (forward branch); L6587–6588 (confirmation).
- Status E47 amendment (d) L2860–2863.

**Problem.** Errata E47 (r6 fold) says: "deriving one, it fills the seat
a fingerprint says it fills, **or, with `--hot-on` naming the card, the
card's hot seat**; otherwise it fills one of the seats no fingerprint
rules out, **of its letter where the card's letters leave one**". Build
FOLLOWUPS `mr-spec-errata-e47` says the same: "refused … or as
undecidable when the card's hot seat is among them, **unless `--hot-on`
names the card**".

`history::filled_forward` implements this:

```rust
.or(card_hot.filter(|h| named && group.contains(h) && holds[*h] != Some(false)))
```

The hot seat stays among the refused seats only if the child's letter
is the hot seat's, and the seats of the child's letter are preferred.

The spec's forward branch has neither step. It says the child "is
refused on the seats no fingerprint rules out" or, with the hot seat
among them, "as undecidable …, no override". It therefore refuses the
legitimate shared-device case: a card named by `--hot-on` whose hot
seat's path was filled unbound. Its own reverse branch keeps the
`--hot-on` exception, so the two orders now disagree. The confirmation
clause ("such keys confirm no hot parent") also leaves out the other
half: a hot seat filled so is **disproved** when the child is none of
those keys. The status (d) and the E47 amendment Build impact (1)
("match the build") inherit the gap.

**Proposed fix.** In L6578–6586, replace "forward, the hot child
deriving one is refused on the seats no fingerprint rules out (…), or,
when the card's hot seat is among them, as undecidable (…), no
override" with:

> forward, the hot child deriving none of them fills none of those
> seats; deriving one, it fills the seat a fingerprint says it fills,
> or, with `--hot-on` naming the card, the card's hot seat unless a
> fingerprint rules that out; otherwise it is refused on the seats no
> fingerprint rules out, those of its letter where the card's letters
> leave one ("hot child <len>/<i> of seed <L> fills one of set <id>'s
> seats @i or @j, none of them its hot seat: …"), or, when the card's
> hot seat is among them, as undecidable ("… its hot seat @j among
> them, and its `--sibling-keys` do not tell which: bind each with
> `@i=`"), with no override flag

In L6587–6588, replace "such keys confirm no hot parent" with:

> a hot seat filled so is disproved as the child's when the child is
> none of those keys, and otherwise left unconfirmed ("bind each with
> `@i=` to confirm")

In status (d), after "(refused on them, or as undecidable when the hot
seat is among them", insert "unless `--hot-on` names the card".

### I-3. "The md1 given back": the new refusal's precedence over the set-aside bullets, and over "a known key that differs", is unstated. The two readings give different outcomes.

**Where.** §7 `upgrade` L9622–9657 (the two set-aside bullets),
L9658–9662 ("Any other given md1 is not set aside: a known key … that
differs … even when its payload is the md1's"), and L9678–9696 ("An md1
nothing tells from another wallet's is refused").

**Problem.** A card with the md1's payload whose unbound
`--sibling-keys` fill two seats its payload does not tell apart, its
keys agreeing with the md1's, satisfies "it has the md1's payload" (or
"it is the md1") and is set aside by the bullets. The later paragraph
refuses it. The errata says "It is **neither set aside nor read as
another wallet**", and `upgraded_md1` returns `Undecided` over `Is` or
`SamePayload`. The spec omits that sentence.

Conversely, the refusal's trigger ("a given md1 with the md1's own
payload whose `--sibling-keys` fill, unbound, two or more seats …")
also covers a same-payload card whose unbound keys **differ** from the
md1's. Under L9658–9662 that card is another wallet, a sibling for the
collision test. In the build `keys_agree` fails, `upgraded_md1` returns
`None`, and the card is kept and tested: with every key differing it
passes and stays in the bundle list. The spec gives two answers for
that card, a refusal or the collision test.

**Proposed fix.**
- In the lead-in at L9623–9626, after "or cannot tell it from it",
  insert ", unless its unbound `--sibling-keys` fill seats its payload
  does not tell apart (refused, below)".
- Open the refusal paragraph (L9678–9680) with:

  > **An md1 nothing tells from another wallet's** is refused (exit 1,
  > no override; §7's "refuses otherwise"): a given md1 that the bullets
  > above would set aside (its payload the md1's and no known key
  > differing from its seat's) but whose `--sibling-keys` fill, unbound,
  > two or more seats at one origin path that its payload does not tell
  > apart is neither set aside nor read as another wallet: it is byte
  > for byte …

  Keep the remainder as is. A same-payload card with a differing key
  stays under the first "not set aside" bullet.

### I-4. Open note 1: the cross-card-impossible print fires only where there is nothing to check, and stays silent where a check was impossible. The open question is recorded nowhere in the spec.

**Where.**
- §5c L7414–7424 ("on a run given no seeds").
- §5c L6601–6602 (new: "Where nothing decides, nothing prints (an md1
  has no letters)").
- Status E47 amendment (f) L2867–2868; FOLD-e48 "Not folded".

**Problem.** E47 at `e808d37` itself says the print "can appear only in
a run without `--seeds`, which has no hot child (`--hot` requires
`--hot-child`, whose parent is a given seed), so for an md1 it has
nothing it could have checked; whether the print is meant for such runs
at all is for the spec thread." The spec matches the build here
(`crosscard_impossible` returns `None` whenever seeds are given), so
there is no fidelity error.

The design is inverted, though:

1. The case the print exists for has no print, and the amendment's new
   sentence now states that silence explicitly. That case is a run with
   a hot child and a given md1 whose seats no fingerprint, identified
   key or candidate key decides, i.e. the B1 F3 risk of a hot child on
   a cold seat of an unkeyed md1 sibling.
2. The text's "no `--seeds` tie its seats" is wrong for an md1. The
   `--seeds` route works through seat letters, and an md1 has none, so
   seeds can never decide an md1 seat.

The fold leaves the question to the spec thread but writes it into
neither the status nor §9. A reader of the spec sees a settled
*default*.

**Recommendation.** The print should apply to runs **with** a hot child,
not without one. Suggested default for the spec thread (a build change,
so it needs a Build impact entry):

> on a run with `--hot-child`, one line naming every given md1 with a
> seat that no fingerprint, identified key or candidate key decides:
> "the cross-card hot/cold check was not possible for md1 <prefix>'s
> seats @i, …: no fingerprints and no `--sibling-keys` tie them to the
> hot child (§5c)"

Drop the "on a run given no seeds" condition and the "no seat letters
… no `--seeds`" words.

**Proposed fix for this fold** (no behaviour change):
- Record the question as open. At the end of status E47 amendment (f),
  add:

  > the print can appear only on a run without `--seeds`, which has no
  > hot child, so it never reports a check it could not make; whether
  > it should instead print on runs with a hot child, for an md1 whose
  > seats nothing decides, is *open* (E47; new §9 Q39)
- Add a §9 Q39 stating the same question, with the default above as
  the suggestion.

## Minor

### m-1. Status (g)'s parenthetical reads as the definition of "do not tell apart" and inverts it.

**Where.** Status E48 (g) L2709–2712: "an md1 with the md1's payload
whose unbound `--sibling-keys` fill seats its declared fingerprints do
not tell apart (every seat of the group declaring one, all different) is
refused".

**Problem.** The parenthetical describes when the fingerprints **do**
tell the seats apart.

**Fix.** "… fill seats its declared fingerprints do not tell apart
(they tell them apart only when every seat of the group declares one
and all differ) is refused …"

### m-2. The §7 placement rule drops the errata's exemption for a key that carries no fingerprint.

**Where.** §7 L8998–9000: "a key whose master fingerprint is not the
one the card declares for its seat, or none it declares for an open
seat at its path".

**Problem.** Read literally, a bound `@i=` key that carries no
fingerprint (or `00000000`), on a seat declaring F, has a fingerprint
that "is not the one the card declares" and is refused. Errata E47 adds
"(a key that carries no fingerprint, or `00000000`, is never refused
for it, since it decides nothing)". The build refuses only when both
are `real` (`sibling.rs:217`, `may`'s match).

**Fix.** After "at its path", insert "(a key that carries no
fingerprint, or `00000000`, is never refused for it: it decides
nothing, §2)".

### m-3. §5c's original route lists still name only the Fingerprints TLV and `--sibling-keys`. The letter-only print's condition is now incomplete.

**Where.** §5c L6553–6556 ("by master fingerprint (from that card's
Fingerprints TLV), or by its `--sibling-keys` xpub"), L6561–6562 and
L6566 ("neither a fingerprint nor a `--sibling-keys` xpub decides").

**Problem.** Under the new "The keys the guardrail reads" paragraph, a
given card's Pubkeys TLV key also decides a seat and silences the
letter-only print (errata E47 r7: "§5c's route lists name the
Fingerprints TLV and `--sibling-keys` only …; the Pubkeys TLV route is
the build's"). A reader of L6561 alone would print the letter-only line
for a TLV-keyed seat. The build does not.

**Fix.** In all three places, replace "`--sibling-keys` xpub" with
"identified key (its `--sibling-keys` xpub, else its Pubkeys TLV key,
below)".

## Nit

### n-1. Build impact (12) names only one of the four forward refusals it covers.

**Where.** Status E48 Build impact (12) L2818–2820.

**Problem.** `hotrun::guard_failure` remaps four forward refusals:
`HotChildOnSiblingSeat`, `HotChildOnSiblingSeats`, `HotChildOnMd1Seat`
and `HotChildOnMd1Seats`. The entry names only `HotChildOnSiblingSeats`.

**Fix.** "(`hotrun::guard_failure`: the four forward refusals,
`HotOnNewerChild` and `HotOnSharesIndex`)".

### n-2. §7's placement refusals drop the errata's guarantee that they never quote a key's text or a fingerprint.

**Where.** §7 L9004–9006 "These refusals name keys by position, seats
by number and the card by its flag and value number".

**Problem.** The errata adds "paths …, never a key's text nor a
fingerprint". A fingerprint is otherwise an allowlisted typed value, so
this is a narrower rule than the allowlist and worth stating.

**Fix.** Append "and paths, never a key's text nor a fingerprint".

## Open notes: recommendations

1. **The cross-card-impossible print without `--seeds`:** see I-4.
   Keep the text as built for now, record the question as open (status
   (f) and a §9 Q39), and suggest the default that it print on runs
   with a hot child for an md1 whose seats nothing decides.
2. **§4 step (1) with a declared `00000000`:** see I-1. Yes, add a
   sentence, but stating that step (1) keeps md's comparison. A slot
   declaring `00000000` is satisfied only by a plate carrying it. Scope
   ruling (2)'s text to `mr`'s cross-card and history tests, which is
   the reading the build implements and FOLLOWUPS records as agreed. If
   the owner meant the ruling to reach §4, raise that with the owner as
   a build and md-semantics change; it should not be folded as a
   *default*.
