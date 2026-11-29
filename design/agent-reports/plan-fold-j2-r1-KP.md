r1-KP: 0C/1I/5M/1N

# J2 build plan review r1, slice KP (Step 6, Step 7, §8.6-§8.7)

Plan `design/PLAN_build_fold-j2.md` at `787b3b60`. Reviewer: Opus.

## Progress
- Done. Read Step 6 (6248-7067), Step 7 (7068-7728), §8.6 (13300-14254),
  §8.7 (14255-15153) in full, plus §3.2 Q2/Q3/Q4/Q5/Q12, §4.2, §7, step F's
  `RootMade`/`kept_root_seats`/`kept_root_letters`, step N's
  `checklist_lines`, and spec §5e (AT22, T21/AT28, AT29, the rehearsal
  line, AT27, AT20, the heir plate check, AT32, J2's pages, *Texts J2
  retires/amends*), §5c's wipe line.
- Replayed in `/scratch/code/shibboleth/scratch-j2-r1-KP` (off `787b3b60`,
  Q already in the tree): D 9, R 37, E 12, capture (sha256 `24db0033…bfee`,
  equal), C 15, F 43, A 2, N 18, K 13, P 20, fold-j exit 0, both page
  hashes equal, build exit 0. The 32 K/P rows plus their J1 re-pins, by
  exact name: `32 tests run: 32 passed`.
- Mutations of K's code (each reverted), against K's 19 rows + the A/N/F
  rows that run AT28 + the guard: MA words_printed skip removed ->
  `fj2_heir_check_new_root_successor` fails; MB room added-seat branch off
  -> `fj2_heir_check_room_successor_added_seat` fails; MC privacy compare
  removed -> 3 fail (`fj2_t21_at28_privacy_only`, `fj2_heir_check_addendum`,
  `fj2_at22_privacy_replacement_runs`); MD AT27 off -> 6 fail; ME K9/K11
  chain fingerprints off -> 2 fail; MG rehearsal line in every kit -> 2
  fail; MJ AT32 on every chain run -> `fj2_at32_last_line` fails; ML AT28
  addendum branch empty -> 5 fail. **Pass under mutation:** the `@<h>`
  exclusion (M1), the Q12 de-duplication (M4), `rehearsal_letters`'
  `root_mode` branch (redundant: AT22 leaves a new-root successor no kept
  root-made seat; not a finding).
- Run what you print (probes): RHBR with `--root-letters B,I` (I the hot
  child's letter): exit 0 and no AT28 with the plan's code; with the
  exclusion removed it prints AT28 "letter I" (a run that would exit 1).
  RS's heir check filled with the two plates Bob's RS kit sheet lists
  (RN's @0 B r0 and @1 D r0, the D plate minted from its `mk encode` line):
  exit 0, as with the row's one plate.

## Findings

### I1 [author] Step 7's run leaves the step checker and the commit to the implementer; its pointer names a script that prints no `step-ok`

- **Location:** `design/PLAN_build_fold-j2.md:7550-7558` ("then the step
  checker with `S=P` (the J1 checker of §4.2, reading §4.3's table, its
  order `CFANKP`) … the checker's last line `step-ok` … Commit as the J1
  shape does (`git add -A crates scripts design`, nothing outside them),
  message "GREEN P: …" with the Summary line").
- **Failure:** §4.2 (lines 874-889, and J1's §4.2 alike) holds the
  *filter printer*: it prints two counts and two filters, never
  `step-ok`. The `step-ok` checker exists only inline in steps C, F, A
  and K (e.g. 6836-6851, with `S=K` and `target/gate/K.log`). Sonnet,
  following the pointer, runs a script whose output cannot match the
  Expected line (stop and ask on every build), or picks a script of its
  own. The commit is also prose (no `git status` check, no exact `-m`
  form), and the run omits `cargo test --locked --doc` that K's run and
  the phase close carry. The replay did not see this: `green.sh` embeds
  the checker for every step. Not Minor by the likelihood test: it is
  reached on every build, with no unusual condition.
- **Fix text:** replace lines 7550-7558 with: "then:" followed by K's
  block (6836-6851) with `S=P` and `target/gate/P.log`, preceded by
  `cargo test --locked --doc > target/gate/P-doctest.log 2>&1; echo
  "doctest exit $?"`; then "Expected: `build exit 0`, `fmt exit 0`,
  `clippy exit 0`, `rustdoc exit 0`, `doctest exit 0`, `trace exit 0`,
  `nextest exit 0`, `4008 tests run: 4008 passed, 35 skipped`, the
  script's last line `step-ok`. Any `step-FAIL`, or a row of this step
  failing on a text: stop and ask (…unchanged…). Then:" and
  ```sh
  git add -A crates scripts design
  git status --short | grep -vE '^(A|M|D)  (crates|scripts|design)/'; echo "unexpected: $?"
  git commit -m "GREEN P: fold J slice J2, the pages, the procedures and the guard" -m "Plan design/PLAN_build_fold-j2.md step 7. $(grep -E '^ +Summary' target/gate/P.log | sed 's/^ *//')"
  ```
  "Expected: `unexpected: 1`; one commit (add the attribution lines of
  your system reminder with `-m`)."

### Minors and Nits

- **M1 [fold-open] (grades the known gap, plan §7; re-grades r2 M9)**
  `fj2_t21_hot_seat_only_kept` (R505, 14223) cannot fail for
  `t21_letters`' `@<h>` exclusion (6511): measured, RHBR passes with it
  removed. Minor, not a false PASS of the spec rule: on RHBR the outcome
  is the spec's for the spec's own reason ("no root letter is on the
  card"), and the exclusion is observable only when `--root-letters`
  names the hot child's letter (conditions: (1) a room successor dropping
  `@<p>`; (2) a `--root-letters` value no "root … made letters" line
  gives; (3) that value is the hot child's letter). Cheap fix: a second
  RHBR leg with `--root-letters B,I` (measured: exit 0, no AT28, no
  rehearsal line; with the exclusion removed AT28 "letter I" prints).
- **M2 [fold-open]** Step 6's exact-name run (6833) and its Expected
  "`18 tests run: 18 passed` (the 18 rows homed at K…)" (6856) leave out
  `fj2_t21_hot_seat_only_kept`, homed at K (6432, §4.3 line 955): 19 rows.
  The row still runs in the whole suite and the checker; fix: add it to
  `R` and say `19 tests run: 19 passed`.
- **M3 [fold-open]** §8.7's prose still describes R603 to R606 as applied
  ("Seven edits, applied in this order", 14262; 14286-14292; 14334-14347;
  the region comment 14257), and Step 7 cites them (7094-7098, 7208,
  7694-7696), while 15150-15152 says the lead dropped them. The blocks and
  step 1's count decide; a literal reader stops and asks.
- **M4 [author]** Q12 = A's de-duplication in `heir_check_lines`
  (6579-6581) is pinned by no row (removing it, all rows pass; plan says
  "Rows: none"). Code is applied mechanically, so no build risk.
- **M5 [author]** Step 6 *The interface* "If N's "The interface" names
  another field or function, the lead swaps `words_printed` in K7"
  (6406-6408) and *Not covered* "N's skip … is an assumption until the
  lead reconciles it" (7015-7016) are stale: N's `prints_words` (5837) is
  the same predicate as `kit_root().letters` (`RootRun::child`), and MA
  shows N's row pins it. Delete or mark reconciled.
- **N1 [fold-open]** `fj2_heir_check_successor` (E3, 13924-13925) says
  "Bob's bag from RN, one plate"; RS's kit sheet lists two (seat @0 B r0,
  seat @1 D r0). Measured: both fills exit 0.

## Checks with no finding
- Create-input table: AT28 `mr child --check --network <net> <strings>
  --card …` (positional = `ChildArgs::card`, `--card` = `chain`), the
  rehearsal line's `mr child --check --network <net> MR1_CARD`, the heir
  check `mr verify … --set-id --seeds --keys … --card …`, AT32's and
  AT17's `mr procedure <name>` (pages exist from P), the pages' `mr verify
  MR1_CARD --network NET --digest DIGEST` and `mr create --network NET …
  --sibling OLD_CARD --height H --time T`, RPI's worked example with
  `--root-first-card`: each is run by a row with a concrete fill and
  exits as the row says. `Network` prints `main`, the value `mr` takes.
  Text-only legs: the "Replacing a seat" page's fragments (`--keys
  @I=KEY`, `--word1 @I=`, `--replace @I`) and AT20's `mr create
  --addendum-to` pointer.
- Case tables (AT28 trigger and letters on addendum, carry-over, room,
  new-root successor, privacy-only, `@<h>`-only, letters only on retired
  cards; heir check per kind, privacy and `@<h>` excluded, new-root skip;
  AT27 on successor/addendum/first card and the exit rule; AT20 for C, A,
  P; AT32 addendum-only): every cell is decided by the spec or §3.2, and
  K's blocks match. K12's `link.is_some()` is exactly "successor or
  addendum flag set" (`Header::link`).
- Advice lens: AT28's, AT27's, the rehearsal line's and AT20's texts
  followed on RS, RRm, RSp, RJS (FX3, FX4), RJS2 (FX4 exits 1 and is not
  named, as the spec says), RSA with and without `--card`, RBR: no wrong
  card, seat binding or unrunnable command.
- Literals checked against the spec: AT28, the rehearsal line (its doubled
  "wipe the offline computer:" is the spec's and today's first-card line's
  form), AT20, AT27, AT32, PROCEDURE_END, CHECK_NOW, T23, the root plate
  and "Later cards" paragraphs (§5c at `d0a6d47f`, Q4 = A), the later-card
  line and AT31.
- Deferred minors in this slice: r2 M9 re-graded (M1, stays Minor); r1
  M13 closed by Q2 = B (rows fill one value per plate, measured); r1 M6,
  M7, M9, r1-open m2, r2 N2, ratify nit 2, r3 M7, r3 N2: text unchanged by
  the fold, left as filed.
- No Critical seen outside the slice.

## Design concern (ungraded)
- On a new-root successor, one heir holding both a root-child seat and an
  ordinary new seed gets the same `before sealing` line twice (N's in the
  closing checklist, K's after AT14): the spec's per-seat rule, but Q12's
  "each heir gets the line once" does not reach across N and K.
