# J1 build plan: the r1 fold's three STOPs and two observations (architect, Fable)

Independent architect's answers to `plan-fold-j1-r1-fold.md` § "STOP — needs
owner" (S1, S2, S3) and § "Observations for r2" (O1, O2). Worktree
`/scratch/code/shibboleth/mr-plan-fold-j1`, head `467f0093`; code read at the
build base `53113fef` (the worktree's `crates/` are that code: `git diff
--stat 53113fef HEAD -- crates/` is empty). Plan = `design/PLAN_build_fold-j1.md`
(PLAN:n), spec = `design/SPEC_refugium_mr1.md` (SPEC:n), both at `467f0093`.
No audit beyond these five items.

Summary: **S1 none** (an undecided cosmetic text; decided here, no owner
choice). **S2 Important** (a later card of a chain without the Fingerprints
TLV, run without `--no-fingerprints`, describes a Fingerprints TLV it does not
write and asks the wrong consents; the fix also exposes that decision D-AS5
has no mechanism). **S3 Important** and **O2 Important**, one cause and one
fix: AT80's printed remedy fails as printed whenever no letter is left for
the new child, whatever seat the hot parent fills; the fold's Q6 = C check
is generalised to that condition. **O1 Minor** (the in-run evaluators' chain
layout on an addendum is the wrong one; nothing printed today differs
except under two unusual conditions; three-line fix supplied, deferrable).
Every text below runs or compiles only where it says so; the rest is
code-read.

---

## S1. The `slot table (<source>)` line of a carried rows table

**Decision.** `<source>` = `carried rows`: the line reads
`slot table (carried rows): <S_k> slot(s)`. A carried preset keeps today's
`slot table (preset <name>): …`. Plan-owned; not an owner choice.

**Why.** The text names where the rows came from, in the register of today's
two forms ("the `--slots` rows file", "preset classic"); a carried preset's
table *is* that preset, so its line stays. No spec sentence, TRACE row or kit
text holds this line (greps below); the only snapshots that hold it normalise
it to `slot table (…)` (`m13a_fold_r5.rs:319-321`). The `Rows` variant carries
rows only, so this needs no plumbing (a digest form, "rows carried from card
<d>", would need `Slots::Rows { rows, from }` for a line nobody reads back).

**Exact text.** PLAN:4091-4096 (S-3 item 9, second bullet), replace the
bullet:

```markdown
   - `create.rs` `slots_of` (:760) gains the arm
     `shapes::Slots::Rows(r) => Ok((r.clone(), "carried rows".to_owned(), Vec::new())),`
     after the `Preset` arm, so a carried rows table's line reads
     `slot table (carried rows): <S_k> slot(s)` and a carried preset's keeps
     today's `slot table (preset <name>): …` (fold r1 STOP item 1, decided
     2026-10-15: the line names the rows' source, as "the `--slots` rows
     file" and "preset classic" do; no spec sentence, TRACE row or kit text
     holds the line, and `m13a_fold_r5` normalises it to `slot table (…)`).
```

Row leg, PLAN:4155-4158 (`fj1_succ_carry_over_makes_successor`'s cell),
append: "and that stdout holds, per shape k in order, one line
`slot table (<src>): <S_k> slot(s)` with `<src>` = `preset <name>` when the
chain card's shape `carried[k]` has `SlotTable::Preset`, else `carried rows`
(read from the decoded chain card; the fixtures' tables are presets, so the
`carried rows` form is pinned only if a fixture carries a rows table — none
need be added)."

**Machine checks run.** `grep -rn 'slot table (' design/SPEC_refugium_mr1.md
design/TRACE_mr_v0_1.md crates/mr-codec/src/kits.rs`: no hit holds the
printed line (the spec's and TRACE's hits are the capacity lever "the slot
table (fewer rows …)"). `grep -rn 'slot table (' crates/mr-cli/tests`: the two
forms asserted at `m13a_create_guard.rs:413,419`, the normaliser at
`m13a_fold_r5.rs:319`. `table_lines` (`policy.rs:273`) has two callers,
`create.rs:3618, :3663`. PLAN: `grep -n 'slot table' design/PLAN_build_fold-j1.md`
hits only STOP 1's bullet and `carried_spec`'s doc.

**Confidence.** High.

---

## S2. `a.no_fingerprints` readers on a later card

**Grade: Important**, one cause. Evidence (code at `53113fef`): on an
addendum or carry-over of a card without the Fingerprints TLV, run without
`--no-fingerprints` (the spec's normal case: SPEC:21975-21978 "write none,
whether or not `--no-fingerprints` is given"), `run_numbered` writes no TLV
(A-4 item 7, `chain.fingerprints`) yet every text below says it does:

1. `LetterInputs.fingerprints: !a.no_fingerprints` (:2580, :2730) → in
   `seating.rs` the typed-letter line for a new seat lacks "; on this card a
   wrong letter cannot be corrected at recovery" (:5761-5781), and
   `--accept-typed-letter @<j>` on it prints "this card carries fingerprints,
   so a wrong letter of seat @<j> can be corrected at recovery; the flag
   changes nothing" (:5805-5813) — false of the card. A claim about what the
   card does, and the §7 `create` consent texts for a card without
   fingerprints never print: Important.
2. `printed_fps`/`card_fps` (:2819 arm `_ if a.no_fingerprints => None` not
   taken) → the role table and `mk encode --origin-fingerprint` lines (:3489)
   and the `00000000` warnings (:2786, :2838) describe a TLV the card lacks.
3. The passphrase line (:3736) prints `PASSPHRASE_PRICE` ("the card checks
   it") where the card checks none (`PASSPHRASE_PRICE_NO_FP`, errata E51).
4. The closing `--no-fingerprints` consequence lines (:3694) do not print on
   a card that has exactly those consequences.
5. The capacity lever (:3192) offers `--no-fingerprints` as a byte saver on a
   card that writes none.
6. The key read (:2050, and A-2 step 8's "today's expression", PLAN:3334):
   `read_typed` refuses the chain's own seat-key lines, which carry no
   fingerprint, with `FAULT_CUT` (`seatkey.rs:186`). Minor alone: that text's
   own remedy, "give such a line … to `create` or `upgrade` with
   `--no-fingerprints`", runs as printed here (AT30 refuses the flag only
   when the followed card carries the TLV, SPEC:21972-21975).

**Latent, exposed by the fix.** D-AS5 (PLAN:4250, "the typed-letter rule
applies to new or changed seats only; fixture AP needs no
`--accept-typed-letter`") has no mechanism anywhere in the plan
(`grep -n 'D-AS5\|typed-letter rule' design/PLAN_build_fold-j1.md`: the
decision line and A-4 item 2's sentence only). AP on NP passes today's plan
only because `fingerprints: true` routes kept seat @0 (letter B from the
card, key given, no seed) past `seating.rs:5761` (`if !inputs.fingerprints ||
zero_seat`). With the card's own decision (`false`), seat @0 hits
`LetterTypedUnconfirmed` (error.rs:2441-2445) and row
`fj1_later_card_after_card_without_fingerprints` ("A's command on NP … exit
0") fails. So the fix carries D-AS5's mechanism (item (e) below).

**Decision.** One binding at the top of `run_numbered`, every read in
`run_numbered` reads it, the prelude's key read reads `chain.fingerprints`,
and `LetterInputs` learns which seats a card given fixes.

**Exact text.**

(a) PLAN:3592-3600 (the `run_numbered` signature block), after
`let mut chain = chain;` add:

```rust
    // The card's own Fingerprints decision (spec §5d L21972-21979): a later
    // card follows the card it follows (an addendum or carry-over of a card
    // without the TLV writes none, `--no-fingerprints` given or not; a room
    // successor and a first card follow the flag). Every read below is of
    // this value, never of `a.no_fingerprints` (plan review r1 s9-10 I-2,
    // fold r1 STOP item 2).
    let fingerprints = chain.as_ref().map_or(!a.no_fingerprints, |ch| ch.fingerprints);
```

(b) New paragraph after that block (prose rule for the implementer): "Every
read of `a.no_fingerprints` in `run_numbered` (19 at `53113fef`: :1762,
:2050, :2065, :2580, :2730, :2786, :2819, :2824, :2838, :2896, :2913, :2980,
:3030, :3192, :3360, :3422, :3489, :3694, :3736) becomes a read of
`fingerprints`: `a.no_fingerprints` → `!fingerprints`, `!a.no_fingerprints`
→ `fingerprints` (so :2819 reads `_ if !fingerprints => None`, :3360 reads
`kc.fingerprints = fingerprints;`, :3192 reads `None => fingerprints &&
!root_mode`). `chainrun`'s own two reads (AT30, A-2 step 7 and S-2 item 3; a
room successor's `fingerprints` field, S-2 item 7) keep `a.no_fingerprints`.
Gate: `grep -c 'a\.no_fingerprints' crates/mr-cli/src/create.rs` prints `0`.
On a run with `chain` None the value is `!a.no_fingerprints` exactly, so a
first card's and `upgrade`'s runs are unchanged (`fj1_first_card_bytes_unchanged`,
`fj1_first_card_outputs_gain_only_j1_lines`)."

(c) PLAN:3334 (A-2 step 8), replace "Read the keys once with today's
expression (`create.rs:2048-2054`: `read_no_fingerprints(true, r)` under
`--no-fingerprints`, else `read_typed(r)`)" with: "Read the keys once by the
card's own Fingerprints decision, `chain.fingerprints` (set at step 7; fold
r1 STOP item 2): `a.keys.read_no_fingerprints(true, r)` when it is false,
else `a.keys.read_typed(r)` (today's two `create` arms, `create.rs:2048-2054`,
with the chain's decision in place of `a.no_fingerprints`: a seat-key line of
a card without the TLV, which carries no fingerprint, is then taken with
`00000000` as on a `--no-fingerprints` run, never refused as cut,
`seatkey.rs:186`)". S-2 step 8a ("as A-2 step 8") inherits it.

(d) PLAN:6503-6507 (K.4), delete the five lines from `// A later card writes
the Fingerprints TLV only when its chain run` to the closing `}` (the :3360
site now reads `fingerprints`). PLAN:6509-6522: replace "The last three lines
set `kc.fingerprints` … (plan review r1 s9-10 I-2)." with "`kc.fingerprints`
(:3360) reads `fingerprints` by (b), so the kits read the card." and the
`needs_consent` block with:

```rust
    let needs_consent = |i: u8| {
        !fingerprints || (card_fps[usize::from(i)] == Some(zero) && !up.is_some_and(|u| u.keyed(i)))
    };
```

(`card_fps` is all `None` when `!fingerprints` by (b), so the first clause
decides there.)

(e) D-AS5's mechanism (new paragraph in A-4 item 2, after "The typed-letter
rule applies to the new seats only …", and a new codec edit in step X's
seating edits):

- `crates/mr-codec/src/seating.rs`, `pub struct LetterInputs` (:5180), after
  `skip_seat`:
  ```rust
      /// The stored seats whose letter a card given to the run fixes (a chain
      /// run's kept seats, spec §5d; J1 plan D-AS5): their letter is the
      /// card's, not typed, so no typed-letter check, line or consent applies
      /// to them. Empty on a first card's and `upgrade`'s runs.
      pub card_given: BTreeSet<u8>,
  ```
  and the `Debug` impl (:5220-5232) gains `.field("card_given", &self.card_given)`.
- `create_letters`, the loop head at :5718, becomes
  `if by_seed[i].is_some() || skip(i) || by_record[i] || inputs.card_given.contains(&(i as u8)) { continue; }`.
- The `--accept-typed-letter` warnings loop (:5797), a first arm before
  `if let Some(si) = by_seed[u]`:
  ```rust
          if inputs.card_given.contains(&i) {
              warnings.push(format!(
                  "`--accept-typed-letter @{j}`: seat @{j} keeps its letter from the cards given; the flag changes nothing"
              ));
          } else if let Some(si) = by_seed[u] {
  ```
- `create.rs`, both `LetterInputs` literals (:2580, :2730):
  `card_given: chain.as_ref().map_or_else(BTreeSet::new, |ch| ch.kept_letters.iter().enumerate().filter_map(|(i, l)| l.map(|_| i as u8)).collect()),`
  (`kept_letters[i]` is `Some` exactly for a kept seat: A-3, S-2 item 7; a
  privacy replacement is `None`, so its letter is checked as today). Every
  other literal (`grep -rn 'LetterInputs {' crates/`) adds
  `card_given: BTreeSet::new(),`.

(f) Row legs, PLAN:4188 (`fj1_later_card_after_card_without_fingerprints`'s
cell) and the TRACE text PLAN:13145 (R22's WITH), append: "; A's command on
NP with `--accept-typed-letter @3`: exit 0, stdout holds "; on this card a
wrong letter cannot be corrected at recovery" (seat @3's typed-letter line)
and `seedrun::PASSPHRASE_PRICE_NO_FP`, stderr holds "`--accept-typed-letter
@3`: seat @3's letter is given by `--word1 @3`; the flag changes nothing" and
no line holding "this card carries fingerprints"; A's command on NP with
`--accept-typed-letter @0`: exit 0, stderr holds "`--accept-typed-letter
@0`: seat @0 keeps its letter from the cards given; the flag changes
nothing"". Counts unchanged (legs of an existing row). Add a decision line
after D-AS12: "D-AS13 `run_numbered` reads one `fingerprints` value (the
chain's, else `!a.no_fingerprints`); kept seats are `LetterInputs.card_given`
(D-AS5's mechanism)".

**Machine checks run.** `grep -n no_fingerprints crates/mr-cli/src/create.rs`
(the 19 reads above; :214 is the field). `seating.rs` reads: :5686-5700,
:5715, :5754-5781, :5805-5821, :5847. `FAULT_CUT` text `seatkey.rs:186`; the
`as_record` fallback :143-153. `read_no_fingerprints`/`read_typed`
`seat.rs:236-252`. SPEC:21965-21979 (AT30 and the chain-wide rule). Fixtures
`np()` PLAN:12381-12390 (`--accept-typed-letter @0 @1 @2`, which the X-2 fold
measured as needed on a `--no-fingerprints` card, PLAN:8346), `a_args`
PLAN:12410-12428 (`--word1 @3=…`, `--keys @0=B0r0 @3=G3r0`, no `--seeds`).
`fn run_numbered(` begins at :1728, so :1762 is inside it. Nothing compiled
(the snippets mirror the compiled `card_has_fps` form and the `s_total`
match; `card_given` is a plain `BTreeSet<u8>` field); no chain run exists at
the base to probe.

**Confidence.** High on the defect and the one-variable fix; medium-high on
(e) being the whole of D-AS5's mechanism (the unused-parent-seat entries of
A-4 item 2 are the plan's open "stop and ask" and are not changed here).

---

## S3. AT17's hot-child form beyond the seatless case

**Grade: Important.** With every letter named by the chain's cards and the
hot parent at a seat, `--replace @<h>` without `--hot-child` prints AT80's
parent-kept form (PLAN:4585-4586 `at80_parent_kept`) whose H-K remedy
("give `--hot-child <P>:<len>` … with seed <P> in `--seeds`") fails as
printed: the rerun's child search has all sixteen letters taken (H5b's
`chain_taken` + `taken_letters`, `hotrun.rs:388`) and `bip85.rs:116-118`
refuses at once with "no child of seed <P> from index 16 on has a free
letter (16 of the 16 letters are taken, the parent's own included)"
(`error.rs:1108-1110`, surfaced by `guard_failure`'s `_ => Failure::from(e)`,
`hotrun.rs:177`, no remedy). One unusual condition (a chain that used every
letter); a printed remedy that fails stays Important by RULES' likelihood
test. The spec decides neither this case nor, in fact, Q6 = C's text:
`grep -n "the hot seat's new child" design/SPEC_refugium_mr1.md` is empty —
SPEC:21455-21466 lists `<what>` as "seat @<i>" and "the hot seat's new parent
seed" only, so the fold's R52 row quotes a phrase the spec has but names a
form it lacks. Plan-owned spec edit below supplies both.

**Decision.** AT17 for the hot seat's new child fires whenever `--replace
@<h>` is given, `--hot-child` is absent or names <P>, and no letter is left
for a new child — whatever seat the hot parent fills and whether a source is
given — in place of AT80 and before the child search. The condition is
`free_list.is_empty()` (step 8's `free = (0..16) − used − the run's
`--seeds`/`--word1` letters`, PLAN:3334): it is empty exactly when every
letter is named by a card given or given by this run, which is the child
search's taken set (chain-named letters by H5b; the new card's cold seats and
entries, all of which are kept letters or the run's own, by `taken_letters`).
`<list>` is every letter A to P in this form (the card being made is a card
of the chain). O2 is the same condition and is folded by the same edit.

**Exact text.**

(a) SPEC:21460-21463 (plan-owned, the *When no letter is fresh* bullet),
replace

```markdown
  letter), or "the hot seat's new parent seed" when `--replace @<h>` is
  given, the hot parent fills no seat and `--hot-child` names a letter
  while none is fresh (in place of AT15's second form, whose AT16 list
  would be empty); <list> the used letters, ascending, joined by ", "
```

with

```markdown
  letter), "the hot seat's new parent seed" when `--replace @<h>` is
  given, the hot parent fills no seat and `--hot-child` names a letter
  while none is fresh (in place of AT15's second form, whose AT16 list
  would be empty), or "the hot seat's new child" when `--replace @<h>`
  is given, `--hot-child` is absent or names <P>, and no letter is left
  for a new child, every letter being named by a card given to the run
  or given by this run's `--seeds` or `--word1` (J1 plan Q6 = C, owner
  ruling 2026-10-15; fold r1 STOP item 3), whatever seat the hot parent
  fills and whether a source is given, in place of AT80 (its H-K remedy
  would run the child search against sixteen taken letters) and of the
  child search's own refusal, <list> then every letter A to P; <list>
  otherwise the used letters, ascending, joined by ", "
```

(b) PLAN:4584-4597, step H item 5: delete the seatless branch's first six
lines (from "`p_seat` None and (`hot_child` None or its letter is `P`): when
every" to "`at80_seatless(h, &hk, &hn, i.free_list)` (H-K with") and write
the branch as

```markdown
   - `p_seat` None and (`hot_child` None or its letter is `P`) →
     `at80_seatless(h, &hk, &hn, i.free_list)` (H-K with
```

and insert, between items 4 and 5:

```markdown
4b. **AT17 for the hot seat's new child** (`in_r`, `hot_child` None or its
   letter `P`, and `i.free_list.is_empty()`; whatever `p_seat`, `p_new` and
   `has_source`) → `at17_first(NoLetterFor::HotChild, &(0..16).collect::<Vec<u8>>())`
   alone, exit 1 (Q6 = C, owner ruling 2026-10-15, extended at fold r1 STOP
   item 3: `free_list` is empty exactly when every letter is named by a card
   given or given by this run's `--seeds`/`--word1`, so with H5b and today's
   `taken_letters` the child search would find all sixteen taken; AT80's
   H-K remedy and today's "no child of seed <P> from index 16 on has a free
   letter" refusal are then never reached on a successor). Item 5 runs only
   when 4b does not fire.
```

(c) PLAN:4531-4534 (`free_list`'s doc), replace with

```rust
    /// AT16's list form for this run (step A's function, filled); empty
    /// when no letter is left for a new parent or child: every letter is
    /// named by a card given or given by this run's `--seeds`/`--word1`
    /// (item 4b then refuses with AT17's first sentence alone, Q6 = C and
    /// fold r1 STOP item 3; `at16_list(&[])` is never printed, the chain
    /// run passes "").
```

(d) PLAN:457-465 (Q6's answer), append: "Extended (fold r1 STOP item 3,
2026-10-15): the same refusal whenever no letter is left for the new child
(`free_list` empty, step H item 4b), whatever seat the hot parent fills and
whether a source is given; it also covers the run that takes the last fresh
letter for a replaced cold seat (r1 fold observation 2), where AT80 seatless
would otherwise end in an empty AT16 line and its H-K remedy would fail in
the child search. The spec bullet *When no letter is fresh* gains the form
(plan-owned edit)."

(e) New row. §4.3 after PLAN:1063:
`| `fj1_hot_at17_new_child_seated_parent` | `fj1_hot.rs` | H |`.
Step H's table after PLAN:4820:

```markdown
| fj1_hot_at17_new_child_seated_parent | fj1_hot.rs | (fold r1 STOP item 3; r1 fold observation 2) The chain over HN as `fj1_hot_no_free_letter_for_new_parent`'s over HS: the 12 ascending letters HN does not name (HN names B, D and J, X0's letter: A, C, E, F, G, H, I, K, L, M, N, O) go to seats @3 … @14 in three addenda by A's helper with HN as its base; P stays unnamed. Run 1: `<HN base> --card <A1> --card <A2> --card <A3> --replace @1 --replace @2 --word1 @1=<P's word 1> --keys @0=B0r0 @1=P1r1`, roles `HN_ROLES` (the run refuses at step 9, before keys and roles): exit 1, stderr exactly the one `mr:` line `at17_first(NoLetterFor::HotChild, &(0..16).collect::<Vec<u8>>())` (no AT80 text: the hot parent B fills seat @0, and P, the last fresh letter, is this run's). Run 2: run 1 + `--hot-child B:24 --seeds "<B words>"`: the same stderr exactly (no "index 16 on" text). | `hn()`, A's addenda helper, `word1('P', 1)`, `key('P', 1, 1)`, `words('B', …)` |
```

(`key('P', 1, 1)`: the replaced seat's round is 1 + HN's round 0, S-2 item
4h. Expected text as R52's row with the same list A … P.)

(f) New edit R58 (TRACE, insert-after R52's inserted row):

```markdown
| §5d | L21463 | "whatever seat the hot parent fills and whether a source is given" | (fold r1 STOP item 3; r1 fold observation 2) the chain over HN of `fj1_hot_at17_new_child_seated_parent` (HN, three addenda naming the twelve letters HN does not name, P unnamed); `--supersedes HN --card <A1> --card <A2> --card <A3> --replace @1 --replace @2 --word1 @1=<P's word 1> --keys @0=B0r0 @1=P1r1`, HN's roles: exit 1, stderr exactly "mr: no letter is free for the hot seat's new child: a set has 16 letters (A to P), and the cards of this set's chain have used A, B, C, D, E, F, G, H, I, J, K, L, M, N, O and P, retired seats included; a used letter stays used while its plates are kept." (no AT80 text); the same command with `--hot-child B:24 --seeds "<B words>"`: the same stderr exactly (not the "index 16 on" refusal) | P | FJ1 | fj1_hot_at17_new_child_seated_parent | |
```

Counts: FJ1 rows 193 → 194, TRACE Total 3247 → 3248, §4.2 H 22 → 23, edit
blocks R 57 → 58; every site printing these (`grep -n '\b193\b\|3247\|H 22\b'
design/PLAN_build_fold-j1.md`, step 11's `10 193` and `193 passed`) moves
with them. The quote-check finds the new quote once the spec edit lands
(same PR; 0 new, allowlist unchanged).

**Machine checks run.** `bip85.rs:95-128` (`used.len() >= 16` refuses at
once; `taken` is `inp`'s `taken_letters`, `hotrun.rs:455-460`);
`guard_failure` `hotrun.rs:167-177`; `error.rs:1104-1115`; `at80_seatless`
PLAN:14172-14188 (`\n{free_list}` ending); `successor_hot` items 0-6
PLAN:4557-4600; SPEC:20770-20776 (the child search counts every named letter),
SPEC:20875-20905 (AT80's forms), SPEC:21440-21466 (AT16's run-letter rule,
AT17's forms), SPEC:21945-21952 (step 9's order: AT17 at AT15's place,
before AT80). HN's hot child `B:24`, seat map `B,D,hot` (PLAN:12603-12625);
X0 = J, measured at the r1 fold. Not run: no `--supersedes` exists at the
base.

**Residual (Minor, not folded).** `free_list` also leaves out a `--seeds`
letter that fills no seat (SPEC:21450-21453), which `taken_letters` does not
hold; a run giving such a seed while every other letter is named refuses
with AT17 although the search would have taken that letter. Fails closed
(exit 1, the right text but for one letter), needs a seed given that seats
nothing plus fifteen named letters: Minor; FOLLOWUPS `deferred-minor`.

**Confidence.** High on the grade and the condition; high on the texts
(the expected string is R52's, letter for letter).

---

## O1. The in-run evaluators' chain layout on an addendum

**Grade: Minor** (real, deferrable). `create.rs:2360-2373` builds `ev` with
`with_chain(Σ S_k + room, 0)`, `room` = 16 on any `create` (:2325), and
`more_evs` with bases from 0; an addendum's layout is the parent's S_total
and `σ_base + Σ_{j<k} S_j` (SPEC:20385-20388). What reads the layout in
`create` (`grep -n 'chain_slots\|chain_base' eval.rs`: `index_limit_epoch`
:765 and `member`'s `chain` :841): `index_limit_epoch` bounds
`epoch_exists`, `last_existing_epoch`, `try_first_receivable_epoch`,
`set_last_valid_epoch` → `guard::e_hi` (:2283), so every horizon line, scan
line, scan cost, sweep cap and the Jade per-member pass (`signer_prints`,
`policy.rs:552-560`) run on it; `Member.chain` reaches `create` only through
`render::bip388_policy` in `signer_prints` (the policy text's digit count),
and `kits.rs` reads no `.chain` and no index limit (grep empty). The limit is
⌊2²⁸/S_total⌋ − 1 ≥ 1,048,575, so a printed value differs only when e_hi
exceeds it under one layout and not the other: an epoch of about one block
(or ≤ 933 s) *and* S_total ≥ 165. Two unusual conditions, no wrong card, no
printed command fails: Minor. Worth fixing with the carry-over arm the fold
already added (same class), but RULES say minors go to FOLLOWUPS; the text
is ready either way.

**Exact text** (if folded; else the FOLLOWUPS line quotes it). PLAN:4147-4152
(S-3 item 9's `s_total` block) becomes, with the two `with_chain` lines
that follow it (:2362-:2373):

```rust
        // S_total = Σ S_k + room; shape k's chain base Σ_{j<k} S_j. A carry-over
        // successor keeps its predecessor's S_total (spec §5d *Two kinds*); an
        // addendum keeps its parent's S_total and starts at σ_base (spec §5d:
        // "σ = σ_base + Σ_{j<k} S_j + s and S_total the parent's").
        let (s_total, sigma_base) = match &chain {
            Some(ch) if ch.kind == chainrun::Kind::CarryOver => (ch.s_total, 0u16),
            Some(ch) if ch.kind == chainrun::Kind::Addendum => (
                ch.s_total,
                match &ch.link {
                    mr_codec::header::CardLink::Addendum { sigma_base, .. } => u16::from(*sigma_base),
                    _ => 0,
                },
            ),
            _ => (
                u16::from(s_count) + built.iter().map(|b| u16::from(b.s_count)).sum::<u16>() + room,
                0u16,
            ),
        };
        let ev = Evaluator::from_walk(walk.clone(), axis, expanded)
            .map_err(|e| at_line(Failure::from(e)))?
            .with_chain(s_total, sigma_base);
        let mut more_evs: Vec<Evaluator> = Vec::with_capacity(more.len());
        let mut base = sigma_base + u16::from(s_count);
```

(the loop that follows is unchanged). A-4 item 7's `room = s_total − Σ S_k of
the new card` then reads this `s_total`; write it `chain.s_total` there to
remove the ambiguity. Not compiled (the match mirrors the compiled
carry-over arm; `CardLink::Addendum { sigma_base, .. }` is A-3's variant).
Row: `fj1_add_horizon_and_s_total` asserts, on A, that `ev.chain_layout()` of
each shape equals `(parent S_total, σ_base + Σ_{j<k} S_j)` — only if the test
can reach the evaluator; else none (nothing printed differs on the fixtures).

**Machine checks run.** `eval.rs:760-845` (`index_limit_epoch`, `with_chain`,
`chain_layout`, `member`); `grep -n 'more_evs\|&ev\b\|ev\.' create.rs` (the
reader list); `grep -rn '\.chain\b'` over `crates/*/src` (consumers:
`render.rs`, `describe.rs:653` `member_lines` — not called by `create`,
`address.rs`, `corpus_m3.rs`); `kits.rs` greps for `e_hi`, `index_limit`,
`member(`: empty. `MARGIN`/horizon arithmetic: 31 y × 52,560 blocks/y =
1,629,360 > 1,048,575 only at delta ≈ 1 block.

**Confidence.** High on the grade; medium on the snippet's field access
(`ch.link`'s variant is from A-3's prose).

---

## O2. AT80's seatless list when every fresh letter is the run's own

**Grade: Important**, folded by S3's edit (one condition, one site). With
fifteen letters named by the cards given, a seatless hot parent, and this
run's `--replace` of a cold seat taking the sixteenth letter, `free` is empty
(PLAN:3334's rule) and today's plan prints `at80_seatless(h, &hk, &hn, "")`
(PLAN:4593), which ends in an empty line (PLAN:14181-14188, `\n{free_list}`),
and whose H-K remedy fails as printed: the rerun's search holds the fifteen
chain letters (H5b) plus the new cold seat's letter (`taken_letters`,
`hotrun.rs:388`) = sixteen, `bip85.rs:116`. Three conditions, but a printed
remedy that fails stays Important. Under item 4b (S3) both runs refuse with
AT17's new-child form before AT80 prints; the row
`fj1_hot_at17_new_child_seated_parent` is this scenario with the parent at a
seat; a seatless twin needs no row (the condition does not read `p_seat`).

**Machine checks run.** As S3's, plus PLAN:4593 and :14181-14188.

**Confidence.** High.

---

## What the fold author needs (one list)

1. S1: PLAN:4091-4096 bullet (text above); row leg PLAN:4155-4158.
2. S2: (a) binding at PLAN:3592-3600; (b) the 19-site rule and grep gate;
   (c) PLAN:3334; (d) PLAN:6503-6522; (e) `LetterInputs.card_given` + two
   `seating.rs` edits + the two `create.rs` literals; (f) legs on
   `fj1_later_card_after_card_without_fingerprints`; D-AS13.
3. S3 + O2: (a) SPEC:21460-21463; (b) step H item 4b and item 5's branch;
   (c) `free_list` doc; (d) Q6's paragraph; (e) row + §4.3 line; (f) edit
   R58; counts 194 / 3248 / H 23 / R 58.
4. O1: FOLLOWUPS `deferred-minor` quoting the snippet, or fold it beside
   the carry-over arm.

No OWNER CHOICE is marked: S1 is cosmetic and snapshot-normalised; S2's
decision is the spec's (SPEC:21975-21979); S3/O2 extend a ruling the owner
made on the same question (Q6 = C) to the condition that makes it hold.
