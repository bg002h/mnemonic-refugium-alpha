# Fold J r6 consensus round C: the one consensus text (written by the Fable side)

Branch `spec/fold-j`, head `60e91729` (`DESIGN_fold_J.md` unchanged since
`24fa3143`; its line numbers below hold). Inputs: the two round-B reports
(`fold-j-r6-consensus-b-fable.md` = F-B, `fold-j-r6-consensus-b-opus.md`
= O-B), the round-A reports and the two drafts where a text is sourced
from them. No tracked file is edited. The Opus side ratifies or objects to
this file point by point; what it objects to goes to the owner.

**Counts.** Opus HOLDs C6, C13, C15, C16: **ACCEPT 4, OBJECT 0** (C15
absorbs F-B's HOLD C14). **B1: ACCEPT.** F-B's HOLD C2: settled as the
B1-amended skip (§2). Crossed points decided on the merits (§3): six, not
the two the brief named, because mapping the tables by content shows the
sides also crossed on the AT17 form, the position of `--seat-map`, and
§4.2 procedure 2 step 4. **DISPUTED: 0.** Two items need the owner's
confirmation, not a decision between the sides (§7).

**Controller-verified facts, folded as settled:** (1) `mr create
[OPTIONS] [template]`: a bare token in a printed command is parsed as the
template positional, so the H-K clause prints the literal `--retire-child
<P>/<len>/I` (never a capitalised placeholder); (2) `create --help` has no
`--card`: §7.2's J1 flag list gains it; (3) the root mask is one bit per
letter B … P (SPEC:13734-13742): no root makes A.

**Machine checks run for this round** (at head, read-only):
- `crates/mr-codec/src/seeds.rs:1632-1660` (`check_word1`): a `--word1`
  is refused only when it disagrees with the `--seat-map` letter or with
  a given seed's letter. So `--word1 @<i>=WORD1` beside a map letter it
  agrees with passes, on a root-filled seat too (§3 point 1).
- `crates/mr-cli/src/create/rootrun.rs:263-288` (T11m): seat letters are
  read from `--seat-map` only, the hot seat excluded; a mask letter the
  map does not place is refused (`t11m_general`; `t11m_no_seat` when none
  is placed). So AT21 (2)'s map must place `<L+>` (C6).
- SPEC:14034-14043 (root procedure, steps 3-5): the holder runs `mr child`
  with the root's words, gets "the children's words", loads each child on
  its signer and exports its key at its seat's path, then `create --root -
  --keys …`. So a root-filled seat's holder holds that child's words:
  WORD1 exists for it, and KEY is theirs to export.
- `mr create --help`: `--word1 <@j=word>` "One seat's letter from its
  seed's first word"; `--seat-map <letters>` "One seed letter per stored
  seat, comma-separated"; `--retire-child <letter/12|24/i>`; `--role
  <name=role:seeds>` "one per participant". The design has no `--role`
  text (grep), so nothing here asserts how a successor's roles are read.
- AT35 (DESIGN:1620) refuses `--destroyed @<i>`; the ITEM table
  (DESIGN:1287) treats `@<L>`, `ms1@<L>`, `signer@<L>` "as the seat
  forms". So `--destroyed @<P>` is refused too, and a seatless parent's
  carriers are exactly `ms1@<P>` and `signer@<P>`.
- AT18 (DESIGN:1603) and AT81 (DESIGN:1666) spell the H-R source
  differently today ("or that child's … `--hot-parent-fp`" against "or
  with that child's … `--hot-parent-fp <fp>`, seed <P>'s master
  fingerprint"). The rule picks one (§4, item 6).
- Anchors: DESIGN:390 ends "no-room refusal leads with it (AT18)."; 392
  starts "**Why O1 was needed.**"; 1130-1137 procedure 2 step 4; 1148-1152
  procedure 3 step 3; 354-355 the History bullet; 878 the letter-A
  sentence of §3.2; 1326 the `--destroyed` line of "What it computes";
  1343 output item 7; 1549-1550 the `<P'>` definition; 1570-1574 the J1
  flag list; 1581 the "…" sentence.

---

## 1. Opus's HOLDs and B1, answered

| Opus point | content | answer | where it lands in §5 |
|---|---|---|---|
| **C6** | AT21 (2)'s `--seat-map` must place the new person's letter, else T11m refuses the printed command (`rootrun.rs:263-288`) | **ACCEPT.** F-B's part 6 already placed it ("in AT21 (2) <N> last, for the new seat"); the hold was against F-A's merge. Names: Opus's `<L+>` for the letter (F-B's `<N>` is dropped) and `@<s>` for the seat, <s> the predecessor's number of seats, because `@<n>` collides with AT21's "root <n>" (O-B C7). | §5.1 Letters, part 3; §5.2 AT21 |
| **C13** | AT47's root line switches H-S's source to "the new root's child" when the root fills @<p> | **ACCEPT.** F-B §3.2 AT47 already had it ("when @<p> is among <list>, H-S's root clause replaces its source sentence in that form"); Opus's appended clause is the exact text. | §5.1 Source lines, H-S; §5.2 AT47 |
| **C15** (= F-B C14) | "…" includes a room successor's kept-seat `--keys` and an optional held seed in `--seeds` | **ACCEPT, merged with F-B's HOLD C14.** F-B's part 7 already lists both. The one wording question is C14: O-B ties the kept keys to "one per AT76 line the row prints", and AT21 (2) prints no AT76 line (its text says "a new key export for every other holder"), so a literal implementer gives AT21 (2)'s command no kept key and `create` refuses it (cell M3). The consensus clause names the export, not the printed line: "each kept seat's `--keys @<i>=KEY`, its key exported at its new path (the export AT76 asks for in AT18 and AT47, and "a new key export for every other holder" in AT21 (2))". No cell changes but M3 and M4, which become runnable as printed. | §5.1 "What "…" stands for" |
| **C16** | §7.2's "…" sentence keeps its general meaning outside successor commands (AT23's `--replace …` sketch) | **ACCEPT.** F-B C36 had already conceded it. O-B's (b) text is taken, less `RETIRE_CHILDREN` (fact 1). | §5.3 (b) |
| **B1** | Skipping A can print a false AT17: only A and P free, two seats of <R> but @<h> need letters, root line conditions hold; with A skipped only P is free, AT17 tells a theft victim to abandon the set when the ordinary route (A and P) works. Fix: when B … P cannot cover, take A as usual and drop the root line; AT21 (2) has no ordinary route and still prints AT17 | **ACCEPT.** Concrete cell U1 in §6: a wrong instruction and no command. Amendment folded into the Letters bullet as condition (iii) of the root line. One addition: in AT21 (2) the new person's seat can be the one short, so AT17's <what> also admits "the new person's seat". | §5.1 Inputs (root line), Letters |
| O-B §2 last row | the drafts' example cards have a root that made A | **ACCEPT.** Not a rule defect; the fold's case table relabels (§5.8). | §5.8 |
| O-B §2 | "<R> holds every seat `--root-letters` names" names letters, not seats | **ACCEPT** the rewording "every seat whose letter `--root-letters` names". | §5.1 Inputs |

## 2. F-B's HOLD C2, restated and settled

The step must never hand a root line a letter no root can make. O-B
agreed (C31) and found that the unconditional skip over-corrects (B1).
Settled text, in the Letters bullet: the step skips A in AT21 (2), and in
an AT47 run where the root line's conditions (i) `root` named and (ii)
<R> holds every seat whose letter `--root-letters` names both hold; if,
skipping A, the letters B … P that no card given to the run names are
fewer than the step needs in that AT47 run, the step takes A as usual
(lowest free first) and the root line does not print (its condition
(iii) fails); AT21 (2) prints AT17 instead, as it has no ordinary route.
The skip covers the whole step in that run (seats of <R>, H-N's <P'>,
AT21 (2)'s <L+>), so the two routes of AT47 share one letter set and the
root line stays "run the same command with … added" (O-B D-6). Cells:
S3r' and U1 in §6.

## 3. The crossed points, decided on the merits

Each decision names the cell that would fail under the other choice (WC
wrong card, WB wrong seat binding, UR unrunnable as printed, TK thief
key, CH a choice left to the user or implementer).

1. **`--word1` on a seat the new root fills: PRINTED, as on every seat
   of <R> but @<h>** (O-B C3's position). Facts: `check_word1` passes a
   `--word1` that agrees with the map letter; the root procedure
   (SPEC:14034-14043) has the holder load the root's child's words and
   export KEY from them, so WORD1 is in the holder's hand. Cell under
   "drop" (F-B C4): the root line must then say "without the `--word1`
   of seats <list>", a user-performed deletion with no check behind it: a
   `--word1` left in passes (it agrees with the map), one dropped from a
   seat not in <list> costs nothing (the map names that letter), so the
   instruction is a CH cell that guards nothing. Cell under "print": none;
   and a WORD1 typed from the wrong child's words is refused
   (`Word1Disagrees` against `--seat-map`), a check "drop" gives up. Part
   4 therefore has one form, and the root line is a pure insertion.
2. **AT84 (r6 M-4): DEFERRED, unchanged** (F-B C19's position). The
   composition rule is stated consistently without it: every command the
   rule prints that carries `--hot-child` on a carry-over successor also
   carries `--replace @<h>`, so a printed command never reaches AT84, and
   the rule's only reference to AT84 ("AT84 refuses `--hot-child` there")
   is true of today's text. The owner's standing rule defers Minors. The
   one path to K1' (a user hand-drops `--replace @<h>` and follows AT84's
   first remedy) is noted for the owner as a priority question on M-4
   (§7), not reopened here. O-B's rewrite text is recorded in O-B §4.2
   for that later fold.
3. **`--retire-child` form: the literal `--retire-child <P>/<len>/I`,
   defined by AT47's H-K lead** (controller fact 1). A bare placeholder
   is parsed as the template positional and refused as "not a template":
   UR with a misleading refusal.
4. **Letters exhausted: AT17's list form** (O-B C30's position; F-B C32
   had taken Opus's round-A "first seat"). Cell: with two seats short and
   the "first seat" form, the user learns one seat's name and must work
   out the second (CH, documentation only; nothing runs either way). The
   list form is also the one O-B wrote out exactly, so it is the
   Sonnet-proof one. Adopted with one addition (B1 row above).
5. **`--seat-map` position: part 3, beside `--root - --root-first-card`**
   (O-B C5's position; F-B C18 had conceded part 6). Cell: with part 6
   the AT47 root line must give two insertion points ("add X after
   <chain flags> and Y after the hot clause"); with part 3 one contiguous
   span, "added after <chain flags>". A user edit with two insertion
   points is a CH cell; one is not. Immaterial to `create`, which does
   not order flags.
6. **§4.2 procedure 2 step 4: the Opus draft's minimal edit** (O-B C26's
   position; F-B's table had kept the Fable draft's rewrite). Cell: the
   Fable rewrite deletes the sentence "Load the new seed's words on a
   clean signer …, export its key at that path and give it as `--keys
   @<i>=KEY`: `mr` never derives a cold seat's key from words", which is
   true under the rule and is the one place procedure 2 tells the holder
   to export before `create` runs; deleting it is a documentation loss
   for no gain. Consequence: the Fable draft's dead-text item 8 shrinks
   to its procedure-3 half (§5.4).

## 4. Other merge decisions (differences between F-B §3 and O-B §3 that neither side flagged)

1. **Opening paragraph:** O-B's structure; the `create` refusals cite "the
   hot flags and source line" of a clause (both are what AT80, AT81 and
   AT83 print).
2. **<R> for a `create` refusal:** F-B's sentence "In AT80, AT81 and
   AT83: the run's own `--replace` seats, with @<h> added for AT83" is
   kept, so "the parent's fate" is readable in a refusal without
   inference.
3. **Seatless carrier test:** the two items `--destroyed` accepts,
   `ms1@<P>` and `signer@<P>` (machine check above); O-B's `@<P>` is
   dropped (O-B C10 agreed to take F-A's wording; its §3 text had not).
4. **H-R's source line is written out** (O-B C25: "each source line is
   written out in full"), as AT81's tail today; "H-R: AT18's hot line"
   would make AT81 print AT18's lead.
5. **H-R's condition** is stated per row: AT18 exactly when its hot line
   prints; AT21 (2) and AT47's room successor on a card with a hot seat
   not in <R> (today's AT21 wording; `mr` has not seen <file>, the
   predecessor's shapes use @<h>).
6. **AT18's hot line** keeps its lead and ends with H-R's source line, so
   its tail changes from "or that child's … and `--hot-parent-fp`" to "or
   with that child's … `--hot-parent-fp <fp>`, seed <P>'s master
   fingerprint" (AT81's spelling, which names what <fp> is). One spelling
   for one source, which is this fold's purpose.
7. **AT80's whole cell is replaced** by the F-A row text both sides adopt
   (O-B C19, F-B AT80 row), so the Fable draft's dead-text item 2 (AT80's
   spelled flags in all three forms) is dead as well as Opus's item 2 (the
   last sentence). Both round-B lists had omitted it.
8. **§7.2 conventions:** `I` replaces `RETIRE_CHILDREN`; `<map>`, `<L+>`,
   `<s>`, `<list>` are §2.1's; WORD1 for a root-filled seat is "the first
   word of the root's child for it".
9. **§3.2 clause** (F-B's one-sentence reader aid) reworded for B1.
10. **`--role`:** stays in "…" "typed as for any `create`"; the J1 spec
    question (read from the predecessor? a role naming a replaced seat's
    old letter?) is a FOLLOWUPS line `owed-to-spec` (both O-B C34's
    "decide it" and F-B C34's FOLLOWUPS line: the rule decides what `mr`
    prints, the spec decides the refusal).
11. **AT17's <what>** admits "the new person's seat" (AT21 (2)).
12. **Where AT17 prints:** AT47, in place of everything after "next:";
    AT21 (2), in place of everything after "a new key export for every
    other holder:".

---

## 5. The consensus text (exact)

### 5.1 §2.1, new last bullet of the **Successor** list

**Where.** `design/DESIGN_fold_J.md` §2.1, after the bullet that ends "The
no-room refusal leads with it (AT18)." (line 390) and before the blank
line and "**Why O1 was needed.**" (line 392).

**Text (insert verbatim).**

```
- **The successor command** (owner 2026-10-13, after review r6). Every
  `mr create --supersedes` command a text prints (AT18, AT21's option
  (2), AT47) is the one command this rule composes, and the hot flags a
  `create` refusal prints for one (AT80, AT81, AT83) are the hot flags
  and source line of this rule's clauses; those rows give their own lead
  lines and point here, and no row spells a flag of its own. A text
  prints one such command, never two. The `--replace` set is what keeps
  a thief's key off the successor, and `create` cannot check it: no
  refusal names a compromised seat that is not in `--replace`. So the
  command spells out every flag below, and its closing "…" stands only
  for what the "…" bullet lists.
  - **Inputs.**
    - **<R>, the replaced seats.** In `mr lost-or-stolen`: every seat
      AT41 lists and every seat AT43 lists, each once (one run may name
      plain and `--destroyed` items together; §4.5 "What it computes").
      @<h> is among them when `hot` is named plain, when the hot parent
      is among the thief's seeds, when a seat left with no carrier is
      the hot parent's, and, for a parent that fills no seat, when its
      `ms1@<P>` and `signer@<P>` are both named with `--destroyed` (the
      test §4.5 applies to a seat's carriers; `--destroyed @<P>` is
      refused, AT35, as the seat forms are). Each seat of <R> but @<h>
      gets a new seed. In AT21 (2): <seats>, every seat root <n> made,
      @<h> included when root <n> made its parent; each gets a new
      root's child. In AT18: none. In AT80, AT81 and AT83: the run's own
      `--replace` seats, with @<h> added for AT83.
    - **The kind.** AT18's and AT21 (2)'s command is a room successor.
      AT47's is a carry-over successor, except on a predecessor without
      the path convention (an `upgrade` card, above), whose successor is
      always a room successor; AT47's lead then says so.
    - **The hot entry.** On a card with a hot seat: @<h>, and, from the
      predecessor's hot entry (SPEC:17650), its parent <P>, length <len>
      and index <j>; @<p> is the seat <P> fills, when it fills one.
    - **The parent's fate.** *Replaced* when <P> fills seat @<p> and
      @<p> is in <R> with a new seed; or when <P> fills no seat and
      either <P> is among the thief's seeds (§4.5 "What it computes") or
      its `ms1@<P>` and `signer@<P>` are both named with `--destroyed`
      (as above). *Kept* otherwise. A `create` refusal reads the fate
      from its own run (AT80).
    - **The root line.** In AT47 only. It prints when (i) `root` is
      named, plain or with `--destroyed`; (ii) <R> holds every seat
      whose letter `--root-letters` names (§3.3: a new root backs every
      root-made seat or none); and (iii) the letters step below gave
      that run its letters without A. <list> is the seats of <R> but
      @<h> whose letters `--root-letters` names.
  - **Letters.** In `lost-or-stolen` and AT21 (2), each seat of <R> but
    @<h>, in ascending seat order, takes a fresh letter (§3.2): the
    lowest letter that no card given to the run names and that no
    earlier seat of <R> took. When the hot clause is H-N, the new parent
    seed <P'> takes the next such letter; when it is H-S, <P'> is the
    letter seat @<p> took. In AT21 (2), the new person's seat then takes
    the next such letter, <L+>. The step skips A in AT21 (2), and in an
    AT47 run where the root line's conditions (i) and (ii) hold, because
    a root's mask holds only B … P (SPEC:13734-13742) and the root line
    reuses these letters. If, skipping A, the free letters B … P are
    fewer than the step needs in that AT47 run, the step takes A as
    usual and the root line does not print (condition (iii)). When fewer
    letters are free than the step then needs, the row prints AT17 with
    "for <what>" in place of "for seat @<i>", <what> listing, joined by
    "and": "seat @<i>" for each seat the step could not give a letter,
    in seat order; "the hot seat's new parent seed" when <P'> got none;
    and, in AT21 (2), "the new person's seat" when <L+> got none. The
    row says what AT17 replaces. In a `create` refusal, <P'> is the
    letter the run gives seat @<p>, or the fresh letter `--hot-child`
    names.
  - **The command.** Its parts, in this order, one space between parts;
    each part prints only when its condition holds:
    1. "`mr create --supersedes <card strings> <chain flags>`";
    2. for a room successor, "`--room 16`";
    3. in the new-root form (AT21 (2), and AT47's root line), "`--root -
       --root-first-card --seat-map <map>`", <map> one letter per stored
       seat of the successor, in stored seat order, comma-separated: a
       kept seat's letter as the predecessor shows it, a seat of <R>'s
       letter from the letters step, `hot` at @<h>, and, in AT21 (2),
       <L+> at the new person's seat @<s>, <s> the predecessor's number
       of seats (T16; SPEC §5c "Root mode");
    4. for each seat @<i> of <R> but @<h>, in ascending seat order,
       "`--replace @<i> --keys @<i>=KEY --word1 @<i>=WORD1`", in the
       new-root form too (a root-filled seat's WORD1 is the first word
       of the root's child for it, which its holder loads to export
       KEY);
    5. the hot clause that applies, if one does. H-K, H-S and H-N print
       "`--replace @<h>`" and then the clause's **hot flags**; H-R prints
       its hot flags alone. A `create` refusal cites a clause's hot
       flags.
       - **H-K**, @<h> in <R> and the parent kept: "`--hot-child
         <P>:<len>`", followed, in AT47 only, by "`--retire-child
         <P>/<len>/I`" (AT47's H-K lead defines I);
       - **H-S**, @<h> in <R> and the parent replaced, filling seat
         @<p>: "`--hot-child <P'>:<len> --first-hot-child <P'>`";
       - **H-N**, @<h> in <R> and the parent replaced, filling no seat:
         "`--hot-child <P'>:<len> --first-hot-child <P'>`";
       - **H-R**, a room successor with @<h> not in <R> whose shapes use
         @<h>: in AT18, exactly when its hot line prints (the template
         or `--shapes` uses @<h>); in AT21 (2) and in AT47's room
         successor, on a card with a hot seat (`mr` has not seen <file>;
         the predecessor's shapes use @<h>): "`--hot-child <P>:<len>`";
       - none otherwise: a carry-over successor carries a hot seat not
         in <R> as it carries every seat it does not replace (AT84
         refuses `--hot-child` there), and a card with no hot seat has
         no clause;
    6. in AT21 (2) only, "`--shapes <file>`";
    7. "…".
  - **What "…" stands for.** Exactly: the tip (`--height H --time T`);
    `--role`, typed as for any `create`; on a room successor, each kept
    seat's `--keys @<i>=KEY`, its key exported at its new path (the
    export AT76 asks for in AT18 and AT47, and "a new key export for
    every other holder" in AT21 (2)), and, where part 6 did not print,
    its template or `--shapes`; when part 5 printed, the hot child's
    source that the clause's source line names; and, for a new ordinary
    seed whose words the runner holds, that seed in `--seeds`, which
    agrees with its `--word1`. Never a `--replace`, a replaced seat's
    `--keys` or `--word1`, a hot flag, `--retire-child`, `--room`,
    `--root`, `--root-first-card` or `--seat-map`.
  - **Source lines.** The row's hot line ends with its clause's source
    line, which says where the parent seed or the new child comes from:
    - H-K: "with seed <P> in `--seeds`, or with the new child's
      `--hot-record`, `--hot-key` (its records at the four account
      paths and at the new round's hot-seat path <path>) and
      `--hot-parent-passphrase`", ending ", and `--hot-parent-fp <fp>`,
      seed <P>'s master fingerprint" when <P> fills a seat of the card;
    - H-S: "with seed <P'> in `--seeds`, or with the new child's
      `--hot-record`, `--hot-key` (its records at the four account
      paths and at the new round's hot-seat path <path>),
      `--hot-parent-passphrase` and `--hot-parent-fp FP`, FP seed
      <P'>'s master fingerprint"; in the new-root form, when the new
      root fills @<p>, instead: "seed <P'> is the new root's child:
      `create` derives it; give no seed and no records for it";
    - H-N: "with seed <P'> in `--seeds`, listed in your creator role, or
      with the new child's `--hot-record`, `--hot-key` (its records at
      the four account paths and at the new round's hot-seat path
      <path>) and `--hot-parent-passphrase`". It never prints
      `--hot-parent-fp` (<P'> fills no seat), and <P'> is never a root's
      child, in the new-root form too (T11m, SPEC:21817-21822: a root
      makes only letters a non-hot seat takes);
    - H-R: "with seed <P> in `--seeds`, or with that child's
      `--hot-record`, `--hot-key` (its records at the four account
      paths and at the new round's hot-seat path <path>) and
      `--hot-parent-passphrase`", ending ", and `--hot-parent-fp <fp>`,
      seed <P>'s master fingerprint" when <P> fills a seat of the card.
  - **Why `--word1` is always printed.** A `--replace` seat whose letter
    nothing names keeps the predecessor's letter, and `create` reads it
    as a privacy replacement (above). Given a new seed's key, AT15
    refuses that on a card with fingerprints; on a card without them,
    this design names no refusal, and the new seed would sit under the
    old letter. `--word1 @<i>=WORD1` names the new letter whatever the
    seed's source. Beside that seat's seed in `--seeds`, a new root's
    child that derives the seat's key, or the same letter in
    `--seat-map`, it agrees and passes (`check_word1`,
    `crates/mr-codec/src/seeds.rs:1632-1660`).
  - When <R> is empty in `lost-or-stolen`, no command prints.
```

### 5.2 Row texts (exact)

Every changed row's source column gets "; §2.1 successor command (owner
2026-10-13)" and "**Changed by fold r6 (2026-10-13): re-approve.**" The
rows: AT18, AT21, AT43, AT47, AT80, AT81, AT83. Unchanged: AT82, AT84,
AT85, AT86, AT76.

**AT47.** Where column: "lost-or-stolen, runner able to make the
successor, when §2.1's <R> is not empty". The text cell is replaced
whole. Printed in this order, each part when its condition holds:

"next:" Then, on a predecessor without the path convention: "this card
has no path convention: its successor is a full move, every seat at a
new round". Per seat @<i> of <R> but @<h>, in seat order: "seat @<i>: "
followed by AT16's one-letter form for the letter §2.1 gives it. When
the hot clause is H-N: "the hot seat's new parent seed, which fills no
seat: " followed by AT16's one-letter form for <P'>, then "; list it in
your creator role". When either of those printed: "load each new seed's
words on a clean signer (never one that was at the scene); `mr` never
derives a cold seat's key from words". Then AT76 per seat of <R> but
@<h> (on a predecessor without the path convention, AT76 per seat but
@<h>). Then the hot line. For H-K: "seat @<h> is the hot seat: the
successor takes the next hot child of <P>, above index <j>, the stolen
child's, " followed by H-K's source line, then "; `--retire-child
<P>/<len>/I` below names one other child of <P>, I its index: give it
once for each other child your kit notes list on the stolen device's
line and on the line of each device or backup synced with it, and leave
it out when they list none". For H-S: "seat @<h> is the hot seat and its
parent <P> (seat @<p>) is replaced: the successor takes a first hot
child of <P'>, seat @<p>'s new seed, never another child of <P>, "
followed by H-S's source line. For H-N: "seat @<h> is the hot seat and
its parent <P>, which fills no seat, is replaced: the successor takes a
first hot child of the new parent seed <P'>, never another child of <P>,
" followed by H-N's source line. For H-R, reached only on a predecessor
without the path convention: AT18's hot line. Then "then run this: "
followed by the command §2.1's "The successor command" composes. When
its part 4 printed, the prefix is instead "then run this, KEY each
seat's key exported as above and WORD1 its new seed's first word (a seed
you hold may also go in `--seeds`): ". Last, when §2.1's root line
prints: "Or, to give seats <list> a new root's children instead of
ordinary seeds (one new root plate; see \"The root plate is stolen\" in
`mr --help`): make the new root with letters <letters>, and run the same
command with `--root - --root-first-card --seat-map <map>` added after
<chain flags> (after `--room 16` when the command has it), KEY and WORD1
of seats <list> then from the new root's children". When @<p> is in
<list>, this follows: "; the hot seat's new parent <P'> is then the new
root's child: `create` derives it; give no seed and no records for it".
Here <list> and <map> are §2.1's, and <letters> is the letters §2.1 gave
<list>, in the same order. When §2.1's letters step runs short, AT17 (as
§2.1's Letters bullet adapts it) replaces everything after "next:".

**AT18.** Two edits. (1) In the hot line, replace "give `--hot-child
<P>:<len>` with seed <P> in `--seeds`, or that child's `--hot-record`,
`--hot-key` (its records at the four account paths and at the new
round's hot-seat path <path>) and `--hot-parent-passphrase`" (and ", and
`--hot-parent-fp`" when <P> fills a seat)" with "give `--hot-child
<P>:<len>`, " followed by H-R's source line (§2.1 "The successor
command")". (2) Replace "then: "Then run `mr create --supersedes <card
strings> <chain flags> --room 16 …`" (on a card with a hot seat: "`mr
create --supersedes <card strings> <chain flags> --room 16 --hot-child
<P>:<len> …`")." with "then: "Then run " followed by the command §2.1's
"The successor command" composes (a room successor, <R> empty, with H-R
exactly when the hot line above printed)." The printed command is
byte-identical to today's (cell M1).

**AT21.** Replace the span from "a new key export for every other
holder: `mr create --supersedes" through "in their place)" with:

"a new key export for every other holder: make the new root with letters
<letters> and <L+>, then run " followed by the command §2.1's "The
successor command" composes (a room successor in its new-root form, <R>
= <seats>), then ", with the new person's seat added in <file> as seat
@<s>, filled by the new root's child at <L+>". When @<h> is in <seats>,
H-S's new-root source line follows. Definitions: <letters> is the
letters §2.1 gives <seats> but @<h>, in seat order; <L+> and <s> are
§2.1's. When @<h> is not in <seats>, on a card with a hot seat, AT18's
hot line prints before the command (H-R). When §2.1's letters step runs
short, AT17 (as §2.1's Letters bullet adapts it) replaces everything
after "a new key export for every other holder:".

**AT43.** Replace the parenthetical "(<list> includes @<h> when a seat
left with no carrier is the hot parent's)" with "(<list> includes @<h>
when a seat left with no carrier is the hot parent's, or, when the hot
parent fills no seat, when its `ms1@<P>` and `signer@<P>` are both named
with `--destroyed`)".

**AT80.** The text cell is replaced whole (F-A §4's row, both sides):

Parent kept: "`--replace @<h>`: seat @<h> is the hot seat, and the
successor takes the next hot child of seed <P>: give " followed by H-K's
hot flags (without `--retire-child`) and source line (§2.1 "The
successor command"). Parent replaced: "`--replace @<h>`: seat @<h> is
the hot seat, and its parent <P> (seat @<p>) is replaced on this card by
<P'>, so the successor takes a first hot child of <P'>: give " followed
by H-S's hot flags and source line. Seatless, printed when the hot
parent fills no seat and `--hot-child` is absent or names <P>:
"`--replace @<h>`: seat @<h> is the hot seat, and its parent <P> fills
no seat of this card. If only the hot device was taken, give " followed
by H-K's hot flags and source line, then ". If seed <P> may have been
taken, never take another child of it: make a new parent seed at a free
letter (below), list it in your creator role, and give " followed by
H-N's hot flags with LETTER in place of <P'>, then ", LETTER its letter,
" and H-N's source line (with LETTER in place of <P'>); AT16's list form
follows as today. Seatless, `--hot-child` naming a fresh letter <P'>:
"`--replace @<h>`: seat @<h> is the hot seat, and its parent <P>, which
fills no seat of this card, is replaced by <P'>, so the successor takes
a first hot child of <P'>: give " followed by H-N's hot flags and source
line. Last, in every form: "In every form, <len> is the length the run's
`--hot-child` gives, else the predecessor's child length." No
`--retire-child` in any form.

**AT81.** Replace "give `--hot-child <P>:<len>`, with seed <P> in
`--seeds` or with that child's `--hot-record`, `--hot-key` (its records
at the four account paths and at the new round's hot-seat path <path>)
and `--hot-parent-passphrase`" (ending ", and `--hot-parent-fp <fp>`,
seed <P>'s master fingerprint" when <P> fills a seat of this card)" with
"give " followed by H-R's hot flags and source line (§2.1 "The successor
command")". The rest of the row stays. The printed text is unchanged.

**AT83.** Replace "Add `--replace @<h>`, with `--hot-child <P'>:<len>
--first-hot-child <P'>`, <P'> the new seed's letter, and seed <P'> in
`--seeds` or the new child's `--hot-record`, `--hot-key`,
`--hot-parent-passphrase` and `--hot-parent-fp`" with "Add `--replace
@<h>` and " followed by H-S's hot flags, then ", <P'> the new seed's
letter, " and H-S's source line (§2.1 "The successor command")".

**AT84.** Unchanged (r6 M-4 stays `deferred-minor`; §3 point 2).

### 5.3 Other edits (exact)

(a) §7.2 conventions (lines 1549-1551). Replace "`<j>` the predecessor's
child index; `<k>` the index of the child the successor takes (review r4
I-2); `<L>` stays the cold fresh letter." with "`<j>` the predecessor's
child index; `<k>` the index of the child the successor takes (review r4
I-2); `<L>` stays the cold fresh letter; `<map>`, `<L+>`, `<s>` and
`<list>` are §2.1's ("The successor command"). In a successor command,
KEY is a seat's key exported at the path AT76 gives, WORD1 that seat's
new seed's first word (for a seat a new root fills, the first word of the
root's child for it), FP a new parent seed's master fingerprint, and I a
retired child's index (AT47's H-K lead); the user fills each, as
KIT_PLATES."

(b) §7.2 line 1581. Replace "A row's "…" stands for flags the run's own
refusals name (the tip, a key per seat), as in today's texts." with "A
row's "…" stands for flags the run's own refusals name (the tip, a key
per seat), as in today's texts. In a successor command it stands for
exactly what §2.1's "The successor command" lists under "What "…" stands
for", and never for a `--replace`, a replaced seat's `--keys` or
`--word1`, a hot flag, `--retire-child`, `--room`, `--root`,
`--root-first-card` or `--seat-map`."

(c) §7.2 J1 flag list (line 1572). Replace "and `create`'s
`--addendum-to`," with "and `create`'s `--card`, `--addendum-to`,".

(d) §7.2 conventions (lines 1549-1550). Replace "`<P'>` the letter of the
seed that replaces seat `@<p>` on the successor," with "`<P'>` the letter
of the seed that replaces seat `@<p>` on the successor, or, when the hot
parent fills no seat, of the new parent seed (§2.1 "The successor
command", H-N),".

(e) §4.2 procedure 2 step 4 (lines 1130-1137). Replace "then the command
(AT47; walk J-A2-J-A4; review r1 I6); for the hot seat, AT47's hot line
in their place." with "then the one command §2.1's "The successor
command" composes (AT47; walk J-A2-J-A4; review r1 I6); for the hot
seat, its hot line in place of AT76." The rest of the step stays.

(f) §4.2 procedure 3 step 3 (lines 1148-1152). Replace "the hot seat's
new child comes from the seed that replaces its parent, given as
`--hot-child <P'>:<len> --first-hot-child <P'>` (§2.1)." with "the hot
seat's new child comes from the seed that replaces its parent (§2.1 "The
successor command", H-S)."

(g) §2.1 History bullet (lines 354-355). Replace "as AT47, AT80 and AT83
print (review r4 M-1)" with "as the H-S and H-N clauses of "The
successor command" print (review r4 M-1)".

(h) §4.5 output order item 7 (line 1343). Replace "AT47 (next command,
fresh letter, origin path)" with "AT47 (the successor command, §2.1)".

(i) §4.5 "What it computes" (line 1326). Replace "- for `--destroyed`:
the seats left with no carrier, and" with "- for `--destroyed`: the seats
left with no carrier (and, when the hot parent fills no seat, whether its
`ms1@<P>` and `signer@<P>` are both named), and".

(j) §3.2 (line 878). After "Letter A is available to an ordinary seed
when it is fresh." add: "The successor command's letters step skips it
where a new root may make the new seeds (AT21's option (2); AT47's root
line), and in AT47 takes it only when B … P cannot cover them, dropping
the root line (§2.1 "The successor command", Letters)."

(k) Status paragraph and the r6 fold report: review r6's fix texts I-1
(a), I-1 (b) and I-2 are not folded; this rule supersedes them (cells S3,
R1b, N3, K1, K2 of §6 and the drafts' tables show the result).

### 5.4 Texts that become dead (delete when folding)

From the Opus draft §4:
1. Item 1: AT47's whole text cell (replaced, §5.2).
2. Item 2: AT80's last sentence "When `--hot-child` names a fresh letter,
   print the replaced form without "(seat @<p>)" and without
   `--hot-parent-fp`" (the whole cell is replaced, §5.2).
3. Item 4: AT18's two command quotes; AT21's command and its
   parenthetical "(<P'> the new root's mask letter … in their place)".
4. Item 6: §7.2's "…" sentence, replaced as (b), not deleted.

Not dead: item 3 (AT84's remedy order; deferred); item 5 is the status
note (k), not a deletion.

From the Fable draft §5:
5. Item 2: AT80's flag spellings in all three forms (subsumed by the
   whole-cell replacement; both round-B lists omitted it, §4 item 7).
6. Item 3: AT83's "with `--hot-child <P'>:<len> --first-hot-child <P'>`,
   <P'> the new seed's letter, and seed <P'> in `--seeds` or the new
   child's `--hot-record`, `--hot-key`, `--hot-parent-passphrase` and
   `--hot-parent-fp`".
7. Item 6: AT81's source clause (replaced by reference; printed text
   unchanged).
8. Item 8, its procedure-3 half only: step 3's "given as `--hot-child
   <P'>:<len> --first-hot-child <P'>`". Procedure 2's `--keys @<i>=KEY`
   sentence stays (§3 point 6).
9. Item 9: the History bullet's "as AT47, AT80 and AT83 print".
10. Item 4's hot-line half: AT18's hot line's flag spelling, replaced by
    H-R's source line (§5.2 AT18 edit 1).

Also removed with item 1: the r5 I-2 text folded at `aff50afd` (inside
AT47's cell).

### 5.5 Deferred minors the fold absorbs, and those it leaves

**Absorbed (close in FOLLOWUPS when folding, citing this file):** r5 M-1
(the kept test reads <R>, AT43's list included), r5 M-5 (H-N's <P'> is
never a root's child; no root parenthetical remains), r5 N-4 and N-5
(AT80's and AT47's spelled sources are gone; one source line per clause),
r5 I-2's letter collision (the letters step gives distinct letters,
structurally); r6 M-3 (the seatless carrierless parent is H-N, not H-K),
r6 N-3 (<len> defined in AT80's last sentence).

**Left deferred, unchanged:** r4 M-7, M-9, M-11, M-12, N-3; r5 M-2, M-3,
M-4, N-1, N-2, N-3, S-2 (AT80's list path remains); r6 M-1, M-2, M-4
(AT84), N-1, N-2.

### 5.6 FOLLOWUPS lines (new)

1. `owed-to-spec` (J1): `--role` on a `create --supersedes` run. The
   composed command's "…" holds `--role` typed as for any `create`; the
   J1 spec decides whether a successor may read roles from the
   predecessor and what `create` does with a role that names a replaced
   seat's old letter (refuse, or remap to the seat's new letter).
2. `owed-to-spec` (J2): T16 on a `--supersedes --root -` run. The
   composed command prints `--seat-map <map>`; the J2 spec adds the
   refusal of a kept seat whose map letter differs from the
   predecessor's (a hand-edited map would otherwise bind a seat wrongly),
   and decides O31 beside it.
3. The r6 Minors and Nits entry (`mr-fold-j-design-r6-deferred-minors`,
   to be filed with the fold): M-1, M-2, M-4, N-1, N-2 `deferred-minor`;
   M-3 and N-3 closed by this fold (§5.5). M-4 carries the owner's note
   from §7.

### 5.7 Open questions, with the agreed answer

| question | agreed answer |
|---|---|
| Who assigns a new seed's letter | `mr`: lowest free letter, seat order, H-N's <P'> after the seats, AT21 (2)'s <L+> last (§5.1 Letters). |
| Letter A where a root may make the seeds | skipped; in AT47, taken only when B … P cannot cover, and the root line then does not print (§2). |
| AT21 (2)'s new seat | `@<s>`, <s> the predecessor's number of seats; <L+> at @<s> in <map>. **Owner confirms with the row** (§7). |
| Seatless parent, every carrier destroyed, phone fine (O-1, N6) | @<h> joins <R>, H-N; AT43's parenthetical and §4.5 say so. |
| Letters exhausted (O-2, X5) | AT17, list form, in place of the row's lines after its opener. |
| `--role` on a successor (O-3, OQ4) | in "…" as typed; FOLLOWUPS line 1. |
| T16 on `--supersedes --root -` (OQ3) | map printed; FOLLOWUPS line 2. |
| <R> empty (OQ5) | no command, no extra line. |
| Card without the path convention (OQ2, U1) | AT47 composes a room successor with the one-line lead; H-R when the card has a hot seat not in <R>. |
| `--retire-child` form | literal `--retire-child <P>/<len>/I`, AT47 H-K only, defined in its lead (controller fact 1). |
| `--word1` on a root-filled seat | printed (§3 point 1). |
| AT84 (r6 M-4) | deferred (§3 point 2). |
| r6 I-1 (a), (b), I-2 | not folded; superseded (§5.3 (k)). |

### 5.8 Example cards for the fold's case table (relabelled)

No root makes A, so every example with "a root made A" is relabelled:
- **S** (seat parent): @0 = A (ordinary), @1 = B (the hot parent), @2 hot
  = child B/24/3. Root variant: the root made B only (mask {B}).
- **T** (seat parent, A free): @0 = C (ordinary), @1 = B (root-made,
  mask {B}), @2 hot = child B/24/3. Used: B, C and the hot child's
  letter; A free.
- **N** (seatless parent): @0 = A, @1 = C, @2 hot = child B/24/3, B fills
  no seat. Root variant: the root made C only.
- **V** (AT21 (2) with the root not making the parent): @0 = B
  (root-made, mask {B}), @1 = C (ordinary, the hot parent), @2 hot =
  child C/24/3.
- **U** (B1): the chain's cards, retired included, have used B … O; @0 =
  N and @1 = O are root-made (mask {N, O}), @2 hot = child N/24/3; A and
  P free.

---

## 6. Cells re-walked against the final text

C0 = `mr create --supersedes <card strings> <chain flags>`; G(i) =
`--replace @i --keys @i=KEY --word1 @i=WORD1`. Columns: WC, WB, UR, TK,
CH as in §3. Only cells the text changed since round A, or that a
decision above touches.

| # | card, input | <R>, clause, letters | composed command (parts 2-7) and lead | WC | WB | UR | TK | CH |
|---|---|---|---|---|---|---|---|---|
| S3r | S (root made B), `root --root-letters B` | {@1, @2}; H-S; @1 = C (A used), P' = C | G(1) `--replace @2 --hot-child C:24 --first-hot-child C` …; H-S source line (seed C or records + FP). Root line: "seats @1 … letters C … `--root - --root-first-card --seat-map A,C,hot` added after <chain flags>, KEY and WORD1 of seats @1 then from the new root's children; the hot seat's new parent C is then the new root's child: `create` derives it; give no seed and no records for it". T11m: mask {C} at @1. `check_word1(@1)`: WORD1 from the root's child C agrees with map C. | no | no | no | no | no (C13: one source instruction per route) |
| S3r' | T (A free), `root --root-letters B` | {@1, @2}; H-S; skip A: @1 = D (B, C used) | as S3r with D; root line "letters D … `--seat-map C,D,hot`". Without the skip the root line would read "letters A": UR. | no | no | no | no | no |
| U1 | U, `root --root-letters N,O` | {@0, @1, @2}; H-S; skipping A only P is free for two seats, so the step takes A, P; P' = A | G(0) G(1) `--replace @2 --hot-child A:24 --first-hot-child A` …; no root line (condition (iii) fails); no AT17. Under the unamended skip: AT17 "no letter is free for seat @1 … The way out is a new seed set", a wrong instruction and no command (B1). | no | no | no | no | no |
| X5 | S, `signer@0 signer@1`, one letter free | {@0, @1, @2}; @0 gets it, @1 none | AT17 "no letter is free for seat @1: a set has 16 letters …" in place of everything after "next:" (list form; with H-N short as well: "for seat @1 and the hot seat's new parent seed"). | — | — | refusal | — | no |
| M3 | S (root made B), AT21 (2) | <seats> = {@1, @2}; H-S; skip A: @1 = C, P' = C, <L+> = D, @<s> = @3 | `--room 16 --root - --root-first-card --seat-map A,C,hot,D` G(1) `--replace @2 --hot-child C:24 --first-hot-child C --shapes <file>` …; "…" holds @0's `--keys @0=KEY` (C15/C14: the kept seat's export, though no AT76 line prints), the tip and `--role`. Lead: "make the new root with letters C and D"; H-S new-root source line follows the command. T11m: C at @1, D at @3. | no | no | no (O-B's "one per AT76 line" would leave "…" keyless: UR) | n/a | no |
| M4 | V, AT21 (2) | <seats> = {@0}; @<h> not in <seats>; H-R; skip A: @0 = D, <L+> = E, @<s> = @3 | AT18's hot line, then `--room 16 --root - --root-first-card --seat-map D,C,hot,E` G(0) `--hot-child C:24 --shapes <file>` …; "…" holds @1's `--keys @1=KEY`. T11m: D at @0, E at @3; AT82 third form passes. | no | no | no | n/a | no |
| M1 | S, AT18 | ∅; H-R | `--room 16 --hot-child B:24` …, byte-identical to today's; "…" holds @0's and @1's `--keys`. AT18's hot line now ends with H-R's source line (fp named, as AT81). | no | no | no | n/a | no |
| S1 / K1 | S, `hot` (K1: N, `hot signer@0`) | {@2} ({@0, @2}); H-K | `--replace @2 --hot-child B:24 --retire-child B/24/I` … (K1: G(0) first); lead defines I and says to leave the flag out when the notes list none. Run with I unfilled: a refusal naming `--retire-child`; a bare placeholder would be read as the template (controller fact 1). | no | no | no, once filled | no | no |
| S2 | S, `signer@1` | {@1, @2}; H-S; @1 = C | G(1) `--replace @2 --hot-child C:24 --first-hot-child C` …; `--word1 @1` agrees with seed C in `--seeds`, or stands alone in the record form. Unchanged from O-B. | no | no | no | no | no |
| N5 / N6 | N, `--destroyed signer@B --destroyed ms1@B` (N5: with `hot`) | {@2}; H-N (both carriers named); P' = D | `--replace @2 --hot-child D:24 --first-hot-child D` …; lead: AT16's one-letter form for D "; list it in your creator role", H-N's source line. `--destroyed @B` is refused (AT35, letter form). | no | no | no | no | no |
| N7r | N (root made C), `root --root-letters B,C` (B mistyped) | {@1, @2}; H-N (B in `--root-letters`, `root` plain); skip A: @1 = D, P' = E | G(1) `--replace @2 --hot-child E:24 --first-hot-child E` …; root line "seats @1 … letters D … `--seat-map A,D,hot`"; E stays an ordinary seed in `--seeds`, listed in the creator role (H-N never switches source). T11m: mask {D} at @1; E outside the mask. | no | no | no | no | no |
| R-U1 | card without the path convention, `signer@0`, hot kept | {@0}; room successor; H-R (card has a hot seat) | lead "this card has no path convention: …"; `--room 16` G(0) `--hot-child B:24` …; AT76 per seat but @<h>; "…" holds @1's `--keys`. | no | no | no | no | no |
| K1' | user hand-drops `--replace @2` from K1's command | — | AT84 fires with today's remedy order; the printed command never reaches it. Deferred (§3 point 2); owner note §7. | — | — | refusal | deferred | — |
| V4 | N, user types `--replace @2`, no `--hot-child` | AT80 seatless | branch 1: H-K's hot flags and source line; branch 2: H-N's with LETTER, AT16's list. Owner-ruled residual on branch 1. | no | no | after one refusal | residual | no |

Every other cell of O-B §4.4, F-B §3.3 and the two round-A tables
composes the same command under this text as under the round-B texts it
is merged from. Totals over the cells above: WC 0, WB 0, UR 0 (every
refusal cell is a refusal, not a mis-print), TK 0 beside the owner-ruled
residual (V4 branch 1) and the deferred K1', CH 0 beside the
owner-confirmed `@<s>`.

---

## 7. For the owner (not disputed between the sides)

1. **AT21 (2)'s `@<s>`**, "<s> the predecessor's number of seats" (the new
   seat appended), is new text both sides accept; it needs the owner's
   confirmation with the row's re-approval.
2. **r6 M-4 (AT84's remedy order) stays deferred** under the standing
   Minor rule. The one path to a lost key through it is a user who edits
   the printed command to drop `--replace @<h>` and then follows AT84's
   first remedy (K1'). The owner may wish to raise its priority in
   FOLLOWUPS without reopening this fold; O-B §4.2 holds a ready rewrite.

**DISPUTED: none.** If the Opus side objects to a point above, the
objection and this file's text go to the owner side by side.
