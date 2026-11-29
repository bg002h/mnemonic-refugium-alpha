r1-HK: 0C/0I/2M/1N

# J3 build plan review r1, slice HK (Steps 8-9, §8.8-§8.9) at `ad0b5ec8`

## Progress
- Done. Read §3, §7, Step 8 (9280-10348), Step 9 (10349-11151), §8.8 (20577-21711) and §8.9 (21712-23274) in full, plus the spec's §5f *Paths*, *AT43*, *AT48*, "E and S", *Kit notes* and *The hot-device recipe per shape*, and step L's `fewest_with`/`subsets`/`slot_epochs`.
- Built in `/scratch/code/shibboleth/scratch-j3-r1-HK` (detached at `ad0b5ec8`): step 1's touch lines, then `plan-edits.py` steps D, R, E, M, L, V (with its touch line), O, G, S, H, K. Every block applied with the counts the plan gives (H: 4 edits/3 files; K: 20/20). I skipped the full replay because §7 already ran it.
- Measured: the RED capture `kits.json` sha256 `02002d3a…0a56` (the same as the plan's). After K, `mr vectors` gives 13 changed files, and their hashes match step 9's (I checked two by hand: roles_basic `4414f2f3…`, no_cold_owner_key `b9a505c8…`). The K20 note's per-vector AT52/AT73 counts match each vector's kit roles: the co-signer kits are only in `m10a_hot_vec_no_cold_owner_key`, 2 of them.
- Ran the slice's rows, the guards and the re-pinned tests (`fj3_kit*`, `fj3_destination*`, `fj3_at48*`, `fj3_od_*`, `fj3_om_*`, `fj3_held_*`, `fj3_compute_renumbered*`, `fj1_guard`, `fj2_guard`, `fj2_t21`, `m13a_create_kitnote*`, `m11_member_compromised_dest*`, `m11_golden`, `m10a_kit*`, `corpus*`): `187 tests run: 187 passed`.
- Checked every §5f literal in H1/K1/K3 against the spec, whitespace-normalised: E_AND_S, both AT48 forms, AT48_NO_PATH, "With …", the older-epoch line, AT72, AT52, AT73 and the destination header/(a)/(b)/(c). All verbatim.

## Create-input table (commands the slice prints)
| Command | Where | Checked against | Result |
|---|---|---|---|
| `mr member <c> --network <net> [--shape k] --epoch E --slot S --for-spend --compromised --height H --time T --seeds THEIR_SEEDS --keys KIT_PLATES KIT_SEAT_CHECKS <chain>` (AT48, both forms) | H1 `h_member_command` | member.rs clap: positional `card` 1.., `--shape` Option, `--compromised` bool, `--card` (ChainArgs); `--kits-updated` conflicts with `--for-spend`, and the command does not print it | Rows run it: `fj3_at48_member_runs`, `…_member_no_plates`, `fj3_od_at48_reads_e_s` (E=0,1), `…_time_and_both_forms`, `…_chain_cards_order` (SA's). I also ran two the rows do not: N's own line in the N+A+SA run (`--card A --card SA`) exits 0, and HN's line on HN+AH, in both card orders, exits 0 with the destination rule |
| The same without `--compromised` (older-epoch line after the AT43 line of a shape that is not compromised) | H3 `older_epoch` | as above | Run by `fj3_od_at43_reads_e_s` and `fj3_om_at43_not_compromised_older_epoch`, plain: "migrate on spend" prints |
| `mr export` with every card (E and S, AT72) | text | prose, no full command | Pinned as text only |
| `mr procedure a-seed-plate-or-signer-is-stolen` step 3 (E and S) | text | page 13694-13767: step 3 names (a) and (c) and says (b) is step 4's successor | Consistent. The page's run is step P's |
| `mr lost-or-stolen` given every item / `mr address` on that card or the successor (destination (a), (b)) | K3 | AT47 (S), `address` | `m14_regtest_hot_lost_step4` runs `address` on the successor with `--kits-updated` (M-6 stays Minor, fails closed) |

## Case tables (decided output per input)
- **AT48 line** (`at48_line`). <U> opening now gives no line. Now-to-old-deposits gives the first form with the command. An absolute or both-parts opening gives "cannot … Its <path> path opens to you …" with the command. No opening gives "cannot …" with no command. Then a shortfall gives "With <letters> as well … all of it/it". With no shortfall and no opening it gives AT48_NO_PATH; with no shortfall and an opening, nothing more. Every cell matches §5f, and each one is reached by a row except the both/abs time axis (H-D6, disclosed).
- **Older-epoch line**. It prints once, after the first AT43 (G) or AT48 line a member e ≠ e_s changes. It carries `--compromised` exactly when that line's shape is in its card's `compromised` set. Validity is contiguous 0..=E_s (eval.rs `member_valid`/`last_valid_epoch`), so `could_change`'s range is exactly the valid members.
- **"E and S"**. It prints once, after the first line that printed the command. An older-epoch line counts. An AT48 line with no command does not (H-D8).
- **<chain cards>**. Every other value in `run.strings`, in the order given. `--sibling` cards sit in `run.siblings` (lost_or_stolen.rs L97), so they never reach <chain cards> or the `run.cards.len() > 1` test of H-D7.
- **<letters> order (Q8)**. The `Quorum::Sets` arm collects a `BTreeSet<BTreeSet<u8>>`. The tree arm uses `subsets` over a sorted list. Both give equal-size sets in lexicographic card-seat order, which is the erratum's "compared seat by seat, lowest first". It is correct by construction; the missing CLI row is the gap §7 lists.
- **Kit lines** (K2). AT72 goes in a creator's kit when `newer_card_notes` is set, AT52 in a co-signer's kit, AT73 in every kit, in that order, after the rehearsal line. The guard's base hash shows nothing follows them in any of the 43 golden outputs. <heir> is in `--role` order with the "or" list. This matches §5f AT72/AT52/AT73 and K-D1 to K-D5.

## Findings

- M-1 [author] Plan 9921-9926 (`at48_line`), with H2 `shortfall_at` and step L's `fewest_with` (3559-3600). <letters>' alternatives come from ONE path: the first path with the fewest seats needed, because `<` keeps the earliest. The Q8 erratum's "when several sets of that fewest size sign such a path" can be read across paths, but the clause has a single "<path>", so it cannot name two. The build's reading is safe advice: the seats named do sign the path named. But H-D1 to H-D9 do not record it. Fix: add one line to H's Decisions, "<letters>' sets are those of the one path the shortfall names (ties by path order); a same-size set on another path is not listed". No code change.
- M-2 [author] Plan H3 `older_epoch` (about 9850-9857): `run.analysis.cards.get(card)`. Mutating it to `.get(0)` (read `--compromised` from the positional card's shape k, not the line's card) survives every `fj3_*` row I built: `189 run: 175 passed, 14 failed`, and all 14 failures are step P's rows, which were not built. §7's known gaps do not list this. The code as written is right, so no output is wrong. The gap is that the rule's card input is unpinned (lesson (a)): no fixture puts an epoch-varying lock on a non-positional card. Add it to §7's "Known gaps": "the older-epoch line's `--compromised` read per card (no fixture has an older-epoch line after a line of a card other than the positional one)".
- N-1 [author] Plan 9370-9372: Step 8's "What to build" says "Three edit blocks: H1 …, H2 …, H3 …". There are four; H4 replaces the R920 stub. The run line, "applied 4 edit(s)", is right.

## Deferred minors in this slice's text (re-graded)
H's r1 M-2, M-8, M-11; r2 M-4; r3 M-1, M-2, M-5; r4 N-1, M-4. K's r2 M-3, M-6; r4 M-4. None is now C or I. M-11, r3 M-2 and r4 N-1 fail closed as measured. The r3 I-4 note and r4 M-3 are decided by Q9 B+, and K3, K18, K19 and R701 carry it verbatim. That was checked by `fj3_destination_rule_lines`, which passes, and by the literal comparison above.

## Outside the slice (Critical only)
None.

## Design concern (ungraded)
None.
