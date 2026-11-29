# Fold J design note: audit of the deferred Minors and Nits (r1-r7)

Artifact: `design/DESIGN_fold_J.md`, branch `spec/fold-j`, head `4cffc704`
(the design note is unchanged since `867a20c0`; `4cffc704` only adds the
r7 report). Inputs: FOLLOWUPS entries `mr-fold-j-design-r1-deferred-minors`
to `-r6-deferred-minors` (FU:2790-2897), r7's Minors and Nits
(`fold-j-design-r7.md`), reports r1-r7, the r1, r2, r3, r4 (and addendum),
r5 and r6 fold reports, and the coordinator's `status/mr-fold-j-spec.md`.
This is an audit, not a review round. Nothing here is tagged as coming
from a fold, and r7's four Importants are not re-reviewed.

**The owner's question:** "maybe because we have long neglected minors we
have created this problem?"

**Answer: mostly no, with one real exception.**
- Deferred minors foreshadowed 5 of the 16 Criticals and Importants in
  r2-r7: same row, same concept. Their filed fix texts, folded at the
  time, would have prevented none of those findings' funds-at-risk cores.
  At most they would have caught one sub-case (r5 I-2's letter collision).
- The recurring Importants come from each round's own fix text. 14 of 16
  trace to the fold just before them. 12 of 16 sit in the hot-seat cells.
  Several are pre-existing defects that diff-scoped reviews reached late.
- Folding minors fed the loop as much as deferring them. A folded minor
  or nit is in the causal chain of 4 Importants (r2 I-A, r4 I-2, r5 I-1,
  r7 I-3 (a)). It also produced most of r5's Minors.
- The exception: **5 of the 44 deferred items still open are latent
  Importants at this head.** One of them (r4 M-11, generalised) is an
  unrunnable composed command on every `create`-made card, and r7 did not
  raise it. Left deferred, these 5 are the most likely r8 Importants.
  Fold them with r7's four.

## Machine checks run for this audit

- Every open item was checked against the text at `4cffc704`, row by row
  (`sed -n`/`grep` on the AT rows and the §2.1 rule).
  - `grep "keeps the words"` finds nothing: r2 M-C's text is gone.
  - Still present: AT15's "of this set's chain" and its "…: …";
    AT59's "set id on the card's face"; AT18's and AT81's "`--shapes`
    uses @<h>"; and §2.1's "The changed" stray wrap (line 240).
- `mr create --help` at this head lists no option that writes a Pubkeys
  TLV. Keyed cards come only from `upgrade` of a keyed md1
  (SPEC:23742-23748). So every card `create` makes, every successor
  included, is keyless.
- `crates/mr-cli/src/create.rs:1164-1215` (`seat_keys`): with no
  `--keys`, the refusal lists every seat but the hot one. The hot seat's
  `--keys` is optional ("`create` derives" it). SPEC:21699-21712 says
  the same.
- SPEC:14671-14685: a kit that lists the hot parent seed takes no mk1
  plate for the hot seat.
- SPEC:22354-22357: `--accept-typed-letter` is today's consent for a
  `--no-fingerprints` seat that neither a seed nor `--word1` confirms.
- SPEC:16959-16977: §5c's retired-child clause is "at or above that
  index" and covers `--compromised` children.
- Coordinator `status/mr-fold-j-spec.md:99-101` records the owner's
  rulings O28 = B, O29 = A and O30 = B. The design note still lists all
  three as open (§7 intro line 1670, §5.1 line 1612, §7.3).

## Grading rule used

An item is re-graded **Important** when some literal reading of the
current text, or a plausible step a user takes from it, gives one of:
- a wrong card;
- a wrong seat binding;
- a thief's or a departed holder's key on the successor;
- funds left on a card that a text lets the user discard;
- a composed command that the design claims is complete but `create`
  cannot run.

An item stays **Minor** or **Nit** when every reading ends in a refusal
with a remedy the user can follow, or in a coherent, if imperfect, text.

A choice between such readings is not "left to the implementer" while an
FU entry assigns it to the owning spec's author. It is scheduled. This
holds only if the J1 spec brief lists the item; see "Recommendation".

---

## Q1. Every deferred Minor and Nit, re-graded at `4cffc704`

Status: **live**, still in the text; **overtaken**, the text it names is
gone; **no action**, the reviewer said keep, or the owner ruled it. Grade
is now. "Now?" is the Q3 recommendation: **fold**, fold with r7;
**defer**, J1 spec (or the slice spec that owns the text).

| id | one-line summary | status | grade now | now? |
|---|---|---|---|---|
| r1 M1 | AT15 "used by card <d> of this set's chain": O11 counts every card given, `--sibling` included | live (both AT15 forms; r4 N-2's form copied it) | M | defer |
| r1 M2 | AT59's no-`mr` branch reads "the set id on the card's face" | live | M; **the filed fix is wrong** (see note A) | defer; annotate FU now |
| r1 M3 | AT17/AT32 use O30 form A; O30 is ruled B | live; §7 and §7.3 still call O28-O30 open | M (bookkeeping: a ruling not recorded) | fold (record the rulings) |
| r1 M4 | AT1 "<r> slots of room": the card's or the chain's | live | M (the wrong reading overstates room, and AT18 then refuses) | defer |
| r1 M5 | AT50 "engrave a plate now" when the runner holds a plate | live | M | defer |
| r1 M6 | successor of an `upgrade` card without `--room`: refuse, or promote | live; §2.1 386-390 says both "always a room successor" and "without `--room` … carry-over" | M (see note B) | defer |
| r1 M7 | §2.6 step 2 "the new lines made current": name the seat-check lines | live | M | defer |
| r1 M8 | `--room` on `--supersedes` silently makes a full move: guard line | live (AT76 now prints per seat, which helps) | M | defer |
| r1 M11 | `--root-letters` naming a letter no seat carries: refuse or ignore | live | **I**: thief key (see I-a) | **fold** |
| r1 N1 | AT48 "you cannot make a successor": the heir cannot sweep into one | live | N | defer |
| r1 N2 | display ids equal across a chain: note it so nobody "fixes" AT8/AT9 | live | N | defer |
| r1 N3 | AT68 could carry `--held none` | live | N | defer |
| r1 N4 | AT3's heir clause over-broad for carried shapes | no action (reviewer: keep) | N | defer |
| r1 N5 | T21 on an addendum takes the root plate out: a cost | no action (owner-ruled) | N | defer |
| r2 M-A | AT4 KIT_SEAT_CHECKS drops "each with its flag" | live | M (bare values go into `--keys` and are refused) | defer |
| r2 M-B | AT74's x > y remedy reaches a co-signer in `verify` who has no more cards | live | M | defer |
| r2 M-C | AT47 one "fresh letter <L>" for several seats; "keeps the words" ambiguous | **overtaken** by fold r6 `83fb0c5c`: AT47 prints a one-letter form per seat of <R> from §2.1's letters step, and the "keeps the words" text is gone | closed | mark closed in FU |
| r2 M-D | `create`'s AT76 prints the predecessor's letter for a `--replace` seat with no letter source | live | **I**: thief or departed holder's key (see I-b) | **fold** |
| r2 M-E | `--no-fingerprints` chain: only today's consent guards a new seed under the old letter | live; the r6 rule now says "this design names no refusal" (§2.1 549-552), which contradicts M-E's premise | **I**: wrong seat binding (see I-b) | **fold** (with M-D) |
| r2 M-F | `verify OLD --card NEW` is linked, but AT12 has no form for it | live | M | defer |
| r2 M-G | AT74's x < y remedy printed as a warning by the room successor itself | live | M | defer |
| r2 M-H | AT78 "run once without those keys": add "with everything else the command takes" | live | M | defer |
| r2 N-B | header over-long line (line 11) | live | N | defer |
| r3 M-4 | AT21 (2) "<file>" can read as a file holding only the new seat | live; the same clause r7 I-2 binds to `@<s>` | **I**: wrong card, and dropped shapes' funds left (see I-c) | **fold** |
| r3 N-3 | stray wrap "The changed" (line 240); over-long line in §3.1 (line 981) | live | N | defer |
| r4 M-7 | `--held` cannot name a seatless hot parent, so AT47 versus AT48 is undecidable | live | M (no wrong key; needs a ruling; J3 text) | defer to J3, owner ruling |
| r4 M-9 | AT85's trigger narrower than §5c's "at or above", which includes `--compromised` children | live (§2.1 346-349) | M (either way a refusal) | defer |
| r4 M-11 | keyless carry-over keeping @<h>: no key source named; the no-key refusal leaves @<h> out | live, and **wider**: the r6 rule's closed "…" leaves out every kept seat's key on a carry-over | **I**: unrunnable "exact" command on every `create`-made card (see I-d) | **fold** |
| r4 M-12 | `--hot`, `--hot-on`, `--hot-child` with `--addendum-to` undecided | live | M | defer |
| r4 N-3 | AT40 "a child of <L>": by the §7.2 convention <L> is the cold fresh letter | live | M (the literal print names the wrong letter; the action is unaffected) | defer |
| r5 M-2 | "`--shapes` uses @<h>" (AT18, AT81, §2.1) leaves a template undecided | live | M; same clause as r7 M-1 and r7 I-1 (c) | **fold** (merged with r7 M-1) |
| r5 M-3 | AT86 points the hot child's letter to `@<h>`/`ms1@<h>`/`signer@<h>` | live | M | defer |
| r5 M-4 | AT15's seatless form ends "…: …" | live | M | defer |
| r5 N-1 | Status: r4 sentence omits r4 N-2 | live | N | **fold** (the Status paragraph is edited anyway) |
| r5 N-2 | AT77's source column omits the r4 re-walk origin | live | N | defer |
| r5 N-3 | §4.5 "plain or root-made, with `root` named plain" misreadable | live; the same bullet r7 I-4 edits | N | **fold** (merged; see I-a) |
| r5 S-2 | `create`'s AT16 list offers a letter this run gives a replaced seat | live | M (refused, or a valid result) | defer |
| r6 M-1 | AT15's seatless trigger lacks `--replace @<h>`, so two refusals in turn | live | M | defer |
| r6 M-2 | used letter other than <P>, no source: AT80 or AT15 | live | M (either way a refusal) | defer |
| r6 N-1 | Status: r5 sentence omits S-2 | live | N | **fold** |
| r6 N-2 | FU r5 entry "Where:" lacks §3.2 | live | N | **fold** (FU) |
| r7 M-1 | AT18 hot line and H-R test the addendum run's `--shapes` | live | M | **fold** (merged with r5 M-2) |
| r7 M-2 | template typed in another order: `@<i>` are not card seats | live | M; same bullet as r7 I-1 (2) | **fold** |
| r7 N-1 | Status cites cells the consensus §6 does not hold | live | N | **fold** |
| r7 N-2 | AT47 "Printed in this order": no separator named | live | N; same kind of gap as r7 I-3 (a) | **fold** |

**Counts.**
- 45 filed items. 1 is overtaken (r2 M-C) and 2 need no action (r1 N4,
  N5), so 42 still need a decision.
- **5 are re-graded to Important:** r1 M11, r2 M-D, r2 M-E, r3 M-4 and
  r4 M-11. None is Critical.
- Grades now: 0 C, 5 I, 25 M, 14 N, plus the 1 closed.

**Note A (r1 M2).** AT59's no-`mr` branch compares a value with the
journal's `DIGEST_8` (AT69).
- There is no set id on the card's face.
- A set id is not the digest anyway (SPEC:11396-11409).
- M2's filed fix, "the first 8 characters of the card's first string",
  also cannot equal a SHA-256 digest prefix.

So the branch is a loud dead end, not a wrong outcome, and it stays
Minor. But the FU's fix **must not be folded verbatim**. The J1 spec
author should drop the no-`mr` branch, or make AT69 record something a
holder can read off the card. Since AT59 is an owner-approved text, the
owner rules that.

**Note B (r1 M6).** The printed path is safe: part 2 prints `--room 16`
for an `upgrade` predecessor. Only a hand-typed run without `--room`
meets the conflict. The J1 spec must pick refuse or promote.

One reading must be excluded explicitly: carry-over. A successor has the
path convention, so its keys move. But §2.3's carried test compares only
letter and round. A carry-over would therefore mark moved shapes
"carried, same addresses", which is r1 C1's failure. Either way the J1
spec chooses, it should say "never a carry-over".

---

## Re-graded Importants: case and exact fix text

### I-a. r1 M11: a mistyped `--root-letters` letter is silently ignored, so a root-made seat stays off <R> (thief key)

**Case.** Root made B, C and D (heir Bob, seat @3). The root plate is
stolen. Alice copies the kit-notes line as `--root-letters B,C,X`, typing
X for D. X fills no seat. §4.5 counts as root-made only the seats whose
letters are named, so @3 is not among the thief's keys and is not in <R>.
The composed successor carries @3, which the thief derives from the root.

No text refuses this. O29 = A accepts that `mr` cannot catch an
*omitted* letter. It can catch a letter that no card given carries.

**Fix.**
1. §4.5, the "`root` needs `--root-letters`" bullet. Append:
   "A letter in `--root-letters` that no seat of the cards given carries
   is refused (AT87): it is a mistyped copy, and ignoring it would leave
   the seat whose letter was meant off the thief's keys. A hot parent
   that fills no seat is never root-made (T11m, SPEC:21817-21822), so
   its letter is refused there too."
2. New row **AT87** | lost-or-stolen, `--root-letters` naming a letter
   no seat of the cards given carries: refusal | "`--root-letters`:
   letter <L> fills no seat of the cards given (their letters: <list>);
   copy the letters again from the line \"root <n> made letters …\" in
   the creator's kit notes, or from the journal's setup page" | minors
   audit (r1 M11). **New: approve.**
3. §4.5 "What it computes", the thief's-keys bullet. This merges r5 N-3
   and removes the branch AT87 makes dead. Apply r7 I-4's fix first.
   Then replace "(its parent's seat named plain or root-made, with
   `root` named plain, or, for a parent that fills no seat, its letter
   named plain or in `--root-letters`, with `root` named plain; review
   r4 M-5)" with "(its parent's seat named plain, or root-made with
   `root` named plain; or, for a parent that fills no seat, its letter
   named plain; review r4 M-5, r5 N-3)".

### I-b. r2 M-D and M-E: a `--replace` seat with no letter source defaults to a privacy replacement, and `create`'s own AT76 then prints the old seed's letter

**Case (M-D, a thief's key).** Carol's ms1 plate for F (seat @2) is
stolen, and Alice follows the "Replacing a seat" page (AT78).
1. AT78 says "run `mr create --supersedes` once without those keys".
2. `create` reads @2's letter as the predecessor's (§2.1 "Which
   replacement `create` read"), so AT76 prints "seat @2 (letter F):
   export its key at <path>". AT78 had said that the free letters are
   something "which `mr` prints"; this run prints F.
3. Carol's signer still holds F and was never at the scene. Followed
   literally ("from a clean signer holding its seed"), she exports F's
   key at round 1 and gives `--keys @2=KEY`.
4. On a card with fingerprints, the fingerprint matches, so AT15 passes
   it. AT77 prints "privacy replacement".
5. The successor keeps seed F at a new round, which the plate's thief
   derives. A departed holder's seed is kept the same way.

**Case (M-E, a wrong seat binding).** On a `--no-fingerprints` chain, a
user who gives a new seed's key and forgets `--word1` gets the new seed
recorded under the old letter. §2.1 (549-552) concedes this: "this design
names no refusal". The kit and the heir then look for seed L, the
compromised plate, for a key that seed M made.

Composed commands are safe, because they always print `--word1`. Both
cases are on the hand-typed route that AT78 documents.

**Fix (owner to rule; option B closes both, option A only M-D).**
- **A (text only).**
  - AT76: append "; in `create`'s form, for a `--replace` seat whose
    letter nothing in the run names, "seat @<i>: export its key at
    <path>", with no letter".
  - AT78: replace "(choose word 1 from a free letter's words, which `mr`
    prints)" with "(choose word 1 from a free letter's words; `mr
    lost-or-stolen` prints them, and `create` refuses a used one)".
- **B (A, plus a rule).**
  1. §2.1 "Which replacement `create` read": replace "a `--replace` seat
     that none of them names keeps the predecessor's letter." with "a
     `--replace` seat that none of them names is refused after AT76
     (AT88): `create` never defaults a replaced seat's letter."
  2. §2.1 "Why `--word1` is always printed": replace from "A `--replace`
     seat whose letter nothing names keeps the predecessor's letter"
     through "the new seed would sit under the old letter." with "A
     `--replace` seat whose letter nothing names is refused (AT88)."
  3. New row **AT88** | create `--supersedes`, a `--replace` seat but
     the hot seat whose letter no `--seeds`, `--word1` or `--seat-map`
     names: refusal | "`--replace @<i>`: name the seed seat @<i> takes:
     for a new seed, `--word1 @<i>=WORD1` with its first word, or the
     seed in `--seeds`; for the same seed at a new round (a privacy
     change only, never after a loss, theft or departure), `--word1
     @<i>=WORD1` with that seed's own first word" | minors audit (r2
     M-D, M-E). **New: approve.**
  4. AT78: also replace "A new seed's letter is read from the seed in
     `--seeds`, or from its word 1 as `--word1 @<i>=WORD1`;" with "Name
     each replaced seat's seed: a new seed by the seed in `--seeds` or
     its word 1 as `--word1 @<i>=WORD1`, the same seed (privacy only) by
     `--word1 @<i>=` its own word 1;".

  `check_word1` (`seeds.rs:1632-1660`) passes a seed's own first word
  beside the same letter, so the privacy form runs.

### I-c. r3 M-4: AT21 (2)'s "<file>" can drop every existing shape

**Case.** AT21 fires on `create --addendum-to … --root -`. That run's
`--shapes` file holds the new person's shape only, and it is the file in
the user's hand. AT21 (2) says "with the new person's seat added in
<file>". A room successor takes every shape from `--shapes`, and O10 lets
it drop shapes. The successor then holds one shape.
- No text reports a dropped shape: AT8 and AT9 describe only the
  successor's shapes.
- AT14 keeps the retired card only "until `mr export` … finds nothing in
  its swept shapes".
- So the old shapes' funds sit on a card that the label lets the user
  discard. This is r1 C1's outcome.

r7 I-2's fix leaves AT21's row text alone, so this clause is not touched
unless folded now.

**Fix.**
- AT21: replace ", with the new person's seat added in <file> as seat
  @<s>, filled by the new root's child at <L+>" with ", <file> holding
  every shape of this set's chain (the predecessor's and each
  addendum's, in card seats) with the new person's seat added as seat
  @<s>, filled by the new root's child at <L+>; a room successor takes
  every shape from <file>, and one left out is dropped".
- Audit-proposed, owner to approve. It closes the dropped-shape half for
  any room successor:
  - AT9: add "Or, a shape the successor drops: "shape <j> (id <id>) of
    card <pred digest>: dropped by this card: sweep its funds into a
    shape of this card"".
  - AT14: replace "finds nothing in its swept shapes" with "finds nothing
    in its swept or dropped shapes".

### I-d. r4 M-11, generalised: the closed "…" leaves out every kept seat's key on a carry-over successor, the hot seat's included

**Case.**
- `create` makes keyless cards only (machine checks), and every seat
  needs a key (`create.rs:1207`).
- §2.1's "…" is "Exactly" its list. The list gives kept seats' `--keys`
  "on a room successor" only.
- So AT47's carry-over command, which every non-`upgrade` lost-or-stolen
  run prints, leaves out the keys of @0, @1 and so on. `create` refuses
  per seat. This is r7 I-1 (b)'s defect class, on every carry-over
  rather than only on AT21 (2).
- For a kept hot seat it is worse:
  - AT84 refuses `--hot-child`, which is the only derivation.
  - The creator's kit holds no mk1 plate for @<h> (SPEC:14671-14676).
  - Today's no-key refusal leaves @<h> out (SPEC:21699-21708;
    `create.rs:1187-1194`).
  - So no source is named and no refusal is decided. In cell H1 (r7) and
    every `signer@<i>` theft on a card with a hot seat, the composed
    command cannot run as printed, and the implementer must invent the
    hot seat's handling.

**Fix.** Apply these before r7 I-1's fix (2). That fix's second find
string, "and, where part 6 did not print, its template or `--shapes`;",
still matches once afterwards.
1. §2.1 "What "…" stands for": replace "on a room successor, each kept
   seat's `--keys @<i>=KEY`, its key exported at its new path (the
   export AT76 asks for in AT18 and AT47, and "a new key export for
   every other holder" in AT21 (2)), and," with "each kept seat's
   `--keys @<i>=KEY` unless the predecessor's Pubkeys TLV keys it (a
   card `create` made has none): on a carry-over successor, its key at
   its unchanged path (its mk1 plate from the kit, or the record its
   signer exports there; for a kept hot seat, the record the hot device
   exports at the hot-seat path, since a kit that lists the hot parent
   holds no mk1 plate for it, SPEC:14671-14676); on a room successor,
   its key exported at its new path (the export AT76 asks for in AT18
   and AT47, and "a new key export for every other holder" in AT21
   (2)), and,".
2. §2.1, the `--hot`/`--hot-on` bullet. Replace "carries its key as it
   carries every other seat's (from the predecessor's Pubkeys TLV or
   the `--keys` given);" with "carries its key as it carries every other
   seat's (from the predecessor's Pubkeys TLV or the `--keys` given), and
   `create`'s no-key refusal names @<h> as it names any kept seat, its
   signer the hot device (a first card's leaves the hot seat out,
   SPEC:21699-21708);".
3. §7.2 conventions: replace "In a successor command, KEY is a seat's
   key exported at the path AT76 gives," with "In a successor command,
   KEY is a seat's key exported at the path AT76 gives (for a seat a
   carry-over successor keeps, its key at its unchanged path),".

---

## Q2. Causation: the r2-r7 Criticals and Importants against earlier deferred minors

Y = 16 (r2 3I; r3 1C, 1I; r4 2I; r5 3I; r6 2I; r7 4I).
- **Origin** is from each report's own fold accounting.
- **Foreshadow** means an earlier **deferred** Minor or Nit names the
  same row or clause **and** the same failure concept.
- **Prevented?** asks whether that minor's filed fix, folded when filed,
  removes the Important's literal failing case.

| Important | origin | foreshadowed by a deferred minor? | prevented? | hot seat? |
|---|---|---|---|---|
| r2 I-A hot seat read as privacy | r1 fold's letter rule (I6, and r1 M10 **folded** with it) | no; r1 M10 was folded, not deferred | — | yes |
| r2 I-B no round for a new seat | r1 fold (I6/I7) | no | — | no |
| r2 I-C AT21 (2) no root seat for the new person | r1 fold (I7 reading) | no | — | no |
| r3 C-1 new child of a stolen parent | r2 fold (advice text, unconditional) | no | — | yes |
| r3 I-1 room successor's child not produced | r2 fold | no | — | yes |
| r4 I-1 seatless parent, no command | r3 fold (sweep 2) | no | — | yes |
| r4 I-2 `<j>` reverses AT77 | r3 fold: advice placeholder plus C-1 text; r3 M-3 and N-1 **folded** into AT77 | no | — | yes |
| r5 I-1 AT15 refuses `<P>` | r4 N-2 **folded** (stop-question text) | weak: r1 M1 (AT15's "used" wording) | no | yes |
| r5 I-2 seatless command drops other seats | r4 I-1's own fix text | **yes**: r2 M-C (AT47 single "fresh letter" for several seats) | partly: only the letter-collision sub-case, not the dropped `--replace` | yes |
| r5 I-3 AT80 `<P'>` undefined | r4 I-1's own fix text | no | — | yes |
| r6 I-1 one command or two | r5 I-2's fix text; seat half pre-existing r3 | **yes**: r2 M-C (several seats in AT47) | no | yes |
| r6 I-2 kept line, no multi-seat command | pre-existing r3; missed by r5's case table | **yes**: r2 M-C; weak: r5 M-1 (same line) | no | yes |
| r7 I-1 "…" omits required inputs | consensus text; (a) pre-existing r3 | **yes**, for (c): r5 M-2 (template path undecided); weak for (b): r3 M-4. (a) was r3 M-8, **folded** as prose only | no | partly (H-K) |
| r7 I-2 addendum seats break `<map>`/`@<s>` | consensus text | **yes**: r3 M-4 (same AT21 "<file>" clause) | no | no |
| r7 I-3 (a) placement, (b) `<fp>` | consensus text; (a) carries r4 M-3's **folded** text; (b) pre-existing r4 | weak for (b): r5 N-4/N-5 (`--hot-parent-fp` printing; closed by r6) | no | yes |
| r7 I-4 one seed in two seats | pre-existing r1 (§4.5) | no | — | no |

**Count.**
- **5 of 16** are foreshadowed by a deferred minor: r5 I-2, r6 I-1,
  r6 I-2, r7 I-1 and r7 I-2. With weak links, 7 of 16.
- Folding those minors' filed fixes at the time would have **prevented
  0 of 16**. At most it would have caught r5 I-2's letter-collision
  sub-case, which was not its funds-at-risk core.
- The multi-seat class that r2 M-C foreshadowed (r5 I-2, r6 I-1, r6 I-2)
  was closed by the r6 composition rule, a rewrite of the region, not by
  M-C's fix.

**What the evidence points to instead.**
1. **Per-case fix texts written by reviewers and advisers, folded
   verbatim.**
   - 14 of 16 trace to the immediately preceding fold's text; r6 I-1 is
     partly so.
   - Of the other two, r6 I-2 came from an earlier fold (r3) and r7 I-4
     from the first draft.
   - The r5 report says it outright: "I-2 and I-3 sit in r4 I-1's own
     fix text … The defect is the r4 reviewer's".
   - The same holds for the Minors: r3's 8 and r4's 10 of 12 came from
     the previous fold, as did r5's M-1 to M-4 and N-3 to N-5, all from
     folding r4's minors.
2. **The hot-seat feature's scope: 12 of 16 sit in hot-seat text.** The
   cell space multiplies:
   - parent fills a seat, or fills no seat;
   - parent kept, privacy-replaced, seed-replaced or root-made;
   - what was lost: phone, parent, root, or a destroyed carrier;
   - carry-over or room successor;
   - alone, or together with a cold seat.

   Each fold patched the cells its round tested, and the next round
   tested the cells beside them.
3. **Diff-scoped reviews left pre-existing cells untested until late.**
   r6 I-1's seat half and r6 I-2 were from r3. r7 I-1 (a) was from r3,
   r7 I-3 (b) from r4, and r7 I-4 from r1, six rounds before it was
   found. This audit adds r4 M-11's generalisation, which r7's case
   table did not see.
4. **Composed commands never checked against `create`'s required
   inputs.** r7 did this check by reading the code and found I-1. The
   same check finds I-d above. It is a checklist (sibling answer,
   network, a key per seat by kind, the template's table), and once J1's
   flags exist it becomes a `create` run per case-table cell.
5. **Folding minors in the hot region fed the loop as often as deferring
   them.** A folded minor or nit is in the causal chain of r2 I-A (r1
   M10), r4 I-2 (r3 M-3 and N-1), r5 I-1 (r4 N-2) and r7 I-3 (a) (r4
   M-3). r3 M-8 was folded as design prose and never reached a printed
   text, which is r7 I-1 (a).

---

## Q3. Recommendation

**Criterion.** Fold an item now, with r7's four, when either holds:
1. it is re-graded Important (wrong card, wrong binding, a thief's or
   departed holder's key, funds on a discardable card, or an unrunnable
   command the design claims is complete); or
2. its text is a clause, Status sentence or FU entry that the r7 fold
   rewrites anyway, so that deferring it means editing the same sentence
   twice and having it re-raised at r8.

Leave an item deferred when every reading ends in a refusal with a
remedy the user can follow, or in a coherent text, and the r7 fold does
not touch it. Deferral is safe only if the J1 spec brief lists every
deferred id below as must-decide (and moves each to the J2 or J3 spec
where its text lives). Otherwise it becomes the choice left to a Sonnet
implementer that the grading rule assumes away.

**Fold now (15 items, plus 2 FU annotations).**

| item | fix text | joins r7 |
|---|---|---|
| r4 M-11 (I-d) | I-d steps 1-3 above | I-1 (2), same bullet; apply first |
| r3 M-4 (I-c) | I-c above (AT21; the AT9 and AT14 lines are owner-approved additions) | I-2, same AT21 clause |
| r2 M-D, M-E (I-b) | option A, or B (owner) | the "Why `--word1`" bullet beside I-1 (2) |
| r1 M11 (I-a) | I-a steps 1-3 above (new AT87) | I-4, same §4.5 bullet |
| r5 N-3 | merged into I-a step 3 | I-4 |
| r5 M-2 + r7 M-1 | (1) AT18: replace "then, on a card with a hot seat, and `--shapes` uses @<h>, the line" with "then, on a card with a hot seat, the line". A card with a hot seat has a shape that uses it (canonical rule 8, chain-wide), so the old condition only made the addendum run's `--shapes` decide. (2) §2.1 H-R: replace "in AT18, exactly when its hot line prints (the template or `--shapes` uses @<h>); in AT21 (2) and in AT47's room successor, on a card with a hot seat (`mr` has not seen <file>; the predecessor's shapes use @<h>)" with "in AT18, AT21 (2) and AT47's room successor, on a card with a hot seat (`mr` has not seen the successor's shapes; the chain's shapes use @<h>)". (3) AT81's where-column, and §2.1 "The hot seat in a room successor's `--shapes`": "`--shapes` uses @<h>" and "it uses seat `@<h>`" become "the successor's shapes (its `--shapes` or template) use @<h>". | I-1 (c) |
| r7 M-2 | r7's text: append to "What "…" stands for" "A room successor's template is typed in card seat order (its numbering the identity), so that the command's `@<i>` are card seats." | I-1 (2) |
| r7 N-2 | r7's text: append to AT47's lead-in "each part on its own line, its quoted pieces joined as written" | I-3 (a) |
| r7 N-1 | r7's text (Status, the r6 sentence) | Status |
| r5 N-1 | Status, the r4 sentence: after "N-1 and N-4 with the reviewer's fix texts" add "; N-2 and AT77's seatless ending (the fold's re-walk) with the texts the owner accepted 2026-10-13" | Status |
| r6 N-1 | Status, the r5 sentence: after "M-1 to M-5 and N-1 to N-5 filed as FU `mr-fold-j-design-r5-deferred-minors`" add "; and stop-question item S-2, filed there too" | Status |
| r6 N-2 | FU `mr-fold-j-design-r5-deferred-minors`, "Where:": add "§3.2" after "§2.1" | FU |
| r1 M3 | Record the owner's rulings; leave the AT text to J1, which names the pages. (1) §7 intro: replace "and the walk's three new items O28-O30 (§7.3)" with "and O31 (§7.3); the walk's items O28-O30 are ruled (owner 2026-10-12): O28 = B, O29 = A, O30 = B". (2) Add "**Ruled** (owner 2026-10-12)." after each recommendation in O28, O29 and O30. (3) O30: replace "AT17 and AT32 change to the B form if ruled." with "AT17 and AT32 take the B form in the J1 spec, which names each page." (4) §5.1: replace "open item O30 (§7.3)" with "O30 (§7.3, ruled B)". (5) §4.5: replace "Whether this is acceptable is open item O29 (§7.3)." with "O29 (§7.3) is ruled A." (6) "Commands checked": replace "and, if O30 is ruled B, `mr procedure` (J1)" with "and `mr procedure` (J1; O30 = B)". | bookkeeping |
| FU annotation | r2 M-C: mark "**closed by fold r6**, `83fb0c5c`: AT47 prints a one-letter form per seat of <R> (§2.1 letters step); the "keeps the words" text is gone". | FU |
| FU annotation | r1 M2: append "**Do not fold this fix verbatim** (minors audit): the first 8 characters of an mr1 string are not the card digest that the journal's AT69 entry records, so the comparison cannot pass; the J1 spec drops AT59's no-`mr` branch or makes AT69 record what a holder can read; AT59 is owner-approved, so the owner rules." | FU |

Every fix above edits owner-approved text, the r6 consensus text
included, so each needs the owner's approval with r7's four. AT87 and
AT88 are new rows.

**Leave deferred to the J1 spec (or the slice spec that owns the text):
29 items.**
- r1: M1, M2 (annotated), M4, M5, M6 (the J1 spec says "never a
  carry-over", note B), M7, M8, N1, N2, N3, N4, N5.
- r2: M-A, M-B, M-F, M-G, M-H, N-B.
- r3: N-3.
- r4: M-7 (J3, needs the owner's ruling on `--held` taking the hot
  parent's letter), M-9, M-12, N-3.
- r5: M-3, M-4, N-2, S-2.
- r6: M-1, M-2.

Each ends in a refusal with a remedy the user can follow, or in a
coherent text, and none sits in a clause the r7 fold rewrites.

**One process note, since it bears on the owner's question.** The data
says the loop is fed by fix texts, not by deferral. Two changes would
help most:
- Have r8 review the hot-seat and successor-command cell space whole,
  not only the r7 fold's diff.
- Check each composed command's inputs against `create`'s requirements
  as a checklist before review.

Folding all 29 remaining minors now would add more fix text to the
region with the highest defect yield, which is the pattern that produced
r5's Importants.

C / I / M / N: 0 / 5 / 25 / 14
