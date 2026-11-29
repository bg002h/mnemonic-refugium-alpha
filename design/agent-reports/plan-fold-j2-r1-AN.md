r1-AN: 0C/1I/5M/2N

# Plan fold J2 review r1, slice AN (Step 4, Step 5, §8.4-§8.5)

Reviewer: Opus, high effort. Read-only on `plan/fold-j2` @ `787b3b60`.
Probes in `/scratch/code/shibboleth/scratch-j2-r1-AN` (d7447993 + steps
Q, D, R, E, C, F, A, N, K, P applied with the replay's `apply-only.sh`,
pages regenerated; build 0), removed at the end.

## Progress
- Checked: Step 4 (4465-5238), Step 5 (5239-6247), §8.4 (R300-R305,
  E300-E302), §8.5 (R400-R403, E400), every line, against spec §5e
  (*AT21*, *No room*, *AT22*, *AT29*, *Root-made seats*, *The new-root
  form*, *What `create` checks: the J2 steps*), §5d (*Fresh letters*,
  H-S/H-R, *What "…" stands for*) and the TRACE rows (after E edits).
- Probes run: 3 printed-command runs (below), 2 mutations of step N.
- Done.

## Findings

### I1 [author] Step 5's run prints no step checker, no doc tests, no quote check

- **Location:** `design/PLAN_build_fold-j2.md` L6013-6028 (Step 5's run).
- **What:** every other GREEN step around it (C L2444-2471, A L4989-5014,
  K L6824-6851) prints the full gate block: build, fmt, clippy, rustdoc,
  `cargo test --locked --doc`, nextest, `trace-quote-check.py` and the
  checker script with `S=<letter>`. Step 5 prints build, fmt, clippy,
  rustdoc, nextest, then only prose: "then the step checker (the J1
  checker over this plan's §4.3 table, order C F A N K P; the lead's copy
  governs) with `S=N` and `target/gate/N.log`". No script is printed, "the
  lead's copy" is not named or located, and the expected list has no
  `doctest exit 0` or `trace-quote exit 0`.
- **Failure scenario:** Sonnet reaches step 5 and must choose a script
  (step 4's? step 3's, whose regex reads only `fj2_` rows?) or stop and
  ask; if it runs only what is printed, N's GREEN commit lands without the
  `step-ok` check, the doc tests or the quote check that §7 says every
  GREEN step ran (§7's table came from the replay's `green.sh`, not from
  this text). An undecided point the implementer must decide.
- **Fix text:** replace L6013-6023 with step 4's block (L4989-5014) with
  every `A` made `N` (`target/gate/N-build.log` … `S=N; python3 - "$S"
  target/gate/N.log <<'PY'` … `PY`), and the expected line (L6025-6028,
  up to "`step-ok`.") with: "Expected: `build exit 0`, `fmt exit 0`,
  `clippy exit 0`, `rustdoc exit 0`, `doctest exit 0`, `nextest exit 100`
  (rows homed at K and P fail, among them
  `fj2_at22_privacy_replacement_runs`, `fj2_root_letters_no_seat` and
  `fj2_at21_option1_runs`), `trace-quote exit 0`, and the script's last
  line `step-ok`."

### Minors and Nits

- M1 [author] Steps 4 and 5 quote the section authors' counts on
  `aec6b2a7` (L5020 `3970 … 3 failed`; L6030 `3969 … 4 failed`), but the
  real tree gives `4008 … 39 failed` and `4008 … 26 failed` (§7 table).
  This fails safe, since the expected lines ask only for exit codes and
  `step-ok`; quote §7's rows instead.
- M2 [author] Step 5 *Items* (L5274-5277) says this commit closes lines
  (3) and (3) r1-open, plus "(10)'s share" and "(13) r1's new-root half".
  But §2 and step 8's B edits close (3) and (3) r1-open at K (`<GK>`), and
  no line closes in part. Prose only (B governs); make it read "closes (3) r1
  and (3) r3; makes the rows homed N pass".
- M3 [fold-open] Step 5 *Deferred minors* r1 M13 (L6153-6161) still says
  "Stays Minor … the row fills each plate as its own value". That is stale
  against §3.2 Q2 = B (re-graded Important, closed by the erratum; R403
  fills `_PLATE_1`/`_PLATE_2`). Prose only.
- M4 [author] The "passes at RED" claims (L4517, L5044-5045, L5404,
  L12375-12378) contradict step 1.7 (L1175, L1200: none, measured; both
  rows fail at RED, because AT17's way out is C's and `--root-first-card`
  is F's). L12378 also tells the lead to list one. No wrong action follows
  (the stop never fires); delete the claims.
- M5 [author] AT29's "kept" and "room successor" conditions have no row
  that fails without them. Measured: in N3's `at29_seat`, replacing
  `kept_root.contains(&i)` with `true`, and separately `kind == Kind::Room`
  with `true`, each gave a full suite of `4008 run: 4007 passed, 1 failed`.
  The one failure is `fj2_root_outputs_gain_only_j2_lines`: my tree lacks
  its base capture, so it fails unmutated too. Under the first mutation a
  seed-replaced root-made heir seat gets AT29 naming its new letter
  (`mr child --letters <new>`, then AT20). The code is right; this extends
  r1 M14's disposition to the "kept" half. Harm needs all of: a room
  successor without `--root -`, given `--root-letters`, that seed-replaces
  a root-made heir seat whose key is not at its path.
- N1 [author] Step 5 candidate N-Q3 (L6130-6141) is left open ("the lead
  aligns …"), though `rh_addendum_args` and `fj2_at21_hot_parent_root_made`'s
  inline args are already identical; mark it settled.
- N2 [author] Steps 4 and 5 *What exists* cite lines at `aec6b2a7`,
  against the plan's own rule (L18-19: lines at `d7447993`).

## Mandatory checks

### 1. Create-input table (commands this slice prints or runs)

| Command (printed by) | Flags vs clap / early checks | Run |
|---|---|---|
| AT21 (1) `create --addendum-to <c> <chain flags> [--network] [--root-letters] …` | `--root-letters` requires later_card: met; no `--root` | `fj2_at21_option1_runs` exit 0 |
| AT21 (2) `create --supersedes … --root-letters --room 16 --root - --root-first-card --seat-map --replace/--keys/--word1 [--replace @h --hot-child P':len --first-hot-child P'] --shapes <file> …` | T25 met by `--root-first-card`; T16 by `--seat-map`; the `--root-letters` refusal by part 1b; `--first-hot-child` requires `--hot-child`: both printed; `--room` conflicts only with `--addendum-to` | rows option2, cosigner, no_live_root_seat, hot_parent_root_made, eight_shapes: exit 0 (some after `--hot-cold-seed`) |
| AT21 (2) with H-R (*Hot seat not in <seats>*) | as above, `--hot-child C:24`, no `--replace @2` | **probe**: RHK's addendum (`--root - --root-letters B`, gina=heir:G at @3) prints AT21 with AT18's hot line and `--seat-map D,C,hot,E`; filled with root {D,E}, `--seeds <C>` and `@1=C1r1`, it exits 1 with the `--hot-cold-seed` refusal, then 0 with that flag |
| AT18 line 4 `create --supersedes … [--root-letters] --room 16 [--keys @s=KEY --word1 @s=WORD1] [--hot-child P:len] --shapes <file> …` | no `--root`, so none of F's root checks fire | AN0, AN8, AHN0 rows exit 0. **Probe**, part 1b form (RN `--room 0`, RA): AT76 + AT29 for @1, command carries `--root-letters B,D`; the filled run exits 0 with `--hot-cold-seed` and prints AT28 |
| AT29 `mr child --network testnet --letters D` | today's `child` | `fj2_t21_at29_runs`, `_privacy_replacement` exit 0, key = FX1.D1r1 |
| AT80 parent-kept form's advice (`--seeds <C>`) | J1's | `fj2_at80_kept_parent_not_deferred` exit 0 |
| AT22 empty form's advice (drop `--root -`, `--root-first-card`) | `--root-first-card` requires root: both dropped | `fj2_at22_privacy_replacement_runs` exit 0, AT28 runs |
| T20 / heir check `mr verify … --card <RB>` | `verify --card` is J1's | `fj2_newroot_carry_over_runs`, `fj2_heir_check_new_root_successor` exit 0 |
| T8 `mr child --check --network testnet MR1_CARD` | today's | `fj2_newroot_carry_over_runs` exit 0 |

### 2. Case tables

**AT21 (A2 `Step7::at21`)**:
- No fresh letter, with an added seat: AT17 (`no_fresh_letter`).
- No fresh letter, no added seat: AT21 with "()" (Q9 A, no row).
- No `--root-letters`: the *Without* form (`without_root_letters`,
  `flag_root_with_later_card`).
- <seats> empty, no root-filled added seat: *No seat for a new root*
  (`no_seat_for_new_root`).
- <seats> empty, a root-filled added seat: the none-left parenthesis
  (`no_live_root_seat`).
- Pool short: *Letters short* (no row, r2 M4).
- `@<h>` in <seats>: H-S plus the new-root source line
  (`hot_parent_root_made`). Probe: the card's hot seat is child 24/0 of
  the root's C, fingerprint 89ebd171, equal to the expected BIP-85 child.
- Hot seat not in <seats>: H-R (no row; probe exits 0).
- Added co-signer: "ordinary seed" (`cosigner_seat_ordinary`).
- Chain at 8 shapes: the *Eight shapes* clause, AT21 before AT18
  (`eight_shapes`).
- Several added seats: "new people's seats" (no row).
- Letter from `--seeds` only: Q8 B (no row; the author measured it).

Every cell is decided.

**AT18 (`Step7::at18`)**: the slots form, the 8-shapes form, the hot
line and six `--card` addenda each have rows. AT29 inside line 2 has no
row (r1 M12; the probe prints it). Part 1b has no row (the probe runs
it). An added seat with no letter takes AT76's no-letter form (no row).
Every cell is decided.

**AT22 (N1, N3, N4)**: the non-empty form with kept and replaced seats
(`kept_root_seat`, `privacy_beside_seed`, `new_root_added_seats_only`);
the empty form via a privacy replacement (`privacy_replacement`) or a
co-signer's letter (`cosigner_seed_replacement`); the hot clause read
from the predecessor (Q11 A, no row); a kept `@<h>` (r3 M5, no row).
Every cell is decided.

**AT80 deferral (N5, N14)**:
- `@<p>` seed-replaced at the map letter, and a root lists P': exit 0.
- Same, but no root lists P': AT80 after the root is read
  (`new_root_lacks_hot_parent`).
- `@<p>` kept: AT80 at step 9 (`kept_parent_not_deferred`).
- `@<p>` privacy-replaced, or `--hot-child` names another letter: AT80
  at step 9 (no row; holds by construction).

Every cell is decided.

**AT29 on a successor (N3)**: a kept heir seat (`at29_text`); a
privacy-kept seat (`at29_privacy_replacement`); `@<p>` (no row); a
seed-replaced seat gets none, and a carry-over gets none (no row: M5).
Every cell is decided.

**T5 over the chain cards (N8, N9, N13)**: no row (the plan says so).
Decided.

### 3. Advice lens
I followed every form of AT21 (1) and (2) that a row or probe reaches,
AT18 lines 2-4 (both forms, the hot line, part 1b), AT22's empty-form
remedy, AT29 and AT80's parent-kept form. None gives a wrong card or
seat binding, and each printed command runs as filled. The plan never
ran the H-R form (probe 1) or AT18 with part 1b (probe 2); both exit 0.

### 4. Run what you print
Every row of this slice that pins a printed command runs it from the
run's own output (`printed_create`/`span_args` + `fill_printed`/
`fill_composed`). Rows that pin text only: `fj2_at21_text`,
`_without_root_letters`, `_no_seat_for_new_root`, `_no_fresh_letter`,
`fj2_at18_slots_text`, the two J1 AT18 rows, `fj2_at22_*` but
`_privacy_replacement_runs`, and `fj2_t21_at29_text`. Mutations: the
authors' (A's table), plus M5's two.

### 5. Deferred minors in this slice's text
r1 M13 is closed by Q2 = B (M3 covers the stale prose). r3 M9, r4 M2, r3
M8 and r2 M1 are resolved by E300-E302 and E400 (their texts match the
tests). r1 M12, r2 M4, r1 M14, r3 M5, r4 M3, r4 M4 and r1 M8 are
re-graded and still Minor: each fails closed or prints only advice, and
the H-R and part 1b paths now run (probes).

### 6. External facts
BIP-85 24-word child for the hot seat: probe 3's card fingerprint equals
that of `child(&root_child_C, 0)` at `m/270028'/1'/34'`. The paths
`m/270028'/1'/(32·r+i)'` match spec §5d. No other external fact is in
this slice.

## Design concerns (ungraded)
- On a `--root -` room successor that keeps a root-made heir seat with a
  missing key, AT76 and AT29 print before AT22 refuses. This is
  spec-consistent, but AT29's advice is then for a run that cannot
  proceed.
- AT21's parenthesis ", the hot seat @2 included when root 1 made its
  parent" prints even when root 1 did not make it (probe 1, RHK). This is
  the spec's text.
