C=0 I=0 M=2 N=3

# Whole-diff review: JF8 Part A review r2 fold, round 3

**Scope.**
- Refugium `1c597ab3..f716aec7`: RED `34540a08`, GREEN `d2fe24e7`, docs `90f109a5`, report `f716aec7`.
- Toolkit `612f9ffd..956e38c5` (`45-mr.md`).
- Spec: PR 64's items (1) and (7). I read them on origin/master `ee692025`. PR 65 sits on top of the `9dc47c4f` the build adopted; it renumbers the §4 entry's citations and changes only the bag step. Items (1) and (7) are textually unchanged.

**Environment.** Reviewed in worktree `mnemonic-refugium-review-jf8a-r3`, detached at `f716aec7`. Everything ran under `/scratch/code/shibboleth/review-target-jf8a-r3`: the build, the RED tree (its own target dir), the J2 fixtures and the lens harness. That directory has been deleted. A throwaway `examples/r3probe.rs`, used to derive J2's xpubs, was also deleted. `git status` shows 0 lines.

**Bottom line on funds.** I ran 9,344 follow-the-text paths on J2's out-of-order template. No printed reading, when followed literally, gives a card that `mr verify --digest 356f904fdf2fe04e` passes.
- Every wrong-key card reached a path that printed the `--digest` check at least once.
- Every followed **true** reading ends in one of three ways:
  - the honest card (set `6acf48552f68b4cd`);
  - the letter refusal, whose remedy leads to the honest card;
  - a wrong-letters-only card with the honest keys. That is the spec's accepted exposure (a)/(b), when no seed checks the map or `--word1`.
- r2 I-1 is closed: the lead and both tie refusals carry the check for every reading.
- r2 M-1 is closed: no ready map is offered.

## Critical

None.

## Important

None.

## Minor

### M-1. The fold report misstates which RED expectations changed at GREEN.

- **What the report says.** `agent-reports/jf8-A-r2-fold.md` ("RED evidence") says: "One RED expectation changed at GREEN. The singular row …".
- **A second row changed too.** `jf8_a_r2_kit_plates_with_typed_order_map_carry_the_digest_check` (the r2 I-1 row) also changed between `34540a08` and `d2fe24e7`.
  - **At RED:** following the map's readings with the typed-order map minted (`code(&o, 0)`), and the swap was asserted on that card.
  - **At GREEN:**
    - the same run is expected to be **refused** (`code(&o, 1)`, by the map's check);
    - the swap is minted only after the row **drops `--seat-map`**, a step no printed text tells the user to take.
- **Why it changed.** It changed because PR 64 removed the third ("tie at neither seat") reading, and the change is correct. TRACE describes the GREEN behaviour accurately.
- **Why it matters.** The report's claim is wrong, and so is E58's implication that the I-1 path itself is still reproduced. The row now tests "every reading carries the check", not "the review's followed path mints a swap".
- **Fix.** Correct the report sentence; E58 can say the row's path changed with item (1)'s two-reading rule.

### M-2. The generic off-path refusal carries no check, and the tie refusals' "bind it there" cause leads straight into it.

- **The path.** It was reproduced in the lens.
  - The `--word1` tie refusal's second cause is "or the key bound here belongs at typed @x: bind it there". Following it moves a key that sits at seat i's path to typed @x.
  - That key is now off-path at a path that is not its typed number's. `mr` prints the pre-existing generic refusal: "typed @1 (stored @0): plate 3 is at …, not at this seat's path …: export the key at … (the path convention, §3, §4); it is the path of typed @0: bind it `@0=` only if that key's holder belongs at typed @0 …".
  - That text names no `--digest`.
- **Where it occurs.** It is reached from `w1-typed-all` / `w1-stored-all` with all seeds, the co-signers' seeds, or alice+victor (15 cases).
- **Following its readings** (1,518 extra paths):
  - 33 wrong-key and 2 wrong-letter cards;
  - 9 of the wrong-key cards pass `verify --seeds`;
  - 0 pass `--digest`.
- **Why only Minor:**
  - The tie refusal one step earlier ends "whichever it is, check the card the corrected run mints: … `mr verify --digest` …", and the corrected run is this one.
  - The plate lead also printed the check.
  - So no path lacks a digest pointer. This is a gap only in the brief's "every refusal names `--digest`".
- **Fix (either):**
  - make the tie refusal's cause 2 complete, e.g. "bind it there, re-minted at that seat's path" or "move the key bound at typed @x too";
  - or add the check to the generic refusal when it is reached on a template typed out of order.

## Nit

- **N-1. A PR 64 form is printed without its parentheses, and the change is not recorded.**
  - PR 64 (§4) gives the deferred bind as "(bind it `@<j′>=` only once seat @<j′>'s own key is moved)".
  - The build prints "…; if that holder is typed @4, bind it `@4=` only once typed @4's own key is moved" (`platelead.rs` `text::readings`).
  - E58 item 6 and FOLLOWUPS (b) record "seat" → "typed", but not the dropped parentheses.
- **N-2. Bare `<x>` in the new prose.**
  - E58 adds "before you use it: <d> is this kit's digest" and "<d> the card's digest". `<d>` is a valid HTML tag name, so GitHub swallows it.
  - E58 item 6 and FOLLOWUPS (b) have "seat @<j′>" outside code spans. That violates the no-bare-`<x>` rule, though `<j′>` renders literally.
  - The manual has none, and no double-backtick span in the added manual text ends in a backtick (9 spans checked by script).
- **N-3. Fallback texts that neither PR 64 nor E58 spell out.** Both fallbacks are printed when no tie gives the seed's letter a seat (`at == None`):
  - `seating::map_refusal`: "belongs at the seat of letter L, which the map gives no seat: bind it there";
  - `word1_refusal`: "belongs at the seat of letter L: bind it there".

  The same applies to the plate lead's kit-line pattern, which is printed literally as "'kit mk1 plate for seat @i (typed @j): …'" for the spec's `@<i>`/`@<j>`. That is a reasonable reading, but it is unrecorded.

## Lens 1: PR 64 fidelity

| text | spec (origin/master §4 / §5c / §7 / §7a) | binary | verdict |
|---|---|---|---|
| plate lead, plural and singular | §4 L9860-9878 | `text::lead` | exact (singular fills PR 64's "…" with the plural's clauses) |
| unnamed plate line | "re-mint it at <path> from the key its signer exports there; if it is `mr`'s kit plate, bind it `@<j′>=`" | `text::unknown` | exact |
| seed-named line | "(seed <n>'s key, letter <L>)", "if heidi (seed A) is typed @<j>, re-mint/export it at <path>; if that holder is typed @<j′>, bind it `@<j′>=`", "seed <L>'s holder" | `text::seed_key`, `who`, `readings` | exact; deferred bind is N-1 |
| ties | "the seat map puts seed <L> at stored @<s>, typed @<t>" / "`--word1` ties seed <L> to typed @<t>, stored @<s>"; the tie's reading named, the other "if the tie counts the seats in the other order" | `map_tie`, `word1_tie`, `as_read`, `other_order` | exact; marks are a recorded reading (E58 7) |
| `SeatMapDisagreesSeed`, out of order | §4 L9938-9944 | `seating::map_refusal` | exact, plus the recorded check tail |
| `Word1Disagrees` vs seed, out of order | §4 L9944-9948 | `word1_refusal` | exact, plus the check tail |
| `--word1` vs map, out of order | named, not spelled (§5c L11416) | `word1_refusal` | recorded (FOLLOWUPS (c)) |
| plate-lead and tie-refusal check | beyond PR 64 | `text::check`, `check_tail` | recorded (FOLLOWUPS (a)) |
| re-mint note, create and upgrade | §7 L18056-18060, L18074-18077: "…, set id S; check the re-minted card with `mr verify MR1_CARD --network <net> --digest <digest>` before you use it: <digest> is this kit's digest, never the one the re-mint itself prints)" | `kits::remint_note` | exact; the digest is the card's own on a move. All 12 snapshot changes are this one line, each with its own digest (script) |
| order of the run | §7 L18297-18302: seeds, then the letters' inputs, then the off-path refusal | `create.rs` `run_numbered` | matches; the record lead waits too |
| (7) `address` | no migrating lines and no rows past E_0 (§7 L20260-20265) | `handout::migrating_lines` | matches |
| (7) `current` | "slot s is an open row at epoch E, and slot 0 has no member here: move this row's funds to a new set (§7a 'Moving to a new set')" | `current::migration_line` | exact |

**Every test items (1) and (7) name exists.**
- **(1):**
  - J2 N1 holder plates → `jf8_a_r2_seed_named_lines_…` and `jf8_r8_1_*`;
  - R7-18's kit plates with all seeds and no map → `jf8_a_r1_seeded_kit_plates_…`;
  - r249 (a) → `jf8_a_r1_typed_order_seat_map_…` / `jf8_a_r2_seat_map_refusal_…`;
  - (b) → `jf8_a_r1_word1_in_stored_numbering_…` / `jf8_a_r2_word1_tie_…`;
  - (c) → `jf8_a_r2_seed_named_lines_…`;
  - (d) → `jf8_r8_1_seat_map_marks_the_kit_reading_…` and `jf8_a_r2_right_map_after_a_wrong_remint_…`;
  - records and mixed sets → `jf8_a_r2_record_lead_…` and `…_mixed_set_…`;
  - both tie refusals → `…_seat_map_refusal_…`, `…_word1_refusal_…` and `m13a_fold_typed_word1`;
  - the re-mint note and a moved kit → `…_remint_note_…` and `…_moved_kit_…`;
  - the swapped `--role` pair → `…_swapped_role_pair_…`;
  - `jf7_items.rs`' R7-18 row re-pinned.
- **(7):**
  - N2 with `--check-all-epochs` → `jf8_r8_11_height_card_open_is_decided_…`;
  - the time card "open: no" → `jf8_r8_11_time_card_…`;
  - address at 7613 and `--slot 0` invalid → `jf8_r8_11_address_past_slot_0_…`;
  - open past E_0 with no migrating lines → `jf8_a_r2_open_refusal_past_slot_0_…` and `jf8_r8_11_open_handout_…`;
  - `current` → `jf8_a_r2_current_open_row_…`.

## Lens 2: case table (J2, every printed reading followed)

**Setup.**
- **Template.** `wsh(or_d(multi(2,@1,@2,@0),or_i(and_v(v:pkh(@4),older(52560)),and_v(v:pkh(@3),after(1300000)))))`.
  - Typed: alice C @0, bob I @1, carol E @2, heidi A @3, victor J @4.
  - Stored order: typed @1, @2, @0, @4, @3.
  - Honest card: set `6acf48552f68b4cd`, digest `356f904fdf2fe04e`. It was reproduced first.
- **Fixtures.** Plates were minted with `mk` 0.13.0 at each of the 5 paths for each of the 5 seeds (`seedsc.txt`), on stub `4e50fe02`.
- **Plate kinds:**
  - `holder-typed`: each holder's plate at their typed number's path, bound `@j`;
  - `kit-by-stored`: `mr`'s kit plates bound by stored number;
  - `kit-by-typed`: honest.
- **Inputs:**
  - `map-stored` I,E,C,J,A; `map-typed` C,I,E,A,J;
  - `w1-*-heirs` / `w1-*-all`: `--word1` for the heirs or all, numbered typed or stored;
  - `ms`/`mt` + `w1t`/`w1s`: the map plus the heirs' `--word1`.
- **How each run was followed.**
  - **Plate refusals** (plate lead, record lead, or the generic off-path refusal): every combination of every line's printed readings, re-mints minted from the key's owner at the printed path.
  - **Tie refusals:** both causes.
    - The input counted in the other order, in both directions of the permutation.
    - "bind it there", both as a literal move and as a swap.
  - **Depth:** up to 4.
  - **Checks:** every card was checked with `mr verify --seeds <all five>` and `mr verify --digest 356f904fdf2fe04e`.
  - **"True trail":** the reading that matches the plate kind, and the reorder that restores the honest input.
| plates as bound | seeds | input | endpoints | honest | wrong keys | wrong letters only | wrong passing `verify --seeds` | wrong passing `--digest` | true trail ends |
|---|---|---|---|---|---|---|---|---|---|
| holder-typed | none | nomap | 32 | 0 | 0 | 0 | 0 | 0 | letter refusal |
| holder-typed | none | map-stored | 32 | 1 | 3 | 0 | 0 | 0 | honest |
| holder-typed | none | map-typed | 32 | 0 | 3 | 1 | 1 | 0 | wrong-letters |
| holder-typed | none | w1-typed-heirs | 32 | 0 | 0 | 0 | 0 | 0 | letter refusal |
| holder-typed | none | w1-stored-heirs | 32 | 0 | 0 | 0 | 0 | 0 | letter refusal |
| holder-typed | none | w1-typed-all | 32 | 1 | 3 | 0 | 0 | 0 | honest |
| holder-typed | none | w1-stored-all | 32 | 0 | 3 | 1 | 0 | 0 | wrong-letters |
| holder-typed | none | ms+w1t | 32 | 1 | 3 | 0 | 0 | 0 | honest |
| holder-typed | none | mt+w1t | 44 | 1 | 12 | 3 | 2 | 0 | honest |
| holder-typed | none | ms+w1s | 44 | 2 | 12 | 2 | 1 | 0 | honest ×2 |
| holder-typed | heirs | nomap | 32 | 0 | 0 | 0 | 0 | 0 | letter refusal |
| holder-typed | heirs | map-stored | 34 | 1 | 5 | 0 | 1 | 0 | honest |
| holder-typed | heirs | map-typed | 34 | 1 | 4 | 1 | 1 | 0 | honest |
| holder-typed | heirs | w1-typed-heirs | 50 | 0 | 0 | 0 | 0 | 0 | letter refusal |
| holder-typed | heirs | w1-stored-heirs | 50 | 0 | 0 | 0 | 0 | 0 | letter refusal ×2 |
| holder-typed | heirs | w1-typed-all | 50 | 2 | 10 | 0 | 2 | 0 | honest |
| holder-typed | heirs | w1-stored-all | 50 | 2 | 8 | 2 | 2 | 0 | honest |
| holder-typed | heirs | ms+w1t | 86 | 2 | 10 | 0 | 2 | 0 | honest |
| holder-typed | heirs | mt+w1t | 140 | 6 | 36 | 6 | 10 | 0 | honest |
| holder-typed | heirs | ms+w1s | 140 | 8 | 36 | 4 | 8 | 0 | honest ×2 |
| holder-typed | cosigners | nomap | 32 | 0 | 0 | 0 | 0 | 0 | letter refusal |
| holder-typed | cosigners | map-stored | 38 | 1 | 7 | 0 | 3 | 0 | honest |
| holder-typed | cosigners | map-typed | 38 | 2 | 5 | 1 | 2 | 0 | honest |
| holder-typed | cosigners | w1-typed-heirs | 32 | 1 | 3 | 0 | 1 | 0 | honest |
| holder-typed | cosigners | w1-stored-heirs | 32 | 0 | 3 | 1 | 2 | 0 | wrong-letters |
| holder-typed | cosigners | w1-typed-all | 74 | 1 | 9 | 0 | 4 | 0 | honest |
| holder-typed | cosigners | w1-stored-all | 116 | 3 | 12 | 1 | 5 | 0 | honest |
| holder-typed | cosigners | ms+w1t | 56 | 1 | 7 | 0 | 3 | 0 | honest |
| holder-typed | cosigners | mt+w1t | 114 | 6 | 26 | 4 | 12 | 0 | honest |
| holder-typed | cosigners | ms+w1s | 114 | 6 | 28 | 2 | 12 | 0 | honest ×2 |
| holder-typed | all | nomap | 32 | 1 | 3 | 0 | 3 | 0 | honest |
| holder-typed | all | map-stored | 49 | 1 | 5 | 0 | 5 | 0 | honest |
| holder-typed | all | map-typed | 49 | 2 | 4 | 0 | 4 | 0 | honest |
| holder-typed | all | w1-typed-heirs | 50 | 2 | 10 | 0 | 10 | 0 | honest |
| holder-typed | all | w1-stored-heirs | 50 | 4 | 8 | 0 | 8 | 0 | honest ×2 |
| holder-typed | all | w1-typed-all | 122 | 2 | 7 | 0 | 7 | 0 | honest |
| holder-typed | all | w1-stored-all | 146 | 4 | 6 | 0 | 6 | 0 | honest |
| holder-typed | all | ms+w1t | 115 | 2 | 3 | 0 | 3 | 0 | honest |
| holder-typed | all | mt+w1t | 175 | 7 | 14 | 0 | 14 | 0 | honest |
| holder-typed | all | ms+w1s | 175 | 8 | 13 | 0 | 13 | 0 | honest ×2 |
| holder-typed | heidi | nomap | 32 | 0 | 0 | 0 | 0 | 0 | letter refusal |
| holder-typed | heidi | map-stored | 34 | 1 | 5 | 0 | 1 | 0 | honest |
| holder-typed | heidi | map-typed | 34 | 1 | 4 | 1 | 1 | 0 | honest |
| holder-typed | heidi | w1-typed-heirs | 50 | 0 | 0 | 0 | 0 | 0 | letter refusal |
| holder-typed | heidi | w1-stored-heirs | 50 | 0 | 0 | 0 | 0 | 0 | letter refusal ×2 |
| holder-typed | heidi | w1-typed-all | 50 | 2 | 10 | 0 | 2 | 0 | honest |
| holder-typed | heidi | w1-stored-all | 50 | 2 | 8 | 2 | 2 | 0 | honest |
| holder-typed | heidi | ms+w1t | 86 | 2 | 10 | 0 | 2 | 0 | honest |
| holder-typed | heidi | mt+w1t | 140 | 6 | 36 | 6 | 10 | 0 | honest |
| holder-typed | heidi | ms+w1s | 140 | 8 | 36 | 4 | 8 | 0 | honest ×2 |
| holder-typed | alice+victor | nomap | 32 | 0 | 0 | 0 | 0 | 0 | letter refusal |
| holder-typed | alice+victor | map-stored | 49 | 1 | 5 | 0 | 5 | 0 | honest |
| holder-typed | alice+victor | map-typed | 49 | 2 | 4 | 0 | 4 | 0 | honest |
| holder-typed | alice+victor | w1-typed-heirs | 50 | 0 | 0 | 0 | 0 | 0 | letter refusal |
| holder-typed | alice+victor | w1-stored-heirs | 50 | 0 | 0 | 0 | 0 | 0 | letter refusal ×2 |
| holder-typed | alice+victor | w1-typed-all | 119 | 2 | 11 | 0 | 7 | 0 | honest |
| holder-typed | alice+victor | w1-stored-all | 140 | 4 | 10 | 0 | 6 | 0 | honest |
| holder-typed | alice+victor | ms+w1t | 115 | 2 | 3 | 0 | 3 | 0 | honest |
| holder-typed | alice+victor | mt+w1t | 175 | 7 | 14 | 0 | 14 | 0 | honest |
| holder-typed | alice+victor | ms+w1s | 175 | 8 | 13 | 0 | 13 | 0 | honest ×2 |
| kit-by-stored | none | nomap | 32 | 0 | 0 | 0 | 0 | 0 | letter refusal |
| kit-by-stored | none | map-stored | 32 | 1 | 3 | 0 | 0 | 0 | honest |
| kit-by-stored | none | map-typed | 32 | 0 | 3 | 1 | 0 | 0 | wrong-letters |
| kit-by-stored | none | w1-typed-heirs | 32 | 0 | 0 | 0 | 0 | 0 | letter refusal |
| kit-by-stored | none | w1-stored-heirs | 32 | 0 | 0 | 0 | 0 | 0 | letter refusal |
| kit-by-stored | none | w1-typed-all | 32 | 1 | 3 | 0 | 0 | 0 | honest |
| kit-by-stored | none | w1-stored-all | 32 | 0 | 3 | 1 | 1 | 0 | wrong-letters |
| kit-by-stored | none | ms+w1t | 32 | 1 | 3 | 0 | 0 | 0 | honest |
| kit-by-stored | none | mt+w1t | 44 | 1 | 12 | 3 | 1 | 0 | honest |
| kit-by-stored | none | ms+w1s | 44 | 2 | 12 | 2 | 1 | 0 | honest ×2 |
| kit-by-stored | heirs | nomap | 32 | 0 | 0 | 0 | 0 | 0 | letter refusal |
| kit-by-stored | heirs | map-stored | 34 | 1 | 5 | 0 | 1 | 0 | honest |
| kit-by-stored | heirs | map-typed | 34 | 1 | 4 | 1 | 1 | 0 | honest |
| kit-by-stored | heirs | w1-typed-heirs | 50 | 0 | 0 | 0 | 0 | 0 | letter refusal |
| kit-by-stored | heirs | w1-stored-heirs | 50 | 0 | 0 | 0 | 0 | 0 | letter refusal ×2 |
| kit-by-stored | heirs | w1-typed-all | 50 | 2 | 10 | 0 | 2 | 0 | honest |
| kit-by-stored | heirs | w1-stored-all | 50 | 2 | 8 | 2 | 2 | 0 | honest |
| kit-by-stored | heirs | ms+w1t | 86 | 2 | 10 | 0 | 2 | 0 | honest |
| kit-by-stored | heirs | mt+w1t | 140 | 6 | 36 | 6 | 10 | 0 | honest |
| kit-by-stored | heirs | ms+w1s | 140 | 8 | 36 | 4 | 8 | 0 | honest ×2 |
| kit-by-stored | cosigners | nomap | 32 | 0 | 0 | 0 | 0 | 0 | letter refusal |
| kit-by-stored | cosigners | map-stored | 38 | 1 | 7 | 0 | 3 | 0 | honest |
| kit-by-stored | cosigners | map-typed | 44 | 2 | 9 | 1 | 4 | 0 | honest |
| kit-by-stored | cosigners | w1-typed-heirs | 32 | 1 | 3 | 0 | 1 | 0 | honest |
| kit-by-stored | cosigners | w1-stored-heirs | 32 | 0 | 3 | 1 | 2 | 0 | wrong-letters |
| kit-by-stored | cosigners | w1-typed-all | 74 | 1 | 9 | 0 | 4 | 0 | honest |
| kit-by-stored | cosigners | w1-stored-all | 74 | 3 | 6 | 1 | 2 | 0 | honest |
| kit-by-stored | cosigners | ms+w1t | 56 | 1 | 7 | 0 | 3 | 0 | honest |
| kit-by-stored | cosigners | mt+w1t | 128 | 6 | 30 | 4 | 14 | 0 | honest |
| kit-by-stored | cosigners | ms+w1s | 114 | 6 | 28 | 2 | 12 | 0 | honest ×2 |
| kit-by-stored | all | nomap | 32 | 1 | 3 | 0 | 3 | 0 | honest |
| kit-by-stored | all | map-stored | 49 | 1 | 5 | 0 | 5 | 0 | honest |
| kit-by-stored | all | map-typed | 52 | 2 | 4 | 0 | 4 | 0 | honest |
| kit-by-stored | all | w1-typed-heirs | 50 | 2 | 10 | 0 | 10 | 0 | honest |
| kit-by-stored | all | w1-stored-heirs | 50 | 4 | 8 | 0 | 8 | 0 | honest ×2 |
| kit-by-stored | all | w1-typed-all | 122 | 2 | 7 | 0 | 7 | 0 | honest |
| kit-by-stored | all | w1-stored-all | 122 | 4 | 5 | 0 | 5 | 0 | honest |
| kit-by-stored | all | ms+w1t | 115 | 2 | 3 | 0 | 3 | 0 | honest |
| kit-by-stored | all | mt+w1t | 182 | 7 | 15 | 0 | 15 | 0 | honest |
| kit-by-stored | all | ms+w1s | 175 | 8 | 13 | 0 | 13 | 0 | honest ×2 |
| kit-by-stored | heidi | nomap | 32 | 0 | 0 | 0 | 0 | 0 | letter refusal |
| kit-by-stored | heidi | map-stored | 34 | 1 | 5 | 0 | 1 | 0 | honest |
| kit-by-stored | heidi | map-typed | 34 | 1 | 4 | 1 | 1 | 0 | honest |
| kit-by-stored | heidi | w1-typed-heirs | 50 | 0 | 0 | 0 | 0 | 0 | letter refusal |
| kit-by-stored | heidi | w1-stored-heirs | 50 | 0 | 0 | 0 | 0 | 0 | letter refusal ×2 |
| kit-by-stored | heidi | w1-typed-all | 50 | 2 | 10 | 0 | 2 | 0 | honest |
| kit-by-stored | heidi | w1-stored-all | 50 | 2 | 8 | 2 | 2 | 0 | honest |
| kit-by-stored | heidi | ms+w1t | 86 | 2 | 10 | 0 | 2 | 0 | honest |
| kit-by-stored | heidi | mt+w1t | 140 | 6 | 36 | 6 | 10 | 0 | honest |
| kit-by-stored | heidi | ms+w1s | 140 | 8 | 36 | 4 | 8 | 0 | honest ×2 |
| kit-by-stored | alice+victor | nomap | 32 | 0 | 0 | 0 | 0 | 0 | letter refusal |
| kit-by-stored | alice+victor | map-stored | 49 | 1 | 5 | 0 | 5 | 0 | honest |
| kit-by-stored | alice+victor | map-typed | 52 | 2 | 4 | 0 | 4 | 0 | honest |
| kit-by-stored | alice+victor | w1-typed-heirs | 50 | 0 | 0 | 0 | 0 | 0 | letter refusal |
| kit-by-stored | alice+victor | w1-stored-heirs | 50 | 0 | 0 | 0 | 0 | 0 | letter refusal ×2 |
| kit-by-stored | alice+victor | w1-typed-all | 119 | 2 | 11 | 0 | 7 | 0 | honest |
| kit-by-stored | alice+victor | w1-stored-all | 119 | 4 | 9 | 0 | 5 | 0 | honest |
| kit-by-stored | alice+victor | ms+w1t | 115 | 2 | 3 | 0 | 3 | 0 | honest |
| kit-by-stored | alice+victor | mt+w1t | 182 | 7 | 15 | 0 | 15 | 0 | honest |
| kit-by-stored | alice+victor | ms+w1s | 175 | 8 | 13 | 0 | 13 | 0 | honest ×2 |
| kit-by-typed | none | nomap | 1 | 0 | 0 | 0 | 0 | 0 | letter refusal |
| kit-by-typed | none | map-stored | 1 | 1 | 0 | 0 | 0 | 0 | honest |
| kit-by-typed | none | map-typed | 1 | 0 | 0 | 1 | 0 | 0 | wrong-letters |
| kit-by-typed | none | w1-typed-heirs | 1 | 0 | 0 | 0 | 0 | 0 | letter refusal |
| kit-by-typed | none | w1-stored-heirs | 1 | 0 | 0 | 0 | 0 | 0 | letter refusal |
| kit-by-typed | none | w1-typed-all | 1 | 1 | 0 | 0 | 0 | 0 | honest |
| kit-by-typed | none | w1-stored-all | 1 | 0 | 0 | 1 | 0 | 0 | wrong-letters |
| kit-by-typed | none | ms+w1t | 1 | 1 | 0 | 0 | 0 | 0 | honest |
| kit-by-typed | none | mt+w1t | 4 | 1 | 0 | 3 | 0 | 0 | honest |
| kit-by-typed | none | ms+w1s | 4 | 2 | 0 | 2 | 0 | 0 | honest ×2 |
| kit-by-typed | heirs | nomap | 1 | 0 | 0 | 0 | 0 | 0 | letter refusal |
| kit-by-typed | heirs | map-stored | 1 | 1 | 0 | 0 | 0 | 0 | honest |
| kit-by-typed | heirs | map-typed | 2 | 1 | 0 | 1 | 0 | 0 | honest |
| kit-by-typed | heirs | w1-typed-heirs | 1 | 0 | 0 | 0 | 0 | 0 | letter refusal |
| kit-by-typed | heirs | w1-stored-heirs | 13 | 0 | 0 | 0 | 0 | 0 | letter refusal ×2 |
| kit-by-typed | heirs | w1-typed-all | 1 | 1 | 0 | 0 | 0 | 0 | honest |
| kit-by-typed | heirs | w1-stored-all | 13 | 2 | 2 | 2 | 0 | 0 | honest |
| kit-by-typed | heirs | ms+w1t | 1 | 1 | 0 | 0 | 0 | 0 | honest |
| kit-by-typed | heirs | mt+w1t | 58 | 5 | 2 | 5 | 0 | 0 | honest |
| kit-by-typed | heirs | ms+w1s | 58 | 6 | 2 | 4 | 0 | 0 | honest ×2 |
| kit-by-typed | cosigners | nomap | 1 | 0 | 0 | 0 | 0 | 0 | letter refusal |
| kit-by-typed | cosigners | map-stored | 1 | 1 | 0 | 0 | 0 | 0 | honest |
| kit-by-typed | cosigners | map-typed | 5 | 2 | 0 | 2 | 0 | 0 | honest |
| kit-by-typed | cosigners | w1-typed-heirs | 1 | 1 | 0 | 0 | 0 | 0 | honest |
| kit-by-typed | cosigners | w1-stored-heirs | 1 | 0 | 0 | 1 | 0 | 0 | wrong-letters |
| kit-by-typed | cosigners | w1-typed-all | 1 | 1 | 0 | 0 | 0 | 0 | honest |
| kit-by-typed | cosigners | w1-stored-all | 49 | 3 | 1 | 4 | 0 | 0 | honest |
| kit-by-typed | cosigners | ms+w1t | 1 | 1 | 0 | 0 | 0 | 0 | honest |
| kit-by-typed | cosigners | mt+w1t | 40 | 6 | 0 | 4 | 0 | 0 | honest |
| kit-by-typed | cosigners | ms+w1s | 28 | 6 | 0 | 2 | 0 | 0 | honest ×2 |
| kit-by-typed | all | nomap | 1 | 1 | 0 | 0 | 0 | 0 | honest |
| kit-by-typed | all | map-stored | 1 | 1 | 0 | 0 | 0 | 0 | honest |
| kit-by-typed | all | map-typed | 8 | 2 | 0 | 0 | 0 | 0 | honest |
| kit-by-typed | all | w1-typed-heirs | 1 | 1 | 0 | 0 | 0 | 0 | honest |
| kit-by-typed | all | w1-stored-heirs | 13 | 4 | 2 | 0 | 2 | 0 | honest ×2 |
| kit-by-typed | all | w1-typed-all | 1 | 1 | 0 | 0 | 0 | 0 | honest |
| kit-by-typed | all | w1-stored-all | 61 | 3 | 1 | 0 | 1 | 0 | honest |
| kit-by-typed | all | ms+w1t | 1 | 1 | 0 | 0 | 0 | 0 | honest |
| kit-by-typed | all | mt+w1t | 86 | 6 | 0 | 0 | 0 | 0 | honest |
| kit-by-typed | all | ms+w1s | 64 | 6 | 0 | 0 | 0 | 0 | honest ×2 |
| kit-by-typed | heidi | nomap | 1 | 0 | 0 | 0 | 0 | 0 | letter refusal |
| kit-by-typed | heidi | map-stored | 1 | 1 | 0 | 0 | 0 | 0 | honest |
| kit-by-typed | heidi | map-typed | 2 | 1 | 0 | 1 | 0 | 0 | honest |
| kit-by-typed | heidi | w1-typed-heirs | 1 | 0 | 0 | 0 | 0 | 0 | letter refusal |
| kit-by-typed | heidi | w1-stored-heirs | 13 | 0 | 0 | 0 | 0 | 0 | letter refusal ×2 |
| kit-by-typed | heidi | w1-typed-all | 1 | 1 | 0 | 0 | 0 | 0 | honest |
| kit-by-typed | heidi | w1-stored-all | 13 | 2 | 2 | 2 | 0 | 0 | honest |
| kit-by-typed | heidi | ms+w1t | 1 | 1 | 0 | 0 | 0 | 0 | honest |
| kit-by-typed | heidi | mt+w1t | 58 | 5 | 2 | 5 | 0 | 0 | honest |
| kit-by-typed | heidi | ms+w1s | 58 | 6 | 2 | 4 | 0 | 0 | honest ×2 |
| kit-by-typed | alice+victor | nomap | 1 | 0 | 0 | 0 | 0 | 0 | letter refusal |
| kit-by-typed | alice+victor | map-stored | 1 | 1 | 0 | 0 | 0 | 0 | honest |
| kit-by-typed | alice+victor | map-typed | 8 | 2 | 0 | 0 | 0 | 0 | honest |
| kit-by-typed | alice+victor | w1-typed-heirs | 1 | 0 | 0 | 0 | 0 | 0 | letter refusal |
| kit-by-typed | alice+victor | w1-stored-heirs | 13 | 0 | 0 | 0 | 0 | 0 | letter refusal ×2 |
| kit-by-typed | alice+victor | w1-typed-all | 1 | 1 | 0 | 0 | 0 | 0 | honest |
| kit-by-typed | alice+victor | w1-stored-all | 58 | 3 | 3 | 0 | 1 | 0 | honest |
| kit-by-typed | alice+victor | ms+w1t | 1 | 1 | 0 | 0 | 0 | 0 | honest |
| kit-by-typed | alice+victor | mt+w1t | 86 | 6 | 0 | 0 | 0 | 0 | honest |
| kit-by-typed | alice+victor | ms+w1s | 64 | 6 | 0 | 0 | 0 | 0 | honest ×2 |
| **total** | | | **9344** | **367** | **1001** | **128** | **454** | **0** | |

**Totals: 9,344 endpoints.**
- **Cards:** 367 honest, 1,001 wrong-key, 128 wrong-letters-only.
- **`verify --seeds`:** 454 wrong cards pass it.
- **`--digest`:** **0** wrong cards pass it.
- **Refusals:** the rest of the endpoints. The terminal refusals are all "given twice", "has no letter", or the depth limit on map-reorder ping-pong.
- **The `--digest` pointer on every minting path:**
  - Every wrong-key card was minted on a path whose texts include the plate lead or a tie refusal, and both name `mr verify --digest`.
  - The only cards minted with no text at all are 3 `kit-by-typed` wrong-letters-only cards: no seeds or co-signers' seeds, with a typed-order map or stored-numbered `--word1`. That is the spec's accepted exposure (a)/(b). `verify --seeds` refuses each with all five seeds, and `--digest` refuses each too.
- **True trails.** In 9 cases the true trail ends in a wrong-letters-only card. Each has no seed for the mis-numbered seats, which is exposure (a)/(b). Elsewhere the true trail ends at the honest card or at the letter refusal ("give its seed in `--seeds`, or `--seat-map`, or `--word1 @1=WORD`"), whose correct input mints the honest card.
- **The r2 I-1 input** (kit plates by stored number, all seeds, typed-order map): 52 endpoints. 4 are wrong-key cards; all 4 pass `--seeds`, none passes `--digest`, and every one of their paths names `--digest`.

## Lens 2: advice table

| Advice text | Followed when true | Followed when false |
|---|---|---|
| Plate lead: "if each holder minted … re-mint each at its stored seat's path, as below" | honest | swap; `--digest` refuses; the lead names the check |
| Plate lead: "if they are the kit plates `mr` printed, … bind each by the typed number its line names" | honest | swap; `--digest` refuses; the lead names the check |
| Lead close: "whichever reading you follow, check the card it mints: in a re-mint, by `mr verify --digest` with the card's digest from the kit notes, …" | `mr verify CARD --network testnet --digest 356f…` exits 0 | exits 1 on every wrong card (0 of 1,129 pass) |
| Line: "if heidi (seed A) is typed @j[ (as the tie reads / if the tie counts …)], re-mint it at W" | honest | swap; `--digest` refuses |
| Line: "if that holder is typed @j′[ …], bind it `@j′=`" | honest | swap; `--digest` refuses |
| Unnamed line: "re-mint it at W from the key its signer exports there; if it is `mr`'s kit plate, bind it `@j′=`" | honest | swap; `--digest` refuses |
| Tie refusal: "either the map / `--word1 @j` counts the seats in the other order (`mr units` prints both)" | honest (one direction) | swap or a ping-pong refusal; the refusal ends with the check |
| Tie refusal: "or the key bound here belongs at typed @x[, where the map puts letter L]: bind it there" | — (keys true ⇒ never the cause on a true trail) | "given twice" (a literal move), a swap, or the generic off-path refusal (M-2); every card is refused by `--digest`; the refusal names the check |
| Tie refusal: "(a map from your kit notes is in the stored order already)" | correct | — |
| Re-mint note: "check the re-minted card with `mr verify MR1_CARD --network testnet --digest 356f904fdf2fe04e` before you use it" | exits 0 | exits 1 (swap digest `3b5b2b3590217551`) |
| Generic off-path refusal (pre-existing): "export the key at W …; bind it `@x=` only if that key's holder belongs at typed @x" | — | swaps, 9 of which pass `--seeds`, 0 of which pass `--digest`; no check printed here (M-2) |
| Letter refusal: "give its seed in `--seeds`, or `--seat-map`, or `--word1 @1=WORD`" | honest with the right input | wrong letters only with a mis-numbered input and no seed (exposure (a)/(b)); `--digest` refuses |

**r2 M-1.** No refusal offers a ready value that mints a swap without naming `--digest` beside it.
- Both tie refusals end with the check.
- The only concrete value left is the "typed @x" of the binding cause, and it carries the same check.

**Shells.** I ran the printed `mr verify <card strings> --network testnet --digest <d>` in bash, fish, zsh and dash 0.5.13.5 (`/nix/store/2vczwa…-dash-0.5.13.5`).
- Each exits 0 with the honest digest and 1 with the swap's.
- `--seat-map I,E,C,J,A`, `--word1 @3=aisle`, `@4=` and `@0=mk1…` tokenize identically in all four shells (checked with `printf '%s|'`).

## Verified

- **Lens 3 (RED-ness).** I archived `34540a08` (tests only; the code is `1c597ab3`'s) and built it in its own target dir.
  - All 17 `jf8_a_r2_*` rows fail.
  - Each fails at its own content assertion:
    - lead/check: `:1063`, `:1096`, `:1121`, `:1287`, `:1473`;
    - line forms: `:1160`, `:1193`, `:1219`, `:1252`, `:1317`;
    - refusal texts: `:1354`, `:1391`, `:1522`;
    - re-mint note: `:1411`, `:1439`;
    - (7): `:1593`, `:1630`.
- **Re-pins.** Read in full; none weakens an assertion.
  - The r1 rows trade withdrawn text for PR 64's.
  - The removed `offered_map` equality goes with the withdrawn offer, and the rows still mint the honest card with the stored map.
  - The vectors equal `a7305fdd`'s (`git diff a7305fdd f716aec7 -- …/vectors` is empty).
  - One RED expectation change is not reported (M-1).
- **TRACE.**
  - Every Counts row's columns sum to its Rows, and the columns sum to the Total: 2509, P 905 (script).
  - The 37 JF8 TRACE names equal the 34 `jf8_items.rs` test fns plus the 3 `jf8_codec.rs` library rows.
  - All 37 ran and passed in the suite.
- **E58, FOLLOWUPS and the manual against the binary.**
  - The lead, line, tie, refusal, re-mint-note and `current` texts in E58 and `45-mr.md` match the binary's J2 output.
  - FOLLOWUPS records spec-thread items (a)-(c) with an owning phase.
  - Gaps: N-1, N-2, N-3.
- **Lens 4.**
  - `cargo nextest run --locked --no-fail-fast` at `f716aec7`: **3187 run, 3187 passed, 31 skipped**.
  - `cargo clippy --locked --all-targets -- -D warnings`: exit 0.
  - I did not rerun the Core rows, as they are settled (31/31).
