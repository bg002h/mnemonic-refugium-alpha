**⚠ r3: 0C/3I/4M/1N**

# Review r3 (FINAL) of the W-14 stage 3 spec

Reviewer: independent adversarial, Opus. Worktree `/scratch/cache/wt-mr-w14s3-spec`,
branch `spec/w14-stage3`, head `8540ba77`, base `e329ab29`. Read-only; mr master
built in `/scratch/cache/r3rev/mr-master` (own CARGO_TARGET_DIR).

## Findings (appended as found)

### I-1 [author] The no-seat refusal is the only catch of a root passphrase or network mismatch on a G1-only root, and its "When create refuses a root" row never routes to step 2 (design question)

- **Location:** `design/SPEC_w14_stage3_root.md:915` (section 11 item 19, the table row "| The no-seat refusal (\"no seat of this card is grown from root N\") | 3, then 7; if neither applies, 5, 6 (the no-seat remedy) |"), and the gate row `w14s3_gate_proc_when_create_refuses` (`:798`) that pins it. Step 2 of the page (`docs/manual/src/40-cli-reference/45-mr.md@21241e0a:L818` "The root-key refusal only: the root and the network.") stays scoped to the root-key refusal.
- **Failure scenario (followed literally):** a `--letters none` plate (W1 allows it; its whole use is G1 seats), or any plate whose named letters sit only on excluded seats (co-signer, executor, no role, `--seeds`). Section 2 gives such a root no expected seat, so T20c/T20r (section 4.3 item 5), whose texts carry the passphrase/network advice, can never fire for it. The holder ran `mr child` (sitting step 3) with passphrase P, loaded the words, then typed P' at `create` (or ran `create` with another `--network`): every child differs, no seat is root-made, and the run ends with the no-seat refusal (4.3 item 7), whose text says only "every root grows at least one seat on its first card" plus the tail. The page row: step 3 (a typo: none); step 7 (wipe the signer, load "the words `mr child` printed", export again, run `create` again "with the same root and passphrase"): when the slip was at `mr child` the signers get the same words back and `create` refuses again; "if neither applies, 5, 6 (the no-seat remedy)": step 5 wipes every signer loaded with the root's children, and step 6's no-seat bullet ("when no seat of yours is meant to hold this root's child ... run `create` again without this root's `--root -` ... and destroy this root's paper") does not apply (seats were meant to be grown), while the first bullet is scoped to the key-check and root-key refusals. The holder has no step that says "compare the root fingerprint and the network", which is the actual fix; the nearest bullet that reads as applicable destroys the root paper (the only backup of seeds the signers were loaded with) and mints the card without the root. Nothing is minted wrong by `create` itself (fails closed), but the advice the refusal points to cannot resolve the commonest root-mode slip, and its one reachable remedy destroys the root.
- **Why not Minor:** one ordinary condition (a passphrase or network slip, the case T20r exists for) on a plate form the spec itself introduces (`none`); the page is the refusal's own remedy pointer.
- **Fix (design question: route the no-seat refusal through step 2; reviewer's exact text):** in section 11 item 19, add a bullet before "- the table, …":
  ```
      - step 2 lead, `docs/manual/src/40-cli-reference/45-mr.md@21241e0a:L818-819` "The root-key refusal only: the root and the network." → "2. **The root-key refusal and the no-seat refusal only: the root and the network.** `create` showed this run's root fingerprint, network and base index as it read each root (\"root N's fingerprint with this passphrase: …\", on the screen); the root-key refusal repeats them."
  ```
  and in the same item's table bullet replace "| The no-seat refusal (\"no seat of this card is grown from root N\") | 3, then 7; if neither applies, 5, 6 (the no-seat remedy) |" with "| The no-seat refusal (\"no seat of this card is grown from root N\") | 3, then 2, then 7; if none applies, 5, 6 (the no-seat remedy) |"; in row `w14s3_gate_proc_when_create_refuses` replace the line
  `built-stdout-has: | The no-seat refusal ("no seat of this card is grown from root N") | 3, then 7; if neither applies, 5, 6 (the no-seat remedy) |`
  with
  `built-stdout-has: | The no-seat refusal ("no seat of this card is grown from root N") | 3, then 2, then 7; if none applies, 5, 6 (the no-seat remedy) |`
  and add the row line `built-stdout-lacks-part: The root-key refusal only`.
  FOLLOWUPS (text I, owed-to-build), append to `w14s3-build-impact` item (19)'s line: "; step 2's lead names the no-seat refusal and the no-seat row reads \"3, then 2, then 7; if none applies, 5, 6 (the no-seat remedy)\" (review r3 I-1)".
- **Run:** see "Fix texts run" below.


### I-2 [author] Three mr-printed texts still send the holder to a kit line "root … made letters …" that no post-build kit prints; item 17 changes only their manual copies

- **Location:** `design/SPEC_w14_stage3_root.md:906` (section 11 item 17, the bullet "`…45-mr.md@21241e0a:L3588`, `…L5824`, `…L6452`, `…L6620` \"made letters …\" → \"it has grown letters …\""). Their mr sources are in no item: `crates/mr-codec/src/lost_text.rs@e329ab29:L398` (`at42_signer`, printed by `mr lost-or-stolen`), `crates/mr-codec/src/fold_j_pages.in@e329ab29:L206-207` (page `something-is-lost-or-stolen-first-steps`) and `:L346-347` (page `a-lost-item-kept-as-lost`). Checked on master: `mr procedure` prints "made letters" on exactly those two pages plus the three pages items 14/19-21 already cover.
- **Failure scenario (followed literally):** after the build every root kit holds "root 1: its plate names letters …; it has grown letters …" (3.4) and no "root … made letters …" line. A holder who loses a signer on such a set runs `mr procedure something-is-lost-or-stolen-first-steps`: "On a set made with a root (its kit notes have a line \"root … made letters …\"), always add the `--root-letters` values …". No such line, so the page's own test says the set was not made with a root and `--root-letters` is left out. `mr lost-or-stolen` then treats every root-made seed as having an ms1 plate (`lost.rs:383,484`: `root_made` false, `ms1_plate` true) and prints the AT42 signer form "restore a new signer from B's ms1 plate, or, if a root made B (your kit notes' line \"root <n> made letters …\" lists B), from the root plate": a root-made B has no ms1 plate and the named line does not exist, so the literal reading is "B has no carrier" (an unneeded successor, or a seed given up for lost while its root plate restores it). Separately, a builder doing item 17 changes the manual copies while mr keeps the old text, so the manual misquotes mr.
- **Why not Minor:** one condition (a lost item on a set made after the build); the wrong text is printed advice, every time.
- **Fix (reviewer's exact text):** in section 11 item 17, replace the whole bullet that starts "    - `docs/manual/src/40-cli-reference/45-mr.md@21241e0a:L3588`, `docs/manual/src/40-cli-reference/45-mr.md@21241e0a:L5824`," with these four bullets:
  ```
      - `docs/manual/src/40-cli-reference/45-mr.md@21241e0a:L3588-3589` "(a seat whose letter is in the mask of a root given with `--root -`, or in a `--root-letters` value on a later card)" → "(a seat grown from a root given with `--root -`, whether or not its plate names the seat's letter, or a seat whose letter is in a `--root-letters` value on a later card)".
      - `crates/mr-codec/src/lost_text.rs@e329ab29:L398` "if a root made {letter} (your kit notes' line" and its manual copy `docs/manual/src/40-cli-reference/45-mr.md@21241e0a:L5824` "(your kit notes' line \"root <n> made letters …\" lists <L>)": the kit line they name, "root <n> made letters …" → "root <n>: … it has grown letters …".
      - `crates/mr-codec/src/fold_j_pages.in@e329ab29:L206-207` "On a set made with a root (its kit notes have a line \"root … made letters …\")," and its manual copy `docs/manual/src/40-cli-reference/45-mr.md@21241e0a:L6451-6452` "On a set made with a root (its kit notes have a line \"root … made letters …\"),": "root … made letters …" → "root …: … it has grown letters …".
      - `crates/mr-codec/src/fold_j_pages.in@e329ab29:L346-347` "for a seed a root made (your kit notes' line \"root … made letters …\" lists its letter)," and its manual copy `docs/manual/src/40-cli-reference/45-mr.md@21241e0a:L6619-6620` "for a seed a root made (your kit notes' line \"root … made letters …\" lists its letter),": "root … made letters …" → "root …: … it has grown letters …".
  ```
  (The L3588 bullet also closes the L3588 part of `w14s3-spec-2`: the old arrow "made letters …" → "it has grown letters …" matches no text at L3588.) The two `fold_j_pages.in` edits fall under item 14's page regeneration; the gate row `w14s3_proc_pages` already checks "none of the old ones".
  FOLLOWUPS (text I, owed-to-build), append to `w14s3-build-impact` item (17)'s line: "; `lost_text.rs` AT42 signer form and `fold_j_pages.in` L206-207, L346-347 name the kit line \"root …: … it has grown letters …\", with their manual copies (review r3 I-2)".
- **Run:** see "Fix texts run" below (all four quoted cites resolve).

### I-3 [author] Section 8.2's test list names a wrong path and omits at least ten tests the build must change, two of them needing a choice; "any other test that fails after the build is a STOP" makes each a certain builder STOP

- **Location:** `design/SPEC_w14_stage3_root.md:481` and the list at `:476-499`.
- **Failure scenario:** (a) `crates/mr-cli/tests/fi2_root.rs` does not exist; both named functions are in `crates/mr-codec/tests/fi2_root.rs` (L465, L502). (b) Tests absent from 8.2 that fail on the build (found by grepping master's tests for every changed text and mapping each hit to its function): `fi7_kits.rs` helper `index_line` (L329-340, the old "root {n} made letters" form), so `fi_kits_index_line`, `fi_kits_passphrase_line`, `fi_kits_named_lines_identical_with_and_without_passphrase`, `fi_kits_no_passphrase_in_any_kit_output`; `fi10_pointer.rs` `tail_refusals` (L218-260) expects "disjoint masks" and "seeds in mask" to refuse, which 3.3 makes warnings (exit 0), so `fi_root_refusal_tail_byte_for_byte_and_no_remedy_words` (L612) and `fi_t23_kept_verbatim_and_after_the_mr_child_clause` (L742) and the three `journey_outputs` readers (L445, L496, L648); `fi_no_mr_sheet_holds_no_ids_or_card_values` (L1187 `starts_with("root 1 made letters")`); `root_fixtures/mod.rs` `j3c` cases `OldCInSeeds`, `LetterINoSeat`; and, with I-2's fix, `fj3_common/mod.rs` `o_signer_form` (`fj3_los.rs` `fj3_out_at42_forms`, `fj3_out_at42_item_kinds`) and `w14s1_cli.rs` `w14s1_page_first_steps_root_letters`. For `tail_refusals` the builder must choose what replaces two refusal fixtures: an implementer-must-choose gap.
- **Fix (reviewer's exact text):** at `:481` replace "- `crates/mr-cli/tests/fi2_root.rs`: `fi_root_t4_letter_not_a_refused`" with "- `crates/mr-codec/tests/fi2_root.rs`: `fi_root_t4_letter_not_a_refused`" (rest of the line unchanged); after the line "- `crates/mr-cli/tests/fj2_guard.rs`: `fj2_root_outputs_gain_only_j2_lines`." insert:
  ```
  - `crates/mr-cli/tests/fi7_kits.rs`: the helper `index_line` (3.4's first-card form), so `fi_kits_index_line`, `fi_kits_passphrase_line`, `fi_kits_named_lines_identical_with_and_without_passphrase` and `fi_kits_no_passphrase_in_any_kit_output`.
  - `crates/mr-cli/tests/fi10_pointer.rs`: `tail_refusals` drops its "disjoint masks" and "seeds in mask" runs (their mask refusals are warnings now: 3.3), so `fi_root_refusal_tail_byte_for_byte_and_no_remedy_words` and `fi_t23_kept_verbatim_and_after_the_mr_child_clause` (which iterate it) and, through `journey_outputs`, `fi_every_printed_pointer_names_a_section`, `fi_no_text_holds_the_pointer_placeholder` and `fi_shortened_texts_hold_no_branch_words`; `fi_no_mr_sheet_holds_no_ids_or_card_values` finds the index line by its new start "root 1: ".
  - `crates/mr-cli/tests/root_fixtures/mod.rs`: `j3c`'s cases `J3c::OldCInSeeds` and `J3c::LetterINoSeat` (now warnings, 3.3), read by `fi_create_root_seeds_letter_in_mask_refused_unless_child`, `fi_create_root_t11m_general_and_no_seat_forms` and `fi10_pointer.rs` `tail_refusals`.
  - `crates/mr-cli/tests/fj3_common/mod.rs`: `o_signer_form` (section 11 item 17's lost-or-stolen text), so `fj3_los.rs` `fj3_out_at42_forms` and `fj3_out_at42_item_kinds`.
  - `crates/mr-cli/tests/w14s1_cli.rs`: `w14s1_page_first_steps_root_letters` (section 11 item 17's first-steps text).
  ```
  FOLLOWUPS (text I, owed-to-build), append to `w14s3-build-impact` item (23)'s line: "; 8.2 names `crates/mr-codec/tests/fi2_root.rs` and the fi7_kits, fi10_pointer, root_fixtures, fj3_common and w14s1 tests (review r3 I-3)".
- **Not covered:** a test hit only by a string I did not grep (search set: "made letters", "mask does not list", T6/T11m/disjoint/seed-in-mask texts and fns, `RootMaskEmpty`, `at20(`, "this root makes letters", `J3c::`); the build's full nextest run is the real list.
- **Run:** see "Fix texts run" below.

## Fix texts run

All three fixes applied together to a copy of the spec (`/scratch/cache/r3rev/specfix/SPEC.md`, 18 diff lines against HEAD; the worktree was not edited) and the gate run on it in default mode against master's `mr` (`mr 0.1.0-alpha.1 (e329ab29)`):
`SPEC=/scratch/cache/r3rev/specfix/SPEC.md MR=/scratch/cache/r3rev/target/debug/mr SCRATCH=/scratch/cache/r3rev/gate-scratch bash scripts/w14s3-spec-gate.sh` → rc 0; "cites: 92 resolved-or-checked, 74 quoted, 0 bad" (HEAD: 88 / 67 / 0, so the new cites in I-1 and I-2 all resolve with their quotes); "printed commands: 7 listed; 0 bad"; "mode today: 21 rows run, 4 NOT RUN (build-owed), 0 not as expected"; `w14s3_gate_proc_when_create_refuses` now "4 build-owed checks absent today" (HEAD: 3), i.e. I-1's new `built-stdout-lacks-part: The root-key refusal only` fails on master as a build-owed check must, and its changed `built-stdout-has` row is absent today. No fix prints a new `mr` command. `mr root --letters --from coins` (Minor M-1's dead end) run on master: "error: a value is required for '--letters <L,…>' but none was supplied", rc 2.

## Minors (one line each)

- M-1 [fold 7701fd76] 11.19 step 6 bullet 1 "`mr root --letters …` without the letter at fault", followed on a one-letter plate, leaves an empty list: `mr root --letters` exits 2 (run above); the built clap list shows `none`, so the holder recovers. Fails closed; conditions: (1) a one-letter plate, (2) the key-check or root-key refusal at that letter (someone else's seed at the seat).
- M-2 [fold 7701fd76] 11.20's two-plate test "its first line \"this plate names letters …\" is what that line says the plate names" has nothing to compare with when only a later card's notes are at hand (3.4's later-card form has no plate part) and reads oddly for a `none` plate ("this plate names no letter"); exit 0 vs exit 1 still tells the plates apart. Fails closed; conditions: (1) two root plates, (2) only a later card's notes, or a `none` plate.
- M-3 [author] G5 with two grown co-signer seats: one refusal (first seat) or one per seat is not said; the override covers all, and a re-run names the next. Fails closed; conditions: (1) two co-signers, (2) both seats grown from a root.
- M-4 [fold 00504711] G5's row "3; if the seat map is right, 5, then give that co-signer a seed of their own" sends the holder to step 5, which wipes every signer loaded with this root's children, the holder's own correctly loaded ones included; extra reloads, nothing lost (the paper root is kept). Conditions: (1) a co-signer's seat grown by mistake, (2) the seat map right.

## Nits

- N-1 [author] `crates/mr-cli/tests/fj3_common/mod.rs:1074` `S_HINT_LIT` (unused) still quotes "root … made letters …"; delete or update it with I-2.

## Mandatory checks

1. **Create-input table:** section 7 names one new flag, `--accept-grown-cosigner` (absent from master's `create --help`); `--letters none` is a new value of `mr root --letters` (3.1, rows `w14s3_root_none_*`); `--root-letters` already exists on master's `create` and `lost-or-stolen` (help checked), so it is rightly not new. Every section-10 command maps to a gate row (gate: 7 listed, 0 bad). Gap found: the stage-3 texts reach three mr-printed lost-or-stolen texts not listed (I-2).
2. **Case tables per rule:** T* (T4→G10a, T4m removed, T6/T11m/disjoint/seeds-in-mask → warnings, T8, T17, T20c/T20r, T23), AT* (AT20 deleted, AT26, AT27, AT28, AT80) and G* (G1, G5, G6, G10a, G10b, G11, G14) walked against master's code paths (create.rs ~L2135-2212 order, rootrun.rs mask_checks/signer_check/seat_children, child.rs exit rule). Undecided cells: G5 with several seats (M-3); the no-seat refusal's passphrase/network case (I-1). Every other cell has one reading.
3. **Advice lens:** followed literally: first sitting steps 2/3/5/7 (CARD5 layout minted on master, rc 0), restoring page with one and two plates, Recovery without mr (C6 aid: "anxiety" = index 80 → B and D, checked against BIP-39 english.txt), when-create-refuses rows (I-1, M-1, M-4), lost-or-stolen texts (I-2).
4. **Run what you print:** gate default reproduced (rc 0, 21 run, 4 NOT RUN, 0 not as expected; `--self-test` 2 of 2 plants caught; `ci/code-docs-check.sh` rc 0). Text-only (build-owed) rows: `w14s3_gate_none_nocard_usage`, `w14s3_gate_none_nocard_every_letter`, `w14s3_gate_create_g1`, `w14s3_gate_child_hint_lines`; the later-card restore line and AT28 are Rust-only (spec section 10, `w14s3-spec-3`).
5. **Deferred minors re-graded in touched text:** r1 M-1..M-7, N-1, N-2 and r2 M-1, M-2 stay Minor; none is made worse by 7477be7c. `w14s3-spec-4` graded: agree `deferred-minor` (an unnamed-letter child loaded with a passphrase is minted as an independent seed; the closing checklist's `verify` line fails before any deposit, so it fails closed; conditions: a passphrase on the signer and a letter no plate names). `w14s3-spec-2` covers L3588's "mask" wording; I-2's L3588 bullet gives that line an exact text.
6. **External facts:** BIP-39 english.txt (curl to `/scratch/cache/r3rev/ext/english.txt`, grepped) for the C6 aid; `mask_of` bit layout checked against `crates/mr-codec/src/seeds.rs`; BIP-85 index text (application 39, English, 24 words) unchanged from master's.

## Refusals a stage-3 run reaches that no spec rule pre-empts

- `create`'s no-seat refusal on a root passphrase or network slip when no seat is expected (a `none` plate, or every named letter excluded): routed to no applicable step (I-1).
- `mr root --letters` with an empty list after dropping a one-letter plate's only letter (M-1, usage, exit 2).
- `--root-label-set-id` left on the no-seat remedy's re-run (filed r2 M-2).
- Not a refusal but the same class: `mr lost-or-stolen` and two pages pointing at a kit line that no longer exists (I-2).

## Fold accounting

0 of these findings (0C/0I/0M/0N) come from the previous round's fix commit 7477be7c (the controller applying the Sonnet r2 reviewer's exact text; checked: 11.8 now names `seat_children`, `root_made` and `prints_words`). From earlier folds: M-1, M-2 from 7701fd76 (Opus architect appendix, script-applied); M-4 from 00504711 (architect STOP fold). I-1, I-2, I-3, M-3, N-1 are [author] (Opus implementer, medium). I-1's table row dates from 00504711 but its gap (no route to step 2) is the author's 11.19 design.

Design concern (ungraded): sets minted before the build keep "root <n> made letters …" lines, while every rewritten text (items 20, 21, I-2) names only the new form; an old kit read against a new page needs one sentence naming both forms.

C / I / M / N: 0 / 3 / 4 / 1
