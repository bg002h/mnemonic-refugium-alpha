r1 s1: 0C/0I/0M/0N

# Whole-diff review, fold J slice J2 build, r1, slice s1 (texts)

Reviewer: Opus, effort high, a fresh agent. The slice: step C (ec5e69e6) and
step P (10ff7aac), plus the later J2 changes to the same files
(`git diff e6230905..d5a511bd`): `crates/mr-codec/src/{chain_text.rs,
error.rs, kits.rs, guard.rs, chain.rs, fold_j_pages.in,
root_procedures.in}`, `scripts/fold-i-clean-procedures.py`, and their rows
(fj2_pages.rs, fj2_guard.rs, the C rows, the J1/fold I rows that C and P
rewrote). Head e3cfae17, code head d5a511bd. I changed nothing in the build
worktree except this file. Scratch outputs are in `target/review-s1/`. The
mutation worktree `/scratch/code/shibboleth/review-j2-s1` has been removed.

## Verdict

No Critical, Important, Minor or Nit finding in this slice. Every §5e text
the slice composes matches the spec's literal, word for word, in every form I
traced. Every command the slice's texts print has a fixture run that exits as
the text says. Every mutation I made was killed.

## 1. Create-input table (printed commands in this slice)

| Printed by | Command shape | Flags vs `--help` | Run |
|---|---|---|---|
| Page "Adding a person", para 1/3 | `mr verify MR1_CARD --network NET --digest DIGEST` | all exist | fj2_proc_page_adding_a_person: exit 0, first "card digest:" line starts with the 8 digits |
| Same page, step 1 | `mr create --addendum-to` lists the free letters when it refuses a used one | – | my scratch run (A's command, `--word1 @3=` B's word): exit 1, AT15 lists the free letters A, D, E, G…P |
| Same page, step 2 | `mr create --addendum-to` without the new seat's key prints the path | – | my scratch run (A without `--keys` G@3): exit 1, "seat @3 has no key: … exports at m/270028'/1'/3'" |
| Same page, step 3 | `--card`, `--no-other-addenda`, `--root-letters` | all exist | fj2_proc_page_adding_a_person (RSA): exit 0 |
| Page "Replacing a seat" | dry run without the changed seats' keys; `--keys @I=KEY`, `--word1 @I=WORD1`, `--replace @I`, `--root-letters` | all exist | fj2_proc_page_replacing_a_seat: exit 1, prints "seat @2 (letter H): export its key at m/270028'/1'/34'" |
| Page "A new set when letters run out" | `mr create --network NET --shapes FILE --seat-map MAP --round @J=R --keys @J=KEY --role … --sibling OLD_CARD --height H --time T` | all exist | fj2_proc_page_new_set_command_runs: round 1 exits 0; round 0 gives the collision refusal |
| RPI "The first sitting" step 5 and its worked example | `create … --root - --root-first-card …` | exist | fj2_proc_first_sitting_text: exit 0; without the flag, AT23, exit 2 |
| Heir plate check (first card and `_chain`) | `mr verify MR1_CARD --network --set-id --seeds "X_PLATES" --keys "X_BAG_MK1_PLATE_1" "…_2" [--card …]` | `--seeds`/`--keys` multi-value, `--card` exists | fj2_heir_check_two_seats (both fills exit 0; one plate exits 1 and names @6); fi_checklist_j1_heir_plate_check_passes; fj2_heir_check_* (chain form) |
| T20 `verify` line `_chain` | `… --keys "KEY_1" "KEY_2" --card <pred>` | ok | fj2_newroot_carry_over_runs: exit 0 |
| Later-card line | `--root-letters <list>` | exists (`create --help`) | list = mask letters; T11m forces every mask letter onto a seat of the first card, so AT87c cannot refuse the printed list on a chain that holds the first card |
| AT29 | `mr child --network <net> --letters <L>` | exist | fj2_newroot_carry_over_runs runs `child --network testnet --letters E` and exits 0 |
| AT28, rehearsal line | `mr child --check --network <net> <card> [--card …]` | positional `[MR1_CARD]...`, `--card` exist | covered by s4's rows (they run and pass); the texts are pinned |
| AT17 way out, AT32 | `mr procedure a-new-set-when-letters-run-out`, `mr procedure adding-a-person-addendum` | names resolve | `mr procedure <name>` prints each (checked) |

## 2. Case tables (texts the slice composes)

- **AT21** (`chain_text::at21`), compared with spec §5e *AT21*, L22381-22480.
  The forms: option (1) + (2) Room; WithoutRootLetters; NoSeatForNewRoot
  (". A new root would make no seed here…", which drops " without `--root`"
  as the spec's "the text after option (1)'s command reads" says); LettersShort
  (everything after "…every other holder: " is AT17 "for <what>", with no hot
  line); no_room (option (1) dropped, the opener as the spec gives it); eight
  shapes. <file> clause: none / one / several added seats, and root-filled or
  ordinary. Hot: InSeats (H-S part 5, then "; " and the new-root source line
  after the consent clause) and NotInSeats (AT18's hot line, then ". " before
  "make the new root", and H-R with no `--replace @h`). I rendered the two forms
  no row pins (several added seats with H-R, and Letters short with an added
  seat) through the pure function. Both read exactly as the spec composes them.
  The order of the forms (no letters at all → AT17; no root letters; no seat
  for a new root → AT18 when there is no room; letters short; room) matches
  §5e step 7 and the plan's interface.
- **AT22**: the non-empty and empty forms, and the hot clause. Both match
  L22484-22520.
- **AT87c, AT26b, the `--seat-map` kept-seat refusal, AT28, the successor's
  rehearsal line, AT27, AT20, AT32, AT23, AT24, AT25, AT26, the
  `--root-letters` help, ROOT_LETTERS_NEEDED, AT17_WAY_OUT, AT18's lines 1
  to 5, AT29, CONSENT_CLAUSE**: each matches the spec literal. AT28 and the
  rehearsal line print "letter <L>" for one letter and "any of letters <list>"
  for more.
- **The successor command composer**: parts 1, 1b, 2, 3, 4, 4a, 5, 6, 7 in
  order, one space apart, one backtick pair (§5d L21560-21600, §5e item 8,
  part 1b, part 3, part 4a). H-R prints its hot flags alone, and H-K, H-S and
  H-N print "--replace @h" first.
- **The later-card line and AT31**: they go in the creator kit only, AT31 right
  after the later-card line, and <list> holds every mask letter of every root
  of the run, ascending, each once. A new-root successor gets its new root's
  letters. Non-root cards get neither line (fj2_kit_later_card_line_and_at31,
  N's kits).
- **The successor rehearsal line**: the creator kit's last note, only when
  `successor_rehearsal` is non-empty (the caller's condition belongs to s4).
- **The pages**: `mr procedure` lists the six fold J pages in spec order. I
  regenerated `fold_j_pages.in` from the spec with the script, and it is
  byte-identical to the committed file. RPI's four in-place rewordings
  (plan P-A1) match the spec's §5c word for word (fi10_pointer and fj2_proc_*
  read the spec).

## 3. Advice lens

I followed each new page literally (see table 1). Every step the pages describe
behaves as they say: free letters are listed on a used letter, the dry run
prints the path (for an addendum and for a successor), and the move check and
the heir plate check are printed. The later-card line's `--root-letters`
cannot name a letter on no seat of a chain that holds the first card (T11m). On
a new-root successor it names only the new root's letters, which agrees with
AT87c and AT26b (the old letters name retired seats only, and that passes
whether or not they are given). The reworded heir plate check, followed with
one value per plate or with comma-separated ms1 plates, passes. Filled with one
ms1 plate of a two-seed heir, it fails closed and names the seat. AT29's
`mr child` route is runnable. I found no wrong card, wrong seat binding or
unrunnable command.

## 4. False-PASS hunt: mutations

Each mutation was one line in my own detached worktree at e3cfae17, with
`cargo nextest run -p mr-cli --no-fail-fast` (2841 tests). Every one was
killed:

| Mutation | Killed by |
|---|---|
| M1 remove the AT31 push (`kits.rs`) | fi_kits_later_card_line, fj1_first_card_outputs_gain_only_j1_lines, fj2_root_outputs_gain_only_j2_lines, fj2_kit_later_card_line_and_at31 |
| M2 `t20_line_chain` drops <chain cards> | fj2_newroot_carry_over_runs |
| M3 `heir_plate_check_chain` drops <chain cards> | fj2_heir_check_addendum, _new_root_successor, _room_successor_added_seat, _successor |
| M4 `lines_on_chain` passes no chain (`guard.rs`) | fj2_newroot_carry_over_runs |
| M5 the successor rehearsal line never pushed | fj2_t21_at28_privacy_only, _rehearsal_line_successor, _two_roots, _unused_root_plate |
| M6 `any_of_letters` never prints "letter <L>" | fj2_at21_option1_runs, fj2_at22_privacy_replacement_runs, fj2_root_letters_no_seat, fj2_t21_at28_successor_runs, fj2_t21_rehearsal_line_successor |
| M7 part 1b (`--root-letters`) dropped from the command head | 11 fj2_at21_* / fj2_at80 / fj2_flag_root_letters_values rows |

The guard rows build their expected text from literals and the spec, not from
`mr_codec` (OLD/new later-card line, AT31, AT26, `heir_line_q2`).
fj2_capture_base is ignored, and its base is the RED-step capture.

## 5. External protocol facts

None are introduced in this slice. The BIP-85 index line and the paths are
unchanged. AT76's round-0 path `m/270028'/1'/3'` follows §5d's `(32·r + i)'`.

## Already deferred (not re-graded, not counted)

The plan's step C "Not covered" and its deferred minors (r2 M4, r1 M12,
r1 M8, C-Q1, C-Q2) already record that AT21's *Letters short*, its
several-added-seats and *Hot seat not in <seats>* forms, and AT29 inside
AT18's line 2 have no TRACE row. I rendered the first three through the pure
function, and they match the spec, so none is re-graded.

Design line (ungraded): AT21's NotInSeats form puts ". make the new root" (a
lowercase sentence start) after the H-R source line. That is literal to the
spec's ". " rule.
