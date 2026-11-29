# Whole-diff review r1, slice S2 (Sonnet, effort high): gift excision build (mr 6a4b862d, toolkit 958f89e4)

Lens: tests can fail, run what you print. Not a re-review (no previous fix commit). Authored by Sonnet 5.5, high.

No Critical, no Important. Details below.

## Mutation survivors (error.rs:738, heir_plate_check -> "xyzzy" / String::new())
Both are the same dead code, not a test gap in the diff. `pub fn heir_plate_check` (error.rs:737) has no caller anywhere in crates/ (grep, at 4e18a9fd and 6a4b862d alike); production and tests call `heir_plate_check_chain` directly (chainrun.rs:2429, rootrun.rs:943). The build's only change to the line is dropping the `true` argument. Verified by experiment in my own detached worktree (removed after): a test asserting `heir_plate_check(..) == heir_plate_check_chain(.., &[])` plus a `starts_with("before sealing bob's bag: `mr verify MR1_CARD --network regtest --set-id <id> --seeds \"BOB_PLATES\" --keys \"BOB_BAG_MK1_PLATE_1\" \"BOB_BAG_MK1_PLATE_2\"`")` passes on 6a4b862d and FAILS with the wrapper body replaced by "xyzzy".into() (and would with String::new()). So the mutants are killable; nothing exercises the wrapper. Grade: Minor (no holder text reaches it). Fix wording: delete the wrapper (error.rs:731-739 incl. its doc) if mr_codec::error::heir_plate_check is not an intended public API, else add that one test to crates/mr-codec/tests (and register in tests/all.rs).

## kits.json re-bless
Ran the architect-4 script (`architect-2026-11-03-gift-excision-4-rebless.py`) against `git show 4e18a9fd:.../fj3_base/kits.json`: prints "rebless: 18 of 43 hashes changed"; its output is byte-identical to the committed file (diff empty). `git diff --stat` is 18 insertions / 18 deletions, only sha256 values; keys, order and kits arrays unchanged. PASS.

## The three files outside the plan's TRACE-only wording
- design/w14s2-plan-legs.json and design/w14s2-plan-coverage.tsv C087 and SPEC_w14_stage2_plan_analysis.md w14s2_plan_regrow row: one-word change each, "recipient holds B" -> "heir holds B". Nothing else dropped. Mirrors §14. PASS.
- design/w14s2-plan-existing-tests.json: 127 -> 110, exactly the 17 deleted preserved tests (all 17 are in §14's deleted list; none still exists at HEAD); baseline/scope untouched; the other changes are body_sha256 only. `python3 -I scripts/w14s2-plan/test_inventory.py` 20 OK; trace-quote-check: 0 new, 189 allowlisted, 0 stale. PASS.
- scripts/w14s2-plan/{inventory,test_inventory}.py: 127 -> 110 only.
- design/PLAN_gift_excision-coverage.tsv: "29" -> "32" rewritten tests, matches §14 (32).

## Toolkit chapter vs built mr
Built mr at 6a4b862d (own worktree and target). Flag tables for `create` and `upgrade`: `--template-preset`, `--role`, `--heir-card`, `--accept-creator-cannot-spend` rows are byte-equal to `mr <verb> --help` (scripted comparison, all True). Ran: `--template-preset gift|gift-solo|gift-tr` -> exit 1, six-preset menu + new privacy text exactly as the chapter prints; `--role bob=gift:A` -> exit 1 last line "mr: `--role` value 2: unknown role (creator, heir, cosigner, executor or helper); write ..."; no `--role` -> "create needs a --role per participant: NAME=creator|heir|cosigner|executor:SEEDS, ..." ; `--shapes` block `preset gift-solo` -> unknown-preset refusal exit 1; block key `birthday` -> "not a block key" list. W-LOUD why line in code equals the chapter's. No "gift"/"birthday" left in crates/*/src or the chapter. PASS.

## Tests read against TRACE Rule cells (22)
w23_role_value_refused, w23_preset_value_refused, w23_help_text_clean, w14s2_delta_default, w14s2_preset_delta_line_shapes_block, w14s2_role_unknown_text, w14s2_preset_menu, w14s2_help_lines, w14s2_role_multi_kits, w14s2_role_multi_bag_lines, w14s2_role_executor_kits, w14s2_closing_checklist_new_roles, w14s2_wloud_upgrade, w14s2_at4_creator_other_refuge_runs (qohb), w14s2_fixed_seatless_creator_runs, w14s2_fixed_epoch0/epoch1_destination_runs, w14s2_role_parse_codec, w14s2_plan_catalogue, api.rs typed_root/typed_matches_print, w14s2_stdout_tables, w14s2_at52_executor. Assertions are exact-text or exact-count where TRACE is, and each new W23 row would fail on old code (RED seen by the build). qohb `bob=cosigner:H`: the TRACE row (not named QOHB) only needs shape 1 creator-free with bob holding seat @1; cosigner keeps both legs of the test meaningful (the no-`--seeds` leg still exits 1 on seat @0). Accept.

## Minors / Nits
- M1: error.rs:737 dead wrapper, above.
- M2: crates/mr-cli/tests/w14s2_cli.rs ~2969-2979 (`w14s2_role_multi_bag_lines`): the converted gift assertion is now an exact duplicate of the assertion before it (both `bag_label(&o, "kit bob (heir):")` with the same text) and the comment above says "its two bag labels". TRACE L7786 says "its bag label". Delete the second assert and say "bag label" in the comment.
- M3: crates/mr-codec/tests/api.rs `typed_root`: `.unwrap()` became `.map_or(TYPED_ROOT1, |r| r.1)`, so a letter with no root silently takes root 1 for every case (needed only for RG1's seat D). Restrict the fallback to RG1 or add D to RG1's root list so a fixture typo still panics.
- N1: toolkit 45-mr.md L4620: "where every pre-upgrade deposit sits``).." has a doubled period.
- N2: build report says body_sha256 was recomputed "for the three changed bodies"; 37 tests' hashes changed in existing-tests.json (all from the legitimate gift->heir/cosigner fixture moves, gate passes). Report wording only.
- N3: w14s2_cli.rs `w14s2_wloud_upgrade` has a dead `with` vector (pre-existing, not from this build).

C / I / M / N: 0 / 0 / 3 / 3
