# Whole-diff r2: fold J1 build, the r1 fix (Opus)

Scope: the r1 fix only. mr `d2e081f4..5597870a` (10 fix commits plus the
fold report; Sonnet, high effort) and toolkit PR 107 `f31364c6..14f3bd2e`.
This is not a fresh audit of J1. Runs were made in a `git archive 5597870a`
copy at `/scratch/code/shibboleth/fj1-r2-review`, with a probe file
`crates/mr-cli/tests/zz_r2.rs` and logs `probe*.log` and `mut-B*.log`. The
copy is removed at the end.

**Result: 0 C / 1 I / 6 M / 2 N.** The one Important is pre-existing. It
is the addendum half of r1's N1, which the fix filed to FOLLOWUPS instead
of fixing. No C or I comes from the fix commits.

## Q1: the 11 deduped r1 Importants, plus O1 and N1

Every r1 mutant was re-applied to the head and run against the rows the
fix touched, in four batches (B1 to B4), with each target row hit by one
mutant per batch. Every target row FAILS, and each fails at the new
clause. The failing assertion is quoted in `mut-B*.log`.

| item | mutant / revert | fails at | status |
|---|---|---|---|
| a I-1 | m4 (`round(..)!=round(..)` → `false`) | `no line "shape 0 (id 1160cd94): replaces shape 0 of card f795…: sweep its funds"` | CLOSED |
| a I-2 | m16 (`!pred.header.path_convention` → `false`) | `no line "shape 0 (id 00343633): new on this card"` | CLOSED |
| b1 I-1 | member.rs `if !chain.is_empty()` → `if false` | the recipe leg: exit 1, wanted 0 | CLOSED |
| b1 I-2 | export.rs `+ &chain_flag` dropped | the spend-line run: exit 1 (AT10), wanted 0 | CLOSED |
| b1 I-3 = d I-1 | F14 / F15 / seating.rs `&BTreeSet::new()` | seat @3 line / policy-key @1 line / seat @0 line | CLOSED |
| b2 I-1 | (manual) | AT4 and AT5 at 45-mr.md:5273/5277 equal `chain_text::at4/at5`, byte for byte | CLOSED |
| c I-1 | step 10 `chain_wide.filter(\|_\| false)` | the new leg: exit 0, wanted 1 | CLOSED |
| d I-2 | M18 / M19 | `no "slot table (the carried shape's rows): 2 slots"` / `left: None` | CLOSED |
| d I-3 | M16; AT53 one word; AT1 one word | the kept-hot leg / "AT53 right after AT1" plus the helper row / "no AT1" | CLOSED |
| d I-4 (narrow) | M17 / M21 | the swapped-digest line / the warning with the remedy clause | CLOSED |
| d I-5 | M20 | the Y collision leg: exit 0, wanted 1 | CLOSED |
| O1 | `seat_check_step(network, None)` | "the step ends with the chain" assertion | CLOSED (see M-1, M-4) |
| N1 (successor) | `let bump = if false` | `no "(`--replace @<j>`, §3)"` | CLOSED for `--supersedes`; the addendum half is I-1 |

The d I-3 checks against plan lines 7096-7119 all hold: the literals, NH/SH
with the full fill, the cosigner "exactly … no other such line", the
consecutive `k+1`/`k+2` lines, AXP "exactly one", and the kept-hot leg.

## Important

### I-1 [pre-existing; left open by the fix, filed as `spec-must-decide`] The addendum run's sibling-collision remedy cannot be run

- **Where.** `crates/mr-cli/src/create/sibling.rs:1154-1162`. `bump` takes
  the `--supersedes` arm only for a `--supersedes` run. `create.rs:85`:
  `--addendum-to` has `conflicts_with_all = [… "round" …]`. `create.rs:96`:
  `--replace` `requires = "supersedes"`.
- **Measured (probe `zz_r2_addendum_collision`).** A's command plus
  `--sibling N --sibling Y` (Y is a set on seed B at seat @0's path) exits
  1 with:
  `mr: this card's seat @0 collides with set 27e9fbe8c72e4e4b's seat @0 (…): one key on two cards; bump the colliding seats' rounds (`--round @j=R`, §3), or, for a move, every seat's (§4)`.
  - Followed literally, adding `--round @0=1` exits 2: "the argument '--addendum-to <mr1>' cannot be used with '--round <r|@j=r>'".
  - The successor form, `--replace @0`, also exits 2: "… cannot be used with '--replace <@i>'".
  - So no flag of an addendum run can carry out this remedy.
- **Grade.** It fails closed. But the remedy the tool prints fails as
  printed, so the likelihood test's condition (2) fails, and this stays
  Important (RULES "run what you print"; the brief). r1 graded N1, the
  same class on a successor run, Important. The FOLLOWUPS entry
  `mr-fold-j1-r1-sibling-collision-successor-wording` parks this case,
  which "run what you print" does not allow.
- **A second defect in the same refusal (measured).** On an addendum,
  `i` is the index into `new_seats`, which `create.rs:3517-3518` filters
  to the used seats. It is not the card seat.
  - Y2 is a set with seed G at seat @3's path. Run against Y2, A is told "this card's seat **@1** collides with set b1afd0b1…'s seat @3". A's card seat is @3, and A has no seat @1 key.
  - Any remedy that names `@<i>` concretely would then name the wrong seat.
  - `Some(i as u8) == hot_seat` (sibling.rs:1132) and the "; this card's seats @… collide with it too" suffix use the same wrong index.
- **Fix (code plus spec §7 *Siblings*, L28173-28176, and §5d *The sibling check*, L20718).**
  1. Add `card_seat: u8` to `sibling::NewSeat`, set from the enumerate index before the filter at create.rs:3518. Use it in place of `i` everywhere `collision()` and the more-hits suffix print a seat, and in the hot-seat test.
  2. Pass the run kind (`Addendum` / `Successor` / none) in place of `supersedes: bool`.
  3. On an `--addendum-to` run, print exactly:
     `this card's seat @<i> collides with <X>'s seat <theirs> (<how>): one key on two cards; an addendum cannot change a seat's round: for a seat of the parent card, give it a new round on a successor of the live card (`mr create --supersedes <live card> --replace @<i>`, §5d), then make this addendum on that successor; for a new seat, give it another seed (`--word1 @<i>=WORD1`), or, for a move, every seat's (§4)`.
     The "for a new seat" clause prints only when `<i>` is not a seat of the parent card, and the "for a seat of the parent card" clause only when it is.
  4. Add a TRACE leg on `fj1_succ_sibling_exemption`'s sibling (or a new `fj1_add` row): A plus `--sibling Y` exits 1 with that text, and the remedy run as printed (the successor with `--replace @0`, then A's command with `--addendum-to <that successor>`) exits 0.
  5. The spec needs this addendum form beside the successor form that the r1 ruling added. The spec thread decides the wording, and the implementer must not choose it.

## Q2: other printed remedies the fix changed (all run)

- **The successor collision remedy.** `--replace @0` alone stops at a
  refusal that names the next input (`--word1 @0=WORD1`; "export its key
  at m/270028'/1'/32'"). With that input, the row's run exits 0. No step
  is a usage error.
- **The closing-checklist `mr verify`.** Filled as the step says ("a key
  for every seat"), it exits 0 on A, on A2 (`--card N --card A`), on S and
  on SA (`--card N --card A`).
- **The member recipe.** Both commands exit 0 on Dan's A run (the row), on
  `mr member N --card A`, and on `mr member S --card N`.
- **The export spend lines.** Every line exits 0 on `export N --card A
  --card A2` (four lines, each with 2 `--card`) and on `export HN --card
  AH` (a hot chain: three lines, each with 1 `--card`).

## Q3: the two spec sentences the implementer wrote

- **The b1 I-2 sentence (§5d *`export` on a chain*, L21323-21325).** It
  is correct against `export.rs` and the recommendation: the `set_key`
  peers, the addendum test (this card or a peer), dedup by digest, and
  run order.
- **The O1 sentence (L20508-20512).** The rule is right: the code appends
  `<chain cards>` from `ChainRun.cards` on every chain run. Two wordings
  are wrong; see M-1.

## Q4: advice lens

Covered under Q2. Nothing the fix prints gives a wrong card or a wrong seat
binding, or prints a command that cannot run. The only exception is the
addendum collision text (I-1), which the fix did not change.

## Q5: manual lockstep (45-mr.md at 14f3bd2e)

- AT4 and AT5 at L5273 and L5277 equal `chain_text::at4`/`at5`, generated
  with the placeholders substituted, byte for byte (`probe6.log`:
  "AT4 equal: true", "AT5 equal: true").
- The checklist note (L3946-3948), the member recipe (L2202) and the
  spend-line sentence (L4573-4575) all match the code.
- The collision text has no manual line, before the fix or after it.

## Minor (one line each; to FOLLOWUPS)

- **M-1 [from-fix]** Spec L20508-20512, O1 sentence:
  - "without which a parent seat's plate meets AT10" is false for the successor half. AT10 is addendum-only (L21160). Measured: S's step without `--card N` exits 0.
  - The sentence also follows "`create --addendum-to` and the kit texts are unchanged", which it then contradicts.
  - Reword: "…with `<chain cards>` (as AT4 prints them); on an addendum, without it a parent seat's plate meets AT10".
- **M-2 [from-fix]** sibling.rs:1158, `--replace @<j>`: the refusal never defines `<j>`, and its own "seat @j" is the sibling's seat. Print `--replace @<card seat>` concretely. A wrong pick needs explicit paths and fails closed.
- **M-3 [from-fix]** Spec §7 *Siblings* (L28173-28176) still gives `--round @j=R` for every run. The code now differs on `--supersedes` with no spec line (filed `spec-must-decide`).
- **M-4 [from-fix]** Two rules have no test or TRACE row:
  - The successor half of the O1 rule. `fj1_create_checklist_verify_runs` is addendum-only, so `seat_check_step(network, None)` on a successor survives it.
  - The new spend-line sentence: no TRACE row quotes it.
- **M-5 [pre-existing]** The addendum collision refusal names the filtered index, not the card seat (measured "seat @1" for @3). Fix with I-1.
- **M-6 [pre-existing]** The collision text's hot clause says "drop `--hot-on`" on chain runs, where `--hot-on` conflicts with both chain flags.

## Nit

- **N-1 [from-fix]** Two scope words are too narrow:
  - 45-mr.md L2202 and the member.rs comment say "on an addendum or a successor run", but any `member` run with `--card` (e.g. `mr member N --card A`) appends.
  - 45-mr.md L4573 says "each spend line" where the spec says the lines of that set's cards.
- **N-2 [from-fix]** fj1_kits.rs still has the in-function `chain_text` import (`fj1_kit_sheet_new_kit_keyed`). The `at12_still_live` list text ("shapes 0 and 1") comes from the code, since the spec gives only `<list>`.

## Fold accounting

The r1 fix was authored by Sonnet at high effort. From that fix: 0 C, 0 I,
4 M (M-1 to M-4), 2 N. Pre-existing: 1 I (I-1, the addendum half of r1 N1,
measured now), 2 M. Re-grade of deferred items in touched text: the
`spec-must-decide` FOLLOWUPS entry for the addendum collision is now I-1.
`mr-fold-j1-r1-create-keys-usage-unused-seats` (O2) is untouched and stays
Minor.

0 / 1 / 6 / 2
