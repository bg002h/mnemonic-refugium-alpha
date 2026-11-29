# Fold J r6: one composition rule for the successor command (architect draft, Fable)

Branch `spec/fold-j`, head `24fa3143`. Artifact: `design/DESIGN_fold_J.md`
(line numbers at this head). Owner ruling 2026-10-13: replace the per-case
command fragments of AT47, AT80 and their neighbours with one rule, stated
once in §2.1, that every row references. Nothing in the tracked tree is
edited by this draft.

**Machine checks.** `cargo build --locked` at `24fa3143` (cached, `mr
0.1.0-dev`). `mr create --help` lists every flag the rule prints except the
fold J ones: `--room`, `--root`, `--word1`, `--keys`, `--seeds`,
`--seat-map`, `--hot-child`, `--first-hot-child`, `--retire-child`,
`--hot-record`, `--hot-key`, `--hot-parent-passphrase`, `--hot-parent-fp`,
`--role`, `--shapes`, `--sibling`, `--compromised`, `--height`, `--time`.
Absent, as expected: `--supersedes`, `--replace`, `--root-first-card`,
`--addendum-to`. Code facts the rule leans on: a `--word1` beside a given
seed of the same seat is compared, not refused (`Word1Disagrees` only when
they differ; `crates/mr-codec/src/seating.rs:5451-5498`), so the rule may
print `--word1` and the user may add `--seeds`; a `--root` run requires
`--seat-map` with every cold seat's letter and `hot` for the hot seat
(T16, `crates/mr-cli/src/create/rootrun.rs:141-146`); `--hot-parent-fp`
is required only when a seat of the parent's letter is on the card
(SPEC:18056-18066); the cold key is never derived from a seed
(SPEC:21694-21698); a brand-new parent's history input is
`--first-hot-child <L>` (SPEC:14333-14335).

**Settled and not relitigated:** owner rulings r1-r5; T11m (SPEC:21817-21822)
and "the root is never a hot parent" (SPEC:14328); AT15 and AT16 as folded;
AT80's seatless form leads with neither branch (owner residual).

---

## 0. The rule in three lines

- `lost-or-stolen`, AT18 and AT21 print **one** `create --supersedes`
  command, built from eight ordered parts; every `--replace`, `--word1`,
  `--keys`, `--room`, `--root`, hot and `--retire-child` flag the run needs
  is in it, and "…" holds only the tip, `--role`, a room successor's
  shapes, T16's `--seat-map` and the hot child's seed-or-records source.
- The replaced set **R** is the one list the verb already computes (AT41's
  or AT43's, @<h> included when the hot parent is compromised or left with
  no carrier); every seat in R gets `--replace @<i>`, every cold seat in R
  gets `--word1 @<i>=WORD1 --keys @<i>=KEY`, and @<h> in R gets
  `--hot-child <X>:<len>`, with `--first-hot-child <X>` when <X> is not <P>.
- <X> comes from a four-row table (seated kept → <P>; seated replaced →
  the new seed's letter; seatless and untouched → <P>; seatless and
  compromised or destroyed → a free LETTER the user chooses). AT80 and AT83
  print the same part 6 flags, so no row spells a flag set any more.

---

## 1. The §2.1 rule text, exact

**Where:** §2.1, inside the **Successor** bullet list, as a new last bullet
after the bullet "**A room successor is the "roll over" the owner asked
for**" (ends line 388, "no-room refusal leads with it (AT18).") and before
the paragraph "**Why O1 was needed.**" (line 390).

**Text to insert** (one bullet; its sub-bullets and the two tables are part
of it):

> - **The successor command** (owner 2026-10-13; review r6 I-1, I-2). Every
>   text that prints a `create --supersedes` command, or a remedy made of
>   its flags, prints **one** command, composed by this rule and by no other
>   text: `mr lost-or-stolen` (AT47), the no-room refusal (AT18), the
>   addendum-root refusal (AT21), and the hot refusals whose remedy is a set
>   of hot flags (AT80, AT83). A row says "the command this rule composes"
>   and names its inputs; it never spells a flag set of its own. The inputs:
>   - **R**, the replaced seats: the run's `--replace` seats. For
>     `lost-or-stolen`, R is AT41's list (plain items) or AT43's list
>     (`--destroyed`), which §4.5 "What it computes" already fills, @<h>
>     included when the hot parent is among the thief's keys or is left
>     with no carrier. AT18's R is empty. AT21's R is every seat root <n>
>     made, @<h> included when root <n> made its parent. AT80's and AT83's
>     R is the run's own, with @<h> added for AT83.
>   - **The kind**: carry-over (`lost-or-stolen`, always; AT80 and AT83,
>     the run's own) or room (AT18, AT21).
>   - **Each cold seat in R gets a new seed or keeps its seed.**
>     `lost-or-stolen` always prints a new seed: a compromised or
>     carrierless seed is never kept. A privacy replacement (§3.2) is a
>     `create` run the user composes by the same rule.
>   - **<X>**, the letter of the seed whose child fills the hot seat on the
>     successor, from the table below; **<P>** the parent the predecessor's
>     hot entry names (SPEC:17650); **<len>** that entry's child length;
>     **<j>** its child index. Where <X> is a letter `mr` does not know yet
>     (the user has not made the seed: `lost-or-stolen`, AT21, AT80's second
>     seatless branch), the command prints `LETTER` in its place and the
>     sentence after the command says whose letter it is; a `create`
>     refusal that has read the letter (AT80's replaced form, AT83) prints
>     it.
>   - **The root variant** (§3.3): the new seeds are a new root's children;
>     allowed only when R holds every seat the old root made.
>
>   | the hot parent on the predecessor | its fate in this run | <X> |
>   |---|---|---|
>   | fills seat @<p> | @<p> not in R, or in R keeping its seed (a privacy replacement) | <P> |
>   | fills seat @<p> | @<p> in R with a new seed (an ordinary seed, or the new root's child in the root variant) | that seed's letter, <P'> |
>   | fills no seat (SPEC:17648-17651) | <P> neither named (plain, by a letter item, or in `--root-letters` with `root` named plain) nor left with no carrier (`--destroyed` of every carrier of <P>) | <P> |
>   | fills no seat | otherwise | LETTER: a free letter the user chooses from AT16's list form, which prints before the command; the new seed is listed in the creator's role |
>
>   **The command.** Its parts, in this order; each part prints when its
>   condition holds and is omitted otherwise; nothing else is ever printed
>   inside the command:
>   1. `mr create --supersedes <card strings> <chain flags>`.
>   2. `--room 16`: a room successor.
>   3. `--root - --root-first-card`: the root variant.
>   4. `--replace @<i>`, one per seat in R, by ascending card seat number.
>   5. For each seat in R but @<h>, in the same order: `--word1 @<i>=WORD1
>      --keys @<i>=KEY` for a new ordinary seed; `--keys @<i>=KEY` alone for a
>      privacy replacement, and alone for a seat the new root fills in the
>      root variant (its letter comes with `--seat-map`, T16).
>   6. When @<h> is in R: (a) `--hot-child <X>:<len>`; (b) `--first-hot-child
>      <X>` when <X> is not <P>; (c) `--retire-child <P>/<len>/I` when <X> is
>      <P> and the hot device was lost or stolen (`hot` named plain; printed
>      by `lost-or-stolen` only, the one text that knows the device was
>      taken).
>   7. When @<h> is not in R, on a room successor whose shapes (`--shapes`
>      or the template) use @<h>: `--hot-child <P>:<len>` (the same child
>      at a new round; §2.1 "A room successor's hot seat").
>   8. `…`, which stands for exactly: the tip (`--height H --time T`);
>      `--role` as today; a room successor's shapes (a template or
>      `--shapes`, as `create` requires); in the root variant `--seat-map`
>      (T16); and, when part 6 or 7 printed, the hot child's source (S1).
>      No `--replace`, `--word1`, `--keys`, `--room`, `--root`, hot or
>      `--retire-child` flag is ever inside "…".
>
>   **The sentences after the command**, each printed when its condition
>   holds, in this order:
>   - **S1** (part 6 or 7 printed): "with seed <X> in `--seeds`, or with the
>     new child's `--hot-record`, `--hot-key` (its records at the four
>     account paths and at the new round's hot-seat path <path>) and
>     `--hot-parent-passphrase`", ending ", and `--hot-parent-fp <fp>`, seed
>     <X>'s master fingerprint" when <X> fills a seat of the successor. In
>     the root variant, when <X> is the new root's child: "seed <X> is the
>     new root's child: `create` derives it; give no seed and no records".
>   - **S2** (part 6c printed): "I each other child your kit notes list on
>     the stolen device's line and on the line of each device or backup
>     synced with it, one `--retire-child` per child; drop the flag when
>     they list none".
>   - **S3** (`lost-or-stolen` only, `root` named, R holds every seat root
>     <n> made): "To back these seats with a new root instead (one root
>     plate again, §3.3): add `--root - --root-first-card`, drop each
>     root-made seat's `--word1`, and give every seat's letter with
>     `--seat-map`; `create` derives those seeds".
>   - **S4** (`LETTER` printed): "LETTER the letter of the new seed for seat
>     @<p> (WORD1's letter)" (second table row), or "LETTER a free letter
>     from the list above, the new parent's; list that seed in your creator
>     role" (fourth row).
>   - **S5** (part 5 printed a `--word1`): "`mr` never derives a cold seat's
>     key from words".
>
>   **The lines before the command** (`lost-or-stolen` and AT18 print them;
>   a `create` refusal does not): when any part 5 seat gets a new seed, or
>   <X> is LETTER, AT16's list form once, then "one free letter per new
>   seed, no two the same; load each new seed's words on a clean signer
>   (never one that was at the scene)"; then AT76 per seat in R but @<h>;
>   then, when part 6 or 7 prints, the one hot lead that the X table's row
>   gives: row 1 and row 3, "seat @<h> is the hot seat: the successor takes
>   the next hot child of <P>, above index <j>, the stolen child's" (on a
>   room successor with @<h> not in R: "seat @<h> is the hot seat: the
>   successor derives its key at the new round from the same child,
>   <P>/<len>/<j>"); row 2, "seat @<h> is the hot seat and its parent <P>
>   (seat @<p>) is replaced: the successor takes a first hot child of
>   @<p>'s new seed, never another child of <P>"; row 4, "seat @<h> is the
>   hot seat and its parent <P>, which fills no seat, is compromised: the
>   successor takes a first hot child of a new parent seed, never another
>   child of <P>".
>
>   When R is empty on a carry-over, no command prints (nothing is
>   replaced: `--destroyed hot` alone restores the same child, `mk1@<i>`,
>   `card` and `journal` are privacy only, §4.2 procedure 4).

**One §7.2 conventions change** (line 1581, the sentence "A row's "…"
stands for flags the run's own refusals name (the tip, a key per seat), as
in today's texts."): replace with "A row's "…" is defined by §2.1 "The
successor command", part 8, and stands for nothing else." Also in §7.2's
hot conventions (lines 1549-1553), replace "`<P'>` the letter of the seed
that replaces seat `@<p>` on the successor" with "`<P'>` the letter of the
new seed of seat `@<p>` (§2.1's X table, row 2); `<X>` the hot child's
parent letter on the successor (that table); `LETTER` a letter the user
chooses, where that table says so".

---

## 2. Row replacements, exact

Each row keeps its id, "where" and source columns; only the text column
changes as given. Every row that changes gets "; §2.1 successor command
(owner 2026-10-13)" appended to its source column and "**Changed by fold r6
(2026-10-13): re-approve.**".

### AT47 (lost-or-stolen, runner able to make the successor)

> "next:" then the lines before the command that §2.1 "The successor
> command" prints, for R = AT41's list (plain items) or AT43's list
> (`--destroyed`), @<h> included as §4.5 "What it computes" adds it; then
> the command that rule composes, a carry-over successor; then its
> sentences S1 to S5 as the rule prints them. Nothing else prints: this row
> spells no command and no flag.

The row's whole current text, from "next: fresh letter <L>" to "when a seat
left with no carrier is the hot parent's", is deleted.

### AT80 (create `--supersedes`, `--replace` of the hot seat with neither source: refusal)

> "`--replace @<h>`: seat @<h> is the hot seat, and <reason>: give <the
> part 6 (a) and (b) flags §2.1 "The successor command" composes for this
> run's <X>>, <S1>". <reason> and <X> by that rule's X table: row 1, "its
> parent <P> keeps seat @<p> on this card" (<X> = <P>); row 2, "its parent
> <P> (seat @<p>) is replaced on this card by <P'>" (<X> = <P'>, the letter
> `create` read for seat @<p>). Or, seatless (rows 3 and 4; `create` cannot
> tell them apart, owner 2026-10-13), printed when the hot parent fills no
> seat and `--hot-child` is absent or names <P>: "`--replace @<h>`: seat
> @<h> is the hot seat, and its parent <P> fills no seat of this card. If
> only the hot device was taken, give <the part 6 (a) flag for <X> = <P>>,
> <S1>. If seed <P> may have been taken, never take another child of it:
> make a new parent seed at a free letter (below), list it in your creator
> role, and give <the part 6 (a) and (b) flags for <X> = LETTER>, with that
> seed in `--seeds`" followed by AT16's list form. When `--hot-child` names
> a fresh letter, print the row 2 form with "its parent <P>, which fills no
> seat, is replaced on this card by <P'>" as <reason> and <X> = <P'>. <len>
> is the given `--hot-child` length or, with no `--hot-child`, the
> predecessor's child length.

Resolved for the implementer (the rule generates these; they are listed
here only so the row can be checked, never copied into another row): row
1, `--hot-child <P>:<len>`; row 2, `--hot-child <P'>:<len>
--first-hot-child <P'>`; seatless branch 1, `--hot-child <P>:<len>`;
seatless branch 2, `--hot-child LETTER:<len> --first-hot-child LETTER`.

### AT83 (create `--supersedes`, `--replace @<p>` with a new seed while @<h> is not in `--replace`: refusal)

> "`--replace @<p>` gives seat @<p> a new seed, and seed <P> at @<p> is the
> hot seat's parent: seat @<h>'s child is a child of <P> too, and a
> successor never keeps it. Add `--replace @<h>` and <the part 6 (a) and
> (b) flags §2.1 "The successor command" composes for <X> = <P'>, the new
> seed's letter>, <S1>"

### AT18 (create `--addendum-to`: refusal)

Unchanged from "no room for this addendum" through "First each holder
exports their seat's key at its new path:". Then replace everything up to
"Or start a new seed set" with:

> then the lines before the command that §2.1 "The successor command"
> prints for a room successor with R empty (AT76 per seat but the hot seat;
> on a card with a hot seat whose shapes use @<h>, the same-child hot lead),
> then "Then run" and the command that rule composes (a room successor, R
> empty), then its S1.

Resolved: `mr create --supersedes <card strings> <chain flags> --room 16 …`
on a card without a hot seat or whose shapes drop @<h>; `mr create
--supersedes <card strings> <chain flags> --room 16 --hot-child <P>:<len>
…` otherwise, S1 after it. This is the folded AT18 command, so re-approval
is of the reference, not of a new command.

### AT21 (create `--addendum-to` with `--root`: refusal)

Unchanged through "a new key export for every other holder:". Then replace
the quoted command and its parenthetical (from "`mr create --supersedes
<card strings> <chain flags> --room 16 --root -" to "in their place)") with:

> the command §2.1 "The successor command" composes for a room successor in
> the root variant, R = every seat root <n> made (the hot seat @<h> included
> when root <n> made its parent), then its S1 and S4; then "with the new
> person's seat added in your `--shapes` file and filled by a child of the
> new root".

Resolved: `mr create --supersedes <card strings> <chain flags> --room 16
--root - --root-first-card --replace @<i> … --keys @<i>=KEY … --hot-child
LETTER:<len> --first-hot-child LETTER …` when root <n> made the hot parent;
`… --room 16 --root - --root-first-card --replace @<i> … --keys @<i>=KEY …
--hot-child <P>:<len> …` when it did not and the shapes use @<h>. Two
changes against the folded text: `--shapes <file>` moves into "…" (part 8;
`create` requires a template or `--shapes` and refuses without one), and
`<P'>` prints as LETTER with S4, since no new root exists when AT21 prints.

### AT81 (create `--supersedes --room`, @<h> kept, without `--hot-child`: refusal)

Only its source clause changes: replace "give `--hot-child <P>:<len>`, with
seed <P> in `--seeds` or with that child's `--hot-record`, `--hot-key` (its
records at the four account paths and at the new round's hot-seat path
<path>) and `--hot-parent-passphrase`" (ending ", and `--hot-parent-fp
<fp>`, seed <P>'s master fingerprint" when <P> fills a seat of this card)"
with "give <the part 7 flag §2.1 "The successor command" composes>, <S1>".
The rest of AT81 stays.

### §4.2 procedure 2, step 4 (lines 1130-1137)

Replace "The verb prints the fresh letter's word range, per replaced seat
"seat @<i> (letter <L>): export its key at <path>" (AT76), then the command
(AT47; walk J-A2-J-A4; review r1 I6); for the hot seat, AT47's hot line in
their place. Load the new seed's words on a clean signer (never one that
was at the scene), export its key at that path and give it as `--keys
@<i>=KEY`: `mr` never derives a cold seat's key from words (review r1 I2;
SPEC:21694-21698)." with:

> The verb prints the free letters, AT76 per replaced cold seat, the hot
> lead when the hot seat is replaced, and the one command §2.1 "The
> successor command" composes (AT47; walk J-A2-J-A4; review r1 I2, I6;
> SPEC:21694-21698).

### §4.2 procedure 3, step 3 (lines 1148-1152)

Replace "the hot seat's new child comes from the seed that replaces its
parent, given as `--hot-child <P'>:<len> --first-hot-child <P'>` (§2.1)."
with "the hot seat's new child comes from the seed that replaces its parent
(§2.1 "The successor command", X table row 2)."

### §2.1, existing bullets that point at the fragments

- "Its refusal" (line 304-310): the ending "with AT80 in its kept, replaced
  or seatless form" stays (AT80 keeps three reason forms).
- "History" (lines 354-355): replace "as AT47, AT80 and AT83 print (review
  r4 M-1)" with "as part 6 (b) of "The successor command" prints (review r4
  M-1)".
- "The stolen child" (lines 294-299): the sentence "With `<P'>`, no
  `--retire-child` is given: every child of `<P>` is compromised with it
  (§4.1), and `<P>` feeds no search." stays as the reason; part 6 (c) is
  its mechanism.

### §4.5 output order, item 7 (line 1343)

Replace "AT47 (next command, fresh letter, origin path)" with "AT47 (the
successor command, §2.1)".

---

## 3. Case table

Every cell of the r4, r5 and r6 tables, plus the brief's dimensions that no
table held (retired holder, privacy replacement, forgotten passphrase,
`--seeds` beside `--word1`, a card without the path convention). Fixed
example: cold seat @0 = A, hot parent seat @1 = B (or B seatless), hot seat
@2, child length 24, predecessor's child index j. CO = carry-over, RM =
room successor. The command column omits part 1 and "…" (always present)
and shows parts 2 to 7. "Runs?" = every flag exists in `mr create --help`
at `24fa3143` or is a fold J flag the design adds, and today's flag
constraints hold (`--hot-record` needs `--hot-child`, `--hot-key`,
`--hot-parent-passphrase`; `--hot-parent-fp` needs `--hot-record`;
`--first-hot-child` beside a `--retire-child` of another letter passes,
`hotrun.rs:176-190`). "Thief?" = a holder of what was lost keeps or
derives a key on the successor when the printed command is run as printed.

| # | from | kind | R | hot parent, fate | cause / items | letter source | command the rule composes (parts 2-7) | wrong card? | wrong binding? | runs? | thief? |
|---|---|---|---|---|---|---|---|---|---|---|---|
| 1 | r4 1 | CO | {2} | seated @1, kept | `hot` | — | `--replace @2 --hot-child B:24 --retire-child B/24/I` + S1 (fp: B seated), S2 | no | no | yes | no |
| 2 | r4 2 | CO | {2} | seated, kept | voluntary new child (`create` run) | — | `--replace @2 --hot-child B:24` + S1; AT80 row 1 if source missing | no | no | yes | n/a |
| 3 | r4 3 | CO | {1,2} | seated, privacy-replaced | `create` run | keeps | `--replace @1 --replace @2 --keys @1=KEY --hot-child B:24` + S1; AT82 form 1 guards | no | no | yes | n/a |
| 4 | r4 4 | CO | {1,2} | seated, seed-replaced | `signer@1` (or `ms1@1`, `@1`) | `--word1` | `--replace @1 --replace @2 --word1 @1=WORD1 --keys @1=KEY --hot-child LETTER:24 --first-hot-child LETTER` + S1 (fp), S4 row 2, S5 | no | no (AT82 form 2 refuses a mismatched LETTER) | yes | no |
| 5 | r4 5 | CO | {1,2} | seated, seed-replaced | `hot signer@1` | `--word1` | as 4; no `--retire-child` (<X> ≠ <P>) | no | no | yes | no |
| 6 | r4 6, r6 R1 | CO | {0,1,2} | seated @1 root-made, ordinary P' | `root --root-letters A,B` | `--word1` | `--replace @0 --replace @1 --replace @2 --word1 @0=WORD1 --keys @0=KEY --word1 @1=WORD1 --keys @1=KEY --hot-child LETTER:24 --first-hot-child LETTER` + S1, S3, S4, S5 | no (@0 is in it: closes r6 I-1) | no | yes | no |
| 7 | r4 7 | CO | {0,1,2} | root-made, new root | user applies S3 | `--seat-map` (T16) | `--root - --root-first-card --replace @0 --replace @1 --replace @2 --keys @0=KEY --keys @1=KEY --hot-child LETTER:24 --first-hot-child LETTER` + S1 root clause, S4 | no | no (T16 seat map, AT22 on a kept root seat) | yes (`--root -` with `--keys`, SPEC:14042-14043); O31 open as ruled | no |
| 8 | r4 8 | CO | {0} | seated or seatless, kept | `signer@0` (hot untouched) | `--word1` | `--replace @0 --word1 @0=WORD1 --keys @0=KEY` + S5; no hot flags (carried; AT84 refuses one) | no | no | yes | no (M-11 keyless card: deferred) |
| 9 | r4 9 | CO | {1} by hand | seated, seed-replaced, @2 omitted | `create` run | — | AT83 refuses; remedy = part 6 for <X> = <P'> → cell 4 | — | — | refusal | — |
| 10 | r4 10 | CO/RM | root seats by hand, @2 omitted | root-made | `create` run | — | AT83 (ordinary P') or AT22 (new root); `lost-or-stolen` never prints it (adds @2) | — | — | refusal | — |
| 11 | r4 11, r5 11, r6 11 | CO | {2} | seatless B, kept | `hot` | — | `--replace @2 --hot-child B:24 --retire-child B/24/I` + S1 (no fp), S2; AT15 exempts B | no | no | yes | no |
| 11b | r5 11b | CO | {2} | seatless, kept | `hot`, record form | — | as 11; S1's record branch, no `--hot-parent-fp` | no | no | yes | no |
| 12 | r4 12, r5 12 | CO | {2} | seatless, compromised | `signer@B` | — | AT16 list + clean-signer line; `--replace @2 --hot-child LETTER:24 --first-hot-child LETTER` + S1, S4 row 4 | no | no | yes | no |
| 12b | r5 12b, r6 12b | CO | {0,2} | seatless, compromised | `signer@0 signer@B` | `--word1` | AT16 list ("no two the same"), AT76 @0; `--replace @0 --replace @2 --word1 @0=WORD1 --keys @0=KEY --hot-child LETTER:24 --first-hot-child LETTER` + S1, S4, S5. One command | no (closes r6 I-1 seatless half) | no | yes | no |
| 12c | r5 12c, r6 12c | CO | {2} | seatless | user drops `--hot-child` | — | AT80 seatless: branch 1 `--hot-child B:24`, branch 2 `--hot-child LETTER:24 --first-hot-child LETTER` + AT16 list | no | no | yes | owner-ruled residual (branch 1 after B was taken) |
| 12d | r5 12d | CO | {2} | seatless, "root-made" | `root --root-letters …B…` (mistyped: T11m makes it unreachable) | — | X table row 4 (B in `--root-letters`, `root` plain) → as 12 | no | no | yes | no |
| 13 | r4 13, r5 13 | CO | → {2} | seatless, compromised, hot not named | `signer@B` | — | §4.5 adds @2 → cell 12 | — | — | — | — |
| 14 | r4 14 | RM | ∅ | seated, kept | AT18 no room | — | `--room 16 --hot-child B:24` + S1 (fp) | no | no | yes | n/a |
| 14s | r5 14s, r6 14s | RM | ∅ | seatless, kept | AT18 / AT81 | — | `--room 16 --hot-child B:24` + S1 (no fp); AT15 exempts B; AT82 form 3 passes | no | no | yes | n/a |
| 14s-u | r6 14s-u | RM | ∅ | seatless | user types `--hot-child A:24` | — | AT15 or AT82 order: not a command question | — | — | refusal | r6 M-1 stays deferred |
| 15 | r4 15 | RM | ∅ → {2} | seated, kept | retire input given | — | AT85 refuses; remedy `--replace @2` → `--room 16 --replace @2 --hot-child B:24` + S1 | no | no | yes | no |
| 16 | r4 16 | RM | {1} by hand | seated, seed-replaced | `create` run | — | AT83 → part 6 for <P'> | — | — | refusal | — |
| 17 | r4 17 | RM | root seats ∪ {2} | root-made, new root | AT21 (2) | `--seat-map` | `--room 16 --root - --root-first-card --replace @0 --replace @1 --replace @2 --keys @0=KEY --keys @1=KEY --hot-child LETTER:24 --first-hot-child LETTER` + S1 root clause, S4; `--shapes` in "…" | no | no | yes | n/a |
| 18 | r4 18, r5 18s | RM | root seats, @2 kept | not root-made (seated or seatless) | AT21 (2) | `--seat-map` | `--room 16 --root - --root-first-card --replace @0 … --keys @0=KEY … --hot-child B:24` + S1 (part 7) | no | no | yes (AT81 cannot fire: part 7 printed) | n/a |
| 19 | r4 19 | RM | {2} / {1,2} | kept / seed-replaced | `create` run | as 1 / 4 | as 1 or 4 with `--room 16` first; no `--retire-child` unless `hot` plain | no | no | yes | no |
| 20 | r4 20, r5 20 | RM | any | shapes drop @2 | — | — | part 7 condition false: no hot flags; AT81 as folded agrees | no | no | yes | n/a (r5 M-2 template wording: deferred) |
| 21 | r4 21, r5 21 | CO | {1,2} (AT43) | seated, every carrier destroyed | `--destroyed signer@1` (last carrier) | `--word1` | X row 2 (@1 in R with a new seed): `--replace @1 --replace @2 --word1 @1=WORD1 --keys @1=KEY --hot-child LETTER:24 --first-hot-child LETTER` + S1, S4, S5 | no | no | yes (AT82 never needed: closes r5 M-1) | n/a |
| 22 | r4 22, r5 22 | any | — | — | AT77 print | — | not a command | — | — | — | — |
| 23 | r4 23, r5 23 | CO | {2} | seed-replaced or seatless fresh | `--first-hot-child` | — | part 6 (b) always prints when <X> ≠ <P> | no | no | yes | no |
| 24 | r4 24 | AD | — | — | addendum | — | not a successor: the rule prints nothing (r4 M-12 deferred) | — | — | — | — |
| 25 | r4 25 | AD | — | — | theft | — | `lost-or-stolen` never prints an addendum | — | — | — | — |
| R1b | r6 R1b | CO | {0,1,2} | seated, seed-replaced | `signer@0 signer@1` | `--word1` | `--replace @0 --replace @1 --replace @2 --word1 @0=WORD1 --keys @0=KEY --word1 @1=WORD1 --keys @1=KEY --hot-child LETTER:24 --first-hot-child LETTER` + S1, S4, S5 | no (closes r6 I-1 seat half) | no | yes | no |
| K1 | r6 K1 | CO | {0,2} | seatless, kept | `hot signer@0` | `--word1` | `--replace @0 --replace @2 --word1 @0=WORD1 --keys @0=KEY --hot-child B:24 --retire-child B/24/I` + S1, S2, S5. One command | no (closes r6 I-2) | no | yes | no |
| K1' | r6 K1' | CO | {0,2} | seatless, kept | user drops `--replace @2`, keeps `--hot-child` | — | AT84 fires; its remedy order is r6 M-4 (deferred; the printed command never reaches it) | — | — | refusal | deferred |
| K2 | r6 K2 | CO | {0,2} | seated @1, kept | `hot signer@0` | `--word1` | as K1 + fp in S1 | no (closes r6 I-2) | no | yes | no |
| D1 | r6 D1 | CO | {2} (AT43) | seatless, destroyed | `--destroyed hot signer@B` | — | X row 4 ("or left with no carrier"): `--replace @2 --hot-child LETTER:24 --first-hot-child LETTER` + S1, S4; no `--retire-child` (`hot` not plain) | no | no | yes (absorbs r6 M-3) | n/a |
| S2w | r6 S2w | CO | {0,2} | seatless, compromised | `--word1 @0` at the letter picked for LETTER | — | `HotParentSharedLetter` refusal (`seating.rs:5654-5668`); "no two the same" lead reduces it | no | no | refusal | S-2 stays deferred |
| V1 | new | CO | {0} | any, untouched | retired holder (departed), AT78 page | `--word1` or `--seeds` | `--replace @0 --word1 @0=WORD1 --keys @0=KEY` + S5 | no | no | yes | n/a |
| V2 | new | CO | {0} | any, untouched | privacy replacement, AT78 | keeps | `--replace @0 --keys @0=KEY`; AT77 says "privacy replacement" | no | no | yes | n/a |
| V3 | new | CO | {0} | any | V1 with the seed also in `--seeds` | both | as V1; `check_word1` compares, refuses only a disagreement (`seating.rs:5474-5498`) | no | no | yes | n/a |
| F1 | new | CO | ∅ | root-made @1 | forgotten passphrase: `--destroyed root` alone | — | R empty: no command; AT44, AT50 ("engrave a plate now") print; procedure 5 route (b) is the user's own `create` by this rule | no | no | — | n/a |
| F2 | new | CO | {1,2} (AT43) | root-made @1, signer dead | `--destroyed root --destroyed signer@1` | `--word1` | as 21; S3 does not print (R lacks @0, which root <n> also made; a new root is refused there, AT22) | no | no | yes | n/a |
| F3 | new | CO | {0,1,2} | root-made @0, @1 | `--destroyed root --destroyed signer@0 --destroyed signer@1` | `--word1` | as 6 with S3 (R holds every root-made seat) | no | no | yes | n/a |
| H1 | new | CO | ∅ | any | `--destroyed hot` alone | — | R empty: no command (same child restored on a new phone, ITEM table) | no | no | — | n/a |
| H2 | new | CO | {1,2} | seated, root-made, new root | `hot root --root-letters B` | `--seat-map` after S3 | ordinary: as 4 without `--retire-child` (<X> ≠ <P>), + S3; S3 applied: `--root - --root-first-card --replace @1 --replace @2 --keys @1=KEY --hot-child LETTER:24 --first-hot-child LETTER` | no | no | yes | no |
| P1 | new | CO | ∅ | any | `mk1@0`, `card`, `journal` | — | R empty: no command; procedure 4's optional new rounds are a privacy `create` (V2) or, for every seat, a room successor (cell 14) | no | no | — | n/a |
| N1 | new | CO/RM | {0} | no hot seat on the card | any | `--word1` | parts 6 and 7 never print | no | no | yes | no |
| U1 | new | RM forced | {0} | any | card without the path convention (`upgrade` card, §2.1 line 373) | `--word1` | **open question OQ2**: the rule as written prints a carry-over; §2.1 says such a successor is always a room successor | — | — | — | — |

**Count: 46 cells checked** (25 r4 ids, with r5/r6 re-tests folded into
the same rows; 10 r6/r5-only ids: R1b, K1, K1', K2, D1, S2w, 12b, 12c, 12d,
14s-u; 11 new: V1-V3, F1-F3, H1-H2, P1, N1, U1). Wrong card: 0. Wrong seat
binding: 0. Unrunnable: 0 (every refusal cell is a refusal, not a
mis-print). Thief key left: 0, beside the owner-ruled residual (12c branch
1). Undecided: 1 (U1).

---

## 4. Open questions (not decided silently)

- **OQ1. S3 in `lost-or-stolen`.** The rule prints the ordinary-seed
  command for `root` and one sentence (S3) naming the two flags of the
  new-root route. This keeps one command and gives procedure 3's "either
  ordinary seeds or a new root's children" a printed pointer. The owner may
  prefer no S3 (the new-root route only on procedure 3's page). Default in
  this draft: print S3.
- **OQ2. A card without the path convention (cell U1).** §2.1 (line 373)
  says its successor is always a room successor, but `lost-or-stolen`'s
  command is a carry-over. Either the verb prints `--room 16` (part 2) on
  such a card, with a one-line lead ("this card has no path convention:
  its successor is a full move"), or it refuses with a pointer to AT18's
  explanation. Not decided here; the J3 spec needs a line either way.
- **OQ3. T16 on a `--supersedes --root -` run.** Today a `--root` run
  requires `--seat-map` with every cold seat's letter (`rootrun.rs:141-146`).
  The rule puts `--seat-map` in "…" and S3 names it. The J2 spec must say
  whether a successor keeps T16 (the map lists every seat of the absorbed
  card, kept letters as the card shows them, `hot` at @<h>) or reads the
  kept seats from the predecessor and takes the map for R only. O31 (how
  `create` knows the old root's seats) sits beside it.
- **OQ4. `--role` on a successor.** r5 "Not raised": `create` refuses an
  empty `--role`. The rule leaves `--role` in "…" "as today". The J1 spec
  must say whether a successor's roles are typed again or read from the
  predecessor; the command is unchanged either way.
- **OQ5. R empty.** The rule prints no command when nothing is replaced
  (F1, H1, P1). Whether the verb should print one line saying so ("no
  seat is replaced: no successor is needed now") is a wording choice for
  the J3 spec; AT42, AT44 and AT50 already cover the actions.

---

## 5. Texts that become dead (delete)

1. AT47's entire text column (line 1632): the cold text's command, the
   "prints only when a seat other than the hot seat is replaced" clause,
   the kept line and its `hot`-only command, the replaced line and its
   command, the root parenthetical, the seatless substitutions, the r5
   two-form seatless sentence, and "The replaced seats are AT41's or
   AT43's list …". Replaced by §2 above.
2. AT80's flag spellings in all three forms (line 1665): "give `--hot-child
   <P>:<len>`, with seed <P> in `--seeds` or with …" and the replaced and
   seatless equivalents, and the trailing "When `--hot-child` names a fresh
   letter, print the replaced form without "(seat @<p>)" and without
   `--hot-parent-fp`" (r5 N-4's dangling text goes with it).
3. AT83's "with `--hot-child <P'>:<len> --first-hot-child <P'>`, <P'> the
   new seed's letter, and seed <P'> in `--seeds` or the new child's
   `--hot-record`, `--hot-key`, `--hot-parent-passphrase` and
   `--hot-parent-fp`" (line 1668).
4. AT18's two quoted commands and the hot line's flag spelling (line 1603).
5. AT21's quoted command and its parenthetical "(<P'> the new root's mask
   letter … in their place)" (line 1606).
6. AT81's source clause (line 1666).
7. §7.2 line 1581, the "…" sentence; the `<P'>` definition at lines
   1549-1550 (redefined, §1).
8. §4.2 procedure 2 step 4's `--keys @<i>=KEY` sentence and procedure 3
   step 3's `--hot-child <P'>:<len> --first-hot-child <P'>` fragment.
9. §2.1 History bullet's "as AT47, AT80 and AT83 print".
10. Review r6's fix texts I-1 (a), (b) and I-2 are **not folded**: the rule
    supersedes them (cells 6, R1b, 12b, K1, K2 show the result). Say so in
    the Status paragraph and in the r6 fold report.

---

## 6. Deferred minors the rule absorbs, and those it leaves

**Absorbed naturally** (close them in the FU entries when the rule is
folded, citing this draft):
- r5 M-1 (AT47's kept test read AT41 only): the X table's "@<p> not in R"
  reads R, which is AT41's or AT43's list (cell 21).
- r6 M-3 (seatless destroyed parent picked the kept line): X table row 3
  excludes "left with no carrier" (cell D1).
- r5 N-4 and N-5 (AT80's and AT47's dangling or contradictory source
  text): the texts are deleted; S1 is the one source sentence.
- r6 N-3 (`<len>` undefined in AT80 with no `--hot-child`): defined in
  AT80's new last sentence.
- r5 I-2's letter collision between the cold fresh letter and <P'>: the
  lead prints AT16's list form once with "one free letter per new seed,
  no two the same".
- r5 M-5 (seatless root-made parent): T11m makes it unreachable; the X
  table's row 4 fires on a mistyped `--root-letters` and prints a runnable
  command (cell 12d). No root parenthetical remains to misname a seat.
- r6 I-1 and I-2: closed by construction (cells 6, R1b, 12b, K1, K2).

**Left deferred, unchanged:** r4 M-7 (`--held` cannot name a seatless
parent), M-9 (AT85's "at or above"), M-11 (keyless carry-over hot key),
M-12 (`--hot*` with `--addendum-to`), N-3 (AT40's `<L>`); r5 M-2 (template
wording in AT81/§2.1), M-3 (AT86 for the hot child's letter), M-4 (AT15's
"…"), N-1 to N-3 (bookkeeping), S-2 (AT16's list and this run's letters);
r6 M-1, M-2 (AT15 versus AT82/AT80 order), M-4 (AT84's remedy order), N-1,
N-2 (bookkeeping).
