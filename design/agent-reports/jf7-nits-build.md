# JF7 Nits build report

Branch `jf7-importants`, from `6bb567d0`. Toolkit worktree `jf7i`, from `d235da70`.

## Shas

| Repo | Commit | sha |
|---|---|---|
| mnemonic-refugium | RED (7 rows, `jf7_n_`) | `1b947c1b` |
| mnemonic-refugium | GREEN (code, row corrections, jf4 re-pin) | `4b831061` |
| mnemonic-refugium | docs (TRACE, E57 "Nits", FOLLOWUPS) | `bd89a781` |
| mnemonic-refugium | this report | the commit that adds this file (`git log -1 -- design/agent-reports/jf7-nits-build.md`) |
| mnemonic-toolkit | manual `45-mr.md`, lockstep | `cb3d724c` |

## Gate and Core

- `mr-gate` once, at `4b831061`: fmt 0; nextest 0 (**3116 run, 3116 passed, 31 skipped**); doctest 0 (1 passed); clippy 0; rustdoc 0; vendor 0. The docs commit changes no code.
- `mr vectors --out DIR` against `crates/mr-codec/tests/vectors`: `diff -r` identical. No snapshot re-pinned (one row re-pinned: `jf4_nit_j1d_single_key_line_says_seat_on_a_tr_policy`).
- TRACE rows by exact name: `jf7_nits` runs 8, 8 passed; TRACE JF7 "Nits" lists 8.
- Core rows, `scripts/regtest-spend/run.sh` (bitcoind 31.1): **31 run, 31 passed**, exit 0.
- Toolkit `make lint` from `docs/manual` with the given binaries: exit 0 (OK).
- Counts per phase, re-summed by script: JF7 91 to 99, Total 2,432 to **2,440** (P 831 to 839); every row's columns sum to its Rows.

## RED evidence (`1b947c1b`)

6 of 7 rows failed, each for its own reason:

| Row | Failure |
|---|---|
| `jf7_n_j1n1_export_spend_line_carries_the_seat_check_values` | the spend line ends `--keys "@2=…"` with no `--seat-check` |
| `jf7_n_j1n3_swapped_set_id_and_digest_are_named` | missing "…is this card's digest, not its set id: give it with `--digest`" |
| `jf7_n_j1n6_tr_single_key_line_names_where_the_map_is` | the old "see the map of policy keys" text |
| `jf7_n_j7n1_verify_card_form_passphrase_gets_the_note` | clap's list alone, no note |
| `jf7_n_j7n2_mixed_case_mk1_plate_has_a_next_step` | "mixed case in input string" with no next step |
| carried (a), plate row | exit 0 and silent (no warning, no refusal) |

The 7th row, carried (b) `jf7_n_c_b_export_single_candidate_arm_refuses_by_half`, passed at RED (it pins behaviour that already held). A `panic!` inserted in the `n_all == 1` arm made it fail with exit 101 at `export.rs:2418` (the arm is reachable; the earlier 2,036 rows did not fail with that `panic!`). The `panic!` was removed and the file restored with `git checkout`.

At GREEN, carried (a)'s row was corrected: the RED row expected a warning in `member` and `address`, but spec §4 ("every other verb finds that the plate does not satisfy the slot, so the rule fails") makes it a refusal there, and `member` and `address` are the only verbs that read a record as a confirmer (`member --for-spend` refuses a record outright). The row is renamed `..._is_disputed` and a second row covers the seed-filled half. Both fail with the change reverted (exit 0, not 1), shown by reverting `seating.rs` and re-applying it.

Tooling note: the worktree's `target/` held a `panic!`-mutated `mr` build left by an earlier review, and cargo kept reusing it after the sources were restored (old mtimes). `cargo clean -p mr-cli -p mr-codec` fixed it. Filed in `/scratch/code/papercuts.md`.

## Every Nit and its disposition

Rule: a change is earned only if the wrong outcome is worse than telling the user nothing. None was already fixed by an earlier batch (checked against the code at `6bb567d0`).

| Nit | Disposition | Reason |
|---|---|---|
| J1 N-1 spend line drops `--seat-check` | fix | spec L4988: a value "ties the seat on every run"; `spend_command` appends ` --seat-check SETID:@i=sc:…` for each plate-bound seat that had a value |
| J1 N-2 `--horizon` below the card's field | no change | explicit override the spec allows (L19067); the run prints the horizon and the epochs it scanned |
| J1 N-3 set id and digest swapped | fix | each refusal names the value as the other id and the flag that takes it |
| J1 N-4 two-round refusal (no-fingerprints card) | no change | both refusals true, each refuses, second run costs nothing; merging joins two spec §5c texts; spec-thread |
| J1 N-5 re-mint note omits letter confirmation | no change | note's inputs are spec §7 text; the refusal offers `--accept-typed-letter` with the same digest; spec-thread |
| J1 N-6 "see the map of policy keys" | fix | pointed at a map the verb does not print; now names `mr member --as policy`; jf4 row re-pinned |
| J2 N3 letterless seats one per run | no change | each refusal names a seat and remedy; collecting needs a new `Error::SeatNoLetter` shape and spec text |
| J4 N1 `mr:` vs `error:` for a repeated value | no change | every post-parse usage error prints `mr:`; same exit 2, same text |
| J4 N2 "or leave the value out" tail | no change | spec §7 pins it (r198 I-3, r199 I-1); spec-thread (already listed) |
| J5 N1 `--min-lead` beyond the scan | no change | spec L18036-18046 states the behaviour and text; spec-thread |
| J6 N1 "with its passphrase" for a passphrase-less parent | no change | spec §7 `verify` pass-line text; kit-note twin exists only for a parent with a passphrase; spec-thread |
| J6 N2 parentage refusal could name the passphrase-less child | no change | needs a second derivation and new secret handling; refusal already says to check seed C and its passphrase |
| J6 N3 other network's `--hot-key` path | no change | the refusal names the paths to give, which is the remedy |
| J7 N-1 `verify --passphrase` draws clap's hot-flag list | fix | the note that the card form takes no passphrase, and the route, follows clap's list; value never echoed |
| J7 N-2 mixed-case mk1 plate | fix | next step added, as for mr1 (spec L6050) |
| J7 N-3 `<j>`, `<fp>` in the bag sheet | no change | spec L5980, L16018-16019 pin the form; a form in backticks and quotes, not a command; spec-thread |
| J7 N-4 value naming no card, no set id shown | no change | the warning says the value checks nothing; the set id is on the run's header line |
| Carried (a) record of a seat's own key, foreign fingerprint | fix | `finish` calls `fingerprint_differs` for a record of a plate- or seed-filled seat's key; outcome per spec §4 is a refusal in `member`/`address` (task said warn; the keyed case there refuses) |
| Carried (b) single-candidate arm | row added, notes corrected | FOLLOWUPS and E57 "reachability unestablished" corrected; follow-up closed |
| Carried (c) manual "same `checks nothing` warning" | manual | names the two spec forms (`cb3d724c`) |
| Carried (d) placeholder beside other `--seeds` values | documentation | E57 Choice 2 notes it |
| Carried (e) importants-r1 N2-N5 | already folded | not redone |

5 Nits changed, 12 not (6 of those are spec-thread items listed in E57 "Nits"), plus the four carried items.

## Manual (toolkit `cb3d724c`)

Spend line keeps `--seat-check`; `--set-id`/`--digest` swapped-id text; `tr` map route; `verify` card form `--passphrase` note; record-with-foreign-fingerprint refusal (carried (a)); the two `checks nothing` forms (carried (c)).
