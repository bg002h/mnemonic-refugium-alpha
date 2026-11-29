# JF8 Part B: spec PR 63 build (journeys round 8)

Implementer report. Builds the Build impact of spec PR 63 (§4 "Journeys
round 7: the other spec items";
`design/agent-reports/journeys-r8/spec-pr63-build-impact.md`). Committed
locally, not pushed.

## Shas

| Repo / branch | Base | Commits |
|---|---|---|
| mnemonic-refugium `jf8b` | `0a15ce37` | RED `706c8fe2`, GREEN `cacacc48`, Core-row re-pin `a79e8a20`, docs `17566d44`, this report (next commit) |
| mnemonic-toolkit `jf8b` | `75bfdba3` | manual `85b96273` |

## Gate and Core

- `mr-gate` on the final code (head `17566d44`; the docs commit changes no
  code): exit 0. fmt 0, nextest **3175 run: 3175 passed, 31 skipped**,
  doctest 0, clippy 0, rustdoc 0, vendor-freshness 0.
- Core rows (`scripts/regtest-spend/run.sh`, bitcoind 31.1): **31 run: 31
  passed, 0 skipped**. The first Core run (at `cacacc48`) failed 1 row,
  `m14_regtest_hot_device_lost`, which pinned the old `--hot-on` device
  line; re-pinned in `a79e8a20` (S2's note checked, X0's index read from
  S1's line).
- TRACE rows by exact name (`-E 'test(/(^|::)ROW$/)'`, the filter built
  from TRACE's JF8 Part B table): 25 matched, 25 passed.
- Toolkit manual `make lint` (MR_BIN = this worktree's `target/debug/mr`):
  exit 0.

## RED evidence (per row)

Run against the base `0a15ce37` in a scratch worktree
(`/scratch/code/shibboleth/scratch-jf8b-red`, its own target dir) with only
`jf8_pr63.rs` and its `all.rs` line added: 25 run, 0 passed, 25 failed.
`jf8_pr63_2_upgrade_mixed_md1_names_each_form` was added at GREEN (not in
the RED commit) and fails on the base too.

| Row | Why it fails on the base |
|---|---|
| `jf8_pr63_2_upgrade_bag_step_quotes_path` | the clause prints `--origin-path PATH` unquoted |
| `jf8_pr63_2_upgrade_nofp_md1_prints_privacy_preserving` | the clause prints `--origin-fingerprint FP` for an md1 with no fingerprints |
| `jf8_pr63_2_upgrade_mixed_md1_names_each_form` | one clause, unquoted, fingerprint form for both seats |
| `jf8_pr63_3_sheet_prints_both_cold_records_and_no_xpub` | the sheet prints the `<j>/<fp>/<path>/<xpub>` placeholder form, no records |
| `jf8_pr63_3_nofp_sheet_has_the_00000000_parenthesis` | same; no `00000000` record or parenthesis |
| `jf8_pr63_3_sheet_records_bind_by_the_typed_number` | same; no `@0=` record |
| `jf8_pr63_4a_bag_step_route_with_fingerprints` | the step says "`mk encode` from each seed's xpub derived there" |
| `jf8_pr63_4a_bag_step_route_without_fingerprints` | same |
| `jf8_pr63_4b_create_missing_key_asks_for_plate_or_record` | the remedy asks for "the xpub at m/…" |
| `jf8_pr63_6_current_min_lead_above_the_scan_names_the_flag` | prints "this slot ends within the heir's scan: move to a new set" |
| `jf8_pr63_6_address_repeats_the_scan_refusal` | `address` repeats the old text |
| `jf8_pr63_6_default_min_lead_in_days_without_the_tail` | old text, no "30 days (the default)" |
| `jf8_pr63_6_lead_at_or_before_the_tip_reads_none` | old text, no "none" |
| `jf8_pr63_6_hours_under_the_default_read_less_than_one_day` | old text, no "less than 1 day" |
| `jf8_pr63_9a_export_reruns_once_on_stderr_and_keeps_the_tail_on_stdout` | stderr carries the rerun 4 times (count assert) |
| `jf8_pr63_9a_verify_reruns_once` | the rerun is printed 3 times (stdout set-aside line, refusal, run line) |
| `jf8_pr63_9a_member_refusal_keeps_its_tail` | the set-aside line "plate at m/270028'/1'/0': no seat of this card" is printed |
| `jf8_pr63_9b_recipe_names_the_seeds_as_export_does` | the recipe prints `--seeds "SEED_1,SEED_2"` |
| `jf8_pr63_10a_compromised_card_without_a_child_entry` | the kit note reads "set <id> is compromised: never pass `--hot-on <id>`" |
| `jf8_pr63_10b_hot_on_with_a_hot_seat_asks_no_name` | `create` refuses: it asks the device name, none on stdin |
| `jf8_pr63_10b_hot_on_sharing_form_asks_no_name` | same |
| `jf8_pr63_10b_hot_on_record_run_keeps_not_checked_and_shares_lines` | same |
| `jf8_pr63_10b_hot_on_record_run_note_lists_its_tried_children` | same |
| `jf8_pr63_10c_record_run_says_where_the_letter_comes_from` | no letter line |
| `jf8_pr63_10c_hot_on_record_run_has_no_letter_line` | `create` refuses (device-name question, no stdin answer) |

No mutation proofs beyond this RED run were made; the base run is the
proof each row can fail.

## Build impact item → what was built, where

- **(1), (5), (7), (8):** none, as the build impact says.
- **(2)** `crates/mr-codec/src/kits.rs` `bag_step`: the `upgrade`
  `--from-md1` clause quotes `"PATH"`; a keyed seat the md1 declares no
  fingerprint for gets `--privacy-preserving` in place of
  `--origin-fingerprint FP` and "(XPUB and PATH the seat's, …)". New
  `KitCard::md1_no_fingerprint`, filled in `crates/mr-cli/src/create.rs`
  from `UpgradeMd1::fingerprint`. Mixed md1: one clause per form (E58
  reading 1). Re-pinned `jf7_r7_21_bag_step_offers_from_md1_only_for_keyed_seats`.
- **(3)** `kits.rs` `remint_sheet_keys` (replaces `REMINT_SHEET_KEYS`) and
  `sheet_records`; `remint_create_keys` / `remint_upgrade_keys` /
  `remint_note` take the records. Each record is spelled by
  `seatkey::as_record` from the kit's own seat-key line, xpub replaced by
  XPUB; typed `<j>` on `create` via new `RemintInputs::typed_numbers`.
  Re-pinned `jf6_s50_3_sealed_sheet_names_the_seat_key_lines_and_the_record_remints`.
- **(4)** (a) `bag_step`'s route in the card's form; (b)
  `crates/mr-cli/src/create.rs` "has no key" text. Re-pinned
  `jf6_s50_13a_bag_step_for_a_broken_or_lost_bag` (its "no `mk encode
  --xpub`" guard now "no `mk encode --xpub tpub`"),
  `jf14_create_missing_key_names_path`, `m13a_fold_typed_missing_key`.
- **(6)** `crates/mr-codec/src/current.rs` `within_scan_refusal` at both
  former sites; `ENDS_WITHIN_SCAN` is now the fixed prefix, so the three
  `m14_regtest.rs` uses match unchanged; `Query::min_lead_given`, set from
  clap's value source (`crates/mr-cli/src/common.rs` `MIN_LEAD_GIVEN`,
  `main.rs` `parse_cli`); `crates/mr-codec/src/handout.rs`
  `deadline_current_line` takes it and repeats the scan refusal in
  `address` and `member`. Re-pinned the pinned-constants snapshot,
  `m11_current_ends_within_heir_scan_refused`,
  `m12_fold_current_refusals_before_run_end`.
- **(9)(a)** `crates/mr-codec/src/seating.rs`: the other-network set-aside
  line folded into the empty seat's note in every verb;
  `crates/mr-codec/src/plates.rs` `without_rerun`, `is_rerun_note`;
  `crates/mr-cli/src/export.rs` (stderr only: seating warnings and stderr
  copies of stdout lines) and `crates/mr-cli/src/seat.rs` (`verify` only)
  drop the tail. Re-pinned `jf6_r6_4_verify_text_is_unchanged`,
  `jf6_r6_3_verify_mixed_plates_name_the_odd_key`,
  `jf10_wrong_network_plate_names_network`,
  `jf3_export_wrong_network_plates_exit_1`.
- **(9)(b)** `crates/mr-cli/src/member.rs`: `GIVEN_SEED_n` via
  `export::given_seed_name`. Re-pinned `jf2_s5_forspend_recipe_runnable_commands`,
  `jf3_mp_recipe_rerun_line_prints_the_given_keys_quoted`,
  `jf4_4_recipe_keys_collapse_a_newline`, snapshots
  `member_oh_for_spend_slot1`, `member_hot_compromised_for_spend`.
- **(10)(a)** `crates/mr-codec/src/history.rs` `creator_notes`,
  `HotChildPlan::compromised_no_entry`.
- **(10)(b)** `history.rs` `hot_on_note`, `creator_notes` (note in place
  of the device line), `screen_prints` (no merge print), `hot_on_plan`
  (a record run's tried children carried); `crates/mr-cli/src/create/hotrun.rs`
  `finish` (no name asked), `words` (none), `beside_words` (note in place
  of the load line). Re-pinned `jfn_hot_on_device_line`,
  `m13a_create_flag_hot_on`, `m13b_upgrade_flag_hot_on`,
  `m10b_kitnote_device_sets`, Core row `m14_regtest_hot_device_lost`.
- **(10)(c)** `hotrun.rs` `beside_words`: the letter line in a record run
  without `--hot-on`.
- **Toolkit manual** `docs/manual/src/40-cli-reference/45-mr.md`
  (`85b96273`): bag-step route and `--from-md1` clause, sheet records,
  "has no key", the `--min-lead` refusal (and `address`'s repeat),
  wrong-network lines (Network convention row), `GIVEN_SEED_1` in the
  recipe, the three hot texts. The bind hint/lead and `mr units` labels
  were already mirrored (as built) and are unchanged.
- **Docs:** TRACE "JF8 Part B: spec PR 63 build (phase JF8, errata E58)",
  25 rows, quotes checked by script against the cited spec lines, phase
  row JF8 25 (P 25), Total 2,472 → 2,497 (re-summed by script); every
  jf8 test fn is a TRACE row (script). Errata `## E58 … journeys round 8`
  with "Part B: spec PR 63 build", "— readings", "— spec-thread items".
  FOLLOWUPS: new `mr-jf8-b-spec-pr63-thread-items`; progress line on
  `mr-r7-spec-thread-items`.
- No new `Error` variant (m9_guard `every_error` untouched). m13a bans:
  none of the banned tokens in added non-test lines (grep).

## Vectors and GS

- `mr vectors --out DIR` + `diff -r` against `crates/mr-codec/tests/vectors`:
  exactly two files differ and were re-pinned,
  `m10b_floor_vec_r29i1_stale.json` and `m10b_floor_vec_r30m2_cheap_only.json`:
  in each, a `--hot-on` step's kit note
  `"device phone P: child 24/0 of seed A; sets V, S"` became
  `"child 24/0 of seed A is already on a device: load nothing; add set V to each device line in your kit notes that lists child 24/0 of seed A"`,
  and its screen print `"device phone P: if an earlier line names this device, …"`
  was dropped. After re-pin the regenerated corpus is identical.
- GS snapshots: unchanged (`gs_items` passes); no baseline binary was
  needed.
- insta snapshots re-pinned (not GS): `pinned_constants` (the constant's
  new fixed prefix), `member_oh_for_spend_slot1` and
  `member_hot_compromised_for_spend` (`GIVEN_SEED_1,GIVEN_SEED_2`).

## Build impact vs spec

No disagreement changed what was built. Fixture substitutions (E58 reading
5, 7): J5's card is not in the repo, so `--min-lead 4000` stands in for
3700 (which answers on the fixture); a shifted row stands in for a
to-deadline row; the heir-file half of (9)(a) has no one-plate run that
writes a heir file (a missing seat refuses), so the stdout line's tail is
what is tested.

## Spec-thread items (E58 Part B; FOLLOWUPS `mr-jf8-b-spec-pr63-thread-items`)

- **ST-B1:** the seed-form hot-child line's "(the words are printed on
  stderr)" is false under `--hot-on`; the build leaves it out (no text
  invented). The spec could give that form its own parenthesis.
- **ST-B2:** `member` and `address` print "these plates are for …" too
  (`seat.rs`), though §7 names `export` and `verify`; their notes keep the
  tail, so `member --for-spend` still shows the rerun three times.
- **ST-B3:** build texts the spec does not quote: one clause per form for
  a mixed md1; "XPUB and PATH" glosses of the `--privacy-preserving`
  forms; the set-aside fold in every verb (also with keys on the run's
  network); `export`'s "plates were set aside (above)" line dropped when
  every set-aside line is folded.

## Not done

- No mutation proofs beyond the RED-on-base run.
- The ten-seed `GIVEN_SEED_01` form in `member`'s recipe is not tested by
  its own row (it reuses `export::given_seed_name`, tested by `export`'s
  rows).
- The scratch RED worktree `/scratch/code/shibboleth/scratch-jf8b-red`
  (detached at `0a15ce37`, with the test file copied in and its own
  `target/`) is left in place; removing it needs `git worktree remove
  --force`, which this run does not use.
