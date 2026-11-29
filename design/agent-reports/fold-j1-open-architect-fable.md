# Fold J, slice J1 spec: J1-OPEN Q1 to Q8, architect's answers (Fable)

Branch `spec/fold-j1`, head `517d6093`. Read: `fold-j1-spec-author.md` §3,
every `<!-- J1-OPEN: Qn -->` spot in `design/SPEC_refugium_mr1.md` (§3
*Shapes* L10542, L10599; §5d L19840-19853, L19891-19904, L20110-20113,
L20286-20291, L20329-20333, L20350-20352, L20588-20593, L20771-20772,
L20917-20930), `design/DESIGN_fold_J.md` (§1 binding rule, §2.1-2.6, §3.2,
§4, §5, §7.2 rows AT7, AT17, AT18, AT30, AT74, AT85, §7.3 O28-O31), the
§5c `--hot-on` retired-child rules (SPEC L17270-17300, L17418-17450,
L17595-17610, L17670-17690, L18455-18470), §7 `create`'s horizon and
bundle flags (L24149-24160), and the TRACE rows tagged Q1-Q8. Nothing
tracked was edited. Answered independently; a second architect answers
separately.

Settled and not re-argued: the frozen design note's decisions and owner
rulings; the slice split (J1 mechanism and wire; J2 changes after the
first card; J3 loss and theft); R-Q1 (every wire bit decided in J1).

Summary:

| Q | pick | agrees with author | wire bit (R-Q1) |
|---|---|---|---|
| Q1 | A, with one addition (the hot parent's "for <what>" form) | yes | none |
| Q2 | A, with a pointer from the order steps to the page | yes | none |
| Q3 | B, text tightened to name the test | yes | none |
| Q4 | A | yes | none new; one flag pair refused (a canonical rule, decided here as R-Q1 wants) |
| Q5 | A | yes | none |
| Q6 | A, remedy names `--shapes` too | yes | none |
| Q7 | A | yes | none |
| Q8 | A | yes | none |

---

## Q1. What J1's `create` does where the approved text is J2's

**Pick: A** (interim texts), agreeing with the author, plus one addition.

Why. The cells: *wrong card* — C (unguarded) is out: an addendum whose
shapes pass the room is a card its own decoder refuses ("malformed:
S_total is <t>, below the addendum's slots …", §3), and an unguarded
`--root --addendum-to` violates R-Q9; so J1 must refuse, and the only
question is the text. *Unrunnable command* — B (the whole texts) prints
AT17's pointer "see `mr procedure a-new-set-when-letters-run-out`", a
page J2 ships, so in a J1 build the pointer is to a name `mr procedure`
refuses ("no procedure page is named …"); and AT18 whole prints a
composed room-successor command, which the spec confines to AT80, AT81
and AT83 in J1 ("each owes the rows that run them"), so B also breaks
"run what you print" or forces J2's rows into J1 against the slice
split ("no room" and "letters exhausted" are J2's row in the slice
table). *Funds left behind* — none under A: the refusal happens before
any card exists. *A choice left to Sonnet* — A's texts are exact: the
first sentence of AT18 (two forms), the first sentence of AT17, AT30
whole, and two clap conflicts. The interim is "the fact without the way
out", which is not worse than telling the user nothing, and J2 completes
it (its FOLLOWUPS line should say it owes the completion).

One gap in A as written. The spec's step 8 sends "no letter is fresh at
all" to Q1's text for a seat, but step 9's seatless hot parent (`--hot
child` naming a fresh `<P'>` with every letter used) falls to AT15's
second form with an **empty** AT16 list ("free letters: " and nothing).
The design note's letters step already defines AT17's "for <what>"
variant with "the hot seat's new parent seed"; J1 should use it, since
otherwise a Sonnet implementer meets an undecided empty-list case.

Wire: none.

**Exact text, replacing SPEC L20588-20593** (the *Fresh letters* spot;
the L20917-20930 block stands as written):

> - When no letter is fresh. <!-- J1-OPEN: Q1 --> (Ruled: J1-OPEN Q1,
>   option A.) `create` refuses, exit 1, with AT17's first sentence
>   alone: "no letter is free for <what>: a set has 16 letters (A to P),
>   and the cards of this set's chain have used <list>, retired seats
>   included; a used letter stays used while its plates are kept.",
>   <what> "seat @<i>" for a seat (the first, in ascending seat order,
>   that the run could give no letter), or "the hot seat's new parent
>   seed" when `--replace @<h>` is given, the hot parent fills no seat
>   and `--hot-child` names a letter while none is fresh (in place of
>   AT15's second form, whose AT16 list would be empty); <list> the
>   used letters, ascending, joined by ", " with "and" before the last.
>   J2 adds AT17's way out with its page and the "for <what>" forms of
>   its own rows.

And in step 9 (L20906-20907), after "AT15's second form;": ", or, when
no letter is fresh at all, J1-OPEN Q1's text in its place".

## Q2. The journal template

**Pick: A** (a `mr procedure` page "The journal" in J1), agreeing with
the author, plus a pointer from the order steps to it.

Why. The frozen note is in tension with itself: the slice table lists
"the journal template" under J3, while §5 says "the slice that first
prints the instruction ships the template", its events table marks the
kit-verify, addendum, successor, sweep, retirement and first-deposit
events J1, and the FOLLOWUPS entry `mr-setup-funding-journal` records
the same owning rule. J1's order steps print "write the date in your
journal" (steps 2 of both orders), so under §5's rule the template is
J1's. The cells: *a choice left to Sonnet* — a printed instruction that
names an artifact the build defines nowhere leaves the implementer, and
the user, to invent it; the never-hold list (no seed words, ms1 or root
strings, passphrases, xprvs, the root plate's place) is the one part a
user needs at the moment they first write, and C (drop the sentence)
loses the record that makes `--kits-updated` honest (each kit's
`verify --digest` pass is a J1 event). B (manual only) cannot stand
alone: the manual moves in lockstep with the help text anyway, and O30
= B exists precisely so a user gets a page by name. A fits R-Q1 (a
procedure page is text) and the existing `mr procedure` mechanism; J3
adds page 1 (AT68), the setup page (AT70), "Retired material" (AT71)
and AT73. Cost: one more page in `fj1_proc_list` (17 lines, not 16),
one row `fj1_proc_page_journal`, and the page's body written in §5d.

Wire: none.

**Exact text.** Replace the parenthesis at SPEC L20771-20772 with:

> Steps 2 of both orders end "and write the date in your journal (see
> `mr procedure the-journal`)". <!-- J1-OPEN: Q2 --> (Ruled: J1-OPEN
> Q2, option A: J1 ships the journal's template as the page below; J3
> adds its page 1, setup page and "Retired material" page.)

Add to *`mr procedure`*'s list (L20799-20803) a third J1 page, "The
journal" (`the-journal`), after "For an heir", and the page:

> - **The journal** (design §5; owner ruling FOLLOWUPS
>   `mr-setup-funding-journal`), body:
>   "Keep a physical, dated, handwritten journal for this wallet. Keep it
>   with the first card's kit notes and a card copy, apart from the root
>   plate. Write one entry when: a kit's `mr verify --digest` or `mr
>   verify` passes on any card; an addendum or a successor is engraved;
>   a card is mailed to a holder, and when that holder confirms it
>   (\"mailed DIGEST_8 to HOLDER, DATE\", \"confirmed DIGEST_8 by
>   HOLDER, DATE\"); every kit holds a new card (the first time you
>   type `--kits-updated` for it); a sweep is done; a card is retired,
>   and when a retired card is removed once `mr export` finds nothing
>   on it; the first deposit reaches a shape (date, card and shape, and
>   the member; the amount if you wish; never an address or a txid)."
>   "Each entry: the date (UTC); the event; the cards concerned, by set
>   id and the first 8 hex digits of the card digest; the kits or places
>   concerned, by the names the kit notes use; what was done, by verb
>   name, never the inputs; the result (passed, or failed and what
>   happened next); the next step and when it is due; your initials."
>   "The journal must never hold: seed words or any part of them, an
>   ms1 or root plate string; any passphrase or a hint to one; an xprv
>   or an mk1 plate's string; where the root plate is kept (write
>   \"root plate checked\", never where)."

(Three paragraphs, wrapped as the §5c sections are.) The TRACE row runs
`mr procedure the-journal`, exit 0, the title, an empty line and these
three paragraphs; `fj1_proc_list` expects "the-journal: The journal"
as its 17th line.

## Q3. AT85's trigger (review r4 M-9)

**Pick: B** (§5c's retired test), agreeing with the author; tighten the
text so the test is named, not only cited.

Why. The room successor that keeps `@<h>` is specified as behaving "as
`--hot-on <predecessor set id>` would", with §5c's `--hot-on` checks
run over this run's history inputs. §5c's retired test (L17286-17290)
is: no retired child may sit at the kept child's index or any above it,
of either length, a child being retired when `--retire-child` names it
or when it is the child of a card given with `--compromised`, another
set's included. *Thief key*: B refuses a superset of A's cases, never
fewer, so no key A would refuse passes under B; the one extra case
(another set's compromised child above <j>) is exactly the case §5c
already treats as "if set <id>'s hot device was ever lost or stolen,
this is the thief's key", and a room successor cannot be the place
where `mr` is less careful than `--hot-on`. *Funds left behind*: none;
AT85's remedy is `--replace @<h>` (a new child), always available.
*A choice left to Sonnet*: A would make the implementer write a second,
narrower retired test beside §5c's and decide what happens when they
disagree; B is one code path (the `--hot-on` checks, minus the two
clauses the spec names). AT85's <input> form ("`--retire-child
<P>/<len>/<i>`" or "set <id>, given with `--compromised`") already fits
B, since <i> may exceed <j>.

Wire: none.

**Exact text, replacing SPEC L20110-20113's parenthesis:**

> <!-- J1-OPEN: Q3 --> (Ruled: J1-OPEN Q3, option B.) The retired test
> is §5c's `--hot-on` rule, read with this run's history inputs: a
> retired child of `<P>`, of either length, named by `--retire-child`
> or the child of a card given with `--compromised` (another set's
> included), at index `<j>` or above, this child included (review r4
> M-9). AT85's <input> names the retiring input as §5c's refusal does.

## Q4. An addendum's bundle list and hot flags (review r4 M-12 and the wire)

**Pick: A** (no bundle list on an addendum), agreeing with the author.

Why. The bundle list's child entry is the hot entry; chain-wide check 4
(rule 8 across the chain) puts the hot seat in exactly one shape of the
chain, the base card's, and R-Q3 makes an addendum's seats ordinary
seeds, so an addendum can hold no hot entry of its own in any option
(the author's consequence C stands). What is left is the kind-0 account
entries, for the heir's `export`. *Funds left behind*: under A the
heir's scan of accounts comes from the live base card, which kits keep
and AT2 tells every reader to give; the letterless `held` entry
("every seed the heir holds") already covers a seed an addendum adds;
and a cheap hot wallet on an addendum seat is what R-Q3 excludes (C's
cost). B adds a repeated list that check 7 must compare entry by entry
(a new "<what>"), for nothing the chain cannot read from the base
card. *Wrong card*: A's decode refusal ("malformed: an addendum card
with a bundle list") makes a stray list unreadable rather than silently
authoritative. *A choice left to Sonnet*: A is a parser conflict list
plus one canonical-rule clause, both exact.

Wire. No new bit, field or width. A decides one flag combination
(bundle + addendum) as refused, a canonical rule 1 clause, which is
what R-Q1 asks J1 to do; if J2 ever wanted an addendum to carry an
account entry, the binding rule's "work stops and goes back to design"
applies, which I judge unlikely for the reason above (`held` is
letterless; an addendum's new seeds are ordinary). Say in the status
entry that the bundle list of a chain changes only on a successor (and
there only its hot entry, Q5), so the limit is written down.

Spec text: the author's L19840-19853 and L10542, L10599 stand; change
"(Recommended, pending the owner: J1-OPEN Q4, option A.)" to "(Ruled:
J1-OPEN Q4, option A.)" and append to L19853: "The chain's bundle list
therefore changes only on a successor (*A room successor's card-wide
fields*)."

## Q5. A room successor's horizon and bundle list

**Pick: A** (inherit both; `--horizon` replaces; `--bundle-*` refused),
agreeing with the author.

Why. The composed successor command prints neither flag (parts 1 to 7
and the "…" list are the frozen rule's). Under B, a user who runs the
printed command gets a room successor at the 10-year default horizon
and with an empty bundle list: *funds left behind* (the heir's default
scan shortened from the predecessor's 11 … 31 years; every kind-0
account the heir would have scanned gone). A removes both. Refusing
`--bundle-card` and `--bundle-account` rather than allowing an append
keeps the frozen "…" list intact (it names neither flag) and keeps the
hot entry's rewrite as the only bundle change a successor makes; a
`--bundle-card` that is a history input is still given as `--sibling`,
as the "…" rule says. `--horizon` replacing rather than only raising is
right for a full move (every member is new; a first card may take any
11 … 31), and the printed command never lowers it since it prints no
`--horizon`. *A choice left to Sonnet*: none; the TRACE row
`fj1_succ_room_takes_fields` pins both inherits and the `--horizon 25`
replace.

Wire: none (the horizon field and bundle list are today's; only which
values a successor writes is decided).

Spec text: L19891-19898 stands; "(Recommended, pending the owner:
J1-OPEN Q5, option A.)" becomes "(Ruled: J1-OPEN Q5, option A.)".

## Q6. A carry-over successor with no `--replace`

**Pick: A** (refuse, usage), agreeing with the author; the remedy names
`--shapes` too.

Why. A link-only carry-over (B) changes no key and no shape: every
shape is AT8 "carried over", yet it retires the live card, forces
`--kits-updated` on every hand-out, puts a card and new kit lines in
every kit, and gives the heir one more card to scan, for nothing. It is
also the one successor a careless run makes by accident (a `--replace`
forgotten), and under B that accident is a GREEN run with a plausible
card. Nothing in J1 needs it: a hot-entry change needs `--replace
@<h>`, a horizon change is a room successor's. *Wrong card*: B makes
one; A refuses before any card. *Unrunnable command*: A's remedy as
written says "or `--room` for a room successor", and a user who follows
it literally meets the next refusal ("`--room` on `--supersedes` …
takes every shape from `--shapes <file>`"); the other refusals in this
section already say "give `--room` and `--shapes`", so this one should
too, so that each remedy is runnable in one step.

Wire: none.

**Exact text, replacing SPEC L19899-19904:**

> - **A successor that changes nothing.** <!-- J1-OPEN: Q6 --> (Ruled:
>   J1-OPEN Q6, option A.) A carry-over successor with no `--replace`
>   would change nothing but the link: `create` refuses it, usage, exit
>   2: "`--supersedes` without `--room` replaces seats: give `--replace
>   @<i>` for each seat to replace, or `--room` and `--shapes <file>`
>   for a room successor (a full move)".

(`fj1_succ_no_replace_refused`'s expected text changes to match.)

## Q7. AT7 in the recovery verbs

**Pick: A** (`export`, `member --for-spend`, `decode` and `current` warn
and go on), agreeing with the author.

Why. The design note's AT7 row ("every verb … refusal") predates its own
contiguity rule (AT74), which fixed the policy "recovery never blocks":
`export`, `member --for-spend`, `decode` and `current` warn and read
every card. Two successors of one card is the same kind of chain fault
as an overlap: the chain is ambiguous, not the positional card. *Funds
left behind*: B blocks the heir exactly when the kit is confused, which
is when `export` is needed most; A's `export` scans every card given and
prints a "live card:" line for each base card no successor names, so
the heir sees both candidates. *Wrong card / wrong seat binding*: the
verbs that choose a live card for a hand-out (`member` and `address` in
hand-out forms, via AT6) still refuse with AT7, as do `create`, `verify`
and `child --check`; `member --for-spend --as policy` registers the
positional card the co-signer holds and hands out nothing; `decode` and
`current` read the positional card. *A choice left to Sonnet*: the
refuse-or-warn policy per verb is then one table for AT7, AT74 and the
chain-wide checks (build impact item 4), not two.

Wire: none.

Spec text: L20286-20291 stands; "(Recommended, pending the owner:
J1-OPEN Q7, option A.)" becomes "(Ruled: J1-OPEN Q7, option A.)". The
design note's AT7 row is superseded by the spec, as the note's status
says.

## Q8. A room successor of two overlapping addenda that each add a seat

**Pick: A** (refuse; "start a new seed set"), agreeing with the author.

Why. Two addenda made each without the other (two false
`--no-other-addenda`) that both add a seat put two different seeds at
one card seat number, so the same origin path (path = seat) under two
letters. The room successor's "way out" for an overlap rests on card
seats staying unrenumbered (§3.2 "no renumbering", C; *Dropping a
seat*: "a successor never renumbers seats"), and here the chain itself
has no single numbering to keep. B (a renumbering exemption) is a
design, not a text: it needs a seat-map remap in <file>, AT9's and
AT12's forms for a moved seat, `--seat-check` lines and plate stubs for
the moved seat, and a reading of "kept seat" for the fingerprint check,
and the frozen note forbids exactly this. *Funds left behind*: none
under A: a new seed set is a full move too; "giving every card of this
set as `--sibling`" makes the collision test refuse any round-0 repeat
of these seeds (SPEC's sibling test), so the J-D3 warning is enforced
rather than printed. *Wrong card*: A refuses before any card; B's card
would carry two histories for one seat number. The case arises only
after two false attestations, so A's cost (a new set instead of a chain
link) is paid rarely and by the party who caused it.

Wire: none.

Spec text: L20329-20333 and L20350-20352 stand; "recommended, pending
the owner, J1-OPEN Q8, option A:" becomes "ruled, J1-OPEN Q8, option
A:". For J3's record (not J1's): the composition rule's "When the cards
given do not name one live base card, the row prints no command" should
also hold when the chain fails check 3, so AT47 never prints a room
successor command that check 3 refuses; note it on `mr-fold-j3-spec
carried`.

---

## Cross-cutting

- Every pick is text or a refusal; none adds, moves or re-reads a bit,
  field or width. Q4 is the only one that fixes a wire **combination**
  (bundle flag with addendum flag refused), which is a J1 decision by
  R-Q1.
- Rows to add or change if the picks are taken: `fj1_add_no_free_letter
  refused` gains the "for <what>" hot form (or a sibling row);
  `fj1_proc_list` (17 lines) and a new `fj1_proc_page_journal`;
  `fj1_succ_no_replace_refused`'s text; `fj1_hot_at85_then_runs`
  unchanged (its `--retire-child B/24/0` is at <j>), but a second case
  with a retired child **above** <j> (`--retire-child B/24/3` against a
  kept B/24/0, and a `--compromised` card of another set) would pin
  B's superset and is the one test that distinguishes A from B.
- The author's §5d texts the picks keep are followed literally as
  written; the three I rewrite (Q1, Q3, Q6) change only wording the
  user or the implementer would otherwise have to complete.
