# Fold J r6 consensus round B: the Fable side, reconciling both round-A positions

Branch `spec/fold-j`, head `46ae8bfb` (`DESIGN_fold_J.md` last changed at
`0d6e66fd`; its line numbers are those of `24fa3143` and `c9a6dfd6`).
Inputs: the two drafts (`fold-j-r6-composition-rule-opus.md`, `-fable.md`),
the two round-A reports (`fold-j-r6-consensus-fable-on-opus.md`, F-A;
`fold-j-r6-consensus-opus-on-fable.md`, O-A). Nothing tracked is edited.

**Counts: 43 points. 33 AGREED, 8 CONCEDE, 2 HOLD.** Both HOLDs are
points the Opus side has not yet seen (they were found in round A by this
side, or in this round in Opus's merged text), not points it has refused;
each shows a concrete cell. Where the two round-A reports **crossed**
(each side conceded the other's draft position: the `--retire-child`
form, AT84, `--word1` on root-filled seats), this side takes Opus's
round-A position, so nothing there stays open.

**Machine checks run for this round** (all at head, read-only):
- SPEC:13736-13745: the root's letter mask is "15 bits, one per letter B
  to P"; entropy bits 0-3 are "letter A (4 bits, 0000)", the root's own
  block. **No root can make letter A.** Design §3.2 line 878: "Letter A
  is available to an ordinary seed when it is fresh. On a root card it
  is labelled "seed A (your own seed, not a root)"" — so a root card with
  no seat at A has A free, and the letters step as Opus wrote it assigns
  it first (C2).
- SPEC:21817-21822 (T11m): every mask letter must be taken by a non-hot
  seat of the card.
- Design ITEM table (line 1287): `@<L>`, `ms1@<L>`, `signer@<L>` are the
  letter items for a seatless hot parent, "as the seat forms"; AT35
  (line 1620) refuses `--destroyed @<i>` ("name what was destroyed:
  `ms1@<i>` … or `signer@<i>`"). So `--destroyed @<P>` is refused too,
  and a seatless parent's carrier test names `ms1@<P>` and `signer@<P>`
  only (C25: this side's round-A text was wrong to list `@<P>`).
- Design line 390 ends "no-room refusal leads with it (AT18)."; line 392
  starts "**Why O1 was needed.**" (C38: Opus's anchor is right).
- §7.2 J1 flag list (lines 1570-1574): `create`'s list is
  "`--addendum-to`, `--supersedes`, `--replace` and `--no-other-addenda`";
  `--card` is absent (C31).
- §3.3 line 812: AT21 (2)'s "`--shapes` file adds the new person's seat";
  no text gives that seat a number (C10).
- AT17 (line 1602), AT16 (1601), AT43 (1628), AT76 (1661) read in full;
  the AT17 adaptation (C32) substitutes only its first clause.

---

## 1. Every point, reconciled

Columns: F-A = this side's round-A position; O-A = Opus's round-A
position; final = this side's position now. Cells named: WC wrong card,
WB wrong seat binding, UR unrunnable as printed, TK thief key, CH a
choice left to the user or implementer.

| # | point | F-A | O-A | final |
|---|---|---|---|---|
| C1 | Who assigns a new seed's letter (F#1, O#1) | conceded: `mr` assigns, lowest free, seat order, H-N's <P'> last | held the same | **AGREED.** |
| C2 | **Letter A in a root-form run** (F-A §2 S3r/M3, new) | skip A whenever the root line can print, and in AT21 (2) | not seen; O-A's merged Letters step takes "the lowest letter that no card … names", A included | **HOLD** (unanswered). Cell: card S with no seat at A (allowed, §3.2 line 878), `root --root-letters B` or AT21 (2): the step gives @1 letter A and the root line prints "make the new root with letters A, …", which no root can make (mask B … P, SPEC:13738). UR. §2 below. |
| C3 | `--word1 @<i>=WORD1` always on an ordinary new seed (F#2, O#3) | conceded | held (D-1) | **AGREED.** |
| C4 | No `--word1` on a seat the new root fills (O#3) | my draft: `--keys` alone; conceded "always" in round A | conceded to my draft: the user has no WORD1 for a derived child; the letter is in `--seat-map` | **CONCEDE** to O-A (= my draft; my round-A concession is withdrawn as moot). |
| C5 | Hot clauses named H-K, H-S, H-N, H-R (F#3) | conceded | — | **AGREED.** |
| C6 | `--retire-child` form (F#4, O#5) | conceded to `RETIRE_CHILDREN` | conceded to the literal `--retire-child <P>/<len>/I` + the after-command sentence; machine check: a bare `RETIRE_CHILDREN` is parsed as the `[template]` positional and refused as "not a template" | **CONCEDE** to O-A: the literal flag. The misleading refusal is a concrete UR cell; the literal flag's refusal names the flag. Zero children: the sentence says drop it; several: repeat it (`hotrun.rs:85`, repeatable). |
| C7 | `--retire-child` printed by AT47 only, for `hot` named plain (D-4) | agreed | agreed | **AGREED.** |
| C8 | `--shapes <file>` stays in AT21's command (F#5, O#11) | conceded | held | **AGREED.** |
| C9 | AT21 (2) prints the new root's letters, the new person's <N> included (F#6, O#9, D-8) | conceded, proposed <N> | held, extended to <N> | **AGREED.** |
| C10 | AT21 (2): the new seat is @<n>, <n> the card's seat count, <N> last in <map> (O-A §4.2, new text) | — | proposed, owner to confirm | **CONCEDE.** It removes a CH cell (the map needs the new seat's position); appending is the one position `mr` can state before <file> exists. Owner confirms with the row. |
| C11 | Scope: the rule governs what `mr` prints, not user-composed runs (F#7) | conceded | — | **AGREED.** |
| C12 | AT80, AT81, AT83 cite the clause; no row spells its own flag set (F#8, O#13) | held | conceded | **AGREED.** |
| C13 | "…" enumerated, with an exclusion list (F#9, O#10) | held | conceded, amended: a room successor's kept seats' `--keys` are in "…" | **AGREED**, amendment accepted: my draft's "no `--keys` is ever inside …" made AT18's command keyless. |
| C14 | **"…"'s kept-seat clause covers AT21 (2)** (new, this round) | — | O-A part 7: "each kept seat's `--keys @<i>=KEY` (one per AT76 line the row prints)" | **HOLD** (unanswered). Cell: AT21 (2) prints no AT76 line (it says "a new key export for every other holder"), so read literally its "…" holds no kept seat's key and the command is refused for every non-root seat. UR. Fix in §3: the clause names the key export, not the AT76 line. |
| C15 | Root line condition: <R> holds every seat `--root-letters` names, `root` plain or `--destroyed` (F#10, O#8) | held | conceded | **AGREED.** |
| C16 | Root line text: Opus's one delta line + letters + `--seat-map <map>` + drop those seats' `--word1` (O#9) | held my condition, took Opus's wording | held, merged | **AGREED.** |
| C17 | `--seat-map <map>` printed in the root form (F#11, O#4) | held, strengthened to a literal map | conceded, same strengthening | **AGREED.** |
| C18 | Where `--seat-map` sits (F-A: part 3 beside `--root`; O-A: part 6 beside `--shapes`) | part 3 | part 6 | **CONCEDE** to part 6: immaterial to every cell; keeps AT21's two file-bound flags together. |
| C19 | AT84 rewrite (r6 M-4) (F#12, O#12) | conceded to Opus's rewrite | conceded to deferral: Minors go to FOLLOWUPS; the composed command never reaches AT84 | **CONCEDE** to O-A: defer. The owner's standing rule governs; K1' is reachable only by editing the printed command, and I note it for the owner in §4 without holding. |
| C20 | Flag order: per seat `--replace @<i> --keys … --word1 …` (F#13, O#16) | conceded | held | **AGREED.** |
| C21 | A predecessor without the path convention: AT47 composes a room successor with a one-line lead and AT76 per seat but @<h> (F#14, O#15) | held | conceded | **AGREED.** Lead wording: Opus's ("… its successor is a room successor, a full move: every seat gets a new round"), which names the design's term. |
| C22 | `--hot-parent-fp FP` user-filled in H-S; `<fp>` only in H-K/H-R where <P> is on the card (O#2) | my merged text already had it | held | **AGREED.** |
| C23 | <R> is the union of AT41's and AT43's lists; a mixed run `signer@0 --destroyed signer@1 --destroyed ms1@1` has R = {0,1,2} (O#6) | my merged text already had the union | held | **AGREED.** The thief-key reading of my draft's "or" (today's AT47 text) is closed by the union. |
| C24 | A seatless parent left with no carrier puts @<h> in <R> with H-N (O-1, O#7, D-5) | yes | conceded yes | **AGREED.** |
| C25 | The seatless carrier test names `ms1@<P>` and `signer@<P>` (F-A listed `@<P>` too) | `@<P>`, `ms1@<P>`, `signer@<P>` | `ms1@<P>` and `signer@<P>` | **CONCEDE**: `--destroyed @<P>` is refused (AT35, "as the seat forms"). |
| C26 | H-N's source sentence always says "listed in your creator role" (O#14) | my merged text had it | held | **AGREED.** |
| C27 | Lead lines live in the AT47/AT18 rows, not in §2.1 (O#17) | my merged text took Opus's structure | held | **AGREED.** |
| C28 | Seatless-parent lead says "is replaced", not "is compromised" (O#18) | took Opus's AT47 text | held | **AGREED.** (D1/N5: destroyed, not taken.) |
| C29 | The records-path clause in every source sentence (O#19) | held | conceded | **AGREED.** |
| C30 | Pointer edits: §2.1 History, §4.2 proc 3 step 3, §4.5 item 7 (O#20) | held | conceded | **AGREED.** |
| C31 | `create`'s `--card` added to §7.2's J1 flag list (O#21) | accepted | held | **AGREED.** |
| C32 | Letters exhausted: AT17's text in place of the letter lines, AT76 and the command (O-2) | AT17 with "for seats <list>" | AT17 for the first seat without a letter; "the hot seat's new parent" for the H-N parent | **AGREED**, Opus's wording (mine had no subject for the seatless parent). |
| C33 | T16 on `--supersedes --root -` (OQ3) | map printed; J2 spec decides T16 | T16 stays; J2 spec adds the kept-letter refusal; map printed | **AGREED** (the command is the same either way). |
| C34 | `--role` stays in "…" (OQ4, O-3) | J1 spec sentence | FOLLOWUPS line `owed-to-spec` (J1) | **AGREED**: the FOLLOWUPS line. |
| C35 | <R> empty: no AT47 line (OQ5) | agreed | agreed | **AGREED.** |
| C36 | §7.2's "…" sentence (F-A: reference only; O-A: today's sentence + "in a successor command exactly what part 7 lists") | reference only | merged | **CONCEDE** to O-A: other rows' "…" keep today's meaning. |
| C37 | §7.2 conventions: KEY, WORD1, FP, I user-filled "as KIT_PLATES"; `<P'>` redefined for H-N | (a)+(d) | merged (a), (d) and I | **AGREED.** |
| C38 | Insertion anchor: after line 390, before line 392 | 388/390 | 390/392 | **CONCEDE** (my draft was two lines off). |
| C39 | r6 fix texts I-1 (a), (b), I-2 not folded | agreed | agreed | **AGREED.** |
| C40 | Deferred minors absorbed: r5 M-1, M-5, N-4, N-5; r6 M-3, N-3; r5 I-2's collision (structural). Not absorbed: r6 M-1, M-2, M-4; S-2 | as listed, with M-4 absorbed | as listed, M-4 not absorbed | **AGREED** (M-4 per C19). |
| C41 | My draft's S4 "(WORD1's letter)" for a root-filled @<p> pointed at a WORD1 the command lacks (O-A §2) | — | defect | **AGREED**: S4 is dead (C1); LETTER survives only in AT80's seatless branch 2, where no root is involved (T11m). |
| C42 | My draft's AT21 "Resolved" command gave a root-made seat no letter source (F-A §1 end, O-A §2) | defect | defect | **AGREED**: closed by `--seat-map <map>` (C17). |
| C43 | Opus's root-form commands lacked `--seat-map` (T16 refusal) and asked WORD1 of a root child (O-A §2 S3r/M3/M4/N7r) | defect | conceded | **AGREED**: closed by C4 and C17. |

**Totals:** AGREED 33 (C1, C3, C5, C7-C9, C11-C13, C15-C17, C20-C24,
C26-C35, C37, C39-C43; C21 and C32 take Opus's wording inside an agreed
substance); CONCEDE 8 (C4, C6, C10, C18, C19, C25, C36, C38); HOLD 2
(C2, C14).

---

## 2. Every defect either round-A report found, addressed

| defect | found by | where it lived | addressed |
|---|---|---|---|
| Letter A assigned in a root-form run; the root line names a letter no root can make | F-A §2 | both drafts (Fable's LETTER had the same hole with no warning); O-A's merged Letters step still has it | Letters bullet, §3: "never A" in a run whose root line can print and in AT21 (2). HOLD C2. |
| "AT41's or AT43's list" leaves @0 carried in `signer@0 --destroyed signer@1 --destroyed ms1@1` (TK) | O-A #6 | Fable draft (today's AT47 wording) | <R> is the union, "each once (one run may name plain and `--destroyed` items together)". |
| "…" open-ended ("flags the run's own refusals name") | F-A #9 | Opus draft | part 7 enumerates and excludes. |
| "…" excludes every `--keys`, so a room successor's kept seats get no key | O-A #10 | Fable draft | part 7 includes each kept seat's `--keys @<i>=KEY` on a room successor. |
| That inclusion is tied to "AT76 lines the row prints", which AT21 prints none of | this round | O-A merged part 7 | part 7 names the export, not the AT76 line. HOLD C14. |
| S4 "(WORD1's letter)" points at a missing WORD1 for a root-filled @<p> | O-A §2 | Fable draft | S4 deleted with LETTER (C1). |
| AT21 "Resolved" root command: `--keys` only, no `--word1`, no `--seat-map`; a root-made seat's letter had no source | F-A §1, O-A §2 | Fable draft | `--seat-map <map>` printed (part 6). |
| Root-form commands refused by T16 (no `--seat-map`) | F-A #11, O-A #4 | Opus draft | same. |
| `--word1` asked for a root child the user never holds | O-A #3 | Opus draft | part 4's root-form variant: `--replace @<i> --keys @<i>=KEY`. |
| `--hot-parent-fp <fp>` where `mr` has no value (H-S, <P'> unseen) | O-A #2 | Fable draft | FP user-filled in H-S; `<fp>` only where <P> is on the card. |
| AT76's <L> unfillable under user-chosen LETTER | O-A #1 | Fable draft | letters assigned (C1). |
| `RETIRE_CHILDREN` parsed as the template positional | O-A §0 machine check | Opus draft | literal `--retire-child <P>/<len>/I` + after-command sentence (C6). |
| AT80 (b) a third spelling of H-N | F-A #8 | Opus draft | AT80 by reference (C12). |
| Seatless parent, every carrier destroyed, phone fine: no command, hot child parentless | O-A O-1 | Opus draft | @<h> joins <R>, H-N (C24); AT43's parenthetical changes. |
| Carrier test listed `@<P>`, which `--destroyed` refuses | this round, from AT35 | F-A merged | `ms1@<P>` and `signer@<P>` only (C25). |
| No root pointer on `--destroyed root` with every root seat carrierless (F3/S9) | F-A #10 | Opus draft | root line condition (C15). |
| Letters run out: no text | O-A O-2 | both drafts | AT17 adapted (C32). |
| Card without the path convention: a carry-over the design forbids | F-A #14 | Opus draft (my draft left it open) | room successor (C21). |
| Insertion anchor two lines off | O-A machine check | Fable draft | 390/392 (C38). |
| `create --card` missing from §7.2's J1 list | O-A "Not raised" | design, pre-existing | one-word fix (C31). |
| AT80's `<len>` undefined without `--hot-child` (r6 N-3) | both drafts | design | last sentence of AT80 (both drafts agreed). |

---

## 3. The FINAL merged rule

Base: O-A's merged §4.1 (which already carried this side's holds #8,
#9, #10, #11, #14), with three changes: the letter-A sentence (C2), the
kept-seat clause of part 7 (C14), and the seatless carrier test (C25).
Everything else is byte-for-byte O-A's.

### 3.1 §2.1 text (insert verbatim)

**Where.** A new last bullet of the **Successor** list in §2.1, after the
bullet that ends "no-room refusal leads with it (AT18)." (line 390) and
before the blank line and "**Why O1 was needed.**" (line 392).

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
      that fills no seat, its `ms1@<P>` and `signer@<P>` named with
      `--destroyed`, the test §4.5 applies to a seat's carriers). In
      AT21 (2): <seats>, every seat root <n> made, @<h> included when
      root <n> made its parent. In AT18: none. In AT80, AT81 and AT83:
      the run's own `--replace` seats, with @<h> added for AT83.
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
    - **The root line.** In AT47 only, printed when `root` is named
      (plain or with `--destroyed`) and <R> holds every seat
      `--root-letters` names (§3.3: a new root backs every root-made
      seat or none).
  - **Letters.** In `lost-or-stolen` and AT21 (2), each seat of <R> but
    @<h>, in ascending seat order, takes a fresh letter (§3.2): the
    lowest letter that no card given to the run names and that no
    earlier seat of <R> took. When the parent fills no seat and is
    replaced, the new parent seed <P'> takes the next such letter; when
    it fills seat @<p> and is replaced, <P'> is @<p>'s letter. In AT21
    (2), the new person's seat takes the next one after those, <N>. In
    a run whose root line prints, and in AT21 (2), the step never takes
    A: a root's mask covers B … P only (SPEC:13736-13745), and the two
    routes of AT47 share one set of letters. When fewer letters are
    free than this needs, the row prints AT17 for the first seat
    without one (for the new parent seed: "the hot seat's new parent"
    in place of "seat @<i>"), in place of its letter lines and the
    command. In a `create` refusal, <P'> is the letter the run read for
    seat @<p>, or the fresh letter `--hot-child` named.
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
       `--keys @<i>=KEY`, its key exported at its new path (the export
       AT76 asks for in AT18 and AT47, and "a new key export for every
       other holder" in AT21 (2)) and, outside AT21 (2), its template or
       `--shapes`; the hot child's source that the source sentence
       names; and, for an ordinary new seed whose words the runner
       holds, that seed in `--seeds` (it agrees with `--word1`). It
       never stands for a flag of parts 2 to 6.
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

Diff against O-A §4.1, for the Opus side's check: (i) the <R> bullet's
seatless carrier clause reads "its `ms1@<P>` and `signer@<P>` named with
`--destroyed`, the test §4.5 applies to a seat's carriers" (O-A: "each
of `ms1@<P>` and `signer@<P>` named with `--destroyed`"); (ii) the
Letters bullet gains the sentence "In a run whose root line prints, and
in AT21 (2), the step never takes A: …"; (iii) part 7's kept-seat clause
reads "its key exported at its new path (the export AT76 asks for in
AT18 and AT47, and "a new key export for every other holder" in AT21
(2))" (O-A: "(one per AT76 line the row prints)"). Nothing else differs.

### 3.2 Row texts and other edits, by source

| target | source | change against that source |
|---|---|---|
| AT47 | **O-A §4.2** (Opus's draft text with O-A's changes (a)-(e)) | None beyond §3.1: the root line's <letters> and <map> come from the Letters step, which never takes A when the root line prints. Where-column "…, when §2.1's <R> is not empty". Leads use §2.1's source sentences. Path-convention lead: "this card has no path convention: its successor is a room successor, a full move: every seat gets a new round", then AT76 per seat but @<h>. "then run this, …: " + the command, then §2.1's after-command sentences. Root line: "Or, to give seats <list> a new root's children instead of ordinary seeds (one new root plate; see \"The root plate is stolen\" in `mr --help`): make the new root with letters <letters>, and run the same command with `--root - --root-first-card` after <chain flags>, without the `--word1` of seats <list>, and with `--seat-map <map>`; `create` derives those seeds"; when @<p> is among <list>, H-S's root clause replaces its source sentence in that form. Letters exhausted: AT17 as the Letters bullet says. |
| AT18 | **O-A §4.2** (Opus's span replacement) | None. "Then run " + the composed command (a room successor, <R> empty, H-R exactly when the hot line prints); the hot line's source becomes H-R's source sentence; the printed command is byte-identical to today's. |
| AT21 | **O-A §4.2** (Opus's D-8 text) | None. "make the new root with letters <letters>, and <N> for the new person's seat, then run " + the composed command (room successor, new-root form, <R> = <seats>, part 4 without `--word1`, part 6 `--shapes <file> --seat-map <map>`), then ", with the new person's seat added in <file> as seat @<n>, <n> the card's seat count, filled by the new root's child at <N>". <letters> and <N> never include A (Letters bullet). Owner confirms @<n> (C10). |
| AT80 | **Fable draft §2** (reference form) with O-A's two notes | Kept: "… give " + H-K's hot flags (no `--retire-child`) and source sentence. Replaced: "… is replaced on this card by <P'>, so the successor takes a first hot child of <P'>: give " + H-S's hot flags and source sentence. Seatless, `--hot-child` absent or naming <P>: the existing two-branch text with "give " + H-K's hot flags and source sentence in branch 1, and "give " + H-N's hot flags with LETTER in place of <P'>, "LETTER its letter, " + H-N's source sentence (which names the creator role) in branch 2, AT16's list form after it as today. Seatless, `--hot-child` naming a fresh letter <P'>: "`--replace @<h>`: seat @<h> is the hot seat, and its parent <P>, which fills no seat of this card, is replaced by <P'>, so the successor takes a first hot child of <P'>: give " + H-N's hot flags and source sentence. Last: "In every form, <len> is the length the run's `--hot-child` gives, else the predecessor's child length." Absorbs r5 N-4, r6 N-3. |
| AT81 | **Fable draft §2** | Its "give `--hot-child <P>:<len>`, with seed <P> … master fingerprint" when <P> fills a seat of this card)" becomes "give " + H-R's hot flags and source sentence; the rest stays. |
| AT83 | **Fable draft §2** | "… Add `--replace @<h>` and " + H-S's hot flags and source sentence. |
| AT84 | **unchanged** (O-A #12) | r6 M-4 stays deferred in FOLLOWUPS. |
| AT43 | **O-A §4.2 (new text)** | Parenthetical: "(<list> includes @<h> when the hot parent is left with no carrier: a seat parent's seat, or a parent that fills no seat, its `ms1@<P>` and `signer@<P>` named with `--destroyed`)" — O-A's text with "every carrier of its letter" made concrete as the two items `--destroyed` accepts (AT35). |
| AT82, AT85, AT86 | unchanged | — |
| §7.2 conventions | **O-A §4.2** | `<P'>` "the letter of the new seed of seat `@<p>` on the successor, or, when the hot parent fills no seat, of the new parent seed (§2.1 "The successor command")". Append "In a successor command, KEY is a seat's key exported at the path AT76 gives, WORD1 its new seed's first word, FP a new parent seed's master fingerprint, and I a retired child's index; the user fills each, as KIT_PLATES." |
| §7.2 "…" sentence | **O-A §4.2** | "A row's "…" stands for flags the run's own refusals name (the tip, a key per seat), as in today's texts; in a successor command it stands for exactly what §2.1 "The successor command" part 7 lists." |
| §7.2 J1 flag list | **O-A §4.2** | "and `create`'s `--card`, `--addendum-to`, `--supersedes`, `--replace` and `--no-other-addenda`". |
| §4.2 proc 2 step 4; proc 3 step 3; §2.1 History; §4.5 output item 7 | **Fable draft §2**, as O-A took them | proc 2: "the fresh letter for each new seed" in place of "the free letters"; proc 3 step 3: "(§2.1 "The successor command", H-S)"; History: "as the H-S and H-N clauses of "The successor command" print (review r4 M-1)"; §4.5 item 7: "AT47 (the successor command, §2.1)". |
| §3.2 (new, one clause) | this round | After "Letter A is available to an ordinary seed when it is fresh." (line 878) add: "A run whose successor command can carry a root line never assigns it (§2.1 "The successor command", Letters)." One sentence, so the §3.2 reader is not surprised when AT47 skips a free A. |
| FOLLOWUPS | both | New line `owed-to-spec` (J1): a successor's `--role` (typed anew or read from the predecessor; a role naming a replaced seat's old letter). New line `owed-to-spec` (J2): T16 on `--supersedes --root -` (kept-letter refusal; O31 beside it). r6 M-4 stays `deferred-minor`. |
| r6 fix texts I-1 (a), (b), I-2 | both | Not folded; the Status paragraph and the r6 fold report say so. |
| Deferred minors absorbed | both | r5 M-1, M-5, N-4, N-5; r6 M-3, N-3; r5 I-2's letter collision (structural). Not absorbed: r6 M-1, M-2, M-4; S-2. |

**Texts that become dead:** Opus draft §4 items 1, 2, 4, 6 (not item 3,
AT84; item 5 as "not folded"), plus Fable draft §5 items 3, 6, 8, 9.

### 3.3 Cells the final text changes against the two round-A merges

| cell | O-A merged | final | why |
|---|---|---|---|
| S3r, N7r, M3 on a card with no seat at A | letters A, …; root line "make the new root with letters A, …" | letters B, … (A skipped); root line names only mask letters | C2: UR. |
| S3 (ordinary route, root line printed) | letters A, … | letters B, … | C2: the two routes share one letter set (D-6 "the same command"). |
| M3, M4 (AT21) kept non-root seats | "…" holds no key (no AT76 line printed) | "…" holds each kept seat's `--keys` | C14: UR. |
| N5, N6 carrier test | "each of `ms1@<P>` and `signer@<P>`" | same items, named as what `--destroyed` accepts (AT35) | C25: wording only; no cell changes. |

Every other cell of both round-A tables composes the same command under
the final text as under O-A's merged text: WC 0, WB 0, UR 0 (every
refusal cell is a refusal, not a mis-print), TK 0 beside the owner-ruled
residual (AT80 seatless branch 1), CH 0 beside the owner-confirmed @<n>.

---

## 4. Remaining HOLDs, for the owner

Both are points the Opus side has not answered, not points it refused.
If Opus accepts them in its round B the rule is at consensus with no
owner question; if it does not, the owner decides these two.

**HOLD C2 — the letters step never takes A in a root-form run.** The
root's letter mask has one bit per letter B to P (SPEC:13736-13745); the
root's own word 1 sits in block A ("letter A (4 bits, 0000)"), and no
root can make letter A. Design §3.2 (line 878) keeps A available to an
ordinary seed, on a root card too, so a root card whose seats are at
B … is a card where A is free. On that card, Opus's merged letters step
("the lowest letter that no card given to the run names") gives the
first replaced seat letter A, and the root line then says "make the new
root with letters A, D", an instruction the user cannot follow and
`mr root` cannot encode; in AT21 (2) the same step gives a root-filled
seat, or the new person's <N>, letter A. Unrunnable as printed, on a
plausible card, on the one route (a stolen root) where the user is under
most pressure. The fix is one sentence in the Letters bullet, and it
skips A on the ordinary-seed route of the same run too, so that the root
line stays "the same command with `--root - --root-first-card` …" (Opus's
own D-6): the cost is one letter in a run that would otherwise take it.
The owner may prefer A kept for the ordinary route and a separate letter
set for the root route; that breaks D-6's one-command property and I do
not recommend it.

**HOLD C14 — part 7's kept-seat clause must cover AT21 (2).** Opus's
merged part 7 puts a room successor's kept seats' `--keys` into "…" "one
per AT76 line the row prints". AT18 and AT47 print AT76 per kept seat,
so they are covered; AT21 (2) prints no AT76 line (its text says "a new
key export for every other holder"), so read literally, by the Sonnet
implementer the standing rule assumes, its "…" holds no kept seat's key
and the composed command is refused for every non-root seat. The fix is
to tie the clause to the key export itself ("its key exported at its new
path", naming AT76 and AT21's phrase), not to the printed AT76 line. No
cell changes under it except M3/M4, which become runnable as printed.
This is a wording defect in text written in round A, which neither draft
had and the gate could not reach; I expect Opus to accept it.

**Not held, noted for the owner.** (1) AT84 (r6 M-4): both sides now
defer it per the standing Minor rule. The one path to a lost key through
it is a user who edits the printed command to drop `--replace @<h>` and
then follows AT84's first remedy; the owner may wish to raise M-4's
priority in FOLLOWUPS without reopening this fold. (2) AT21's "@<n>, <n>
the card's seat count" is new text from the Opus side that this side
accepts; it needs the owner's confirmation with the row's re-approval.
