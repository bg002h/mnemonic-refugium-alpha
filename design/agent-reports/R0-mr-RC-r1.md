# R0 r1 — phase RC plan (re-anchor `e69c7f1` → `90ce628`)

Reviewer: independent R0 (plan correctness). Date: 2026-09-29.
Worktree `/home/claude/wt/mr-rc`, branch `rc-reanchor`. Author commit `349c2fa` on base `bbcd8fa`.

Inputs read:
- `git diff e69c7f1 90ce628 -- design/SPEC_refugium_mr1.md` (all 514 lines).
- `git diff bbcd8fa 349c2fa -- design/` (plan §3 RC and §16, TRACE, errata, FOLLOWUPS).
- The code in `crates/mr-codec/src` and `tests/` at `349c2fa`.

**Verdict: NOT GREEN. 0 Critical, 2 Important, 2 Minor, 3 Nit.**

---

## What was checked, and holds

- **Spec file.** `design/SPEC_refugium_mr1.md` is byte-identical to `git show 90ce628`.
- **TRACE mechanics (script, against `90ce628`).**
  - 1,328 table rows and 1,323 active. Names are unique, and 0 quotes miss their cited line.
  - Against `bbcd8fa`, 6 rows were added:
    - `m3_walk_vec_remove_or_i_in_or_d_x_refused` and `m9_guard_deadline_lock_at_tip` (the 2 new rows);
    - `m10a_kitnote_placement_order` (confirm);
    - `m11_units_vec_or_i_removal_marked`, `m13a_create_kitnote_placement_creator_lines` and `m13b_upgrade_sweep_trigger_text`.
  - No row is retired.
  - Marks: 3 **RC (behaviour changes)** and 15 *RC confirm*.
  - 9 future-phase rows carry `90ce628` notes.
  - The stages give 20 names: A = 2 + 3 + 2, B = 13.
  - The Counts table (M3 97, M9 109, M10a 251, total 1,323; gates Q1 36, Q35 18) matches, once the one malformed row (m-1) is read correctly.
- **Completeness.** Every normative change in the spec diff is traced: the removal type sentence (§5a), the corrected `andor` vector and the restored `or_i` vector (§5a), the heir-vector inputs, E37's per-check order, the E35 kit-note forms, placement across all kits, the axis paragraph, *Ranges and bounds*, the hand-out print, the sweep trigger and the Q11 lever ruling. I found none untraced.
- **Deferrals are correctly placed.**
  - The `--min-lead 0` flag goes to M13a and M13b.
  - The "earliest epoch … (≥ <lead>)" print (item (9)) goes to M13a. Nothing in `mr-codec` or `mr-cli` prints it today.
  - The creator-only placement lines (items (8) and (11), the letters-distinct, cap, §1a and `--sibling` lines) go to M13a. The library does not emit them.
  - The sweep trigger and text (item (10)) go to M13b.
  - `mr units` marking of the `or_i` unit goes to M11. The library has no marking API yet.
- **Is `v <= now` → `v < now` the whole of item (3)?** In `mr-codec`, yes. I checked every comparison of a lock or anchor with the tip or lead:
  - `guard.rs` `deadline_verdict` (L1491) is the only tie site. The lead test `v − now < need` (L1494) already passes a lock exactly `--min-lead` after the tip. At lead 0 a lock at the tip then falls through and passes.
  - `eval.rs` `try_first_receivable_epoch` (L654–L693) uses `A + e·Δ ≥ tip + lead` with equality admitted, which agrees with the new rule.
  - `anchor_range_verdict` (L1799) is already strict (`a < now`).
  - `last_tip` and `handout_range` compute lock − lead, with no tie.
  - `worst_tip` has no tie.
  - The zero-wait "already past" in `paths.rs` gives the same wait at equality.
  - `Lead::from_days(0)` is admitted, since it takes a `u32`.
  - The sweep message (item (10)) is not built yet, and M13b owns it.
- **Stage A facts.**
  - The `or_i` removal refusal holds against the vendored rust-miniscript. `correctness.rs` L335–L354 gives `and_v` `dissatisfiable: false`. L386–L388 gives `or_d` `LeftNotDissatisfiable`. The text is at `types/mod.rs` L81.
  - The build's `m3_walk_vec_remove_andor_z_in_or_d_x` (`tests/m3_walk.rs:702–731`) asserts the member is admitted and sane, as E36 (1) now says.
  - The block-cancel vector's inputs differ from the spec's, as the plan says.
  - The separator sites cited by RB r2 are real:
    - `guard.rs` L1286 `{gap}` and `fmt_duration` L2166 print bare;
    - `card.rs` L144 prints bare;
    - `delta_duration` and the `error.rs` chunk texts already group;
    - `days_text` never reaches 1,000 days, because a relative lock is at most about 409 days.
- **Confirm spot-checks against the code.** Each of the 15 was checked.
  - `m3_eval_removal_table` holds.
  - `m3_walk_vec_remove_andor_z_in_or_d_x` holds.
  - `m10a_kit_heir_tests_all_before_rerun` and `m10a_kit_hot_rerun_every_seat_first` hold: `heir_tests` runs per check, and the rerun covers only roles that list `hot`.
  - `m10a_hot_vec_no_cold_owner_key` holds. The committed vector's case 1 (the `thresh` hot seat) pins carol's cheap-wallet note in the no-`--hot` form, "spends this wallet today", through the drift gate.
  - `m10a_kitnote_seat_origin_paths` holds.
  - The five E36 vectors hold. The outcomes match, but the inputs are not literally the spec's (m-2).
  - `m10a_kitnote_placement_order` (new, checked first) matches `kit_notes` L1326–L1435. The order is consents (creator only), privacy, origin paths, read-by-`mr`, the parent-plate line, then the block table, with every other line before the run.
  - `m10a_kitnote_hot_empty_list_form`, `m10a_kitnote_hot_upgrade_00_today` and `m10a_kitnote_cheap_wallet_not_restorable` hold **in code** but not in their tests (I-2).
- **Errata.** The E35–E37 statuses are correct. E38–E42 are untouched by the spec diff, which I confirmed. The FOLLOWUPS entries are consistent.

---

## Important

### I-1. `m9_guard_deadline` asserts the old tie but is unmarked

`tests/m9_guard.rs:2190–2191` (in `m9_guard_deadline`, TRACE L6688, no RC mark) asserts that a lock equal to the tip (`after(1260000)` at tip 1,260,000, lead 30 days) is "already past".

After stage A's `v < now`, that lock falls to the lead test and reads "closer than --min-lead to the tip". The outcome is still Refuse, but the text differs, so the test fails.

The plan says "Every earlier row must still pass" and marks only `m9_guard_readings_ranges_bounds` (L3497–L3503, the same assertion) as changed. This is the same class of error as RB r1 I-1.

**Fix:**
- Mark `m9_guard_deadline` **RC (behaviour changes)**. That gives 4 changed and 21 names.
- Its assertion becomes "closer than --min-lead to the tip" at tip = lock under a positive lead, plus an "already past" case one block later.
- Or move that assertion into `m9_guard_deadline_lock_at_tip` and say so.

### I-2. Stage B's confirm rows do not test the E35 and r50 texts they confirm

Stage B is "confirm only, code: none expected", and its tests "pass at once". But several of the new or reworded rules have no assertion in the named tests. Passing proves nothing about them.

- **`m10a_kitnote_hot_empty_list_form`** (`tests/m10a_kits.rs:2434–2487`). The TRACE note says it is "as built, the test asserting the chosen path's own date where another path reads earlier at 9 minutes". No such case exists. The test has five single-path cases. Two rules are also untested:
  - r50 M-2 / build item (7): choose the path at 660 s and print its own opening at 540 s.
  - E35's new "from <date>" condition: an absolute lock **later than the tip** and at least as late as the tip plus the relative lock, otherwise "after N days". No case has the absolute lock at or before the tip, or between the tip and the tip plus the relative lock.
  - The code does implement both: `kits.rs` `slot0_opening`, `min_by_key` at `Rate::Slow`, and `a >= t + r && a > t`.
- **`m10a_kitnote_hot_upgrade_00_today`** (L2493–L2516). E35 says the "(0, 0) today" lead prints "also when the first receivable epoch is 0". The only case has a first receivable epoch of at least 1. The code computes `lead` independently of the epoch, so it conforms but is not pinned.
- **`m10a_kitnote_cheap_wallet_not_restorable`.** No test anywhere asserts §7's new clause "spends the hot path at (0, 0) today, <at slots … | at slot 0 …>, and this wallet today". A grep for `at (0, 0) today, ` over `tests/` finds nothing. The code at `kits.rs` ~L1460 builds it.

**Fix:** stage B adds assertions to these confirm rows. Each confirm row stays confirm while the code passes; if one fails, it moves to Changed. The assertions:
1. Two hot-only paths at slot 0 whose earliest opening differs between 660 s and 540 s, asserting the 660-s choice and its own 540-s date.
2. An absolute lock at or before the tip with a relative lock, giving "after N days".
3. An absolute lock after the tip but earlier than the tip plus the relative lock, giving "after N days".
4. An `upgrade` whose first receivable epoch is 0 with the hot branch open at (0, 0), giving the lead sentence.
5. The `upgrade` cheap-wallet clause with the lead, in a non-`hot` kit.

Correct the TRACE note on `m10a_kitnote_hot_empty_list_form` so it describes the test that will exist.

---

## Minor

- **m-1. A TRACE row is malformed and contradicts itself.** TRACE L1621 (`m3_walk_vec_remove_andor_z_in_or_d_x`) has an unescaped `|` in "`member --as policy|md1`". A Markdown or script reader then splits the row wrong: my checker read its name as `M3` and its phase as `V`. The Rule cell also still says the member "carries rust-miniscript's type error (the row check refuses it)", which contradicts its own *RC confirm* note and E36 (1). **Fix:** escape it as `policy\|md1`, and restate the Rule as "admitted as `wsh(or_d(andor(pk(@0),pk(@1),0),pk(@3)))`, sane".
- **m-2. The E36 library inputs are not literally the spec's.** The confirm notes say the build's vectors "name the spec's inputs". But `corpus_m10a.rs` `hotcold_time_case` (L709–L721) and the heir case (L2892–L2894) use `lead_blocks: 4_320` with `lead_seconds: 0`, and the hot/cold cases also carry `delta_height: Some(52_560)`. The spec's `--min-lead 0` gives `Lead::from_days(0)`, which is zero in both units. The outcomes agree because these templates have no height anchor, but M13a's CLI vectors (flag-row notes) will run with both zero. **Fix:** either align the library inputs to `Lead::from_days(0)` and no height delta in stage B, which changes no outcome, or state in the confirm notes why the height lead is inert, so M13a does not copy 4,320.

## Nit

- **n-1.** `kits.rs` `slot0_opening`'s doc comment still says "`from <date>` when an absolute lock is at least as late as the relative one". The code has E35's rule. Update it with stage B.
- **n-2.** Some comments still say "already past" or give the pre-E36 reading:
  - the test comment at `tests/m3_walk.rs:726–727` ("the spec text's `and_v(v:X,Y)`");
  - `corpus_m10a.rs:705` and `tests/m10a_kits.rs:2155` and `tests/m10a_hot.rs:1088` ("as the spec's 'already past' needs").
  - Since E36 (2), the spec says the anchored lock sits at the tip. Reword these in stage A with the deadline change.
- **n-3.** `deadline_verdict`'s doc comment (`guard.rs` L1443–L1447) should state the new tie: at the tip, it passes at lead 0 and is "closer than --min-lead" at a positive lead. The plan names only `m9_guard_readings_ranges_bounds`'s doc.

---

GREEN at r2 needs I-1 and I-2 folded. With I-1 the count is 21 names (2 new, 4 changed, 15 confirm), plus any confirm row that I-2's added assertions move to changed.
