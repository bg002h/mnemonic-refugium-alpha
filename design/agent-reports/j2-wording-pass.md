wordings: 62 listed, 4 "(not in a fold report)"

# J2 wording-pass list (for the owner)

Spec at head `9d5f6380` (branch `spec/fold-j2`, base `a93c86aa`). Each text is taken from the SPEC at head by script, with the SPEC's line wraps joined by one space; nothing else is changed (`\"` is as written in the SPEC). "SPEC" gives the line range at head; "last changed" is the newest commit `git blame` shows for those lines. "author" is `fold-j2-spec-author.md` §4 (numbered wordings); the fold reports are named by file; "#n" is the number the report gives the wording; "Wn" in r1-open-fold is its own label. Wordings keep the SPEC's placeholders (`<x>` filled by `mr`).


## A. `create`: flags, help text, usage refusals, report lines

### W1 — `--root-letters` help

- Prints: `create --help` (both forms of help)
- SPEC: L21925-21930; last changed: `e86d6771`
- Source: author #22 (new, Q1)
- Supersedes: author #22's text, as reworded by r1-fold #9 (r1 I4)

> The letters your set's roots made, as every line \"root … made letters …\" in the kit notes of this set's cards (the first card's, and each successor's made with `--root -`) gives them, on a later card of a set made with `--root`: `create` then prints the root's move check (T21), and a new root (`--root -`) must replace every seat they fill

### W2 — `--root-letters` usage refusal (needed, absent)

- Prints: `create --supersedes --root -` without `--root-letters`: usage, exit 2, before any prompt
- SPEC: L21932-21936; last changed: `e86d6771`
- Source: author #23 (new, Q1)
- Supersedes: author #23's text, as reworded by r1-fold #9 (r1 I4)

> `--root` on `--supersedes` needs `--root-letters`, the letters your old roots made (every line \"root … made letters …\" in the kit notes of this set's cards (the first card's, and each successor's made with `--root -`)): a new root must replace every seat they fill

### W3 — AT87c

- Prints: `create` stderr after "mr: ", exit 1 (letter in `--root-letters` that fills no seat of the cards given), step 6
- SPEC: L21950-21956; last changed: `e86d6771`
- Source: open-consensus-text, New user-facing wordings #1 (applied in 3d90cf06)
- Supersedes: open-consensus-text #1's text, as reworded by r1-fold #9 (r1 I4)

> `--root-letters`: letter <L> fills no seat of the cards given (their letters: <list>). Copy the letters again from every line \"root … made letters …\" in the kit notes of this set's cards (the first card's, and each successor's made with `--root -`): if <L> is not in those lines, give their letters exactly; if it is, a successor replaced its seat, so give the retired card that has it with `--card`, or leave <L> out

### W4 — AT26b

- Prints: `create --supersedes --root -` with `--root-letters`: stdout, step 6, before any prompt
- SPEC: L21969-21975; last changed: `e86d6771`
- Source: open-consensus-ratify §5 erratum (applied in 3d90cf06); open-fold
- Supersedes: the ratify §5 erratum's text, as reworded by r1-fold #9 (r1 I4)

> `--root-letters <list>`: root-made seats <seats>; every other seat is an ordinary seed to this run. If any line \"root … made letters …\" in the kit notes of this set's cards (the first card's, and each successor's made with `--root -`) names a letter not in <list>, stop and run `create` again with every letter of those lines: a letter left out keeps that seat's old-root seed on this card

### W5 — AT23 (T25)

- Prints: `create --root -` without `--root-first-card`: usage refusal, exit 2, before any prompt
- SPEC: L21981-21995; last changed: `ca57cac9`
- Source: author #11

> `--root` makes the first card of a new seed set, and only that card. Type `--root-first-card` to confirm that no card has ever been made from root <n> on <network> (a re-run at the first card's sitting is the same first card). `mr` cannot check this: it is your statement. If it is false, `create` makes again every seed root <n> made before, at the same letters: a holder who has left, or a thief who took one of those seeds' plates or signers, then holds a key to the new set, and the new set shares seeds with the old one. To add to an existing set use `mr create --addendum-to` with ordinary seeds; a new root joins a set only on a successor that replaces every seat the old root made (`--supersedes --root - --root-first-card --replace …`)". <n> is the root's number (1 with one `--root -`); with several roots, "root <n>" prints, in both places, as "roots" followed by every root's number joined as a list ("roots 1 and 2"); <network> is the run's network as `mr` prints it ("main", "testnet", "signet" or "regtest")

### W6 — AT24 (`--root-first-card` help)

- Prints: `create --help` (both forms of help)
- SPEC: L21998-22002; last changed: `ca57cac9`
- Source: author #12 (the author lists the design note's text and F3:384-394's alternative; the SPEC holds the text printed here)

> Confirm that this `--root` run is the root's first card on this network, or a re-run at that card's sitting. A statement, not a check. Confirming it falsely gives every seed the root made before to the new set again: a departed or stolen holder's letter is then a key to the new set

### W7 — AT26

- Prints: `create` stdout in every `--root` run's report, right after each root's "root <n> has now made letters <list>; it makes no other card" line
- SPEC: L22005-22007; last changed: `ca57cac9`
- Source: author #14

> root <n>: you attested this is its first card on <network>", <n> that root's number and <network> as in AT23.

### W8 — AT25 (T10)

- Prints: `create` refusal, exit 1, in *Root mode: order of the run* right after the chain
- SPEC: L22032-22037; last changed: `3d90cf06`
- Source: author #13; open-consensus-text, Removed text (Q6 B', applied in 3d90cf06)
- Supersedes: author #13's text with its "seed <m>" filling for a `--seeds` seed, removed by open-consensus-text (Q6 B')

> root <n> made seat @<i> of <card id or key record>: a root makes seeds only at its first card; give that seat's key from its signer, or use a new root", <card id or key record> filled as T5 fills it ("set <set id>" for an mr1 card, "md1 <policy id prefix>" for an md1, "key record" for a `--sibling-keys` value); <i> the seat on that card.

### W9 — Kept-seat `--seat-map` refusal

- Prints: `create --addendum-to` / `create --supersedes`, exit 1, step 8
- SPEC: L22062-22066; last changed: `ca57cac9`
- Source: author #24 (new)

> `--seat-map`: item <k> gives seat @<i> letter <M>, but this set's cards give it <L> and this run does not replace it: give <L> there (only a `--replace` seat takes a new letter)", <k> the item's position from 1, <M> the item and <L> the letter.

### W10 — `create` synopsis, `--root` clause

- Prints: `create` synopsis in §7 (usage line of `create --help`)
- SPEC: L24861; last changed: `ca57cac9`
- Source: (not in a fold report)

> [--shapes <file>] [--room <n>] [--root - … --root-first-card [--root-label-set-id]]

### W11 — `create` synopsis, later-card clause

- Prints: `create` synopsis in §7 (usage line of `create --help`)
- SPEC: L24863; last changed: `ca57cac9`
- Source: (not in a fold report)

> [--card <mr1> …] [--no-other-addenda] [--root-letters <L,…>]]


## B. The composed successor command (printed inside AT18 and AT21)

### W12 — Part 1b

- Prints: AT18 line 4; AT21 option (1) and option (2) commands (every successor command a J2 row composes)
- SPEC: L22074-22077; last changed: `e86d6771`
- Source: r1-fold #16 (r1 I13 (a))

> When the run that prints the command was given `--root-letters`, " `--root-letters <list>`" follows part 1 (after its " `--network <net>`"), <list> the run's `--root-letters` in capitals, each once, ascending, comma-separated.

### W13 — Part 3, the new-root form

- Prints: AT21 option (2) command
- SPEC: L22079-22085; last changed: `ca57cac9`
- Source: (not in a fold report)

> **Part 3, the new-root form** (AT21's option (2)): "`--root - --root-first-card --seat-map <map>`", <map> one item per card seat of the successor, in card seat order, comma-separated: a kept seat's letter as the cards the run was given show it (the predecessor's, or, for a seat an addendum added, that addendum's), a seat of <R>'s letter from the letters step, `hot` at `@<h>`, and each seat the addendum run adds, `@<s>`, its letter from the letters step (*AT21*, below).

### W14 — H-S's new-root source line

- Prints: AT21 option (2), after the consent-flag clause, when `@<h>` is root-made; replaces H-S's §5d source line when the new root fills `@<p>`
- SPEC: L22087-22088; last changed: `ca57cac9`
- Source: author #26

> "seed <P'> is the new root's child: `create` derives it; give no seed and no records for it"

### W15 — Part 4a, the seats an addendum adds

- Prints: AT18 line 4 and AT21 options' commands, after part 4
- SPEC: L22100-22109; last changed: `3d90cf06`
- Source: author §3 Q5 (A); open-consensus-text, Q5 plain A (3d90cf06)

> **Part 4a (J2), the seats an addendum adds**. In AT18's and AT21's commands, for each seat `@<s>` the addendum run adds (its seats above the live chain's highest card seat, §5d), ascending, after part 4: "`--keys @<s>=KEY --word1 @<s>=WORD1`", KEY that seat's key at round 0 (in AT18 the key the addendum run was given for it; in AT21 (2) the new seed's key at seat `@<s>`'s path at round 0) and WORD1 its seed's first word (for a seat a new root fills, the first word of the root's child for it). So the design note's AT21 (2) "…" item "the new person's seat's `--keys @<s>=KEY`" is printed here, not in "…".

### W16 — One backtick pair per whole command (item 8)

- Prints: AT18 line 4; AT21 option (1) and option (2) commands
- SPEC: L21829-21836; last changed: `3d90cf06`
- Source: open-consensus-text #5; open-consensus-ratify §6 (item 8; applied in 3d90cf06)

> a whole command that a §5e row prints (AT18's line 4, AT21's option (1) and option (2) commands) prints inside one backtick pair, opening before `mr` and closing after its last part (after part 7's "…" when that part prints), its parts joined by one space and no part in its own backticks; a hot flag printed outside a whole command (AT18's line 3; §5d's AT80, AT81 and AT83) keeps its own pair. J3's AT47 follows this item.

### W17 — Option (1) command: `--network` and `--root-letters`

- Prints: AT21 option (1) command
- SPEC: L22138-22141; last changed: `ca57cac9`
- Source: author #8 (option (1)'s command gains `--network` and `--root-letters` parts)

> option (1)'s command gains " `--network <net>`" when the run's network is not main and, when the run was given `--root-letters`, " `--root-letters <list>`", as part 1 and part 1b do


## C. `create --addendum-to` given `--root -` (AT21)

### W18 — AT21 line

- Prints: `create --addendum-to … --root -`: stderr after "mr: ", exit 1, step 7, before any prompt (one line)
- SPEC: L22116-22131; last changed: `4b4cd032`
- Source: author #8 (AT21 in full, with its J2 additions); r1-fold #5, #10, #14; r3-fold #2; r3-q1-fold
- Supersedes: author #8's AT21 line; its consent-flag clause (r3-fold #2) is now W19

> a root makes seeds at its first card only, so root <n> cannot back a new seat here. Either (1), recommended for one person, funds stay where they are: give the new seat an ordinary seed at a free letter (<free letters>), keep its ms1 plate, write it in the journal, and run `mr create --addendum-to <card strings> <chain flags> …` without `--root`; or (2) a new root for the whole set: a room successor (a full move) that replaces every seat root <n> made (<seats>, the hot seat @<h> included when root <n> made its parent) with a new root's children, gives every other seat a new round, and sweeps every shape: new seeds and plates for each holder of those seats, a new key export for every other holder: make the new root with letters <letters> and <L+>, then run " followed by the command (a room successor in its new-root form, <R> = <seats>), then ", <file> holding every shape of this set's chain (the predecessor's and each addendum's, in card seats) with the new person's seat added as seat @<s>, filled by the new root's child at <L+>; a room successor takes every shape from <file>, and one left out is dropped

### W19 — Consent-flag clause (AT21 option (2); AT18 line 4, slots form and 8-shapes form)

- Prints: end of the `<file>` sentence in AT21's line, in AT18's line 4 (slots form) and in AT18's line 4 (8-shapes form); in AT21 with the hot source line, the clause is followed by "; " and H-S's new-root source line; in AT18 by "."
- SPEC: L22131-22136; also printed at L22383, L22392; last changed: `d0a6d47f`
- Source: r3-q1-fold, New user-visible wording (option D, d0a6d47f)
- Supersedes: r3-fold #2 (" (… also takes every consent flag, such as `--hot-cold-seed`, that a card of this set was made with or that this addendum's shapes need)")

> (… also takes every consent flag, such as `--hot-cold-seed`, that this run was given or that a card of this set was made with, as its kit notes list them; the successor holds every shape on one card and checks them together, so it may still refuse, naming a flag and why, before anything is made: add the flag if you accept it, and run the command again)

### W20 — AT21, `<seats>` empty

- Prints: AT21 line, the parenthesis after "replaces every seat root <n> made"
- SPEC: L22153; last changed: `3d90cf06`
- Source: open-consensus-text #2

> reads "(none is left on this set's live cards)"

### W21 — AT21, no seat for a new root

- Prints: AT21 line: the text after option (1)'s command, in place of option (2)
- SPEC: L22157-22160; last changed: `e278e217`
- Source: r1-fold #10 (r1 I5); r2-fold #9 (r2 I4: condition "In a run given `--root-letters`")
- Supersedes: r1-fold #10's text, as conditioned by r2-fold #9

> option (2) is not printed: the text after option (1)'s command reads ". A new root would make no seed here: a root makes only the creator's and the heirs' seeds"

### W22 — AT21, letters list and added-seat clause

- Prints: AT21 line: "make the new root with letters <letters> and <L+>" and the `<file>` clause's added-seat words
- SPEC: L22172-22183; last changed: `ca57cac9`
- Source: author #8 (its Q5 bullets: "with letters <letters> and <L+>", "filled by an ordinary seed at <L+>", "the new people's seats added as seats <list>"); open-consensus-text, Q5 plain A

> "<letters> and <L+>" prints as one list: the letters of <R> but `@<h>`, in seat order, then the letter of each added seat the new root fills, joined as a list ("make the new root with letters E and F" for one root-made seat taking E and one added heir's seat taking F; "with letters E" when the added seat is a co-signer's). In the <file> clause, `@<s>` and <L+> are the first added seat and its new letter, and "filled by the new root's child at <L+>" reads "filled by an ordinary seed at <L+>" for a seat the new root does not fill; with several added seats the clause reads "with the new people's seats added as seats <list>, each filled as part 4a gives it"; with none, the words " with the new person's seat added as seat @<s>, filled by the new root's child at <L+>" are left out.

### W23 — AT21, letters short

- Prints: AT21 line: the part after "a new key export for every other holder:" when the letters step gives too few letters
- SPEC: L22190-22193; last changed: `ca57cac9`
- Source: (not in a fold report)

> replaced by AT17 with "for <what>" in place of "for seat @<i>", <what> listing, joined by "and": "seat @<i>" for each seat of <R> the step could not give a letter, in seat order, and "the new person's seat @<s>" for each added seat it could not.

### W24 — AT21, without `--root-letters`

- Prints: `create --addendum-to … --root -` given no `--root-letters`: option (2) of AT21
- SPEC: L22195-22202; last changed: `e278e217`
- Source: author #9 (new, Q1); r1-fold #9; r2-fold #10 (r2 I4)
- Supersedes: author #9's text, as reworded by r1-fold #9 (r1 I4) and r2-fold #10 (r2 I4)

> "(2) a new root for the whole set: a room successor (a full move) that replaces every seat root <n> made with a new root's children, gives every other seat a new round, and sweeps every shape: run this command again with `--root-letters <L>,<L>…`, the letters from every line \"root … made letters …\" in the kit notes of this set's cards (the first card's, and each successor's made with `--root -`), and it prints that successor's command", and nothing follows it (this form prints whatever the added seats' roles are)


## D. `create --supersedes --root -` keeping a root-made seat (AT22)

### W25 — AT22

- Prints: `create --supersedes … --root -`: stderr after "mr: ", exit 1, step 8, before any prompt
- SPEC: L22216-22221; last changed: `e86d6771`
- Source: author #10; r1-fold #3 (r1 C1)

> A new root cannot back seats <kept seats>: they come from your old root's words. Giving <replaced seats> a new root would leave you two root plates to guard, each backing part of the set. Give <replaced seats> an ordinary seed with its own plate, or replace every seat your old root made (<all root seats>, the hot seat included when your old root made its parent) to have one new root back them all"

### W26 — AT22 fills: `<all root seats>`, `<kept seats>`, `<replaced seats>`

- Prints: AT22 line
- SPEC: L22222-22233; last changed: `92025f32`
- Source: r1-open-fold W1 (owner 2026-10-14, r1 open Q1 A)
- Supersedes: r1-fold #4 (<replaced seats>, r1 I13 (b))

> <all root seats> is every root-made seat, ascending; <kept seats> those of them the successor keeps (on its shapes or below its highest card seat, and not in `--replace`, or in `--replace` as a privacy replacement, or, for `@<h>`, whose `@<p>` keeps its seed); <replaced seats> the seats this run may give the new root's children (review r1 I13 (b); owner 2026-10-14, r1 open Q1 A): each `--replace` seat but `@<h>` that is a seed replacement (§5d *Which replacement `create` read*: its letter on this card is not its old one) and each seat the run adds, each whose letter on this card a `creator` or `heir` role of the run lists, ascending (a privacy replacement, `@<h>`, and a seat whose letter only a `cosigner` role or no role lists are never in it); each joined as a list.

### W27 — AT22, empty form

- Prints: AT22 when `<replaced seats>` is empty
- SPEC: L22236-22244; last changed: `92025f32`
- Source: r1-open-fold W2 (owner 2026-10-14, r1 open Q1 A)
- Supersedes: the empty form r1-fold left open as Q1 options (A) to (C)

> AT22 reads instead: "A new root cannot back seats <kept seats>: they come from your old root's words, and this run gives the new root no seat (a seat replaced at its old letter keeps its seed; a co-signer's seat takes no root child). Leave out `--root -` and `--root-first-card`, or replace every seat your old root made (<all root seats>, the hot seat included when your old root made its parent) at a new letter each to have one new root back them all", its fills and its hot clause as above (`--root-first-card` without `--root -` is an argument parser conflict, so both flags are named).


## E. The move check (T21), AT27, AT20, AT29, AT31, the rehearsal line

### W28 — AT28

- Prints: `create --addendum-to` / `create --supersedes` given `--root-letters`: stdout, right before the order of an addition or of a successor
- SPEC: L22254-22262; last changed: `92025f32`
- Source: r1-open-fold W4 (owner 2026-10-14, r1 open Q2 A)
- Supersedes: author #16 and r1-fold #7 (r1 I3)

> "before you engrave this card or deposit anything: with each root plate of this set that made any of letters <kept root letters> out in turn (the lines \"root … made letters …\" in the kit notes of the first card and of each successor made with `--root -` say which root made which), run `mr child --check --network <net> <new card strings> <chain cards>` once per such plate, typing that plate at its prompt; each run must pass. If a run fails, a key was exported with a passphrase or from another seed: export it again with none and run `create` again. Then put each root plate back"

### W29 — AT28 fills: `<kept root letters>`, `<new card strings>`, `<chain cards>`, `<net>`

- Prints: AT28 line
- SPEC: L22262-22270; last changed: `92025f32`
- Source: r1-open-fold W5 (r1 open Q2 A; r1 I3)

> <kept root letters> is every letter of `--root-letters` that a seat of the new card has (a kept root-made seat's letter; a seed replacement's new letter is fresh, so never one of them), in capitals, each once, ascending, joined as a list; it is never empty when AT28 prints; with one letter, "any of letters <L>" reads "letter <L>". A root plate of this set none of whose letters is among them is not named: `mr child --check` with it would check no seat and exit 1 (AT27), so AT28 never names a run that fails as printed

### W30 — AT29

- Prints: `create` stdout, the line after AT76 for each kept root-made seat that is an heir's seat or is `@<p>` (also in AT18 line 2)
- SPEC: L22291-22295; last changed: `ca57cac9`
- Source: author #17 (with `mr child --network <net> --letters <L>`, r8 I-6); trigger changed by r1-open-fold W6 (92025f32)

> "seat @<i> (letter <L>) is root-made and on no signer of yours: get its key at <path> in one of two ways: take the root plate out, run `mr child --network <net> --letters <L>`, load the words on a signer at this sitting with no passphrase, export the key, and wipe that signer; or ask its holder to export it from their own plate"

### W31 — Successor's root rehearsal line

- Prints: `create --supersedes` without `--root -`, given `--root-letters`: last line of the kit notes of each creator kit
- SPEC: L22303-22314; last changed: `92025f32`
- Source: author #21; r1-fold #8 (r1 I3); r1-open-fold W7
- Supersedes: author #21's text and r1-fold #8's, as reworded by r1-open-fold W7 (r1 open Q2 A)

> "rehearse yearly, on the offline computer: `mr child --check --network <net> MR1_CARD`, typing in turn each root plate of this set that made any of letters <kept root letters> (the lines \"root … made letters …\" in the kit notes of the first card and of each successor made with `--root -` say which root made which; one run per plate, each its ms1 string at the prompt and that root's passphrase from memory, none if it has none), each run must exit 0 (it prints no words); a letter this card replaced prints \"letter <L>: replaced on this card\". If a run fails, or you cannot recall a passphrase: keep every signer, wipe none of them and deposit nothing more to this card's shapes; <the procedure pointer \"Rehearsing the root\">. Then wipe the offline computer: <the wipe line>"

### W32 — AT27 (`mr child --check` on a successor or an addendum)

- Prints: `mr child --check`: "letter <L>: replaced on this card" in place of T17's line; exit rule
- SPEC: L22322-22330; last changed: `3d90cf06`
- Source: author #15; open-consensus-text #6 (consensus N1: also on an addendum; applied in 3d90cf06)

> When the positional card is a successor (its successor flag set, §3), or an addendum (its addendum flag set: an addendum repeats every seat of its parent, so a mask letter on none of its seats was replaced by a successor of its chain), a letter of the root's mask (or of `--letters`) that no seat of the card has prints "letter <L>: replaced on this card" in place of T17's "letter <L> is on no seat of this card", and it is neither failed nor checked. The exit code stays §7's rule: 0 when no letter failed and at least one letter was checked and matched; so a successor on which every mask letter was replaced exits 1 (nothing checked), with no further line.

### W33 — AT20 (`mr child --letters` outside the mask)

- Prints: `mr child --letters`: usage refusal, exit 2, before any passphrase prompt
- SPEC: L22336-22342; last changed: `ca57cac9`
- Source: author #7

> "this root's mask does not list <L>: this root makes only letters <list>, fixed in its words. For a new person, make an ordinary seed at a letter no card of this set uses (choose word 1 from that letter's words, and dice or pills for the rest), keep its ms1 plate, write it in the journal, and add it with `mr create --addendum-to`", <list> the mask's letters, ascending, joined as a list.

### W34 — AT31

- Prints: every `--root` run's creator kit notes (first card; new-root successor), right after the later-card line
- SPEC: L22347-22349; last changed: `ca57cac9`
- Source: author #18

> "later cards of this set keep fingerprints: `mr child` checks nothing without them, and the move check (T21) cannot pass"


## F. `create --addendum-to`: no room (AT18)

### W35 — AT18 line 1, after AT18's first sentence

- Prints: `create --addendum-to` stderr, exit 1, step 7
- SPEC: L22359-22365; last changed: `ca57cac9`
- Source: author #2

> Room is the spare slots kept at the first card so that a later shape's addresses never collide with an earlier one's. You do not need a new wallet: a room successor keeps your seeds, ms1 plates, root plate and letters, and gives every seat a new round, so new keys, new addresses and new mk1 plates, with fresh room; the funds are swept into it and each signer registers the new card. First each holder exports their seat's key at its new path:"

### W36 — AT18 line 3 (hot line)

- Prints: AT18, on a card with a hot seat (also AT21's "Hot seat not in <seats>" case)
- SPEC: L22373-22375; last changed: `ca57cac9`
- Source: author #3

> "seat @<h> is the hot seat: the successor derives its key at the new round from the same child, <P>/<len>/<j>: give `--hot-child <P>:<len>`, " followed by H-R's source line (§5d).

### W37 — AT18 line 4, slots form

- Prints: AT18, after "Then run " and the composed command (without the consent-flag clause, which is the clause entry above)
- SPEC: L22379-22383; last changed: `4b4cd032`
- Source: author #4 (r8 I-2 (3)); r3-fold #2; r3-q1-fold
- Supersedes: author #4's line 4 with r3-fold #2's clause (now W19)

> , <file> holding every shape of this set's chain (the predecessor's and each addendum's, in card seats) and the shapes this addendum was to add; a room successor takes every shape from <file>, and one left out is dropped

### W38 — AT18 line 4, 8-shapes form

- Prints: AT18, after "Then run " and the composed command, when the chain has 8 shapes or the addendum would pass 8 (without the consent-flag clause)
- SPEC: L22388-22392; last changed: `d0a6d47f`
- Source: author #5 (new); r3-fold #2; r3-q1-fold
- Supersedes: author #5's line 4 with r3-fold #2's clause (now W19)

> , <file> holding at most 8 shapes, in card seats: the shapes of this set's chain you keep (the predecessor's and each addendum's) and the shapes this addendum was to add; a room successor takes every shape from <file>, and one left out is dropped

### W39 — AT18 line 5

- Prints: AT18, last line
- SPEC: L22398-22400; last changed: `ca57cac9`
- Source: author #6

> "Or start a new seed set with new seeds, giving every card of this set as `--sibling`. Never make a new first card from these seeds at round 0: it repeats this set's keys"


## G. Letters run out (AT17)

### W40 — AT17, way out

- Prints: wherever `create` prints AT17's first sentence ("for seat @<i>", "for the hot seat's new parent seed", "for <what>"): continues on the same line
- SPEC: L22411-22413; last changed: `ca57cac9`
- Source: author #1

> " The way out is a new seed set: see `mr procedure a-new-set-when-letters-run-out`. Never make it at round 0 from these seeds: that repeats this set's keys"


## H. Day-0 checks, kit notes and closing lines on a later card

### W41 — Heir plate check on a later card

- Prints: `create --addendum-to` / `create --supersedes` stdout, closing checklist, right after the order of an addition or of a successor (after AT14 on a successor)
- SPEC: L22425-22442; last changed: `e86d6771`
- Source: author #25; r1-fold #11 (r1 I6)
- Supersedes: author #25's text, as extended by r1-fold #11

> **The heir plate check on a later card.** `create --addendum-to` and `create --supersedes` print, on stdout, in the closing checklist, for each seat of the new card whose seed is new on this card (a seat an addendum or a room successor adds, or a seed replacement; never a privacy replacement) and whose letter a role `heir:` lists, one line, right after the order of an addition or of a successor (after AT14 on a successor): "before sealing <name>'s bag: `mr verify MR1_CARD --network <net> --set-id <id> --seeds \"<NAME>_PLATE\" --keys \"<NAME>_BAG_MK1_PLATES\" <chain cards>`", <name> the heir's role name, <NAME> it in capitals, <id> the new card's set id, <chain cards> AT4's, MR1_CARD, <NAME>_PLATE and <NAME>_BAG_MK1_PLATES glossed as §7 `create` *Root mode: day-0 checks* glosses today's heir plate check (the new card's strings; the heir's ms1 plate; that bag's mk1 plates). It is today's heir plate check with <chain cards> added, so an addendum's parent-seat plates pass the stub check (AT10). A new-root successor prints, for each heir seat whose words it printed, today's line with <chain cards> added, in today's place, in place of this line; any other heir seat whose seed is new gets this line.

### W42 — New-root successor's `mr verify` lines end with `<chain cards>`

- Prints: `create --supersedes … --root -`: T20's `verify` lines and the heir plate checks
- SPEC: L21901-21904; last changed: `e86d6771`
- Source: r1-fold #12 (r1 I7)

> each `mr verify` line it prints (T20's and the heir plate checks) ending with <chain cards> (AT4's), so a kept seat's plate passes the stub check across a chain)

### W43 — AT32

- Prints: `create --addendum-to`: last line on stdout
- SPEC: L22443-22444; last changed: `ca57cac9`
- Source: author #19 (O30 = B form)

> "next: put this card in every kit; see `mr procedure adding-a-person-addendum`"

### W44 — Later-card kit line (reworded) and AT31 pointer

- Prints: §7 `create` kit notes (creator kit of every `--root` run): the one later-card line
- SPEC: L25169-25176; last changed: `3d90cf06`
- Source: author #20 (with AT31 after it, #18)

> "later cards are addenda or successors, with ordinary seeds; root-made seeds stay ordinary seeds given by their words (`mr child` on the offline computer prints them from the root plate: <the procedure pointer "Restoring from the root plate">) or their keys; give `create` `--root-letters <list>` on every later card of this set", <list> every mask letter of every root of this run, ascending, comma-separated; then AT31 (§5e).


## I. `mr procedure` and `mr --help`: J2's pages

### W45 — Procedure list: titles and order

- Prints: `mr procedure` (list) and `mr --help`
- SPEC: L22450-22455; last changed: `ca57cac9`
- Source: author #27 to #29 (page titles)

> `mr procedure` lists, after "The journal", in this order, "Adding a person (addendum)", "Replacing a seat" and "A new set when letters run out"; their names, by §5d's rule, are `adding-a-person-addendum`, `replacing-a-seat` and `a-new-set-when-letters-run-out`. `mr --help` prints them after "The journal", in the same order.

### W46 — Page "Adding a person (addendum)", paragraph 1

- Prints: `mr procedure adding-a-person-addendum`
- SPEC: L22460-22466; last changed: `ca57cac9`
- Source: author #27 (AT58, `mr verify MR1_CARD --network NET --digest DIGEST`)

> "Adding a person: the new person gets an ordinary seed at a free letter and its own ms1 plate, and the addendum card goes into every kit: one per holder of a letter on the card, and a new kit for the new person. For each kit: mail or hand over the card and plates, have the holder run `mr verify MR1_CARD --network NET --digest DIGEST` and tell you it passed, and write both in the journal. Give `--kits-updated` only after every holder has confirmed."

### W47 — Page "Adding a person (addendum)", paragraph 2 (steps 1 to 4)

- Prints: `mr procedure adding-a-person-addendum`
- SPEC: L22467-22481; last changed: `e86d6771`
- Source: author #27 (steps, new); open-consensus-text #3 (Q1: `--root-letters` in step 3); r1-fold #9, #15 (r1 I4, I12)
- Supersedes: author #27's steps paragraph, as extended by open-consensus-text #3 and reworded by r1-fold #9 and #15

> "1. Make the new person's seed at a free letter: choose word 1 from a free letter's words, and dice or pills for the rest (`mr create --addendum-to` lists the free letters when it refuses a used one), and engrave its ms1 plate. 2. Export the new seed's key at the seat's path: run `mr create --addendum-to` without it, and it prints the path. 3. Run `mr create --addendum-to` with every other card of this set as `--card`, and `--no-other-addenda` when none of them is an addendum of the live card, the new person in a role and, if a root made any seed of this set, `--root-letters` with the letters from every line \"root … made letters …\" in the kit notes of this set's cards (the first card's, and each successor's made with `--root -`): `create` then prints the root's move check, which runs before the card is engraved. 4. Follow the order of an addition that `create` prints; if the new person is an heir, run the heir plate check it prints before sealing the bag."

### W48 — Page "Adding a person (addendum)", paragraph 3

- Prints: `mr procedure adding-a-person-addendum`
- SPEC: L22482-22487; last changed: `3d90cf06`
- Source: author #27 (AT59, Q2); open-consensus-text #4 (Q2, merged no-`mr` text)
- Supersedes: author #27's AT59 paragraph (Q2), replaced by open-consensus-text #4

> "Call each holder. They read the first 8 characters of the digest on the first \"card digest: \" line that `mr verify MR1_CARD --network NET --digest DIGEST` prints, and you compare them with the journal; a holder without `mr` reads instead the last 8 characters of the card's first string, and you compare them with the same characters of your own copy of the card. Then write \"confirmed\"."

### W49 — Page "Adding a person (addendum)", paragraph 4 (glosses and journal)

- Prints: `mr procedure adding-a-person-addendum`
- SPEC: L22488-22494; last changed: `ca57cac9`
- Source: author #27 (journal paragraph, Q8)

> "MR1_CARD is the addendum's strings, NET the network your kit notes name, and DIGEST the addendum's card digest, which `create` printed. In the journal write: the new seed made (its letter, never its words); its ms1 plate and each mk1 plate engraved; \"mailed DIGEST_8 to HOLDER, DATE\" for each card you send; \"confirmed DIGEST_8 by HOLDER, DATE\" for each holder whose check passed; and the day every kit holds the card."

### W50 — Page "Replacing a seat", paragraph 1

- Prints: `mr procedure replacing-a-seat`
- SPEC: L22497-22510; last changed: `e86d6771`
- Source: author #28 (AT78, Q7, r2 M-H); open-consensus-text (Q7)

> "Replacing a seat: the seat keeps its number and gets a new round; a new seed also gets a fresh letter (choose word 1 from a free letter's words; `mr create` lists them when it refuses a used one). Each changed seat's key must be exported at its new path before the card is made: run `mr create --supersedes` once without those keys, with everything else the command takes, and it prints for each one \"seat @<i> (letter <L>): export its key at <path>\". Export each key there, from a clean signer holding its seed (never one that was at a theft's scene), and run the command again with each as `--keys @I=KEY`, I the seat's number; `mr` never derives a cold seat's key from words. Name each replaced seat's seed: a new seed by the seed in `--seeds` or its word 1 as `--word1 @I=WORD1`, the same seed (privacy only) by `--word1 @I=` its own word 1; `create` says whether it read a privacy or a seed replacement."

### W51 — Page "Replacing a seat", paragraph 2

- Prints: `mr procedure replacing-a-seat`
- SPEC: L22511-22515; last changed: `ca57cac9`
- Source: author #28 (AT62)

> "A signer that makes its own words: check word 1 against the free letters `create` lists, and generate again if it falls in a used letter's words (about U times in 16, with U letters used). A signer you type words into: choose word 1 from a free letter's words. If you skip this, nothing is lost: `create` refuses a used letter."

### W52 — Page "Replacing a seat", paragraph 3

- Prints: `mr procedure replacing-a-seat`
- SPEC: L22516-22524; last changed: `e86d6771`
- Source: author #28 (paragraph on `--replace`, `--root-letters`, order and heir check, new); open-consensus-text #3; r1-fold #9, #17 (r1 I4, I15)
- Supersedes: author #28's paragraph, as reworded by r1-fold #9 and #17

> "Give `--replace @I` for each seat to replace, I the seat's number; several at once are allowed. If a root made any seed of this set, give `--root-letters` with the letters from every line \"root … made letters …\" in the kit notes of this set's cards (the first card's, and each successor's made with `--root -`): `create` then prints the root's move check, which runs before the card is engraved. A new root may back the new seeds only when every seat your old root made is replaced. Follow the order of a successor that `create` prints; for each replaced heir seat, run the heir plate check it prints before sealing the bag."

### W53 — Page "Replacing a seat", paragraph 4 (journal)

- Prints: `mr procedure replacing-a-seat`
- SPEC: L22525-22527; last changed: `ca57cac9`
- Source: author #28 (journal paragraph, Q8)

> "In the journal write: each new seed made (its letter, never its words); each ms1 and mk1 plate engraved; the successor made; each kit updated; each sweep done."

### W54 — Page "A new set when letters run out", paragraph 1

- Prints: `mr procedure a-new-set-when-letters-run-out`
- SPEC: L22529-22532; last changed: `ca57cac9`
- Source: author #29 (O28 = B)

> "A set has 16 letters, A to P, and a letter stays used while its plates are kept, retired seats included. When none is free, `create` refuses a new or replaced seat's seed, and the way out is a new seed set: a new first card, not a successor."

### W55 — Page "A new set when letters run out", paragraph 2

- Prints: `mr procedure a-new-set-when-letters-run-out`
- SPEC: L22533-22542; last changed: `e86d6771`
- Source: author #29; r1-fold #17 (r1 I15: `@J`, "J that seat's number and R that round")
- Supersedes: author #29's second paragraph, as reworded by r1-fold #17

> "Which seeds carry: a seed never compromised may fill a seat of the new set, keeping its letter, on a round above every round its letter has on any card of this set (`mr decode` prints each card's seats and rounds): give that seat `--round @J=R`, J that seat's number and R that round, and its key exported at the path `create` prints for it. A compromised seed never carries: its seat gets a new seed. New seeds take any letter free in the new set; a letter a retired seed of this set used may come back, and `create` warns of it. A seed a root made carries only as an ordinary seed, given by its key: never give the old root to `create`."

### W56 — Page "A new set when letters run out", paragraph 3 (the command)

- Prints: `mr procedure a-new-set-when-letters-run-out`
- SPEC: L22543-22552; last changed: `e86d6771`
- Source: author #29 (the runnable command); r1-fold #17 (r1 I15)
- Supersedes: author #29's command paragraph, as reworded by r1-fold #17

> "Run `mr create --network NET --shapes FILE --seat-map MAP --round @J=R --keys @J=KEY --role NAME=ROLE:LETTERS --sibling OLD_CARD --height H --time T`, MAP each seat's letter in seat order, J a seat's number, with one `--round` for each carried seed's seat, one `--keys` for each seat, one `--role` for each holder and one `--sibling` for every card of this set, retired cards included: the collision test then refuses any key this set used. Never answer `--no-other-cards-on-these-paths` here, and never make the new set at round 0 from this set's seeds: that repeats this set's keys."

### W57 — Page "A new set when letters run out", paragraph 4

- Prints: `mr procedure a-new-set-when-letters-run-out`
- SPEC: L22553-22558; last changed: `ca57cac9`
- Source: author #29

> "Then follow the order of a move that `create` prints: sweep every shape of this set into the new set, and keep this set's cards and plates, labelled as the order says, until `mr export` with every card of this set finds nothing. In the journal write: the new set made, each new seed made (its letter, never its words), each kit updated, each sweep done."


## J. Fold I texts J2 rewords in place (procedures, `mr --help`, kit notes)

### W58 — Root plate paragraph (procedures; first card's kit notes)

- Prints: procedures' root plate paragraph (RPI), the first card's root-plate note
- SPEC: L19698-19701; last changed: `ca57cac9`
- Source: author #30

> (a re-run at that sitting is the same first card, which `create` asks you to confirm with `--root-first-card`; a later card takes no root but a new one, on a successor that replaces every seat the old root made)

### W59 — "Later cards" paragraph (procedures)

- Prints: procedures' "Later cards" paragraph (RPI)
- SPEC: L19818-19823; last changed: `ca57cac9`
- Source: author #31

> **Later cards** are addenda or successors, with ordinary seeds (`mr procedure adding-a-person-addendum`, `mr procedure replacing-a-seat`); give `create` `--root-letters` with your root letters on each. Root-made seeds are then ordinary seeds, given by their words (steps 1 to 2) or by their keys; wipe as step 5 once the words are used. Loss and theft are a later version of `mr`'s.

### W60 — *Order of the sitting*, step (5)

- Prints: §5c *Root mode*, order of the sitting (the plate-engraving procedure text)
- SPEC: L14734-14735; last changed: `e86d6771`
- Source: r1-fold #13 (r1 I8, *Texts J2 amends*)

> (5) on the offline computer, `create --root - --root-first-card --keys …`, the root typed at its prompt;

### W61 — "The first sitting", step 5

- Prints: `mr procedure the-first-sitting`, step 5
- SPEC: L19327-19328; last changed: `e86d6771`
- Source: r1-fold #13 (r1 I8)

> `mr create … --network NET --root - --root-first-card --keys @0=… --role … --seat-map … > report.txt`

### W62 — "The first sitting", worked example

- Prints: `mr procedure the-first-sitting`, worked example
- SPEC: L19395-19399; last changed: `e86d6771`
- Source: r1-fold #13 (r1 I8)

> `mr create "wsh(or_d(pk(@0),and_v(v:pkh(@1),older(52560))))" --network mainnet --root - --root-first-card --keys @0=REC_B @1=REC_D --role alice=creator:B,D --role bob=heir:D --seat-map B,D > report.txt`


## Fold-report items that are rules, not printed text (not listed above)

- r1-fold #1 (*A new root at a successor* bullet), #2 (AT22's place), #5 (AT21's place), #6 (AT80 deferral), #14 (option (1)'s "…" bullet and option (2)'s "…" sentence), #17's page tokens are in W55 and W56.
- r1-open-fold W3 (AT28's trigger), W6 (AT29's trigger).
- r2-fold #1 to #4 (usage-check rules and Build impact (2)), #5 to #8 (TRACE rows and fixture).
- r3-fold #1 (item 9, *What "…" stands for*), #3 (AT80's deferral test, `--replace @<p>` a seed replacement); r3-q1-fold: item 9 as rewritten.
- open-consensus-text #7 (Q3 = B only; not applied).
- author #8's hot-clause and several-seats rules are in W18 and W22; author #12's owner pick is not recorded in any fold report.
