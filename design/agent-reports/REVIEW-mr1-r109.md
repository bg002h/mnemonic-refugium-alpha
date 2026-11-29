# REVIEW-mr1-r109 — heir card modes fold

Counts: C / I / M / N = 0 / 5 / 7 / 3

Scope: `git diff 7433a917..HEAD -- design/SPEC_refugium_mr1.md`
(5e75236e, "heir card modes"), read against §1a, §4, §5c, §6, §7
(`create`, `upgrade`, kit notes, `verify`), §7a and §9 Q26. Line
numbers are HEAD's.

Overall the fold implements both rulings: `sealed` is the default,
all three modes are offered per heir, co-signer kits are untouched,
and a sealed or executor-mode heir checks their seed against seat
lines (xpub + fingerprint) without the card. The weak spots are what
happens to a sealed bag after minting (moves, compromise, `upgrade`
of an md1 the heir already holds), one privacy leak the bag cannot
cover (the cheap hot wallet), a redundancy claim that executor mode
makes false, and the seat-line check's hot-seat cases.

## Important

**I-1. Lifecycle steps still assume an open card in every kit.**
Lines 5442-5455 (§4 order of a move), 11124-11130 (`create`'s printed
step (2)), 8143 and 10621/10629 ("every kit with `verify --digest`
and `verify --keys`"), 13199-13208 (§7a), 13385-13391 (COMPROMISED
label "the card and every copy of it in every kit").
Problem: a move tells every kit to take the new card loose and run
`verify --digest`/`--keys` at the kit. For a sealed heir that means
opening the bag, which defeats the seal. For an executor-mode heir it
means taking a card the mode says they must not hold. Step (4) keeps
the old card "in every kit" and says nothing about its bag. The
compromise recipe labels "the card" in every kit, which in a sealed
kit means opening the bag. Nothing says that the creator replaces the
bag, re-verifies it and records a new serial, or that the heir
re-runs the seat-line check against the new set's seat lines (new
rounds give new xpubs).
Fix: add one rule in §5c *Heir card modes* and cite it from §4, §7a
and the printed move text. In a sealed heir kit, step (2) means the
creator builds and verifies a new bag (new card, its mk1 plates,
re-mint sheet), records its serial, and the heir runs `mr verify
--seat-lines` on the new seat lines. In step (4) the old card stays
in its own sealed bag, marked "old set <id>" on the outside. In an
executor-mode kit, the new card goes to the executor's kit only. The
COMPROMISED label goes on the outside of the bag and in the kit
notes, and the bag stays shut. The printed step (2) needs a sealed or
executor variant.

**I-2. `upgrade`: an heir's existing md1 copy (and old mk1 plates)
stays outside the bag.**
Lines 9431-9437 (§6 "Upgrade and old md1 copies").
Problem: `upgrade` says to replace every copy of the md1 card held by
heirs with the mr1 card. A heir who already holds the md1, and the
mk1 plates that went with it, can watch member (0, 0), where all
pre-upgrade funds are. A keyed md1 needs no plates for this. Under
the sealed default the mr1 card goes in a bag, but nothing says the
md1 and the old plates go in too. So the privacy goal fails on
exactly the funds that exist at upgrade time. For an executor-mode
heir, "replace" gives them a card they should not hold.
Fix: in that bullet, say that a sealed heir's md1 copy and any mk1
plates already in their kit go into the bag (or are destroyed once
`mr verify` passes), and that an executor-mode heir hands them to the
executor. Have `upgrade` print this per heir role.

**I-3. The bag cannot hide the cheap hot wallet or bundle accounts on
the heir's own seeds.**
Lines 6716-6733 ("nothing outside the bag finds an address"),
6760-6772 (seat lines), 3514-3516.
Problem: a heir whose role lists `hot` holds the hot child's own ms1
plate outside the bag. A heir who lists the hot child's parent can
derive the child, and the hot seat's seat line prints "hot child
<len>/<i> of seed <P>", which tells them which child to derive. The
cheap hot wallet is a plain BIP 86 account 0 on that child, so either
heir can watch the benefactor's day-to-day spending wallet with no
card and no broken seal. That is the very privacy concern the owner
raised. The same holds for any `held` or lettered bundle account on
the heir's seeds. The claim "nothing outside the bag finds an
address" is therefore true only of set members.
Fix: narrow the claim to "no member of the set". Add a §5c sentence
and a `create`/`upgrade` warning for any sealed or executor-mode heir
whose role lists `hot` or the hot child's parent: "heir <name> holds
the hot child and can watch the cheap hot wallet without opening the
bag". Mark the warning *default*. Optionally route the decision back
to the owner as *open*.

**I-4. Executor mode breaks the "missing seed's kit holds every
xpub" redundancy.**
Lines 6851-6855 (§5c extra plates scope), with 3528-3533 (§1a
executor bullet).
Problem: no extra plates are minted when the creator does not list
every seed, on the grounds that "the kit of the role that lists the
missing seed holds every seat's xpub ... the creator's own kit then
needs that plate from that kit". When that role is an executor-mode
heir (the common case of a heir who made their seed on their own
device), the heir's kit holds no mk1 plate. The set's xpubs then
survive only in the creator's kit and the executor's kit. If the
executor's kit is lost and the creator loses one ms1 plate, every
member is lost, which the old spec prevented. With a sealed heir the
plates exist, but the creator has to get them by opening the heir's
bag; the spec should say so.
Fix: either mint extra plates when every seed is listed by the
creator or by a kit that holds its mk1 plates (executor-mode heir
kits don't count), or keep the scope and add a `create` warning
naming the executor's kit as the only other copy of every xpub.
Amend line 6852-6855 to "the kit ..., unless that kit is an
executor-mode heir's" and note that a sealed bag must be opened for
it.

**I-5. The seat-line check misses the `hot` role and a parent with a
passphrase.**
Lines 11750-11766 (§7 `verify --seat-lines`), 6772-6776 (passphrase
clause), 9471-9482 (§6 passphrase/hot-parent clauses).
Problem: (a) for the hot seat, the form takes "a seed of the parent's
letter, whose child the line names". A heir whose role lists `hot`
holds the child's own ms1 plate and no parent, so their only seed has
the child's letter. As written, that seed matches no line and the run
fails ("a given seed that agrees with no line"). (b) When the parent
has a passphrase, the parent's holder is told to compare "the xpub
their signer shows at the line's origin path". But the hot seat's
xpub comes from the BIP-85 child, which a signer of the parent does
not show at that path. The card form's remedy, "give the hot child's
own words in place of seed <n>", is not offered, and under (a) it
would fail anyway.
Fix: in `--seat-lines`, the hot seat's line is satisfied either by a
seed of the parent's letter, by deriving the child, or by a seed of
the child's letter given as the child itself. Print "seed <n> → hot
seat @<h> (as the child itself)" when the child is given. In §5c and
in §6's sealed/executor passphrase clause, add: "for the hot seat,
give the hot child's own words".

## Minor

**M-1. A seat line and an origin-path line start with the same text,
and `<lines>` has no parsing rules.**
Lines 6762-6766 versus 10977-10979; 11752-11754.
Problem: every kit already prints "seat @<i> (letter <L>): origin
path m/…" for every seat. The new seat line, "seat @<i> (letter <L>):
origin path m/…, xpub <xpub>", repeats that prefix, so a heir's own
seat appears twice. If the heir passes the whole notes file, the
origin-path lines of other seats look like malformed seat lines. The
spec does not say how lines without an xpub, blank lines or other
note lines are treated. It also does not say how file versus string
is told apart.
Fix: either drop the plain origin-path line for a seat that has a
seat line, or give seat lines a distinct prefix ("check line: seat
@<i> …"). In §7, say that `--seat-lines` reads only lines of that
form and ignores the rest, and that it fails when it finds none.
Optionally write the key as a `[fp/path]xpub` record, so the line can
also be given to `--keys` at recovery on a `--no-fingerprints` card.

**M-2. The `--seat-lines` behaviour is underspecified next to the
card form.**
Lines 11750-11766.
Problem: (a) "the given seed of the line's letter" is ambiguous when
two given seeds share a letter: a heir listing both `C#<C1>` and
`C#<C2>`, or a held seed of another set. Selection should use the
line's fingerprint when it has one, else try each seed of the letter.
(b) The card form's nine-list search for a `0x00` plate (§1a) is
keyed on known fingerprints. Whether the seat line's fingerprint
feeds that search is not said. (c) The spec does not say what happens
with a card argument, `--keys`, `--digest` or `--set-id` given
together with `--seat-lines`; these should be refused or defined. (d)
The coin type in the line's origin path is not checked against
`--network`; only the xpub's version is.
Fix: state (a) to (d) in the bullet, marked *default*.

**M-3. "Creator, co-signer and helper kits are unchanged" is not
true of their notes.**
Lines 6782-6784; status entry 3433-3435.
Problem: the creator's kit notes gain the bag-serial line, and the
executor helper's notes gain "executor for heir <name>". The status
entry's own Build impact (2) lists both changes.
Fix: write "hold the same plates; the creator's notes gain the
bag-serial line per sealed heir, and an executor's notes its
executor line".

**M-4. Leftover "every kit holds the card / an mk1 plate for every
other seat" statements.**
Lines 3484-3487 and 3514-3516 (§1a: the one rule, and "a kit that
holds a seed restores every bundle-list account", which an
executor-mode kit cannot read without the card's bundle list),
10900 ("the hot seat's mk1 plate in every other kit"), 10702-10704
and 11099-11107 (Kit plates "(kits A, B)" listing and the total
count), 13029 ("every kit holds the card the owner handed out
from"), 14012-14014 (Q26 restated rule).
Fix: add "(an executor-mode heir's kit excepted, §5c)" at each, or
restate the one rule once in §5c as "… the card and one mk1 plate for
every other seat, kept as the heir's card mode says", and cite it.

**M-5. Owner credit and *default* marks.**
Lines 6694-6704, 6745-6750, 6762-6767.
Problem: (a) the ruling offered all three modes per heir, but the
text derives "Each heir role therefore has a card mode" from the
author's reasoning. The per-heir choice should be credited to the
owner. (b) Requiring the executor to be a helper role of the same
run, and not the creator or a co-signer, is the author's choice and
is unmarked. (c) The ruling says the heir's kit notes print the
seat's fingerprint and xpub. Printing the fingerprint only "when
`create` knows" it, for example not for a `--privacy-preserving`
mk1 key, departs from that and is unmarked.
Fix: credit (a) to the owner and mark (b) and (c) *default*, giving
the reason for (c).

**M-6. Where the `--heir-card` refusals sit in the run.**
Lines 6777-6781; §7 "Order of the run", 11033-11060.
Problem: "after every `--role` refusal" places the syntax refusals
(an unknown mode, a value naming no heir) after the late kit-stage
`--role` refusals (the every-seat rule, the hot rerun). Those come
after passphrase prompts on stdin, which goes against E47's rule that
a malformed value is checked before any question on stdin. "Order of
the run" does not mention `--heir-card`. A value with no `=` or an
empty name has no refusal text.
Fix: check `--heir-card`'s syntax and names right after `--role`'s
presence and label checks, before stdin; add it to "Order of the
run"; add "`--heir-card` value <n>: not <name>=<mode>" first in the
list.

**M-7. Build impact is incomplete.**
Status entry 3436-3448.
Problem: it names no test, although the default changes every heir
kit, and earlier entries list them. It also omits the §6
unconfirmed-letter print's new seat-line variant (6430-6435), the Kit
plates listing and the total mk1 count when a heir is in executor
mode, and the I-1 and I-2 lifecycle texts once they are fixed.
Fix: add (6) tests: a default `create` whose heir kit shows the bag
contents, the privacy line and seat lines; an executor kit and the
executor's line; each of the refusals in order; `verify --seat-lines`
passing, failing on a wrong seed, on a wrong letter and on the hot
seat (parent, and child given as `hot`); a typed-letter run printing
the seat-line command. Also list the §6 print change and the Kit
plates listing.

## Nits

**N-1. Line wrap.** Line 11023 was re-wrapped by this fold and is
still 86 characters. Line 11234 (`upgrade` synopsis) runs to about 130
characters, matching the long synopsis lines around it. Re-wrap
11023.

**N-2. Placeholders.** Line 6432 uses `"THEIR_SEED"` (quoted, inherited
from the card form above it). Lines 6768, 9457 and the §5c text use
`THEIR_OWN_SEED`. Pick one.

**N-3. The re-mint parenthetical and the executor note.** The
parenthetical at 10953-10955 sits before "how to re-mint". It is
unclear whether it also covers the following "member (E, 0) …" line,
and the placement rule (11019-11021) does not say where the bag's
re-mint sheet goes. The executor note at 6745-6747, "with the card
and plates of another kit", should read "the card, and the plates of
another kit unless the card keys every seat" to cover a fully keyed
card. Say that the parenthetical covers only the re-mint lines, and
that the bag's sheet holds them in the same order.
