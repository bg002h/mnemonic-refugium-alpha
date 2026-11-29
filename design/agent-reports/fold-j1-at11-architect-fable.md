# Fold J1, AT11 must-decide: architect answer (Fable, independent)

Branch `spec/fold-j1`, head `64f30a77`, read-only. Question (from
`fold-j1-r4-i1-consensus-text.md` §3, with the ratify's M-1 erratum to
option B): does a seed fill an addendum's parent seat that no shape of
the addendum uses, on a card with the Fingerprints TLV? SPEC and TRACE
line numbers are head's unless marked "scratch" (the edited copy in
`/scratch/code/shibboleth/scratch-at11-fable/`, diffs saved there as
`<file>.diff` against `design.orig/`). Nothing is committed.

## Verdict

**It occurs, on the kit's own printed command, and it decides an exit
code, not only a line. Option B** (by the chain's fingerprint, else by
letter), with one sharpening the consensus's B lacked: "the chain's
fingerprint" is the one the seat has on a card given that gives the
seat the same letter and some shape of which uses it, and the seat is
then seated, confirmed and refused *exactly as that card's seat is*
(so the wrong-seed refusal is today's "seat @<i>, letter <L>: no given
seed has its fingerprint", not a new text).

**Option C is what the code does today**, and it fails two rows the
spec already pins at exit 0 (`fj1_kit_at53_runs`'s addendum case,
`fj1_add_order_commands_run`). The consensus text's §3 claim that those
rows' "exit 0 holds under every option, because F fills N's @2" is
wrong: the "no seed and no plate given" check runs on the positional
card over every card seat (review r3 I-2, owner's ruling "give every
seat's key"), and F filling N's @2 fills nothing of A. So the
must-decide does not close with no rule, and it is not optional for the
build.

## 1. The moment (owner's challenge)

**Who holds what.** Carol, co-signer F of the first card N. Her kit,
when A reaches her, holds exactly: card N; card A; seed F (its words,
or its ms1 plate); B's @0 plate of N and C's @1 plate of N (her N kit's
mk1 plates: §5c kits hold one mk1 plate for every seat whose seed the
kit does not list, and no plate for her own seat, review r3 I-4); G's
@3 plate of A (A's sheet gives Carol's role the new seat's plate,
`fj1_kit_at53_runs` L6343, `fj1_add_kit_sheet_new_kit_part` L6286);
and her `--seat-check` values, naming set <idN>. A is N's addendum with
one shape `wsh(multi(2,@0,@3))`: it repeats N's seats @0 B, @1 C, @2 F
and adds @3 G (TRACE L6111-6116). Its shape uses @0 and @3; **@1 and
@2 are parent seats no shape of A uses.**

**What she types.** AT53 in her N kit's notes (SPEC L21054-21072; the
same text on the co-signer page L21101-21110): "When a newer card for
this set reaches you: 1. Run `mr verify NEW_CARD --card MR1_CARD
--network <net> --seeds THEIR_SEEDS --keys THEIR_KIT_MK1_PLATES
THEIR_KIT_SEAT_CHECKS`, with every card in this kit as `--card`". With
her kit filled in:

```
mr verify <A's strings> --card <N's strings> --network testnet \
  --seeds "<F words>" --keys <B's @0 plate of N> <C's @1 plate of N> \
  <G's @3 plate of A> --seat-check <idN>:@0=sc:… --seat-check <idN>:@1=sc:…
```

Flags checked against `cargo run --locked -q -p mr-cli -- verify
--help` at head (exit 0): `--network`, `--seeds`, `--keys`,
`--seat-check` are present; `--card` is J1's declared flag (SPEC
L20396-20399, "Giving the chain"), not built yet. This is the command
TRACE already runs twice and pins **exit 0**: `fj1_kit_at53_runs` L6343
("the addendum case: Carol's N kit's AT53 command with NEW_CARD A,
MR1_CARD N, THEIR_SEEDS F's words, THEIR_KIT_MK1_PLATES B's @0 and C's
@1 plates of N and G's @3 plate of A … exit 0") and
`fj1_add_order_commands_run` L6284 (the same run; five "still live"
lines, among them "seat @2 (letter F): still live on card <dN>, in
shape 0").

**Which spec lines bring the run to the question.**
1. The link and the live chain: A links to N by `parent_set_id`
   (L20404-20407); N is the live base card and A a live addendum
   (L20426-20431). No refusal fires before seating: the stub check
   passes N's plates on A because N is given (L20554-20560); the
   contiguity and chain-wide checks pass (rows L6284 and L6343 already
   pin exit 0 for this command).
2. *Seating in a chain run* (L20674-20678): "`verify` runs today's
   checks (set id, digest, stubs, seating, the "no seed and no plate
   given" check) on the positional card", A. Today's check covers every
   card seat of A, @0 to @3: review r3 I-2
   (`fold-j1-spec-r3.md` L81-130: `seating.rs:1348` `missing()` over every
   seat, `seating.rs:2480` `hands_out` for Verify/Member/Address) and the owner's ruling
   (`fold-j1-r3-fold.md` L5-7: "I-2 "give every seat's key" (r3's
   recommended TRACE-only fix, no rule change; the alternative not
   applied)"). The alternative not applied was exactly "a parent seat no
   shape of the card uses is not checked for a key".
3. So A's @1 and @2 must each hold a key. @1 holds C's plate, by its
   path. **@2 holds only seed F**, and whether seed F fills A's @2 is the
   question: §5c (b) (L16252-16255) seats a lettered seat on a card with
   the TLV "by its master fingerprint … equals the seat's", and A's @2
   declares none, since the Fingerprints TLV is per shape (P_k,
   L20623; canonical rule 11, L10724-10729) and no shape of A uses @2.
   AT12's definition of "fills" (L20654-20658) has the same gap. Nothing
   else fills @2: Carol holds no F plate, by design (review r3 I-4).
4. The r3 I-2 ruling that chain runs give a key for every seat does not
   settle it: it settles that @2 *needs* a key, and this question is
   whether seed F *is* one.

**What each option does at this moment.**
- **C (never):** A's @2 is empty; the run is refused, exit 1, "seat @2,
  letter F: no seed and no plate given" (the check's text,
  `mr-cli/src/seat.rs:826`; the same form `fj1_kit_at53_runs` pins for
  seat @3 without G's plate). AT53's own step 1 fails at Carol's kit
  with her right seed, with a text that says she gave nothing for @2.
  Rows L6284 and L6343 fail. **Worse than silence.**
- **A (by letter alone):** exit 0, AT11 "seat @2 (letter F): sits in
  no shape of this card", AT12's still-live line on N. Right for Carol.
  But with a wrong seed of letter F (another set's, or F with a wrong
  passphrase): also exit 0, the same AT11 line, and no AT12 line for F
  (it fills N's @2 by neither fingerprint nor, hence, at all). N is
  given, N declares @2's fingerprint, and the run says nothing: a false
  PASS on a card whose TLV was there to catch it. **Worse than
  silence.**
- **B (the chain's fingerprint, else by letter):** Carol: exit 0, AT11
  and AT12 as under A. Wrong F-letter seed with N given: refused as N's
  own `verify` refuses it, "seat @2, letter F: no given seed has its
  fingerprint; seed 1 has this letter but fp <its fp>, not the card's
  <F's fp>: …" (§5c L16209-16221, E52 R2-55; `mr-codec/src/error.rs:2016-2018`).
  **A right answer, no wrong seat binding.**

**The "else" branch is reachable only off the printed path.** It needs
a seed of the seat's letter at the positional addendum with no card
given that keeps that letter at that seat. For `verify` that is (i) A
alone, where every parent-seat plate is N's and fails the stub check
without N (AT10, L20562-20572: "give the parent card with `--card`"),
so only a run that pools B's, C's and F's *seeds* reaches seating, which
no kit holds; or (ii) `verify A --card SA` with N left out of a kit
that holds it (the O3 shape of row L6240, against AT53's "every card in
this kit"). For `export` it is `export A --seeds "<F words>"` alone,
which scans A's shape without @0 and @3 and finds nothing. In each, the
seat spends nothing on the positional card, and there is no fingerprint
anywhere in the run to check against: seating by letter, unconfirmed,
is what §5c (c) already does for a lettered seat the card cannot check,
and AT11's "sits in no shape of this card" is a true statement of it. A
new warning for this branch would be a new text for a case the kit
never prints; classified *documentation only*, no change. A refusal
there ("else refuse", the ratifier's unlisted fourth combination) would
refuse Carol's right seed in (ii) with a text that says she gave
nothing: worse than the unconfirmed seating.

## 2. The rule, in one sentence

On an addendum, a parent seat no shape of it uses takes its fingerprint
from a card given that gives the seat the same letter and some shape of
which uses it, and is seated, confirmed and refused exactly as that
card's seat is; with no such card given, it takes the given seed of its
letter, unconfirmed. Why "same letter and some shape uses it" rather
than "the parent": the parent may be absent (O3), a successor that kept
the seat declares the same fingerprint (a letter names one seed in a
chain: new seats take fresh letters, L19937; a replacement at a used
letter with another fingerprint is refused, AT15, L20119-20122), and a
successor that replaced the seat gives it another letter, so it is
never consulted. On the live chain, chain check 6 (L20533-20539) makes
the entries equal in every shape that uses the seat, so the value is
unique whichever card supplies it.

## 3. Exact texts (applied on the scratch copy; diffs saved)

### 3a. SPEC, AT12's fill definition (head L20655-20658)

Replace:

```
  seed fills seat @<i> of a card when that seat has its letter, and, on
  a card with the Fingerprints TLV, its master fingerprint; a plate or
  record when its origin path is that seat's at that card's round and
  the chain-wide stub check passes it), after AT11's lines, in ascending
```

with:

```
  seed fills seat @<i> of a card when that seat has its letter, and, on
  a card with the Fingerprints TLV, its master fingerprint, an
  addendum's unused parent seat taking the chain's (*A seed at an
  addendum's unused parent seat*, below); a plate or
  record when its origin path is that seat's at that card's round and
  the chain-wide stub check passes it), after AT11's lines, in ascending
```

### 3b. SPEC, AT11 (head L20642-20644)

Replace:

```
  addendum whose shapes do not use that parent seat, "seat @<i> (letter
  <L>): sits in no shape of this card". A run with neither `--seeds`
  nor `--keys` prints none.
```

with:

```
  addendum whose shapes do not use that parent seat, "seat @<i> (letter
  <L>): sits in no shape of this card" (a seed fills such a seat as *A
  seed at an addendum's unused parent seat* says, below). A run with
  neither `--seeds` nor `--keys` prints none.
```

### 3c. SPEC, new bullet after *Seating in a chain run* (after head L20678, before *`--seat-check` in a chain run*)

```
- **A seed at an addendum's unused parent seat** (review r4 I-1,
  architect AT11). An addendum repeats every parent seat, and a parent
  seat none of its shapes uses has no Fingerprints entry on it (the TLV
  is per shape, §3 canonical rule 11), so the card alone gives §5c (b)
  no fingerprint to seat a seed by. In every verb, such a seat's
  fingerprint is the one seat @<i> has on a card given that gives the
  seat the same letter and some shape of which uses it (the parent, or
  a successor that kept the seat; every such card declares the same
  one, since a letter names one seed in a chain, *Fresh letters*, AT15),
  and the seat is seated, confirmed and refused exactly as that card's
  seat @<i> is (§5c (b); a given seed of its letter with another
  fingerprint: "seat @<i>, letter <L>: no given seed has its
  fingerprint", its tail naming that fingerprint as the card's). When
  no such card is given (the addendum alone, or with chain cards none
  of which gives the seat its letter), the seat takes the given seed of
  its letter, as §5c (c) seats a lettered seat on a card without the
  Fingerprints TLV, and nothing confirms it. A plate or record fills it
  by its path, as on any card. A seat so filled is filled for today's
  "no seed and no plate given" check, which covers every card seat of
  the positional card (review r3 I-2); AT11 prints "seat @<i> (letter
  <L>): sits in no shape of this card" for the seed as it does for a
  plate; and AT12 reports the seed at each card given whose shapes use
  the seat.
```

Scratch SPEC L20692-20714.

### 3d. SPEC, Build impact (34)

After the r4 I-1 consensus fold, (33) ends "…
`fj1_at12_replaced_none_when_no_card_uses_the_seat`. (19), (20) and";
replace that final ". (19), (20) and" with ";" and the item below. (On
head, where (33) is not yet folded, the scratch copy puts it after
(32)'s "`fj1_verify_at12_replaced`." the same way.)

```
> (34) a seed at an addendum's unused parent seat: on an addendum, a
> parent seat no shape of it uses takes its fingerprint from a card
> given that gives the seat the same letter and some shape of which
> uses it, and is seated, confirmed and refused as that card's seat is;
> with no such card given, by letter alone, unconfirmed; a seed so
> seated fills the seat for the "no seed and no plate given" check and
> AT11's "sits in no shape of this card" (review r4 I-1, architect AT11;
> mr-codec `seating.rs` and the card seats of a chain run); the fixture
> F′ in `fj1_common`; row `fj1_at11_unused_parent_seat_seed`. (19), (20)
> and
```

### 3e. FOLLOWUPS `mr-fold-j1-build`

- Surfaced line: after "(3) extended by the r3 Q1 fold,
  `design/agent-reports/fold-j1-r3-q1-fold.md`" (and after the (33)
  clause the consensus fold adds) add "; (34) by the r4 AT11 fold,
  `design/agent-reports/fold-j1-r4-at11-fold.md`" (the controller
  substitutes the fold report's real name).
- After the (33) line (on head, after (32)'s):

```
  - **(34)** (review r4 I-1, architect AT11) a seed at an addendum's unused parent seat: on an addendum, a parent seat no shape of it uses takes its fingerprint from a card given that gives the seat the same letter and some shape of which uses it, and is seated, confirmed and refused as that card's seat is; with no such card given, by letter alone, unconfirmed; a seed so seated fills the seat for the "no seed and no plate given" check and AT11's "sits in no shape of this card" (mr-codec `seating.rs` and the card seats of a chain run); the fixture F′ in `fj1_common`; row `fj1_at11_unused_parent_seat_seed`: `owed-to-build`.
```

### 3f. TRACE

**Fixture** (one line, after B′, head L6139-6141; the same form as B′):

```
  its passphrase. **F′** is `root_fixtures::own_seed('F', 5, "")`, a
  seed of letter F that is not F, as B′ is (review r4 I-1, architect
  AT11).
```

Why one new line: no existing fixture is a seed of letter F that is
not F (X's seeds are K, L, M; B′ is letter B; the hot children's
letters are asserted to differ from F, L6172), and only such a seed
separates B from A. If the owner wants no fixture at all, drop the
row's F′ run: the row then separates B from C (exit code) but not from
A.

**Row**, after `fj1_verify_at11_addendum_parent_seats` (head L6237);
its line is the scratch SPEC's:

```
| §5d | L20701 | "the seat is seated, confirmed and refused exactly as that card's seat @<i> is" | (review r4 I-1, architect AT11) Carol's AT53 run when A reaches her, N given (`fj1_kit_at53_runs`'s addendum case): `mr verify A --network testnet --card N --seeds "<F words>" --keys B-plate C-plate G-plate`: exit 0; stdout holds exactly one line beginning "seat @2 (letter F): sits", and it is exactly "seat @2 (letter F): sits in no shape of this card" (seed F fills A's @2 with the fingerprint N's seat @2 declares, and A's shape does not use @2), and holds the line "seat @2 (letter F): still live on card <dN>, in shape 0"; the same run with F′ in F's place (`--seeds "<F′ words>"`): exit 1, stderr holds a line beginning "seat @2, letter F: no given seed has its fingerprint" (F′ has seat @2's letter and not the fingerprint N's seat @2 declares, which A's @2 takes); the same run with `--seeds "<F words>"` left out: exit 1, stderr holds "seat @2, letter F: no seed and no plate given" (nothing fills A's @2; the check covers every card seat, review r3 I-2) | O | FJ1 | fj1_at11_unused_parent_seat_seed | |
```

**Producing line for each pinned output** (scratch SPEC unless "head"):

- **Run 1, exit 0.** Every card seat of A is filled: @0 by B-plate and
  @1 by C-plate (path at round 0; the chain-wide stub check passes them
  through N's shapes, head L20556-20559), @3 by G-plate, @2 by seed F
  (new bullet L20696-20700: N is given, gives @2 letter F, N's shape 0
  uses @2, and F's master fingerprint is the one N declares; "A seat so
  filled is filled for today's "no seed and no plate given" check",
  L20709-20711). The rest of the run is row L6284's, already pinned
  exit 0.
- **Run 1, the AT11 line.** AT11 (L20646-20655): a seed fills @2 on the
  positional card A, whose shapes do not use that parent seat, so the
  form is "sits in no shape of this card"; "exactly one line beginning
  "seat @2 (letter F): sits"" because AT11 prints one line per seat.
- **Run 1, the AT12 line.** F fills N's @2 by letter and fingerprint
  (L20666-20670); N is live (head L20426-20428); N's shape 0 uses @2:
  "still live on card <dN>, in shape 0" (head L20662-20666; the same
  line row L6284 pins). A's @2 gets no AT12 line: A's shape does not
  use it (head L20664-20666).
- **Run 2 (F′), exit 1 and the text.** A's @2 takes N's fingerprint for
  @2 (L20696-20700); F′ has the seat's letter and another fingerprint,
  so the seat is refused "exactly as that card's seat @<i> is"
  (L20701-20704): §5c's "seat @<i>, letter <L>: no given seed has its
  fingerprint" (head L16209-16212, E52 R2-55), whose tail (head
  L16216-16221) is not pinned. It is not exempted by *Seating in a
  chain run* (head L20676-20678): F′ fills no seat of N either.
- **Run 3 (no seeds), exit 1 and the text.** Nothing fills A's @2; the
  "no seed and no plate given" check runs on the positional card over
  every card seat (head L20674-20676; review r3 I-2); the text is the
  check's (head L15908, as `fj1_kit_at53_runs` pins it for @3).

**Each run can fail.** Under C, run 1 exits 1 (the row's exit 0 fails,
as rows L6284 and L6343 do). Under A, run 2 exits 0 (F′ seated by
letter). Under B all three hold. Run 3 guards the premise: a build that
exempts the seat from the no-key check (the r3 I-2 alternative the owner
declined) fails it.

**No existing row changes.** `fj1_verify_at11_addendum_parent_seats`
(L6237) tests plates only, unchanged. L6284 and L6343 keep their pins
and now also print the AT11 line, which they do not pin. The r4 I-1
consensus rows 1 to 3 are unaffected: their pins are on AT12's lines,
which test "fills" only on cards whose shapes use the seat (consensus
§3), and row 3 uses a plate.

## 4. Does the behaviour exist in code?

No chain code exists: `header.rs:1101` refuses the addendum flag as
reserved (`Error::ReservedFlag("addendum")`), and no source file names
`parent_set_id` or `pred_digest`. What exists decides the one-card
shape of the question, and decides it as **C**:

- `crates/mr-codec/src/card.rs:1702-1725`: the card seats of a
  multi-shape card take each seat's fingerprint from the first shape
  that maps it; a seat no shape maps keeps `None`.
- `crates/mr-codec/src/seating.rs:210-212`: `has_fingerprints()` is
  true when any seat has one, so A counts as a card with the TLV.
- `crates/mr-codec/src/seating.rs:2508-2520` (`would_fill`): on such a
  card a seed fills seat `i` only when `Some(seed fp) == seat_fp[i]`;
  with `seat_fp[i] == None` no seed fills it, by letter or otherwise.
- `crates/mr-cli/src/seat.rs:826`: the seat is then "no seed and no
  plate given" in `verify`, `member` and `address` (`hands_out`,
  `seating.rs:2480`, per r3 I-2).

So a J1 build that adds `--card` and leaves seating alone fails rows
L6284 and L6343 with Carol's own command. (34) names the two places
the build touches: the chain run's card seats (fill a `None` parent
seat's fingerprint from a card given with the same letter whose shapes
use it) and `would_fill` (a seat whose fingerprint is still `None` on
a card with the TLV takes the seed of its letter).

## 5. Gate

Scratch copy `/scratch/code/shibboleth/scratch-at11-fable/`: SPEC,
TRACE and FOLLOWUPS from head `64f30a77` (`design.orig/` keeps the
originals), `scripts/trace-quote-check.py` and its allowlist from head
(`cmp` against head: identical), the edits applied by `apply.py`
(every replacement asserted to match exactly once), diffs saved as
`SPEC_refugium_mr1.md.diff` (74 lines), `TRACE_mr_v0_1.md.diff` (21),
`FOLLOWUPS.md.diff` (19).

```
$ python3 scripts/trace-quote-check.py      # before
3856 rows with a Quote column: 3235 quote spec text, 621 cite none; 192 rows with a quote the spec does not hold (194 pieces: 0 new, 194 allowlisted); 0 stale allowlist entries; 0 unparsed
exit 0
$ python3 scripts/trace-quote-check.py      # after
3857 rows with a Quote column: 3236 quote spec text, 621 cite none; 192 rows with a quote the spec does not hold (194 pieces: 0 new, 194 allowlisted); 0 stale allowlist entries; 0 unparsed
exit 0
$ grep -c J1-OPEN design/SPEC_refugium_mr1.md design/TRACE_mr_v0_1.md
0 / 0
$ cargo run --locked -q -p mr-cli -- verify --help     # head
exit 0: --network, --seeds, --keys, --seat-check present; no --card (J1)
```

The new row's quote is found; no existing quote is stranded; no
allowlist entry is added. Not covered by the gate: the row's three runs
and A's `create` (`--addendum-to`, `--card` unbuilt); the J1 build's
RED step runs them.

## 6. Residual (not this must-decide)

- **N-1 (consensus text §3, Minor).** "their exit 0 holds under every
  option, because F fills N's @2" is false under C (§1 above). It is in
  the must-decide text only; the fold should not carry it into the
  spec. The ratify's M-1 erratum to B stands and is consistent with
  this answer; its "§5c refuses it as under (C)" becomes, precisely,
  the "no given seed has its fingerprint" refusal (B) rather than the
  "no seed and no plate given" one (C).
- **N-2 (pre-existing, outside AT11).** §5c's one-card check line
  ("your check: `mr verify MR1_CARD --network <net> --seeds
  "THEIR_OWN_SEED" --keys THEIR_KIT_MK1_PLATES …`", head L16709-16716)
  is printed in a kit "whose seed fills a seat"; under B, `create
  --addendum-to N` (N given) seats Carol's F at A's @2, so her A kit
  prints that line with MR1_CARD = A alone and N's plates in `--keys`,
  and the run as printed meets AT10 ("give the parent card with
  `--card`"). J1 keeps today's check line unchanged (L21073 ties AT53
  to it). Whether an addendum's check line should carry `--card` for
  the parent, or be left out where AT53 covers it, is a J1 kit-notes
  question for the owner; it does not change this rule, under which
  the AT10 remedy is at least correct.
