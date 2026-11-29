# Fold J, slice J2: the nine J2-OPEN questions, architect (Fable)

Worktree `mr-fold-j2`, branch `spec/fold-j2`, head `c99c7f17`. Read only;
nothing edited, nothing committed. Independent of the Opus architect.
Spec lines are `design/SPEC_refugium_mr1.md` at this head; design note
lines are `design/DESIGN_fold_J.md`. "The test" below is the likelihood
test of `coordinator/RULES.md`.

What I machine-settled: `cargo run --locked -q -p mr-cli -- create
--help` on this branch shows `--room`, `--shapes`, `--seat-map`,
`--word1`, `--round`, `--sibling`, `--sibling-keys`, `--same-seed` and
no `--addendum-to`, `--supersedes`, `--card`, `--replace`,
`--root-first-card` or `--root-letters` (J1 is not built, so every J1
and J2 command below is checked against spec text, not the binary).
`crates/mr-codec/src/error.rs:687` prints today's rehearsal line with
the whole `mr child --check …` command in ONE backtick pair: backticks
are printed literally by `mr`, one pair per command.

---

## Q1. The input naming root-made seats: `create --root-letters`

**Pick: A, sharpened** (a letter no card given carries is refused, as
the frozen note's own AT87 does for `mr lost-or-stolen`; and the
empty-<seats> case of AT21 is defined). No J1 change.

**R-Q1 reading, confirmed.** The binding rule (note L129-134) says
"every wire bit is decided in J1. If J2 or J3 finds that it needs a
bit, a field or a flag meaning that J1 did not define, work stops".
"Flag" there is the §3 card flags ("card flags 8 bits: horizon(0),
successor(1), addendum(2) …", spec L10801-10802). The same note assigns
to J2 a new CLI flag, `--root-first-card` (topic row 7, L148; §3.3
L1112-1116, AT23/AT24), names `--root-letters` as O31's candidate "for
the J2 spec" (L1924-1931) and gives `--seat-map` to a successor
(FOLLOWUPS `mr-fold-j-successor-root-seat-map`). So a CLI flag is
admitted; a card bit is not. `--root-letters` writes nothing to the
card (§5e L21712-21714 "No wire bit changes"). Settled.

**User moment.** Alice holds first card RN (root FX1 made B and D;
Bob's heir seat @1 is D) and her kit notes, whose later-card line ends
"give `create` `--root-letters B,D` on every later card of this set"
(§7 `create`, L24879-24887). A year on she replaces Bob's seat with an
ordinary seed H:

`mr create --network testnet --supersedes RN --no-other-addenda --replace @1 --word1 @1=H1 --keys @0=FX1.B0r0 @1=H1r1 --role alice=creator:B --role bob=heir:H --root-letters B,D --no-other-cards-on-these-paths`

- A: exit 0; AT28 prints before the order ("with the root plate out,
  run `mr child --check --network testnet <RS's strings> --card <RN's
  strings>`"); her kit's last line is the rehearsal line naming "the
  root that made letters B and D".
- B (no flag): the same run prints a conditional AT28 ("if a root made
  any seed of this set …") on EVERY later card of every set, root or
  not; and `--supersedes --root -` can never run O22's check, so a
  successor keeping root seat @0 beside a new root is admitted. O22 is
  a ruling with "no override" (note L1097-1107). B contradicts the
  frozen note: inadmissible.
- C (flag only with `--supersedes --root -`): AT29 and the rehearsal
  line, which need root-made seats, lose their input on every other
  later card, and the conditional AT28 of B returns. Half of A at the
  same typing cost.

What ELSE she does: (i) forgets `--root-letters`: no AT28, no
rehearsal line; the card is right (fingerprints are pinned by chain
check 6 on an addendum and by *A kept seat's key* on a successor, spec
L20371-20380). Classified **default**, silence; the kit line and AT31
are the reminder, and `mr` cannot tell a root set from any other
(F3:142, note L1156). (ii) **Mistypes a letter**: `--root-letters E`
for B on `--supersedes … --root -`. Author's text: "A letter … that no
card seat of the live chain has names no seat; it is not refused"
(L21803-21805). Then no seat is root-made, O22 passes vacuously, and
the card is made with the OLD root's seat @0 kept beside a new root:
exactly the state O22 refuses, made silently. The test: (1) fails open,
so not Minor; it is the wrong-state result the owner ruled against,
**Important**. The frozen note already refuses this for the J3 verb:
AT87, "a letter in `--root-letters` that no seat of the cards given
carries is refused: it is a mistyped copy" (L1478, §7.2 L1857). Mirror
it. The author's reason for not refusing (a root letter an earlier
successor replaced) survives: that letter is on the retired card,
which the run may be given with `--card`.

**Replacement spec text** (§5e *Root-made seats*, L21802-21805; replace
"A letter of `--root-letters` that no card seat of the live chain has
names no seat; it is not refused (a root letter whose seat an earlier
successor already replaced)." with):

> A letter of `--root-letters` that no seat of any card given to the run
> (`--addendum-to`, `--supersedes`, `--card`, `--sibling`, retired cards
> included) carries is refused, exit 1, at the end of step 6 of *What
> `create` checks* (**AT87's `create` form**): "`--root-letters`: letter
> <L> fills no seat of the cards given (their letters: <list>); drop it,
> or give the card that has it with `--card`; copy the letters again from
> the line \"root … made letters …\" in your first card's kit notes",
> <list> every letter the cards given name, ascending, joined as a list;
> of several such letters, the first in `--root-letters`' order. A root
> letter whose seat an earlier successor replaced names a seat only of
> that retired card: give it with `--card`, or drop the letter. A letter
> that names a seat only of a retired card given makes no live seat
> root-made.

Add to *AT21*, after the "<seats> is every root-made seat" bullet
(L21957-21958):

> - **<seats> empty** (every letter of `--root-letters` names only
>   retired cards' seats): the parenthesis "(<seats>, the hot seat …)"
>   reads "(none is left on this set's live cards)", <R> is empty, part 4
>   prints nothing, and "with letters <letters> and <L+>" is the added
>   seats' letters alone.

Add to *What `create` checks: the J2 steps* (L22289-22313), a bullet
after Step 1:

> - Step 6, both runs: after the chain-wide checks, AT87's `create` form
>   for the first `--root-letters` letter no card given carries.

**TRACE** (replace `fj2_flag_root_letters_values`, L6514; add one row):

> | §5e | L21780 | "letter <L> fills no seat of the cards given (their letters: <list>)" | RN's command with `--root-letters B,D`: exit 2, clap's own conflict text; RA's command with `--root-letters A` and with `--root-letters B,Q`: exit 2, clap's invalid-value text; RA's with `--root-letters b,d,d`: exit 0, the same card as RA; RA's with `--root-letters B,D,K`: exit 1, stderr exactly "mr: `--root-letters`: letter K fills no seat of the cards given (their letters: B, D and G); drop it, or give the card that has it with `--card`; copy the letters again from the line \"root … made letters …\" in your first card's kit notes", nothing read from stdin | P | FJ2 | fj2_flag_root_letters_values | J2-OPEN Q1 |
> | §5e | L21780 | "A root letter whose seat an earlier successor replaced names a seat only of that retired card" | RSA = `mr create --network testnet --addendum-to RS --no-other-addenda --card RN --shapes RA.shapes --word1 @2=G1 --keys @0=FX1.B0r0 @2=G2r0 --role alice=creator:B --role bob=heir:H --role gina=cosigner:G --root-letters B,D --no-other-cards-on-these-paths`: exit 0, AT28 printed with `--card <RS's strings> --card <RN's strings>`; the same without `--card RN`: exit 1, "mr: `--root-letters`: letter D fills no seat of the cards given (their letters: B, G and H); drop it, …" | P | FJ2 | fj2_flag_root_letters_retired_letter | J2-OPEN Q1 |

(RA's letters: RN gives B, D; RA's `--word1 @2=G1` gives G. If Q3 is
ruled B, RSA's "AT28 printed" clause is dropped; the refusal stands.)

---

## Q2. AT59's no-`mr` branch

**Pick: A, sharpened**: drop "the set id on the card's face" and give
the holder without `mr` something they CAN read, the card string
itself. J2-only (the page is J2's; AT69's journal forms are untouched).

**Proof the author's premise holds.** No rule engraves a set id: "The
set id names a set, not an engraving" (L11992); `verify` "re-reads an
engraved card and prints the set id" (L27189). A card's face carries
its codex32 strings (and a label). So the design's branch (note §7.2
L1829) cannot pass as written. Dropping it loses the walk's intent
(J-B4, note L1980-1982: "each holder's confirmation", AT69).

**User moment.** Alice mails the addendum to Carol, who has no `mr`.
Alice calls. Under the author's A the page gives Carol nothing to read;
Alice writes "confirmed" on Carol's word. What ELSE: Alice mailed the
wrong copy (the first card again, or another set's card). Carol's kit
then lacks the addendum; the heir path of its shape is unreachable from
her kit until someone notices (`export` with every card still finds the
funds, so no loss, but a wrong kit: a **warning**-class divergence that
costs one sentence). B (make the journal record what a holder can read)
is unnecessary: Alice holds her own copy of the card and can compare
the string directly, no journal change.

**Replacement spec text** (L22216-22219, the third paragraph of *Adding
a person (addendum)*):

> "Call each holder. They read the first 8 characters of the first
> \"card digest: \" line that `mr verify MR1_CARD --network NET --digest
> DIGEST` prints; a holder without `mr` reads the last 8 characters of
> the card's first string instead, which you compare with your own copy
> of the card. You compare them with the journal, then write
> \"confirmed\"."

**TRACE** (`fj2_proc_page_adding_a_person`, L6548): unchanged in form
("the four paragraphs §5e gives"); add to its Rule: "the third paragraph
holds \"a holder without `mr` reads the last 8 characters of the card's
first string instead\"".

Grade of leaving it as the author wrote it: Minor (fails closed? there
is no tool step; two unusual conditions: a holder without `mr` AND a
wrong card mailed). Either A or A' passes the gate; A' is cheaper than
the harm.

---

## Q3. T21 on an addendum

**Pick: B** (narrow AT28 to successors). Admissible: FOLLOWUPS
`mr-fold-j2-spec-carried` carries r1 N5 as "owner-ruled cost, keep or
narrow" (L3350), so the J2 spec may narrow; O24's text (note
L1148-1151) is otherwise unchanged. If the owner wants the ritual, A as
written is sound; nothing in A is wrong.

**Proof that an addendum's root-made seats cannot carry a bad key.**
`mr child --check` compares the root's children's fingerprints with the
card's Fingerprints entries ("seat @<i> letter <L>: child of this root
at index <n>: matches", L27132-27135; a seat without a fingerprint is
"not checked"). An addendum's entry for a parent seat must equal the
parent's: chain-wide check 6 (L20834-20840) runs "with the new card in
the chain" and refuses a difference (L20846-20849), and a root chain
always has the TLV (T2, L10958; AT30, L21677-21681). The parent's
entries passed T8 at the first card (L27155-27162) or AT28 at a
successor. So AT28 on an addendum re-reads entries already proved, from
a plate that must come out of hiding to do it; the failure AT28 names
("a key was exported with a passphrase or from another seed") is
refused earlier, exit 1, by check 6. Nothing new is checked.

**User moment.** Alice adds Gina (RA). A: `create` prints "before you
engrave this card or deposit anything: with the root plate out, run
`mr child --check …`; it must pass" → a trip to the root plate for a
check that cannot fail. B: no line; the order of an addition prints as
J1 gives it. What ELSE under A: she skips it ("it must pass" is not
checked by `mr`) and now has a habit of skipping AT28, which matters on
a room successor. Under B the only AT28 she ever sees is one that can
fail. Grades: A and B both fail closed (check 6); neither prints a
failing command; A costs a root-plate exposure per addendum. B.

**Replacement spec text** (*The move check T21 on a later card*,
L22023-22027, first sentence):

> When a `create --supersedes` run is given `--root-letters` and the new
> card keeps a root-made seat (one not in `--replace`), it prints on
> stdout, right before the order of a successor (§5d), **AT28**: …

and after "A new-root successor keeps no root-made seat (AT22), so it
prints no AT28" (L22037-22039) add:

> An addendum prints no AT28: its root-made seats are its parent's, whose
> Fingerprints entries chain-wide check 6 holds equal to the parent's
> (refused otherwise), and those passed T8 at the first card or AT28 at
> a successor; the root plate stays put (r1 N5, narrowed).

`--root-letters` help (L21787-21791): "`create` then prints the root's
move check (T21) on a successor, …". The kit line and the page
*Replacing a seat* are unchanged (both say a successor).

**TRACE:** `fj2_t21_at28_addendum` (L6532) becomes: RA: exit 0; no line
of stdout begins "before you engrave this card"; `fj2_t21_at28_addendum_runs`
(L6533) stays as a `child --check` row, renamed
`fj2_child_check_addendum_parent_seats`: `mr child --check --network
testnet <RA's strings> --card <RN's strings>`, stdin FX1: exit 0, the
four lines as written (it pins the "unused parent seat takes the
parent's fingerprint" fixture assumption). `fj2_t21_at28_successor_runs`
unchanged.

---

## Q4. J1 Q8's optional AT74 ending

**Pick: A** (not folded; J1 text unchanged). No J2-only text closes it,
and it does not need closing.

**User moment.** Two overlapping addenda were each made without the
other and each adds a seat. Alice runs `mr verify`: AT74's x < y form
says "… keep both cards, since either may hold funds; a room successor
(`--supersedes … --room`) given every card moves both" (L20787-20790).
She runs a room successor given both: chain check 3 refuses with "…; a
room successor cannot absorb both: start a new seed set, giving every
card of this set as `--sibling`" (L20799-20803). The test: (1) fails
closed with the remedy named; (2) AT74's clause is a sketch, not a
runnable command; (3) two unusual conditions (overlapping addenda AND
both add a seat). **Minor**; file as `deferred-minor` in FOLLOWUPS
`mr-fold-j2-spec-carried`'s disposition, owning phase "the next PR that
edits §5d *Reading a chain*". The spec's item 7 (L21743-21744) stands.

---

## Q5. The seats an addendum adds, in AT18's and AT21 (2)'s command

**Pick: A, sharpened**: part 4a as written; an added seat the new root
does not fill KEEPS the letter the addendum run gave it. The note's
Letters bullet (L471-472, "the new person's seat then takes the next
such letter, <L+>") was written for a root-filled seat; the author found
the co-signer case (T6) that the note did not contemplate.

**User moment.** Alice adds co-signer Gina, who made her own seed at G
(`--word1 @3=G1 --keys @3=G3r0 --role gina=cosigner:G`), and gives
`--root -` by mistake. Author's text: AT21 (2) says "make the new root
with letters E" and the command carries `--seat-map E,C,D,F` with
"filled by an ordinary seed at F": Gina's finished seed and plate at G
are to be discarded for a new one at F, for no reason. The command does
run (an ordinary seed at F is makeable), so not a failing command; but
one unusual condition only (`--root -` on an addendum), the added
co-signer being the common case. Not Minor by the test; a needless
re-make of a seed is a wrong instruction. Sharpen: G is fresh (AT15
checked it in this very run), so the room successor keeps it.

B (leave the added seats in "…") makes AT21 (2) unrunnable for a
root-filled seat whose key and word the user must still supply with no
flag named. C contradicts r8 I-2 (3). A as written is right for the
root-filled seat.

**Replacement spec text** (*AT21*, Letters bullet, L21962-21970, the
sentence "Then each seat the addendum run adds, ascending, takes the
next such letter: a seat whose letter … not among the new root's
letters." becomes):

> Then each seat the addendum run adds, ascending: a seat whose letter
> in the addendum run (from its `--seat-map`, `--seeds` or `--word1`) a
> `creator` or `heir` role lists is filled by the new root's child and
> takes the next such letter, which is among the new root's letters; any
> other added seat (a co-signer's, or one whose letter no role lists)
> gets an ordinary seed, not among the new root's letters: the seed the
> addendum run was given, at the letter the run gave it (the letters step
> above skips that letter), or, when the run names no letter for it, the
> next such letter. In the <file> clause such a seat reads "filled by an
> ordinary seed at <L>", <L> that letter.

(The "<letters> and <L+> prints as one list" sentence stands; "with
letters E" for a kept co-signer seat is its example.)

**TRACE** (`fj2_at21_cosigner_seat_ordinary`, L6521): RBAc: AT21 as
`fj2_at21_text` but "make the new root with letters E, then run", the
command's `--seat-map E,C,D,G`, part 4a "`--keys @3=KEY --word1
@3=WORD1`", and "with the new person's seat added as seat @3, filled by
an ordinary seed at G"; run filled with Gina's own seed (`--keys
@3=G3r0 --word1 @3=G1`, `--role gina=cosigner:G`) and the root
`root_with_letters("E")`: exit 0; `mr decode` gives seats @0 … @3
letters E, C, D, G.

Part 4a's `--word1 @<s>=WORD1` on a root-filled seat is redundant beside
`--seat-map` (a letter source, L21880-21882) but agrees and passes
(L15089-15099); keep it, one rule for every changed seat (§5d "Why
`--word1` is always printed", L21290-21295).

---

## Q6. T10's reach

**Pick: B, sharpened**: drop the `--seeds` arm (unreachable) and the
"seed <m>" filling; keep cards, md1s, `--sibling-keys`, and `--keys`
values at seats this root does not make.

**A cannot work, by moment.** RN's own command is `--keys @0=FX1.B0r0
@1=FX1.D1r0`: root 1's children B and D (TRACE L6417-6422). Read
literally, "a seat's on any card, md1, key or seed given to the run"
(note L1119-1121) compares those keys and refuses every root first
card with "root 1 made seat @0 of key record". T5 (L14683-14687) uses
the same words for the root itself, where they are right; for children
they are not.

**C misses a wrong card.** First card, root {B, D}, co-signer seat @2
letter F; Alice gives `--keys @2=<root's child B at @2's path>` (a
signer loaded crosswise). T20c checks root seats only (L24706-24712);
`--same-seed` guards seeds given in `--seeds`, not keys (L17254). The
card is made with seat @2 saying "letter F, Carol's seed" over a key
that is the root's child: a wrong seat binding, and later every
root-made accounting (`--root-letters`, AT22, `lost-or-stolen`) misses
it. **Important however rare.** B catches it, by fingerprint, at the
seat the root does not make. Row `fj2_t10_key_at_another_roots_seat`
(L6528) is the two-root form of the same case.

**The `--seeds` arm is unreachable.** A `--seeds` seed that is this
root's child has word 1 in its letter's block, a mask letter, and is
refused earlier by the `--seeds`-in-mask refusal (*Root mode: order of
the run*, L25052-25056: "the mask checks (… a `--seeds` letter in a
mask); the chain; T10"). The "seed <m>" form of AT25 can never print; a
row for it cannot run. Drop both.

**Replacement spec text** (*T10*, L21853-21855, third bullet, and
L21862-21864):

> - any `--keys` value that fills a seat of the new card that this root
>   does not make (a seat whose letter is not in this root's mask, or the
>   hot seat), by its record's or plate's fingerprint (`00000000`: by
>   nothing). A `--seeds` seed that is this root's child is refused
>   before T10 by the `--seeds`-in-mask refusal (its word 1 is in a mask
>   letter's block), so T10 compares no seed.

and in AT25's filling delete "and \"seed <m>\" for a `--seeds` seed, <m>
its position in `--seeds` as §5c numbers seeds" and "(on the new card
for a `--keys` value or a seed)" → "(on the new card for a `--keys`
value)"; in the order of matches delete "; then each seed in order".

**TRACE:** rows L6527-6528 unchanged. Add:

> | §5e | L21841 | "A `--seeds` seed that is this root's child is refused before T10" | RN's command with `--seeds "<FX1.B words>"` added: exit 1, stderr holds the `--seeds`-in-mask refusal (§5c) and no line beginning "root 1 made seat" | P | FJ2 | fj2_t10_seed_in_mask_refused_first | J2-OPEN Q6 |

---

## Q7. AT78's `mr lost-or-stolen` clause before J3

**Pick: A.** User moment in a J2 build: Alice reads `mr procedure
replacing-a-seat`, sees "`mr lost-or-stolen` prints them", types `mr
lost-or-stolen`: clap's "unrecognized subcommand", exit 2. Fails closed,
but a printed command that fails as printed: **Important** under the
test; B is out. C loses a true pointer; A's replacement is true today:
AT15 + AT16's list form prints the free letters whenever a used letter
is given (L21143-21160). FOLLOWUPS `mr-fold-j3-spec-carried` already
owes the restoration (L3364-3366). Text as written (L22229-22231).

---

## Q8. The journal's J2 events

**Pick: A.** J1's page *The journal* (L21478-21503) lists "an addendum
is engraved" and "a successor is made" but not "a new seed made" or "a
plate engraved". User moment: after RA, Alice opens `mr procedure
the-journal`, writes "addendum engraved" and the mailed/confirmed lines;
the seed's letter she writes from the *Adding a person* page's last
paragraph (L22220-22225), which AT32 pointed her to. What ELSE: she
never opens the J2 page; her journal lacks the letter. The letter is on
the card (`mr decode`, the seat=letter flag) and in every kit sheet:
documentation only, not worse than nothing. B changes J1 text for a
convenience. A, text as written (L22184-22187). Note the J2 paragraphs
use AT69's forms unchanged, so no journal form is duplicated.

---

## Q9. Where AT29 prints

**Pick: A.** The note's "with the move order" (L1172) is a placement,
not a ruling (AT29's §7.2 row L1799 gives no placement). User moment:
Alice makes the room successor RRm without Bob's key for root-made heir
seat @1 (D). The run refuses with AT76 "seat @1 (letter D): export its
key at m/270028'/1'/33'" and then today's no-key refusal; she needs AT29
NOW ("take the root plate out, run `mr child --network testnet
--letters D` … or ask its holder"). Under B she sees AT29 only after
the run succeeds, which it cannot until that key is given: too late,
every time. C prints it a second time where it reads as a stale
instruction ("get its key …" after the key was given). A; and AT18's
line 2 carries it for the room successor AT18 proposes, so the moment
is covered on both paths. Text as written (L22042-22056). Grade of B:
a printed remedy that cannot reach the user before the refusal it
remedies, Important.

---

## Aside: J1's composed command prints each part in its own backticks

**Confirmed.** §5d *The successor command*, "The command" (L21228-21260)
quotes each part in its own pair ("`mr create --supersedes <card
strings> <chain flags>`", then " `--network <net>`", "`--room 16`" …),
and the author's pinned output follows it: `fj2_at21_text` (TRACE
L6518) prints "run `mr create --addendum-to <RB's strings>
--no-other-addenda` `--network testnet` `--root-letters B` without
`--root`". `mr` prints backticks literally, one pair per command
(`error.rs:687`). Pasted into a shell with its backticks, each pair is a
command substitution: fails as printed. **Important** by the test's
last clause (J1's AT80/81/83 print fragments only, so J1 itself has no
failing whole command; J2 is the first slice that does). **No J1 change
needed**: §5e's convention paragraph (L21712-21718) can say "A whole
command §5e prints (AT18 line 4, AT21's two commands) is printed in one
backtick pair; the parts of §5d *The successor command* are joined by
one space inside it and lose their own backticks", listed as item 8 of
*What J2 changes in §5d*; the rows then pin the output without inner
backticks and drop "with the parts' backticks removed". J3's AT47
follows. The FOLLOWUPS entry's tier `v0.1-nice-to-have` understates it.

---

## Summary

| Q | pick | needs J1 change | confidence |
|---|---|---|---|
| Q1 | A, sharpened: AT87's `create` form refuses a letter no card given carries; <seats>-empty case defined | no | high (flag admitted: certain; refusal: high) |
| Q2 | A, sharpened: the no-`mr` holder reads the card's first string's last 8 characters | no | medium (plain A also passes) |
| Q3 | B: AT28 on successors only (check 6 proves an addendum's root seats) | no | medium-high (owner may keep A as ritual) |
| Q4 | A: not folded; file `deferred-minor` | no | high |
| Q5 | A, sharpened: an ordinary added seat keeps the addendum run's letter | no | high |
| Q6 | B, sharpened: `--keys` at non-root seats; the `--seeds` arm dropped as unreachable | no | high |
| Q7 | A | no | high |
| Q8 | A | no | high |
| Q9 | A | no | high |
| aside | confirmed; Important; fix in §5e's conventions, no J1 change | no | high |
