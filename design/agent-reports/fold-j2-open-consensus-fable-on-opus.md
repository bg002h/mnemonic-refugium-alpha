# Fold J, slice J2: J2-OPEN consensus round A, Fable on the Opus draft

Worktree `mr-fold-j2`, branch `spec/fold-j2`, head `a7e1b114`. Read
only; nothing committed. Inputs: my draft
`fold-j2-open-architect-fable.md`, the Opus draft
`fold-j2-open-architect-opus.md`, the author's §3
(`fold-j2-spec-author.md` L84-220), spec §5e at this head. Line numbers
are the spec's at `a7e1b114` unless marked.

**Machine-settled in this round** (grep/sed on the spec and the code at
this head; nothing J1/J2 is built, so flag behaviour is spec text only):
- T10 derives "each mask letter's child" only (L21839-21841). A root's
  child at a letter outside its mask is not a T10 child under any
  option, so my Q6 case must be caught by another rule or not at all.
- §7 `create` refuses a seat map where equal fingerprints carry
  different letters (L15114-15116, "equal fingerprint must go with equal
  letter"), `00000000` excepted. That catches my Q6 case.
- *Root mode: order of the run* (L25050-25059): T10 runs before the
  "has no key" refusal and before T20r/T20c.
- Spec L22229-22231 already reads "`mr create` lists them when it refuses
  a used one": the author wrote Q7's option A.
- `--card` on a later card takes "each other card the run was given,
  retired cards included" (L21193-21194). `--sibling` is a separate
  input, another set's card (L21138-21140).
- `verify` prints `card digest: <hex>` (`crates/mr-cli/src/verify.rs:626`)
  and, with `--digest`, `card digest: matches` (`:683`); the first such
  line is the digest's.
- AT53 (L21362-21372) tells every chain-card kit holder to run
  `mr verify` on a newer card; the frozen note's AT59 (design note
  L1829) still names "without `mr`" as a holder population.
- The design note's Letters bullet (L466-476): "In AT21 (2), the new
  person's seat then takes the next such letter, <L+>".
- §5e's list *What J2 changes in §5d* (L21720-21744) has seven items and
  is the mechanism by which J2 amends §5d "which stays as written".

---

## Q1. `--root-letters`: refuse a mistyped letter

**Where the drafts differ.** Both refuse; the texts differ in three
places. The user moment is the same in both drafts: Alice types
`--root-letters B,E` for `B,D` on `--supersedes … --root -`, and the
author's text makes the two-root card O22 forbids, silently.

1. *Which cards' seats count.* Opus: the `--addendum-to`/`--supersedes`
   card and each `--card`, retired included, "never a `--sibling`".
   Mine included `--sibling`. Opus is right and mine is a hole: a
   `--sibling` is another set's card (L21138-21140), so a letter found
   only there is not this set's root letter, and accepting it is the
   silent vacuous pass the refusal exists to stop (Alice gives a sibling
   whose seat happens to be E: her typo passes). **CONCEDE.**
2. *Which letter <L> prints.* Opus "the lowest such letter"; mine "the
   first in `--root-letters`' order". The flag is typed in any order and
   printed back ascending (part 1b, L21901-21904); lowest is the
   deterministic choice. **CONCEDE.**
3. *The remedy.* Opus: "copy the letters again …, and give every card of
   this set with `--card`, retired cards included: a root letter whose
   seat a successor replaced is on a retired card". Mine: "drop it, or
   give the card that has it with `--card`; copy the letters again …".
   Opus's omits the one way out that is right when the letter is a
   replaced root's (drop it), and sends the typo case to re-give cards
   that cannot help. Mine omits Opus's clearer explanation of why a
   retired card would carry it. Merge both. **HOLD on "drop it"**, the
   rest conceded.
4. *AT21's empty-<seats> case* (mine; Opus silent). Reachable with one
   unusual state: every root-made seat was replaced by ordinary seeds
   on an earlier successor, the holder still gives `--root-letters` as
   the kit line tells them to ("on every later card of this set"), with
   the retired card as `--card`, then `--root -` on an addendum. AT21
   (2) then prints "replaces every seat root 1 made (, the hot seat …)"
   with an empty list: a malformed line, not a refusal. One sentence
   defines it. **HOLD** (completeness, not a design change).
5. *Opus's item 4* (the addendum page's step 3 tells the user to give
   `--root-letters`). Right that only the kit line and the
   "Replacing a seat" page say so today. Its last clause ("`create`
   then prints the root's move check") is true only if Q3 is ruled A.
   **AGREED, conditioned on Q3**: under B the clause reads "(AT21 needs
   them if you ever give `--root -` here)" or is dropped.

**Position: CONCEDE on 1, 2 and the name AT87c; HOLD on the "drop it"
remedy clause and the empty-<seats> bullet; Opus's page sentence taken,
Q3-conditioned.**

**Merged text I would accept.** L21803-21805, replace "A letter of
`--root-letters` that no card seat of the live chain has names no seat;
it is not refused (a root letter whose seat an earlier successor already
replaced)." with:

> A letter of `--root-letters` that no card seat of the live chain has
> names no seat. A letter that no seat of any chain card given to the
> run has (the `--addendum-to` or `--supersedes` card and each `--card`,
> retired cards included; never a `--sibling`) is refused, exit 1, on
> stderr, in step 6 of *What `create` checks*, after the chain-wide
> checks and before step 7, with no override (**AT87c**, `create`'s
> form of the design note's AT87): "mr: `--root-letters`: letter <L>
> fills no seat of the cards given (their letters: <list>); copy the
> letters again from the line \"root … made letters …\" in your first
> card's kit notes. A root letter whose seat a successor replaced is on
> a retired card: give that card with `--card`, or drop the letter",
> <L> the lowest such letter, <list> every letter that a seat of those
> cards has, ascending, joined as a list. A root letter whose seat an
> earlier successor replaced therefore passes when the retired card that
> holds it is given, and then makes no live seat root-made.

Add to *AT21*, after the "<seats> is every root-made seat" bullet
(L21957-21958):

> - **<seats> empty** (every letter of `--root-letters` names only
>   retired cards' seats): the parenthesis "(<seats>, the hot seat …)"
>   reads "(none is left on this set's live cards)", <R> is empty, part 4
>   prints nothing, and "with letters <letters> and <L+>" is the added
>   seats' letters alone.

*What `create` checks: the J2 steps* (L22289 ff.), after the step 1
bullet: "- Step 6, after the chain-wide checks: AT87c (*Root-made
seats*), when `--root-letters` is given." The addendum page's step 3:
Opus's item 4 text, its last clause per Q3. Markers deleted as Opus
lists. TRACE: Opus's `fj2_flag_root_letters_values` edit and its new row
`fj2_root_letters_no_seat`, with the refusal text above ("their letters:
B, D and G" for RA, since RA's `--word1 @2=G1` seats G, and "B, G and H"
for RSA without `--card RN`: the lists Opus's row gives count the chain
card's seats only; whichever the author pins, the row's <list> must be
the letters of every chain card given, the new card's own `--word1`
letters excluded, and the text above says "a seat of those cards" to fix
that), plus the empty-<seats> case as one more clause of
`fj2_at21_text`'s family if the author wants it pinned. Opus's Q1 Minor
(the two kit lines disagree after a new-root successor) is recorded, not
re-opened.

---

## Q2. AT59's no-`mr` branch

**Where the drafts differ.** Carol, a co-signer with no `mr`, receives
the addendum by mail; Alice calls. Opus's A: the page gives Carol
nothing to read, and Alice writes "confirmed" on Carol's word. Mine:
Carol reads the last 8 characters of the card's first string and Alice
compares them with her own copy. The divergence that matters is Alice
mailing the wrong card (the first card again, or another set's card):
under A it is found when someone next runs `export`; under mine, on the
call.

Opus's reason for "no reader": AT53 tells every kit holder to run
`mr verify` on a newer card (confirmed, L21362-21372). That tells Carol
to run `mr`; it does not give her `mr`. The frozen note's AT59 itself
names the holder without `mr` (L1829), so the population is the
design's, and only its value ("the set id on the card's face") was
wrong. Opus's second objection, "a string prefix confirms only the
first string, not the card", is true and is also true of 8 digest
characters as a check of a 64-hex digest: both are a mailed-the-right-
card test, not a card-integrity test (AT53's `verify` is that).

Opus's sharpening ("the first 8 characters of **the digest on** the
first \"card digest: \" line") fixes a real ambiguity ("card dig") in
both the page and the TRACE row. Taken.

**Position: HOLD on the no-`mr` fallback; CONCEDE Opus's "of the
digest on" wording and its TRACE wording.** Grade either way is Minor
(no tool step; two unusual conditions), so the owner may take plain A at
no gate cost; the fallback costs one clause.

**Merged text.** L22216-22219, the third paragraph of *Adding a person
(addendum)*:

> "Call each holder. They read the first 8 characters of the digest on
> the first \"card digest: \" line that `mr verify MR1_CARD --network
> NET --digest DIGEST` prints, and you compare them with the journal; a
> holder without `mr` reads the last 8 characters of the card's first
> string instead, and you compare them with your own copy of the card.
> Then write \"confirmed\"."

TRACE `fj2_proc_page_adding_a_person`, Rule: Opus's "the first line of
its stdout that begins \"card digest: \" continues with <dA>'s first 8
characters", and "the third paragraph holds \"a holder without `mr`
reads the last 8 characters of the card's first string instead\"".

---

## Q3. T21 on an addendum

**Where the drafts differ.** Alice adds Gina (RA) to RN. Opus's A:
`create` prints AT28 and she takes the root plate out to run a check
that cannot fail (both drafts prove this: chain-wide check 6 holds RA's
parent-seat Fingerprints entries equal to RN's, refusing a difference;
a root chain always has the TLV, T2/AT30; RN's entries passed T8). My
B: no AT28 on an addendum; the root plate stays put. The only thing A
buys is a ritual; what it costs is one root-plate exposure per addendum
and a habit of skipping an "it must pass" that `mr` does not check,
which then carries to the room successor where AT28 can fail.

**Where Opus is right.** O24's frozen text is "every successor and every
addendum on a chain where any live seat is root-made" (design note
L1148-1150). Narrowing it is a reopen of O24, a design decision, not a
J2 text choice; the FOLLOWUPS phrase "owner-ruled cost, keep or narrow"
(L3350) records that the owner may narrow, not that the spec may. The
question is J2-OPEN for the owner either way.

**Position: HOLD B as the recommendation; CONCEDE the framing (the
owner reopens O24 or does not; A is the default if not ruled).** No
Important hangs on it: both fail closed, no printed command fails.

**Merged text.** If the owner keeps A: Opus's (delete the Q3 marker;
drop "Q3" from the two rows' Gate). If the owner narrows: my draft's
text for L22023-22027 ("When a `create --supersedes` run is given
`--root-letters` and the new card keeps a root-made seat …"), the added
sentence after L22037-22039 ("An addendum prints no AT28: … (O24,
narrowed by the owner <date>)"), the `--root-letters` help's "on a
successor", `fj2_t21_at28_addendum` inverted (no line beginning "before
you engrave this card"), `fj2_t21_at28_addendum_runs` renamed
`fj2_child_check_addendum_parent_seats` and kept as a `child --check`
row, and Opus's Q1 page sentence without its move-check clause.

---

## Q4. J1 Q8's optional AT74 ending

**AGREED** (A, not folded; Minor by the test, both drafts list the same
three conditions). Merged: delete the Q4 marker; item 7 stands; file
`deferred-minor` in `mr-fold-j2-spec-carried`'s disposition, owning
phase "the next PR that edits §5d *Reading a chain*".

---

## Q5. The seats an addendum adds, part 4a

**Where the drafts differ.** RBAc: Alice adds Gina as a co-signer with
her own finished seed at G (plate engraved, AT15-checked in this run),
and gives `--root -` by mistake. The author's text (and Opus's A as
written) makes AT21 (2) print "filled by an ordinary seed at F": a new
seed and plate for Gina, her G seed wasted. My draft sharpened the
Letters rule so the seat keeps G. Opus saw the same moment and graded it
Minor ("G becomes F in RBR … fails closed, and the <file> clause names
the new letter").

**Why I concede.** (i) The frozen note's Letters bullet says outright
"In AT21 (2), the new person's seat then takes the next such letter,
<L+>" (L471-473); the author's co-signer deviation is forced by T6, mine
is not. (ii) Re-grading by the test: the path needs `--root -` on an
addendum (a mistake the kit line warns against) AND choosing option (2),
a full move, over the recommended option (1): two unusual choices; the
command runs; nothing is wrong on the card. My draft's "one unusual
condition" was wrong. Minor, and a Minor against frozen text is filed,
not folded.

**Position: CONCEDE** (plain A, text as written). File my sharpening as
`deferred-minor`: "AT21 (2), an added co-signer's seat: keep the
addendum run's letter and seed instead of a new ordinary seed at <L+>;
needs the owner to amend the note's Letters bullet", owning phase the J3
spec (AT47 shares the Letters step).

---

## Q6. T10's reach

**Where the drafts differ.** My B kept a third clause ("any `--keys`
value that fills a seat this root does not make, by fingerprint") for
one case: first card, root {B, D}, co-signer seat @2 letter F keyed
with FX1.B2r0. Opus's B′ drops the clause as catching nothing.

**Machine-settled against me.** FX1.B2r0's fingerprint is seed B's,
equal to @0's; L15114-15116 refuses equal fingerprints under different
letters (B at @0, F at @2). My case is caught without T10. The other
case the clause could serve, a root's child at a letter outside its
mask, is not a T10 child at all ("each mask letter's child",
L21839-21841), so no T10 option reaches it. Opus's swap moment also
stands: with the clause, a first-card `--keys` swap between two roots
meets AT25's "a root makes seeds only at its first card … or use a new
root" before T20c's fact line that tells a swap apart (T10 precedes
T20c, L25057-25059): a wrong remedy for no gain. Both drafts agree the
`--seeds` arm is unreachable (Opus: it seats at the root's own letter;
mine: it is refused by the `--seeds`-in-mask check first; both true).

**Position: CONCEDE to B′.** Merged text: Opus's replacement for
L21841-21870 verbatim, with one supporting clause after "are never
compared:" — "a `--seeds` seed that is a root's child is refused before
T10 by the `--seeds`-in-mask check (*Root mode: order of the run*), and
a `--keys` value that is a root's child is checked by T20c …". TRACE:
Opus's `fj2_t10_own_keys_not_compared` replaces
`fj2_t10_key_at_another_roots_seat`; my `fj2_t10_seed_in_mask_refused_first`
is optional (it pins the order, not a T10 text) and I do not insist on
it. Opus's residue (a `00000000` record is compared by neither rule) is
recorded for the spec reviewer.

---

## Q7. AT78's `mr lost-or-stolen` clause

**Controller's reading corrected:** both drafts pick A. The spec text
at L22229-22231 already is A ("`mr create` lists them when it refuses a
used one"); what my draft graded Important was option B (the J3 verb
named in a J2 build: clap's "unrecognized subcommand", a printed command
that fails as printed). **AGREED.** Merged: delete the Q7 marker, text
as written, drop "Q7" from `fj2_proc_page_replacing_a_seat`'s Gate.

---

## Q8. The journal's J2 events

**AGREED** (A, text as written; a holder who reads only J1's page lacks
the seed's letter in the journal, which the card and every kit sheet
carry: documentation only). Merged: delete the Q8 marker; drop "Q8" from
the two pages' rows.

---

## Q9. Where AT29 prints

**AGREED** (A, beside AT76 at the refusal; B reaches the user only after
the key it explains has been given; C is a stale second print). Both
drafts flag it to the owner as a placement, not a decision, departing
from the note's "with the move order". Merged: delete the Q9 marker;
drop "J2-OPEN Q9" from `fj2_t21_at29_text`'s Gate.

---

## Aside: the composed command's inner backticks

**Where the drafts differ.** Same defect, same grade (Important: a
printed whole command fails as printed, in bash by command substitution
gluing parts, in fish by literal backticks reaching `mr`). Opus fixes
it with one J1 sentence in §5d; mine adds item 8 to §5e's list *What
J2 changes in §5d*.

**Why I hold.** (i) The list exists for exactly this: "§5d is J1's text
and stays as written; a …" (L21720), seven items already amend §5d
from §5e without touching J1 text, so no J1 reopen is needed. (ii) J1
prints no whole composed command (AT80/81/83 print hot-flag fragments),
so the first reachable failure is J2's `fj2_at21_text`; the slice that
first prints a whole command owns its composition rule. (iii) J3's AT47
then inherits it from §5e as it inherits the other J2 parts. The owner
may still choose the J1 sentence; the texts are equivalent in effect.

**Position: HOLD on placement; AGREED on grade and on the rows.**
Merged text, item 8 of *What J2 changes in §5d*:

> 8. *The successor command*, its composition: a whole command that a
>    §5e row prints (AT18 line 4, AT21's option (1) and option (2)
>    commands) prints inside one backtick pair, its parts joined by one
>    space, the parts' own backticks dropped; §5d's hot-flag fragments
>    (AT80, AT81, AT83) keep their own pairs.

TRACE `fj2_at21_text`, `fj2_at21_option1_runs`, `fj2_at21_option2_runs`,
`fj2_at18_slots_text`: pin the output without inner backticks and drop
"with the parts' backticks removed". FOLLOWUPS
`mr-fold-j-composed-command-backticks`: tier raised from
`v0.1-nice-to-have`, closed by the J2 spec fold.

---

## Summary

| item | position | one-line reason |
|---|---|---|
| Q1 | CONCEDE (chain cards only, never `--sibling`; lowest <L>; name AT87c; page sentence) / HOLD ("drop it" remedy clause; AT21 empty-<seats> bullet) | a `--sibling` letter would pass the typo vacuously; the dropped letter is the right way out for a replaced root letter; empty <seats> prints a malformed AT21 |
| Q2 | HOLD (no-`mr` fallback: last 8 chars of the first string) + CONCEDE ("of the digest on" wording) | the frozen note names the no-`mr` holder; AT53 tells Carol to run `mr`, it does not give it to her; Minor either way |
| Q3 | HOLD B as recommendation; CONCEDE framing (owner reopens O24; A is the default) | check 6 makes an addendum's AT28 unfailable, so A buys a root-plate exposure for nothing; but O24's "every addendum" is frozen |
| Q4 | AGREED (A, not folded; file deferred-minor) | fails closed with the remedy named; two unusual conditions |
| Q5 | CONCEDE (plain A; file my sharpening deferred-minor) | the note's Letters bullet gives the added seat <L+>; two unusual choices (`--root -` on an addendum, then option (2)): Minor |
| Q6 | CONCEDE (B′) | L15114-15116 already refuses my case; T10 derives mask children only; the clause only adds AT25's wrong remedy before T20c |
| Q7 | AGREED (A, text as written; controller's reading corrected) | spec L22229 already is A; the Important I graded was option B |
| Q8 | AGREED (A) | documentation only; the letter is on the card and every kit sheet |
| Q9 | AGREED (A, beside AT76; owner confirms placement) | B reaches the user after the key it explains is given |
| aside | AGREED (Important; rows drop inner backticks) / HOLD (item 8 of §5e's list, no J1 edit) | the list exists to amend §5d without reopening J1; J1 prints no whole command, J2 does |
