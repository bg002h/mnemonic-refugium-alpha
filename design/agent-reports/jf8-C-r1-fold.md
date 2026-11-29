# JF8 Part C: review r1 fold

Implementer report for the fold of `design/agent-reports/whole-diff-mr-JF8-C-r1.md`
(C=0 I=1 M=5 N=3, persisted at `64981ae6`). Committed locally, not pushed.

## Shas

| Repo / branch | Base | Commits |
|---|---|---|
| mnemonic-refugium `jf8m` | `64981ae6` | RED `6a09f564`, GREEN `8a3b40c9`, docs `ce58acd3` (TRACE, errata E58 "Part C: review r1 fold", FOLLOWUPS), this report (next commit) |
| mnemonic-toolkit `claude/project-thread-o0042a` | `5d06d6cc` | manual `95959157` |

## Gate and Core

- `mr-gate`, run once on the GREEN code (the docs and report commits change no
  code): exit 0. fmt 0, nextest **3306 run: 3306 passed, 31 skipped**, doctest
  0, clippy 0, rustdoc 0, vendor 0 (wall 84 s).
- Core rows (`scripts/regtest-spend/run.sh`, bitcoind 31.1): **31 run: 31
  passed, 0 skipped**.
- The fold's TRACE rows by exact name (5 `jf8_c_r1_*` and the re-pinned
  `jf8_pr64_4_a_value_confirms_a_hot_child_filler_too`): 6 run, 6 passed.
- Toolkit manual `make lint` from `docs/manual` (`MR_BIN` = this worktree's
  `target/debug/mr`): exit 0.
- Vectors: `mr vectors --out DIR` and `diff -r` against
  `crates/mr-codec/tests/vectors`: identical. Nothing re-pinned.
- Code bans in the added non-test lines (grep): none.

## RED evidence

The 5 new rows (`crates/mr-cli/tests/jf8_c_r1.rs`) were run against the base
`64981ae6` in a scratch worktree (`/scratch/code/shibboleth/scratch-jf8c-r1`,
its own target dir). 4 fail, each for its own reason, and 1 guard row passes.

| Row | At the base |
|---|---|
| `jf8_c_r1_i1_a_creator_holding_every_seed_follows_the_seat_map_line_to_exit_0` | `assert_ne!(exit, 2)` fails: `error: a value is required for '--keys <mk1…\|records>...' but none was supplied` |
| `jf8_c_r1_i1_a_hot_card_kit_holding_both_seeds_follows_the_seat_map_line_to_exit_0` | the same exit 2. The printed line has no `"THEIR_DEVICE_RECORD"` (M-1), so the literal run ends in a bare `--keys` |
| `jf8_c_r1_i1_one_line_for_two_kits_says_when_to_leave_keys_out` | no ", leaving `--keys` out …" clause on the shared line |
| `jf8_c_r1_m3_a_pasted_seat_check_placeholder_names_the_seat_check_arguments` | the refusal reads "put the mk1 plates or `[fingerprint/path]xpub` records, each in quotes there" |
| `jf8_c_r1_i1_a_kit_with_plates_keeps_keys` | passes, by design: it guards that a kit with plates keeps `--keys` |

M-4 mutation proof (same scratch worktree, the fold applied): with
`confirm_seeds_by_values` confirming `Filler::Seed` only, not
`Filler::Child`, `jf8_pr64_4_a_value_confirms_a_hot_child_filler_too` fails at
its `code(&o, 0)` after the value is given ("warning: seat 0: unconfirmed …").
The scratch worktree is left in place (detached at `64981ae6`, the fold
applied and the mutation in place, uncommitted).

## Advice followed literally

Each text was run as printed, with its placeholders filled. The rows are the
proof.

- **"Seat map unverified", Scenario A** (2-of-3 with fingerprints,
  `alice=creator:A,B,C`). Each seat's line now reads `mr verify MR1_CARD
  --network testnet --seeds "THEIR_SEED" THEIR_KIT_SEAT_CHECKS`. Followed
  with alice's seeds and her kit's values (none), it exits 0 with "verify:
  passed".
- **Scenario B** (owner-heir, `--hot @0 --hot-child A:24 --no-fingerprints
  --seat-map C,B --accept-typed-letter @1`, `alice=creator:A,B`, seed A
  given). Seat 1's line reads `--keys THEIR_KIT_MK1_PLATES
  "THEIR_DEVICE_RECORD" THEIR_KIT_SEAT_CHECKS`. Followed with her seeds A and
  B and her device records (the hot child 24/0's at seat @0's path, seed B's
  at seat @1's), it exits 0.
- **A kit with plates** (bob, `cosigner:B`). `--keys THEIR_KIT_PLATES
  THEIR_KIT_SEAT_CHECKS` with his two plates and two values ends "verify:
  passed".
- **The shared line** (seed A in alice's kit, which holds every seed, and in
  bob's, which holds plates). The line reads `…--keys THEIR_KIT_PLATES
  THEIR_KIT_SEAT_CHECKS`, leaving `--keys` out when their kit holds no plate
  and no value, at their kit …`. Followed at bob's kit with his plates and
  values, and at alice's kit with `--keys` left out, both runs exit 0.
- **M-3 remedy.** `THEIR_KIT_SEAT_CHECKS` and `EXECUTOR_KIT_SEAT_CHECKS`,
  pasted after bob's plates, are refused with the new text (exit 1).
  Following it, with bob's kit values each after `--seat-check`, the run ends
  "verify: passed".

Not reached by the literal follow, and pre-existing (review advice rows 10
and 13): THEIR_SEED and "THEIR_DEVICE_RECORD" are singular. A kit that holds
several seeds and gives one seed or one record is refused for its other
seats, exit 1, and the refusal names the remedy. The rows give every seed and
record the kit holds. This is recorded as spec-thread item ST-C8.

## Snapshot lines moved

91 lines in 12 files. Each line moved only by losing ` --keys
THEIR_KIT_PLATES` from the "seat map unverified" check, and all 91 are
text-only. A script checked that every changed line pair is equal once that
one edit is undone (0 mismatched, line counts unchanged). The files are cards
whose kit for the seat's seed holds every seed:

| File | Lines |
|---|---|
| `gs__create_height31_out` | 16 |
| `pe__create_height8_out` | 16 |
| `m13a_fold_r5__3of5_create` | 7 |
| `m13a_fold_r5__block_table_seeds` | 1 |
| `m13a_fold_r5__decaying_create` | 14 |
| `m13a_fold_r5__nums_create` | 2 |
| `m13a_fold_r5__oh_create` | 2 |
| `m13a_fold_r5__oh_tr_create` | 2 |
| `m13a_fold_r5__older12_create` | 12 |
| `m13a_fold_r5__role_vault` | 1 |
| `m13a_fold_r5__stress_create` | 16 |
| `m13a_fold_r5__word1_abandon` | 2 |

The snapshots were regenerated with this build's `mr` (`MR_R5_BASELINE_BIN`,
`MR_GS_BASELINE_BIN` and `MR_PE_BASELINE_BIN` set to it), as Part C did.

Re-pinned rows:
- `jf9_printed_mr_commands_name_network`: the creator holds every seed, so
  the check has no `--keys`.
- `jf3_mi_no_fingerprints_check_names_record`: its fingerprints half now
  asserts the no-`--keys` form and no record.

## Finding → change

- **I-1.** The fix:
  - `create` now takes each "seat map unverified" check's `--keys` from the
    kits that hold the seat's seed (`kits::unverified_keys`, applied after
    `build_kits`).
  - The seating prints the form for a kit not known and records each check in
    `CreateLetters::unverified` (`seating::unverified_check`,
    `seating::unverified_keys`).
  - `--keys` is printed only for a kit that holds an mk1 plate or needs its
    device record. Without it the check is `--seeds "THEIR_SEED"
    THEIR_KIT_SEAT_CHECKS`.
  - Several differing kits share one line, which adds ", leaving `--keys` out
    when their kit holds no plate and no value,". So does a seat whose seed
    no kit holds, on a card with fingerprints.

  This is the precise form wherever the kits agree. THEIR_KIT_SEAT_CHECKS
  stays in every form, as the spec has it (ST-C1). The spec text is
  spec-thread item ST-C8, beside ST-C1.
- **M-1.** The record's condition is `kit_gives_values`, which counts the hot
  seat as held through its parent. It replaces the letter heuristic, and
  `LetterInputs::role_letters` and `kits::role_letter_sets` are removed.
  Scenario B's row covers a hot card.
- **M-2.** Not changed. Step (2) is spec-verbatim (L18463), and its refusal
  names the remedy. Recorded as spec-thread item ST-C9.
- **M-3.** A pasted `*_SEAT_CHECKS` placeholder now reads "in its place put
  the `--seat-check` arguments the kit notes or bag sheet give, each with its
  flag, or nothing when they give none" (`keys.rs`). The manual's "Printed
  placeholders" row has the new text. Recorded as ST-C12.
- **M-4.** The row takes its value from `create`'s kit notes (alice's, seat
  @1), not from the refusal's `sc:`. The mutation proof above shows the row
  can fail for item (4)'s own reason.
- **M-5.** `FOLLOWUPS.md` `mr-guard-sweep-speed` keeps the ruling's "Closed."
  as given. A following sentence scopes it to the open-scan question (spec
  PR 64 item (16)), and the entry stays `open`.
- **N-1.** In the manual, the two spans now end before the binding or flag,
  which follows in its own span, with a short gloss.
- **N-2.** Not changed (spec-conformant, Q31). Recorded as ST-C10.
- **N-3.** Not changed (spec-verbatim, the plate twin's form). Recorded as
  ST-C11.

Docs:
- TRACE "JF8 Part C: review r1 fold" has 5 rows, with quotes located by
  script.
- JF8 goes from 151 to 156 (P 156). The Total goes from 2,623 to 2,628 (P
  1,019 to 1,024), re-summed by script.
- All 165 `jf8_` functions are TRACE rows (script).
- Errata E58 "Part C: review r1 fold".
- FOLLOWUPS: `mr-jf8-c-spec-pr64-thread-items` has ST-C8 to ST-C12, and
  `mr-journeys-rerun-fixlist-r8` has its Part C bullet.
