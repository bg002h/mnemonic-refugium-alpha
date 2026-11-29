# R0 review, fold I implementation plan, round 1, lens A (spec fidelity and coverage)

Artifact: `design/IMPLEMENTATION_PLAN_mr_fold_I.md` at `e9e4153a` (branch `claude/fold-i-build`). Spec: `design/SPEC_refugium_mr1.md` (normative). Row source: `design/agent-reports/fold-I-B6-trace-rows.md`. Plan lines are the plan file's own line numbers; spec lines are at HEAD.

**Counts: Critical 0 / Important 6 / Minor 8 / Nit 0**

Machine checks run for this review: A6 row counts reproduce the plan's numbers (FI-1 23, FI-2 23, FI-3 40, FI-4 41, FI-5 14, FI-6 6, FI-7 26, FI-8 16, FI-9 4, FI-10 16), and no row name is duplicated. Every B6 review id was grepped against the plan. Ids missing from the plan are aliases of a cited id, except RF9-I4 (RA-I6). The cited spec lines were sampled (about 75 of them), and each holds its text within ±2 lines. The item (13) claim was checked against the source of the five files (RA-I1).

---

## Important

### RA-I1 D3's card model breaks item (13): `verify.rs` stops compiling, and `history.rs` and `sibling.rs` see only shape 0 of a card with K ≥ 2

- **Plan:** D3, L89–98 (says "so the 5 item-(13) files compile unchanged"), FI-11 step 4, L589–590, and R1, L729–734.
- **Spec:** item (13) at L9218–9219; §6 "Per shape", L18348–18352 ("Every guardrail below runs per shape"); §3 *Shapes*, L10024–10027.
- **Problem:** D3 moves `table` and `own_wallet` from `Header` into `ShapeHeader`. But `crates/mr-cli/src/verify.rs` reads them as fields of `card.header`: `guard::policy_warnings(ev, &h.table)` (L607), `own_wallet_line(h.own_wallet.as_deref())` (L637) and `if let Some(marks) = &h.own_wallet` (L865), with `h = &card.header` (L601). Built as written, D3 does not compile. Shape-0 accessors on `Card` cannot fix this, because these are field reads.
  - Even with mirror fields kept, an unchanged `verify.rs` runs the owner-policy warnings and the unneeded-consent warning against shape 0 only. §6 requires them per shape.
  - R1 covers only the seat checks in `verify`.
  - The same assumption fails in two more of the five files. `history.rs` `HistoryCard::from_card` (L279–296) takes `n = card.seat_letters.len()`, which is the card's m. It takes the fingerprints and `resolved_paths(d)` from `d = card.descriptor()`, which under D3 is shape 0's (n₀ seats).
  - `create/sibling.rs` (L518–525) builds a `SeatingCard` from `c.descriptor()` with the card-wide `seat_letters`, then indexes `paths[j]` over `0..n` (L248, L309, L328, L378).
  - So a card with K ≥ 2 given as `--sibling` or `--bundle-card` either misses the seats that only shape k ≥ 1 uses or indexes past n₀.
- **Fix:**
  - Widen R1 to all five files and decide before FI-1 RED.
  - Either keep shape-0 mirror fields on `Header`, with a row proving they equal `shapes[0]`, and accept that `verify` checks shape 0 only for the policy and consent warnings, raising this with the owner as a conflict between item (13) and §6. Or tell the owner that item (13) cannot hold for `verify.rs`, `history.rs` and `sibling.rs`.
  - Add rows for these cases:
    - `verify` on a card with K ≥ 2 whose shape 1 trips a policy warning;
    - a card with K ≥ 2 given as `--sibling` with a seat that only shape 1 uses;
    - the same card as `--bundle-card`.

### RA-I2 The default of 16 room slots in `create` lands in FI-5, after FI-1 has pinned every card that `create` makes

- **Plan:** FI-1 row `fi_card_one_shape_writes_no_shape_table` (L173) and FI-1 GREEN (L197–203: D4 literals, the 18 CLI snapshots, the `m15_offline.rs` golden, "`create` and `upgrade` still write K = 1 here"); FI-5 row `fi_shapes_room_create_16_upgrade_0` (L391); FI-5 GREEN (L406–408), which has no re-pin step; §7 step 8 (L710–713: Core rows at FI-1 and FI-11 only).
- **Spec:**
  - L10034–10035: "`create` reserves 16 by default".
  - Canonical rule 2 (L10092–10094) refuses the shape-table flag with K = 1 and S_total = S_0, so any card with room writes the shape table.
  - Every `create` card is at the path convention (L20575–20577).
  - L12251–12255: with the shape-table flag, `c = 2·(S_total·e + σ)`.
  - L12260–12262: a change to S "moves every member of every epoch ≥ 1".
- **Problem:** From FI-5 on, every one-shape card that `create` makes writes K−1 and S_total−1, which changes its bytes, set id and digest. S_total = S + 16 also moves every member at epoch ≥ 1.
  - Everything FI-1 pinned for cards made by `create` changes again: the D4 literals for such cards, the 18 snapshots, the M15 offline golden, every member or address snapshot at epoch ≥ 1, and the Core rows.
  - The plan has no step that re-runs `scripts/fold-i-identity.py` or re-pins at FI-5. That invites exactly the move D4 warns against: regenerating with `mr vectors --out` alone.
  - `fi_card_one_shape_writes_no_shape_table` also encodes a reading that is true only for room-0 cards (`upgrade`), not for `create`.
- **Fix:** Build the room default and the shape-table write for K = 1 in FI-1, since "room for fold J" is in item (1), so that FI-1 pins final bytes. Scope the no-table row to room-0 cards and add "`create` K = 1 writes the shape table with S_total = S_0 + 16". Otherwise, add an explicit FI-5 step: re-run D4, re-pin the snapshots and the golden, compare with D4, and run the Core rows at FI-5 close.

### RA-I3 D2's "ends where the pointer would begin" conflicts with texts whose pointer is mid-sentence, and the FI-7 row for item (7b) cannot pass

- **Plan:** D2, L77–82 ("built in its own phase **without its pointer tail**: the text ends where the spec's '<the procedure pointer …>' would begin"); FI-7 pointer avoidance, L440–442; FI-7 row `fi_kits_root_plate_note_two_moved_sentences` (L450, not marked →FI-10); FI-3 row `fi_mr_child_procedure_end_wipe_clause` (L310, "`--check` adds the 'now' branch").
- **Spec:**
  - The root-plate note, L13707–13714: "…which are what you load: <the procedure pointer "Restoring from the root plate">; without `mr`: see "Recovery without mr" … A wallet that reads root <n>'s plate at standard paths shows nothing … Never give it to `create` after this first card's sitting …".
  - `mr child`'s clause, L13760–13765: "<the procedure pointer "The offline computer"> says when each other procedure ends", and then the `--check` branch with the wipe line.
  - The key-source gloss (L20767–20770, the pointer then ")") and the later-card line (L20818–20821, the pointer then ") or their keys") have the same shape.
- **Problem:** In these texts the pointer is not a tail.
  - Under D2, FI-7 prints the root-plate note cut off before "; without `mr`: …", which drops both moved sentences. Yet the 7b row in FI-7 requires "at standard paths shows nothing" and "Never give it to `create` …". So the row fails, or the implementer improvises, and D2 gives no rule for that.
  - In FI-3, the `--check` "now: <the wipe line>" branch follows the pointer, so D2 removes it while the FI-3 row asks for it.
- **Fix:** Restate D2 to say that only the pointer itself (`see "NAME" in `mr --help``) is left out before FI-10, and the text on both sides of it is printed. Pre-FI-10 rows pin the segments before and after the pointer. Mark the 7b row →FI-10 as well, or state that it checks only the after-pointer segment.

### RA-I4 Several pointer-ending texts that are printed twice are tested in their final form at only one place, and some have no row at all

- **Plan:** FI-8 pointer avoidance, L482–483 ("T20's line, the heir-plate re-run branch, T8 and the destroy line land without their pointer"); FI-8 row `fi_checklist_root_order_destroy_line_last` (L492, not →FI-10); FI-3 row `fi_mr_root_destroy_line` (L291, →FI-10); the FI-7 row list, L447–473, which has no destroy-line, T8, history-off or wipe-line row for the kit notes; FI-10, L569 ("every →FI-10 row … amended").
- **Spec:**
  - L14135–14140 lists "the destroy line" and "T8" among the texts that end with the pointer.
  - L23007–23018: the destroy line is "the same line [as] the `--root` closing checklist's last line".
  - L20800–20817: the first card's kit notes carry "the T8 line and the root rehearsal line" and "the history-off line, the wipe line and the destroy line (§5c, `mr root`)".
- **Problem:** Only `mr root`'s copy of the destroy line is amended to its whole text in FI-10.
  - The plan never says the checklist's copy and the kit notes' copy come from one constant. The checklist copy is pinned only by a row not marked →FI-10, so under D2 it uses `contains`.
  - So a build whose checklist or kit-notes destroy line never gains its pointer passes every row.
  - The kit-notes T8 line, destroy line, history-off line and wipe line have no row at all. The spec requires them in the creator's kit notes.
- **Fix:** Name one constant each for the destroy line and the T8 line, shared by every place that prints them. Mark `fi_checklist_root_order_destroy_line_last` →FI-10. Add an FI-7 row `fi_kits_creator_notes_t8_destroy_history_off_wipe_lines`, marked →FI-10, that pins all four in the J1 creator's notes in their final form.

### RA-I5 The rule that "shape k (id …)" prints beside every address, member and block has no row, and the plan does not say how it reads for K = 1

- **Plan:** the FI-5 rows, L389–404. Only `fi_shapes_decode_prints_each_shape_and_letters` (decode) and `fi_shapes_t14_lists_display_ids_and_seats` (T14) touch the display id. `fi_shapes_shape_flag_on_every_k2_line` pins `--shape k`, not the id print.
- **Spec:** L10125–10126: the display id is "printed 'shape k (id 3f2a9c01)' beside every address, member and block"; also L20929 ("shape <k> (id <x>)" in the signer-screen line).
- **Problem:** `member` and `address` output with the display id is a print rule of item (1)/(2) with no row, so a build without it passes.
  - The spec does not limit the rule to K ≥ 2, unlike the `--shape k` rule at L10040. If it applies to every card, every snapshot of `member` or `address` changes, and the plan neither lists that ripple nor records a reading.
  - FI-8's `fi_checklist_non_root_lines_unchanged` (9a) could then be read as forbidding the per-shape signer-screen form on K = 1.
- **Fix:**
  - Record the reading, K ≥ 2 only or every card, as a plan default with a spec citation.
  - Add an FI-5 row `fi_shapes_display_id_beside_every_address_member_and_block`. If the rule covers every card, list the snapshot ripple.
  - State the K = 1 form of the signer-screen line.

### RA-I6 B6 row RF9-I4 is not in the plan

- **Plan:** §5, the F10 row group, L662. Its row list has no row for RF9-I4, and no row runs T20 on J8. J8 appears only at L562 (`fi_seed_rehearsal_line_by_kit_mode`) and in the pointer scan.
- **Spec:** item (14), L9198–9201: "every row of the fold's §6 … and its 'F8's rows' to 'B6's rows'". B6 rows L179–183: "**RF9-I4** J8: an heir's own passphrase seed re-exported without it at T20: … (B1: T20's line carries 'never wipe a signer that holds someone else's seed' and no other 'wipe')". Spec T20 text: L20863–20868.
- **Problem:** One B6 row is unmapped, so item (14) is not fully covered. It is also the only row that exercises T20's failure on a seed with its own passphrase, which is the case WB6-M7 and RB6-M2 flag.
- **Fix:** Add an FI-8 row `fi_checklist_t20_j8_heir_passphrase_seed_reexported_without_it`, marked →FI-10. It asserts exit 1, that "never wipe a signer that holds someone else's seed" is present, and that no other "wipe" appears. List it under F10's group in §5.

---

## Minor

### RA-M1 The FI-7 row quotes "never give it to `create` …" in lower case, but the spec pins upper case

- **Plan:** L450. **Spec:** item (14), L9204–9206 (the quote in the printed case, "Never give it to `create` after this first card's sitting", WB6-M1); the text itself at L13713.
- **Problem:** The plan copies B6's lower-case wording. A case-sensitive `contains` fails on a correct build (RB6-M3), and invites "fixing" the printed text to lower case.
- **Fix:** Use the spec's case in the row description. FI-11 L576–578 already does this for TRACE.

### RA-M2 The no-`mr` sheet is printed as section 9's body only, so the sheet the pointer names has no title

- **Plan:** D6, L117 ("the no-`mr` sheet is section 9's body from it"); row at L566. **Spec:** L13707–13710 (pointer `see "Recovery without mr", the sheet printed in these notes`); L13716–13719 ("the procedure 'Recovery without mr' word for word … one constant with `mr --help`'s section").
- **Problem:** Without the heading line, the kit notes carry no sheet named "Recovery without mr" for the root-plate note to point to. "Byte-identical with `mr --help`'s section 9" is also ambiguous about whether the heading is included.
- **Fix:** Print the name and the body. Make the row compare the heading and body together.

### RA-M3 Two `--shapes` CLI rules have no row

- **Plan:** the FI-5 file list, L382; no row.
- **Spec:** L20612–20615.
- **Problem:** `--shapes` being "exclusive with the positional template" and the per-shape override flags with a `<k>:` prefix are both untested.
- **Fix:** Add one P row for the exclusivity and one A row for a `<k>:` override changing only shape k.

### RA-M4 The snapshot ripple of the non-root texts in FI-10 is not listed

- **Plan:** FI-10 GREEN, L538–550. **Spec:** L20833–20836 (the seed rehearsal line "on every card, root run or not" in every kit holding an ms1 plate); T22's seed form, L14015ff.
- **Problem:** Existing `create` snapshots with ms1 plates (the 12 that hold `MS1_RESTORE_NOTE`, A5), and any run with `--passphrase N=`, change in FI-10. The plan names no re-pin, unlike FI-9 (L510–513).
- **Fix:** List these snapshots in FI-10 the way FI-9 lists its own.

### RA-M5 The rows the spec keeps unchanged are not all named as regressions

- **Plan:** L503 and L570 name `m9_guard_unengraved_text`, `m9_guard_unrecoverable_line_keys` and `jf3_mc_…`. The FI-4 file list, L318–323, omits `create.rs:1093`.
- **Spec:** item (14), L9212–9214: unchanged rows are also L3290, L4017 and L4757 (`jf14_create_keys_refusal_names_paths`, `jf4_2a_remint_note_keys_are_plates_or_records`, `jf7_rr_a_n4_member_address_refuse_a_record_with_the_seeds_fingerprint_and_another_key`). Item (6), L9119, cites `create.rs:1093`.
- **Problem:** `jf14_…` pins the no-keys refusal at `create.rs:1093`, which FI-4 moves and extends with a `--root` tail.
- **Fix:** Name all three rows as regressions in FI-4, FI-7 and FI-5 respectively, and add `create.rs:1093` to FI-4's files.

### RA-M6 When the re-quotes happen does not match the per-phase quote gate

- **Plan:** L195, L404 and L520 drop allowlist entries in FI-1, FI-5 and FI-9. FI-11 L579–582 writes TRACE, fixes the re-quoted rows and drops the same three entries. §7 step 6, L704, requires 0 new misses at every close.
- **Spec:** item (14); the repo CLAUDE.md rule that a PR changing TRACE rows "fixes their quotes and drops their entries".
- **Problem:** Dropping an entry in a phase without re-quoting TRACE in that same phase fails `trace-quote-check` at that phase's close.
- **Fix:** Re-quote each row in TRACE in the phase that drops its entry. FI-11 then only adds the new rows.

### RA-M7 Smaller checks in the B6 rows are not stated in the plan's rows

- **Spec / B6:**
  - RF7-I1: T8 reports a `00000000` root-child seat as "matches", not "not checked" (B6 L118–121).
  - SB4-I1 probe: with C in `--seeds`, exit 1 with the same text as the run without `--root`; without C, exit 0 (B6 L376–379).
  - RF10-I2: T22's seed form names no "yearly rehearsal" and no `mr child`, and neither form says "every coin on them" (B6 L205–209).
  - The hot child's ms1 string printed in a `--root` run when a role lists `hot` (spec L13679–13681).
  - The "on the offline computer" prefix group (B6 L57–66).
  - B1: a non-root run's checklist contains no "if this root was made" (B6 L340–341).
  - `mr root` dice "another character refused" (spec L22991).
  - The `hot` token "in any case" (spec L13931).
- **Plan:** the corresponding rows at L360, L487, L565, L363, §5 L658, L559, L278 and L342.
- **Fix:** Add each one as an assertion to the row cited.

### RA-M8 No row checks that `procedure_pointer` is used "by nothing else"

- **Plan:** D7, L118–122; `fi_every_printed_pointer_names_a_section`, L555.
- **Spec:** item (12), L9185–9187: "used by every text root mode lists as ending with it and by nothing else".
- **Problem:** The scan proves that each printed pointer names a section. It does not prove that the set of texts carrying a pointer equals the spec's list at L14135–14144.
- **Fix:** Extend the row so the set of texts printing `see "` … `in `mr --help`` equals the spec's list, with fold H's seat-key pointer texts excluded.
