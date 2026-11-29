# Fold J, slice J2 spec: author's report

Branch `spec/fold-j2`, base `origin/master` `a93c86aa`. Commits: `ca57cac9`
(spec + TRACE + PROCEDURES line), `ff5ea1de` (FOLLOWUPS), and the commit
that adds this report. Local only; not pushed. No review has been run.

## 1. Scope covered

New spec section **§5e "Changes after the first card"**
(`design/SPEC_refugium_mr1.md` L21702-22330), a status-block entry
"Fold J, slice J2" (L9900), and in-place rewording of the fold I texts
the design note §6 gives to J2. §5d (J1) is not edited. §5e's list
*What J2 changes in §5d* names each J1 sentence that a J2 build follows
§5e for. No wire bit changes.

§5e covers:
- **Roots on a later card.**
  - `--root -` with `--addendum-to` is refused with AT21.
  - `--supersedes --root -` is allowed only when every root-made seat is
    replaced (O22); otherwise AT22. Such a successor is the new root's
    first card, and every fold I root rule applies to it.
- **Root-made seats: `create --root-letters`** (O31; J2-OPEN Q1).
- **`--root-first-card`:** T25 = AT23, its help AT24, printed back as
  AT26.
- **T10** (AT25; J2-OPEN Q6).
- **`--seat-map` on a later card**, with the kept-seat refusal.
- **The successor command's J2 parts:** part 1b (`--root-letters`),
  part 3 (the new-root form), H-S's new-root source line, and part 4a
  (the seats an addendum adds; J2-OPEN Q5).
- **AT21 and AT22** in full.
- **The move check T21:** AT28 (J2-OPEN Q3), AT29 (with `--network`;
  J2-OPEN Q9), and the successor's root rehearsal line.
- **`mr child`:** AT27 on a successor, and AT20.
- **AT31**, after the reworded later-card kit line.
- **No room:** AT18 in full, in the slots form and the 8-shapes form.
- **Letters run out:** AT17 in full (O28 = B).
- **The heir plate check on a later card**, and AT32.
- **`mr procedure` pages:** "Adding a person (addendum)", "Replacing a
  seat" and "A new set when letters run out".
- The order of the J2 `create` checks, the retired texts, and the
  grind-tag note.

**TRACE:** a new section "Fold J, slice J2" with **48 `fj2_` rows**, all
phase FJ2. It has fixtures RN, RA, RS, RRm, RB, RBA, RBR, N0, HN0, N8 and
LX, and the list *Rows J2 changes*. Two fold I rows' quotes are
rewritten: `fi_kits_later_card_line` and `fi_create_root_order_of_the_run`.

**PROCEDURES:** `design/PROCEDURES_refugium_root_mode.md` gains a dated
"superseded by fold J J2" line (design note §6), and its body is left
unedited.

## 2. Disposition table (J2-owned FOLLOWUPS items)

| item (FU entry) | disposition | where |
|---|---|---|
| r1 M2, AT59's no-`mr` branch (`mr-fold-j2-spec-carried`) | J2-OPEN Q2 (rec. A: drop it) | §5e page "Adding a person (addendum)", 3rd paragraph |
| r1 N5, T21 on an addendum | J2-OPEN Q3 (rec. A: keep, as O24 rules) | §5e *The move check T21 on a later card* |
| r2 M-H, AT78 "with everything else the command takes" | decided in spec | §5e page "Replacing a seat", 1st paragraph |
| r8 I-2 part (3), AT18's <file> sentence | decided in spec (the r8 text) | §5e *No room*, line 4 |
| r8 I-5, AT21's <seats> and <letters> (with O31) | J2-OPEN Q1, written as `--root-letters` | §5e *Root-made seats*, *AT21* |
| r8 I-6, `mr child --network <net> --letters <L>` | decided in spec | §5e *AT29* |
| r8 M-1, the O28 = B sentence | decided in spec | §5e *Letters run out* |
| J1 Q1 refusals J2 completes: AT17's way out and page | decided in spec | §5e *Letters run out*, page "A new set when letters run out" |
| … AT18's rest | decided in spec | §5e *No room* |
| … AT21 | decided in spec (its input is Q1; its added seats are Q5) | §5e *AT21* |
| … AT22 | decided in spec (its input is Q1) | §5e *AT22* |
| … AT23 | decided in spec (T25) | §5e *`--root-first-card`* |
| … the `--supersedes --root - --seat-map` form | decided in spec | §5e *The new-root form* (part 3) |
| J1 Q1 carried: AT18's 8-shapes form remedy | decided in spec ("<file> holding at most 8 shapes, …") | §5e *No room*, line 4 |
| J1 Q8's optional AT74 ending | J2-OPEN Q4 (rec. A: not folded; it would change J1 text) | §5e *What J2 changes in §5d*, item 7 |
| `mr-fold-j-successor-root-seat-map`: the kept-seat `--seat-map` refusal | decided in spec, for every later card | §5e *`--seat-map` on a later card* |
| … and O31 beside it | J2-OPEN Q1 | §5e *Root-made seats* |
| design note §7.3 O31 | J2-OPEN Q1 | as above |
| design note §6, J2 rows | done in place | see §5e *Texts J2 retires*: §5c scope sentence, residual-risk parenthesis, T-numbers sentence, the procedures' root plate and "Later cards" paragraphs, the later-card kit line, PROC's superseded line |
| design note §3.1: new heir's heir-plate check; the new plate in the journal | decided in spec (heir check); the journal is J2-OPEN Q8 | §5e *New seats and replaced seats* |
| design note §3.2: replaced heir's heir-plate check; grind tags | decided in spec | §5e; §9 Q30 |
| design note §3.3: T21 root clauses (root plate kept over the chain; later-card line) | decided in spec | §5e *Roots on a later card*, last bullet; §7 `create` later-card line |
| design note §3.3: "residual risk" parenthesis becomes a pointer | done | §5c label paragraph |
| moved to J3 | the "Replacing a seat" page's `mr lost-or-stolen` clause (Q7), and AT47's part 1b | `mr-fold-j3-spec-carried` |

No other FOLLOWUPS entry names J2 as its owning phase. I checked by
grepping for "J2 spec", "fold J J2" and "to J2".

## 3. J2-OPEN questions

Each spot is marked `<!-- J2-OPEN: Qn -->` in the spec. The text there
is written as the recommended option. In TRACE, the rows at these spots
carry "J2-OPEN Qn" in their Gate column.

**Q1. The input that names root-made seats on a later card** (design
note O31; r8 I-5).

No card records which letters a root made, and the old root is never
given again. Yet O22 (AT22), AT21 (2)'s <seats> and <letters>, AT28,
AT29 and the successor's rehearsal line all need to know which seats
are root-made.
- **A (recommended, written):** `create --root-letters <L>,<L>…` (B … P).
  - It is taken only with `--addendum-to` or `--supersedes`.
  - It is required with `--supersedes --root -`; without it, a usage
    refusal.
  - When it is absent, AT21 (2) asks for it, and AT28, AT29 and the
    rehearsal line do not print.
  - The first card's later-card kit line names it, filled.
- **B:** no flag.
  - AT28 prints on every later card, in a conditional form ("if a root
    made any seed of this set …").
  - AT21 (2) prints prose only, without a command.
  - `--supersedes --root -` rests on the attestation alone, and AT22 is
    never printed.
- **C:** `--root-letters` only with `--supersedes --root -` (for O22 and
  AT22). AT28 is conditional as in B.

Note: it is a new `create` flag, not a wire bit. The design note names
`--root-letters` as O31's candidate. R-Q1's binding rule speaks of "a
bit, a field or a flag meaning that J1 did not define". I read that as
card flags. An architect should confirm this reading.

**Q2. AT59's no-`mr` branch** (r1 M2).

The branch compares "the set id on the card's face", which no rule
engraves on the card.
- **A (recommended, written):** drop the branch. The page compares the
  first 8 characters of the first "card digest: " line (r1 M2's second
  half).
- **B:** make AT69's journal entry record what a holder can read. This
  changes J1's page *The journal*, which is J1 text, so it needs the
  owner's go.
- **C:** keep the branch as written. It cannot pass.

**Q3. T21 on an addendum** (r1 N5).
- **A (recommended, written):** keep it, as O24 rules: every later card
  of a root chain gets AT28.
- **B:** narrow T21 to successors.
  - Chain check 6 already holds an addendum's parent seats to the
    parent's Fingerprints entries, and root chains always carry them
    (T2, AT30).
  - So an addendum cannot carry a root-made seat's key exported with a
    passphrase.
  - T21 there costs one root-plate-out and checks nothing new.

A is recommended only because O24 is a ruling. B is sound if the owner
wants it.

**Q4. J1 Q8's optional AT74 ending** (x < y, both overlapping addenda
add a seat).
- **A (recommended, written):** do not fold it. J1's text stays; the
  room successor that a user tries refuses with Q8's own text (it fails
  closed).
- **B:** fold the ending into AT74. This is a J1 text change and needs
  the owner's go.

**Q5. The seats an addendum adds, in AT18's and AT21 (2)'s command.**

The design note's commands do not say how an added seat's key and
letter enter the command. AT21 (2) also assumes exactly one added seat,
filled by the new root, but a root makes no co-signer's seed (T6), so
AT21 (2) for a new co-signer would be unrunnable.
- **A (recommended, written):** a J2 part 4a prints `--keys @<s>=KEY
  --word1 @<s>=WORD1` for each added seat, ascending, in both rows.
  - In AT21 (2), an added seat whose letter a `creator` or `heir` role
    lists is the new root's child.
  - Any other added seat gets an ordinary seed, outside the new root's
    letters. The <file> clause then reads "filled by an ordinary seed at
    <L+>".
  - With several added seats, "the new people's seats added as seats
    <list>, each filled as part 4a gives it"; with none, the clause is
    left out.
  - AT18's AT76 lines cover the added seats at round 0.
- **B:** leave the added seats in "…" (the design's AT21 (2) placement),
  with one sentence telling the user to give them as in the addendum
  run.
- **C:** AT18's <file> holds only the chain's shapes, and the addendum
  is made afterwards on the room successor. This contradicts r8 I-2
  (3)'s text.

**Q6. T10's reach.**

Read literally, "a seat's on any card, md1, key or seed given to the
run" refuses every first card, because a root run's own `--keys` are
its children.
- **B (recommended, written):** T10 compares against:
  - every card and md1 given;
  - every `--sibling-keys` value;
  - each `--keys` value and `--seeds` seed that fills a seat of the new
    card that this root does not make.

  This adds the run's own inputs beyond cards. Row
  `fj2_t10_key_at_another_roots_seat` shows a case B catches and C
  does not.
- **C:** cards and md1s only.
- **A:** the literal reading. It is not workable.

**Q7. AT78's "`mr lost-or-stolen` prints them" before J3.**

The verb is J3's, so in a J2 build the clause points at a command that
does not exist.
- **A (recommended, written):** J2's page says "`mr create` lists them
  when it refuses a used one", and J3 restores the clause (filed in
  `mr-fold-j3-spec-carried`).
- **B:** keep the clause. It is unrunnable until J3.
- **C:** drop the clause with no replacement.

**Q8. The journal's J2 events** ("a new seed or plate made").

J1's page *The journal* does not list them.
- **A (recommended, written):** J2's pages each end with their own
  journal paragraph, and J1's page is unchanged.
- **B:** add the event to J1's page. This is a J1 text change and needs
  the owner's go.

**Q9. Where AT29 prints.**

The design note says "with the move order". But a room successor run
succeeds only after the keys AT29 explains are given, so AT29 printed
with the order is too late to help.
- **A (recommended, written):** print AT29 right after the AT76 line for
  that seat, both in `create --supersedes`'s missing-key output and in
  AT18.
- **B:** print it with the move order, as the note says.
- **C:** print it in both places.

## 4. New user-facing wordings for the owner's approval

The spec holds the exact text of each.
1. **AT17's way out:** " The way out is a new seed set: see `mr
   procedure a-new-set-when-letters-run-out`. Never make it at round 0
   from these seeds: that repeats this set's keys".
2. **AT18 line 1, after the first sentence:** "Room is the spare slots
   kept at the first card so that a later shape's addresses never
   collide with an earlier one's. You do not need a new wallet: … First
   each holder exports their seat's key at its new path:".
3. **AT18 line 3, the hot line:** "seat @<h> is the hot seat: the
   successor derives its key at the new round from the same child,
   <P>/<len>/<j>: give `--hot-child <P>:<len>`, " followed by H-R's
   source line.
4. **AT18 line 4, slots form:** "Then run … , <file> holding every shape
   of this set's chain (…) and the shapes this addendum was to add; a
   room successor takes every shape from <file>, and one left out is
   dropped." (r8 I-2 (3)).
5. **AT18 line 4, 8-shapes form (new):** ", <file> holding at most 8
   shapes, in card seats: the shapes of this set's chain you keep (the
   predecessor's and each addendum's) and the shapes this addendum was
   to add; …".
6. **AT18 line 5:** "Or start a new seed set with new seeds, giving every
   card of this set as `--sibling`. Never make a new first card from
   these seeds at round 0: it repeats this set's keys".
7. **AT20's way out:** "this root's mask does not list <L>: this root
   makes only letters <list>, fixed in its words. For a new person, …
   and add it with `mr create --addendum-to`".
8. **AT21 in full**, as the design note writes it, with these J2
   additions:
   - option (1)'s command gains `--network` and `--root-letters` parts;
   - the hot clause prints only on a card with a hot seat;
   - "with letters <letters> and <L+>" prints as one list;
   - "filled by an ordinary seed at <L+>" (Q5);
   - "the new people's seats added as seats <list>, each filled as part
     4a gives it" (Q5).
9. **AT21 (2) without `--root-letters` (new, Q1):** "(2) a new root for
   the whole set: … run this command again with `--root-letters
   <L>,<L>…`, the letters from the line \"root … made letters …\" in
   your first card's kit notes, and it prints that successor's command".
10. **AT22**, as the design note writes it. Its hot clause prints only
    on a card with a hot seat.
11. **AT23 (T25)**, as the design note writes it, with the
    several-roots form "roots 1 and 2" in both places.
12. **AT24**, the `--root-first-card` help. The design note offers F3's
    alternative (F3:384-394, "I attest that no card made with this root
    on this network has ever held funds or been handed to anyone …").
    **The owner picks one.**
13. **AT25 (T10)**, as the design note writes it, plus the "seed <m>"
    filling for a `--seeds` seed (new).
14. **AT26:** "root <n>: you attested this is its first card on
    <network>".
15. **AT27:** "letter <L>: replaced on this card".
16. **AT28**, as the design note writes it, with "--card <each card of
    the chain>" printed as AT4's <chain cards>.
17. **AT29**, with `mr child --network <net> --letters <L>` (r8 I-6).
18. **AT31:** "later cards of this set keep fingerprints: `mr child`
    checks nothing without them, and the move check (T21) cannot pass".
19. **AT32:** "next: put this card in every kit; see `mr procedure
    adding-a-person-addendum`" (O30 = B form).
20. **The later-card kit line, reworded:** "later cards are addenda or
    successors, with ordinary seeds; root-made seeds stay ordinary seeds
    given by their words (…) or their keys; give `create`
    `--root-letters <list>` on every later card of this set" (the last
    clause is Q1).
21. **The successor's root rehearsal line (new, Q1):** "rehearse yearly,
    on the offline computer: `mr child --check --network <net>
    MR1_CARD`, typing the plate of the root that made letters <letters>
    (its ms1 string) at its prompt … a letter this card replaced prints
    \"letter <L>: replaced on this card\". …".
22. **`--root-letters` help (new, Q1):** "The letters your set's roots
    made, as the line \"root … made letters …\" in your first card's
    kit notes gives them, on a later card of a set made with `--root`:
    `create` then prints the root's move check (T21), and a new root
    (`--root -`) must replace every seat they fill".
23. **`--root-letters` usage refusal (new, Q1):** "`--root` on
    `--supersedes` needs `--root-letters`, the letters your old roots
    made (the line \"root … made letters …\" in your first card's kit
    notes): a new root must replace every seat they fill".
24. **The kept-seat `--seat-map` refusal (new):** "`--seat-map`: item
    <k> gives seat @<i> letter <M>, but this set's cards give it <L> and
    this run does not replace it: give <L> there (only a `--replace`
    seat takes a new letter)".
25. **The heir plate check on a later card:** today's text with <chain
    cards> added.
26. **H-S's new-root source line**, as the design note writes it: "seed
    <P'> is the new root's child: `create` derives it; give no seed and
    no records for it".
27. **Page "Adding a person (addendum)"**, four paragraphs:
    - AT58, with `mr verify MR1_CARD --network NET --digest DIGEST` in
      place of the design's `mr verify --digest DIGEST`. Without the
      card the command cannot run.
    - The steps (new).
    - AT59 without its no-`mr` branch (Q2), naming the first "card
      digest: " line.
    - The journal paragraph (Q8; it uses AT69's forms).
28. **Page "Replacing a seat"**, four paragraphs:
    - AT78, with Q7's change and r2 M-H's insertion.
    - AT62, with "the free letters `create` lists" in place of "the free
      letters above", and U in place of <u>: a static page cannot fill
      <u>.
    - A paragraph on `--replace`, `--root-letters`, the order and the
      heir check (new).
    - The journal paragraph (Q8).
29. **Page "A new set when letters run out"**, four paragraphs (new,
    from O28 = B), including the runnable command `mr create --network
    NET --shapes FILE --seat-map MAP --round @<j>=R --keys @<j>=KEY
    --role NAME=ROLE:LETTERS --sibling OLD_CARD --height H --time T`.
30. **§5c procedures, the root plate parenthesis:** "(a re-run at that
    sitting is the same first card, which `create` asks you to confirm
    with `--root-first-card`; a later card takes no root but a new one,
    on a successor that replaces every seat the old root made)".
31. **§5c procedures, "Later cards":** "**Later cards** are addenda or
    successors, with ordinary seeds (`mr procedure
    adding-a-person-addendum`, `mr procedure replacing-a-seat`); give
    `create` `--root-letters` with your root letters on each. … Loss and
    theft are a later version of `mr`'s."

## 5. Build impact (status entry "Fold J, slice J2"; FOLLOWUPS `mr-fold-j2-build`, each `owed-to-build`)

1. `create` flags: `--root` and `--seat-map` with a later card;
   `--root-first-card` (T25, AT24); `--root-letters`.
2. AT21 in all its forms.
3. The new-root successor, root-made seats, and AT22.
4. `chain::` parts 1b, 3 and 4a, and H-S's new-root source line.
5. T10 (AT25).
6. AT26.
7. `--seat-map` on a later card, and the kept-seat refusal.
8. AT18 in full.
9. AT17's way out.
10. AT28, AT29, and the successor's rehearsal line.
11. `mr child`: AT27 and AT20.
12. `kits.rs`: the later-card line and AT31.
13. The heir plate check on a later card.
14. AT32.
15. The three `mr procedure` pages and `mr --help`.
16. RPI regenerated from §5c's reworded paragraphs.
17. Every existing `--root` test gains `--root-first-card`; `--root`
    golden outputs are re-pinned; guard row
    `fj2_root_outputs_gain_only_j2_lines`.
18. The toolkit manual's `mr` chapter, in lockstep.
19. The J1 rows J2 changes.

## 6. Gate output

```
$ python3 scripts/trace-quote-check.py
3911 rows with a Quote column: 3290 quote spec text, 621 cite none; 192 rows with a quote the spec does not hold (194 pieces: 0 new, 194 allowlisted); 0 stale allowlist entries; 0 unparsed
exit=0
$ git diff --stat origin/master -- scripts/trace-quote-allowlist.txt | wc -l
0
$ grep -c 'J2-OPEN' design/SPEC_refugium_mr1.md design/TRACE_mr_v0_1.md
design/TRACE_mr_v0_1.md:24
design/SPEC_refugium_mr1.md:17
$ grep -c '| FJ2 | fj2_' design/TRACE_mr_v0_1.md
48
$ grep -o '| FJ2 | fj2_[a-z0-9]*' design/TRACE_mr_v0_1.md | sed 's/.*fj2_//' | sort | uniq -c
  1 at17   4 at18   7 at21   1 at22   1 at24   1 at26   1 at32
  2 child  5 flag   2 heir   1 kit    1 newroot  7 proc  1 root
  3 seat   2 t10    6 t21    2 t25
```

No duplicate row names. `cargo build --locked` passes. A grep of the
diff found no model id, no email address and no secret in any repo file.

## 7. Commits

- `ca57cac9`: spec, TRACE, and the PROCEDURES line.
- `ff5ea1de`: FOLLOWUPS.
- The next commit: this report.

## 8. Not done, and observations

- **No review has run.** The J1 flags (`--addendum-to`, `--supersedes`,
  `--card`, `--replace`, `--kits-updated`, `mr procedure`) are not built
  yet. So the printed commands that use them were checked against J1's
  spec text, not the binary. Pre-J1 flags (`--round`, `--seat-map`,
  `--sibling`, `--word1`, `--role`, `--shapes`, `verify --digest`, and
  `child --letters`/`--check`/`--network`) were checked against
  `mr --help` on this branch's build.
- **J1's composed command prints each part in its own backticks.** As a
  result, a pasted AT18 or AT21 command does not run in a shell: each
  backtick pair is a command substitution. Filed as FOLLOWUPS
  `mr-fold-j-composed-command-backticks` (J1 text; the owner decides).
  J2's rows run these commands with the backticks removed.
- **Fixture assumptions a build must confirm, and stop and ask if
  wrong:**
  - RN (a positional template with `--preset none`) gets room 16.
  - N8's eight shapes pass the guardrails.
  - `mr child --check` on an addendum applies J1's "unused parent seat
    takes the parent's fingerprint" rule ("in every verb", §5d).
- **Decisions made as consequences, not as J2-OPEN:**
  - AT21 fires before any prompt; with `--addendum-to`, AT21 replaces
    T25.
  - On a successor where every mask letter was replaced, `mr child
    --check` exits 1 with no new text.
  - AT28 prints once even with several old roots.
  - AT29's "on no signer of yours" rule keys on an `heir:` role or on
    `@<p>`.
  - A `--root-letters` letter that names no seat is not refused.

  Each is written in §5e for review.
