# JF8 Part A build report: R8-1 and R8-11

Implementer report, journeys round 8 Part A (errata E58 "Part A: R8-1",
"Part A: R8-11"; TRACE "JF8 Part A"; FOLLOWUPS `mr-journeys-rerun-fixlist-r8`).

## Shas

Refugium, worktree `mnemonic-refugium-jf7i`, branch `jf8` (local, not pushed):

| sha | what |
|---|---|
| `3d30e1e3` | base: fast-forwarded from `0a15ce37` to the controller's J2-r8 fixtures |
| `e2ba061a` | RED: 8 rows |
| `df1ded6d` | GREEN: code, 4 more rows, 4 re-pins |
| `399f105c` | docs: errata E58, TRACE, FOLLOWUPS |
| this report's commit | the report |

Toolkit, worktree `tk-worktrees/jf7i`, branch `claude/project-thread-o0042a`
(local, not pushed): `cf6284af`, the manual `45-mr.md`. `make lint` with
`MR_BIN` = this branch's `mr` exits 0.

## Gate and Core (final, on `399f105c`)

- `mr-gate`: exit 0. fmt, doctest, clippy, rustdoc and vendor all exit 0.
  nextest: **3162 run, 3162 passed, 0 failed, 31 skipped**.
- Core rows (`scripts/regtest-spend/run.sh …bitcoind-31.1/bin`): exit 0,
  **31 run, 31 passed**.
- The JF8 Part A TRACE rows by exact name
  (`-E 'test(/(^|::)ROW$/)'`, all 12 OR-ed): **12 run, 12 passed**. TRACE
  lists 12.
- `mr vectors --out DIR` then `diff -r` against
  `crates/mr-codec/tests/vectors`: no difference.

## RED evidence per row

RED `e2ba061a` (`cargo nextest -E 'test(/jf8_/)'`): 8 rows failed, each at
its own assertion.

| row | RED reason |
|---|---|
| `jf8_r8_1_holder_plates_lead_offers_the_remint_first` | R7-18's lead "these keys are mk1 plates, which `mr` mints at their stored seats' paths: bind each by …" |
| `jf8_r8_1_seed_named_holder_plate_is_told_to_remint_not_rebind` | same lead; no holder named |
| `jf8_r8_1_rebind_into_another_seed_named_holders_seat_is_refused_naming_both` | same lead; no refusal |
| `jf8_r8_1_seat_map_seats_seed_named_kit_plates_by_their_letter` | same lead |
| `jf8_r8_1_seat_map_seats_a_holder_plate_where_bound` | same lead |
| `jf8_r8_11_time_card_with_a_row_outliving_slot_0_mints` | exit 1, "member (7, 0) is invalid" |
| `jf8_r8_11_height_card_open_is_decided_past_slot_0` | "open: not decided (member (7613, 0) …)" |
| `jf8_r8_11_address_past_slot_0_hands_out_and_slot_0_stays_invalid` | `address` refused, "member (7613, 0) is invalid" |

Written at GREEN:

- `jf8_r8_11_reference_paths_continue_slot_0_past_its_last_epoch`
  (library): RED by compile, since `reference_paths` did not exist.
- `jf8_r8_1_rebind_run_with_seat_map_is_refused_naming_both_letters`: a pin
  of the existing letter check. It passes at RED by design.
- `jf8_r8_11_open_handout_past_slot_0_is_refused_as_open` and
  `jf8_r8_11_consented_own_wallet_handout_past_slot_0_prints_its_early_paths`:
  added because the first rows did not kill two per-site mutants. Each fails
  with its site reverted (see below).

**Per-site mutants** (R8-11; each site's `reference_paths(e)` reverted to
`member_paths(e, 0)` in a copy under `target/mut/`, own `CARGO_TARGET_DIR`;
`target/mut/summary.txt`, `summary2.txt`):

| site | rows failing with it reverted |
|---|---|
| `guard.rs` `reorder_at` | 3 jf8 rows (time card, height card, address), `pe_sweep_…` |
| `guard.rs` `lockup_window` | `pe_sweep_…` (its lock-up row) |
| `guard.rs` `open_test` | 3 jf8 rows, `gs_open_somewhere_memo_same_answers`, both `pe_` rows |
| `guard.rs` `early_lines` | `jf8_r8_11_consented_own_wallet_handout_…` |
| `handout.rs` `locked_here` | `jf8_r8_11_open_handout_past_slot_0_is_refused_as_open` |
| `guard.rs` `far_delays` | **none: unreachable past E_0** (below) |

The R8-1 rows were RED against the old text. The real case was also
confirmed with J2's `repro8.sh N1`, run from a scratch copy with MR and MK
repointed; the edit to `repro8.sh` is not committed. Before the fix it
printed R7-18's lead and the rebind minted with exit 0. After it, the
refusal names each holder and tells each to re-mint. Each kit rebind is
refused by name ("not `@4=`: that would seat heidi (letter A) at typed @4,
the seat bound to the plate of victor (letter J)"). `repro8.sh N2` now
mints with `--check-all-epochs` and hands out at epoch 7613, slot 1.

## Design decisions

### R8-1: seed-identified seating

- **Deferral.** `seat_keys` ran before the seeds were read. For the
  all-plates typed-path case it now returns a `PlateLead`, and `create`
  says the refusal right after `seedrun::read`. The only check between is
  the `--compromised`/`--hot-on` id check. A seed parse error now comes
  before this refusal; a plate refusal no longer comes before a seed or
  passphrase prompt.
- **Texts in one place.** `crates/mr-cli/src/create/platelead.rs`, module
  `text`.
- **No seed derives a plate.** The qualified lead, from the spec draft: the
  re-mint first; "if they are the kit plates `mr` printed … bind each by
  the typed number its line names"; "a rebind moves each plate's holder
  into the branch of the seat it is bound to". Each line ends "re-mint it
  at W; if it is `mr`'s kit plate, bind it `@j′=`". The kit clause appears
  only where the path's seat is off its path too, as for records. One plate
  reads in the singular.
- **A given seed derives the plate.** It names the holder by the roles
  listing its letter, and seats them:
  - with `--seat-map`, at the map's seat for that letter. Here: re-mint.
    The path's seat: bind `@j′=` (the kit case, now correct). Elsewhere:
    bind `@k=` at that seat's path.
  - without a seat map, where bound: "which seats heidi at typed @3 as
    bound: re-mint it at W", with no rebind ((a)). If the kit rebind would
    seat the holder where another seed-named holder's plate is bound, it
    is refused naming both ((b)).
- **Limit of (a) without a seat map.** This is an E58 spec-thread item. A
  seed proves whose key a plate is, not whose seat. With seeds given and no
  seat map, `mr`'s kit plates bound by their stored number would be told to
  re-mint where bound, which is the swap for the kit case. The line names
  the holder and their seat, so the creator can see it.
- **The rebind run itself.** Every key is on its path, so nothing in the run
  tells a swap from a right card. With `--seat-map` and the seeds, the
  existing letter check refuses it (pinned by a row). Without a seat map it
  mints: J2's N1 second run still exits 0. Options for the spec thread:
  require `--seat-map` when plates are seated by seed alone, or print the
  seating as a confirmation step.

### R8-11: the ruling as built

- **The draft's option (c).** `Evaluator::reference_paths(e)` in `paths.rs`
  gives slot 0's paths at e from the same skeleton cache, every lock at its
  §5 value. It skips only the `InvalidMember` range check; the slot, axis
  and epoch refusals stand.
- **Where it is used.** At the five sites (`reorder_at`, `lockup_window`,
  `far_delays`, `open_test`, `early_lines`) and at `handout::locked_here`,
  which is `address`'s migration comparison, the same slot-0 comparison at
  hand-out, and not in the draft's list.
- **Unchanged.** Member (e, 0) stays invalid and is never handed out.
  Neither "skip" nor "compare at E_0" is built.
- **Not changed, and why.**
  - `describe.rs`: its "(lowered: … at slot 0)" note would print an
    out-of-range slot-0 lock. It stays silent past E_0 (spec-thread item).
  - `kits.rs`: it works at the first receivable epoch, which is ≤ E_0.
  - `upgrade.rs`: epoch 0.
- **`far_delays` is unreachable past E_0.** Its only caller,
  `far_lock_verdict`, tests epoch 0 and the first receivable epoch. `create`
  refuses a card whose slot 0 ends before that epoch, checked by a probe:
  "slot 0: its last valid epoch 6 is below the first receivable epoch 7, so
  nothing could be handed out from it". The swap there is kept so all six
  sites follow the one ruling.
- **Re-pins.** Three codec rows used the outlives-slot-0 fixture as their
  error source. `pe_sweep_returns_the_first_error_in_epoch_order` now
  asserts `Ok` at every thread count, and slot 0's member still errs at
  those epochs. `pe_open_somewhere_…` (c) asserts `Ok(Some(false))`.
  `gs_open_somewhere_memo_…` asserts `Ok(Some(false))`, memoised, with
  "open: no". The guard-level first-error-order fixture is lost; the `par`
  row `pe_error_before_later_open_wins` keeps the property (FOLLOWUPS
  residue). The row name `pe_sweep_returns_the_first_error_in_epoch_order`
  is kept as a TRACE name and now overstates what the row asserts.
- **`jf7_r7_18_…` re-pinned** to the qualified lead (plate 5 for typed @4);
  its rebind still mints the same card.

## GS lines moved

None. The CLI GS goldens passed unchanged at every gate run, so no snapshot
was regenerated and no baseline binary at `85dcdf8b` was built.

## Spec-thread items (in E58)

1. **R8-1, no seat map.** A seed seats a plate where it is bound, which
   fits holder-minted plates but swaps `mr`'s kit plates bound by their
   stored number, and the swapped rebind run mints. Either require
   `--seat-map` with seed-seated plates, or make the seating a confirmation.
2. **R8-11.** The draft's §6/§5 text matches the build. Its test list should
   add `address`'s migration lines (`locked_here`).
3. **R8-11.** Should `describe`'s "(lowered: … at slot 0)" note continue
   past E_0 with slot 0's reference lock?

## Not done

- `far_delays`'s swap has no row, since it is unreachable past E_0 (above).
- The guard-level first-error-order fixture is not replaced; that needs
  another error source past E_0.
- `--word1` is not used as a seat source for seed-seated plates; only
  `--seat-map` is.
- No independent review of this build was run.
