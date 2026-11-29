# Fold J r6 consensus round A: the Opus architect on the Fable draft

Branch `spec/fold-j`, head `c9a6dfd6` (the two drafts' base `24fa3143`
plus their two persist commits; `DESIGN_fold_J.md` is unchanged between
them). Under review: `fold-j-r6-composition-rule-fable.md` (F). My side:
`fold-j-r6-composition-rule-opus.md` (O). Inputs: `DESIGN_fold_J.md`,
`fold-j-design-r6.md`, SPEC as cited. No tracked file edited.

**Counts: 21 material differences. I concede 11 to Fable and hold 10.**

**Machine checks run for this report** (binary `mr 0.1.0-dev (24fa3143)`):
- `mr create --help` has no `--card` (0 matches). §7.2's J1 flag list
  names `--card` for six verbs but not `create`, while §3.2 writes
  `create --supersedes <live card> --card <each addendum>`. O's finding
  is confirmed.
- T16: `crates/mr-cli/src/create/rootrun.rs:141-146`. A `--root` run with
  no `--seat-map` is a usage refusal: "a `--root` run takes `--seat-map`
  with every cold seat's letter (`hot` for the hot seat …)".
- `check_word1` (`crates/mr-codec/src/seeds.rs:1632-1660`) compares the
  letter of `--word1` with the `--seat-map` letter and with the given
  seed's letter. It reads only the word's letter block. Root children
  join the seed set (`rootrun.rs:527`, `join_seed_set`).
- `mr create RETIRE_CHILDREN` returns "not a template: the argument looks
  like a bare word". Run as printed, O's placeholder is read as the
  `[template]` positional, so its refusal talks about templates.
- `--retire-child` is repeatable (`hotrun.rs:85`, iterating a vector).
- F's insertion anchor is two lines off ("ends line 388", "line 390").
  At `24fa3143` and at `c9a6dfd6`, "no-room refusal leads with it
  (AT18)." is line 390 and "**Why O1 was needed.**" is line 392, as O
  says.
- SPEC:13730-13752: a root's letter mask is chosen bits. Whoever makes
  the root chooses its letters, so "make the new root with letters
  <letters>" is an instruction the user can follow.

---

## 1. Differences, decided

Tags: **C** = I concede to Fable, **H** = I hold Opus.

| # | difference | F | O | ruling | why (the literal cell) |
|---|---|---|---|---|---|
| 1 | Where the new letters come from | Prints `LETTER` where the letter is not yet known, plus AT16's list form | `mr` assigns letters lowest-first, in seat order | **H** | AT76, which F prints per seat of R, is "seat @<i> (letter <L>): …", with <L> "a new seed's: the fresh letter". Under F, `mr` cannot fill that <L>, so the implementer has to choose what to print. Today's approved AT47 already prints AT16's *one-letter* form, so `lost-or-stolen` already names the letter. Under F, a user who gives @0 and the new seatless parent the same letter reaches `HotParentSharedLetter`, F's own cell S2w. Assigned letters cannot collide, which makes r5 I-2's step 5 structural. A user who departs from the printed letter gets a refusal, not a wrong card: AT82 form 2 for H-S, AT80 for H-N. |
| 2 | Hot parent fingerprint in S1 for a new parent seed | `--hot-parent-fp <fp>`: lower case, so `mr` fills it | `--hot-parent-fp FP`: user-filled | **H** | In cells 4, 5, 6, R1b, 21 and 17, <X> is a seed `mr` has never seen, so `mr` has no value for <fp>. Under §7.2's convention (`<x>` is filled by `mr`), F's text asks for an impossible fill. |
| 3 | `--word1` for a seat the new root fills (root variant) | Not printed; the letter comes from the map | Printed always (O D-1) | **C** | O's cells S3r, M3, M4 and N7r ask for WORD1 of a root child. The user does not have that word: `create` derives the child. The value only repeats `--seat-map`'s letter, which `check_word1` already compares. For ordinary new seeds both drafts print `--word1`, and O's reason for it (no letter means a privacy replacement under the old letter on a card without fingerprints) stays. |
| 4 | `--seat-map` in the root variant | Inside "…", named by S3 | Omitted | **C**, amended | T16 refuses a `--root` run without it. Run as printed, O's root-form commands fail once. The merge goes further than F: `mr` knows every seat's letter (kept letters from the card, new ones from #1), so the command prints `--seat-map <map>` literally. |
| 5 | Form of `--retire-child` | `--retire-child <P>/<len>/I` in the command, with S2 | A `RETIRE_CHILDREN` placeholder | **C** | Run as printed, O's placeholder is parsed as a template ("not a template …"), which misleads. F's flag shows its own shape. Both forms cover zero children (drop the flag) and several (repeat it). O's condition is kept: AT47 only, `hot` named plain. |
| 6 | R when a run names plain and `--destroyed` items together | "AT41's list (plain items) or AT43's list (`--destroyed`)" | Every seat of either list, each once | **H** | §4.5 allows mixed runs (walk J-E8). Take `signer@0 --destroyed signer@1 --destroyed ms1@1` on F's card: AT41 lists @0, AT43 lists @1 and @2. Read as AT43's list, R = {1,2}, and stolen @0 is carried: **the thief keeps a key**. Read as AT41's list, @1 and @2 stay with no carrier. F copied today's AT47 wording; neither case table tests a mixed run. |
| 7 | Seatless parent with every carrier destroyed, phone safe (O's cell N6, O-1) | @<h> is in R (row 4) | @<h> is not in R; O-1 left open | **C** | This matches the seat-parent rule (AT43, r4 M-4). Without it, the hot child lives only on the phone, with no parent anywhere. AT43's parenthetical must say so as well (§4). |
| 8 | When the new-root line prints | When R holds every seat root <n> made | Only when `root` is named plain | **C** | In F3 (`--destroyed root` and every root seat's signer), §3.3 allows a new root, but O prints no pointer to it. |
| 9 | What the new-root line says | S3: add two flags, drop `--word1`, give `--seat-map`; no letters | "make the new root with letters <letters>" | **H**, merged | The letters in the mask are chosen bits (SPEC:13730-13752), so the user needs to know which ones. With #1, `mr` knows them. The merged line combines O's letters with F's seat map and dropped `--word1`. |
| 10 | Definition of "…" | Enumerated (part 8) | §7.2's "flags the run's own refusals name" | **C**, amended | An enumeration is what a Sonnet implementer can follow. But F says "no `--keys` is ever inside '…'", and F's room-successor commands (cells 14, 14s, 17, 18; AT18, AT21) do not print the kept seats' `--keys` either. Read literally, a room successor never gets its kept seats' keys. The merge adds "on a room successor, each kept seat's `--keys`" to the list, which leaves AT18's command byte-identical. |
| 11 | `--shapes <file>` in AT21 | Moved into "…" | Printed | **H** | AT21's own sentence ("with the new person's seat added in <file>") points at it. |
| 12 | AT84 (r6 M-4) | Deferred | Rewritten to lead with `--replace @<h>` | **C** | The standing rule sends Minors to FOLLOWUPS. The composed command never reaches AT84, so the rule does not need it. |
| 13 | AT80, AT81 and AT83 as references | Each row references the rule's clause and source | Keeps the literal texts, with an "= H-S" note | **C** | The owner's ruling: every row references one rule. F's "resolved" lists stay in the fold report as the check. |
| 14 | H-N source names the creator role | Only through S4, when LETTER prints | Always ("listed in your creator role") | **H** | AT80's fresh-letter H-N form names <P'>, so S4 does not print, and under F nothing tells the user to list the new parent in the role. |
| 15 | Card without the path convention (F's cell U1, OQ2) | Raised | Not raised | **C** | §2.1 line 373 makes that successor a room successor. AT47's carry-over command would contradict it. Answer in §3. |
| 16 | Flag order | Every `--replace` first, then `--word1`/`--keys` per seat | Per seat: `--replace @<i> --keys … --word1 …` | **H** (cosmetic) | Grouping by seat keeps each seat's flags, the hot seat's `--replace` included, next to each other. Either order runs. I would give way if the owner prefers F's. |
| 17 | Where the lead lines live | §2.1 "The lines before the command" | In the AT47 and AT18 rows | **H** | §7.2 is the approval table for every printed text, and AT47's and AT18's leads differ (the clean-signer line, the same-child lead). §2.1 holds the command and its source sentences. |
| 18 | Lead wording, seatless parent replaced | "… is compromised" | "… is replaced" | **H** | In D1/N5 the parent was destroyed, not taken. "Compromised" would tell an honest user they were robbed. |
| 19 | Records-path clause in every source sentence | Included in S1 for every hot flag | Only in AT18/AT81 (H-R) | **C** | The §2.1 bullet (lines 314-321) states it for every `--hot-child`. |
| 20 | Pointers elsewhere (§2.1 History, §4.2 procedure 3 step 3, §4.5 output item 7) | Edited | Only §4.2 procedure 2 step 4 | **C** | Otherwise they keep pointing at deleted fragments. |
| 21 | `create --card` missing from §7.2's J1 flag list | Not raised | Raised | **H** | `<chain flags>` is "the `--card` values the run was given", and every composed command prints it. "Runs as printed" depends on that list naming the flag. It is a one-word fix. |

Concede: 3, 4, 5, 7, 8, 10, 12, 13, 15, 19 and 20 (11). Hold: 1, 2, 6, 9, 11, 14, 16, 17, 18 and 21 (10).

---

## 2. Cells where the two drafts compose different commands

Fixed card: @0 = A, hot parent B at @1 or seatless, hot seat @2, child length 24.

| cell (F / O) | difference | F wrong? | O wrong? |
|---|---|---|---|
| 1 / S1; 11 / N1; K1 / N4; K2 / S6 | `--retire-child B/24/I` vs `RETIRE_CHILDREN` | no | Not a wrong card. Run as printed, the refusal reads it as a template (#5). |
| 4, 5 / S2; 21 / S7; F2 / S9 | `LETTER` vs C; F's S1 `<fp>` | Yes, for the implementer: <fp> cannot be filled (#2), and AT76's <L> cannot be filled (#1) | no |
| 6 / S3 (r6 R1); R1b / S4 | LETTER vs D; flag order | as above | no |
| 12 / N2; 12b / N3; 12d / N7; D1 / N5 | LETTER vs D/E | as above. In D1 the lead says "compromised" (#18). Under F, 12b plus a repeated letter gives S2w's refusal; O cannot reach it | no |
| 7 / S3r; H2; F3 | root form | S4's "(WORD1's letter)" names a WORD1 the command does not have for a root-filled @<p>, so the sentence points at nothing. `--seat-map` is left for the user to write | Yes: `--word1` for root children (#3), and no `--seat-map`, so T16 refuses once (#4) |
| 17 / M3 (AT21) | LETTER, `--shapes` in "…", no kept-seat keys | Kept seats' `--keys` are excluded from "…" by definition (#10). S4's WORD1 text, as above | `--word1` for root children; no `--seat-map` |
| 18 / M4 | `--shapes` placement | "…" excludes the kept seats' keys (#10) | No `--seat-map` (T16) |
| 14, 14s / M1, M2 (AT18) | same bytes | "…" excludes `--keys`, which the command needs (#10) | no |
| — / N6 | F composes H-N; O composes no command | no | The hot child is left with no parent seed anywhere (#7). No thief |
| F3 / — | F prints S3; O does not | no | The new-root pointer is missing (#8) |
| mixed plain + `--destroyed` (neither table) | R | **One reading leaves a thief key** (#6) | no |

On every cell both tables share, neither draft gives a wrong card or a wrong seat binding. The one thief-key reading is F's "or" (#6), and it comes from today's AT47 text. Both drafts close r6 I-1 and I-2 by printing one command that names all of R.

---

## 3. Open questions, proposed answers

- **F OQ1 / O D-6 (root pointer in `lost-or-stolen`).** Print it as one
  line that describes the change to the same command (merged text,
  AT47). F's condition (#8), O's letters (#9), F's seat map with no
  `--word1` (#3, #4).
- **F OQ2 (card without the path convention).** AT47 composes a room
  successor. Part 2 prints. The lead says "this card has no path
  convention: its successor is a room successor, a full move", then AT76
  per seat but @<h>, as in AT18. H-R applies when @<h> is not in R. No
  refusal: someone dealing with a theft must still get a command.
- **F OQ3 (T16 on a successor).** T16 stays as it is today. The map has
  one letter per seat of the successor: kept seats as the predecessor
  shows them, R's seats from the rule's letters, `hot` at @<h>. The J2
  spec adds that `create` refuses a kept seat's map letter that differs
  from the predecessor's. O31 stays open beside it.
- **F OQ4 / O O-3 (`--role`).** Leave it in "…" for this fold. File a
  FOLLOWUPS line `owed-to-spec` (J1): are a successor's roles typed again
  or read from the predecessor, and is a role that names a replaced seat's
  old letter refused? The command does not change either way.
- **F OQ5 (R empty).** No AT47 line (O's where-column: "when R is not
  empty"). AT42, AT44 and AT50 already cover the action. If the J3 spec
  wants a line, it decides the wording.
- **O O-1 (cell N6).** Yes, @<h> joins R (#7). AT43's parenthetical
  changes to match (§4).
- **O O-2 (letters run out).** In place of its letter lines and the
  command, AT47 prints AT17 for the first seat without a letter. When the
  one short of a letter is the new seatless parent, the subject is "the
  hot seat's new parent" instead of "seat @<i>". AT41/AT43's sweep lines
  still print.
- **O D-1:** conceded for root-filled seats (#3), held for ordinary new
  seeds (both drafts agree there). **D-2:** held (#1). **D-3:**
  conceded (#5). **D-4:** agreed by both (AT80 prints no retire flag).
  **D-5:** agreed by both. **D-6:** held, merged (#8, #9). **D-7:**
  conceded (#12). **D-8:** held, and extended: AT21 also assigns the new
  person's letter <N>.

---

## 4. The merged rule

### 4.1 §2.1 text (insert verbatim)

Where: a new last bullet of the **Successor** list, after the bullet that
ends "no-room refusal leads with it (AT18)." (line 390) and before the
blank line and "**Why O1 was needed.**" (line 392).

```
- **The successor command** (owner 2026-10-13, after review r6). Every
  `mr create --supersedes` command a text prints (AT18, AT21's option
  (2), AT47) is the one command this rule composes, and the hot flags a
  `create` refusal prints (AT80, AT81, AT83) are this rule's hot clause
  and source sentence for that run. A text prints one such command,
  never two; its row gives its own lead lines, points here, and spells
  no flag set of its own. The `--replace` set is what keeps a thief's
  key off the successor, and `create` cannot check it: no refusal names
  a compromised seat missing from `--replace`. So every flag below is
  printed, and the closing "…" stands only for what part 7 lists.
  - **Inputs.**
    - **<R>, the replaced seats.** In `mr lost-or-stolen`: every seat
      AT41 lists and every seat AT43 lists, each once (one run may name
      plain and `--destroyed` items together), with @<h> among them
      when `hot` is named plain, when the hot parent is among the
      thief's seeds (§4.5 "What it computes"), and when the hot parent
      is left with no carrier (a seat parent's seat, AT43; or a parent
      that fills no seat, each of `ms1@<P>` and `signer@<P>` named with
      `--destroyed`). In AT21 (2): <seats>, every seat root <n> made,
      @<h> included when root <n> made its parent. In AT18: none. In
      AT80, AT81 and AT83: the run's own `--replace` seats, with @<h>
      added for AT83.
    - **The kind.** A room successor in AT18, in AT21 (2), and in AT47
      on a card without the path convention (above); a carry-over
      successor otherwise.
    - **The hot entry.** On a card with a hot seat: @<h>, and, from the
      predecessor's hot entry (SPEC:17650), its parent <P>, length
      <len> and index <j>; @<p> the seat <P> fills, when it fills one.
    - **The parent's fate.** *Replaced* when <P> fills seat @<p> and
      @<p> is in <R> with a new seed; or when <P> fills no seat and
      either <P> is among the thief's seeds or it is left with no
      carrier (above). *Kept* otherwise. A `create` refusal reads the
      fate from its run (AT80).
  - **Letters.** In `lost-or-stolen` and AT21 (2), each seat of <R> but
    @<h>, in ascending seat order, takes a fresh letter (§3.2): the
    lowest letter that no card given to the run names and that no
    earlier seat of <R> took. When the parent fills no seat and is
    replaced, the new parent seed <P'> takes the next such letter; when
    it fills seat @<p> and is replaced, <P'> is @<p>'s letter. In AT21
    (2), the new person's seat takes the next one after those, <N>.
    When fewer letters are free than this needs, the row prints AT17
    for the first seat without one (for the new parent seed: "the hot
    seat's new parent" in place of "seat @<i>"), in place of its letter
    lines and the command. In a `create` refusal, <P'> is the letter the
    run read for seat @<p>, or the fresh letter `--hot-child` named.
  - **The command.** Its parts, in this order, one space between parts;
    each part prints when its condition holds:
    1. "`mr create --supersedes <card strings> <chain flags>`";
    2. a room successor: "`--room 16`";
    3. the new-root form (AT21 (2); AT47's root line):
       "`--root - --root-first-card`";
    4. for each seat @<i> of <R> but @<h>, in ascending seat order,
       "`--replace @<i> --keys @<i>=KEY --word1 @<i>=WORD1`"; in the
       new-root form, for a seat the new root fills, "`--replace @<i>
       --keys @<i>=KEY`" (its letter is in part 6's map);
    5. the hot clause that applies, if one does:
       - **H-K**, @<h> in <R>, parent kept: "`--replace @<h>
         --hot-child <P>:<len>`", then, in AT47 only, "`--retire-child
         <P>/<len>/I`";
       - **H-S**, @<h> in <R>, parent replaced, filling seat @<p>:
         "`--replace @<h> --hot-child <P'>:<len> --first-hot-child
         <P'>`";
       - **H-N**, @<h> in <R>, parent replaced, filling no seat: the
         same flags as H-S;
       - **H-R**, a room successor with @<h> not in <R> whose shapes use
         @<h> (the template, `--shapes` or <file>): "`--hot-child
         <P>:<len>`";
       - none otherwise: a carry-over successor carries a hot seat not
         in <R> as it carries every seat it does not replace, and a card
         with no hot seat has no clause;
    6. the new-root form: in AT21 (2) "`--shapes <file>`", then
       "`--seat-map <map>`", <map> one letter per seat in card seat
       order: a kept seat's letter as the predecessor shows it, a seat
       of <R>'s letter from "Letters", `hot` at @<h>, and in AT21 (2)
       <N> last, for the new seat;
    7. "…", which stands for exactly: the tip (`--height H --time T`);
       `--role`, as today; on a room successor, each kept seat's
       `--keys @<i>=KEY` (one per AT76 line the row prints) and, outside
       AT21 (2), its template or `--shapes`; the hot child's source that
       the source sentence names; and, for an ordinary new seed whose
       words the runner holds, that seed in `--seeds` (it agrees with
       `--word1`). It never stands for a flag of parts 2 to 6.
  - **The source sentence** (with the hot clause: in AT47 and AT18 at
    the end of the hot lead before the command; in a `create` refusal
    after the flags):
    - H-K and H-R: "with seed <P> in `--seeds`, or with the new child's
      (H-R: "that child's") `--hot-record`, `--hot-key` (its records at
      the four account paths and at the new round's hot-seat path
      <path>) and `--hot-parent-passphrase`", ending ", and
      `--hot-parent-fp <fp>`, seed <P>'s master fingerprint" when <P>
      fills a seat of the card;
    - H-S: "with seed <P'> in `--seeds`, or with the new child's
      `--hot-record`, `--hot-key` (its records at the four account
      paths and at the new round's hot-seat path <path>),
      `--hot-parent-passphrase` and `--hot-parent-fp FP`, FP seed
      <P'>'s master fingerprint"; in the new-root form, when the new
      root fills @<p>: "seed <P'> is the new root's child: `create`
      derives it; give no seed and no records";
    - H-N: "with seed <P'> in `--seeds`, listed in your creator role,
      or with the new child's `--hot-record`, `--hot-key` (its records
      at the four account paths and at the new round's hot-seat path
      <path>) and `--hot-parent-passphrase`". It never prints
      `--hot-parent-fp` (<P'> fills no seat), and <P'> is never a root's
      child (T11m, SPEC:21817-21822).
  - **After the command**, in this order, each when its condition holds:
    "KEY each seat's key exported as above, WORD1 its new seed's first
    word; `mr` never derives a cold seat's key from words" (part 4
    printed `--word1`); "I each other child your kit notes list on the
    stolen device's line and on the line of each device or backup
    synced with it, one `--retire-child` per child; drop the flag when
    they list none" (part 5 printed `--retire-child`).
  - **Why `--word1` is printed for a new ordinary seed.** A `--replace`
    seat whose letter nothing names keeps the predecessor's letter, and
    `create` reads it as a privacy replacement. On a card with
    fingerprints AT15 refuses a new seed's key there; on a card without
    them the new seed would sit under the old letter. `--word1` names
    the new letter whatever the seed's source, and beside that seat's
    seed in `--seeds` it agrees and passes.
  - When <R> is empty in `lost-or-stolen`, no command prints.
```

### 4.2 Row texts and other edits: where each comes from

| target | source |
|---|---|
| AT47 | **O's text**, with these changes: (a) where-column "…, when §2.1's <R> is not empty"; (b) the leads use §2.1's source sentences (F #19, path clause); (c) on a card without the path convention, insert "this card has no path convention: its successor is a room successor, a full move: every seat gets a new round" before AT76, and print AT76 per seat but @<h> (new, F OQ2); (d) "then run this, …: " + command, then §2.1's after-command sentences (in place of O's RETIRE_CHILDREN text, F #5); (e) the root line prints when <R> holds every seat root <n> made (F #8), and reads: "Or, to give seats <list> a new root's children instead of ordinary seeds (one new root plate; see \"The root plate is stolen\" in `mr --help`): make the new root with letters <letters>, and run the same command with `--root - --root-first-card` after <chain flags>, without the `--word1` of seats <list>, and with `--seat-map <map>`; `create` derives those seeds" (new text merging O #9 with F #3 and #4; <map> per §2.1 part 6). When @<p> is among <list>, H-S's root clause replaces its source sentence in that form. |
| AT18 | **O's span replacement** ("Then run " + the composed command, a room successor, <R> empty, H-R exactly when the hot line prints). The hot line's source becomes H-R's source sentence. The printed command is byte-identical. |
| AT21 | **O's text** (D-8: "make the new root with letters <letters>, and <N> for the new person's seat, then run" + the composed command), with §2.1's root-form part 4 (no `--word1`) and part 6 (`--shapes <file> --seat-map <map>`); then ", with the new person's seat added in <file> as seat @<n>, <n> the card's seat count, filled by the new root's child at <N>". **New text:** the seat position @<n> is my addition, and the owner should confirm it. |
| AT80 | **F's text** (reference form, the reasons by fate, seatless with two branches, LETTER only in seatless branch 2, the <len> definition). Its fresh-letter H-N form carries H-N's source sentence, which names the creator role (O #14). |
| AT81 | **F's text** (the source clause becomes H-R's). |
| AT83 | **F's text** (the H-S flags and source by reference). |
| AT84 | **Unchanged** (F). r6 M-4 stays deferred. |
| AT43 | **New:** the parenthetical becomes "(<list> includes @<h> when the hot parent is left with no carrier: a seat parent's seat, or a parent that fills no seat, every carrier of its letter named with `--destroyed`)" (O-1, #7). |
| §7.2 conventions | `<P'>` "the letter of the new seed of seat `@<p>` on the successor, or, when the hot parent fills no seat, of the new parent seed (§2.1 "The successor command")". Append "In a successor command, KEY is a seat's key exported at the path AT76 gives, WORD1 its new seed's first word, FP a new parent seed's master fingerprint, and I a retired child's index; the user fills each, as KIT_PLATES." (merges O (a) and F) |
| §7.2 "…" sentence | "A row's "…" stands for flags the run's own refusals name (the tip, a key per seat), as in today's texts; in a successor command it stands for exactly what §2.1 "The successor command" part 7 lists." (merged) |
| §7.2 J1 flag list | "and `create`'s `--card`, `--addendum-to`, `--supersedes`, `--replace` and `--no-other-addenda`" (O #21) |
| §4.2 proc 2 step 4; proc 3 step 3; §2.1 History; §4.5 output item 7 | **F's texts**, with "the free letters" in proc 2 replaced by "the fresh letter for each new seed" |
| r6 I-1 (a), (b), I-2 fix texts | Not folded (both drafts). |
| Deferred minors absorbed | r5 M-1, M-5, N-4, N-5; r6 M-3, N-3 (both drafts). r6 M-4 is **not** absorbed (#12). r6 M-1, M-2 and S-2 stay deferred. |

---

## 5. Where I expect Fable to disagree, and why I hold

- **#1, assigned letters.** F will quote §3.2: "`create` does not pick
  it: the person making the seed does". It will add that a signer which
  generates its own words takes about 16 tries to land on one named
  letter. I hold because `lost-or-stolen` is not `create`, and its
  approved AT47 already prints one named letter. AT76's <L> needs a
  value. Every departure from the printed letter ends in a refusal, not
  a wrong card. Fallback I would accept: keep the assigned letters and
  add one sentence, "a seed at another free letter also works: then use
  that letter in place of <P'>". This brings back one user edit only for
  users who choose it.
- **#17, lead lines in the rows.** F wants one place for every printed
  line. I hold, because §7.2 is the approval table. A lead printed only
  from §2.1 would be a user-facing text with no AT row to approve.
- **#21, `create --card`.** F may class it as a Nit to defer. I hold:
  the rule's claim that the command "runs as printed" rests on §7.2's
  flag list. If the owner calls it a Nit, file it as `owed-to-build`
  rather than drop it.
- **#2, FP.** F may say a `create` refusal can read the fingerprint. In
  `lost-or-stolen` and AT21 nothing can. One user-filled FP is never
  wrong, while `<fp>` where no value exists is an implementer's guess.
- **#6, union.** I expect F to accept this once the mixed-run cell is
  shown, since the "or" is today's text, carried over.
- **#11 and #16** are low stakes. I would give way on #16 if the owner
  prefers it, but not on #11: AT21's sentence names <file>.
- **AT21's `@<n>` placement** is new text from neither draft. F may want
  `SEATMAP` user-filled instead. I prefer a concrete map, because
  otherwise the user must work out stored seat order.
