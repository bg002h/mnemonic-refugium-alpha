# Fold J r6 consensus round A: Fable on the Opus composition-rule draft

Branch `spec/fold-j`, head `c9a6dfd6`. Under review:
`fold-j-r6-composition-rule-opus.md`; my side:
`fold-j-r6-composition-rule-fable.md`; artifact `design/DESIGN_fold_J.md`
(line numbers at this head; the two drafts' numbers at `24fa3143` still
hold, only agent-reports changed since). Nothing tracked is edited.

**Machine checks run for this round.** `target/debug/mr create --help`
(built at `24fa3143`): `--word1 <@j=word>`, `--seat-map <letters>`,
`--keys <mk1…|records>`, `--seeds`, `--hot-child <letter:12|24>`,
`--first-hot-child <letter>`, `--retire-child <letter/12|24/i>`, `--root
<->`, `--role`; no `--card`, `--supersedes`, `--replace`,
`--root-first-card`. `crates/mr-cli/src/create/rootrun.rs:141-146`: a
`--root` run with no `--seat-map` is refused (T16, "a `--root` run takes
`--seat-map` with every cold seat's letter (`hot` for the hot seat …)").
`crates/mr-codec/src/seating.rs:5451-5498`: `check_word1` compares a
`--word1` with the map letter and the given seed's letter, refusing only a
disagreement. `seating.rs:5654-5668`: `HotParentSharedLetter` fires only
for a given seed that derives no seat's key and shares a seat's letter.
SPEC:13736-13752: a root's mask is **15 bits, B … P**, chosen by the maker
("chosen bits, like letter A"); a root never makes letter A.
SPEC:21817-21822 (T11m): every mask letter must be taken by a non-hot
seat. Design §3.2 (line 884): "Letter A is available to an ordinary seed
when it is fresh".

**Counts: 14 material differences; 9 conceded to Opus, 5 held. Two
Opus-only findings accepted (O-1, O-2, and the `--card` gap). One new
defect found in both drafts (letter A in the root form, §2 cell S3r/M3).**

---

## 1. The material differences, cell by cell

The cells are those the brief names: wrong card (WC), wrong seat binding
(WB), unrunnable as printed (UR), thief key (TK), a choice left to the
user or the implementer (CH). "Neither" means both commands pass every
cell and the difference is quality.

| # | difference | Fable | Opus | verdict |
|---|---|---|---|---|
| 1 | Who picks a new seed's letter | user: LETTER from AT16's list; "no two the same" lead | `mr`: lowest free letter, seat order, H-N's <P'> last (D-2) | **Opus.** CH cell: Fable's LETTER is a choice left to the user in every H-S/H-N command and in AT21; a mistyped LETTER is refused (AT82 form 2, or AT80 when no seed of that letter is given), never a wrong card, but the refusal round is avoidable. Opus's step is today's AT47 shape ("fresh letter <L>", the one-letter form, approved through r5) made deterministic, and it closes r5 I-2 step 5 structurally. One fix needed: the step must skip A whenever a root line can print (§2, new defect). |
| 2 | `--word1` per replaced cold seat | `--word1 --keys` for an ordinary seed; `--keys` alone for a privacy replacement and for a root-made seat (letter via `--seat-map`) | `--replace @i --keys @i=KEY --word1 @i=WORD1` always (D-1), grouped per seat | **Opus**, with one addition I hold (#11). `lost-or-stolen` never composes a privacy replacement, so that branch of Fable's part 5 composes nothing. Per-seat grouping reads better than Fable's "all `--replace` first". For a root-made seat `--word1` is redundant beside `--seat-map` but harmless (`check_word1` compares; the creator has the child's words from `mr child` at the sitting anyway). |
| 3 | Hot clause structure | X table (4 rows) + parts 6 (a)(b)(c) and 7 | four named clauses H-K, H-S, H-N, H-R | **Opus.** Same coverage (Fable rows 1 and 3 = H-K; row 2 = H-S; row 4 = H-N; part 7 = H-R; I re-derived each on the case table). Names let a refusal row cite one clause ("= H-S") instead of a row-and-column of a table. |
| 4 | `--retire-child` in the command | literal `--retire-child <P>/<len>/I` once + S2 ("one per child; drop when none") | `RETIRE_CHILDREN`, a user-filled capital defined in the H-K line (D-3); AT47 only (D-4) | **Opus.** Fable's literal single flag misprints the zero-children and many-children cases (CH/UR cell: the user must edit the printed command). AT4's `KIT_SEAT_CHECKS` is the same shape (a capital standing for zero or more arguments; design line 1589). |
| 5 | AT21's `--shapes <file>` | moved into "…" | stays in the command (step 6) | **Opus.** AT21's next words are "with the new person's seat added in <file>": the command is what binds `<file>`. Moving it was gratuitous. |
| 6 | AT21's root letters | LETTER + S4 | "make the new root with letters <letters>, and one more letter … for the new person's seat" (D-8) | **Opus.** Runnable: the mask is chosen bits (SPEC:13739), so the maker can make a root with exactly those letters, and T11m then passes because each is a seat's. Fable's LETTER leaves the user to pick the mask (CH). Small improvement I propose: `mr` assigns the new person's letter too (the next free one), so no user choice remains. |
| 7 | Scope of the rule | also "a remedy made of its flags" and user-composed runs (privacy replacement) | the three printed commands plus the hot clauses AT80/AT83 cite | **Opus.** A user does not read §2.1 before typing `create`; the rule governs what `mr` prints. |
| 8 | AT80, AT83, AT81 text | each cites the clause; no row spells a flag set | AT80 gets a prepended pointer **and** keeps its three spelled forms; AT83, AT81 unchanged but for a source note | **Hold (Fable).** The owner's ruling is one rule "and the other rows that print a successor command or its hot flags". Two spellings of the same flags are the drift class this ruling kills, and Opus's own AT80 (b) proves the point: it spells H-N a third time. Cost is one re-approval per row, which the fold already incurs for AT47, AT18 and AT21. Merged: each form cites "<clause>'s hot flags and source line". |
| 9 | What "…" holds | enumerated (tip, `--role`, shapes, `--seat-map`, the hot source); nothing else | "§7.2's flags the run's own refusals name", plus an exclusion list | **Hold (Fable), merged with Opus's exclusion list.** An open-ended "…" is a CH cell for the implementer (which refusals count?). Enumerate what it holds and say what it never holds. |
| 10 | When AT47 prints the new-root line | `root` named at all and R holds every seat root <n> made (S3) | `root` named plain only (D-6) | **Hold (Fable's condition, Opus's wording).** `--destroyed root --destroyed signer@0 --destroyed signer@1` (every root-made seat carrierless) is procedure 5 route (b), "a successor now (with a new root, O22, if it replaces every root-made seat)", and §3.3 allows it. Opus's S9 prints no root line there. Not a safety cell (the ordinary route prints and is right), but the condition "R holds every seat `--root-letters` names" is as simple and covers both. Opus's one-delta-line wording is better than Fable's S3 and is kept. |
| 11 | T16's `--seat-map` in the root form | named in "…" (part 8) and in S3; OQ3 | not mentioned; S3r and M3 marked "runs: yes" | **Hold, strengthened.** As built, the root-form command is refused by T16 until `--seat-map` is added (rootrun.rs:141-146). Opus's "…" convention covers it (the run's own refusal names it), so it is not UR by the design's own definition, but it is a refusal round the rule can avoid: with letters assigned by `mr` (#1), `mr` knows the whole map (kept seats from the card, replaced seats from the letters step, `hot` at @<h>) and can print `--seat-map <map>`. Merged part 3 prints it. OQ3 (does T16 bind a `--supersedes --root -` run at all?) stays for the J2 spec; printing the map is right under either answer, since §2.1 lists `--seat-map` as a letter source on a successor. |
| 12 | AT84's remedy order | r6 M-4 left deferred | rewritten, "add `--replace @<h>`" first (D-7) | **Opus.** K1' is a thief path when the user follows the first remedy; it is the one Minor whose literal following loses a key, and AT84 is the hot-clause neighbour the fold rewrites anyway. |
| 13 | Flag order inside the command | `--replace`s, then per-seat `--word1 --keys` | per-seat `--replace --keys --word1` | **Opus.** Immaterial to every cell; per-seat grouping is easier to check by eye. |
| 14 | A predecessor without the path convention (`upgrade` card) | raised: OQ2 (cell U1); §2.1 line 373 says its successor is always a room successor, AT47 composes a carry-over | not raised | **Hold (Fable).** A real UR cell: the carry-over command on such a card is refused (or, worse, if nothing refuses, it is a carry-over the design forbids). The merged rule decides it (§3, OQ2). |

Opus-only findings, accepted: **O-1** (N6), **O-2** (X5), and the
§7.2 **`--card`** gap for `create` (controller-verified; a one-word
list fix, included in §4's edits because §7.2's conventions paragraph is
a text this fold touches).

Fable's draft also carried one error Opus did not make: its AT21
"Resolved" command prints `--keys @<i>=KEY …` with no `--word1` and no
`--seat-map`, so a root-made seat's letter has no source in the command
at all; T16's refusal rescues it, but it is the same "…" dependence as
#11, and D-1's argument (a `--replace` seat nothing names keeps the old
letter) applies on a card without fingerprints.

## 2. Every cell where the two rules compose different commands

Cards as Opus §3 (S: @0 = A, @1 = B the hot parent, @2 hot = B/24/3; N:
B seatless). Fable cell ids in brackets.

| Opus cell | Fable | the difference | either wrong? |
|---|---|---|---|
| S2, S2r [4, 5] | `--hot-child C:24 --first-hot-child C` vs `LETTER:24 … LETTER` | letter known vs user-filled | Neither. A user who makes @1 at another letter than C gets AT82 form 2 (refusal). Opus's has no user-filled letter. |
| S3 [6], S4 [R1b] | as S2 with G(0) G(1); P' = D vs LETTER | same | Neither. |
| S3r [7] | Opus: `--root - --root-first-card` G(0) G(1) `--replace @2 --hot-child D:24 --first-hot-child D`, "make the new root with letters C, D"; Fable: `--keys` only, LETTER, `--seat-map` in "…" | (a) `--word1` for root children; (b) `--seat-map`; (c) **letter A** | (a) neither: `check_word1` agrees with the map. (b) both refused by T16 as printed; both rely on "…" (Fable names it). (c) **both wrong on a card where A is free**: Opus's letters step assigns A first ("the lowest letter that no card given to the run names"), §3.2 allows A for an ordinary seed, and then the root line says "make the new root with letters A, …", which no root can (mask B … P, SPEC:13738). Fable's user-chosen LETTER has the same hole with no warning. A root-mode first card whose creator's own seed is not A, or any chain that never used A, reaches it. Fix in §4: the letters step never takes A in a run whose root line can print, and never in AT21 (2). |
| S6 [K2], N4 [K1] | `--replace @2 --hot-child B:24` RC vs `… --retire-child B/24/I` | RC vs literal | Fable's misprints zero or several children (#4). |
| S7 [21], S9 [F2] | C vs LETTER | same as S2 | Neither. |
| N2 [12], N3 [12b], N5 [D1], N7 [12d] | D/E vs LETTER; Opus's AT16 one-letter form for <P'> vs Fable's list form + "no two the same" | same | Neither. Opus's is structural; Fable's depends on the user obeying "no two the same" (else `HotParentSharedLetter` or the two-seeds refusal: refusals, not wrong cards). |
| N7r [12d root line] | Opus prints the root line with letters D only (E stays an ordinary seed); Fable S3 prints too (R ⊇ {@0}) | none in the command; letter A as S3r | A as S3r. |
| M3 [17] | `--shapes <file>` in vs out; D vs LETTER; `--word1` in vs out; `--seat-map` | #5, #6, #2, #11, and letter A | Letter A as S3r; `--shapes` better in (#5); `--seat-map` as #11. |
| M4 [18] | identical but `--shapes` | #5 | Neither. |
| N6 [—] | Opus: no command, O-1; Fable's R text ("or is left with no carrier", no "seat" qualifier) would add @<h> | Fable's R is wider than AT43's parenthetical, which Fable claimed to quote | Fable's text and AT43 disagree, so Fable's is the one that is wrong as written; the answer to O-1 (§3) makes Fable's reading the rule and fixes AT43. |
| X5 [—] | Opus: O-2; Fable: silent | — | Fable's silent (CH for the implementer). Answered in §3. |
| U1 [OQ2] | Fable: open; Opus: carry-over composed | — | Opus's is UR on that card (#14). Answered in §3. |
| AT80 V4, V5 | Opus: three spelled forms + H-N spelled; Fable: cites the clause | #8 | Neither wrong today; Opus's is the drift class. |

No cell gives a wrong seat binding or a thief key under either rule. The
one wrong-as-printed cell shared by both is letter A in the root form.

## 3. Open questions, with my proposed answers

- **Fable OQ1 / Opus D-6 (the new-root pointer in AT47).** Print it, as
  Opus's one delta line, when `root` is named (plain or `--destroyed`)
  and <R> holds every seat `--root-letters` names (#10). With
  `--destroyed root` alone <R> is empty and nothing prints (S8), as
  both drafts have.
- **Fable OQ2 (a predecessor without the path convention; cell U1).**
  Decide in the rule: on such a predecessor AT47's command is a room
  successor (part 2 prints `--room 16`), its lead says why in one line
  ("this card has no path convention: its successor is a full move, every
  seat at a new round"), AT76 prints for every seat but @<h> (as AT18),
  and the hot clause is H-K/H-S/H-N when @<h> is in <R>, else H-R. This
  is what §2.1 line 373 already requires; the rule only stops
  contradicting it. Owner to confirm, since it widens AT47's lead.
- **Fable OQ3 (T16 on `--supersedes --root -`).** The J2 spec decides;
  the rule prints `--seat-map <map>` in the root form either way (#11).
  If the spec reads kept seats from the predecessor and refuses a map,
  part 3 drops it: one line to change, no other text.
- **Fable OQ4 / Opus O-3 (`--role`).** Keep `--role` in "…" and do not
  compose it. A role lists seeds by letter and the successor's letters
  change, so roles are typed anew for a successor, as for any `create`;
  today's refusals (an empty `--role`; a listed letter no seed or seat
  supplies; a seatless parent no role lists, SPEC:17648-17651) are the
  checks, and the H-N source line's "listed in your creator role" is the
  one role fact the rule names. The J1 spec records "roles are typed
  anew" in one sentence; no command changes.
- **Fable OQ5 (<R> empty).** No new line. AT42 ("nothing moves; write it
  in the journal"), AT44 and AT50 already say what to do, and a "no
  successor is needed" line would be wrong on `--destroyed root` (route
  (a) is urgent, AT50/AT65).
- **Opus O-1 (N6: seatless parent, every carrier destroyed, phone
  fine).** Yes: @<h> joins <R>, with H-N. `--destroyed hot` restores the
  child "from its parent" (ITEM table); with no carrier of the parent
  left, the hot wallet is restorable from nothing cold, and a parent
  that can never make another child is the case H-N exists for. AT43's
  parenthetical gains "(or the hot parent's seed, when it fills no
  seat)", and §4.5's "for `--destroyed`" clause names the seatless
  parent beside the seats. Not a key-safety change; it removes a silent
  step.
- **Opus O-2 (X5: fewer free letters than the letters step needs).**
  Yes, AT17's text, adapted: AT47 prints "no letter is free for seats
  <list>: …" (AT17 with the seat list; its new-set pointer and its
  round-0 warning unchanged) in place of the AT16 lines, AT76 and the
  command; the rest of the output (AT49, AT50, AT51) prints as before.
  §4.2 procedure 3 step 3 already says "If letters are exhausted, make a
  new seed set instead".
- **Opus D-5 (seatless parent "replaced" by every carrier destroyed).**
  Agree, and note it inherits r4 M-7 (`--held` cannot name a seatless
  parent), which stays deferred.
- **New: letter A in the root form.** Decided in the rule text (§4,
  Letters bullet): A is skipped when the root line can print and in
  AT21 (2). The ordinary-seed route in such a run loses one letter, so
  that the two routes share one set of letters (D-6's "the same command"
  holds).

## 4. The merged rule

Opus's structure and names throughout; Fable's enumerated "…", its
`--seat-map`, its root-line condition and its row-cites-clause pattern
folded in; new text for letter A, the path-convention case, O-1, O-2 and
the hot-flag definition.

**Where.** §2.1, a new last bullet of the **Successor** list, inserted
after the bullet ending "The no-room refusal leads with it (AT18)."
(line 390 at `c9a6dfd6`) and before "**Why O1 was needed.**" (line 392).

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
      AT41 lists and every seat AT43 lists, each once (§4.5 "What it
      computes": @<h> is among them when `hot` is named plain, when the
      hot parent is among the thief's seeds, and when a seat left with no
      carrier is the hot parent's, or, for a parent that fills no seat,
      when every carrier of its seed is named with `--destroyed`); each
      seat of <R> but @<h> gets a new seed. In AT21 (2): <seats>, every
      seat root <n> made, @<h> included when root <n> made its parent;
      each gets a new root's child. In AT18: none.
    - **The kind.** AT47's command is a carry-over successor, except on
      a predecessor without the path convention (an `upgrade` card,
      above), whose successor is always a room successor: there AT47's
      lead says "this card has no path convention: its successor is a
      full move, every seat at a new round", and AT76 prints for every
      seat but @<h>. AT18's and AT21 (2)'s are room successors.
    - **The hot entry.** On a card with a hot seat: @<h>, and, from the
      predecessor's hot entry (SPEC:17650), its parent <P>, length <len>
      and index <j>; @<p> is the seat <P> fills, when it fills one.
    - **The parent's fate.** *Replaced* when <P> fills seat @<p> and
      @<p> is in <R> with a new seed; or when <P> fills no seat and
      either <P> is among the thief's seeds (§4.5 "What it computes") or
      every carrier of seed <P> is named with `--destroyed` (AT43's test
      for a seat's seed, applied to the letter items `@<P>`, `ms1@<P>`
      and `signer@<P>`). *Kept* otherwise. In `create`, AT80 reads the
      fate from the run instead (AT80).
    - **The root line.** In AT47 only, printed when `root` is named
      (plain or with `--destroyed`) and <R> holds every seat
      `--root-letters` names (§3.3: a new root backs every root-made
      seat or none).
  - **Letters.** Each seat of <R> but @<h>, in ascending seat order,
    takes a fresh letter (§3.2): the lowest letter that no card given to
    the run names and that no earlier seat of <R> took. When the hot
    clause is H-N, <P'> is the next such letter. When it is H-S, <P'> is
    the letter seat @<p> took. In a run whose root line prints, and in
    AT21 (2), the step never takes A: a root's mask covers B … P only
    (SPEC:13738), and the two routes share one set of letters. In AT21
    (2) the new person's seat takes the next such letter after them.
    When fewer letters are free than the step needs, AT47 prints AT17's
    text, with "for seats <list>" in place of "for seat @<i>", instead of
    the AT16 lines, AT76 and the command; the rest of its output is
    unchanged.
  - **The command.** Its parts, in this order, one space between parts:
    1. "`mr create --supersedes <card strings> <chain flags>`";
    2. for a room successor, "`--room 16`";
    3. in the new-root form (AT21 (2), and AT47's root line),
       "`--root - --root-first-card --seat-map <map>`", <map> one letter
       per stored seat of the predecessor in its order: a kept seat's
       letter as the card shows it, a seat of <R>'s letter from the
       letters step, `hot` at @<h> (T16, SPEC §5c "Root mode");
    4. for each seat @<i> of <R> but @<h>, in ascending seat order,
       "`--replace @<i> --keys @<i>=KEY --word1 @<i>=WORD1`";
    5. the hot clause that applies, if one does. Each clause is
       "`--replace @<h>`" (H-K, H-S, H-N) followed by its **hot flags**,
       which are what a `create` refusal cites:
       - **H-K**, @<h> in <R> and the parent kept: hot flags
         "`--hot-child <P>:<len>`", followed, in AT47 only, by
         "RETIRE_CHILDREN";
       - **H-S**, @<h> in <R> and the parent replaced, filling seat
         @<p>: hot flags "`--hot-child <P'>:<len> --first-hot-child
         <P'>`";
       - **H-N**, @<h> in <R> and the parent replaced, filling no seat:
         hot flags "`--hot-child <P'>:<len> --first-hot-child <P'>`";
       - **H-R**, a room successor with @<h> not in <R>, exactly when
         its shapes (`--shapes` or the template) use @<h>, which is when
         AT18's hot line prints: hot flags "`--hot-child <P>:<len>`" and
         no `--replace`;
       - none otherwise: a carry-over successor carries a hot seat not
         in <R> as it carries every seat it does not replace (AT84
         refuses `--hot-child` there), and a card with no hot seat has
         no clause;
    6. in AT21 (2) only, "`--shapes <file>`";
    7. "…".
  - **What "…" stands for.** Exactly: the tip (`--height H --time T`);
    `--role`, typed as for any `create`; a room successor's template or
    `--shapes` where part 6 did not print one; and, when part 5 printed,
    the hot child's source, which the clause's source line names. Never
    a `--replace`, a replaced seat's `--keys` or `--word1`, a hot flag,
    `--retire-child`, `--room`, `--root`, `--root-first-card` or
    `--seat-map`.
  - **Source lines.** The row's hot line prints its clause's source
    line, which says where the parent seed or the new child comes from;
    "the new child's records" means `--hot-record`, `--hot-key` (its
    records at the four account paths and at the new round's hot-seat
    path <path>) and `--hot-parent-passphrase` (SPEC:17845-17848):
    - H-K: "with seed <P> in `--seeds`, or with the new child's
      records", followed, when <P> fills a seat, by ", and
      `--hot-parent-fp <fp>`, <P>'s master fingerprint";
    - H-S: "with seed <P'> in `--seeds`, or with the new child's
      records and `--hot-parent-fp FP`, FP seed <P'>'s master
      fingerprint"; in the new-root form instead: "seed <P'> is the new
      root's child: `create` derives it; give no seed and no records";
    - H-N: "with seed <P'> in `--seeds`, listed in your creator role, or
      with the new child's records". It never prints `--hot-parent-fp`
      (<P'> fills no seat), and <P'> is never a root's child, in the
      new-root form too (T11m, SPEC:21817-21822: a root makes only
      letters a non-hot seat takes);
    - H-R: AT18's hot line.
  - **Why `--word1` is always printed.** A `--replace` seat whose letter
    nothing names keeps the predecessor's letter, and `create` reads it
    as a privacy replacement (above). Given a new seed's key, AT15
    refuses that on a card with fingerprints; on a card without them,
    this design names no refusal, and the new seed would sit under the
    old letter. `--word1 @<i>=WORD1` names the new letter whatever the
    seed's source. Beside that seat's seed in `--seeds`, a new root's
    child that derives the seat's key, or the same letter in
    `--seat-map`, it agrees and passes (`check_word1`,
    `crates/mr-codec/src/seating.rs:5451-5498`).
```

**§7.2 edits (exact).**

(a) Conventions paragraph: as Opus §1 (a), verbatim, with one word added
to its last clause so it reads "… the user fills each, as KIT_PLATES and
KIT_SEAT_CHECKS."

(b) The "…" sentence: replace with "A row's "…" is what §2.1's "The
successor command" lists under "What "…" stands for", and nothing else:
never a `--replace`, a replaced seat's `--keys` or `--word1`, a hot flag,
`--retire-child`, `--room`, `--root`, `--root-first-card` or
`--seat-map`." (Fable's reference, Opus's exclusion list.)

(c) The fold-J flag list: "`--card` on `decode`, `verify`, `member`,
`address`, `current`, `child --check` and `create`" (Opus "Not raised").

(d) The hot conventions: replace "`<P'>` the letter of the seed that
replaces seat `@<p>` on the successor" with "`<P'>` the letter of the
seed that replaces seat `@<p>` on the successor, or, when the hot parent
fills no seat, of the new parent seed (§2.1 "The successor command",
H-N)". (Opus's (a) carries this sentence already; this is the same fact
in the definition's own place.)

**§4.2 procedure 2 step 4:** Opus's edit, verbatim. **§4.2 procedure 3
step 3:** Fable's edit ("… from the seed that replaces its parent (§2.1
"The successor command", H-S)"), with the clause name in place of "X
table row 2". **§2.1 History bullet:** Fable's edit, reading "as the
H-S and H-N clauses of "The successor command" print (review r4 M-1)".
**§4.5 output order item 7:** Fable's edit.

**Row texts, by source.**

| row | from | change against that draft |
|---|---|---|
| AT47 | **Opus** | Root line condition per the rule's "The root line" input (not "only when `root` is named plain"); its text: "Or, to give seats <list> a new root's children instead of ordinary seeds (one new root plate; see \"The root plate is stolen\" in `mr --help`): make the new root with letters <letters>, and run the same command with `--root - --root-first-card --seat-map <map>` after <chain flags>". Prepend, on a predecessor without the path convention, the lead the rule's "The kind" gives. When the letters step runs short, AT17's text as the rule says. Everything else as Opus §2. |
| AT80 | **Fable's pattern, Opus's forms.** | Parent kept: "`--replace @<h>`: seat @<h> is the hot seat, and the successor takes the next hot child of seed <P>: give " followed by H-K's hot flags (without RETIRE_CHILDREN) and source line (§2.1 "The successor command"). Parent replaced: "`--replace @<h>`: seat @<h> is the hot seat, and its parent <P> (seat @<p>) is replaced on this card by <P'>, so the successor takes a first hot child of <P'>: give " followed by H-S's hot flags and source line. Seatless, `--hot-child` absent or naming <P>: the existing two-branch text, its "give `--hot-child <P>:<len>`, with …" replaced by "give " + H-K's hot flags and source line, and its "give `--hot-child LETTER:<len> --first-hot-child LETTER`, LETTER its letter, with that seed in `--seeds`" replaced by "give " + H-N's hot flags with LETTER in place of <P'>, "LETTER its letter," + H-N's source line; AT16's list form follows as today. Seatless, `--hot-child` naming a fresh letter <P'>: "`--replace @<h>`: seat @<h> is the hot seat, and its parent <P>, which fills no seat of this card, is replaced by <P'>, so the successor takes a first hot child of <P'>: give " + H-N's hot flags and source line (Opus (b)). Last sentence, Opus's: "In every form, <len> is the length the run's `--hot-child` gives, else the predecessor's child length." No RETIRE_CHILDREN in any form (Opus D-4). |
| AT83 | **Fable** | "… Add `--replace @<h>` and " followed by H-S's hot flags and source line (§2.1 "The successor command"). |
| AT81 | **Fable** | Its "give `--hot-child <P>:<len>`, with seed <P> … master fingerprint" when <P> fills a seat of this card)" becomes "give " + H-R's hot flags and source line; the rest stays. |
| AT84 | **Opus** | verbatim. |
| AT18 | **Opus** | verbatim ("a room successor, <R> empty, with H-R exactly when the hot line above printed"). |
| AT21 | **Opus** | "make the new root with letters <letters>, and <L+> for the new person's seat" (<L+> the letter the rule's letters step gives it) in place of "and one more letter that no card of this set names for the new person's seat". |
| AT43 | **new** | Its parenthetical becomes "(<list> includes @<h> when a seat left with no carrier is the hot parent's, or, when the hot parent fills no seat, when every carrier of its seed is named)" (O-1). |
| AT82, AT85, AT86 | unchanged | — |

**Texts that become dead:** Opus §4 items 1-6, plus Fable §5 items 3
(AT83's spelled flags), 6 (AT81's source clause), 8 (procedure 3 step
3's fragment) and 9 (the History bullet's "as AT47, AT80 and AT83
print"). The r6 fix texts I-1 (a), (b) and I-2 are not folded (both
drafts agree).

**Deferred minors absorbed:** Opus's list (r5 M-1, M-5, N-4, N-5; r6
M-3, M-4, N-3), plus r5 I-2's letter collision (structural, Fable §6).
S-2 stays deferred (Opus V8 is right that AT80's list path remains).

## 5. Where I expect Opus to disagree, and why I hold

1. **AT80/AT83/AT81 cite the clause instead of spelling the flags (#8).**
   Opus will say the spelled forms are byte-identical to approved text and
   that a reference costs a re-approval and a lookup for the implementer.
   I hold: the owner's ruling names "the other rows that print … its hot
   flags", and Opus's AT80 (b) is already a third spelling of H-N; the
   next fold that touches a clause will have to find every copy, which is
   r3-r6's history in one sentence. The lookup is one named clause.
2. **`--seat-map <map>` in part 3 (#11).** Opus will say "…" covers it
   through T16's refusal and that OQ3 may remove T16 from successors. I
   hold: `mr` has every letter in hand once it assigns them (Opus's own
   D-2), so printing the map costs one `<x>` and saves a refusal round on
   the one route (a stolen root) where the user is under the most
   pressure; if OQ3 drops T16, one line goes.
3. **The path-convention case decided inside the rule (#14).** Opus may
   call it J3 scope. I hold: the rule's "kind" input is where the
   contradiction with §2.1 line 373 lives, and a rule that composes a
   command the design forbids on a class of predecessors is wrong in the
   UR cell, not merely incomplete.
4. **O-1 answered yes and folded into <R> and AT43.** Opus left it open.
   I hold that the rule should decide it (every edge case decided in the
   document); the owner can overrule in one line, and it is not a
   key-safety change either way.
5. **The root line on `--destroyed root` (#10).** Opus's D-6 prints it
   only for plain `root`. Opus may argue `--destroyed` runs are "act now,
   ordinary seeds". I hold that §3.3 and procedure 5 route (b) allow the
   new root there, and the condition "R holds every seat `--root-letters`
   names" is one test for both.
6. **Skipping A whenever the root line can print, not only in the root
   line's letters.** Opus may prefer to keep A for the ordinary-seed
   route and assign separate letters for the root route. I hold: D-6's
   "the same command" is the better property, and one letter is cheap.
7. **Enumerated "…" (#9).** Opus may say §7.2's definition is enough.
   I hold that "flags the run's own refusals name" is a set an
   implementer has to compute, and r6 I-1's second reading came exactly
   from reading "…" as holding a `--replace`.

Everything else in Opus's draft I take as written.
