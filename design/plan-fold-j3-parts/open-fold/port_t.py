#!/usr/bin/env python3
"""J3-PLAN-OPEN answers' fold: the toolkit manual (step T) in lockstep.

Q7 `--sibling` (the flag, its value name as clap prints it, `--sibling
<mr1>`; steps 1 and 3; AT47's letters and line 2a), Q2 (step 7's seat
refusal names `mk1@<i>`), Q6 (AT50's second form), Q8 (AT48's
<letters>), Q9 (the destination rule's header, (a) and (b), T10).
"""
import pathlib
import sys

P = pathlib.Path("/scratch/code/shibboleth/mr-j3-parts")


def rep(old, new, cnt=1):
    p = P / "T-green.md"
    s = p.read_text()
    if s.count(old) != cnt:
        sys.exit(f"T-green.md: {s.count(old)} of {old[:90]!r}")
    p.write_text(s.replace(old, new))


NH = "destination (§7a): never a member of a compromised card; always a place where a path of your own cold keys is open from the moment the funds arrive and no key of the lost device or of a compromised seed can spend, in this order:"
NA = "  (a) a member of another card already in every kit on which no compromised seed (a stolen one, or a child that was ever on the lost device, or on any device or cloud backup synced with it) fills any seat, and such a path is open (take it with `mr address` on that card, every receive guardrail on)"
OB = "  (b) a member of this card's successor (`mr lost-or-stolen` with `hot` prints its command), once it is in every kit, in a shape that replaces a swept one or a shape it carries over, where such a path is open (take it with `mr address` on the successor)"
NB = "  (b) a member of this card's successor (`mr lost-or-stolen`, given every item that is lost or stolen, prints its command), once it is in every kit, in a shape that replaces a swept one or a shape it carries over, where such a path is open (take it with `mr address` on the successor)"
# Q9: T10
rep("""**The destination rule's (b) and (c)** (fold J, slice J3; §7a per shape, "Loss and theft
(fold J, slice J3)" below): `member --compromised --for-spend` prints them as these two
lines; its other lines, and `address --compromised`'s refusals, are unchanged:

```text
""" + OB + """
```
""", """**The destination rule's header, (a), (b) and (c)** (fold J, slice J3; §7a per shape, "Loss
and theft (fold J, slice J3)" below): `member --compromised --for-spend` prints them as these
four lines, for a lost hot device and a stolen seed alike; its other lines, and `address
--compromised`'s refusals, are unchanged:

```text
""" + NH + """
```

```text
""" + NA + """
```

```text
""" + NB + """
```
""")
# Q7: the flag's paragraph, after `--root-letters`'
rep("""never by its own child letter. It is required when `root` is named, plain or with
`--destroyed` (AT34); given without `root`, it still marks seats root-made.
""", """never by its own child letter. It is required when `root` is named, plain or with
`--destroyed` (AT34); given without `root`, it still marks seats root-made.

**`--sibling`**: an mr1 card of another set of yours on these origin paths, one card per
value as `--card` takes one; repeat for each. It is read only for the letters it names, so
the successor command's new letters are fresh of it, as `create --sibling` requires; it is
not a card of this chain and is not analysed. Give it the cards you will give `create` as
`--sibling`.
""")
rep("""`--height` or `--time`, a `--held` or `--destroyed` with no value, an invalid
`--root-letters` value.""", """`--height` or `--time`, a `--held` or `--destroyed` with no value, an invalid
`--root-letters` value, a `--sibling` value that is no mr1 string.""")
rep("""**Step 3**: every card is read, the positional card, then each `--card`; each is refused as
today when it does not decode, naming its value position (exit 1).""", """**Step 3**: every card is read, the positional card, then each `--card`, then each
`--sibling` value; each is refused as today when it does not decode, naming its value
position ("sibling \\<k\\>: " for the \\<k\\>th `--sibling` value) (exit 1).""")
# Q2
rep("""A seat ITEM or a `--held` seat naming no card seat of it (\\<list\\> its card seats,
ascending):""", """A seat ITEM, an `mk1@<i>` item (plain or with `--destroyed`) or a `--held` seat naming no
card seat of it (\\<list\\> its card seats, ascending):""")
# Q7: AT47's letters and line 2a
rep("""letter: the lowest letter no card given names that no earlier seat of \\<R\\> took (A skipped
when the root line below prints). Its lines, each on its own line, in this order, each when
its condition holds: (1) `next:`; (2) the no-path-convention line; (3) per seat `@<i>` of""", """letter: the lowest letter no card given (`--sibling` cards included) names that no earlier
seat of \\<R\\> took (A skipped when the root line below prints). Its lines, each on its own
line, in this order, each when its condition holds: (1) `next:`; (2) the no-path-convention
line; (2a) the sibling hint, when (3) or (4) prints and the run was given no `--sibling`; (3) per seat `@<i>` of""")
rep("""```text
this card has no path convention: its successor is a full move, every seat at a new round
```
""", """```text
this card has no path convention: its successor is a full move, every seat at a new round
```

The sibling hint (before the first new seed's line, so that you read it before you make
any seed):

```text
these letters leave out only what the cards given to this run name: if you have another card on these origin paths (one the command below takes as `--sibling`), run this again with each such card as `--sibling` before you make any seed
```
""")
# Q8
rep("""fourth ("sweep it now" on the second form), \\<letters\\> the fewest such seats, several
alternatives joined by " or "; or, on the second form when neither clause printed, the fifth.""", """fourth ("sweep it now" on the second form), \\<letters\\> the fewest such seats, each set's
letters joined as a list and several sets of that size, in ascending order of their card
seats, joined by " or "; or, on the second form when neither clause printed, the fifth.""")
# Q6
rep("""first of these that applies, else no line (a seat gone or named plain prints none): the seat""",
    """first of these that applies, else no line (a seat gone, a seat whose seed has no carrier left, or a seat named plain prints none): the seat""")
# Q7: the flag table, in `mr lost-or-stolen --help`'s order
rep("""| `--root-letters <L,…>` | The letters this set's roots made, as every line "root … made letters …" in the kit notes of this set's cards gives them (letters B to P, comma-separated); needed when `root` is named |
| `--held <seats>...` |""", """| `--root-letters <L,…>` | The letters this set's roots made, as every line "root … made letters …" in the kit notes of this set's cards gives them (letters B to P, comma-separated); needed when `root` is named |
| `--sibling <mr1>` | A card of another set of yours on these origin paths (one card per value, as `--card`; repeat for each): the successor command's new letters are then fresh of it too, as `create --sibling` requires. It is not a card of this chain and is not analysed |
| `--held <seats>...` |""")
# Q1
rep("""give that card positionally. When the positional card is an addendum, which carries no
bundle list, its hot seat and hot entry are its live base card's, when that card is given.
""", """give that card positionally. When the positional card is an addendum, which carries no
bundle list, its hot seat and hot entry are its live base card's, when that card is given;
an addendum given with `--card` takes them the same way. `create` refuses every addendum
shape on the hot seat, so nothing the verb prints depends on it.
""")
print("port_t: ok")
# the toolkit commit message names `--sibling` and the destination rule's lines
rep("""verb mr lost-or-stolen (synopsis, flags, its ITEMs, its checks in order""", """verb mr lost-or-stolen (synopsis, flags with the new --sibling <mr1>
(J3-PLAN-OPEN Q7), its ITEMs, its checks in order""")
rep("""root-mode procedures; the destination rule's (b) and (c) under mr
member;""", """root-mode procedures; the destination rule's header, (a), (b) and (c)
under mr member (J3-PLAN-OPEN Q9);""")
print("port_t (msg): ok")
