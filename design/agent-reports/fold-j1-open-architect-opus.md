# Fold J1 spec: the J1-OPEN questions, architect answers (Opus)

Repo `mr-fold-j1`, branch `spec/fold-j1`, head `517d6093`. Read: the
author report `fold-j1-spec-author.md` §3; SPEC §5d (19753-20931) and §3
*Shapes* (10530-10600); the frozen `DESIGN_fold_J.md` (§1, §2, §5, §7.2
rows AT7, AT17, AT18, AT30, AT74, AT85, O25); review r4 M-9 and M-12;
review r8 I-2; §5c's `--hot-on` retired clause (SPEC:17282-17300).
Checked against the binary at `8f6c9148` (`mr create --help`). No
tracked file was edited.

## Summary

| Q | pick | agrees with author | wire bit (R-Q1) | spec text differs |
|---|---|---|---|---|
| Q1 | A | yes | no | no (one adjacent gap, below) |
| Q2 | A | yes | no | **yes**: the spec has no page text yet; text below |
| Q3 | B | yes | no | **yes**: AT85 needs a second form for a child above `<j>` |
| Q4 | A | yes | **yes**, decided as written (bundle flag refused on an addendum) | no |
| Q5 | A | yes | no | no (one adjacent gap for the addendum, below) |
| Q6 | A | yes | no | small: the remedy names `--shapes` too |
| Q7 | A | yes | no | **yes**: A leaves the fork's reading undecided; rule below |
| Q8 | A | yes | no | no (optional AT74 note) |

---

## Q1. What J1's `create` does where the approved text is J2's: **A**

**Why.** C is out: an unguarded `--root` or `--seat-map` on a later card
is exactly the J2 mechanism that J1 does not build. B drags J2 into J1:
AT17's page pointer ("see \"A new set when letters run out\"") would
point at a page that does not exist (an unrunnable pointer). AT18 whole
also needs r8 I-2 (3)'s `<file>` insertion. And AT18's 8-shapes form has
its own defect: its room-successor remedy cannot be followed there,
because one card holds at most 8 shapes (K−1 is 3 bits; chain check 1),
so "<file> holding every shape of this set's chain … and the shapes
this addendum was to add" is refused. That defect should be fixed once,
in J2, not shipped in J1.

A's truncated texts tell the user less, but never something wrong:
- each one is a refusal;
- each is a prefix of the final approved text, so J2 only appends;
- the dangerous improvisation (a new first card from these seeds at
  round 0) is still caught by the mandatory sibling question.

AT30 whole, and `--root` and `--seat-map` as parser conflicts, are
safe and need nothing from J2. No wire bit.

**Adjacent gap (undecided; a Sonnet choice as written).** AT30 covers
only one direction: a later card that drops a parent's fingerprints.
The spec does not say what a later card does when the card it follows
has **no** Fingerprints TLV and `--no-fingerprints` is not given:
- An addendum would then write entries its parent lacks. Chain check 6
  then refuses it with a "malformed: … entry is in shape <j> of card
  <d> but not in shape <k> …" text, which tells the user nothing about
  the flag.
- A carry-over successor would add a TLV to carried P_k's. That changes
  their display ids, contradicting "changes no other field".

Proposed text, to follow the AT30 sentence in *What J1's `create`
refuses until J2*:

> When the card a later card follows carries no Fingerprints TLV, an
> addendum and a carry-over successor write none, whether or not
> `--no-fingerprints` is given (chain-wide check 6 and the carried
> shapes need it); a room successor writes it unless given
> `--no-fingerprints`, as a first card does.

**For J2's FOLLOWUPS.** AT18's 8-shapes form needs its own remedy. The
room successor must drop a shape: "<file> holding at most 8 shapes".

## Q2. The journal template: **A**, with the page text written into the spec

**Why.** Design §5 says "the slice that first prints the instruction
ships the template", and its events table says "template J1". J1 prints
"write the date in your journal" (order steps) and "check the journal"
(AT13, AT54, both approved texts).
- C would mean editing approved texts AT13 and AT54, not just the order
  steps.
- B leaves a CLI-only user with an instruction and nothing to follow.

A is the consequence. **But the spec as written has no page.** The spot
reads only "(The journal these steps name: J1-OPEN Q2.)", and the `mr
procedure` list names two fold J pages. A Sonnet implementer would have
to write the template itself.

The page below is assembled only from design §5:
- the J1 rows of its events table, plus the template-J1 "first card
  made" row;
- the AT69 entry forms;
- the entry fields;
- the never-hold list;
- O16's place.

J3's pre-printed pages (page 1 AT68, setup AT70, retired material AT71)
and AT73 stay in J3. No wire bit.

**Replace** "(The journal these steps name: J1-OPEN Q2.)" with:

> (The journal these steps name: the page *The journal*, below.)

**In *`mr procedure`*, replace** "then \"For a co-signer\" and \"For an
heir\" (below)" with:

> then "For a co-signer", "For an heir" and "The journal" (below)

**Add after the *For an heir* bullet:**

> - **The journal** (design note §5; O16, O17), body:
>   "Keep a journal: a paper notebook in which you write, by hand, one
>   dated entry for each event below. Keep it with your kit notes and a
>   copy of the card, apart from the root plate."
>   "Write an entry when: a card is made (at the end of the sitting),
>   and when each kit is set up; a kit's `mr verify --digest` or `mr
>   verify` passes, on any card; an addendum is engraved; a card is
>   mailed to a holder (\"mailed DIGEST_8 to HOLDER, DATE\"), and when
>   that holder tells you `mr verify --digest` passed (\"confirmed
>   DIGEST_8 by HOLDER, DATE\"); every kit holds a new card (the day you
>   first give `--kits-updated`); a successor is made; every kit is
>   updated; each sweep is done; a card is retired; a retired card is
>   removed (only once `mr export` with every card of the set finds
>   nothing in its swept or dropped shapes); the first deposit to each
>   shape is made (the card and shape, the member, and, if you wish, the
>   amount; never an address or a transaction id)."
>   "Each entry: the date (UTC); the event; the cards, by set id and
>   card digest (the first 8 characters are enough); the kits or places,
>   by the names your kit notes use; what was done, by the `mr` verbs
>   run, never their secret inputs; the result: passed, or failed and
>   what happened next; the next step and when it is due; your
>   initials."
>   "Never write in it: seed words or any part of them; an ms1 plate's
>   or the root plate's string; any passphrase, or a hint to one; an
>   xprv or an mk1 plate's string; where the root plate is kept (you
>   may write \"root plate checked\", never where)."

Its name by the name rule is `the-journal`. Knock-ons:
- Build impact (14): "the two pages" → "the three pages".
- Build impact (17): the manual gains the page.
- TRACE gains one row, e.g. `fj1_proc_the_journal_page_word_for_word`.
- The `--help` test extension covers three pages.

## Q3. AT85's trigger: **B**, with a second AT85 form

**Why.** B is §5c's own clause (SPEC:17285-17297): no retired child at
`<j>` or above, of either length, from `--retire-child` or from any
`--compromised` card, another set's included. The spec already says the
room successor runs §5c's `--hot-on` checks, minus two named clauses.
So:
- A would be a third, narrower variant of that clause, and a Sonnet
  implementer would have to build it as a separate code path;
- B is one code path and strictly safer (the thief-key cell);
- B's extra refusals cost little, because a room successor sweeps every
  member anyway, and `--replace @<h>` only means one new hot child.

**But AT85 followed literally under B prints a false statement.** When
the retired child is above `<j>` (say `--retire-child B/24/5` with
`<j>` = 3), the text reads "seat @<h>'s hot child B/24/3 is retired by
`--retire-child B/24/5`". Child 3 is not retired. So B needs AT85's
§5c-style second form. No wire bit.

**Replace** the sentence "a child an input of this run retires is
refused with AT85. <!-- J1-OPEN: Q3 --> (Recommended, … review r4
M-9.)" with:

> a retired child of `<P>` (§5c: one `--retire-child` names, or the
> child of a card given with `--compromised`, another set's included) at
> index `<j>` or above, of either length, is refused with AT85 (§5c's
> `--hot-on` retired clause; review r4 M-9).

**Replace the AT85 bullet** with:

> - **AT85** (a room successor, `@<h>` not in `--replace`, a retired
>   child of `<P>` at index `<j>` or above, of either length). When the
>   retired child is the predecessor's own `<P>/<len>/<j>`: "seat @<h>'s
>   hot child <P>/<len>/<j> is retired by <input>: a room successor
>   keeps the same child, and a retired child goes on no card: add
>   `--replace @<h>` for a new child". Otherwise: "seat @<h>'s hot child
>   <P>/<len>/<j> is at or below child <P>/<len'>/<i>, retired by
>   <input>: if this hot device was ever lost or stolen, this is the
>   thief's key, and a room successor keeps the same child: add
>   `--replace @<h>` for a new child". <input> is "`--retire-child
>   <P>/<len'>/<i>`" or "set <id>, given with `--compromised`". Of
>   several retired children, AT85 names the one at the lowest index,
>   the first given when two share it (each `--retire-child` in order,
>   then each `--compromised` card in order).

TRACE needs one more row for the second form, e.g.
`fj1_hot_at85_child_below_a_retired_child`.

## Q4. An addendum's bundle list and hot flags: **A**

**Why.**
- Chain-wide rule 8 puts the hot seat in one shape of the base card. So
  no addendum shape can use `@<h>`, and an addendum never needs a hot
  entry.
- Its shapes derive without a bundle list.
- `export` takes the chain's bundle entries from the live base card,
  which is always given.
- B adds bytes and one more equality check, for a self-containedness the
  addendum does not use.
- C needs history roles for an addendum's cheap-wallet child (r4 M-12's
  example), plus merge rules when a successor absorbs addenda. That is
  new design, and a wire bit R-Q1 would freeze.

**Wire (R-Q1): this is the one J1-OPEN with a wire bit.** A decides it:
canonical rule 1 refuses the bundle flag on an addendum. That decision
is permanent: J2 and J3 cannot relax a decode refusal. Combined with
Q5 A, a chain's bundle list can change only by a new seed set until
J2 rules otherwise for room successors. That J2 ruling would be a
`create` policy, not a wire bit, so it stays open.

Checked against `mr create --help`:
- the conflict list covers every hot and bundle flag;
- `--heir-holds-hot-path` is not listed, but today's rule already
  covers it on an addendum: a "not needed here" warning;
- `--hot-cold-seed` is a template test, not a hot-entry flag, and is
  rightly not refused.

No text change.

## Q5. A room successor's horizon and bundle list: **A**

**Why.** This is a consequence, not a choice. The owner approved the
composition rule's "…" as exact ("Exactly: …"), and it prints neither
`--horizon` nor `--bundle-*`. Under B, every J2 and J3 room-successor
command (AT18, AT21, AT47), followed literally, would make a card that
drops the heir's bundle entries and horizon (funds left behind).

`--horizon` replacing the inherited value is within "a room successor
may change … the horizon". Refusing `--bundle-*` in J1 costs nothing
that J2 cannot relax, since it is not a wire bit. No text change.

**Adjacent gap, the addendum's own card-wide flags.** §5d says "a
horizon on the addendum equals the parent's", and chain check 7 refuses
any other. But it does not say where `create --addendum-to` gets the
horizon, or what `--room` does with `--addendum-to` (S_total is the
parent's). A Sonnet implementer must choose, and the natural reading
(read `--horizon` as a first card does) refuses a user who omitted it,
with check 7's "repeats the horizon differently: none where …".

Proposed bullet, after *An addendum's bundle list and hot flags* (it
also joins step 1's list):

> - **An addendum's horizon and S_total.** `create --addendum-to` writes
>   the parent's horizon (none when the parent has none) and the
>   parent's S_total; `--horizon` and `--room` are argument parser
>   conflicts with `--addendum-to` (usage, exit 2, clap's own conflict
>   text).

## Q6. A carry-over successor with no `--replace`: **A**

**Why.** A carry-over with nothing replaced has one real use:
consolidating a base card and its addenda into one card with no sweep.
Nobody has asked for it, and J2 or later can add it with no wire
change.

A's real value is the thief-key cell. The spec itself says "the
`--replace` set is what keeps a thief's key off the successor, and
`create` cannot check it". So the one mistake `create` *can* catch is a
forgotten `--replace`. Under B, that mistake mints a card that carries
every seat, including a stolen one, and mails it to every kit.

**Text tweak.** Followed literally, the remedy "or `--room` for a room
successor" meets a second refusal at once (a room successor without
`--shapes`). Replace the quoted text with:

> "`--supersedes` without `--room` replaces seats: give `--replace @<i>`
> for each seat to replace, or `--room` and `--shapes <file>` for a room
> successor (a full move)"

No wire bit.

## Q7. AT7 in the recovery verbs: **A**, plus the forked chain's reading rule

**Why.** The design row's "every verb … refusal" carries the label
**(C)**, a consequence, not an owner ruling. Later owner rulings point
the other way:
- no export gate;
- "`export` is the heir's tool, which never blocks recovery";
- AT74's approved warn/refuse split.

With two successors, either may hold funds. Refusing `export` would
leave them unfound (funds left behind). Refusing `member --for-spend`
would block signing. Refusing `decode` or `current` blocks only
information.

**A as written leaves undecided what a verb that goes on reads.** *Live
and retired* yields two live base cards, but several texts assume one:
- AT1/AT2's <r> and <set id>;
- "the chain-wide checks … run over the live chain given";
- `export`'s "retired card: <d> …, replaced by <d'>, <d'> the live base
  card of its chain".

That is a Sonnet choice. **Replace** the parenthetical "(Recommended,
pending the owner: J1-OPEN Q7, option A.) `export`, … check's rule
below)." with:

> (Recommended, pending the owner: J1-OPEN Q7, option A.) `export`,
> `member --for-spend`, `decode` and `current` print it prefixed
> "warning: " on stderr and go on, reading every card given, since
> recovery never blocks on the chain (§7 `export`; the contiguity
> check's rule below). Going on, each successor AT7 names is a live base
> card with its own live chain (*Live and retired*, as written): the
> contiguity check and the chain-wide checks run over each live chain
> given, in the order its base card was given; the room signal's <r>
> and <set id> are those of the positional card's live chain, or, when
> the positional card is retired, of <d1>'s; and `export`'s retired
> line reads "replaced by <list>", <list> every live base card that
> descends from the retired card by successor links, in the order given.

On a single chain this changes nothing ("each live chain" is the one).
No wire bit. TRACE: the existing AT7 warn rows should pin the export
retired line's two-card form.

## Q8. A room successor of two overlapping addenda that each add a seat: **A**

**Why.** B, a renumbering exemption, is new design against the frozen
"no seat is renumbered" (C, §3.2). It is also incomplete. Two addenda
made blind to each other may give their new seats the same letter for
different seeds (each checked freshness only against the cards it was
given). No renumbering resolves that, because a card refuses two seeds
of one letter.

The case needs a false `--no-other-addenda` or a missing `--card`. The
author's ending is safe when followed literally:
- the same run's AT74 warning already said "keep both cards, since
  either may hold funds";
- "giving every card of this set as `--sibling`" makes the sibling
  collision test refuse any round-0 reuse of these seeds.

No text change. No wire bit.

**Optional, owner's call: AT74 is an approved text.** In exactly this
case, AT74's x < y clause "; a room successor (`--supersedes … --room`)
given every card moves both" is printed by `verify`, `member`, `export`
and carry-over runs, and it names a run that will be refused. That is a
detour, not harm, since Q8's text then gives the way. To remove it,
AT74's x < y form, when both overlapping addenda add a seat, could end
"; a room successor cannot absorb both, since each adds seat @<i>: start
a new seed set, giving every card of this set as `--sibling`" in place
of its last clause.
