# J2-PLAN-OPEN Q1-Q12: decisions (Opus architect)

**Brief:** `refugium-coordinator/coordinator/briefs/plan-fold-j2-open-opus.md`.
**Artifact:** `design/PLAN_build_fold-j2.md` §3.2 at `6fae6c0a` (branch
`plan/fold-j2`, base master `d7447993`). **Owner rulings (Brian,
2026-10-16):** Q1 = A, settled; Q2-Q12 decided here by the Opus architect.
A Fable architect reviews the same questions later; any difference goes to
Brian as a table, so each section below gives the question, the options,
the pick, why, and the consequence in plain words.

**Summary.** Q1 A (owner). Q2 **B** (spec erratum; one quoted value per
plate, in J2's line and fold I's). Q3 A (fixture RHB/RHBR, row
`fj2_t21_hot_seat_only_kept`). Q4 A. Q5 A. Q6 A. Q7 A. Q8 B. Q9 A. Q10 A.
Q11 A. Q12 A. **No NEEDS BRIAN.** Two of these change the plan (Q2, Q3);
the other ten are the options the plan is already built for.

**Measurements** (scratch worktree of `d7447993` with the plan's steps Q,
D, R, E, C, F, A, N, K applied from `6fae6c0a`; toolchain 1.85.0;
`MR_REQUIRE_TOOLS=1`; scratch tests, not committed):

- M-Q2a: `fj2_heir_check_addendum`'s scenario (dan's bag holds three mk1
  plates), the printed line's `"DAN_BAG_MK1_PLATES"` filled with the three
  plates in one quoted value: exit 1, "mr: `--keys` value 1: key 1: its
  strings belong to 3 plates: give each plate as its own quoted value".
- M-Q2b: the same, one quoted value per plate: exit 0.
- M-Q2c: one plate given and a literal `DAN_BAG_MK1_PLATE_2` left in:
  exit 1, "mr: `--keys` value 2: key 2: `DAN_BAG_MK1_PLATE_2` is a
  placeholder from `mr`'s printed text: put the mk1 plates or
  `[fingerprint/path]xpub` records, each in quotes there" (fails closed and
  names the fix).
- M-Q2d: first cards (J1's guard base `crates/mr-cli/tests/fj1_base/runs.json`
  at `d7447993`): the heir bags hold 1 (j1), 2 (j4) and 6 (j3, both heirs)
  mk1 plates; fold I's line has the same one-value form, so it fails as
  filled on any first card whose heir bag holds two or more plates.
- M-Q3a: RHB (as Q3 A gives it): exit 0. RHBR: exit 0; it prints "seat @0
  (hot): child 24/0 of B (letter I) kept, round 1: a new key from the same
  child" and "seat @2 (letter B): dropped by this card"; 0 lines beginning
  "before you engrave this card"; 0 lines beginning "rehearse yearly".
- M-Q3b (can the row fail?): with `t21_letters`' `@<h>` exclusion
  (`kept.iter().all(|&i| Some(i) == h)`) mutated to `kept.is_empty()`,
  RHBR still prints neither line: the hot seat's letter (I) is no root
  letter, so `<kept root letters>` is empty either way, as the spec's own
  reason says ("no root letter is on the card, so its run would exit 1").
  The row pins the spec's outcome for this case; it does not pin that
  branch. At RED it fails (RHB needs `--root-first-card`).

## Q1: AT21's 8-shapes form, a fixture `create` takes

- **Owner ruling (Brian, 2026-10-16): A.** Settled; not reopened.
- **What it means:** the fix text of `mr-fold-j2-r4-at21-eight-shapes` is
  adopted with RB8's block k `wsh(or_d(multi(2,@0,@1),and_v(v:pk(@2),older(<52560+k>))))`
  (each placeholder once); the plan's §3.4 edits Q1 to Q5 land with this
  fold.

## Q2 ⚠ (re-graded Important): the heir plate check's `"<NAME>_BAG_MK1_PLATES"`

- **Question:** the heir plate check prints `--keys
  \"<NAME>_BAG_MK1_PLATES\"`, one quoted value for "that bag's mk1
  plates". A bag of several plates, filled as printed, is refused (M-Q2a).
  On a later card a bag usually holds several (M-Q2a); on a first card
  too (M-Q2d).
- **Options:** A, keep the frozen text (the build prints it; the rows fill
  one value per plate) and file the gloss for a later spec PR; B, a spec
  erratum in this PR: print one quoted placeholder per plate, as T20's
  line prints `\"KEY_1\" \"KEY_2\"`, in J2's line and fold I's together.
- **Pick: B.**
- **Why:** A ships a printed command that fails as filled in the typical
  case (every bag of two or more plates). The brief rules that out (run
  what you print), and the likelihood test keeps it Important: the
  refusal is clean but the command fails as printed. B uses the
  convention every other multi-key line of `mr` already uses (T20, the
  "Unengraved sets" first line, the hot-device line: `"KEY_1" "KEY_2"`,
  glossed "KEY_1, KEY_2 and so on …, one quoted value each"). The count of
  plates cannot be printed exactly instead: a later card's kit sheet lists
  "if this kit is new to this set" plates that only the creator knows to
  add. Fold I's line is changed with J2's because it has the same defect
  on first cards (M-Q2d) and FOLLOWUPS already owns it to this build
  ("the J2 build (with fold I's `error::heir_plate_check`)").
- **The erratum, exactly** (spec §5e *The heir plate check on a later
  card* and §7 `create` *Root mode: day-0 checks*; FOLLOWUPS gets one
  build line, (13) Q2): the line's command ends `--seeds
  \"<NAME>_PLATE\" --keys \"<NAME>_BAG_MK1_PLATE_1\"
  \"<NAME>_BAG_MK1_PLATE_2\"` (on a later card, then ` <chain cards>`),
  and the closing backtick is followed by ", <NAME>_BAG_MK1_PLATE_1,
  <NAME>_BAG_MK1_PLATE_2 and so on that bag's mk1 plates, one quoted
  value each". Printed, for bob on J1: "before sealing bob's bag: `mr
  verify MR1_CARD --network testnet --set-id <id> --seeds \"BOB_PLATE\"
  --keys \"BOB_BAG_MK1_PLATE_1\" \"BOB_BAG_MK1_PLATE_2\"`,
  BOB_BAG_MK1_PLATE_1, BOB_BAG_MK1_PLATE_2 and so on that bag's mk1
  plates, one quoted value each".
- **Consequence in plain words:** the heir check now runs as printed with
  any number of plates: one per quoted value (M-Q2b). A one-plate bag
  leaves out `_2`, as the gloss says; if it is left in, `verify` refuses
  and names it (M-Q2c). Plan changes: step C's `heir_plate_check_chain`
  and fold I's `heir_plate_check`; `fj2_common::heir_check_text` and the
  four `fj2_heir_check_*` rows' fills; fold I's
  `fi_checklist_heir_plate_check_and_rerun_branch` and
  `fi_checklist_j1_heir_plate_check_passes` become existing tests J2
  rewrites (home C); both guards (`fj1_first_card_outputs_gain_only_j1_lines`,
  `fj2_root_outputs_gain_only_j2_lines`) learn the reworded line; the
  four TRACE rows' texts; Build impact (13) and (17). The toolkit manual
  quotes no heir line (grep at `905cb905`): no manual change.

## Q3: the fixture for a successor whose only kept root-made seat is `@<h>`

- **Question:** FOLLOWUPS `mr-fold-j2-build` (10) r1-open `@<h>`: "The
  build first checks whether `create` accepts a hot seat numbered below
  its parent's; if it does, it adds a row … and stops to ask for the
  fixture". It does (step K's M6; M-Q3a).
- **Options:** A, fixture RHB and room successor RHBR (§3.2 Q3) and the
  row `fj2_t21_hot_seat_only_kept`; B, another fixture the owner names;
  C, no row.
- **Pick: A.**
- **Why:** the line requires a row, so C is out. The fixture is the
  owner's to name, and the owner handed this choice to the architect. RHB
  and RHBR are the smallest cards that reach the case (a hot seat @0 below
  its parent B at @2, a room successor dropping @2), both measured (M-Q3a).
- **Consequence in plain words:** one more row (71 FJ2 rows): RHBR exits
  0 and prints neither the move check line (AT28) nor the rehearsal line.
  The row pins the outcome the spec gives, not the code's `@<h>`
  exclusion (M-Q3b); the J2 whole-diff review reads that branch. Plan
  changes: `fj2_common::{rhb_args, rhb, rhbr_args}`, the row in
  `fj2_t21.rs` (home K), the row table, the TRACE row, the counts.

## Q4: J2's "Later cards" paragraph keeps "Loss and theft are a later version of `mr`'s."

- **Options:** A, J2's `mr --help` prints J2's rewording with that
  sentence (§5c as at `d0a6d47f`, the J2 spec's last commit); B, §5c as
  it reads now, without it.
- **Pick: A.**
- **Why:** the J2 build's RPI is J2's §5c texts throughout (author choice
  P-A1: §5c at `d7447993` already carries J3's rewordings, such as
  pointers to J3's pages, which J2 must not print). B would print one of
  J3's texts and not the others. §5e *Texts J2 retires* and §5f *Texts J3
  retires* both say J2 keeps the sentence and J3 removes it.
- **Consequence:** J2's help says loss and theft come in a later `mr`,
  which is true until J3; J3's build removes it (its Build impact (8)).
  No plan change.

## Q5: the rehearsal line's "letter <L>: replaced on this card"

- **Options:** A, print it as written, `<L>` and all; B, one clause per
  replaced letter, filled.
- **Pick: A.**
- **Why:** the sentence describes what `mr child --check` prints for any
  replaced letter ("a letter this card replaced prints …"); the spec
  gives fill rules for every other placeholder of the line and none for
  this `<L>`. B would list only this card's replaced letters, while AT27
  prints the same line for a letter replaced on an earlier successor
  (r1 M7), so a filled list could miss letters the run prints.
- **Consequence:** a kit note shows `<L>` as a pattern ("letter <L>:
  replaced on this card"); the user sees "letter D: replaced on this
  card" when they run it. No command fails. No plan change.

## Q6: AT21 *Letters short*'s "joined by "and""

- **Options:** A, " and " between every two items; B, a list ("seat @0,
  seat @1 and …").
- **Pick: A.**
- **Why:** the spec says "joined by "and"" here and "joined as a list"
  everywhere it means the list form; on its own terms it is A. The two
  agree for two items, the common case.
- **Consequence:** with three or more items the refusal reads "seat @0
  and seat @1 and the new person's seat @3". It is a refusal; nothing is
  made. No plan change.

## Q7: `--root-letters`' whitespace and empty items

- **Options:** A, trim each item, refuse an empty item; B, trim and skip
  empty items (as `--seat-map`); C, no trimming.
- **Pick: A.**
- **Why:** the case that matters is the shell split `--root-letters B, D`
  (two words, "B," and "D"): A and C refuse it at the parser naming the
  flag, B reads `B` and takes `D` as the next argument. Between A and C,
  a quoted `" b , d"` has one meaning, and trimming matches how `mr`
  reads `--seat-map`.
- **Consequence:** `--root-letters "B, D"` works; `--root-letters B, D`
  and `B,,D` are refused at the parser. No plan change.

## Q8: AT21's and AT18's added-seat letter from `--seeds` at step 7 (r3 M2)

- **Options:** A, read an added seat's letter from `--seat-map` and
  `--word1` only; B, step 7 also reads `--keys` and `--seeds` into a
  report that is dropped (nothing printed, no stdin, their refusals stay
  step 8's).
- **Pick: B.**
- **Why:** the spec lists the three sources ("from its `--seat-map`,
  `--seeds` or `--word1`"); A drops one of them and would call an heir
  added with `--seeds` alone "named nowhere", giving it an ordinary seed
  instead of the new root's child.
- **Consequence:** an heir added with `--seeds` alone is filled by the new
  root, as the spec says; no new refusal at step 7. No plan change.

## Q9: an addendum given `--root -` that adds no seat (r3 M3)

- **Options:** A, AT21 as for any run; B, with no added seat and no fresh
  letter, AT17 for the first seat of <R> instead.
- **Pick: A.**
- **Why:** AT21's trigger is the flag pair (`--addendum-to` with `--root
  -`), with no exception for an addendum without seats; the *No fresh
  letter at all* exception names "the first seat the addendum run adds",
  which this run lacks. AT21's option (1) tells the user what to do here
  (drop `--root`).
- **Consequence:** in a run no typical holder makes (a root on an
  addendum that adds no one, and with no fresh letter as well), the
  refusal can show "at a free letter ()". Nothing is made either way. No
  plan change.

## Q10: a `--role` value that does not parse, read at step 7 or 8

- **Options:** A, steps 7 and 8 read every value that parses and leave
  the rest to step 10's refusal; B, refuse at step 7 or 8.
- **Pick: A.**
- **Why:** the spec places `--role` parsing at step 10; B moves a refusal
  the spec does not move. With A the run is still refused (by AT21, AT22
  or step 10), and a printed command carries the bad value, so its run
  stops at step 10 naming it.
- **Consequence:** with a malformed role, the first refusal may be AT21
  or AT22 rather than the role's; nothing is made. No plan change.

## Q11: which card AT22's hot clause reads

- **Options:** A, the predecessor (the live base card); B, the new card.
- **Pick: A.**
- **Why:** the clause qualifies <all root seats>, the old root's seats on
  the live set, which are the predecessor's; AT21 reads the same clause
  from the base card; and AT22 prints at step 8, before the new card
  exists.
- **Consequence:** a run dropping `@<h>` still names the hot seat among
  the old root's seats when the old root made its parent. No plan change.

## Q12: the heir plate check for one heir with several new seats, or a letter two heirs list

- **Options:** A, one line per new seat and per heir role listing its
  letter, each distinct line once (seats ascending, then `--role`
  order); B, one line per seat, the first heir role; C, one line per
  seat, duplicates kept.
- **Pick: A.**
- **Why:** the line is per bag: every heir whose bag holds a new seed
  needs it (B drops the second heir of a shared letter), and the same
  heir's line twice says nothing more (C).
- **Consequence:** each heir gets the line once. No row reaches it (every
  row has one new heir seat). No plan change. Observation, not graded and
  not measured: one heir with two new seeds on one card has two ms1
  plates and one `"<NAME>_PLATE"`; it needs a layout a typical kit does
  not reach, and is left to the J2 whole-diff review.

## Critical / Important

None found beyond Q2 (already ⚠ Important, decided B and folded by this
PR).
