# Fold J design note: pre-spec review r8 (whole note)

**Counts: 0 Critical / 6 Important / 9 Minor / 2 Nit.**

Artifact: `design/DESIGN_fold_J.md`, branch `spec/fold-j`, head `3e709e2d`
(fold `7b2eee2a`, FOLLOWUPS `f704ab4b`). Line numbers are at `3e709e2d`.
Scope: the whole note, as the brief asks, not only the r7 diff. Inputs:
`fold-j-design-r7.md`, `fold-j-minors-audit.md`, `fold-j-design-r7-fold.md`,
SPEC, and code under `crates/`.

## Answer to the one question

**No, not yet.** The note is not yet a sound basis for a Sonnet-proof J1 spec.

- **The r7 fold left out two owner-ruled fix steps** (I-1). FU still marks
  that item closed.
- **Three printed commands can give a wrong card when followed literally:**
  - AT18's room successor has no shapes rule, so it drops the chain's
    shapes (I-2);
  - "the kit's card" in AT57, AT66 and AT68, together with an undefined
    `<card strings>`, can produce a successor of a retired card (I-3);
  - a room successor that drops a lower seat cannot be canonical without
    renumbering, and the note forbids renumbering (I-4).
- **One input is undecided:** where AT21 (2) gets `<seats>` (I-5).
- **One printed command cannot be run on signet** (I-6).
- **What r7 fixed holds.** Composed against what `create` requires today,
  the successor command's parts 1-7 and its "…" now cover:
  - the tip;
  - the sibling answer;
  - `--role`;
  - the network;
  - a key per seat, with one exception: the kept hot seat on a carry-over,
    which I-1 leaves without a refusal;
  - the hot source.

## Machine checks run for this review

- `cargo build --locked`: Finished. `mr 0.1.0-dev (3e709e2d)`.
- **Flags.** Every `--flag` in the note was checked against the union of
  `--help` over `create decode verify member address current export child
  upgrade root repair seat keys units handout vocab`.
  - Absent: `--addendum-to --destroyed --held --kits-updated
    --no-other-addenda --replace --root-first-card --root-letters
    --supersedes`. These are as expected: J1, J2 and J3 add them.
  - Also absent: `--backup-plate --lost --new-root --stolen`. These appear
    only in history and moot rows.
  - `--card` exists today on `export` only.
- **`mr create --help` has none of** `--supersedes --replace
  --root-first-card --addendum-to --card --destroyed --root-letters`, as
  the brief expects.
- **The r7 fold's fix texts.** Each audit fix string was grepped in the
  note:
  - I-a, I-b (option B), I-c, r5 M-2/r7 M-1 (the audit's merged text), r7
    M-2, r7 N-2, the Status N-1 and I-d step 1: present.
  - **I-d step 2** ("`create`'s no-key refusal names @<h> …"): 0 hits.
  - **I-d step 3** ("(for a seat a carry-over successor keeps, its key at
    its unchanged path)"): 0 hits. Both find strings are still in the
    note, at 343-345 and 1721-1722 (I-1).
- **Code read for the input check:**
  - `create.rs`:
    - 62-287: args, and the clap `requires` lines;
    - 843-845: the slot table;
    - 1179-1225: the no-key refusal, which leaves the hot seat out;
    - 1894-1916: tip, sibling, role.
  - `create/sibling.rs:966-1030`: the collision test, and the
    `--sibling-keys` refusal for an undecidable keyless sibling.
  - `create/rootrun.rs:141-145`: a root run requires `--seat-map`, with
    `hot` allowed.
  - `child.rs:81-131`: a root's children depend on `coin(network)`.
  - `seeds.rs:1632-1660`: `check_word1`.
  - SPEC:14405-14423: `create` refuses a seat with no letter. There is no
    identity default, so a new addendum seat with no letter source is
    already refused today. Checked, and it is not a finding.
  - SPEC:10307-10315: canonical rule 5.

## 1. Input check: what `create` requires today, against each printed command

Requirements read from the code:
- **R1** the tip (usage error, `create.rs:1894-1902`);
- **R2** the sibling answer (`:1904-1907`);
- **R3** `--role` (`:1909-1912`);
- **R4** a template with a slot table (`:843-845`) or `--shapes`;
- **R5** a key per seat but the hot one (`:1187-1225`);
- **R6** a letter per seat (SPEC:14406-14407);
- **R7** `--network` (default main; keys are checked at `convention_path(i, round, network)`, `:1294`);
- **R8** root mode: `--seat-map` with `hot` (`rootrun.rs:141-145`);
- **R9** the hot-record trio (`--hot-record` requires `--hot-child`, `--hot-key` and `--hot-parent-passphrase yes|no`; `--hot-parent-fp` requires `--hot-record`; clap, `create.rs:244-261`).

| printed command | R1 | R2 | R3 | R4 | R5 | R6 | R7 | R8 | R9 | verdict |
|---|---|---|---|---|---|---|---|---|---|---|
| AT47 carry-over (cold seats only) | "…" | "…" | "…" | from the cards | part 4; kept seats in "…" | part 4 `--word1`; kept seats from the predecessor | part 1 | n/a | n/a | OK |
| AT47 carry-over, kept @<h> (any `signer@<i>`/`ms1@<i>` theft on a card with a hot seat, @<h> not in <R>) | "…" | "…" | "…" | cards | "…" names the hot device's record; **no refusal names it** (I-d step 2 missing) | from the predecessor | part 1 | n/a | n/a | **I-1** |
| AT47 H-K / H-S / H-N | "…" | "…" (+ H-K other-set cards) | "…" (H-N: "list it in your creator role") | cards | part 4; hot derived | part 4 | part 1 | n/a | source line: names `--hot-parent-passphrase` without its value | OK; M-2 |
| AT47 root line (new root) | as above | as above | as above | cards | part 4 (root children's exports) | part 3 `--seat-map` + `--word1` | part 1 | part 3 | H-S: derived | OK |
| AT47 room successor (`upgrade` card) | "…" | "…" | "…" | "…": "its template …"; **which shapes is not said** | part 4 + AT76 | part 4 / predecessor | part 1 | n/a | H-R source | **I-2** |
| AT18 room successor | "…" | "…" | "…" | "…": "its template … or `--shapes`"; the run's only file is the addendum's | AT76 + "…" | predecessor | part 1 | n/a | H-R | **I-2** |
| AT21 (2) | "…" | "…" | "…" | part 6 `--shapes <file>`, defined (r7 I-c) | part 4, kept seats, `@<s>` in "…" | part 3 | part 1 | part 3 | H-S derived, or H-R | OK, but `<seats>` is undecided (**I-5**) |
| AT4 `address` | in text | n/a | n/a | n/a | KIT_PLATES | n/a | yes | n/a | n/a | OK |
| AT5, AT48 `member --for-spend` | in text | n/a | n/a | n/a | KIT_PLATES; no `<chain cards>` on an addendum (AT10) | n/a | yes | n/a | n/a | M-3 |
| AT28 `child --check` | n/a | n/a | n/a | n/a | n/a | n/a | yes | n/a | n/a | OK |
| AT29, §3.3 `mr child --letters <L>` | n/a | n/a | n/a | n/a | n/a | n/a | **no** | n/a | n/a | **I-6** |

## 2. Case table (successor and hot-seat space, commands composed literally from §2.1)

Cards:
- **N**: @0 = B and @1 = C (Alice), @2 hot = child B/24/3, @3 = F (Carol).
  Shape 0 = {@0, @1, @3}, shape 1 = {@0, @2}. Room 16.
- **S**: as N, but the hot child is E/24/3 and E fills no seat.
- **R**: a root made B (@0), C (@1) and D (@3, Bob). @2 hot = child of C.
  @4 = F.
- **U**: an `upgrade` card without the path convention.
- **N+A**: N plus an addendum adding @4 (Gina, letter G) in shape 2.
- **N→S1**: N, and its successor S1 with @3 F replaced by G at round 1.
  Both are in every kit.
- **SS**: seed A fills @0 and @3 (`--same-seed`).

C0 = `mr create --supersedes <card> <chain flags>`; G(i) = `--replace @i
--keys @i=KEY --word1 @i=WORD1`. WC wrong card, WB wrong seat binding, UR
unrunnable as printed, TK thief key, CH choice left.

| # | card, input | <R>, kind, clause, letters | composed (parts 2-7) | WC | WB | UR | TK | CH | verdict |
|---|---|---|---|---|---|---|---|---|---|
| 1 | N, `signer@3` | {@3}, carry-over, none; @3 → A | G(3) … | no | no | **yes**: kept @2 needs `--keys @2=`; no refusal names it | no | **yes** | I-1 |
| 2 | N, `hot` | {@2}, carry-over, H-K | `--replace @2 --hot-child B:24 --retire-child B/24/I` … | no | no | no | no | no | OK |
| 3 | N, `signer@0` | {@0, @2}, H-S; @0 → A, P' = A | G(0) `--replace @2 --hot-child A:24 --first-hot-child A` … | no | no | no | no | no | OK |
| 4 | S, `hot` | {@2}, H-K (E seatless) | `--replace @2 --hot-child E:24 --retire-child E/24/I` … | no | no | no | no | no | OK |
| 5 | S, `@E` | {@2}, H-N; P' = A | `--replace @2 --hot-child A:24 --first-hot-child A` …; AT47: "list it in your creator role" | no | no | no | no | no | OK |
| 6 | R, `root --root-letters B,C,D` | {@0, @1, @2, @3}, H-S; A skipped: E, G, I; P' = G | G(0) G(1) G(3) `--replace @2 --hot-child G:24 --first-hot-child G` …; root line `--seat-map E,G,hot,I,F` | no | no | no | no | no | OK |
| 7 | R, `--root-letters B,C,X` | AT87 | refused | — | — | — | — | — | OK (r7 I-a) |
| 8 | SS, `signer@0` | {@0, @3} (r7 I-4); two fresh letters | G(0) G(3) … | no | no | no | no | no | OK |
| 9 | N on signet, `hot` | as 2 | part 1 `--network signet` | no | no | no | no | no | OK (r7 I-1 (d)) |
| 10 | N, AT18 | ∅, room, H-R | `--room 16 --hot-child B:24` …; "…" "its template … or `--shapes`" | **yes**: the user's `--shapes` is the addendum's | no | no | no | **yes** | **I-2** |
| 11 | N+A, AT18 | ∅, room; chain flags `--card ADD` | as 10; AT76 covers @4 | **yes** | no | no | no | yes | I-2 |
| 12 | U, `signer@0` | {@0}, room (no path convention) | `--room 16` G(0) …; "…" "its template" | yes: which template is not said | no | no | no | yes | I-2 |
| 13 | N→S1, AT68 followed literally: `lost-or-stolen N signer@0` | on N: {@0, @2}; C0 = `--supersedes N --no-other-addenda` | carry-over of N; kept @3 key "at its unchanged path" = F's retired plate (G's is at round 1's path, so it is refused) | **yes**: a second successor of N (a fork) | no | no | **yes**: F (stolen in S1's theft) carried | no | **I-3** |
| 14 | N→S1, `lost-or-stolen N --card S1 signer@0` | live = S1 | C0 = `--supersedes <card strings>`: N (positional) or S1 (live)? | yes if N | no | no | yes if N | **yes** | **I-3** |
| 15 | N+A, `lost-or-stolen ADD --card N …` | live base N | `--supersedes ADD`? | yes | no | no | no | yes | I-3 |
| 16 | N, a room successor dropping Carol (@3, the top seat) | — | `--shapes` without @3 | no | no | no | no | no | OK |
| 17 | N, a room successor dropping @1 | — | the file must renumber @2 and @3 (rule 5); `create` binds the renumbered @2 to @2's old letter | **yes** | **yes** | no | no | **yes** | **I-4** |
| 18 | N, a room successor whose shapes leave out @2 (hot) | — | §2.1: "the successor has no hot seat" (368-371); @2 unused below @3, so rule 5 | — | — | yes | — | yes | I-4 |
| 19 | R+ADD, `create --addendum-to … --root -` (AT21 (2)) | <seats> = "every seat root <n> made": from what input? | — | — | — | — | — | **yes** | **I-5** |
| 20 | R on signet, room successor, Bob's D on no signer of Alice's (AT29) | — | `mr child --letters D`: main children | no | no | **yes** (T21 fails, loops) | no | no | **I-6** |
| 21 | N, `--destroyed hot signer@3` | {@3}; @2 kept | "…": "the record the hot device exports": the device is destroyed | no | no | wording | no | no | M-6 |
| 22 | N, AT78 by hand: `--replace @3`, no `--word1` | AT76 without a letter, then AT88 | refused with a remedy | — | — | — | — | — | OK (option B) |
| 23 | 15 letters used, AT47 needs 2 | AT17 replaces the tail | — | — | — | — | — | — | OK |

---

## Important

### I-1. The r7 fold left out two of the owner-ruled I-d steps, and FU marks them closed

**Tag.** From the r7 fold (`7b2eee2a`). The fold author's own report flags
it ("A corrective commit is owed"). No such commit is on the branch, and
`FOLLOWUPS.md` r4 M-11 reads "(pre-existing; **closed**, folded in
`7b2eee2a`; … I-d)".

**Where.** Two places still hold the old text:
- §2.1, the `--hot`/`--hot-on` bullet (343-345): "A carry-over successor
  that keeps the hot seat carries its key as it carries every other
  seat's (from the predecessor's Pubkeys TLV or the `--keys` given);".
- §7.2 conventions (1721-1722): "In a successor command, KEY is a seat's
  key exported at the path AT76 gives,".

**Failure (cell 1).**
1. Carol's signer is stolen. AT47 prints `mr create --supersedes N
   --no-other-addenda --replace @3 --keys @3=KEY --word1 @3=WORD1 …`. The
   "…" is to be filled from `create`'s refusals (§7.2: "flags the run's
   own refusals name").
2. Seat @2 (hot) is kept, and the card is keyless, so `create` needs
   `--keys @2=…`.
3. Today's no-key refusal filters the hot seat out
   (`create.rs:1189-1191`, `.filter(|(i, _)| Some(**i) != hot)`; for an
   unbound hot seat, `:1243-1247` pushes `None`). AT84 refuses
   `--hot-child`, the only derivation.
4. So no refusal names the missing input. A Sonnet implementer reusing
   `seat_keys` must invent what happens to a hot seat with no key on a
   carry-over: derive it, panic, or refuse with some text.

This hits every `signer@<i>`, `ms1@<i>` and `@<i>` theft on a card with a
hot seat that is not in <R>.

**Fix.** Apply the audit's owner-ruled steps 2 and 3, verbatim from
`fold-j-minors-audit.md` I-d:
- At 343-345, replace "carries its key as it carries every other seat's
  (from the predecessor's Pubkeys TLV or the `--keys` given);" with
  "carries its key as it carries every other seat's (from the
  predecessor's Pubkeys TLV or the `--keys` given), and `create`'s no-key
  refusal names @<h> as it names any kept seat, its signer the hot device
  (a first card's leaves the hot seat out, SPEC:21699-21708);".
- At 1721-1722, replace "In a successor command, KEY is a seat's key
  exported at the path AT76 gives," with "In a successor command, KEY is
  a seat's key exported at the path AT76 gives (for a seat a carry-over
  successor keeps, its key at its unchanged path),".
- In FU, keep r4 M-11's "closed" note, and add: "(steps 2 and 3 in the
  corrective commit `<sha>`)".

### I-2. AT18's room successor (and AT47's) is told nothing about which shapes it takes, so the addendum's `--shapes` file drops every existing shape

**Tag.** Pre-existing:
- AT18's command dates from r1;
- the "…" template clause was written by the r6 consensus text;
- the r7 I-1 (2) fold extended it.

It is the sibling of the audit's I-c, whose fix covers AT21 only.

**Where.**
- Part 6 (513): "6. in AT21 (2) only, "`--shapes <file>`";".
- "…" (516): "and, where part 6 did not print, its template with the
  table flags a template takes (…), or `--shapes`;".
- AT18 (1779) gives the command with no shapes sentence.

**Failure (cells 10 and 11, followed literally).**
1. Alice runs `mr create --addendum-to N --no-other-addenda --shapes
   gina.shapes …`. That file holds Gina's new shape only, and it is the
   only shapes file Alice has.
2. AT18 refuses for lack of room and leads with "You do not need a new
   wallet: a room successor …", then "Then run `mr create --supersedes N
   --no-other-addenda --room 16 --hot-child B:24 …`".
3. The "…" says "its template … or `--shapes`". `create` refuses without
   a template ("needs a slot table … or `--shapes`"). Alice gives
   `--shapes gina.shapes`.
4. The room successor's only shape is Gina's. O10 lets a room successor
   drop shapes. `create` prints AT9's dropped form for shapes 0 and 1:
   "dropped by this card: sweep its funds into a shape of this card".
5. Followed literally, that moves the inheritance shape's funds into
   Gina's shape, which has a different policy (for example, no heir
   path).

That is a wrong card whose remedy text moves funds into the wrong policy.
Cell 12 (AT47 on an `upgrade` card) has the same gap: "its template"
does not say it must be the card's own template and slot table.

**Fix (exact text).**
- (1) Part 6 (513). Replace "6. in AT21 (2) only, "`--shapes <file>`";"
  with "6. for a room successor (AT18, AT21 (2) and AT47's), "`--shapes
  <file>`";".
- (2) "…" (516). Delete "and, where part 6 did not print, its template
  with the table flags a template takes (`--slots` or `--preset`, and its
  epoch, delta and anchor flags), or `--shapes`;".
  - Then replace the bullet's closing sentence "A room successor's
    template is typed in card seat order (its numbering the identity), so
    that the command's `@<i>` are card seats." with "A room successor's
    <file> names card seats (each block's `template` in card seats, with
    its own `slots` or `preset`, `epochs`, `delta-*` and `anchor-*`), so
    that the command's `@<i>` are card seats."
- (3) AT18 (1779). After "… (a room successor, <R> empty, with H-R
  exactly when the hot line above printed)", insert: then ", <file>
  holding every shape of this set's chain (the predecessor's and each
  addendum's, in card seats) and the shapes this addendum was to add; a
  room successor takes every shape from <file>, and one left out is
  dropped. "
- (4) AT47 (1808). After "then run this: " followed by the command,
  insert, when the command is a room successor: ", <file> holding this
  card's shapes as `mr decode` prints them, in card seats, with their
  slot tables; a room successor takes every shape from <file>, and one
  left out is dropped".

### I-3. The successor command's `<card strings>` is undefined when the run has several cards, and AT57, AT66 and AT68 send the user in with one card, so the command can supersede a retired card or an addendum

**Tag.** Pre-existing:
- AT57 and AT68 come from walks J-A7 and J-E2 (r0);
- AT66 comes from walk J-G2;
- part 1's `<card strings>` comes from the r6 consensus text.

No earlier round tested a chain that already has a successor.

**Where.**
- Part 1 (481): "`mr create --supersedes <card strings> <chain flags>`".
- §7.2 defines `<chain flags>` and `<chain cards>`, but not `<card
  strings>` for this command.
- §4.5 (1434) takes one positional card plus `--card`.
- AT57 (1818) and AT68 (1829) say "Run `mr lost-or-stolen` with your
  kit's card". AT66 (1827) says the same.
- §3.2 (998) says `--supersedes <live card>`, but nothing makes `create`
  refuse any other card.

**Failure (cell 13, AT68 followed literally).**
1. In 2027, Carol's F plate was stolen. Successor S1 replaced @3 with G
   at round 1. Every kit holds N and S1, and F's old plate, labelled
   (AT53, AT64).
2. In 2029, Alice's signer (B) is stolen. Bob opens the journal: "Run
   `mr lost-or-stolen` with your kit's card". He gives N.
3. The verb sees N alone. N has room 16, so AT36 warns about "addenda",
   which does not describe this case.
4. The verb composes `mr create --supersedes N --no-other-addenda
   --replace @0 … --replace @2 …`. The "…" asks for kept @3's key "at its
   unchanged path". G's plate is at round 1's path and is refused, so the
   only plate that passes is F's.
5. The result is a second successor of N: a forked chain (AT7 once both
   are given) that carries seed F, which a thief has held since 2027.

Cells 14 and 15: with N or ADD given positionally and S1 or N as `--card`,
a Sonnet implementer must choose whether `<card strings>` is the
positional card or the live base card.

**Fix (exact text).**
- (1) §2.1 "Inputs" (424). Add as the first bullet:
  - **<card strings> and <chain flags>.** <card strings> is the strings
    of the live base card (§2.4) among the cards the run was given,
    whichever card was given positionally or as `--addendum-to`.
    <chain flags> is `--card` with each other card the run was given,
    retired cards included, or `--no-other-addenda` when it was given
    none.
  - When the cards given do not name one live base card (two base cards
    that no given successor names, or two successors of one card), the
    row prints no command. It prints AT12's not-linked refusal text or
    AT7 in its place.
- (2) §3.2 (998). After "(names: owner 2026-10-12, O7).", add:
  "`create` refuses a `--supersedes` card that is an addendum, or that a
  card given to the run (with `--card` or `--sibling`) names as its
  predecessor, with AT6's `create` form."
- (3) AT6 (1767). Append: Or, `create --supersedes` given a retired card:
  "card <d> is retired: successor <d'> replaces it; give `--supersedes`
  the live card <d'>, and <d> with `--card`". Or, given an addendum:
  "card <d> is an addendum of set <parent set id>: a successor replaces
  the base card; give `--supersedes` that set's live card, and this card
  with `--card`".
- (4) AT57, AT66 and AT68. Replace "with your kit's card" with "with
  every card in your kit (one as the card, each other with `--card`)".

### I-4. A room successor may "drop" seats, but a lower dropped seat is either non-canonical or renumbered, and the note decides neither

**Tag.** Pre-existing:
- r1 I7 ("seats (added or dropped)", 403);
- r3 M-5's hot bullet (368-371): "When it does not use `@<h>`, the
  successor has no hot seat".

**Where.** Several statements in the note collide:
- 401-403 say a room successor "may change … seats (added or dropped)".
- 1003 and §1 say "no seat is renumbered".
- The room successor's file "names card seats" (366).
- Canonical rule 5 (SPEC:10312-10313) refuses "a card seat in 0 … m − 1
  that no shape uses".

**Failure (cell 17).** Alice drops Carol (@1 of @0-@3) from a 2-of-3 by a
room successor:
1. Her file cannot leave @1 unused (rule 5), so she renumbers Dan from @3
   to @2 and Bob from @2 to @1.
2. `create` reads each kept seat's letter by card seat number (§2.1
   "Every other seat keeps its letter"), so new @1 gets Carol's letter.
3. AT76 prints "seat @1 (letter <Carol's>): export its key at <path>".
4. Either the departed Carol exports a key onto the new card, or Bob's
   key is bound under Carol's letter. Nothing in the note checks a kept
   seat's fingerprint on a room successor, whose predecessor is retired
   (rule 11 covers only live cards).
5. Cell 18 (the hot seat left out below the top seat) has no canonical
   card at all.

**Fix (exact text, owner to accept).**
- (1) Replace "seats (added or dropped)" (403) with "seats (added, or
  dropped from the top: below)".
- (2) Add a bullet after "What each successor kind may change":
  - **Dropping a seat** (a room successor). Its <file> names the chain's
    card seats unrenumbered: `@<i>` is the chain's seat @<i>, with that
    seat's letter, and a seat it adds is numbered above the chain's
    highest.
  - A card's seats are 0 … m − 1, each used (canonical rule 5), so a room
    successor may leave out only seats above every seat it uses.
  - `create` refuses a lower seat that no shape uses: "seat @<i> is in
    no shape of this successor: a successor never renumbers seats, so it
    can drop only seats above every seat it keeps; put seat @<i> in a
    shape, or start a new seed set to remove it".
  - `create` prints, per dropped seat: "seat @<i> (letter <L>): dropped
    by this card".
  - On a chain with the Fingerprints TLV, a kept seat's key whose master
    fingerprint differs from the seat's on the cards given is refused:
    "seat @<i>: this key's fingerprint <fp> is not seed <L>'s (<fp'>),
    which seat @<i> keeps: export it from seed <L>'s signer, or give
    `--replace @<i>`".
- (3) In the hot bullet (368), replace "When it does not use `@<h>`, the
  successor has no hot seat" with "When the successor's shapes do not
  use `@<h>` (allowed only when @<h> is above every seat they use, by the
  bullet "Dropping a seat"), the successor has no hot seat".
- (4) In §7.2, add the two new texts as one row, AT89.

### I-5. AT21 (2)'s `<seats>` ("every seat root <n> made") has no decided input; O31 names only AT22

**Tag.** Pre-existing: r1 I7, r2 I-C, and r3 sweep 1 (the `@<h>` clause).

**Where.**
- AT21 (1782): "replaces every seat root <n> made (<seats>, …)".
- §2.1 Inputs (434-436).
- O31 (1915-1923) says that only "the O22 check and AT22 need the old
  root's seats … Until it is decided, AT22 cannot be printed."

**Failure (cell 19).**
1. AT21 fires on `create --addendum-to … --root -`. The card does not
   record which letters a root made (O29).
2. The run's `--root` may be the old root, whose children `create` could
   match against the Fingerprints TLV if it read the root before
   refusing. Or it may be a new root, which made none of the chain's
   seats. The note says neither when AT21 fires nor where `<seats>` comes
   from.
3. With an empty or wrong `<seats>`, option (2) composes a new-root room
   successor that keeps root-made seats. `create` then refuses it with
   AT22, which O31 says cannot be printed.
4. A Sonnet implementer must choose: read the root before refusing, take
   `--root-letters`, or print (2) without `<seats>`.

**Fix (exact text).** In O31 (1917-1923):
- replace "The O22 check and AT22 need the old root's seats" with "The
  O22 check, AT22 and AT21's option (2) (its <seats> and <letters>) need
  the old root's seats";
- replace "Until it is decided, AT22 cannot be printed." with "Until it
  is decided, neither AT22 nor AT21's option (2) can be printed; the J2
  spec decides both from the same input."

### I-6. AT29 and §3.3 print `mr child --letters <L>` without `--network`, and a root's children depend on the network

**Tag.** Pre-existing: first draft, O24 (F3 step (1)).

**Where.**
- AT29 (1790): "take the root plate out, run `mr child --letters <L>`,
  load the words on a signer …".
- §3.3 (1151) says the same.

**Why it fails.** `mr child` derives its children with `coin(network)`
(`crates/mr-cli/src/child.rs:125-131`, "network {network}, base index
…"), and `--network` defaults to main (`mr child --help`). Test seeds are
signet only.

**Failure (cell 20).**
1. On a signet set, Alice follows AT29. She loads main's child D on a
   signer and exports a key that is not seat @3's.
2. T21 (AT28) then fails and says "export it again … and run `create`
   again".
3. Re-running AT29 as printed gives the same wrong words. The loop is
   unrunnable.

**Fix (exact text).**
- In AT29, replace "run `mr child --letters <L>`" with "run `mr child
  --network <net> --letters <L>`".
- In §3.3 (1151), replace "runs `mr child --letters <L>`" with "runs `mr
  child --network <net> --letters <L>`".

---

## Minor (one line each, with fix text)

- **M-1** (pre-existing, first draft; left by the r7 fold, the brief's spot 4a). §3.2 (1052-1053): "What may carry into the new set is open: O28 (§7.3)" contradicts O28 = B. Fix: "What may carry into the new set is ruled (O28 = B, §7.3): uncompromised seeds carry on new rounds above every round of the old chain."
- **M-2** (pre-existing, r2). The H-K, H-S, H-N and H-R source lines name `--hot-parent-passphrase` without its required value (`yes|no`, `create.rs:256`). Fix: write "`--hot-parent-passphrase yes|no`" in each source line.
- **M-3** (pre-existing, r0). AT5's and AT48's `mr member` commands carry no `<chain cards>`. On an addendum, KIT_PLATES (parent-minted) meet AT10. Fix: append " <chain cards>" to both commands, as in AT4.
- **M-4** (from the r7 fold; the brief's spot 4b). §2.1 (368): "When it does not use `@<h>`": "it" now refers back to "The file". Fix: "When the successor's shapes do not use `@<h>`" (I-4 (3) supersedes this if it is folded).
- **M-5** (pre-existing r1; the brief's spot 4c). §3.2 (1016-1020) says how a new seed names its letter, but not a privacy replacement, which AT88 now requires. Fix: after "A privacy replacement's key is exported from the seat's own signer at the new path", add "; its letter is named by `--word1 @<i>=WORD1` with the seed's own first word, or the seed in `--seeds` (AT88)".
- **M-6** (from the r7 fold, I-d step 1 text). "…" (516): "for a kept hot seat, the record the hot device exports at the hot-seat path". After `--destroyed hot` (cell 21) the device is gone. Fix: "the record the hot device, or a device set up again from <P>'s same child (AT42), exports at the hot-seat path".
- **M-7** (pre-existing r0). §3.1 (979-981): "`create` allows two seats of one seed only in `upgrade` (SPEC:21674-21675)" misreads that citation, which is about two seeds sharing a letter. `create --same-seed` allows one seed in two seats (`create.rs:162-164`), the premise of r7 I-4. Fix: "An addendum's new seat takes a fresh letter (AT15), so an existing seed never fills one; to use an existing seed in a new shape, put its existing seat in that shape."
- **M-8** (pre-existing; r7 M-2 covers room successors only). On a carry-over there is no typed template, so `--keys @j=` and `--word1 @j=` ("typed numbering") are undefined. Fix: append to "What "…" stands for": "On a carry-over successor, `@<i>` in `--keys` and `--word1` is the card seat."
- **M-9** (pre-existing, r1 fold; stale since r7 I-1). "Commands checked" (1751-1752): "`mr create` the tip and a template or `--shapes`" omits the sibling answer, `--role` and a key per seat. Fix: "`mr create` the tip, the sibling answer, `--role`, a key per seat and a template with its table flags or `--shapes` (a carry-over successor takes its shapes from the cards it absorbs)".

## Nit (one line each, with fix text)

- **N-1** (from the r7 fold, r7 I-4 (b)'s fix text verbatim; the brief's spot 4d). §4.5 (1489): "each with every other seat its seed fills, (and, when …". Fix: delete the comma before "(and".
- **N-2** (pre-existing r6 consensus, against r7 I-1 (1)). AT47's root line says to add the root flags "after <chain flags>". Part 1 now puts `--network <net>` after <chain flags>. Fix: "added after <chain flags> and `--network <net>`".

---

## Fold accounting

- **From the r7 fold (`7b2eee2a`, author Opus 5.5, high).**
  - Importants: I-1 (two owner-ruled steps not applied; FU marked them
    closed).
  - Minors: M-4 (the stranded "it"), and M-6 (the I-d step 1 text the
    fold applied).
  - Nits: N-1.
  - Total: 0 C, 1 I, 2 M, 1 N.
- **From r7 review text:** none of the above. N-2 comes from the consensus
  text and is exposed by r7 I-1 (1).
- **From audit text:** M-6, through the I-d step 1 text; it is counted
  above under the fold.
- **Pre-existing:** I-2, I-3, I-4, I-5, I-6; M-1, M-2, M-3, M-5, M-7,
  M-8, M-9; N-2.
- **Settled items not re-raised:** FU `mr-fold-j-design-r7-must-decide`,
  and every earlier deferred entry. None of their cells gave a wrong
  card, binding or command in this table beyond the findings above.

C / I / M / N: 0 / 6 / 9 / 2
