r3-rp-2: 0C/0I/2M/0N

# r3 rp-2: run what you print, Steps 5-7 (5775-9470), §8.5-§8.7 (17539-21058)

Plan `design/PLAN_build_fold-j3.md` at `4733f4e4`. Checks 1 (create-input
table) and 4 (run what you print) only, per the brief. Probes ran in a
scratch worktree at replay step 11 (`137b7896`), as temporary rows appended
to `fj3_at47.rs` there (removed with the worktree).

## Progress
- Done: everything in the slice. Steps 5-7 `sh` blocks not re-run
  (coordinator-verified). Worktree `scratch-j3-r3-rp-2` removed.

## 1. Create-input table (every command the slice prints for the holder)

Flags checked against the replay binary (`mr create --help`,
`mr lost-or-stolen --help`, `mr procedure <slug>`); "Run" says what ran it.

| Printed command (slice line) | Flags exist | Run |
|---|---|---|
| `mr procedure restoring-from-the-root-plate` (6255, 7449, 17659, 18784…) | exit 0 | rows `fj3_out_*` (18389), `fj3_destroyed_remedies_run` |
| `mr procedure a-card-copy-or-an-mk1-plate-copy-is-lost-or-stolen` (6305, 17899, 18224) | exit 0 | not run in J3 rows (`fj1_proc.rs` has the page); text pin |
| `mr procedure the-root-plate-is-stolen` (8779, 20120…) | exit 0 | `fj1_proc.rs`; text pin here |
| `mr procedure a-new-set-when-letters-run-out` (8828, 20314…) | exit 0 | `fj1_proc.rs`, `fj2_pages.rs`; text pin here |
| AT47 carry-over `--supersedes … --no-other-addenda --replace @i --keys @i=KEY --word1 @i=WORD1 …` (19799) | yes | `fj3_at47_runs_carry_over` |
| H-K `--replace @2 --hot-child B:24 --retire-child B/24/I` (19887, 20406) | yes | `fj3_at47_hk_runs`, `…_hk_runs_retire_child` |
| H-S `--replace @0 … --replace @2 --hot-child A:24 --first-hot-child A` (19961, 20503) | yes | `fj3_at47_hs_runs` (same text on HN as `fate_triggers`' first case) |
| H-N `--replace @2 --hot-child A:24 --first-hot-child A` (20036) | yes | `fj3_at47_hn_runs` |
| `--root-letters B,D --replace @0 … --replace @1 …` and root line `--root - --root-first-card --seat-map C,E` (20117-20120) | yes | `fj3_at47_root_line_runs` (both forms) |
| part 1b `--root-letters B,D --replace @0 …` (20205, 20582) | yes | `fj3_at47_part1b_without_root` |
| room `--room 16 … --shapes <file>` (20275) | yes | `fj3_at47_room_successor` |
| `--supersedes N --card A --replace @2 …` (20678) | yes | `fj3_at47_chain_flags` |
| root line with hot parent `--seat-map {p},{l1},hot` (20854) | yes | `fj3_at47_root_line_hot_parent` |
| HS H-K, seatless parent: `--replace @2 --hot-child E:24 --retire-child E/24/I` (20533) | yes | **no row**; probe: exit 0 (M1) |
| RN + 3 addenda, condition (iii): `--supersedes RN --card … ×3 --root-letters B,D --replace @0 … --replace @1 …` (20605) | yes | **no row**; probe: exit 0 (M1) |
| root line with kept seats `--seat-map H,I,C,E,F,G` after `--root-letters B,D`, RN + 1 addendum (20632) | yes | **no row**; probe: base command and root form both exit 0 (M1) |
| retired positional `--supersedes HN1 --card HN --no-other-addenda --replace @1 …`, AT76 at 33' (20664) | yes | **no row**; probe: exit 0, key at 33' accepted (M1) |
| N `--replace @0 …` and `--replace @0 … --replace @2 …` (`fj3_at47_r_sources`, 20430) | yes | **no row**; probe: both exit 0 (M1) |
| `mr lost-or-stolen MR1_CARD hot` (spec §7a; row 20386) | yes | `fj3_recipe_hot_command` |
| re-runs: "adding `--held @0`", "with `--held @i` in place of `--held none`", "adding `--root-letters`", "run again with `--destroyed root`", "run again without `--destroyed`" (§8.5/§8.6) | yes (`--held` repeatable) | `fj3_destroyed_rerun_adding_held`, `fj3_hot_counted_as_gone_line`, `fj3_carriers_held_signer`, `fj3_destroyed_root_letters_rerun`, `fj3_out_at42_root_rerun`, `fj3_destroyed_remedies_run` |
| AT47 line 2a "run this again with each such mr1 card as `--sibling`" | yes | `fj3_at47_sibling_letter` |
| AT47 line 10 "add `--root-letters` … after `--no-other-addenda` or the last `--card`" | yes | **no row follows it** (M2) |
| Fixture doc commands GT, GW (18604, 18642) | yes | the fixture fns run exactly the documented args (roles `N2_ROLES`/`N3_ROLES` match) |

## 4. Run what you print: findings

- **M1** [author] Five AT47 command forms in §8.7 are text-only pins
  (rows `fj3_at47_fate_triggers` HS H-K case, `fj3_at47_root_line_conditions`
  cases (iii) and kept-seat root line, `fj3_at47_chain_flags` HN1 case,
  `fj3_at47_r_sources` two N cases): no row runs them. Each ran exit 0 in a
  probe at `137b7896` with a concrete fill ("…" = kept seats' keys, roles,
  `--no-other-cards-on-these-paths`, tip; root form with
  `root_with_letters("HI")`), so no printed command fails; Minor. Fix
  (optional): add a `_runs` leg to each, as `fj3_at47_root_line_runs` does.
- **M2** [author] AT47 line 10 (`S_HINT_LIT`, the `--root-letters`
  insertion hint) is pinned as text in ~8 rows but no row follows it
  literally (insert `--root-letters B,D` after `--no-other-addenda` / the
  last `--card` of a printed command and run). Both resulting placements
  run (row `fj3_at47_part1b_without_root`; M1's RN+3-addenda probe), so
  Minor.

Rows that only pin text (no printed command in them, nothing to run):
`fj3_at47_letters_short`, `…_letters_short_new_parent`,
`…_letters_short_hot_child`, `…_check3_form`, `…_at7_form`,
`…_addendum_form`, `…_sibling_hint` (its re-run is `…_sibling_letter`'s).

No Critical outside the slice found.
