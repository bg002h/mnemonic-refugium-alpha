# Fold J r6 consensus round B: the Opus side's final positions

Branch `spec/fold-j`, head `46ae8bfb`. `DESIGN_fold_J.md` is unchanged
since `24fa3143` (line numbers below hold at both). Inputs: the two drafts
(`fold-j-r6-composition-rule-opus.md` = O, `-fable.md` = F) and the two
round-A reports (`fold-j-r6-consensus-opus-on-fable.md` = OA,
`fold-j-r6-consensus-fable-on-opus.md` = FA). No tracked file edited.

**Counts: 40 points. AGREED 28, CONCEDE 8, HOLD 4.** The two round-A
reports crossed on four points, each side conceding to the other's
original (C3, C8, C18, C26). I take Fable's round-A position on all four.

**Machine checks run for this round** (`target/debug/mr`, built at
`24fa3143`):
- SPEC:13738: "a **15-bit mask**, one bit per letter B … P". A root never
  makes A, which confirms FA's new defect.
- `mr create --help`: `--seat-map <letters>` is "One seed letter per stored
  seat, comma-separated".
- `rootrun.rs:263-288` (T11m): the seat letters are read from `--seat-map`
  alone, excluding the hot seat. A mask letter that the map does not place
  is refused (`t11m_general`). This is the C6 cell.
- `seeds.rs:1632-1660` (`check_word1`): a `--word1` is compared with the
  map letter and with a given seed's letter, and refused only when they
  disagree. So `--word1` beside a root-filled seat whose letter is in
  `--seat-map` passes (C3).
- `mr create RETIRE_CHILDREN` gives "not a template: the argument looks
  like a bare word". `mr create --retire-child B/24/I` gives "create needs
  a template", so the `I` is not checked first. Neither placeholder
  produces a refusal that names the problem. C8 is therefore a matter of
  taste, and I concede it.
- DESIGN:1608 (AT23) prints `--supersedes --root - --root-first-card
  --replace …`. This is the one row in §7.2 that is not a successor
  command and has "…" inside its flags (C16).
- DESIGN:1606 (AT21) already uses "root <n>". OA's "@<n>" for the new seat
  collides with it (C7).
- The anchors are DESIGN:390 ("… leads with it (AT18).") and
  DESIGN:392 ("**Why O1 was needed.**").

---

## 1. The points

"O-A" is the Opus round-A position and "F-A" the Fable round-A position.
"Final" is mine.

| # | point | O-A | F-A | final |
|---|---|---|---|---|
| C1 | Who picks a new seed's letter | `mr`: lowest free letter, in seat order, H-N's <P'> last | same (conceded to O) | **AGREED** |
| C2 | Fingerprint of a new parent seed in the source line | `FP`, filled by the user | `FP` (F-A's merged H-S line) | **AGREED** |
| C3 | `--word1` for a seat the new root fills | drop it (conceded to F) | keep it (conceded to O) | **CONCEDE**: keep it. `check_word1` passes it beside the map letter. The holder has WORD1, because they load that child's words to export KEY. Keeping it makes the root line a pure insertion, with no "drop the `--word1` of …" edit. |
| C4 | Print `--seat-map <map>` literally in the root form | yes | yes | **AGREED** |
| C5 | Where `--seat-map` goes | part 6, after `--shapes` | part 3, with `--root - --root-first-card` | **CONCEDE**: part 3. The root line then adds one contiguous span. |
| C6 | AT21's map includes the new person's seat | yes (`<N>` last) | no ("one letter per stored seat of the predecessor") | **HOLD**. Cell M3: T11m (`rootrun.rs:263-288`) refuses mask letter <L+> because no seat in the map takes it. F-A's AT21 command cannot run as printed. |
| C7 | Names for AT21's new letter and new seat | `<N>`, `@<n>` | `<L+>`; the seat is not named | **CONCEDE** `<L+>`. Fix to my own text: `@<n>` collides with AT21's "root <n>", so the seat is `@<s>`, where <s> is the predecessor's number of seats. |
| C8 | Retire flags in the command | literal `--retire-child <P>/<len>/I` plus a sentence (conceded to F) | `RETIRE_CHILDREN` (conceded to O) | **CONCEDE**: `RETIRE_CHILDREN`. Neither form gives a useful refusal when run unfilled (checked above), and KIT_SEAT_CHECKS (AT4) is the precedent for a capital that stands for zero or more flags. |
| C9 | <R> on a run that mixes plain and `--destroyed` items | union of AT41's and AT43's lists | union | **AGREED** |
| C10 | Seatless hot parent whose every carrier is destroyed | @<h> joins <R> (H-N); AT43 must match | same; AT43 and §4.5 must match | **AGREED**. AT43 takes F-A's wording. §4.5 gets F-A's edit (it was not written out; the exact text is in §4.3 below). |
| C11 | When AT47's root line prints | <R> holds every seat root <n> made, `root` named plain or with `--destroyed` | same | **AGREED** |
| C12 | Root line names the root's letters | yes | yes | **AGREED** |
| C13 | Root line switches H-S's source to "the new root's child" when the root fills @<p> | yes ("H-S's root clause replaces its source sentence") | absent from F-A's AT47 ("everything else as Opus §2") | **HOLD**. Cell S3r: the hot lead printed before the command says "with seed <P'> in `--seeds`, or … `--hot-parent-fp FP`". A user who follows the root line still gets that lead, so they hold two contradictory source instructions for <P'>. That is a choice left to the user. |
| C14 | "…" is enumerated, with an exclusion list | yes | yes | **AGREED** |
| C15 | "…" holds a room successor's kept-seat `--keys`, and `--seeds` for a new seed that is held | yes | no: the list is "exactly" without them | **HOLD**. Cell M1 (AT18): every kept seat needs its new-round key. F-A's "exactly" list leaves it out, so the composed command has no keys. Cell S2 (AT47): "a seed you hold may also go in `--seeds`" contradicts an "exactly" list without `--seeds`. |
| C16 | Scope of §7.2's "…" sentence | the old meaning stays for other rows; successor commands get the exact list | every row's "…" is the successor list, and never `--replace` | **HOLD**. Cell AT23 (DESIGN:1608): `--replace …` is a "…" after `--replace`. F-A's global sentence forbids that, so the implementer must decide what AT23 prints. |
| C17 | `--shapes <file>` inside AT21's command | in | in (conceded) | **AGREED** |
| C18 | AT84's remedy order (r6 M-4) | defer (conceded to F) | rewrite, `--replace @<h>` first (conceded to O) | **CONCEDE**: rewrite. F-A's cell K1': following AT84's first remedy literally keeps the stolen child, which is a thief key. The owner's minors rule is the one reason to defer. The cost is one re-approved row next to rows this fold re-approves anyway. |
| C19 | AT80, AT81 and AT83 cite the clauses and spell no flags | yes | yes; F-A writes out AT80's row | **AGREED** (F-A's AT80 text) |
| C20 | H-N's source line always names the creator role | yes | yes | **AGREED** |
| C21 | Card without the path convention: AT47 composes a room successor | yes | yes | **AGREED** |
| C22 | Flag order: per seat `--replace --keys --word1` | yes | yes | **AGREED** |
| C23 | Lead lines live in the AT rows (approval table) | yes | yes, except F-A's §2.1 "The kind" quotes AT47's path-convention lead | **AGREED**. The quote moves into AT47, and §2.1 points to it. |
| C24 | Seatless parent lead says "replaced", not "compromised" | yes | yes | **AGREED** |
| C25 | The records-path clause in every source line | yes | yes (one shared definition) | **AGREED**. Each source line is written out in full, so the implementer does not have to expand "the new child's records". |
| C26 | §4.2 procedure 2 step 4 text | F's text | O's text | **CONCEDE**: O's original (F-A's choice). Procedure 3 step 3, History and §4.5 item 7 are AGREED as F-A gives them. |
| C27 | `create --card` missing from §7.2's J1 flag list | add | add | **AGREED** |
| C28 | Named clauses H-K, H-S, H-N, H-R | yes | yes | **AGREED** |
| C29 | Scope is texts `mr` prints, not runs the user composes | yes | yes | **AGREED** |
| C30 | Letters run out | AT17 for the first seat without a letter | AT17 "for seats <list>", in place of AT16, AT76 and the command | **CONCEDE**: F-A's list form, plus "the hot seat's new parent seed" when <P'> is the one short (F-A's text does not cover that case). |
| C31 | Letter A in the root form (FA's new defect) | — | skip A in a run whose root line can print, and in AT21 (2) | **AGREED, amended**. New defect B1 (§2): the skip must fall back. |
| C32 | `RETIRE_CHILDREN` only in AT47; AT80 prints none | yes | yes | **AGREED** |
| C33 | <R> empty: no command and no extra line | yes | yes | **AGREED** |
| C34 | `--role` on a successor | stays in "…"; FOLLOWUPS line, question left open | stays in "…"; J1 records "roles are typed anew" | **CONCEDE**: decide it (Sonnet-proof rule). |
| C35 | T16 on a `--supersedes --root -` run | print the map; J2 adds a refusal for a kept seat whose map letter differs | print the map; J2 decides whether T16 binds | **AGREED** on the rule. J2's kept-letter check goes to FOLLOWUPS as `owed-to-spec`, because a wrong kept letter in a hand-edited map would bind a seat wrongly. |
| C36 | F's S4 "(WORD1's letter)" pointing at nothing in the root form | defect | moot once letters are assigned | **AGREED** (moot) |
| C37 | Insertion anchor at lines 390 and 392 | yes | yes | **AGREED** |
| C38 | `<len>` defined in AT80 (r6 N-3) | yes | yes | **AGREED** |
| C39 | Deferred minors absorbed: r5 M-1, M-5, N-4, N-5; r6 M-3, M-4, N-3; r5 I-2's collision. S-2 stays deferred | yes, with M-4 following C18 | yes | **AGREED** |
| C40 | r6 fix texts I-1 (a), I-1 (b) and I-2 are not folded | yes | yes | **AGREED** |

---

## 2. Defects, and where each is resolved

**Fable's new defect (letter A).** Both drafts' letters step could give A
to a seat that the root line then asks a new root to make. No mask holds
A (SPEC:13738). This is resolved by C31 in the Letters bullet: the step
skips A in AT21 (2), and in an AT47 run whose root line's other conditions
hold.

**B1, new in this round, a defect in that fix.** Take a chain that has
used every letter but A and P, with a root line that can print and two
seats of <R> but @<h>. With A skipped, only P is free, so F-A's text
prints AT17: "no letter is free … The way out is a new seed set". That
tells a theft victim to abandon the set, when the ordinary route (A and
P) works. This is a wrong instruction, and no command is printed. Fix, in
the Letters bullet: when B … P cannot cover the step, it takes A as usual
and the root line does not print. AT21 (2) has no ordinary route, so it
still prints AT17.

**Defects found in round A, and their resolution:**

| defect | found by | in | resolved by |
|---|---|---|---|
| AT76's <L> cannot be filled under LETTER | OA #1 | F | C1 |
| `<fp>` cannot be filled for a new parent seed | OA #2 | F | C2 |
| "AT41's or AT43's list": a mixed run carries stolen @0 (thief key) | OA #6 | F (and today's AT47) | C9 |
| "…" excludes the kept-seat keys a room successor needs | OA #10 | F | C15 (still held against F-A's merge) |
| H-N creator role missing on AT80's fresh-letter form | OA #14 | F | C20 |
| F's R text is wider than AT43's parenthetical | FA §2 | F | C10 |
| Insertion anchor two lines off | OA | F | C37 |
| T16 refuses a root form with no `--seat-map` | OA #4, FA #11 | O | C4, C5 |
| Carry-over command on a card without the path convention | FA #14 | O | C21 |
| AT80 (b) spells H-N a third time | FA #8 | O | C19 |
| No root pointer on `--destroyed root` plus every root seat | OA #8, FA #10 | O | C11 |
| N6: the hot child is left with no parent seed | OA #7 | O | C10 |
| X5: letters run out | O O-2 | O | C30 |
| `RETIRE_CHILDREN` read as a template when run | OA | O | C8 (accepted as a placeholder, like KIT_SEAT_CHECKS) |
| F's AT21 "resolved" has no `--word1` or `--seat-map` | FA §1 | F | C3, C4 |
| Letter A in the root form | FA | both | C31, B1 |
| `@<n>` collides with "root <n>" in AT21 | this round | OA's merge | C7 |
| AT21's map omits the new seat (T11m) | this round | FA's merge | C6 |
| Root line does not switch H-S's source | this round | FA's merge | C13 |
| "Exactly" list contradicts AT47's "may also go in `--seeds`" | this round | FA's merge | C15 |
| A global "…" sentence contradicts AT23 | this round | FA's merge | C16 |
| §2.1 quotes a printed lead that has no AT row | this round | FA's merge | C23 |
| "<R> holds every seat `--root-letters` names": `--root-letters` names letters, not seats | this round | FA's merge | Reworded: "every seat whose letter `--root-letters` names" |
| The drafts' example cards have a root that made A | this round | O §3, OA | Not a rule defect. The fold's case table must relabel them (for example, a root that made B and C). |

---

## 3. The final §2.1 rule text (exact)

**Where.** In `design/DESIGN_fold_J.md` §2.1, add a new last bullet to the
**Successor** list, after the bullet that ends "The no-room refusal leads
with it (AT18)." (line 390) and before the blank line and "**Why O1 was
needed.**" (line 392).

**Text (insert verbatim).**

```
- **The successor command** (owner 2026-10-13, after review r6). Every
  `mr create --supersedes` command a text prints (AT18, AT21's option
  (2), AT47) is the one command this rule composes, and the hot flags a
  `create` refusal prints for one (AT80, AT81, AT83) are the hot flags
  of this rule's clauses; those rows give their own lead lines and point
  here, and no row spells a flag of its own. A text prints one such
  command, never two. The `--replace` set is what keeps a thief's key
  off the successor, and `create` cannot check it: no refusal names a
  compromised seat that is not in `--replace`. So the command spells out
  every flag below, and its closing "…" stands only for what the "…"
  bullet lists.
  - **Inputs.**
    - **<R>, the replaced seats.** In `mr lost-or-stolen`: every seat
      AT41 lists and every seat AT43 lists, each once (one run may name
      plain and `--destroyed` items together; §4.5 "What it computes").
      @<h> is among them when `hot` is named plain, when the hot parent
      is among the thief's seeds, when a seat left with no carrier is
      the hot parent's, and, for a parent that fills no seat, when every
      carrier of its seed is named with `--destroyed` (AT43's test for a
      seat's seed, applied to the letter items `@<P>`, `ms1@<P>` and
      `signer@<P>`). Each seat of <R> but @<h> gets a new seed. In AT21
      (2): <seats>, every seat root <n> made, @<h> included when root
      <n> made its parent; each gets a new root's child. In AT18: none.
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
      every carrier of seed <P> is named with `--destroyed` (as above).
      *Kept* otherwise. A `create` refusal reads the fate from its own
      run (AT80).
    - **The root line.** In AT47 only. It prints when `root` is named
      (plain or with `--destroyed`), <R> holds every seat whose letter
      `--root-letters` names (§3.3: a new root backs every root-made seat
      or none), and the letters step below gives those seats letters
      without A. <list> is the seats of <R> but @<h> whose letters
      `--root-letters` names.
  - **Letters.** In `lost-or-stolen` and AT21 (2), each seat of <R> but
    @<h>, in ascending seat order, takes a fresh letter (§3.2): the
    lowest letter that no card given to the run names and that no
    earlier seat of <R> took. When the hot clause is H-N, the new parent
    seed <P'> takes the next such letter; when it is H-S, <P'> is the
    letter seat @<p> took. In AT21 (2), the new person's seat then takes
    the next such letter, <L+>. The step skips A in AT21 (2), and in an
    AT47 run whose root line's first two conditions hold, because a
    root's mask holds only B … P (SPEC:13738) and the root line reuses
    these letters. If B … P cannot cover that AT47 run, the step takes A
    as usual and the root line does not print. When fewer letters are
    free than the step then needs, the row prints, in place of its AT16
    lines, its AT76 lines and the command, AT17 with "for <what>" in
    place of "for seat @<i>", <what> listing, joined by "and", "seat
    @<i>" for each seat the step could not give a letter and "the hot
    seat's new parent seed" when <P'> got none; the rest of the row's
    output prints as before. In a `create` refusal, <P'> is the letter
    the run gives seat @<p>, or the fresh letter `--hot-child` names.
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
       "`--replace @<i> --keys @<i>=KEY --word1 @<i>=WORD1`";
    5. the hot clause that applies, if one does. H-K, H-S and H-N print
       "`--replace @<h>`" and then the clause's **hot flags**; H-R prints
       its hot flags alone. A `create` refusal cites a clause's hot
       flags.
       - **H-K**, @<h> in <R> and the parent kept: "`--hot-child
         <P>:<len>`", followed, in AT47 only, by "RETIRE_CHILDREN";
       - **H-S**, @<h> in <R> and the parent replaced, filling seat
         @<p>: "`--hot-child <P'>:<len> --first-hot-child <P'>`";
       - **H-N**, @<h> in <R> and the parent replaced, filling no seat:
         "`--hot-child <P'>:<len> --first-hot-child <P'>`";
       - **H-R**, a room successor with @<h> not in <R>, exactly when
         its shapes (the template, `--shapes` or <file>) use @<h>, which
         is when AT18's hot line prints: "`--hot-child <P>:<len>`";
       - none otherwise: a carry-over successor carries a hot seat not
         in <R> as it carries every seat it does not replace (AT84
         refuses `--hot-child` there), and a card with no hot seat has
         no clause;
    6. in AT21 (2) only, "`--shapes <file>`";
    7. "…".
  - **What "…" stands for.** Exactly: the tip (`--height H --time T`);
    `--role`, typed as for any `create` (a successor's roles are typed
    anew); on a room successor, each kept seat's `--keys @<i>=KEY`, one
    per AT76 line the row prints, and, where part 6 did not print one,
    its template or `--shapes`; when part 5 printed, the hot child's
    source that the clause's source line names; and, for a new ordinary
    seed whose words the runner holds, that seed in `--seeds`, which
    agrees with its `--word1`. Never a `--replace`, a replaced seat's
    `--keys` or `--word1`, a hot flag, `RETIRE_CHILDREN`,
    `--retire-child`, `--room`, `--root`, `--root-first-card` or
    `--seat-map`.
  - **Source lines.** The row's hot line prints its clause's source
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
    - H-R: AT18's hot line.
  - **Why `--word1` is always printed.** A `--replace` seat whose letter
    nothing names keeps the predecessor's letter, and `create` reads it
    as a privacy replacement (above). Given a new seed's key, AT15
    refuses that on a card with fingerprints; on a card without them,
    this design names no refusal, and the new seed would sit under the
    old letter. `--word1 @<i>=WORD1` names the new letter whatever the
    seed's source. Beside that seat's seed in `--seeds`, a new root's
    child that derives the seat's key (WORD1 is then that child's first
    word, which its holder loads to export KEY), or the same letter in
    `--seat-map`, it agrees and passes (`check_word1`,
    `crates/mr-codec/src/seeds.rs:1632-1660`).
  - When <R> is empty in `lost-or-stolen`, no command prints.
```

---

## 4. Row texts and other edits: where each comes from

### 4.1 Source table

| target | source | final changes |
|---|---|---|
| §2.1 bullet | F-A's merged §4 (O's structure) | §3 above. Changes from F-A: C3 (`--word1` always, root-child sentence), C6/C7 (map includes `<L+>` at `@<s>`), C8 kept, C13, C15, C23 (lead quote moved to AT47), C25 (source lines written out), C30, B1, "every seat whose letter" |
| AT47 | O §2, with OA and F-A amendments | §4.2 below |
| AT18 | O §2 | verbatim (span replacement, H-R exactly when the hot line prints) |
| AT21 | O §2 | §4.2 below (`<L+>`, `@<s>`, map, source line, AT17) |
| AT43 | F-A | "(<list> includes @<h> when a seat left with no carrier is the hot parent's, or, when the hot parent fills no seat, when every carrier of its seed is named)" |
| AT80 | F-A §4 row text | verbatim |
| AT81 | F-A §4 / F §2 | verbatim |
| AT83 | F-A | "… Add `--replace @<h>` and " followed by H-S's hot flags, <P'> the new seed's letter, and H-S's source line (§2.1 "The successor command") |
| AT84 | O §2 | verbatim (C18) |
| AT82, AT85, AT86 | — | unchanged |
| §7.2 conventions | O §1 (a), less its H-N sentence (moved to (d)) | §4.3 (a) |
| §7.2 "…" sentence | merged: O's scope plus F's list | §4.3 (b) (C16) |
| §7.2 J1 flag list | OA | §4.3 (c) |
| §7.2 `<P'>` definition | F-A | §4.3 (d) |
| §4.2 procedure 2 step 4 | O §1 | verbatim (C26) |
| §4.2 procedure 3 step 3 | F-A | §4.3 (e) |
| §2.1 History bullet | F-A | §4.3 (f) |
| §4.5 output order item 7 | F | §4.3 (g) |
| §4.5 "What it computes" | F-A (unwritten there) | §4.3 (h) (C10) |
| Dead texts | O §4 items 1-6 and F §5 items 3, 6, 8, 9 | unchanged lists |
| FOLLOWUPS | new | `owed-to-spec` (J2): a `--supersedes --root -` run refuses a kept seat's `--seat-map` letter that differs from the predecessor's (C35). r6 M-4 is closed by AT84 (C18). |

### 4.2 Row texts (exact)

**AT47.** Where column: "lost-or-stolen, runner able to make the
successor, when §2.1's <R> is not empty". Text, printed in this order,
each part when its condition holds:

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
child's, " followed by H-K's source line, then "; RETIRE_CHILDREN below
is `--retire-child <P>/<len>/I` once for each other child I your kit
notes list on the stolen device's line and on the line of each device or
backup synced with it; leave it out when they list none". For H-S: "seat
@<h> is the hot seat and its parent <P> (seat @<p>) is replaced: the
successor takes a first hot child of <P'>, seat @<p>'s new seed, never
another child of <P>, " followed by H-S's source line. For H-N: "seat
@<h> is the hot seat and its parent <P>, which fills no seat, is
replaced: the successor takes a first hot child of the new parent seed
<P'>, never another child of <P>, " followed by H-N's source line. For
H-R, which is reached only on a predecessor without the path convention:
AT18's hot line. Then "then run this: " followed by the command §2.1's
"The successor command" composes. When its part 4 printed, the prefix is
instead "then run this, KEY each seat's key exported as above and WORD1
its new seed's first word (a seed you hold may also go in `--seeds`): ".
Last, when §2.1's root line prints: "Or, to give seats <list> a new
root's children instead of ordinary seeds (one new root plate; see \"The
root plate is stolen\" in `mr --help`): make the new root with letters
<letters>, and run the same command with `--root - --root-first-card
--seat-map <map>` added after <chain flags> (after `--room 16` when it
has one), KEY and WORD1 of seats <list> then from the new root's
children". When @<p> is in <list>, this follows: "; the hot seat's new
parent <P'> is then the new root's child: `create` derives it; give no
seed and no records for it". Here <list> and <map> are §2.1's, and
<letters> is the letters §2.1 gave <list>, in the same order. When §2.1's
letters step runs short, AT17 replaces everything from the first "seat
@<i>: " line through the root line, as §2.1 says.

**AT21.** Replace the span from "a new key export for every other
holder: `mr create --supersedes" through "in their place)" with:

"a new key export for every other holder: make the new root with letters
<letters> and <L+>, then run " followed by the command §2.1's "The
successor command" composes (a room successor in its new-root form, <R>
= <seats>), then ", with the new person's seat added in <file> as seat
@<s>, filled by the new root's child at <L+>". When @<h> is in <seats>,
H-S's new-root source line follows. Definitions: <letters> is the
letters §2.1 gives <seats> but @<h>, in seat order; <L+> and <s> are
§2.1's. When @<h> is not in <seats>, on a card with a hot seat whose
shapes use @<h>, AT18's hot line prints before the command. When §2.1's
letters step runs short, AT17 replaces everything after "a new key export
for every other holder:".

**AT84** (O §2, verbatim): "`--hot-child`: this successor keeps seat
@<h>'s hot child and its key, as it keeps every seat not in `--replace`.
If the hot device, or any device or backup synced with it, was lost or
stolen, or its parent seed may have been taken, add `--replace @<h>` for
a new child (`mr lost-or-stolen` prints the whole command); otherwise
drop `--hot-child`, or give `--room` for a room successor, which derives
the same child at a new round"

Every changed row's source column gets "; §2.1 successor command (owner
2026-10-13)" and "**Changed by fold r6 (2026-10-13): re-approve.**".

### 4.3 Other edits (exact)

(a) §7.2 conventions. Replace "`<j>` the predecessor's child index; `<k>`
the index of the child the successor takes (review r4 I-2); `<L>` stays
the cold fresh letter." with "`<j>` the predecessor's child index; `<k>`
the index of the child the successor takes (review r4 I-2); `<L>` stays
the cold fresh letter; `<map>`, `<L+>` and `<s>` are §2.1's ("The
successor command"). In a successor command, KEY is a seat's key exported
at the path AT76 gives, WORD1 that seat's new seed's first word, FP a new
parent seed's master fingerprint, and RETIRE_CHILDREN the
`--retire-child` values AT47's H-K line defines; the user fills each, as
KIT_PLATES and KIT_SEAT_CHECKS."

(b) Replace "A row's "…" stands for flags the run's own refusals name
(the tip, a key per seat), as in today's texts." with "A row's "…" stands
for flags the run's own refusals name (the tip, a key per seat), as in
today's texts. In a successor command it stands for exactly what §2.1's
"The successor command" lists under "What "…" stands for", and never for
a `--replace`, a replaced seat's `--keys` or `--word1`, a hot flag,
`RETIRE_CHILDREN`, `--retire-child`, `--room`, `--root`,
`--root-first-card` or `--seat-map`."

(c) Replace "and `create`'s `--addendum-to`," with "and `create`'s
`--card`, `--addendum-to`,".

(d) Replace "`<P'>` the letter of the seed that replaces seat `@<p>` on
the successor," with "`<P'>` the letter of the seed that replaces seat
`@<p>` on the successor, or, when the hot parent fills no seat, of the
new parent seed (§2.1 "The successor command", H-N),".

(e) §4.2 procedure 3 step 3: replace "the hot seat's new child comes from
the seed that replaces its parent, given as `--hot-child <P'>:<len>
--first-hot-child <P'>` (§2.1)." with "the hot seat's new child comes
from the seed that replaces its parent (§2.1 "The successor command",
H-S)."

(f) §2.1 History: replace "as AT47, AT80 and AT83 print (review r4 M-1)"
with "as the H-S and H-N clauses of "The successor command" print (review
r4 M-1)".

(g) §4.5 output order item 7: replace "AT47 (next command, fresh letter,
origin path)" with "AT47 (the successor command, §2.1)".

(h) §4.5 "What it computes": replace "- for `--destroyed`: the seats left
with no carrier, and" with "- for `--destroyed`: the seats left with no
carrier (and, when the hot parent fills no seat, whether every carrier of
its seed is named), and".

### 4.4 Cells re-checked against the final text

The card is: @0 = A (ordinary), @1 = B (the hot parent; root-made where
stated, the root making B and C), @2 hot = B/24/3. These are only the
cells my final positions change.
- **S2 `signer@1`:** `C0 --replace @1 --keys @1=KEY --word1 @1=WORD1
  --replace @2 --hot-child C:24 --first-hot-child C …`, where C is the
  first free letter, A having been used by @0. Runs. No thief key.
- **S1 `hot`:** `C0 --replace @2 --hot-child B:24 RETIRE_CHILDREN …`. The
  hot line defines RETIRE_CHILDREN. Runs once filled.
- **S3r, root line, @1 root-made, a chain that used A and B:** <R> =
  {@1, @2}, and @1 takes C (A is already used). The root line adds
  `--root - --root-first-card --seat-map A,C,hot`. T11m: the mask {C} is
  taken by @1. `check_word1(@1)` agrees with map C. H-S's source switches
  to "the new root's child".
- **B1, with only A and P free and two root-made seats:** B … P cannot
  cover them, so the step takes A and P, the root line does not print,
  and the ordinary command runs.
- **M1 (AT18):** byte-identical to today's command. "…" holds @0's and
  @1's `--keys` (C15).
- **M3 (AT21), root made @1 = B, three seats:** <R> = {@1, @2}, @1 takes
  C, <L+> = D, and @<s> = @3. The command is `C0 --room 16 --root -
  --root-first-card --seat-map A,C,hot,D --replace @1 --keys @1=KEY
  --word1 @1=WORD1 --replace @2 --hot-child C:24 --first-hot-child C
  --shapes <file> …`, and the root is made with C and D. T11m: C is at
  @1 and D at @3, so it passes (C6).

---

## 5. Remaining HOLDs: the case for the owner

**C6: AT21's `--seat-map` must place the new person's letter.** Option (2)
of AT21 makes a root with the remaining root-made seats' letters plus one
for the new person, <L+>. T11m (`rootrun.rs:263-288`) reads seat letters
from `--seat-map` only, and it refuses any mask letter that the map does
not place. F-A's map lists "one letter per stored seat of the
predecessor", so <L+> is in the mask and not in the map. The command AT21
prints is therefore refused as printed, on the one route where AT21 tells
the user to make a new root. My text gives the map one entry per seat of
the successor, with <L+> at @<s> (the predecessor's seat count, so the
new seat is last), and tells the user to add the seat in <file> at that
number. I expect Fable to accept this as a slip in its merge, not a
difference of design.

**C13: the root line must switch H-S's source.** In `lost-or-stolen`,
when the root made the hot parent's seat, the hot lead before the command
says "with seed <P'> in `--seeds`, or with the new child's records … and
`--hot-parent-fp FP`". That is right for the ordinary route. On the root
route printed below it, <P'> is the new root's child, which `create`
derives. F-A's AT47 leaves the lead unchanged, so a user taking the root
route holds two instructions for one seed, and must choose. That outcome
is either a refusal or a redundant seed. Both drafts' §2.1 already state
the root-form source. Only F-A's AT47 row fails to print it. One
appended clause on the root line ("the hot seat's new parent <P'> is then
the new root's child: `create` derives it; give no seed and no records
for it") closes it.

**C15: "…" must include a room successor's kept-seat keys, and an
optional held seed.** Both sides agreed to enumerate "…" exactly. F-A's
list omits two things the rows depend on. First, every room successor
(AT18, AT21, and AT47 on a card without the path convention) gives every
kept seat a new round, so the run needs each kept seat's `--keys`. The
rows print an AT76 export line per seat, then a command whose "…", by
F-A's definition, is "exactly" a list without those keys. Second, AT47
says "a seed you hold may also go in `--seeds`", and F-A's exact list
forbids that. Adding both keeps AT18's printed command byte-identical. No
safety flag moves into "…": the kept keys are checked by `create`'s own
missing-key refusal, and the held seed by `check_word1`.

**C16: §7.2's "…" sentence keeps its general meaning outside successor
commands.** F-A replaces the sentence for every row with "what §2.1 lists
… and never a `--replace`". AT23 (DESIGN:1608) is a `create --root`
refusal, not a successor command. It prints the sketch
`(--supersedes --root - --root-first-card --replace …)`, where "…" means
"and the other seats". Under F-A's sentence that row contradicts the
convention, and the implementer has to choose whether AT23 changes. My
sentence keeps today's meaning for every row and adds the exact list and
exclusion list for successor commands only. That is all F-A's concern
needs, since F-A's own argument is about r6 I-1, a successor-command
misreading.

**Also for the owner, though not a HOLD.** C18 rewrites AT84, which fixes
r6 M-4 inside this fold. Both sides now want it, because of the K1' thief
path. The standing rule says Minors are deferred, so the owner may prefer
to keep AT84 deferred and accept that cell until a later fold.
