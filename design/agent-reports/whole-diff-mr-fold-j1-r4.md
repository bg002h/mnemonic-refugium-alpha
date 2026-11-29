# Fold J1 build: whole-diff review r4 (of the r3 I-1 fix)

Scope: `git diff bd1d8c3e..8dd12869` (fix `b5ae394e`, FOLLOWUPS `7c69dcc2`,
fold report `8dd12869`). Fix author: Sonnet, high effort. Reviewer: Opus.
Runs: a `git archive 8dd12869` copy at `/scratch/code/shibboleth/fj1-r4-review`
with a scratch probe file and three source mutants, pinned 1.85.0, dev
profile. The copy was removed at the end (`rm -r --`). Not re-run (already
machine-verified): the full gate, RED on `bd1d8c3e`.

## Q1: does `b5ae394e` close r3 I-1 at every print site?

**Yes.** `letter_reuse` builds one string. The stderr warning
(create.rs:4683, `r.warn`) and the kit-sheet note (create.rs:3892,
`kc.sibling_notes = reuse_lines.clone()`) both print that string, so one
change covers both sites. The only other seat-name format in the function is
the "seed {n} fills no seat" branch, which names a `--seeds` position, not a
seat. `hot_seat` is compared against card seats elsewhere (create.rs:3216), so
`s.card_seat` is the right operand.

Probe results (stderr, then the kit sheet's indented note on stdout):

| Probe | Index → card seat | Exit | Printed |
|---|---|---|---|
| A2 + `--sibling Y4` | 0 → @1 | 0 | "the seed of seat @1 has letter C, as set 53f6…'s seat @1, which is another seed: …", on both streams |
| N + `--sibling Y4` (no regression) | 1 → @1 | 0 | the same line, seat @1, on both streams |
| A2 + `--sibling Y5` (Y5: seat map K,L,G, `--accept-typed-letter @2`) | 1 → @3 | 0 | "the seed of seat @3 has letter G, as set …'s seat @2, …", on both streams |

The third probe shows that the fix also holds at a second card seat. Before
the fix it would have printed "@1", which is Bob's letter-C seat, so the error
was not limited to the A2/Y4 shape.

The advice lens: the line ends "choose another letter unless the old seed's
plates are gone". It names the seat whose letter is the issue, so following it
literally now acts on the right seat. It prints no command.

## Q2: does the leg fail when each site is reverted?

- **Mutant A** (the name site back to `@{i}`, enumerate restored): the row
  **FAILS**: "no line "warning: the seed of seat @1 …"", and the run printed
  "seat @0".
- **Mutant B** (the hot test alone back to `Some(i as u8) == hot_seat`): the
  row **PASSES**. This is an equivalent mutant on every path a row can reach:
  - on an addendum, `hot_seat` is `None` (`--addendum-to` conflicts with the
    hot flags, and `ChainRun.hot: None` is at chainrun.rs:688);
  - on other runs nothing is filtered, so `i == card_seat`.

  r3 I-1's note already said this, and the change stays right for
  consistency. Not graded.
- **Mutant C** (control: `kc.sibling_notes = Vec::new()`): the row **FAILS**
  on the kit-sheet `holds`. The stdout leg tests the note on its own and is
  not satisfied by the stderr line.

TRACE row `fj1_add_sibling_exemption`: the new leg's text matches the test
(the Y4 recipe, the exact stderr line, the kit text without "warning: ", and
no "the seed of seat @0"). The quoted spec text is unchanged.

## Q3: FOLLOWUPS accuracy

- `mr-fold-j1-r2-i1-other-filtered-index-prints`:
  - the resolved half cites `b5ae394e`, which is correct;
  - the remaining half matches r3 M-1 (fails closed, `--sibling-keys` remedy,
    md1 sibling with no fingerprints plus a skipped lower parent seat, fix
    `seats[i].card_seat`);
  - the status stays `deferred-minor`, which is correct.
- M-2, N-2: these match r3. sibling.rs:1082 is still the suffix line at
  `8dd12869`.
- M-3, N-1: the text matches r3, and :1182 and :1185 are still correct. The
  routing has a defect (M-1 below).

## Findings

### Critical
None.

### Important
None.

### Minor
- **M-1 [from-fix, `7c69dcc2`]** FOLLOWUPS `mr-fold-j1-r3-m3-new-seat-clause-text` and `mr-fold-j1-r3-n1-parent-card-label` route spec items to a build phase.
  - **Problem.** r3 grades M-3 "ruled text: spec-must-decide", and its re-grade says the r1 entry "gains M-3 and N-1". Each entry's own text says "goes to the spec thread … not to the build". Yet both are filed `deferred-minor`, owned by "the next J1 or J2 build phase", and the `spec-must-decide` entry `mr-fold-j1-r1-sibling-collision-successor-wording` was not amended to list them.
  - **Effect.** A spec-round sweep of `spec-must-decide` items misses both. A build-phase sweep finds items that tell it not to act. Nothing reaches a card.
  - **Fix.** Set both entries to status `spec-must-decide`, owning phase "the next J1 or J2 spec round". Or add one bullet to the r1 entry: "Also (whole-diff r3): M-3 `mr-fold-j1-r3-m3-new-seat-clause-text`, N-1 `mr-fold-j1-r3-n1-parent-card-label`."

### Nit
None.

### Pre-existing, seen in passing (ungraded)
- A + `--sibling Y5` (a set off the chain, with letter G on another seed) exits 1 with AT15 "seed letter G at seat @3 is already used by card <Y5> given to this run: a letter is never reused within a chain". It applies the within-chain wording to a sibling. This looks deliberate (`y_new_seat`'s doc comment), but the wording says "chain".

## Fold accounting

The r3 fix (`b5ae394e`, `7c69dcc2`, `8dd12869`) was authored by Sonnet at high
effort. From that fix: 0 C, 0 I, 1 M (M-1, FOLLOWUPS routing), 0 N.
Pre-existing: none graded. r3 I-1 is CLOSED. No deferred minor in touched
text re-grades to C or I: the M-1 remainder of
`mr-fold-j1-r2-i1-other-filtered-index-prints` is unchanged in substance.

0 C / 0 I / 1 M / 0 N
