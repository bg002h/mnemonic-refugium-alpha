## `mr lost-or-stolen`

Say what to do when a plate, signer, card or root plate is lost, stolen or destroyed, from the
cards alone (fold J, slice J3). A stateless triage verb: it reads the cards it is given and
prints what to do. It writes nothing, keeps no state and refuses nothing because of the urge
below, and it works from any kit. **Assumption: a thief can spend even when a passphrase
protects the item.** For every lost item it **urges** you to treat it as stolen; you may
decline: it is advice, not a refusal, and your choice and its date go in the journal. An
item lost, stolen, compromised (a signer or plate that may have been tampered with) or of
unknown fate is named plain, and urged as stolen; only an item you know was destroyed takes
`--destroyed`. An item not named is presumed available. The pages it points to are under
`mr procedure` below; "Loss and theft (fold J, slice J3)" below says where to start.

**The cards.** Every positional value whose first three characters are `mr1` (either case)
is one string of the card; every other positional value is an ITEM, in any order. The
positional card's strings are taken in the order given, as `member` takes a chunked card's.
`--card` gives each other card of the chain, one card per value (a chunked card's strings in
that one value, separated by spaces). Give every card in your kit: the live card as the
card, each other with `--card`. It analyses every card given, live and retired, in the order
given (the positional card first): a retired card may still hold funds. It reads the chain
as a recovery verb does: the not-linked refusal refuses (exit 1); two successors of one card
(AT7), the contiguity check and the chain-wide checks print their texts prefixed
"warning: " on stderr and the run goes on.

**ITEMs** (`<i>` a card seat number of the positional card, in decimal; `<L>` one letter A …
P in either case, printed as a capital; the words and prefixes in lower case):

| ITEM | names | named plain (lost, stolen, compromised, unknown) | with `--destroyed` |
|---|---|---|---|
| `@<i>` | some carrier of seat @\<i\>'s seed | that seed is compromised | refused: name the carrier |
| `ms1@<i>` | seat @\<i\>'s ms1 plate | that seed is compromised | that plate is gone |
| `signer@<i>` | a signer holding seat @\<i\>'s seed (name one per seed it held) | that seed is compromised | that signer is gone |
| `hot` | the hot device, any device or cloud backup synced with it, or the hot child's own ms1 plate | the hot seat is compromised; its parent is not | that carrier is gone; the hot child is re-derived from its parent |
| `root` | the root plate | every seed it made is compromised | every seed it made loses that plate |
| `mk1@<i>` | an mk1 plate of seat @\<i\> | privacy only | a copy is gone |
| `card` | a card copy | privacy only | a copy is gone |
| `journal` | the journal | privacy only (it holds no secret) | it is gone |
| `@<L>`, `ms1@<L>`, `signer@<L>` | the `@<i>` forms by letter, only for the hot seat's parent when it fills no seat (the hot entry's parent letter) | as the seat forms | as the seat forms (`--destroyed @<L>` refused, AT35) |

A seat survives while any carrier of its seed survives, so `--destroyed` names the carrier. `hot` names the phone, never a seat: the hot seat is read from the card's hot entry, and a stolen phone is `hot`, never `signer@<p>` of the hot parent's seat (which compromises every shape the parent sits in). The hot child's own ms1 plate (a kit whose role lists `hot` holds one) carries exactly the child's words, so it is `hot` too. One item may be named once plain and never also with `--destroyed`; an item given twice in one form counts once.
A seat ITEM names card seat @\<i\> of the positional card, and its seed is the seed that
fills that seat there (its letter, and its master fingerprint where the card carries one); on
each card given, that seed fills every card seat with the same letter (and, where both cards
give fingerprints, the same fingerprint), and the hot seat of each card whose hot entry names
that letter as its parent. To name a seed only a retired card carries (a replaced seat's),
give that card positionally. When the positional card is an addendum, which carries no
bundle list, its hot seat and hot entry are its live base card's, when that card is given.

**`--held`**: the seats whose seed you hold now, as a plate or on a signer of yours:
`--held @0,@2` (card seats of the positional card) or `--held none`. It takes one or more
values, up to the next flag, and may be given more than once: `--held @0 @2` and `--held @0 --held @2`
read as `--held @0,@2`, and `none` goes alone. A card string or an ITEM after it is read as
its value and refused, so give them before it. It names no secret: no seed or key is given
to this verb. The hot seat `@<h>` may be named: it means you hold the hot child's seed (the
hot device, the child's own ms1 plate, or its parent seed); its parent's seat in `--held`
counts as holding `@<h>` too, while `@<h>` speaks for the hot seat only. On each card given,
a held seat stands for its seed, so a held seat number whose letter differs on another card
does not hold that card's seat.

**`--root-letters`**: the letters the set's roots made, as every line "root … made letters …" in the kit notes of this set's cards (the first card's, and each successor's made with `--root -`) gives them, or the journal's setup page.
Its grammar is `create`'s (letters B … P, comma-separated, either case; any other value is
the argument parser's refusal, usage, exit 2). A cold seat is root-made when its letter on
its card is in `--root-letters`; the hot seat is root-made when its parent's letter is,
never by its own child letter. It is required when `root` is named, plain or with
`--destroyed` (AT34); given without `root`, it still marks seats root-made.

**The tip** (`--height`, `--time`, both required) is taken as by `member --for-spend`: no tip
check runs, and only the tip line prints, first on stdout. The verb takes no `--accept-tip`.

**Streams and exit codes.** The triage prints on stdout; warnings on stderr, each prefixed
"warning: "; refusals on stderr after "mr: ". Exit 0 whenever the triage prints, whatever its
verdict (an EMERGENCY included: the verb refuses nothing because of the urge); 2 for a usage
refusal (the argument parser's, and those marked usage below); 1 for any other refusal.

### What `mr lost-or-stolen` checks, in order

Each step refuses before the next runs. The texts below are printed word for word, `<x>`
filled by `mr`, CAPITALS by you.

**Step 1, the argument parser** (usage, exit 2, clap's own text): unknown flags, a missing
`--height` or `--time`, a `--held` or `--destroyed` with no value, an invalid
`--root-letters` value.

**Step 2, the positional values and `--held`'s** (usage, exit 2), in this order. A `--held`
value that is neither `none` nor a list of `@<i>` (\<value\> the first such value in the
order given; one whose first three characters are `mr1`, either case, is printed as "mr1…"):

```text
`--held <value>`: give the seats whose seeds you hold, as `--held @0,@2`, or `--held none`; `--held` reads every value up to the next flag, so give the card's strings and the items before it
```

`none` with another `--held` value, a second `none` included:

```text
`--held none` names no seat: give it alone, or only the seats you hold
```

No value beginning `mr1`:

```text
give the card's strings: `mr lost-or-stolen MR1_CARD … ITEM …`, with every other card of this set as `--card`
```

An ITEM that is none of the forms above, plain or as a `--destroyed` value:

```text
`<value>` is not an item: name `root`, `@<i>`, `ms1@<i>`, `signer@<i>`, `hot`, `mk1@<i>`, `card` or `journal` (<i> a seat number, as `@2`), or the hot seat's parent by its letter as `@<L>`, `ms1@<L>` or `signer@<L>`
```

`--destroyed @<i>` or `--destroyed @<L>` (AT35):

```text
`--destroyed @<i>`: name what was destroyed: `ms1@<i>` (its seed plate) or `signer@<i>` (a signer holding it); seat @<i> lives on while any plate or signer of it survives
```

```text
`--destroyed @<L>`: name what was destroyed: `ms1@<L>` (its seed plate) or `signer@<L>` (a signer holding it); seed <L> lives on while any plate or signer of it survives
```

One item both plain and with `--destroyed`, then no ITEM at all:

```text
`<item>` is named both plain and with `--destroyed`: name it once, plain unless you know it was destroyed
```

```text
name what is lost, stolen, compromised or destroyed: one or more of `root`, `@<i>`, `ms1@<i>`, `signer@<i>`, `hot`, `mk1@<i>`, `card`, `journal`, plain, or with `--destroyed` only if you know it was destroyed
```

**Step 3**: every card is read, the positional card, then each `--card`; each is refused as
today when it does not decode, naming its value position (exit 1).

**Step 4, `--held` absent** (usage, exit 2; AT33; \<seats\> each card seat of the positional
card, ascending, as "@\<i\> letter \<L\>", the hot seat as "@\<h\> hot (its device, its own
ms1 plate, or its parent seed)", joined as a list):

```text
say which seats' seeds you hold now, as a plate or on a signer of yours: `--held @<i>,@<j>` (this card's seats: <seats>), or `--held none`
```

**Step 5, `root` named** (plain or with `--destroyed`) **without `--root-letters`** (usage,
exit 2; AT34):

```text
`root` needs `--root-letters`: copy the letters from every line "root … made letters …" in the kit notes of this set's cards (the first card's, and each successor's made with `--root -`), or from the journal's setup page, as `--root-letters B,C,D`; without them `mr` cannot tell which seats the root made
```

**Step 6, the chain** (exit 1 on the not-linked refusal; warnings otherwise, as "The cards"
above). When the positional card is retired, after the chain's warnings and before step 7,
for each seat ITEM and each `--held` seat @\<i\> whose letter on the live chain differs from
the positional card's, one warning (\<d\> the positional card's digest, \<item\> the item or
`--held @<i>`, \<L\> and \<L′\> the seat's letter on the positional card and on the live chain,
\<d′\> the live base card's digest; no line for a seat the live chain does not have), and for
`hot` when the live chain's hot child differs from the positional card's, the second; the
run goes on:

```text
warning: card <d> is retired: `<item>` names its seat @<i>'s seed, <L>; the live chain's seat @<i> is now <L′>: if what you name is <L′>'s, run this again with the live card <d′> as the card and this one with `--card`
```

```text
warning: card <d> is retired: `hot` names its hot child <P>/<len>/<j> (letter <X>); the live chain's hot child is now <P′>/<len′>/<j′> (letter <X′>): if the device held <X′>, run this again with the live card <d′> as the card and this one with `--card`
```

**Step 7, the items against the positional card** (exit 1, each on stderr after "mr: "), in
the order the items were given, plain items first, then `--destroyed` items, then `--held`,
then `--root-letters`. First, when the positional card is an addendum and its live base card
is not among the cards given, any item but `mk1@<i>`, `card`, `journal` and a seat ITEM
naming one of the addendum's new seats (\<item\> the first such item):

```text
`<item>`: card <d> is an addendum of set <parent set id>, and its base card is not given: the base card holds this chain's hot seat, if it has one, and every shape of the seats it shares with this card, so `mr` cannot judge `<item>` from this card alone: give the base card and every other card of this set with `--card`, and run again
```

A seat ITEM or a `--held` seat naming no card seat of it (\<list\> its card seats,
ascending):

```text
`<item>`: card <d> has no seat @<i>; its seats are <list>
```

`hot` (plain or with `--destroyed`) on a card with no hot seat (AT79):

```text
`hot`: this card has no hot seat; name the signer by the seat whose seed it held, as `signer@<i>`
```

A seat ITEM (`@<i>`, `ms1@<i>`, `signer@<i>`, plain or with `--destroyed`) naming the hot seat
`@<h>`:

```text
`<item>`: seat @<h> is the hot seat: name the hot device, any device or backup synced with it, or the hot child's own ms1 plate as `hot`, and its parent seed by its parent's carriers
```

A letter ITEM naming any letter but the hot entry's parent's when that parent fills no seat
(AT86): a letter no seat of the positional card has and that is not the hot parent's; a
letter a cold seat has (the parent's letter when the parent fills seat `@<p>` takes this
form, with `@<p>`); the hot child's letter:

```text
`<item>`: letter <L> fills no seat of this card and is not the hot seat's parent; name a seat as `@<i>`, `ms1@<i>` or `signer@<i>`, or the hot device as `hot`
```

```text
`<item>`: letter <L> is seat @<i>'s: name it as `@<i>`, `ms1@<i>` or `signer@<i>`
```

```text
`<item>`: letter <L> is the hot seat @<h>'s child: name the hot device, or any device or backup synced with it, as `hot`
```

A `--root-letters` letter that no card seat of any card given has (AT87; \<L\> the lowest
such letter, \<list\> every letter a card seat of the cards given has, ascending):

```text
`--root-letters`: letter <L> fills no seat of the cards given (their letters: <list>); copy the letters again from every line "root … made letters …" in the kit notes of this set's cards (the first card's, and each successor's made with `--root -`), or from the journal's setup page; if <L> is in them, give every card of this set with `--card`, retired cards included
```

### The triage

On stdout, each line when its condition holds, in this order; exit 0. A shape is written \<shape\>: "shape \<k\>" on a run given one card, "shape \<k\> of card \<d\>" on a run given several (\<d\> the card's digest).
\<what\> is the plain items' words joined by " or " in AT38 and AT39, and as a list
elsewhere: `root` "the root plate", `@<i>` "seed \<L\>", `ms1@<i>` "the ms1 plate of \<L\>", `signer@<i>` "the signer holding \<L\>", `hot` "the hot device", `mk1@<i>` "an mk1 plate of seat @\<i\>", `card` "a card copy", `journal` "the journal", the letter forms as the seat forms with the parent's letter, \<L\> the seed's letter;
the `--destroyed` items take the same words. \<ids\> are display ids, as `decode` prints each
shape's, joined as a list. \<letters\> are the letters of the smallest minimal signing set
within the seats that line counts (ties: the lowest seat numbers), joined as a list, and
\<path\> a path's keys in the shape summary's words ("B", "2 of {B, C, F}"). Every seat,
letter and path printed is a card seat's.

**The tip line**, first:

```text
tip = <height>, ≈ <date>; this must be the current tip
```

**AT36**, when the chain's room over the cards given is above 0, then **AT37** (`--held none`:
its second form):

```text
this verdict covers only the cards given; this set may have addenda: give every card with `--card`
```

```text
you hold seats <list>
```

```text
you hold no seat of this card
```

**The verdict** (when a plain item is given). **AT38**, when the thief's keys have an opening
of wait 0 on some compromised shape (a relative lock counts as waited out by the oldest
deposit): the first line for the first such shape in the sweep order (one letter: "\<L\> alone
meets its threshold"; \<spend\> is \<shape\>, or "every deposit to \<shape\> older than \<n\>
blocks" (a time lock: "older than \<d\> days") when the opening is now to old deposits); the
second for each further such shape; the third for each other compromised shape the thief's
keys have an opening on, \<opening\> "at height \<h\>" or "at height \<h\>, and \<n\> blocks after
each deposit" (or their time-axis forms, "at time \<t\> (≈ \<date\>)", "\<d\> days after each
deposit"):

```text
EMERGENCY. Whoever holds <what> can spend <spend> now without anyone else: <letters> together meet its threshold. Sweep <shape> first.
```

```text
Whoever holds <what> can also spend <spend> now: <letters> together meet its threshold.
```

```text
<Shape> opens to them <opening>.
```

Otherwise **AT39**, for the sweep order's first shape (\<until\> its opening without "at "), or
when the thief's keys have no opening on any shape:

```text
Not an emergency today. Whoever holds <what> cannot spend any shape alone until <until> (<shape>).
```

```text
Not an emergency today. Whoever holds <what> cannot spend any shape alone.
```

**AT43**, when a `--destroyed` item leaves a seat gone (no plate and no signer of its seed
left, and none of its seats in `--held`): for each shape of each card given that uses a gone
seat, in the cards' order then shape order, by the opening on it of the surviving seats, one
of (time axis: "frozen until time \<t\> (≈ \<date\>)", "\<d\> days after each deposit"):

```text
<shape>: still spendable now by <letters> (its <path> path)
```

```text
<shape>: frozen until height <h>, then spendable by <letters> (its <path> path)
```

```text
<shape>: spendable by <letters> <n> blocks after each deposit (its <path> path)
```

```text
<shape>: frozen until height <h>, then spendable by <letters> <n> blocks after each deposit (its <path> path)
```

```text
<shape>: never spendable again: its funds are lost
```

Then, for each shape of the first form, then once, when \<list\> (the gone seats of the live
chain, ascending, with `@<h>` when its parent seed has no carrier left) is not empty:

```text
sweep <shape> now by its <path> path
```

```text
then make a successor replacing seats <list>
```

Then, for each gone card seat of the positional card, ascending, the counted-as-gone line,
\<why\> the first text below for a root-made seed whose own ms1 plate no `ms1@` item named,
else the second; when the run was given no `--root-letters`, \<why\> is followed by the
third; \<rerun\> the fourth when the run's `--held` is `none`, else the fifth:

```text
seat @<i> (letter <L>): counted as gone: <why>; whoever still holds <L>, on a signer or its own ms1 plate, runs this again <rerun>, and <L> is not gone
```

```text
its root plate and a signer holding it are destroyed, and `mr` cannot see whether a kit holds its own ms1 plate (the creator's kit holds none; a kit other than the creator's whose role lists <L> does)
```

```text
its ms1 plate and a signer holding it are destroyed
```

```text
; if a root made <L>, its root plate still carries it: run this again adding `--root-letters` with the letters from every line "root … made letters …" in the kit notes of this set's cards
```

```text
with `--held @<i>` in place of `--held none`
```

```text
adding `--held @<i>`
```

A gone hot seat, after the gone card seats' lines (\<rerun\> as above, with `@<h>`); then, when
a `--destroyed` item is given and no seat is gone, the third; then **AT44**, under any
`--destroyed` item:

```text
seat @<h> (hot): counted as gone: its parent <P>'s plates and a signer holding it, and the hot device, are destroyed; whoever still holds the hot child's own ms1 plate runs this again <rerun>, and the hot seat is not gone
```

```text
no seat is left without a plate or signer: every shape spends as before
```

```text
`--destroyed`: if anyone could have reached <what> before it was destroyed, run again without `--destroyed`
```

Then, for each `--destroyed` item of these kinds, in the order given: `hot` (the first text
when its parent seed has a carrier left and is not compromised; the second when the
successor replaces the hot seat), `mk1@<i>`, `card`, `journal`:

```text
the hot device is gone: set up the hot wallet again on a new device from <P>'s same child
```

```text
the hot device is gone: the successor's new hot child replaces it (below)
```

```text
`mk1@<i>`: make a copy from another kit
```

```text
`card`: make a copy from another kit
```

```text
`journal`: rewrite it from your kit notes and cards
```

**AT40**, first among the actions, when the live chain's hot seat is compromised because its
parent seed is, or `hot` is named plain (\<P\> the hot entry's parent letter); then **the sweep
order**, when a compromised shape exists (least wait first, the shapes the thief's keys have
no opening on last):

```text
your hot wallet's seed is a child of <P>: sweep it first; it needs no other key
```

```text
sweep order: <list>
```

**AT41** then **AT42**, for plain items, the recommended branch first. AT41 (\<ids\> every
compromised shape's display id, \<list\> the compromised seats of the live chain, ascending),
or its second form when \<list\> is empty:

```text
Treat as stolen (recommended): take no address from shapes <ids>, label every copy of every card of this set (below), sweep in the order above, then make a successor replacing seats <list>
```

```text
Treat as stolen (recommended): take no address from shapes <ids> and sweep in the order above; no seat of the live chain uses <what>, so no successor is needed
```

AT42, one line per plain item, in the order given: the first text, followed by the item's
form: `ms1@<i>` or `@<i>`; `signer@<i>`; `hot` (the first form when \<P\>'s seed has a carrier
left and is not compromised, else the second); `root`; `mk1@<i>`, `card` or `journal`:

```text
If you are certain no one has <what>: 
```

```text
engrave a new ms1 plate of <L> from a signer that shows its words, or make a successor when convenient
```

```text
restore a new signer from <L>'s ms1 plate, or, if a root made <L> (your kit notes' line "root <n> made letters …" lists <L>), from the root plate on the offline computer: see `mr procedure restoring-from-the-root-plate`
```

```text
set up the hot wallet again on a new device from <P>'s same child
```

```text
set up the hot wallet on a new device from the successor's new hot child (below), never <P>'s same child
```

```text
keep the root plate as lost only if you saw it destroyed: then run again with `--destroyed root`, and act now
```

```text
nothing moves; write it in the journal
```

**Privacy only.** When every plain item is `mk1@<i>`, `card` or `journal`, AT41 is replaced by
the first text; \<exposed\>, per item, joined as a list: `card` "the templates" (on a card
carrying the Pubkeys TLV, the second text), `mk1@<i>` the third, `journal` the fourth;
\<seats\> the exposed seats, ascending, or "none" (the sentence "Optionally …" is then left
out). AT42 prints as above.

```text
This is privacy only: whoever holds <what> sees <exposed>; no key that spends is exposed. Optionally make a successor with new rounds for seats <seats>: see `mr procedure a-card-copy-or-an-mk1-plate-copy-is-lost-or-stolen`
```

```text
the templates and every seat's xpub, so every address and balance
```

```text
seat @<i>'s xpub, and with a card every address and balance of the shapes that use it
```

```text
your kits and funds as you wrote them
```

**AT45**, for plain items, one line per compromised seat, ascending (\<date\> the UTC date of
`--time`, YYYY-MM-DD; \<ids\> the shapes on every card given that use a seat its seed fills),
then **AT46**, the journal line to copy: for plain items the first (the clause " seats \<list\>
compromised;" left out when \<list\> is empty, and "; shapes \<ids\> stopped" when \<ids\> is),
for `--destroyed` items the second (\<list\> the seats whose seed has no plate left but a
signer, or "none"), followed, when a seat is gone, by the third; both print when both kinds
are given, the plain line first:

```text
COMPROMISED SEAT @<i> (letter <L>) <date>: take no address from shapes <ids>
```

```text
journal: DATE: <what> reported missing or taken; treated as stolen (or: not treated as stolen, because REASON); seats <list> compromised; shapes <ids> stopped
```

```text
journal: DATE: <what> destroyed; seats <list> left only on signers
```

```text
; seats <list> left with no plate or signer
```

**AT47, the successor command**, whenever \<R\>, the replaced seats, is not empty: every seat
AT41 lists and every seat AT43 lists, each once, ascending (so `@<h>` when `hot` is named
plain, when the hot parent's seed is compromised or has no carrier left; `--destroyed hot`
alone does not put it in \<R\>). Each seat of \<R\> but `@<h>` gets a new seed at a fresh
letter: the lowest letter no card given names that no earlier seat of \<R\> took (A skipped
when the root line below prints). Its lines, each on its own line, in this order, each when
its condition holds: (1) `next:`; (2) the no-path-convention line; (3) per seat `@<i>` of
\<R\> but `@<h>`, ascending, "seat @\<i\>: " followed by the fresh-letter form; (4) the new
parent line; (5) the load line, when (3) or (4) printed; (6) the key export line per seat of
\<R\> but `@<h>`, ascending (on a card without the path convention, per card seat of the
live chain but `@<h>`); (7) the hot line, followed by its source line ("with seed \<P\> in `--seeds`, or with the new child's `--hot-record`, …"; on a
card without the path convention with `@<h>` not in \<R\>, J2's no-room hot line, H-R); (8)
the command, inside one backtick pair, after "then run this: " or, when (3) printed, after
the KEY and WORD1 prefix; on a room successor followed by the file clause; then, on every
form, the consent clause; (9) the root line, below; (10) when the run was not given
`--root-letters`, the root-letters hint.

The no-path-convention line (on a live base card without the path convention: a room
successor, a full move):

```text
this card has no path convention: its successor is a full move, every seat at a new round
```

The fresh-letter form (AT16, one letter):

```text
fresh letter <L>: choose word 1 from <L>'s words (<first> … <last>), and dice or pills for the rest
```

The new parent line (H-N: the hot parent fills no seat and is replaced), followed by the
fresh-letter form for the new parent \<P′\>, then "; list it in your creator role":

```text
the hot seat's new parent seed, which fills no seat: 
```

The load line, then the key export line (AT76; \<L\> the seat's letter on the
successor, \<path\> at the successor's round):

```text
load each new seed's words on a clean signer (never one that was at the scene); `mr` never derives a cold seat's key from words
```

```text
seat @<i> (letter <L>): export its key at <path>
```

The hot line: H-K (the parent kept), its source line, then its `--retire-child` tail; H-S
(the parent fills seat `@<p>` and is replaced); H-N; each followed by its source line:

```text
seat @<h> is the hot seat: the successor takes the next hot child of <P>, above index <j>, the stolen child's, 
```

```text
; `--retire-child <P>/<len>/I` below names one other child of <P>, I its index: give it once for each other child your kit notes list on the stolen device's line and on the line of each device or backup synced with it, and leave it out when they list none
```

```text
seat @<h> is the hot seat and its parent <P> (seat @<p>) is replaced: the successor takes a first hot child of <P'>, seat @<p>'s new seed, never another child of <P>, 
```

```text
seat @<h> is the hot seat and its parent <P>, which fills no seat, is replaced: the successor takes a first hot child of the new parent seed <P'>, never another child of <P>, 
```

The KEY and WORD1 prefix, the file clause and the consent clause:

```text
then run this, KEY each seat's key exported as above and WORD1 its new seed's first word (a seed you hold may also go in `--seeds`): 
```

```text
, <file> holding every shape of this set's chain (the predecessor's and each addendum's, in card seats); a room successor takes every shape from <file>, and one left out is dropped
```

```text
 (… also takes every consent flag, such as `--hot-cold-seed`, that a card of this set was made with, as its kit notes list them; the successor checks its shapes at its own tip, so it may still refuse, naming a flag and why, before anything is made: add the flag if you accept it, and run the command again)
```

The root-letters hint:

```text
if a root made any seed of this set, add `--root-letters` with the letters from every line "root … made letters …" in the kit notes of this set's cards (the first card's, and each successor's made with `--root -`) after `--no-other-addenda` or the last `--card`: `create` then prints the root's move check, which runs before the card is engraved
```

The command is the successor command, its parts joined by one space:
`mr create --supersedes <card strings> <chain flags>` (the live base card's strings; `--card` with each
other card given, the positional card included when it is not the live base card, then
`--no-other-addenda` when none is an addendum of the live base card), then `--network <net>`
off main; `--root-letters <list>` when the run was given `--root-letters`; on a room
successor `--room 16`; per seat `@<i>` of \<R\> but `@<h>`,
`--replace @<i> --keys @<i>=KEY --word1 @<i>=WORD1`;
the hot clause (H-K `--replace @<h> --hot-child <P>:<len> --retire-child <P>/<len>/I`;
H-S and H-N `--replace @<h> --hot-child <P′>:<len> --first-hot-child <P′>`;
H-R `--hot-child <P>:<len>`); on a room successor `--shapes <file>`; then `…`, which stands
for the tip, `--role`, the sibling answer, each kept seat's `--keys`, the hot child's source
and each consent flag a card of this set was made with, as its kit notes list them.

**The root line** prints when `root` is named, \<R\> holds every root-made seat of the live
chain, \<list\> (the seats of \<R\> but `@<h>` that are root-made) is not empty, and the letters
were given without A (\<letters\> the letters given to \<list\>, in seat order; \<map\> each kept
seat's letter, each seat of \<R\>'s new letter, `hot` at `@<h>`; \<rl\> the run's
`--root-letters` list), followed, when `@<p>` is in \<list\>, by the second text:

```text
Or, to give seats <list> a new root's children instead of ordinary seeds (one new root plate; see `mr procedure the-root-plate-is-stolen`): make the new root with letters <letters>, and run the same command with `--root - --root-first-card --seat-map <map>` added after `--root-letters <rl>` (and after `--room 16` when the command has it), KEY and WORD1 of seats <list> then from the new root's children
```

```text
; the hot seat's new parent <P'> is then the new root's child: `create` derives it; give no seed and no records for it
```

When no command can be printed, AT47 prints `next:` and then one text, and nothing else: AT7's
text, unprefixed, when the cards given name two live base cards; the first below when a
chain-wide check (check 3) warned; the second when the positional card is an addendum whose
base card is not given:

```text
this chain fails a chain-wide check (above): no successor can absorb it; start a new seed set, giving every card of this set as `--sibling`: see `mr procedure a-new-set-when-letters-run-out`
```

```text
card <d> is an addendum of set <parent set id>: a successor replaces its base card's seats too: give the base card and every other card of this set with `--card`, and run again for the successor's command
```

**AT48**, whether or not \<R\> is empty: for each compromised shape, in the sweep order, on
which the seats you hold (\<U\>, from `--held`) have no opening that is now, one line: the
first text when \<U\>'s opening on it is now to old deposits (a time lock: "older than \<d\>
days" and "once it is \<d\> days old"); otherwise the second, followed, when \<U\> has an
opening on the shape (\<opening\> as AT38's), by the third. Then, on either form, when a path
open now could be signed by \<U\> with seats not in \<U\>, not the thief's and not gone, the
fourth ("sweep it now" on the second form), \<letters\> the fewest such seats, several
alternatives joined by " or "; or, on the second form when neither clause printed, the fifth.
\<c's strings\> are the strings of the card that holds the shape, bare; `--shape <k>` prints
only on a card with two or more shapes; \<chain cards\> is `--card <strings>` for each other
card given, in the order given:

```text
you can sweep every deposit to <shape> older than <n> blocks now with the seeds you hold, by its <path> path, and each younger deposit once it is <n> blocks old: sweep with `mr member <c's strings> --network <net> --shape <k> --epoch E --slot S --for-spend --compromised --height H --time T --seeds THEIR_SEEDS --keys KIT_PLATES KIT_SEAT_CHECKS <chain cards>`.
```

```text
you cannot sweep <shape> now with the seeds you hold.
```

```text
 Its <path> path opens to you <opening>; then sweep it with `mr member <c's strings> --network <net> --shape <k> --epoch E --slot S --for-spend --compromised --height H --time T --seeds THEIR_SEEDS --keys KIT_PLATES KIT_SEAT_CHECKS <chain cards>`.
```

```text
 With <letters> as well (from their holders or the estate), you can sweep all of it now by its <path> path.
```

```text
 No path of it opens to the seeds you hold: tell the holders of its seats.
```

**The older-epoch line**: after the first AT43 or AT48 line that a deposit at another epoch
could change, once, right after that line, for the shape of that line
(`--for-spend --compromised` in place of `--for-spend` when that shape is compromised;
`--for-spend` alone after an AT43 line of a shape that is not); then, after the first line
that printed the `mr member` command, **"E and S"**, once:

```text
a deposit at another epoch may open sooner or later: run `mr member <c's strings> --network <net> --shape <k> --epoch E --slot S --for-spend --height H --time T --seeds THEIR_SEEDS --keys KIT_PLATES KIT_SEAT_CHECKS <chain cards>` on its member for its paths
```

```text
E and S: the epoch and slot of a member that holds funds (`mr export` with every card of this set finds them); THEIR_SEEDS your seeds, each its words or its ms1 plate in one quoted value (for the hot seat: its parent's, or the hot child's own ms1 plate); KIT_PLATES an mk1 plate (one quoted value each) for every seat whose seed is not in THEIR_SEEDS: your kit holds one for each seat whose seed your role does not list, and for a seat whose seed you no longer hold, any kit whose role does not list its letter holds one; leave `--keys` out when THEIR_SEEDS fill every seat; KIT_SEAT_CHECKS the `--seat-check` arguments this kit's notes give, each with its flag; H and T the tip's `blocks` and `mediantime` from your node's `bitcoin-cli getblockchaininfo` when you run it; sweep what is in a shape of the sweep order only to a destination `mr procedure a-seed-plate-or-signer-is-stolen` step 3 names, never to a card this run names in its sweep order
```

**AT49**, after any plain item:

```text
Everything stored with a stolen item is suspect: name too, plain, every plate or signer that was at the same place. Never load a replacement seed on a signer that was there: set it aside, powered off, for inspection
```

**AT50**, always last but one: for each card seat of the positional card, ascending, the
first of these that applies, else no line (a seat gone or named plain prints none): the seat
not named (the hot seat: the second form); its seed with no plate left and a seat it fills,
other than the hot seat, in `--held` (the third); with no plate left and none in `--held` (the
fourth for a root-made seed whose own ms1 plate no `ms1@` item named, else the fifth); its
`signer@` carrier given with `--destroyed`, a plate left (the sixth, \<source\> for a root-made
seed the seventh, followed, unless its own ms1 plate is given with `--destroyed`, by the
eighth; else the ninth). Each seed's line prints once, at the lowest seat it fills.

```text
seat @<i> (letter <L>): assumed safe, since you did not name it
```

```text
seat @<h> (hot): assumed safe, since you did not name it
```

```text
<L> now exists only on your signer, unless you hold its own ms1 plate: if you do not, engrave a plate now
```

```text
<L> now exists only on its holder's signer, unless their kit holds its own ms1 plate (the creator's kit holds none; a kit other than the creator's whose role lists <L> does): tell them to engrave a plate now if not
```

```text
<L> now exists only on its holder's signer: tell them to engrave a plate now
```

```text
<L>'s signer is gone: restore a new signer from <source>
```

```text
the root plate on the offline computer (see `mr procedure restoring-from-the-root-plate`)
```

```text
, or its own ms1 plate where a kit other than the creator's holds one
```

```text
<L>'s ms1 plate
```

**AT51**, last (\<what\> every item's words, plain and destroyed):

```text
Was anything else stored with <what>? Name it too: plain if it is missing or may have been taken, with `--destroyed` if you know it was destroyed: `root`, `@<i>`, `ms1@<i>`, `signer@<i>`, `hot`, `mk1@<i>`, `card`, `journal`. Anything you do not name is assumed safe
```

### Synopsis

```sh
mr lost-or-stolen [OPTIONS] --height <H> --time <T> [mr1 strings and ITEMs]...
```

### Flags

| Flag | Purpose |
|---|---|
| `[mr1 strings and ITEMs]...` | The card's mr1 strings, in the order of its chunks, and the ITEMs, in any order: root, hot, card, journal, @\<i\>, ms1@\<i\>, signer@\<i\>, mk1@\<i\> (\<i\> a card seat number), or the hot seat's parent by its letter as @\<L\>, ms1@\<L\> or signer@\<L\> |
| `--card <mr1>` | Another card of this set's chain, one card per value (a chunked card's strings in one value, separated by spaces); repeat for each card |
| `--network <NETWORK>` | Network: main (default; `mainnet` is accepted too), signet, testnet or regtest [default: main] |
| `--destroyed <ITEM>` | An item you know was destroyed (one ITEM per flag; repeat the flag for each). Name an item lost, stolen, compromised or of unknown fate plain, without this flag |
| `--root-letters <L,…>` | The letters this set's roots made, as every line "root … made letters …" in the kit notes of this set's cards gives them (letters B to P, comma-separated); needed when `root` is named |
| `--held <seats>...` | The seats whose seeds you hold now, as a plate or on a signer of yours (@\<i\>,@\<j\>, seats of the positional card), or none. Reads every value up to the next flag, and may be repeated |
| `--height <H>` | The tip's block height (`blocks` in your node's `bitcoin-cli getblockchaininfo`); no tip check runs |
| `--time <T>` | The tip's median time past, unix seconds (`mediantime` in your node's `bitcoin-cli getblockchaininfo`) |

