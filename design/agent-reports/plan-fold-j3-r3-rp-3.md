r3-rp-3: 0C/0I/2M/0N

# J3 build plan review r3, slice rp-3 (run what you print)

Scope: Steps 8-13 (9471-14338), §6-§7 (14339-14480), §8.8-§8.10
(21059-25037), toolkit PR edits T at `16ba5bbf`. Plan head `4733f4e4`.
Checks 1 (create-input table) and 4 (run what you print) only.

## Progress
- [x] inventory of printed commands in the slice: AT48 and the
  older-epoch line's `mr member` command (H1 `h_member_command`), the
  "E and S" gloss, AT72/AT52/AT73 (K1), the destination rule (K3), the
  root-procedure rewrites (P10-P15), the ten J3-touched `mr procedure`
  pages, the T-added manual text, the step 13 `sh` blocks.
- [x] create-input table (below).
- [x] run what you print, including three commands no row runs (below).
- [x] scratch worktree `scratch-j3-r3-rp-3` (at step-11 commit `137b7896`)
  removed.

## Create-input table

Method: every backticked `mr …` span in (a) the 10 pages `mr procedure
<name> --network testnet` prints at the replay's `mr` (`137b7896`
build), and (b) the lines the T edits add to `45-mr.md`
(`git diff 16ba5bbf 552895f5` in the kept toolkit replay), checked by a
script against the flag list of that subcommand's `--help`. 25 spans in
the pages and 81 in the manual. Result: no unknown flag. Every
`mr procedure <name>` the J3 texts, pages and manual name is one of the
27 names `mr procedure` lists.

| Command (where printed) | Flags/positionals vs clap | Result |
|---|---|---|
| AT48 / older-epoch `mr member <strings> --network N [--shape k] --epoch E --slot S --for-spend [--compromised] --height H --time T --seeds THEIR_SEEDS --keys KIT_PLATES KIT_SEAT_CHECKS [--card …]` (H1) | all exist on `member`; `--compromised` is a bool there; `--seeds`/`--keys` are multi-value and end at the next flag, so KIT_SEAT_CHECKS (`--seat-check {id}:@i=sc:X`, flag included, as kits.rs L3596 prints it) and `--card` parse | ok |
| E_AND_S's `mr procedure a-seed-plate-or-signer-is-stolen` step 3 | page exists; its step 3 names (a) and (c), (b) as the successor | ok |
| `mr lost-or-stolen MR1_CARD ITEM --card … --held SEATS --network … --height H --time T` (first-steps page, manual) | `--held` reads to the next flag, which follows | ok |
| `mr lost-or-stolen MR1_CARD [--destroyed] root --root-letters …` (root-stolen, kept-as-lost pages) | ok | ok |
| `mr export MR1_CARD --card … --seeds "YOUR_SEED" --keys KIT_PLATES …`, `mr member CARD … --shape K … --for-spend …` (heir-chain page) | ok | ok |
| `mr lost-or-stolen` synopsis and flag table (T11) | equal to `lost-or-stolen --help`, `--sibling <mr1>` included | ok |
| step 13: `gh -R … pr create --draft --base --head --title --body-file`, `gh pr create …` | flags exist in `gh pr create --help`; origin of both repos is `bg002h/*`; `build/fold-j3` is pushed with `-u` by step 11 (so Z's bare `git push` has an upstream) | ok |
| step 13: `plan-edits.py … --step Z --subst TPR=$TPR` | `--subst` exists; `--check` at `137b7896`: `Z1 OK`, `Z2 OK`, "all 2 edit(s) of step Z apply"; an empty TPR is refused by the script | ok |
| step 13: pr-body "No .github/ or CI change; no dependency change" | `git diff --stat fc604a2b 137b7896 -- .github ci Cargo.toml Cargo.lock` empty | true |

## Run what you print

Rows in the slice that run their printed command, filled
(`h_run`/`p_fill`): `fj3_at48_member_runs`, `fj3_at48_member_no_plates`
(incl. the "leave `--keys` out" leg and its refusal),
`fj3_od_at48_reads_e_s` (second form, both epochs),
`fj3_od_at43_reads_e_s`, `fj3_od_at43_compromised_older_epoch`,
`fj3_om_at43_not_compromised_older_epoch`, `fj3_od_e_s_past_slot_end`,
`fj3_at48_time_and_both_forms`, `fj3_at48_chain_cards_order` (SA's line,
with `--card` chain values), `fj3_at48_r_empty` and
`fj3_at48_r_empty_destroyed_rerun` (the warning's re-run),
`fj3_proc_page_first_steps`, `…_root_stolen`, `…_kept_as_lost`,
`…_heir_chain`, `fj3_proc_ms_encode_runs`,
`fj3_proc_first_steps_live_card`, `fj3_at66_completed_by_refusals`.

Rows that pin a printed command by text only: `fj3_at48_text` (its line
is run by `fj3_at48_member_runs`), `fj3_compute_renumbered_shape`'s
thresh leg, `fj3_at48_chain_cards_order`'s N line,
`fj3_at48_older_epoch_once`, `fj3_held_binds_by_seed`'s and
`fj3_at48_shortfall`'s lines (no command in them).

Commands no row runs, run here on the step-11 tree (temporary tests in
my worktree, removed):
1. `fj3_at48_chain_cards_order`'s line for the retired card N (`mr member
   <N> … --card <A> --card <SA>`), seeds C, plates N@0 and N@2: exit 0,
   destination rule, no "migrate on spend".
2. The thresh leg's line (`wsh(thresh(2,pk(@0),s:pk(@1),sln:after(1001000)))`),
   seeds B, plate C: exit 0; member prints "path 1 of @0, @1: your
   seeds sign it; opens …", matching AT48's "Its 1 of {B, C} path".
3. The "E and S" gloss's "for the hot seat: its parent's, or the hot
   child's own ms1 plate": HN's shape-1 AT48 command with `--seeds
   <D words> <ms1 of X0>` `--keys <HN plate @0>`: exit 0; with `--seeds
   <D words> <B words>` and `--keys` left out: exit 0.

## Findings

- M-1 [author] PLAN:14298-14306 (step 13): `git commit -F
  target/gate/z-msg.txt` runs in the block, but the file's text comes
  after the block, with no "write it before the command" (unlike
  `manual-pr-body.txt`). Run in reading order, the commit fails ("could
  not read log file") after plan-edits has written FOLLOWUPS. Fails
  closed; step 11's `close-msg.txt` has the same layout and the replay
  got through it. Fix: "Write `target/gate/z-msg.txt` (below) with your
  file-editing tool before this block."
- M-2 [author] PLAN:21130-21160 (`h_fill`): every section H row drops
  `KIT_SEAT_CHECKS`, so no row runs the AT48/older-epoch command with a
  `--seat-check` value in that slot. The parse is sound by the clap table
  above (the value carries its own flag), so this is a coverage gap only.

## Outside the slice (Critical only)
None.
