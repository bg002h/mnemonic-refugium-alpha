# Fold J2 spec, r1 STOPs: architect answer (Opus)

Architect: Opus, high effort, independent of the Fable architect. Worktree
`/scratch/code/shibboleth/mr-fold-j2`, branch `spec/fold-j2`, head
`aabe8648`. Read-only apart from this file. SPEC = `design/SPEC_refugium_mr1.md`,
TRACE = `design/TRACE_mr_v0_1.md`, line numbers at `aabe8648`.

## Summary

| Question | Pick | Author's pick | Delta from author |
| --- | --- | --- | --- |
| Q1, AT22's <replaced seats> and its empty case | **A** | A | The empty form names both flags: "Leave out `--root -` and `--root-first-card`". `--root-first-card` without `--root -` is a clap conflict (SPEC:21914-21915), so the author's "Leave out `--root -`", followed literally, exits 2. |
| Q1 sibling, AT28's trigger skips privacy-replaced root seats | **Fix (Important)** | flagged, unfolded | The trigger counts kept seats the way AT22 counts them. It also excludes `@<h>`, because a card whose only kept root-made seat is `@<h>` would print a check that exits 1. |
| Q2, a root plate none of whose letters the card keeps | **A** | A | AT28 and the rehearsal line print the kept letters themselves (`<which>`). `create` cannot say which plate made which letter (O29: `--root-letters` is one flat list), so it names letters and points to the kit lines. |

Machine-settled:
- **Built exit rule.** `child.rs:203-259` is today's T17: a mask letter on no seat sets `failed`, and the exit is 1 unless a letter was checked and matched. `cargo nextest run --locked -p mr-cli -E 'test(/fi_mr_child_t17_letter_on_no_seat$/)'` gives 1 passed (exit 1, "letter C is on no seat of this card").
- **AT27 is not built.** "replaced on this card" appears nowhere in `crates/mr-cli/src`. So its exit rule ("nothing checked → 1") is spec only (SPEC:22234-22245), and it is the rule Q2 builds on.
- **The J2 flags are not built.** `--root-letters` and `--root-first-card` do not appear in `crates/mr-cli/src`.

Everything else below comes from spec text and is cited by line.

---

## Q1. AT22's <replaced seats> after C1

### The moments

**Moment 1 (r1 C1's row).** Alice holds RB. FX5 {B} made seat @0, and @1 and @2 are co-signers C and D. She wants a privacy change of @0 and believes that needs a new root, so she runs:
`mr create --network testnet --supersedes RB --no-other-addenda --root - --root-first-card --root-letters B --seat-map B,C,D --replace @0 --word1 @0=FX5.B1 --keys @0=FX5.B0r1 @1=C1r0 @2=D2r0 …`
@0 is a privacy replacement (same letter; SPEC:20452-20455), so it is kept (C1, SPEC:22127-22129). AT22 fires in step 8 before any prompt (SPEC:22489-22492).

**Moment 2 (r1 C1's J-F4 situation).** On RN, FX1 made @0 B and Bob's heir seat @1 D. Bob wants no new plate, so Alice runs `--root - … --replace @0 --word1 @0=FX4.E1 --replace @1 --word1 @1=FX1.D1`. That is a seed replacement of @0 into the new root and a privacy replacement of @1.

**Moment 3.** On RB, Alice seed-replaces co-signer Carol's seat @1 at E, with `--role carol=cosigner:E` and `--root -`. A root never makes a co-signer's seed (T6, SPEC:14821-14830), so E is an ordinary seed.

What AT22 prints under each option:

| Option | Moment 1 | Moment 2 | Moment 3 |
| --- | --- | --- | --- |
| C (r1's text) | "cannot back seats @0 … Giving @0 a new root would leave you two root plates … Give @0 an ordinary seed …". @0 is in both lists, which contradicts itself. "Give @0 an ordinary seed", followed, turns a privacy change into a new seed and plate. | "cannot back seats @1 … Giving @0 and @1 a new root …". This is false for @1. | "Giving @1 a new root". This is false, because T6 forbids it. |
| B ("none") | "Giving none a new root would leave you two root plates … Give none an ordinary seed …, or replace every seat your old root made (@0) …". She believes she did replace @0, so she loops. | as A | "Giving none …" |
| A (as picked) | the empty form, below | "cannot back seats @1 … Giving @0 a new root … (@0 and @1) …" | the empty form |

The list is empty when no seat is replaced: every `--replace` seat is a privacy replacement, or is seed-replaced at a letter that no creator or heir role lists, and the run adds no creator or heir seat. Under C the list holds a privacy replacement, so C's empty case is narrower but still reachable: a carry-over successor given `--root -` and no `--replace`. In that case C's text prints "Giving  a new root", which is undecided.

### Grades (likelihood test, RULES.md)

- **C: Important.** The empty case is undecided text, so Sonnet must invent it. This is the same grade r1 gave I13 (b). A privacy-replaced seat is also listed as both kept and replaced.
- **B: Minor.** It fails closed and prints no command. It needs two unusual conditions: `--root -` on a successor, and every root seat in `--replace` only as a privacy replacement or a co-signer seed. Its text is still false ("would leave you two root plates"), and its advice loops the user.
- **A as the author wrote it ("Leave out `--root -`" alone): Minor.** Followed literally, it leaves `--root-first-card` in the command, which is a clap conflict, exit 2 (SPEC:21914-21915). It fails closed, but it is advice that does not run as given. The picked text names both flags.
- **A as picked: no defect found.** The "Leave out" advice was walked as a run: the `fj2_at22_privacy_replacement_runs` row below exits 0 and prints AT28. Moment 3 without `--root -` is an ordinary seed replacement.

Decisions within A:
- **Privacy-replaced seats are never in <replaced seats>.** They are kept (C1).
- **A seed replacement or added seat whose letter only a `cosigner` role, or no role, lists is never in it.** It is an ordinary seed: T6, and its no-role form.
- **`@<h>` is never in it.** "A seat is a root child iff it is not the hot seat" (SPEC:14819-14820).
- **Residual approximation.** AT22 runs before the root is read (step 8 against step 10). A creator or heir seat whose letter the new root's mask turns out not to list is still named as "given a new root". This is r1 I13 (b)'s accepted approximation: it fails closed, and its "ordinary seed" advice is correct for that seat.
- **The non-empty form is unchanged.** It could also say "with a new letter" (in Moment 2 the user may believe @1 is already replaced). By the likelihood test that is Minor: it fails closed, prints no command, and needs `--root -` on a successor plus a mixed privacy and seed replacement. So, under the minors rule, it is filed rather than fixed. Suggested FOLLOWUPS line, status `deferred-minor`: "AT22 non-empty form: append ' with a new letter' after the <all root seats> parenthesis, as the empty form has it (architect Opus, J2-OPEN-R1 Q1)".

### Exact spec text (Q1)

**1.** In AT22's fills (SPEC:22129-22131), replace:

> <replaced
> seats> the seats this run gives the new root's children (its
> `--replace` seats and the seats it adds whose letter is in a creator's
> or heir's role), ascending; each joined as a list.

with:

> <replaced seats> the seats this run gives the new root's children:
> each `--replace` seat but `@<h>` that is a seed replacement (its
> letter on this card is not its old one), and each seat the run adds,
> whose letter on this card a `creator` or `heir` role of the run lists,
> ascending (a privacy replacement, `@<h>`, and a seat whose letter only
> a `cosigner` role or no role lists are never in it); each joined as a
> list.

**2.** Leave the sentence after it unchanged (", the hot seat included when your old root made its parent" prints only on a card with a hot seat). Append this new paragraph right after it:

> When <replaced seats> is empty (the run gives the new root no seat),
> AT22 reads instead: "A new root cannot back seats <kept seats>: they
> come from your old root's words. Leave out `--root -` and
> `--root-first-card`, or replace every seat your old root made (<all
> root seats>, the hot seat included when your old root made its parent)
> with a new letter to have one new root back them all", its fills and
> its hot clause as above.

**3.** Delete the marker `<!-- J2-OPEN-R1: Q1 -->` and the whole **J2-OPEN-R1 Q1** paragraph (SPEC:22135-22155).

### TRACE (Q1)

All runs pass the tip and `--no-other-cards-on-these-paths`, as the fixtures say (TRACE:6412-6416). The notations are TRACE's own: `FXn.L<i>r<r>`, `FXn.L1`, and fj1's `L<i>r<r>` and `L1` for ordinary seeds.

- **`fj2_at22_privacy_replacement` (TRACE:6569), amended.**
  - Keep the quote.
  - Producing line: §5e *AT22*'s empty form, and *A new root at a successor*.
  - Command: unchanged.
  - Expected: exit 1. stderr is exactly "mr: A new root cannot back seats @0: they come from your old root's words. Leave out `--root -` and `--root-first-card`, or replace every seat your old root made (@0) with a new letter to have one new root back them all" (no hot clause: RB has no hot seat). Nothing is read from stdin, and no card is made.
  - Gate column: empty.
- **`fj2_at22_privacy_replacement_runs` (new; run what you print).**
  - Quote: "Leave out `--root -` and `--root-first-card`, or replace every seat your old root made".
  - Command: `fj2_at22_privacy_replacement`'s command with `--root -` and `--root-first-card` removed, and empty stdin.
  - Expected: exit 0. stdout holds "seat @0: letter B kept, round 1: a new key from the same seed (privacy replacement)" (AT77), and AT28 in the form of `fj2_t21_at28_addendum` below, with "letter B" in place of "one of letters B and D", and `<this card's strings> --card <RB's strings>`.
- **`fj2_at22_privacy_beside_seed` (new; r1 C1's moment).**
  - Quote: "each `--replace` seat but `@<h>` that is a seed replacement".
  - Command: `mr create --network testnet --supersedes RN --no-other-addenda --root - --root-first-card --root-letters B,D --seat-map E,D --replace @0 --replace @1 --word1 @0=FX4.E1 --word1 @1=FX1.D1 --keys @0=FX4.E0r1 @1=FX1.D1r1 --role alice=creator:E,D --role bob=heir:D --no-other-cards-on-these-paths`, the tip, stdin FX4.
  - Expected: exit 1. stderr is exactly "mr: A new root cannot back seats @1: they come from your old root's words. Giving @0 a new root would leave you two root plates to guard, each backing part of the set. Give @0 an ordinary seed with its own plate, or replace every seat your old root made (@0 and @1) to have one new root back them all". Nothing is read from stdin, and no card is made.
- **`fj2_at22_cosigner_seed_replacement` (new).**
  - Quote: "a seat whose letter only a `cosigner` role or no role lists are never in it".
  - Command: `mr create --network testnet --supersedes RB --no-other-addenda --root - --root-first-card --root-letters B --seat-map B,E,D --replace @1 --word1 @1=E1 --keys @0=FX5.B0r0 @1=E1r1 @2=D2r0 --role alice=creator:B --role carol=cosigner:E --role dan=cosigner:D --no-other-cards-on-these-paths`, the tip, stdin `root_with_letters("F")`.
  - Expected: exit 1. stderr is exactly the empty form of `fj2_at22_privacy_replacement` (seats @0, list "(@0)"). Nothing is read from stdin.
- **`fj2_at22_new_root_added_seats_only` (TRACE:6570).**
  - Its quote changes to "and each seat the run adds, whose letter on this card a `creator` or `heir` role of the run lists".
  - Expected text: unchanged.
- **`fj2_at22_kept_root_seat` (TRACE:6568).** Unchanged.

---

## Q1 sibling: AT28's trigger skips privacy-replaced root seats

**Moment.** Alice privacy-replaces both of RN's root seats (fixture RSP below) because a co-signer's laptop saw her xpubs. The run's trigger is "the new card keeps a root-made seat (one not in `--replace`)" (SPEC:22160). Both seats are in `--replace`, so AT28 does not print, and neither does the rehearsal line. Their round-1 keys were freshly exported and are never move-checked.

The design note's O24 says T21 "applies to every successor and every addendum on a chain where any live seat is root-made" (DESIGN_fold_J.md:1148-1150). A key exported with a passphrase then goes onto the card silently, which is exactly the failure T21 exists to catch.

**Grade: Important.** It is an unmet guarantee (O24), it gives no refusal, and the reader may get a wrong key, so the likelihood test cannot lower it.

**`@<h>` alone.** A room successor may drop seats above every kept seat (AT89, SPEC:20399-20409). If `@<h>` lies below its root-made `@<p>`, a successor can keep `@<h>` (a new child of `<P>`) while dropping `@<p>`. Every root letter is then off the card. AT28's command would print only "replaced on this card" lines and exit 1 (AT27): a printed command that fails. So the trigger excludes `@<h>`.

No TRACE fixture reaches this case, and none can be built until the build shows whether `create` accepts a hot seat numbered below its parent's. If the build finds that it does, it adds a row (no AT28 and no rehearsal line) and stops to ask for the fixture.

The exact text is folded into Q2's AT28 and rehearsal paragraphs below, as "a root-made seat other than `@<h>` …".

TRACE: new fixture and row.
- **RSP** (fixtures list, after RS2A). This is a carry-over successor of RN, privacy-replacing both root-made seats: `mr create --network testnet --supersedes RN --no-other-addenda --replace @0 --replace @1 --word1 @0=FX1.B1 --word1 @1=FX1.D1 --keys @0=FX1.B0r1 @1=FX1.D1r1 --role alice=creator:B,D --role bob=heir:D --root-letters B,D --no-other-cards-on-these-paths`.
- **`fj2_t21_at28_privacy_only` (new).**
  - Quote: "the new card keeps a root-made seat other than `@<h>`".
  - Expected from RSP: exit 0. stdout holds AT77's two privacy lines and, before "1. Engrave this successor …", AT28 exactly as `fj2_t21_at28_addendum`'s, with `<RSP's strings> --card <RN's strings>`. Alice's kit (creator:B,D) ends with the rehearsal line holding "typing in turn each root plate of this set that made one of letters B and D (". Bob's kit (heir:D) has no such line.
  - Run what you print: AT28's command with stdin FX1 gives exit 0, "letter B: matched" and "letter D: matched".
- **`fj2_t21_at28_successor_runs` (TRACE:6580).**
  - Its quote "the new card keeps a root-made seat (one not in `--replace`)" becomes "or in `--replace` as a privacy replacement), it prints on stdout".
  - In its expected text, RS's AT28 reads "letter B" in place of "one of letters B and D". Everything else is unchanged.

---

## Q2. A root plate none of whose letters the card keeps

### The moment

The set is J3b's (RJ): root 1 = FX3 {B, C, D, G, H} and root 2 = FX4 {E, F}. FX4's plate is stolen. R-Q12 tells Alice to replace every seat that root made, so she makes RJS2 (below), giving E's seat @2 and F's seat @4 the ordinary seeds K and M. This is the designed response to a stolen root, not a rare path.

Under r1's text, AT28 says "with each root plate of this set out in turn … once per root plate … each run must pass". She cannot take out FX4: the thief has it. If FX4 is merely in her safe, its run prints "letter E: replaced on this card" and "letter F: replaced on this card", then exits 1 (AT27, SPEC:22234-22245: nothing checked). "If a run fails, a key was exported with a passphrase … export it again" then sends her to re-export keys that were right. That loops, because the same create prints the same AT28. Every year after, the rehearsal line's "each run must exit 0", followed by "If a run fails … deposit nothing more to this card's shapes", freezes deposits.

| Option | What `mr` prints or does on RJS2 | Grade |
| --- | --- | --- |
| r1's text | AT28 names every root plate. The FX4 run exits 1. | **Important.** A printed command fails as printed (the plate run exits 1, or the plate is gone), and the yearly line blocks deposits. |
| A | AT28: "with each root plate of this set that made one of letters B, C, D, G and H out in turn (the lines … say which root made which)". She runs FX3: exit 0. FX4 is not named. | **No defect.** The only residue is running an unnamed plate against the printed letters: one condition, failing closed (exit 1), no card change, so Minor at most. |
| B | AT27 changes: an all-"replaced" run exits 0 with "root <n> made no seat of this card". | **Important.** It is a gate that cannot fail. Any plate whose mask letters are on no seat passes, including another set's root or a retired root after a new-root successor. A user who takes such a plate for root 1 reads "passed" while the real root, or its passphrase, goes unrehearsed. |
| C | It keeps "each root plate of this set" and adds "a run that prints only \"replaced on this card\" lines is a root this card no longer uses: put that plate back". | **Important.** It still instructs a run with a plate the stolen-root case does not have. It also teaches the user to read a stranger's plate's all-"replaced" exit 1 as fine, which is B's false pass moved into prose. |

**Why A must print the letters.** `create` cannot name plates. No card records which root made which letter (O29, SPEC:21836-21838), and `--root-letters` is one flat list (SPEC:21839-21845). The only per-root record is each kit's "root <n> made letters …" line: TRACE:6554 pins RNR's "root 1 made letters E (".

So AT28 prints the letters the card keeps, and points to the kit lines for the plate that made each. Every plate so named made at least one letter that sits on a card seat. Its run therefore checks that letter: it matches or fails, and never ends in AT27's nothing-checked exit 1. AT27's exit rule and O13 ("passes when every root letter still on the card matches") are unchanged.

### Exact spec text (Q2)

**1.** Replace the whole **The move check T21 on a later card** paragraph (SPEC:22157-22176, from "**The move check T21 on a later card**" through "The kit notes keep \"export each root child's key with no passphrase\" (§7 `create`).") with:

> **The move check T21 on a later card** (owner 2026-10-12, O24;
> F3:475-508; design note §3.3). When a `create
> --addendum-to` or `create --supersedes` run is given `--root-letters`
> and the new card keeps a root-made seat other than `@<h>` (on an
> addendum, every root-made seat; on a successor, each that AT22's
> <kept seats> counts: on its shapes or below its highest card seat, and
> not in `--replace` or in `--replace` as a privacy replacement), it
> prints on stdout, right before the order of an addition or of a
> successor (§5d), **AT28**: "before you engrave this card or deposit
> anything: with each root plate of this set that made <which> out in
> turn (the lines \"root … made letters …\" in the kit notes of the
> first card and of each successor made with `--root -` say which root
> made which), run `mr child --check --network <net> <new card strings>
> <chain cards>` once per such plate, typing that plate at its prompt;
> each run must pass. If a run fails, a key was exported with a
> passphrase or from another seed: export it again with none and run
> `create` again. Then put each root plate back". <which> is "letter
> <L>" when the root-made seats the new card keeps, `@<h>` aside, have
> one letter, and "one of letters <list>" when they have several, <list>
> those letters in capitals, each once, ascending, joined as a list. A
> root plate none of whose letters the card keeps is not named: its run
> would check no seat and exit 1 (AT27). <new card strings> is the new
> card's strings, bare (a positional); <chain cards> is AT4's (§5d:
> `--card <strings>` for the `--addendum-to` or `--supersedes` card and
> each `--card`, in that order); <net> is the run's network, printed
> even when it is main. It passes under *`mr child --check` on a
> successor*, below. A new-root successor keeps no root-made seat
> (AT22), so it prints no AT28: its new root's check is T8, as on any
> first card. When the only root-made seat the new card keeps is
> `@<h>` (a room successor that drops `@<p>`, *Dropping a seat*), AT28
> does not print: no root letter is on the card, so its run would exit
> 1. The kit notes keep "export each root child's key with no
> passphrase" (§7 `create`).

**2.** Replace the whole **The successor's root rehearsal line** paragraph (SPEC:22194-22210) with:

> **The successor's root rehearsal line** (owner 2026-10-12, O13). A
> `create --supersedes` run without `--root -`, given `--root-letters`,
> whose card keeps a root-made seat other than `@<h>` (as AT28 counts
> one), prints, as the last line of the kit notes of each kit whose
> role is `creator`, "rehearse yearly, on the offline computer: `mr
> child --check --network <net> MR1_CARD`, typing in turn each root
> plate of this set that made <which> (the lines \"root … made letters
> …\" in the kit notes of the first card and of each successor made
> with `--root -` say which root made which; one run per plate, each its
> ms1 string at the prompt and that root's passphrase from memory, none
> if it has none), each run must exit 0 (it prints no words); a letter
> this card replaced prints \"letter <L>: replaced on this card\". If a
> run fails, or you cannot recall a passphrase: keep every signer, wipe
> none of them and deposit nothing more to this card's shapes; <the
> procedure pointer \"Rehearsing the root\">. Then wipe the offline
> computer: <the wipe line>", <which> as AT28's, MR1_CARD this card's
> strings (glossed as the first card's line glosses it), the pointer and
> the wipe line as §5c prints them. A new-root successor prints today's
> first-card line for its new root instead.

**3.** Delete the marker `<!-- J2-OPEN-R1: Q2 -->` and the whole **J2-OPEN-R1 Q2** paragraph (SPEC:22211-22232).

**4.** In the status block (SPEC:9959 and 9968-9970), the fold author makes three edits:
- Replace "AT28 and the successor's rehearsal line once per root plate (I3)" with "AT28 and the successor's rehearsal line once per root plate that made a letter the card keeps (I3; J2-OPEN-R1 Q2)".
- Replace "Open for the owner: … each marked … at its spot." with "J2-OPEN-R1 Q1 and Q2 decided: AT22's <replaced seats> and its empty form; AT28 and the rehearsal line name the letters the card keeps, counting a privacy replacement as kept".
- Amend Build impact item (SPEC:10007) to match, with one `owed-to-build` FOLLOWUPS line.

### TRACE (Q2)

New fixture, after RJS:
- **RJS2** is RJ's carry-over successor after a stolen root 2, giving E's and F's seats the ordinary seeds K and M: `mr create --network testnet --supersedes RJ --no-other-addenda --replace @2 --replace @4 --word1 @2=K1 --word1 @4=M1 --keys @0=FX3.B0r0 @1=FX3.C1r0 @2=K2r1 @3=FX3.D3r0 @4=M4r1 @5=FX3.H5r0 @6=FX3.G6r0 --role alice=creator:B,C,D,G,H,K,M --role bob=heir:D --role carol=heir:G --root-letters B,C,D,E,F,G,H --no-other-cards-on-these-paths`.

Rows:
- **`fj2_t21_at28_addendum` (TRACE:6578).**
  - Quote: "before you engrave this card or deposit anything: with each root plate of this set that made <which> out in".
  - Expected: RA exits 0. Its stdout's line right before "1. Engrave this addendum …" is exactly "before you engrave this card or deposit anything: with each root plate of this set that made one of letters B and D out in turn (the lines \"root … made letters …\" in the kit notes of the first card and of each successor made with `--root -` say which root made which), run `mr child --check --network testnet <RA's strings> --card <RN's strings>` once per such plate, typing that plate at its prompt; each run must pass. If a run fails, a key was exported with a passphrase or from another seed: export it again with none and run `create` again. Then put each root plate back". (`\"` stands for a plain `"` on stdout.)
  - Gate column: empty.
- **`fj2_t21_rehearsal_line_successor` (TRACE:6586).**
  - Quote: "typing in turn each root plate of this set that made <which> (the lines".
  - Expected: RS exits 0. Alice's kit notes (creator:B) end with "rehearse yearly, on the offline computer: `mr child --check --network testnet MR1_CARD`, typing in turn each root plate of this set that made letter B (the lines \"root … made letters …\" in the kit notes of the first card and of each successor made with `--root -` say which root made which; one run per plate, each its ms1 string at the prompt and that root's passphrase from memory, none if it has none), each run must exit 0 …".
  - The rest of the row is unchanged: Bob's kit has no such line; RA and RBR as written; run with stdin FX1, exit 0.
  - Gate column: empty.
- **`fj2_t21_two_roots` (TRACE:6587).**
  - Quote: "once per such plate, typing that plate at its prompt; each run must pass".
  - RJS: its AT28 is `fj2_t21_at28_addendum`'s text with "one of letters C, D, E, F, G and H" and `<RJS's strings> --card <RJ's strings>`. The runs are unchanged: FX3 exits 0 with B "replaced on this card" and C, D, G, H "matched"; FX4 exits 0 with E and F "matched".
  - Alice's kit line holds "typing in turn each root plate of this set that made one of letters C, D, E, F, G and H (".
  - The rehearsal runs with FX3 and FX4 each exit 0.
  - Gate column: empty.
- **`fj2_t21_unused_root_plate` (new; the Q2 moment).**
  - Quote: "A root plate none of whose letters the card keeps is not named".
  - Expected from RJS2: exit 0. Its AT28 is `fj2_t21_at28_addendum`'s text with "one of letters B, C, D, G and H" and `<RJS2's strings> --card <RJ's strings>`.
  - Run what you print: that command with stdin FX3 gives exit 0 and "letter B: matched", "letter C: matched", "letter D: matched", "letter G: matched" and "letter H: matched".
  - The plate AT28 does not name fails closed: the same command with stdin FX4 gives exit 1. Its stdout holds "letter E: replaced on this card" and "letter F: replaced on this card", and no line ending ": matched" (AT27 unchanged).
  - Alice's kit notes end with the rehearsal line holding "typing in turn each root plate of this set that made one of letters B, C, D, G and H (". Run with MR1_CARD = RJS2's strings and stdin FX3, it exits 0.

Quote-gate note: these rows replace the quotes their own spec text strands (TRACE:6570, 6578, 6580, 6586, 6587), so no allowlist entry is added (CLAUDE.md, "Process gates"). The fold author runs `python3 scripts/trace-quote-check.py` after folding. Every new quote above is a verbatim substring of the replacement text given here.
