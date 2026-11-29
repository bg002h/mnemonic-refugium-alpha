# J1 plan review r1 fold: the three STOPs and two observations (architect, Opus)

Branch `plan/fold-j1`, head `467f0093`; code base `53113fef` (`git diff
53113fef HEAD -- crates` is empty). Inputs: `plan-fold-j1-r1-fold.md`
§ "STOP — needs owner" and § "Observations for r2". Scratch worktrees
`scratch-j1-stops-opus{,-b}` under `/scratch/code/shibboleth/`, removed.

**Summary.** S1: a plan wording, no owner needed. S2: the spec decides it
(the letter rule and every fingerprint text follow *the card*). It needs one
`fps_on` bool in `run_numbered` and the D-AS5 mechanism the plan never wrote.
S3: extend, for a reason the fold report states wrongly. O1: **I** (low
reach), with a two-line fix and a debug assertion that pins it. O2: **I**,
which S3's condition closes. **No OWNER CHOICE.** One gap found on the way:
the spec's AT17 `<what>` list does not have Q6 = C's "the hot seat's new
child" (only the plan and TRACE have it). S3's spec edit adds it.

---

## S1. The `slot table (<source>)` line of a carried rows table

**Decision.** `<source>` = `the carried shape's rows`. It is a constant and
needs no spec edit.

**Why.** The spec does not define `<source>` (the only spec mention is
L26253: "slot table (the `--slots` rows file)", which is an example of naming a
file by its flag). A carried table has no file and no flag. The new text quotes
no value, so §7's public-value rule holds. It reads true for a base card's
shape and an addendum's shape alike, and AT8 already names the card on its own
line. A carried preset keeps today's `preset <name>`, which is true.

**Exact text.** `PLAN_build_fold-j1.md`, S-3 item 9, the `slots_of` bullet
(L4092-4096). FIND:

```
   - `create.rs` `slots_of` (:760) gains the arm `shapes::Slots::Rows(r) =>
     Ok((r.clone(), <source>, Vec::new())),` after the `Preset` arm. The
     `<source>` text (the `slot table (<source>): …` line `policy::table_lines`
     prints) is not decided by the spec or this plan: **stop and ask**
     (fold r1 STOP item 1) before writing it.
```

WITH:

```
   - `create.rs` `slots_of` (:760) gains, after the `Preset` arm:
     ```rust
             // A carried shape's rows (a carry-over successor): no file and no
             // flag names them (plan review r1 STOP 1).
             shapes::Slots::Rows(r) => Ok((r.clone(), "the carried shape's rows".to_owned(), Vec::new())),
     ```
     so `policy::table_lines` prints "slot table (the carried shape's rows):
     <S> slots" for it. The empty line list means `slots_lines` rewrites
     no refusal with a `--slots` line number (`create.rs:742-757`). A carried
     preset prints today's "slot table (preset <name>): …".
```

Row cell `fj1_succ_carry_over_makes_successor` (L4198): append to the
cell (no TRACE edit and no count change):

```
; the rows-table leg (plan review r1 STOP 1): NR = N's command with N.shapes's block 1 `slots none` replaced by `slots <abs path of NR.rows>`, NR.rows the one line `keep off`; SR = S's command with `--supersedes <NR's strings>`: exit 0; stdout holds "slot table (preset none): 1 slot" and "slot table (the carried shape's rows): 2 slots", and no "the `--slots` rows file"; SR's shape 1 `table()` equals NR's shape 1's (`SlotTable::Rows` of one row)
```

**Machine checks.** A scratch test ran today's `create` on NR (N's
command and flags, block 1 `slots r.txt` = `keep off`, testnet,
`--no-other-cards-on-these-paths --hot-cold-seed` + tip). Result: exit 0, with
"slot table (preset none): 1 slot" and "slot table (the `--slots` rows file):
2 slots", so the table is stored as Rows (`writer_table`'s `canonical_table`
maps only preset-equal rows to `Preset`, `rows.rs:445-475`). The row `off keep`
is refused ("slot 1: the order of paths changes"), so the leg uses `keep off`.
`slots_of` (`create.rs:760-769`) returns `(rows, source, lines)` and
`table_lines(ev, marks, &source)` (`policy.rs:273`). Every N fixture uses
`slots none`, so no existing row reaches the arm.

**Confidence.** High.

---

## S2. Later-card code reading `--no-fingerprints` instead of the card

**Decision.** In `run_numbered`, every read of the flag becomes a read of
the card: `fps_on = chain.map_or(!a.no_fingerprints, |ch| ch.fingerprints)`.
`upgrade`'s four flag reads stay. `chainrun`'s key read and the capacity
lever follow the card too. D-AS5 gets the mechanism it was missing
(`LetterInputs.chain_kept`). **This is not an owner choice.**

**Why.** The spec keys all of these to the card: §5c L15475-15481
says "**On a card without the Fingerprints TLV** … `create` … refuse every
seat whose letter no given seed and no `--word1` confirms … and the print …
adds 'on this card a wrong letter cannot be corrected at recovery'", and
§5d L21976-21979 says "an addendum and a carry-over successor write none,
whether or not `--no-fingerprints` is given". Reading the flag on AP without the flag gives,
on a card without fingerprints: "this card declares fingerprints: mint
every mk1 plate with its origin fingerprint" (`MINT_WITH_FINGERPRINT`),
`FP_COST`, `PASSPHRASE_PRICE` ("… except its fingerprints"), the 00000000
"the card will carry it" warning, no "cannot be corrected" suffix on
`--word1` seats, and a refusal ("cut") of a kit's fingerprint-less seat-key
line. The flag alone can't serve AT30 runs either. With the Fingerprints
TLV present, the lever names `--no-fingerprints`, which AT30 refuses, so the
printed remedy fails as printed. **D-AS5 gap:** under `fingerprints: false`, a kept seat (its
letter comes in through `seat_map = kept_letters`, no seed) hits
`LetterTypedUnconfirmed` (`seating.rs:5761-5779`). TRACE's AP-*with*-flag run
(exit 0) therefore fails under today's plan text, which names no mechanism.

**Exact text.**

(a) `PLAN_build_fold-j1.md`, A-4, a new item after item 11 (after L3398):

````
12. *The card's fingerprints in step 10* (plan review r1 STOP 2; spec §5c
    L15475-15481, §5d L21976-21979: a later card's Fingerprints TLV is its
    chain's, and every text and rule that depends on it reads the card).
    a. `run_numbered`, right after `let verb = …;` (:1735):
       ```rust
           // Whether the card this run writes carries the Fingerprints TLV: a
           // first card's and `upgrade`'s `--no-fingerprints`, a later card's
           // chain run (spec §5d: an addendum or a carry-over of a card without
           // the TLV writes none whatever the flag; AT30 refuses the flag after
           // a card with it).
           let fps_on = chain.as_ref().map_or(!a.no_fingerprints, |ch| ch.fingerprints);
       ```
    b. In `run_numbered`, at base lines :2050, :2580, :2730, :2786, :2819,
       :2838, :2896, :2980, :3030, :3192, :3360, :3422, :3489, :3694 and
       :3736, `!a.no_fingerprints` becomes `fps_on` and `a.no_fingerprints`
       becomes `!fps_on` (K.4's `kc.fingerprints = run.fingerprints` and
       `card_has_fps` then hold the same value; keep them). The reads at
       :1762, :2065, :2824 and :2913 are `upgrade`'s alone (`chain` is
       `None` there) and stay. Check: `grep -n 'a\.no_fingerprints'
       crates/mr-cli/src/create.rs` prints exactly 5 lines: `fps_on`'s
       definition and those four.
    c. :3192's arm becomes
       ```rust
               None => {
                   fps_on
                       && !root_mode
                       && chain.as_ref().is_none_or(|ch| {
                           ch.kind == chainrun::Kind::Room
                               && !ch.cards[0].card.card_seats().fingerprints.iter().any(Option::is_some)
                       })
               }
       ```
       (the capacity refusal names `--no-fingerprints` only where it runs:
       a first card, or a room successor of a card without the TLV; AT30
       refuses it after a card with one, and an addendum or carry-over
       follows its chain).
    d. `nofp_consequences`' `keyed` (:3705-3709) becomes
       ```rust
               let keyed = match (up, &chain) {
                   (Some(u), _) if u.md1.fully_keyed() => seedrun::Keyed::All,
                   (Some(u), _) if (0..letters.letters.len() as u8).any(|i| u.keyed(i)) => {
                       seedrun::Keyed::Some
                   }
                   (None, Some(ch)) if ch.pubkeys && (0..ch.m).all(|i| ch.used.contains(&i)) => {
                       seedrun::Keyed::All
                   }
                   (None, Some(ch)) if ch.pubkeys => seedrun::Keyed::Some,
                   _ => seedrun::Keyed::None,
               };
       ```
       (a later card of a chain with the Pubkeys TLV keys every seat its
       shapes use, spec §5d L21980-21983).
    e. D-AS5's mechanism. mr-codec `seating.rs`, `LetterInputs` gains after
       `skip_seat`:
       ```rust
           /// A chain run's kept seats (J1 plan D-AS5; plan review r1 STOP 2):
           /// the stored seats whose letter a card given to the run fixes. The
           /// typed-letter rule skips them: no "typed, not checked" line, no
           /// refusal, no consent. Empty on every other run.
           pub chain_kept: BTreeSet<u8>,
       ```
       its `Debug` gains `.field("chain_kept", &self.chain_kept)` after
       `skip_seat`. In `create_letters`, the typed-letter loop's head
       (`seating.rs:5722`) becomes
       ```rust
               if by_seed[i].is_some()
                   || skip(i)
                   || by_record[i]
                   || inputs.chain_kept.contains(&(i as u8))
               {
                   continue;
               }
       ```
       `corpus_m10a.rs:1864`'s literal gains `chain_kept: BTreeSet::new(),`.
       `create.rs`'s two literals (:2575, :2725) set
       `chain_kept: chain.as_ref().map_or_else(BTreeSet::new, |ch| (0..ch.m).filter(|&i| ch.kept_letters[usize::from(i)].is_some()).collect())`.
       A kept seat named in `--accept-typed-letter` is then taken
       silently (no "changes nothing" text exists for it). That is filed as a
       Minor, not decided here.
````

(b) A-2 item 6 (L3333), after the AT30 sentence, insert: "Then
`fingerprints` (A-3's field) is computed here, before step 8's key read." S-2
item 3 (L4015): append the same sentence with "S-2 item 7's field". A-2 item 7
(L3334), FIND `` (`create.rs:2048-2054`: `read_no_fingerprints(true, r)` under
`--no-fingerprints`, else `read_typed(r)`) ``, WITH `` (`read_no_fingerprints(true,
r)` when `fingerprints` is false, else `read_typed(r)`: the card's, plan review r1
STOP 2) ``. The FIND is unique: count 1.

(c) TRACE, edit R22's WITH (L13145). FIND ` R's with
`--no-fingerprints`: none | A | FJ1 |`, WITH:

```
 R's with `--no-fingerprints`: none; (plan review r1 STOP 2) A's two runs on NP print the same stdout, stderr and strings, and so do S's command on NP and S's with `--no-fingerprints` added (exit 0); each of these runs holds the line "the heir needs the passphrase of every seed that has one, and nothing on this card checks a passphrase: it carries no fingerprints" and no line beginning "this card declares fingerprints" | A | FJ1 |
```

The row cell (L4188) gains: "; the STOP 2 legs compare `stdout`,
`stderr` and the strings of the paired runs with `assert_eq!`".

**Machine checks.** In scratch at `53113fef`, (a)(b) were applied with `fps_on
= !a.no_fingerprints` (base has no `chain`), and (e) with `BTreeSet::new()`.
Results: `cargo build --locked --all-targets` exit 0; clippy 1.85.0 `-p
mr-codec -p mr-cli --all-targets -D warnings` clean; `cargo fmt --check`
clean after `cargo fmt`, which reflows :3422 and :3489 onto one line each; the
post-check grep printed exactly 5 lines (1736, 1763, 2066, 2827, 2916); `cargo
nextest run --locked --workspace` gave 3737 run, 3737 passed. Every
replacement is therefore a no-op on first cards and `upgrade`. (c) and (d)
were type-checked by reading only (`ChainRun.kind: Kind`, Copy+PartialEq;
`m: u8`; `used: BTreeSet<u8>`; `pubkeys: bool`; `cards[0].card.card_seats().fingerprints:
Vec<Option<Fingerprint>>`, `card.rs:769`; `is_none_or` is stable at 1.85, the
toolchain pin). The text placement is confirmed by reading:
`MINT_WITH_FINGERPRINT`, `FP_COST`, `PASSPHRASE_PRICE*` (`seedrun.rs:25-36`),
the lever text (`error.rs:4147`).

**Confidence.** High on (a), (b) and (e). High on (c). Medium-high on (d),
which is the same class and the same block, but reaching it needs a chain
without fingerprints that has a Pubkeys TLV.

---

## S3. AT17 `HotChild` beyond the seatless case (with O2)

**Decision.** Extend. A new step H item **4b** runs before AT80: `in_r`
and an empty AT16 free list → `at17_first(NoLetterFor::HotChild, <named
letters>)`. It applies whatever `p_seat`, `p_new`, `--hot-child` and source
are. It replaces step 5's seatless all-named branch and also covers O2. The
spec's AT17 `<what>` list gains the form.

**Why.** The fold report's premise is wrong in two places. **First**, the
search never prints "index 16 on …": `ReservedChildNoFreeLetter` comes only
from `bip85::first_free_from_16`, whose sole caller is `corpus_m10a.rs:541`.
The successor's search is `history::search_above` (`history.rs:647-674`). With
every letter taken it refuses with `HotChildExhaustedFloor` ("… try the other
length, … or give another cold seed as parent"); the floor is the
predecessor's own child, which H3 puts in `h.cards`. It refuses with
`HotChildNoFreeLetter` or `…ExhaustedAll` when there is no floor or the floor
is 15. **Second**, with the parent at a seat and no source, step 5's first
bullet prints AT80 H-K, "give `--hot-child <P>:<len>`, with seed <P> in
`--seeds`". Run as printed, that reaches the search, which refuses. Neither
remedy then runs: the other length has the same taken set, and another parent
is AT82 ParentKept or not fresh. The record route loops ("make child
<len>/<i+1> … as tried", `hotrecord.rs:619-627`) up to index 15. The run
refuses either way, so only the text changes. The settled "every printed
command must run" rule forces the change. Q6 = C's rationale ("no child … can
take a letter") holds for every parent. That makes this rule-forced, not an
owner choice.

**Exact text.**

(a) `PLAN_build_fold-j1.md`, step H (H4), insert between items 4 and 5
(after L4583):

```
4b. **AT17 for the new child** (Q6 = C, extended by plan review r1 STOP 3
   and O2): `in_r` and `i.free_list` empty (no letter is fresh: every
   letter A … P is named by a card given or given by the run's `--seeds`
   or `--word1`) → `at17_first(NoLetterFor::HotChild, &used)`, `used` the
   letters of `i.named`, ascending, each once; exit 1. It applies
   whatever `p_seat`, `p_new`, `hot_child` and `has_source` are: every one of
   those letters is taken for the new child (H5b's `chain_taken`, the new
   card's cold seats in `taken_letters`, `hotrun.rs:388-405`), so no child
   of any parent can take one, and AT80's H-K remedy, the child search's
   refusal and the record route's "give child … too, as tried" would each
   print a remedy that cannot run.
```

(b) Item 5's third bullet (L4588-4594). FIND:

```
   - `p_seat` None and (`hot_child` None or its letter is `P`): when every
     letter A … P is in `named` → `at17_first(NoLetterFor::HotChild, &used)`
     alone, `used` = every letter A to P (`(0..16).collect::<Vec<u8>>()`), in
     place of AT80 (Q6 = C, owner ruling 2026-10-15: no child of `<P>` can
     take a letter, H5b, so AT80's H-K half cannot run); else
     `at80_seatless(h, &hk, &hn, i.free_list)` (H-K with
```

WITH:

```
   - `p_seat` None and (`hot_child` None or its letter is `P`):
     `at80_seatless(h, &hk, &hn, i.free_list)` (item 4b has refused when
     no letter is fresh, so `i.free_list` is never empty here) (H-K with
```

(c) `SuccessorHotIn.free_list` doc (L4531-4534): "(item 4 or 5 then
refuses …" → "(item 4 or 4b then refuses with AT17's first sentence alone,
Q6 = C and plan review r1 STOP 3; …". Add the invariant: "`""`
exactly when A-2 step 8's `free` (`(0..16) − used −` the letters the run's
`--seeds` and `--word1` give) is empty, else `at16_list(&free)`". Edit R41's
`NoLetterFor::HotChild` doc (L13710-13712) becomes:

```
    /// "the hot seat's new child" (J1 plan Q6 = C, owner ruling 2026-10-15,
    /// and plan review r1 STOP 3: `--replace @\<h\>` and no letter is fresh,
    /// so no child of any parent can take a letter).
```

(d) The Q6 answer paragraph (L455-465), append: "Plan review r1 STOP 3
extends the refusal (step H item 4b) to every `--replace @<h>` run whose
AT16 list would be empty. That covers a parent kept at a seat (AT80 H-K's
remedy reaches the search, which then refuses), a source given (the search's
or the record route's refusal), and the run's own `--seeds`/`--word1` taking
the last fresh letter (review r1 O2)."

(e) Spec §5d *When no letter is fresh* (L21462-21465), plan-owned. FIND:

```
  while none is fresh (in place of AT15's second form, whose AT16 list
  would be empty); <list> the used letters, ascending, joined by ", "
  with "and" before the last. J2 adds AT17's way out with its page and
  the "for <what>" forms of its own rows.
```

WITH:

```
  while none is fresh (in place of AT15's second form, whose AT16 list
  would be empty), or "the hot seat's new child" when `--replace @<h>`
  is given and AT16's list would be empty (every letter is named by a
  card given or given by the run's `--seeds` or `--word1`), whatever
  seed is the hot parent and whatever source the run gives (in place of
  AT80 and of the child search's refusal: the search counts each of
  those letters as taken, *The hot seat on a successor*, so no child can
  take one; J1 plan Q6 = C, owner ruling 2026-10-15, and plan review r1
  STOP 3); <list> the used letters, ascending, joined by ", " with "and"
  before the last (for the hot seat's new child, the letters the cards
  given name). J2 adds AT17's way out with its page and the "for
  <what>" forms of its own rows.
```

(f) Edit R52's WITH (L13401). FIND `(no AT80 text) | P | FJ1 |`, WITH:

```
(no AT80 text); (plan review r1 STOP 3) the same command with `--hot-child E:24 --seeds "<E words>"` added (a source given): exit 1, stderr exactly the same one line (no "no free hot child" text) | P | FJ1 |
```

Row cell (L4820): append "; STOP 3 leg: `--hot-child E:24 --seeds
words('E', NO_SEAT)` added, the same exact stderr".

**Machine checks.** By grep: `ReservedChildNoFreeLetter` is raised only in
`bip85.rs:110`, and `first_free_from_16`'s only call is
`corpus_m10a.rs:541`. `plan_hot_child` → `search_above(…, f.floor)`
(`history.rs:1077`), whose texts are at `error.rs:1166-1197`. `floors_by`
raises the floor for every history card with a child of P (`history.rs:593-609`).
Spec edit (e), applied in scratch b: `python3 scripts/trace-quote-check.py`
gives 4042 rows, 0 new, 199 allowlisted, 0 stale, 0 unparsed. R52's quote
"with AT17's first sentence alone" still matches. R52's expected line is
unchanged (all 16 named ⇒ `used` = A … P). The parent-kept form has no row:
it would need a 16-letter chain over HN (four addenda). 4b's test reads only
`in_r` and `free_list`, and the R52 leg (no source) and the new leg (source)
pin both of its guards.

**Confidence.** High on the decision and the text. Medium-high on which
search refusal exactly fires (traced by reading, not run: the chain flags are
unbuilt).

---

## O1. The in-run evaluators' chain layout on an addendum

**Grade: I (real, low reach).** Evidence: today `run_numbered` builds `ev`
with `.with_chain(Σ S_k + room, 0)` and later shapes from base Σ
(`create.rs:2359-2373`). For an addendum, `room` = 16 by default
(`--room` is a clap conflict) and the base is 0. The card instead carries the
parent's S_total and σ_base (A-3, A-4 item 7). S-3 item 9's new block fixes
only the carry-over. The in-run layout feeds:
- `index_limit_epoch` = 2^28/S_total − 1, which feeds `epoch_exists`,
  `last_existing_epoch`, `guard::e_hi`, the set-end guard and the horizon
  scan lines.
- The chain index c in each member (`eval.rs:841`), and from it the BIP 388
  text `@i/<c;c+1>/*` (`render.rs:783-785`) that the Jade 512-character
  warning measures (`policy.rs:557-575`).

The card's own bytes, `md1_00` and the stubs come from the self-decoded card,
not from `ev`, so no wrong card is written. But a guardrail can fail open: an
addendum of a large-S_total parent with a tiny `--small-delta` misses the
set-end guard, because the in-run limit is later than the card's. The
likelihood test's condition (1), fails closed, therefore does not hold, so
the grade is not Minor. In an ordinary run nothing printed differs; the reach
is low.

**Decision.** S-3 item 9's S_total block (L4143-4156) is replaced, which
covers both kinds. A-4 gains a pointer. A debug assertion makes the layout
machine-checked on every row.

**Exact text.** S-3 item 9, FIND the block from `// S_total = Σ S_k + room;
shape k's chain base Σ_{j<k} S_j. A carry-over` through `};`, WITH:

```rust
    // S_total = Σ S_k + room; shape k's chain base Σ_{j<k} S_j. A later card
    // keeps its chain's layout (spec §3 *Shapes*, §5d): a carry-over
    // successor its predecessor's S_total, an addendum its parent's S_total
    // with its shapes from σ_base on (plan review r1 O1).
    let (s_total, base0) = match &chain {
        Some(ch) if ch.kind == chainrun::Kind::CarryOver => (ch.s_total, 0),
        Some(ch) if ch.kind == chainrun::Kind::Addendum => {
            let mr_codec::header::CardLink::Addendum { sigma_base, .. } = ch.link else {
                unreachable!("an addendum's ChainRun.link is CardLink::Addendum (A-3)")
            };
            (ch.s_total, u16::from(sigma_base))
        }
        _ => (
            u16::from(s_count) + built.iter().map(|b| u16::from(b.s_count)).sum::<u16>() + room,
            0,
        ),
    };
```

and the two lines after it: `.with_chain(s_total, 0);` → `.with_chain(s_total,
base0);`, and `let mut base = u16::from(s_count);` → `let mut base = base0 +
u16::from(s_count);`. The parenthesis after the block then reads: "(… this arm
leaves it unused; item 4's and A-4 item 7's header `room = s_total − Σ S_k` use
this `s_total`: the predecessor's or the parent's room left.)". A-4 gets a new
item 13: "*The in-run layout*: S-3 item 9's `(s_total, base0)` block
(plan review r1 O1); right after the self-decode `let c: Card = …` (:3219):

```rust
    // The in-run evaluators' chain layout is the card's (plan review r1
    // O1): S_total and each shape's chain base.
    debug_assert_eq!(ev.chain_layout(), c.evaluator().chain_layout());
    for (k, e) in more_evs.iter().enumerate() {
        debug_assert_eq!(
            Some(e.chain_layout()),
            c.shape(k + 1).ok().map(|s| s.evaluator().chain_layout())
        );
    }
```

Every FJ1 addendum and successor row then checks it (the test profile keeps
debug assertions)."

**Machine checks.** The `(s_total, base0)` match compiled in a standalone
1.85 stub that mirrors `Kind` and `CardLink` (both Copy+PartialEq,
`sigma_base: u8`). Output: addendum (18, base 2), carry-over (18, 0), room/first
(Σ+room, 0). The debug assertion, inserted at base `create.rs:3222`, compiled;
`ev` and `more_evs` are live there. It held across the full suite (3737
passed), so it is true for every first card and `upgrade` today. Clippy 1.85
and fmt are clean.

**Confidence.** High on the defect and the fix. Medium on the grade (I
rather than M rests on the fail-open set-end path, which needs three rare
choices).

---

## O2. AT80's seatless list when every fresh letter is the run's own

**Grade: I.** Evidence: the run's `--word1`/`--seeds` give the last fresh
letter to a replaced seat, which makes it a cold-seat letter, taken by
`taken_letters` (`hotrun.rs:388-405`). H5b adds the 15 named letters. So
AT80 seatless's H-K remedy ("give `--hot-child <P>:<len>`, with seed <P> in
`--seeds`") reaches a search with all 16 letters taken, which refuses. Its H-N
half says "make a new parent seed at a free letter (below)" above an empty
line. The run fails closed, but its printed remedy fails as printed, so the
likelihood test's condition (2) fails, and the grade is not Minor. The same
holds for the parent-kept form (AT80 H-K). It needs a 15-letter chain plus a
seed replacement onto the 16th letter, which is rare.

**Decision.** S3's item 4b closes it: its condition is the empty free list,
which counts run-given letters. `<list>` is the named letters (15 here),
which keeps AT17's "the cards of this set's chain have used <list>" true.
No separate text is needed.

**Machine checks.** Traced by reading: A-2 step 8's `free` excludes
run-given letters (L3334); `free_list` is `""` exactly then (L4531-4535).
No row covers it. The free list's run-letter exclusion is pinned by
`fj1_add_free_list_leaves_out_run_letters`, and 4b's text by R52's two
legs.

**Confidence.** High.

---

## Not covered / filed

- The parent-kept 4b path and O2 have no row of their own (above).
- A kept seat in `--accept-typed-letter` is taken silently (S2 e). File it
  as `deferred-minor`: the tool fails closed, and no printed command fails.
- S2 (c)'s lever has no row: an over-capacity addendum fixture is not worth
  a row.
