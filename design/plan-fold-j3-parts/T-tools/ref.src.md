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

{{TABLE:| ITEM | names |}}

{{S:A seat survives while any carrier of its seed survives, so `--destroyed` names the carrier|counts once.}}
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

**`--root-letters`**: {{S:the letters the set's roots made, as every line|or the journal's setup page (AT70)}}.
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
{{Q:`--held <value>`: give the seats|so give the card's strings and the items before it}}
```

`none` with another `--held` value, a second `none` included:

```text
{{Q:`--held none` names no seat|only the seats you hold}}
```

No value beginning `mr1`:

```text
{{Q:give the card's strings: `mr lost-or-stolen MR1_CARD|with every other card of this set as `--card`}}
```

An ITEM that is none of the forms above, plain or as a `--destroyed` value:

```text
{{Q:`<value>` is not an item|`ms1@<L>` or `signer@<L>`}}
```

`--destroyed @<i>` or `--destroyed @<L>` (AT35):

```text
{{Q:`--destroyed @<i>`: name what was destroyed|lives on while any plate or signer of it survives}}
```

```text
{{Q:`--destroyed @<L>`: name what was destroyed|lives on while any plate or signer of it survives}}
```

One item both plain and with `--destroyed`, then no ITEM at all:

```text
{{Q:`<item>` is named both plain and with|plain unless you know it was destroyed}}
```

```text
{{Q:name what is lost, stolen, compromised or destroyed|only if you know it was destroyed}}
```

**Step 3**: every card is read, the positional card, then each `--card`; each is refused as
today when it does not decode, naming its value position (exit 1).

**Step 4, `--held` absent** (usage, exit 2; AT33; \<seats\> each card seat of the positional
card, ascending, as "@\<i\> letter \<L\>", the hot seat as "@\<h\> hot (its device, its own
ms1 plate, or its parent seed)", joined as a list):

```text
{{Q:say which seats' seeds you hold now|or `--held none`}}
```

**Step 5, `root` named** (plain or with `--destroyed`) **without `--root-letters`** (usage,
exit 2; AT34):

```text
{{Q:`root` needs `--root-letters`|which seats the root made}}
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
{{Q:warning: card <d> is retired: `<item>` names|and this one with `--card`}}
```

```text
{{Q:warning: card <d> is retired: `hot` names|and this one with `--card`}}
```

**Step 7, the items against the positional card** (exit 1, each on stderr after "mr: "), in
the order the items were given, plain items first, then `--destroyed` items, then `--held`,
then `--root-letters`. First, when the positional card is an addendum and its live base card
is not among the cards given, any item but `mk1@<i>`, `card`, `journal` and a seat ITEM
naming one of the addendum's new seats (\<item\> the first such item):

```text
{{Q:`<item>`: card <d> is an addendum of set <parent set id>, and its base card is not given|and run again}}
```

A seat ITEM or a `--held` seat naming no card seat of it (\<list\> its card seats,
ascending):

```text
{{Q:`<item>`: card <d> has no seat @<i>|its seats are <list>}}
```

`hot` (plain or with `--destroyed`) on a card with no hot seat (AT79):

```text
{{Q:`hot`: this card has no hot seat|as `signer@<i>`}}
```

A seat ITEM (`@<i>`, `ms1@<i>`, `signer@<i>`, plain or with `--destroyed`) naming the hot seat
`@<h>`:

```text
{{Q:`<item>`: seat @<h> is the hot seat|by its parent's carriers}}
```

A letter ITEM naming any letter but the hot entry's parent's when that parent fills no seat
(AT86): a letter no seat of the positional card has and that is not the hot parent's; a
letter a cold seat has (the parent's letter when the parent fills seat `@<p>` takes this
form, with `@<p>`); the hot child's letter:

```text
{{Q:`<item>`: letter <L> fills no seat of this card|or the hot device as `hot`}}
```

```text
{{Q:`<item>`: letter <L> is seat @<i>'s|`ms1@<i>` or `signer@<i>`}}
```

```text
{{Q:`<item>`: letter <L> is the hot seat @<h>'s child|as `hot`}}
```

A `--root-letters` letter that no card seat of any card given has (AT87; \<L\> the lowest
such letter, \<list\> every letter a card seat of the cards given has, ascending):

```text
{{Q:`--root-letters`: letter <L> fills no seat of the cards given (their letters: <list>); copy|retired cards included}}
```

### The triage

On stdout, each line when its condition holds, in this order; exit 0. {{S:A shape is written <shape>:|(<d> the card's digest).}}
\<what\> is the plain items' words joined by " or " in AT38 and AT39, and as a list
elsewhere: {{S:`root` "the root plate", `@<i>` "seed <L>"|the parent's letter, <L> the seed's letter}};
the `--destroyed` items take the same words. \<ids\> are display ids, as `decode` prints each
shape's, joined as a list. \<letters\> are the letters of the smallest minimal signing set
within the seats that line counts (ties: the lowest seat numbers), joined as a list, and
\<path\> a path's keys in the shape summary's words ("B", "2 of {B, C, F}"). Every seat,
letter and path printed is a card seat's.

**The tip line**, first:

```text
{{Q:tip = <height>|this must be the current tip}}
```

**AT36**, when the chain's room over the cards given is above 0, then **AT37** (`--held none`:
its second form):

```text
{{Q:this verdict covers only the cards given|give every card with `--card`}}
```

```text
{{Q:you hold seats <list>|you hold seats <list>}}
```

```text
{{Q:you hold no seat of this card|you hold no seat of this card}}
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
{{Q:EMERGENCY. Whoever holds <what>|Sweep <shape> first.}}
```

```text
{{Q:Whoever holds <what> can also spend|meet its threshold.}}
```

```text
{{Q:<Shape> opens to them <opening>.|<Shape> opens to them <opening>.}}
```

Otherwise **AT39**, for the sweep order's first shape (\<until\> its opening without "at "), or
when the thief's keys have no opening on any shape:

```text
{{Q:Not an emergency today. Whoever holds <what> cannot spend any shape alone until|(<shape>).}}
```

```text
{{Q:Not an emergency today. Whoever holds <what> cannot spend any shape alone.|cannot spend any shape alone.}}
```

**AT43**, when a `--destroyed` item leaves a seat gone (no plate and no signer of its seed
left, and none of its seats in `--held`): for each shape of each card given that uses a gone
seat, in the cards' order then shape order, by the opening on it of the surviving seats, one
of (time axis: "frozen until time \<t\> (≈ \<date\>)", "\<d\> days after each deposit"):

```text
{{Q:<shape>: still spendable now by|(its <path> path)}}
```

```text
{{Q:<shape>: frozen until height <h>, then spendable by <letters> (its|(its <path> path)}}
```

```text
{{Q:<shape>: spendable by <letters> <n> blocks after each deposit|(its <path> path)}}
```

```text
{{Q:<shape>: frozen until height <h>, then spendable by <letters> <n> blocks|(its <path> path)}}
```

```text
{{Q:<shape>: never spendable again|its funds are lost}}
```

Then, for each shape of the first form, then once, when \<list\> (the gone seats of the live
chain, ascending, with `@<h>` when its parent seed has no carrier left) is not empty:

```text
{{Q:sweep <shape> now by its <path> path|sweep <shape> now by its <path> path}}
```

```text
{{Q#1:then make a successor replacing seats <list>|then make a successor replacing seats <list>}}
```

Then, for each gone card seat of the positional card, ascending, the counted-as-gone line,
\<why\> the first text below for a root-made seed whose own ms1 plate no `ms1@` item named,
else the second; when the run was given no `--root-letters`, \<why\> is followed by the
third; \<rerun\> the fourth when the run's `--held` is `none`, else the fifth:

```text
{{Q:seat @<i> (letter <L>): counted as gone|and <L> is not gone}}
```

```text
{{Q:its root plate and a signer holding it are destroyed, and|lists <L> does)}}
```

```text
{{Q:its ms1 plate and a signer holding it are destroyed|are destroyed}}
```

```text
{{Q:; if a root made <L>, its root plate still carries it|kit notes of this set's cards}}
```

```text
{{Q:with `--held @<i>` in place of `--held none`|in place of `--held none`}}
```

```text
{{Q:adding `--held @<i>`|adding `--held @<i>`}}
```

A gone hot seat, after the gone card seats' lines (\<rerun\> as above, with `@<h>`); then, when
a `--destroyed` item is given and no seat is gone, the third; then **AT44**, under any
`--destroyed` item:

```text
{{Q:seat @<h> (hot): counted as gone|and the hot seat is not gone}}
```

```text
{{Q:no seat is left without a plate or signer|every shape spends as before}}
```

```text
{{Q:`--destroyed`: if anyone could have reached|run again without `--destroyed`}}
```

Then, for each `--destroyed` item of these kinds, in the order given: `hot` (the first text
when its parent seed has a carrier left and is not compromised; the second when the
successor replaces the hot seat), `mk1@<i>`, `card`, `journal`:

```text
{{Q:the hot device is gone: set up|<P>'s same child}}
```

```text
{{Q:the hot device is gone: the successor's|(below)}}
```

```text
{{Q:`mk1@<i>`: make a copy|from another kit}}
```

```text
{{Q:`card`: make a copy|from another kit}}
```

```text
{{Q:`journal`: rewrite it|kit notes and cards}}
```

**AT40**, first among the actions, when the live chain's hot seat is compromised because its
parent seed is, or `hot` is named plain (\<P\> the hot entry's parent letter); then **the sweep
order**, when a compromised shape exists (least wait first, the shapes the thief's keys have
no opening on last):

```text
{{Q:your hot wallet's seed is a child of <P>|it needs no other key}}
```

```text
{{Q:sweep order: <list>|sweep order: <list>}}
```

**AT41** then **AT42**, for plain items, the recommended branch first. AT41 (\<ids\> every
compromised shape's display id, \<list\> the compromised seats of the live chain, ascending),
or its second form when \<list\> is empty:

```text
{{Q:Treat as stolen (recommended): take no address from shapes <ids>, label|then make a successor replacing seats <list>}}
```

```text
{{Q:Treat as stolen (recommended): take no address from shapes <ids> and sweep|so no successor is needed}}
```

AT42, one line per plain item, in the order given: the first text, followed by the item's
form: `ms1@<i>` or `@<i>`; `signer@<i>`; `hot` (the first form when \<P\>'s seed has a carrier
left and is not compromised, else the second); `root`; `mk1@<i>`, `card` or `journal`:

```text
{{Q:If you are certain no one has <what>: |If you are certain no one has <what>: }}
```

```text
{{Q:engrave a new ms1 plate of <L>|or make a successor when convenient}}
```

```text
{{Q:restore a new signer from <L>'s ms1 plate|restoring-from-the-root-plate`}}
```

```text
{{Q:set up the hot wallet again on a new device|<P>'s same child}}
```

```text
{{Q:set up the hot wallet on a new device from the successor's|never <P>'s same child}}
```

```text
{{Q:keep the root plate as lost only if you saw it destroyed|and act now}}
```

```text
{{Q:nothing moves; write it in the journal|nothing moves; write it in the journal}}
```

**Privacy only.** When every plain item is `mk1@<i>`, `card` or `journal`, AT41 is replaced by
the first text; \<exposed\>, per item, joined as a list: `card` "the templates" (on a card
carrying the Pubkeys TLV, the second text), `mk1@<i>` the third, `journal` the fourth;
\<seats\> the exposed seats, ascending, or "none" (the sentence "Optionally …" is then left
out). AT42 prints as above.

```text
{{Q:This is privacy only: whoever holds|lost-or-stolen`}}
```

```text
{{Q:the templates and every seat's xpub|every address and balance}}
```

```text
{{Q:seat @<i>'s xpub, and with a card|of the shapes that use it}}
```

```text
{{Q:your kits and funds as you wrote them|your kits and funds as you wrote them}}
```

**AT45**, for plain items, one line per compromised seat, ascending (\<date\> the UTC date of
`--time`, YYYY-MM-DD; \<ids\> the shapes on every card given that use a seat its seed fills),
then **AT46**, the journal line to copy: for plain items the first (the clause " seats \<list\>
compromised;" left out when \<list\> is empty, and "; shapes \<ids\> stopped" when \<ids\> is),
for `--destroyed` items the second (\<list\> the seats whose seed has no plate left but a
signer, or "none"), followed, when a seat is gone, by the third; both print when both kinds
are given, the plain line first:

```text
{{Q:COMPROMISED SEAT @<i> (letter <L>)|take no address from shapes <ids>}}
```

```text
{{Q:journal: DATE: <what> reported missing|shapes <ids> stopped}}
```

```text
{{Q:journal: DATE: <what> destroyed|left only on signers}}
```

```text
{{Q:; seats <list> left with no plate|no plate or signer}}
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
{{Q:this card has no path convention|every seat at a new round}}
```

The fresh-letter form (AT16, one letter):

```text
{{Q5d:fresh letter <L>: choose word 1 from <L>'s words|and dice or pills for the rest}}
```

The new parent line (H-N: the hot parent fills no seat and is replaced), followed by the
fresh-letter form for the new parent \<P′\>, then "; list it in your creator role":

```text
{{Q:the hot seat's new parent seed, which fills no seat: |which fills no seat: }}
```

The load line, then the key export line (AT76; \<L\> the seat's letter on the
successor, \<path\> at the successor's round):

```text
{{Q:load each new seed's words on a clean signer|key from words}}
```

```text
{{Q5d:seat @<i> (letter <L>): export its key at|export its key at <path>}}
```

The hot line: H-K (the parent kept), its source line, then its `--retire-child` tail; H-S
(the parent fills seat `@<p>` and is replaced); H-N; each followed by its source line:

```text
{{Q:seat @<h> is the hot seat: the successor takes the next hot child of <P>|the stolen child's, }}
```

```text
{{Q:; `--retire-child <P>/<len>/I` below names one other child of <P>|leave it out when they list none}}
```

```text
{{Q:seat @<h> is the hot seat and its parent <P> (seat @<p>) is replaced|never another child of <P>, }}
```

```text
{{Q:seat @<h> is the hot seat and its parent <P>, which fills no seat, is replaced|never another child of <P>, }}
```

The KEY and WORD1 prefix, the file clause and the consent clause:

```text
{{Q:then run this, KEY each seat's key exported as above|may also go in `--seeds`): }}
```

```text
{{Q:, <file> holding every shape of this set's chain|and one left out is dropped}}
```

```text
{{Q: (… also takes every consent flag|and run the command again)}}
```

The root-letters hint:

```text
{{Q:if a root made any seed of this set, add `--root-letters`|before the card is engraved}}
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
{{Q:Or, to give seats <list> a new root's children|from the new root's children}}
```

```text
{{Q:; the hot seat's new parent <P'> is then the new root's child|give no seed and no records for it}}
```

When no command can be printed, AT47 prints `next:` and then one text, and nothing else: AT7's
text, unprefixed, when the cards given name two live base cards; the first below when a
chain-wide check (check 3) warned; the second when the positional card is an addendum whose
base card is not given:

```text
{{Q:this chain fails a chain-wide check (above)|a-new-set-when-letters-run-out`}}
```

```text
{{Q:card <d> is an addendum of set <parent set id>: a successor|for the successor's command}}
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
{{Q#1:you can sweep every deposit to <shape> older than <n> blocks now|<chain cards>`.}}
```

```text
{{Q:you cannot sweep <shape> now with the seeds you hold.|you cannot sweep <shape> now with the seeds you hold.}}
```

```text
{{Q: Its <path> path opens to you <opening>|<chain cards>`.}}
```

```text
{{Q: With <letters> as well|by its <path> path.}}
```

```text
{{Q: No path of it opens to the seeds you hold|tell the holders of its seats.}}
```

**The older-epoch line**: after the first AT43 or AT48 line that a deposit at another epoch
could change, once, right after that line, for the shape of that line
(`--for-spend --compromised` in place of `--for-spend` when that shape is compromised;
`--for-spend` alone after an AT43 line of a shape that is not); then, after the first line
that printed the `mr member` command, **"E and S"**, once:

```text
{{Q:a deposit at another epoch may open sooner or later|for its paths}}
```

```text
{{Q:E and S: the epoch and slot|never to a card this run names in its sweep order}}
```

**AT49**, after any plain item:

```text
{{Q:Everything stored with a stolen item is suspect|for inspection}}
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
{{Q:seat @<i> (letter <L>): assumed safe|since you did not name it}}
```

```text
{{Q:seat @<h> (hot): assumed safe|since you did not name it}}
```

```text
{{Q:<L> now exists only on your signer|engrave a plate now}}
```

```text
{{Q:<L> now exists only on its holder's signer, unless|tell them to engrave a plate now if not}}
```

```text
{{Q:<L> now exists only on its holder's signer: tell|engrave a plate now}}
```

```text
{{Q:<L>'s signer is gone: restore a new signer from <source>|restore a new signer from <source>}}
```

```text
{{Q:the root plate on the offline computer (see|restoring-from-the-root-plate`)}}
```

```text
{{Q:, or its own ms1 plate where|holds one}}
```

```text
{{Q:<L>'s ms1 plate|<L>'s ms1 plate}}
```

**AT51**, last (\<what\> every item's words, plain and destroyed):

```text
{{Q:Was anything else stored with <what>?|is assumed safe}}
```

### Synopsis

```sh
mr lost-or-stolen [OPTIONS] --height <H> --time <T> [mr1 strings and ITEMs]...
```

### Flags

{{FILE:flags.md}}

