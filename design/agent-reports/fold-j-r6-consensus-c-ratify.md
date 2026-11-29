# Fold J r6 consensus round C: the Opus side ratifies

Branch `spec/fold-j`, head `03b421f5`. Input: `fold-j-r6-consensus-c-text.md`
(= C), checked against `fold-j-r6-consensus-b-opus.md` (O-B),
`-b-fable.md` (F-B), `DESIGN_fold_J.md`, the SPEC and the code. No tracked
file edited.

**Verdict: 1 OBJECTION** (C §5.3 (a) / §4 item 8, the global `<list>`
convention). Everything else is **RATIFIED**: all four holds and B1 landed
as meant, all six crossed-point decisions, and §4 items 1-7 and 9-12.
There are also four Sonnet-proof gaps, one of them an unrunnable printed
line (G1). Both sides wrote that text, so G1 is not a dispute between them.

## 0. Machine checks (run, not inferred)

- `cargo build --locked`: ok.
- `mr create --help`, every flag the composed commands print:
  `--room`, `--root`, `--seat-map`, `--keys`, `--word1`, `--hot-child`,
  `--first-hot-child`, `--retire-child`, `--shapes`, `--height`,
  `--time`, `--role`, `--seeds`, `--hot-record`, `--hot-key`,
  `--hot-parent-passphrase` and `--hot-parent-fp` are present. Absent, as
  expected for fold J: `--supersedes`, `--replace`, `--root-first-card`,
  `--addendum-to` and `--card`.
- `check_word1` (`crates/mr-codec/src/seeds.rs:1632-1660`) refuses only
  when the word-1 letter disagrees with the map letter or with the
  given seed's letter. It is called from `seating.rs:5474` with
  `seed = by_seed[iu]`. SPEC:13744-13751: a root child for letter L is
  found by "the chain's loop over the letters whose mask bit is set", so
  its word 1 is in L's block. A `--word1` from the right root child
  therefore passes on a root-filled seat, and one from the wrong child
  is refused.
- `seat_map` (`create.rs:678-708`) accepts `hot` only at the run's hot
  seat. T11m (`rootrun.rs:269-291`) reads the seat letters from the map,
  hot seat excluded.
- `--retire-child B/24/I` unfilled: it is not checked at parse time.
  When the hot read is reached, `hotrun.rs:85-92` refuses it with
  "`--retire-child`: …", naming the flag. A bare token gives "error:
  unexpected argument … Usage: mr create [OPTIONS] [template]", so it is
  never reported as a bad `--retire-child`.
- Every find-string in C §5.2 and §5.3 matches `DESIGN_fold_J.md` exactly
  once (whitespace-normalised script, 19 of 19): (a)-(j), AT18 edits 1
  and 2, AT21's span start and end, AT43, AT81, AT83, the 390 anchor,
  and AT80's dead last sentence.
- The hot entry is a bundle-list entry (SPEC r20 I1: "a `--hot-child`
  seed's bundle entry names the parent's letter"). So by §3.2's "fresh"
  (878-), a seatless parent's letter is used, and the letters step
  never hands it out. (I checked this because a letters step that gave
  B in K1 would be refused by `HotParentSharedLetter`.)

## 1. Opus holds and B1: did each land as meant?

| hold | C's text (line in C) | landed? |
|---|---|---|
| C6 | part 3 (C:268-274): "<map> one letter per stored seat of the successor … and, in AT21 (2), <L+> at the new person's seat @<s>, <s> the predecessor's number of seats"; AT21 (C:420-424): "make the new root with letters <letters> and <L+> … as seat @<s>, filled by the new root's child at <L+>" | **yes** |
| C13 | AT47 (C:396-398): "When @<p> is in <list>, this follows: "; the hot seat's new parent <P'> is then the new root's child: `create` derives it; give no seed and no records for it""; §5.1 H-S (C:324-326) new-root form | **yes** |
| C15 | C:303-310: "on a room successor, each kept seat's `--keys @<i>=KEY`, its key exported at its new path (the export AT76 asks for in AT18 and AT47, and "a new key export for every other holder" in AT21 (2)) … and, for a new ordinary seed whose words the runner holds, that seed in `--seeds`, which agrees with its `--word1`" | **yes**. The merge with F-B C14 is better than my round-B wording. "One per AT76 line" gave AT21 (2)'s "…" no key (cell M3), which I accept. |
| C16 | (b) (C:494-501): today's sentence kept, then "In a successor command it stands for exactly what §2.1's … lists …" | **yes** (`RETIRE_CHILDREN` dropped consistently with point 3) |
| B1 | root line (C:238-243): "(iii) the letters step below gave that run its letters without A"; Letters (C:250-255): "If, skipping A, the free letters B … P are fewer than the step needs in that AT47 run, the step takes A as usual and the root line does not print (condition (iii))"; AT21 (2) still prints AT17 (C:256-260, 429-430) | **yes**. Re-walked as U1 (§4 below). |
| "every seat whose letter" | C:239-240 | **yes** |

## 2. Crossed points and new crossings

| # | C's decision | ruling | basis |
|---|---|---|---|
| 1 | `--word1` printed on root-filled seats | **RATIFY** | §0's `check_word1` and the root-child word 1 check. The holder holds the child's words (SPEC:14036-14043, steps 3-4). |
| 2 | AT84 (r6 M-4) deferred | **RATIFY** | Every command the rule prints that carries `--hot-child` on a carry-over also carries `--replace @<h>`, and the H-R/none clause logic keeps carry-over runs off `--hot-child`. So no printed command reaches AT84, and "AT84 refuses `--hot-child` there" is true today. K1' needs the user to edit the printed command. AT84 is not new or changed in this fold, and the owner's Minor rule governs. C §7 item 2 carries the TK path to the owner. My round-B concession to a rewrite was a preference, not a failing cell under the rule. |
| 3 | literal `--retire-child <P>/<len>/I` | **RATIFY** | §0: unfilled, it is refused by name. A bare placeholder hits the positional. The lead defines I and both edge cases (none: leave it out; several: once each). |
| 4 | AT17 list form | **RATIFY** (with gap G2) | Deterministic and joined by "and". It replaces "everything after next:", so no half-printed command remains. |
| 5 | `--seat-map` in part 3 | **RATIFY** | One contiguous insertion for the root line ("added after <chain flags> (after `--room 16` when the command has it)"). `create` does not order flags. |
| 6 | §4.2 proc 2 step 4: the minimal edit (e) | **RATIFY** | The kept "Load the new seed's words … `--keys @<i>=KEY`" sentence is true under the rule. (e)'s find-string is unique. |

§4 merge decisions: items 1-7 and 9-12 are **RATIFIED**. Item 8 is the
objection below.

## 3. OBJECTION

### OBJ-1. §5.3 (a) makes `<list>` a global §7.2 name, colliding with eight rows' own `<list>`

- **C's text (§5.3 (a), from §4 item 8):** "…; `<L>` stays the cold
  fresh letter; `<map>`, `<L+>`, `<s>` and `<list>` are §2.1's ("The
  successor command"). …"
- **Opus text (O-B §4.3 (a)):** "…; `<L>` stays the cold fresh letter;
  `<map>`, `<L+>` and `<s>` are §2.1's ("The successor command"). …"
  The KEY/WORD1/FP/I sentence after it is C's, unchanged.
- **Why.** The §7.2 conventions paragraph binds every row. Today
  `<list>` is a generic name ("a `<list>` is joined with ", " …"), and
  AT11, AT12, AT17, AT20, AT37, AT41, AT43 and AT46 each fill it with
  their own meaning, which none of them defines in the row (AT17: the
  used letters; AT41/AT43: the seats to replace). AT47 already scopes
  the §2.1 meaning locally (C:399, "Here <list> and <map> are §2.1's"),
  and AT21 does not use `<list>`. The global clause adds nothing and
  overrides the other rows.
- **Failing cells, literal implementer:**
  - **X5** (letters run out inside AT47). AT17 prints "the cards of this
    set's chain have used <list>". Under (a), <list> is the root line's
    seats. The root line cannot print when the step runs short, so the
    list is undefined or empty. The result is a wrong text, or a choice
    left to the implementer (CH).
  - **R1** (relabelled: @0 = B and @1 = C root-made, @2 hot child of C;
    `root --root-letters B,C`). AT41 prints "make a successor replacing
    seats <list>". Under (a), <list> is "seats of <R> but @<h> whose
    letters `--root-letters` names" = @0 and @1. That drops @2, whose
    child comes from the stolen root's child C. A runner who cannot make
    the successor (AT48) acts on AT41, so this is a **TK** cell. In R1b
    (no root), the list is empty: "replacing seats " (CH).
- **Fix (one deletion):** take O-B's wording, i.e. remove "and `<list>`"
  from (a). Nothing else changes, because AT47's local definition stays.

## 4. Sonnet-proof gaps (not disputes; both sides' text)

- **G1 (UR on a printed line). The root line can print with an empty
  <list>.** Condition (ii) is vacuously true when no seat of <R> has a
  letter `--root-letters` names. Cell: card N, root variant (root made
  C at @1; B is the seatless hot parent), with `root --root-letters B`
  mistyped for C. No refusal checks `--root-letters` against the card;
  only AT34 checks that it is present. §4.5 puts @2 in the thief's keys
  (B in `--root-letters`, `root` plain), so <R> = {@2} and the clause is
  H-N. (i), (ii) and (iii) all hold, so the root line prints "Or, to
  give seats  a new root's children … make the new root with letters ,
  …", which cannot be run as printed. A chain whose root-made seats were
  all replaced earlier reaches the same state without a typo. **Fix:**
  in the root line bullet, append to (ii): "and <list> is not empty".
  The A-skip's "conditions (i) and (ii)" then also stops skipping A for
  nothing.
- **G2 (documentation only). AT17's <what> under H-S.** "the hot seat's
  new parent seed" when <P'> got none. Under H-S, <P'> *is* @<p>'s
  letter, so a literal implementer prints "for seat @1 and the hot
  seat's new parent seed", while C's own X5 cell shows "seat @1" alone.
  **Fix:** "when the hot clause is H-N and <P'> got none".
- **G3 (Nit). Joiner between a clause's hot flags and its source line.**
  AT80 and AT81 say "followed by H-x's hot flags and source line" with
  no separator. AT81's "printed text is unchanged" needs ", " (today:
  "give `--hot-child <P>:<len>`, with seed …"). **Fix:** in part 5, add
  "Cited together, a clause's hot flags and source line print as the
  flags, ", ", then the source line."
- **G4 (Nit). AT21: "H-S's new-root source line follows"** has no
  separator. AT47 uses "; ". **Fix:** "follows after "; "".
- **G5 (Nit). Line citations.** (a) is at 1552-1553 (C says 1549-1551),
  (d) at 1551 (C: 1549-1550) and (c) at 1573 (C: 1572). Each find-string
  is unique, so this is harmless.
- **Observation, no cell.** The B1 fallback counts H-N's <P'> in "the
  step needs". With only A and P free, one root seat and H-N, it drops
  the root line, although @1 = P with <P'> = A would allow it. The
  ordinary command is correct, so nothing fails.

## 5. Cells re-walked with C's final text

Here C0 = `mr create --supersedes <card strings> <chain flags>` and
G(i) = `--replace @i --keys @i=KEY --word1 @i=WORD1`.

Cards (relabelled, so that no root makes A):
- **S**: @0 = A, @1 = B (the hot parent), @2 hot = child B/24/3.
- **N**: @0 = A, @1 = C, @2 hot = child B/24/3; B fills no seat.
- **R**: @0 = B, @1 = C, both root-made (mask {B, C}); @2 hot = child C/24/3.

| cell | input | <R>, clause, letters | composed command (after C0) | WC | WB | UR | TK | CH |
|---|---|---|---|---|---|---|---|---|
| R1 | R, `root --root-letters B,C` | {@0,@1,@2}; H-S; A skipped: @0 = D, @1 = E, P' = E | G(0) G(1) `--replace @2 --hot-child E:24 --first-hot-child E` …. Root line: seats @0 and @1, letters D and E, `--seat-map D,E,hot`, plus "the hot seat's new parent E is then the new root's child …". T11m: {D,E} placed. `check_word1` agrees. | no | no | no | no (@0 replaced: r6 I-1 closed) | no (one command per route) |
| R1b | R, `signer@0 signer@1` | {@0,@1,@2}; H-S; no root, so A is not skipped: @0 = A, @1 = D, P' = D | G(0) G(1) `--replace @2 --hot-child D:24 --first-hot-child D` … | no | no | no | no | no |
| 12b | N, `signer@0 signer@B` | {@0,@2}; H-N (B among the thief's seeds); @0 = D (A, B, C used; B by the hot bundle entry), P' = E | G(0) `--replace @2 --hot-child E:24 --first-hot-child E` …. Lead: fresh D, then "the hot seat's new parent seed, which fills no seat: fresh letter E …; list it in your creator role". | no | no | no | no (one command: r6 I-1 closed) | no |
| K1 | N, `hot signer@0` | {@0,@2}; H-K (B not taken, not destroyed); @0 = D | G(0) `--replace @2 --hot-child B:24 --retire-child B/24/I` …. H-K source has no fp (B fills no seat). | no | no | no once I is filled or the flag dropped | no (r6 I-2 closed) | no |
| K2 | S, `hot signer@0` | {@0,@2}; H-K (@1 kept); @0 = C | G(0) `--replace @2 --hot-child B:24 --retire-child B/24/I` …. The source line ends ", and `--hot-parent-fp <fp>`, seed B's master fingerprint". | no | no | no | no | no |
| D1 | N, `--destroyed signer@B --destroyed ms1@B` (with or without `--destroyed hot`) | {@2}; H-N (both carriers named); P' = D | `--replace @2 --hot-child D:24 --first-hot-child D` …. Plain "then run this: " prefix (part 4 empty). | no | no | no | no | no (r6 M-3 closed) |
| D1-a | N, `--destroyed hot --destroyed signer@B` only (ms1@B survives) | B kept; the hot child is re-derived; <R> = ∅ | no command (C:349). Correct: nothing is compromised. | — | — | — | no | no |
| U1 (B1) | U, `root --root-letters N,O` | {@0,@1,@2}; H-S; with A skipped only P is free, so the step falls back: @0 = A, @1 = P, P' = A | G(0) G(1) `--replace @2 --hot-child A:24 --first-hot-child A` …. No root line, no AT17. | no | no | no | no | no |
| X5 | S, letters short | AT17, list form | Correct after OBJ-1. Under C's (a), AT17's "<list>" is the CH or wrong-text cell. | — | — | refusal | — | **yes until OBJ-1** |

AT21 (2) M3 (S, root made B) and M4 (card V) were re-walked as well, and
match C §6 exactly: `--seat-map A,C,hot,D` and `D,C,hot,E`, T11m passes,
and "…" holds the kept seat's `--keys` (C15).

**Totals after OBJ-1 and G1 are folded:** WC 0, WB 0, UR 0, TK 0, beside
the owner-ruled V4 residual and the deferred K1'.
