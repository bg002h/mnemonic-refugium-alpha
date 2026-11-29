r1 s3: 0C/0I/2M/1N

# Whole-diff review, fold J2 build, r1, slice s3 (later cards with a root)

Scope: steps A (fd3a555b) and N (4da00fef): `crates/mr-cli/src/create/chainrun.rs`
(`addendum()` step 7, `Step7`, `step7_letters`, `successor()`'s AT22, AT29,
H0 hoist and AT80 deferral, `at22_text`, `chain_strings`), and N's edits to
`create.rs` (T5 with chain cards, the deferred AT80, `chain_strings` into
T20 and the heir plate check), `hotrun.rs` (`at80_parent_replaced_of`),
`rootrun.rs` (`t5`, `prints_words`, `checklist_lines`), `guard.rs`
(`lines_on_chain`). Spec: §5e *Roots on a later card*, *The new-root form*,
*AT21*, *AT22*, *AT29*, *No room*, *What `create` checks: the J2 steps*;
§7 *Root mode: order of the run*.

Method: read both diffs in full and the code they call; probes run as
`#[test]`s in a detached worktree at e3cfae17 (removed); outputs in
`/scratch/code/shibboleth/mr-fold-j2-build/target/review-s3/` (`p*.txt`,
`p*.args`, `mutations.txt`, `mut.sh`). Nothing in the build worktree was
edited but this file.

## Verdict

The slice implements the spec faithfully. No run reached prints a wrong
card, seat, seat binding or address, and every printed command shape I ran
works as printed. Two Minors are test gaps (behaviour correct at head, no
row pins it). One Nit on refusal order, where the spec is ambiguous.

## 1. Create-input table (printed commands against clap, and run)

Every flag below exists in `target/debug/mr <verb> --help`: `create`
`--addendum-to --supersedes --card --no-other-addenda --network
--root-letters --room --root --root-first-card --seat-map --replace --keys
--word1 --hot-child --first-hot-child --shapes --seeds --role
--hot-cold-seed`; `verify` `--network --set-id --seeds --keys --card`;
`child` `--network --letters --check`.

| Printed command | Run by | Result |
|---|---|---|
| AT21 (1) `mr create --addendum-to … --root-letters …` | row `fj2_at21_option1_runs` | exit 0 (gate) |
| AT21 (2), `@<h>` in <R> (H-S, new-root source line) | row `fj2_at21_hot_parent_root_made` | exit 1 consent, then 0 |
| AT21 (2), *Hot seat not in <seats>* (H-R; no row, r2 M4) | probe P1: RHK's addendum, `--root-letters B`, heir @3 | AT21 gives map `D,C,hot,E`, `--replace @0`, `--hot-child C:24`, AT18's hot line then ". " before "make the new root with letters D and E". Filled (root {D,E}, `--keys @1=C1r1`, `--seeds` C as the hot line says): exit 1 with the `--hot-cold-seed` refusal the clause foretells, then exit 0; AT77 "seat @0: letter D replaces B", "seat @2 (hot): child 24/0 of C (letter A) kept, round 1" |
| AT21 *No room*, `@<h>` in <R> | probe P2 (RH with `--room 0`, RH's addendum) | opener "…, and this set's chain has no room for this addendum. A new root for the whole set: …", <seats> "@0, @1 and @2" |
| AT18 line 4, with AT29 lines (`@<p>` branch; no row, r1 M12) | probe P2, same addendum without `--root -` | AT76 @0, then AT29 @0 (`@<p>`), AT76 @1, then AT29 @1 (heir D), AT76 @3 (G), hot line (H-R), command with part 1b `--root-letters B,D`, `--keys @3=KEY --word1 @3=WORD1 --hot-child B:24`. Filled (`--keys @0=B0r1 @1=D1r1`, `--seeds` B): exit 1 consent, then exit 0 |
| AT29 `mr child --network testnet --letters <L>` | probe P2 for B and D (stdin FX1); rows `fj2_t21_at29_*` | exit 0 each |
| AT22, both forms | rows `fj2_at22_*` (`…_privacy_replacement_runs` runs "leave out `--root -` and `--root-first-card`") | as rows |
| AT80 deferred (parent-replaced form) | row `fj2_at80_new_root_lacks_hot_parent` | as row |
| T20 `mr verify … --card <chain cards>` on a room new-root successor with a retired `--card` | probe P5: RS2A's option (2) run, `--card RS2 --card RN` printed in AT4's order; filled (C and E words, C0r2, H1r2, E2r0) | exit 0, "card … is the successor of card …" for both |
| Heir plate check with <chain cards> | row `fj2_heir_check_new_root_successor`; P5 shows both chain cards on gina's line | — |

## 2. Case tables

**Addendum step 7 (spec J2 steps, step 7; *AT21*; *No room*).**

| `--root -` | room | fresh letter | option (2) prints | Output (code) | Spec |
|---|---|---|---|---|---|
| no | yes | — | — | step 8 | today |
| no | no | — | — | AT18 whole | *No room* |
| yes | any | none, added seat | — | AT17 for first added seat | *No fresh letter at all* |
| yes | yes | yes | no `--root-letters` | AT21, *Without* form | ✓ |
| yes | yes | yes | <seats> empty, no added seat filled | AT21 *No seat for a new root* | ✓ |
| yes | no | yes | <seats> empty, no added seat filled | AT18 in place of AT21 | *No room*, last sentence ✓ |
| yes | no | yes | prints | AT21 *No room* form (option (1) not printed) | ✓ |
| yes | any | yes, too few | — | AT21 *Letters short* | ✓ |

Order: AT30 → `--shapes` read and σ_base → AT21/AT17/AT18 → AT18 → step 8.
AT87c (step 6) comes earlier (row `fj2_at21_no_live_root_seat`). Keys and
seeds are read at step 7 into a dropped `Report`. I checked that neither
reads stdin: `seat.rs`/`keys.rs`/`seedrun.rs` read argv and files only, and
the only stdin readers are `common::ask*`.

**Successor step 8 (AT22).** <kept seats> = `kept_root_seats` (on shapes or
below the top seat, not seed-replaced; `@<h>` kept unless in `--replace`
with `@<p>` seed-replaced). Seed replacement = `seat_letter ≠ old_letter`.
A `--replace` seat with no letter is refused first by AT88. <replaced seats>
= seed replacements but `@<h>`, plus a room successor's added seats, each
whose letter a creator/heir role lists. Order: `--seat-map` kept-seat
refusal → AT76 → AT88 → AT17 → AT15 → AT22, which matches "then … AT22, right
after the letters are read". Probe P3 (RH carry-over, not a row, N-Q1's hot
clause):
- `--replace @1` gives "cannot back seats @0 and @2 … Giving @1 … (@0, @1
  and @2, the hot seat included when your old root made its parent)".
- `--replace @0 @1` without `@2` gives "cannot back seats @2 … Giving @0
  and @1 …".

Both follow the spec's <kept seats> for `@<h>`.

**Step 9/10 AT80.** The deferral needs all of: `--root -`, no source,
`@<h>` in `--replace`, `@<p>` seed-replaced at `<P'>`, `--hot-child`
naming `<P'>`, and `--seat-map` giving `@<p>` `<P'>`. A kept `@<p>` is not
deferred (row `fj2_at80_kept_parent_not_deferred`). At step 10 the deferred
text fires when no root lists `<P'>`. `at80_parent_replaced_of` builds the
same `HotClauseIn` as `successor_hot`'s step 5 (same `len`, `path`,
`parent_fills_seat: false`).

**T5 (step 10).** It checks the run's keys, then the chain cards
(`chain_givens`: the `--supersedes` card and each `--card`), then
`--sibling`/`--bundle-card`. This matches *order of the run*: T5 before the
mask checks.

**AT29.** Successor: room kind, `--root-letters` given, seat not `@<h>`, in
<kept seats> (a privacy replacement included), and its letter heir-listed
or it is `@<p>`. AT18: same, over AT18's proposed successor. The spec's
lines match. Probe P2 shows the `@<p>` branch's text, and its command runs.

## 3. Advice lens

- AT21 (2) H-R form (P1): following the hot line (seed C in `--seeds`) and
  the consent clause gives a card. H-S form: following "give no seed and no
  records" works through the deferral (row).
- AT18 + AT29 (P2): following AT29 (`mr child --letters B`/`D` with the root
  plate) gives keys equal to FX1.B0r1/D1r1, and line 4 then runs.
- AT22: "replace every seat your old root made (…)" names `@<h>` among the
  seats exactly when the card has a hot seat. Following it on P3's second
  case leads to AT21's H-S form of the run, which the deferral accepts.
- Deferred AT80: it names `--hot-child <P'>:24 --first-hot-child <P'>` and
  the seed or records. Correct for a root lacking `<P'>`.

None of these can give a wrong card, a wrong seat binding or an unrunnable
command, as far as I ran them.

## 4. False-PASS hunt (mutations, own worktree; slice rows plus fj1 AT18 rows, 34 tests)

| Mutation | Rows failing |
|---|---|
| M1 `defer_at80 = false` | `fj2_at80_new_root_lacks_hot_parent`, `fj2_at21_hot_parent_root_made` |
| M2 step-10 deferred AT80 never fires | `fj2_at80_new_root_lacks_hot_parent` |
| M3 AT22 <replaced seats> drops added seats | `fj2_at22_new_root_added_seats_only` |
| M4 successor AT29 on every root-made seat, not only kept ones | **none** (34/34 pass) → Minor 1 |
| M5 T5 without the chain cards (`for g in given`) | **none** (157 fj2/fi3/fi6 tests pass) → Minor 2 |

N-Q3 check: both AT80 rows build the same addendum command (inline args in
`fj2_at21_hot_parent_root_made` equal `rh_addendum_args` word for word) and
fill the same printed AT21 command. M1 and M2 show each row can fail.

## 5. External facts

None beyond what the rows already ground. BIP-32 paths
`m/270028'/1'/(32·r+i)'` in AT76/AT29 match `convention_path`, and P2's
child keys equal the fixture's records at those paths.

## Findings

**M1 [build] AT29 "kept" condition unpinned.** `chainrun.rs` `successor()`,
`at29_seat`: `kept_root.contains(&i)`. Replacing it with
`root_made.seats.contains(&i)` (M4) fails no row. The reachable wrong output
would be AT29 printed for a seed-replaced root-made seat whose new letter an
heir role lists. Its `mr child --letters <new>` would then refuse with AT20
(fails closed). Head is correct. Fix: add a leg to `fj2_t21_at29_text`. Use
RRm with `--replace @1 --seat-map B,<fresh> --word1 @1=<fresh word1>`, the
heir role on the new letter and no `--keys`. Assert no line "seat @1 (letter
<fresh>) is root-made".

**M2 [build] T5 over the chain cards has no row** (plan step 5 *Not
covered*). Measured, probe P4b:
- Fixture: a first card whose co-signer @1 key is `root_with_letters("E")`'s
  words used as an ordinary seed, then a carry-over new-root successor typed
  with that root.
- At head: exit 1, "mr: root 1 fills seat @1 of set a3a908f8a27cb258: a
  root may go on no signer; choose another root".
- With M5: the run goes on and refuses later with "@1 has no key". Once @1's
  key is given, T5's key leg (`derives`) catches it, so the run still fails
  closed.

Fix: turn P4b into a TRACE row under §5e *It is that root's first card*
(the fixture is buildable, which contradicts the plan's "needs …" note).

**N1 [build] Deferred AT80's place relative to the chain and T10.**
`create.rs` `run_numbered` checks the deferred AT80 after
`rootrun::mask_checks` returns. That function also runs the chain (T3) and
the `--seeds` letter check. §7 *order of the run* reads "the mask checks …;
the chain; T10", and §5e says "right after the mask checks". The spec is
ambiguous, every order fails closed, and both refusals name their fix.
Record for the spec.

Design concern (ungraded): AT29's `@<p>` branch prints "on no signer of
yours" for the creator's own seat when the creator's letter is the hot
parent (P2, seat @0 B, `alice=creator:B,D`). The spec's rule is followed,
but "of yours" reads oddly there.

Re-graded deferred minors touched by this slice: r1 M12 (AT29 in AT18,
`@<p>`) and r2 M4 (*Hot seat not in <seats>*) were run here (P1, P2) and
are correct, so they stay Minor. r3 M5 (AT22 for kept `@<h>`) was run (P3)
and is correct, so it stays Minor. None is now C or I.
