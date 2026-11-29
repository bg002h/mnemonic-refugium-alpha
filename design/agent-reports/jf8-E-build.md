# JF8 Part E build: spec PR 67 and PR 69

Implementer's report. Branch `jf8m` (worktree `mnemonic-refugium-jf8m`), base `960cec16` (the JF8 build with master and spec PRs 67 and 69 merged). Owner ruling for this build: Importants and numbered Build impact items only; no Minors or Nits built. Not pushed.

## Commits

Refugium (`jf8m`):

| sha | what |
|---|---|
| `9f2fe9d2` | RED: `jf8_e_pr67.rs` (17 rows), `jf8_e_pr69.rs` (24 rows, with the md route tooling), and the re-pins the Build impacts name |
| `50d8f5a9` | GREEN: the code, the collateral re-pins and 2 more rows (gate output in the message) |
| `0617a906` | test tooling: the md route rows take `MR_REQUIRE_SHELLS` and run each shell without rc files |
| `8d9fc7ab` | records: the rule 4 lines `mr-spec-pr67-build-items`, `mr-spec-pr69-build-items` (`owed-to-build`), the PR 69 check's M-1 to M-3 and N-1 to N-3 deferred, one sibling filed |
| `3add819e` | docs: TRACE "JF8 Part E", errata E58 "Part E: spec PR 67 build" and "Part E: spec PR 69 build" |
| `c5cbda80` | records: every rule 4 line closed with GREEN `50d8f5a9`; `mr-jf8-cd-spec-items` and `mr-jf8-build-spec-items` resolved |
| this report's commit | the report |

Toolkit (`claude/project-thread-o0042a`, worktree `tk-worktrees/jf7i`): `b850c76d`, the `45-mr.md` lockstep (base `bb685fba`).

## Counts

- Final gate (`mr-gate`, at `c5cbda80`): fmt 0, nextest 0 (3414 run, 3414 passed, 31 skipped), doctest 0, clippy 0, rustdoc 0, vendor 0.
- Full no-tools run (`MR_TEST_MD_BIN=/nonexistent/md MR_TEST_MK_BIN=/nonexistent/mk cargo nextest run --locked --workspace`): 3414 run, 3414 passed, 31 skipped.
- Core rows (`scripts/regtest-spend/run.sh`, bitcoind 31.1): 31 run, 31 passed (at GREEN and again at `c5cbda80`).
- `python3 scripts/trace-quote-check.py`: 3353 rows with a Quote column, 2738 quote spec text, 615 cite none; 188 pieces allowlisted, 0 new, 0 stale, 0 unparsed. The allowlist is unchanged.
- TRACE: 43 new rows (all CLI, P 43), 2 renamed, none removed. JF8 218 to 261, Total 2,690 to 2,733 (P 1,086 to 1,129), re-summed by script (every row's columns sum to its Rows, the columns to the Total). 270 `jf8_` test fns, each a TRACE row. The Part E rows run by exact name (`-E 'test(/(^|::)(…)$/)'`, the 43 new and the 2 renamed): 45 run, 45 passed.
- Vectors: `mr vectors --out DIR` then `diff -r` against `crates/mr-codec/tests/vectors`: 438 files, no difference; nothing re-pinned.
- Snapshots: no insta snapshot moved (no `.snap.new`, every snapshot row passes).
- Toolkit `make lint` (MR_BIN refugium `c5cbda80`, md 0.20.3, ms 0.20.1, mk 0.13.0): exit 0, OK.

## RED evidence

RED `9f2fe9d2`, full run: 3412 run, 54 failed.

- New rows: 41 at RED. 33 failed, each on its own assertion: the new texts absent (the scan prefix, the smaller unit, the plate-or-record KEY, the `00000000` forms, the pointer's flags, the hot seat's plate, the consent texts, the own-seat line, the parentage warning), the mixed md1 issued (and with it no route to run), `STUB` printed. 8 passed as guards of carve-outs and remedies already true: `jf8_e_pr67_4_the_rerun_followed_hands_out`, `jf8_e_pr67_10_full_and_tlv_free_md1_issued`, `jf8_e_pr67_10_nofp_keyed_seat_consent_is_taken`, `jf8_e_pr69_1_nofp_card_keeps_word1_in_the_remedy`, `jf8_e_pr69_1_zero_seat_given_seed_remedy_mints`, `jf8_e_pr69_4_keyed_seat_without_a_fingerprint_or_zero_is_checked_by_xpub`, `jf8_e_pr69_4_keyed_zero_seat_takes_the_cosigners_real_plate_and_keeps_zero`, `jf8_e_pr69_6_right_passphrase_parent_passes_with_add_this_line`.
- Re-pinned rows named by the Build impacts: 21 failed at RED on the old texts (`jf2_53_*`, `m13b_upgrade_flag_keys`, `jf6_r6_11_ended_*`, `jf6_s50_13a_*`, `jf7_r7_21_*`, `jf8_badv_m2_*`, `jf8_badv_m3_*`, seven `jf8_pr64_9_*`, seven `jf8_pr63_*`).
- Before the RED commit, `jf8_e_pr67_4_plain_member_*` and `…_address_*` failed on mainnet's tip check, not their own reason; `--accept-tip` was added, and they then failed on the rerun count (2 for 1).
- Added at GREEN: `jf8_e_pr69_2_passphrase_step_names_the_zero_record_and_followed_passes` and `jf8_e_pr67_10_zero_seat_checked_by_its_seed_remint_note_names_the_consent`. Both were run against the RED source in a scratch worktree (`git worktree` at `9f2fe9d2` with its own `CARGO_TARGET_DIR`, both removed afterwards) and failed for their own reasons: no "; for seat @1 the record is" clause, and no re-mint consent.
- RED rows corrected at GREEN, in the test's expectation and not in the rule:
  - two rows compared the printed `--key` xpub with the seed-derived serialisation; the md1 carries no parent fingerprint, so they now compare against it serialised as `upgrade` prints it;
  - the mainnet mixed fixture needs `--accept-tip`;
  - `…_a_changed_md_command_…` had listed a single-quoted TEMPLATE and a TEMPLATE without origins as refusals. md-cli runs both and gives another md1, so the row now asserts "another md1 or none";
  - one `follow_verify` placeholder guard flagged a filled-in record;
  - `jf8_pr63_9a_member_refusal_drops_its_tail` pinned a text end that the remedy follows.

## Items

### Spec PR 67 (as PR 69 amends it)

| Item | Status | Where |
|---|---|---|
| (1) | none, as built: confirmed | `platelead.rs` `text::check`, `seating.rs` `CHECK`/`check_tail`; its rows pass |
| (2) | none, as built: confirmed | `platelead.rs` lead texts, `seating.rs` `map_refusal`/`word1_refusal`; its rows pass |
| (3) | none, as built: confirmed | `hotrun.rs` `beside_words` |
| (4) | built `50d8f5a9` | `seat.rs` `run`: the tail is dropped for every verb that prints the rerun line. On a successful seating, `warnings`, `earlier_notes`, `candidate_notes` and `set_aside` are stripped too, since `member --for-spend`'s refusal reads them. Rows `jf8_e_pr67_4_*`; `jf8_pr63_9a_member_refusal_drops_its_tail` (renamed) |
| (5) | none, as built: confirmed | `bag_step`'s `--privacy-preserving` gloss "XPUB and PATH" |
| (6) | none, as built: confirmed | `within_scan_refusal`'s spelling |
| (7) | none, as built: confirmed | `history.rs` `hot_on_note` |
| (8) | built `50d8f5a9` | `remint_upgrade_keys` loses `unfingered`; `remint_note`'s list and `KitCard::md1_no_fingerprint` go; `jf8_badv_m3_*` re-pinned |
| (9) | none, as built: confirmed | `bag_step`'s `upgrade` clause |
| (10) | built `50d8f5a9` | `upgrade.rs` `admit`: `Error::Md1FingerprintsMixed` (in `m9_guard` `every_error`, two seats). Kept changes: `seating.rs` `create_letters` (the `00000000` seat rule and the consent texts), `kits.rs` own-seat check line. Rows `jf8_e_pr67_10_*`; re-pins in `jf8_pr63`, `jf8_b_advice` |
| (11) | built `50d8f5a9` | `handout.rs` `deadline_current_line` |
| (12) | built `50d8f5a9` | `current.rs` `within_scan_refusal`; `jf8_pr63_6_hours_under_the_default_read_in_hours` (renamed) |
| (13) | built `50d8f5a9` | `uprun.rs` `seat_keys` "has no key" |
| (14) | built `50d8f5a9` | `KitCard::stub` (set by `create.rs`), `bag_step` |
| (15) | built `50d8f5a9` | `bag_step(card, creator, heir)`: the FP clause per creator seat, and "; or" |
| (16) | none, as built: confirmed | `describe.rs` `member_lines`, `handout.rs` `migrating_lines` |

### Spec PR 69

| Item | Status | Where |
|---|---|---|
| (1) | built `50d8f5a9` | `LetterTypedUnconfirmed`/`LettersTypedUnconfirmed` `word1` field |
| (2) | built `50d8f5a9` | `seating.rs` `zero_record_keys`, `kits.rs` `unverified_keys` (now returns the clause string), `declares_zero_unkeyed`, `closing_zero_seats`, `zero_seats_of`; `guard.rs` `Unengraved::zero_seats`, `zero_seat_line`, `PassphraseSeed::zero_seats` |
| (3) | built `50d8f5a9` | `uprun.rs` "has no key" `00000000` form; `plates.rs` `check_satisfies_in(…, zero_remedy)` with the `BindingNotSatisfying` `tail`, `upgrade` only; `create.rs` warning skipped at an md1-declared `00000000` seat |
| (4) | built `50d8f5a9` | `uprun.rs` `seat_keys`: the keyed-seat fingerprint check, `upgrade::md_route` with every FP_i filled in, and the copied-wrong branch |
| (5) | built `50d8f5a9` | `upgrade::md_route` in the mixed refusal: the declared FPs filled in and `FP_i` for the rest; no `--key` for an unkeyed seat (check M-2) |
| (6) | built `50d8f5a9` | `parentage.rs` warning for a parent given with a passphrase; `create.rs` + `sibling::is_hot_parent_lead`: the kit note's line left out |
| (7) | none, as built: confirmed | `guard.rs` `placeholder_text`; §6 line always prints THEIR_KIT_SEAT_CHECKS |
| (8) | none, as built: confirmed | `kits.rs` `unverified_keys` (same behaviour through the new signature); `jf8_c_r1_*` pass |
| (9) | none, as built: confirmed | `seating.rs` "; or leave the value out: this verb runs without it" |
| (10) | none, as built: confirmed | `seat.rs` `untied_refusal` |
| (11) | none, as built: confirmed | `verify.rs`: `seat::run` before `check_against` |
| (12) | none, as built: confirmed | `history.rs` `confirm` |
| (13) | none, as built: confirmed | `kits.rs` "heirs …'s kits hold", `member.rs` "give those seats' mk1 plates to get one" |
| (14) | none, as built: confirmed | `jf8_pr64.rs` bob2 row |
| (15) | none, as built: confirmed | `sibling.rs` `hot_parent_lead` text unchanged |
| (16) | built `50d8f5a9` | `error.rs` `hot_parent_check` |
| (17) | built `50d8f5a9` | `error.rs` the hot seat's plate |
| (18) | none | the rulings |

The brief scoped PR 69 to items (1) to (14). Items (16) and (17) are numbered Build impact items with build changes, and `mr-jf8-cd-spec-items` (which the brief says to close) lists them, so they were built too. Each has its own row.

## Printed commands run, and their outcomes

- **The mixed-md1 route**, as printed, with TEMPLATE filled in from `md inspect` (in-process, and by md-cli where present, the two compared) and double-quoted. Run under md-cli 0.20.3 through sh, bash (`--norc --noprofile`), zsh (`-f`) and fish (`--no-config`), and in-process always.
  - Testnet and mainnet, every-fingerprint form (FP_0 from seat @0's record): the md1 is FULL's byte for byte, the wallet's keys and paths are unchanged, and `mr upgrade` issues it, exit 0.
  - Testnet and mainnet, the none form (every `--fingerprint` left out): the wallet is unchanged, and `mr upgrade` with both records issues it.
  - Keyless mixed md1: no `--key` is printed. Both forms run, and `upgrade` issues their md1s.
  - Changed lines: an unknown flag or the other network is refused in-process and by md-cli. A single-quoted TEMPLATE, or one without the origins, gives another md1, which md-cli also produces.
- **The keyed-seat refusal's route (DEAD)**, run the same way: FULL's md1, issued with the same binding. Its copied-wrong branch, followed with the record as exported: issued.
- **`upgrade` "has no key"**: the signer's record and the mk1 plate, given as the text names them, each issue. The `00000000` form's record, followed: issued, with no `00000000` warning. The binding refusal's remedy at a `00000000` seat, followed: issued.
- **The typed-letter remedy at a `00000000` seat**: `--accept-typed-letter @1` mints; seat @1's seed mints; `--word1 @1` lifts nothing. On a `--no-fingerprints` card, `--word1` mints.
- **The `00000000` check lines**:
  - bob's "seat map unverified" line, followed with his seed, his kit's plate of seat @0, his kit's values and his signer's xpub in `"[00000000/270028'/1'/1']XPUB"`: `verify: passed`;
  - on Z1, where bob's kit gives no values: passed; the device record with its real fingerprint is refused;
  - on the 2-of-3, bob follows the shared §6 line and carol her own line's record: each exit 0;
  - the passphrase step's record, followed: passed.
- **The re-mint consent at a `00000000` seat** a seed checked: the run without the seed, with the consent, gives the same digest. Without the consent, it is refused.
- **The `--no-fingerprints` own-seat check line**, followed with seed, kit plates and kit values: `verify: passed`.
- **The bag step's route**, `mk encode` run as printed (mk-cli 0.13.0 through `sh -c` and in-process, compared):
  - with FP 00000000 at an md1-declared `00000000` seat, the plate passes `mr verify`; with the record's real fingerprint it is refused;
  - with each seat's own FP on a two-seed creator, both plates pass.
  - The `upgrade` clause's filled-in commands, run on four fixtures (fp, no-fp, fps added, declared zero): `mr verify` passes each.
- **The scan refusal's \<N\>**, given back: `--min-lead 25d` answers. The hours form, given back: it answers. `address` and `member` given back, through the printed `mr current` line, hand out.
- **The rerun line**, followed (`--network testnet`): `member --for-spend` hands out.
- **The parentage warning**, followed (the right passphrase on the typo card): refused, "hot child 24/0 of seed A does not match this card and its record".
- **The parentage pointer**, followed (the closing checklist's line, with every flag it prints, on an honest record card): `verify: passed for hot child 24/0's parentage`.
- **The hot seat's form**, followed (bob's kit plate of seat @0 with his values): `member --for-spend` hands out.

## Sibling sweep

Each changed text or check was grepped across every verb.

- **Rerun tail (4).**
  - Changed: `seat.rs` refusal and success paths (all four verbs).
  - Ruled out: `export.rs` (already drops the tail on stderr and keeps it on stdout, as built).
- **Mixed md1 (10).**
  - Changed: `admit`.
  - Ruled out: `--witness-md1`, `--sibling`/`--bundle-card` md1s and `verify --against`. Each reads the md1 for keys only (as the PR 67 check's sibling notes found).
- **Typed-letter rule at a `00000000` seat (10 kept, PR 69 (1)).**
  - Changed: `create_letters`, the plural refusal, the re-mint note's consents (found by this sweep, now built).
  - Ruled out: `hotrecord.rs:423` "(`--seat-map` or `--word1`)", which names how to check a letter, not a remedy that loops.
- **The record form (2).**
  - Changed: the seat-map line, `kits.rs` `unverified_keys`, §6's own line, the passphrase step.
  - Ruled out:
    - the move's step (2) (`order_of_move`): ST-C9, deferred in `mr-jf8-cd-deferred-minors`, which names the `00000000` record form as owed with it;
    - the sealed or executor heir's seat-key lines: no card;
    - `verify`'s "which only a plate carrying 00000000 satisfies; give the seat's mk1 plate minted from its key record" (`plates.rs`) and "matches no seed: give the seat's mk1 plate … which carries 00000000": true remedies, and the spec is unchanged there.
- **The binding remedy (3).**
  - Changed: `check_satisfies_in` in `upgrade`; `create`'s `00000000` warning.
  - Ruled out:
    - `check_bindings` in `member`, `address`, `verify` and `export`: the spec scopes the remedy to `upgrade`, and in `member`/`address` a record supplies no key;
    - `create`'s "has no key": `create` takes the fingerprint from the record.
- **Keyed-seat check (4).**
  - Changed: `uprun.rs`.
  - Ruled out: `create` (keys no seat); the read verbs (§4 *Foreign plates* is already the seating's).
- **Parentage (6).**
  - Changed: `parentage.rs`; the `create` kit note.
  - Ruled out: `export`'s parent warning, deferred as `mr-jf8-d-r3-nits` N-1 in `mr-jf8-cd-deferred-minors`.
- **(16)**: `hot_parent_check` is one function. Every caller (`SeedNotHotParent`, the hot parent way) is changed with it.
- **(17)**: one site; the `seating.rs` doc comment is updated.
- **(11)**: `address` and `member` share `deadline_current_line`. Changed.
- **(12)**: `current`, `address` and `member` share `within_scan_refusal`. Changed.
- **(13)**: ruled out for `create` (already its text).
- **(14)**: `STUB` appeared only in `bag_step`. Changed.
- **(15)**: `bag_step` only.
- **(8)**: no other reader of the clause.
- **The own-seat check line (10 kept).**
  - Changed: `kits.rs`.
  - Ruled out: §6's shared line (already switched by values); the passphrase step's `"THEIR_DEVICE_RECORD"` (the spec's text).
  - Found and filed: the note beside it, "your own seat is confirmed only by your device record", overstates at a kit that gives values. Filed as `mr-jf8-e-own-seat-note-only-record` (a build text the spec does not quote; spec first).
- **Consent texts**: `seating.rs` only.

## Not done

- No Minors or Nits were built (owner ruling). Filed as open deferred entries: the PR 69 check's M-1 to M-3 and N-1 to N-3 (`mr-pr69-prescription-*`). For M-1 and M-2, those entries record what the build did and what the spec text still says. Also open: `mr-jf8-e-own-seat-note-only-record`.
- `mr-jf8-cd-deferred-minors` and `mr-r262-deferred-minors` are left open and unbuilt.
- Some FOLLOWUPS entries say they close with this build. They are left unchanged for the records owner:
  - `mr-jf8-b-spec-pr63-thread-items`;
  - `mr-jf8-b-advice-thread-items`;
  - `mr-jf8-c-spec-pr64-thread-items`;
  - the Part D spec-thread items;
  - `mr-pr67-prescription-m1`, whose route is now printed.
- No whole-diff review of Part E was run; the brief did not ask for one.
- dash is not installed on this host. The md route ran under sh (bash), bash, zsh and fish.
- The hot seat's bag-step FP is checked by text. Its route is not run through mk, since it needs the hot child's record at the hot path.
- Nothing was pushed.
