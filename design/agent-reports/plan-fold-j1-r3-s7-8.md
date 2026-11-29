r3-s7-8: 0C/1I/3M/3N

# J1 build plan review r3 (last round, hybrid), slice s7-8 (steps 7 V and 8 X, plan L5464-6787)

Reviewer: Opus, adversarial, independent. Read-only in `mr-plan-fold-j1` at `c261e5a5`.
Probe worktree `scratch-j1-r3-s7-8` off `53113fef`, since removed. The r2 fold hunks in this
slice are all in step 8:
- X1.2's `bare_unused` bullet (L6211-6239, r2 s7-8 I-1).
- X4's two-arm placement (L6357-6371, r2 s7-8 I-2).
- The row cell's no-keys leg (L6664).

Step 7 has no r2 hunk. S2 and S2b touch nothing in L5464-6787.

**Fold accounting.**
- I-1, M-1, N-1 and N-2 come from the r2 fold (`a3914662`, Opus high). M-2 and M-3 are
  author-level consequences of that same fold's new text.
- Nothing comes from `9a6b7ff3` or `8197f416`, and nothing new is [pre-r2].

## Important

### I-1 [r2-fold] The no-keys leg's `<u>` cannot exist: a fully keyed UK's kits print no `--seat-check` value, so the leg always stops

- **Where:** PLAN L6664, the `fj1_verify_seat_check_in_chain_run` cell: "<u> = the value of
  `kit_values(&uk.stdout, "carol")` that contains `:@1=` (stop and ask if there is none)".
- **Why there is none:**
  - TRACE L6289 builds UK as `m13b_upgrade_keyed_md1`'s fully keyed card, so every seat is
    keyed by its Pubkeys TLV.
  - Kit values are printed only for `KitCard::untied_possible` seats (`kits.rs:3250-3266`).
  - `create.rs:3258` and `:3331` set that list to `seating::untied_possible_seats(&d)`, which
    is the seats the Pubkeys TLV does not key (`seating.rs:807-816`). On UK that list is empty.
  - No J1 step changes this (`grep untied_possible` over the plan finds nothing).
- **Measured at `53113fef`** (a probe test in `m13b_upgrade_kits.rs`): `Up::new(MULTI)` with
  roles `alice=creator:A`, `bob=cosigner:B`, `carol=cosigner:C`:
  - unkeyed: 6 `` `--seat-check `` values in stdout;
  - `.fully_keyed()`: 0 values.
- **Failure:** at GREEN X, every build of this leg reaches "stop and ask". The r2 I-2 guarantee
  (a wrong value for a keyed `--card` card is refused, not passed over) ships unpinned, or
  Sonnet invents a source for the value.
- **Fix (replace the `<u>` clause of L6664):**

  > <u> = `<idUK>:@1=<c>`, where <idUK> is the text after "set id: " and <c> the text after
  > "seat @1 (keyed by the card): " in the stdout of `mr verify <UK's strings> --network
  > testnet` (a fully keyed card prints each seat's check there; its kits print no
  > `--seat-check` value, since no seat of UK is untied-possible)

- **Fix measured** on the one-card form at `53113fef` (the same `value_check` path X4 reaches
  through `apply_seat_checks`):
  - `mr verify <keyed card> --network testnet --seat-check <id>:@1=sc:8271-…-f717`: exit 0.
  - With the last character changed to `0`: exit 1, "mr: seat @1: this run's keys give
    sc:8271-…-f717, not `--seat-check` value 1: the key half matches, but …".

  The chain form adds only X4's call. Seating UK with no inputs fills all three seats with
  (a0), so `value_check` is not keyless and the comparison runs.
- **LAST-round routing:** this goes to the build as a stop-and-ask item, with the fix text above.

## Minor
- M-1 [r2-fold] L6239 cites "`fj1_add_hot_parent_seat_unused`'s `<X0 ms1>` leg without
  `--card`". The row (edit U1, L16288) has no such leg: its X0 leg gives `--card <HN>`, where
  @2 takes HN's fingerprint and the fps arm applies. No test fails, but Sonnet may add an
  unspecified leg. Fix: drop the clause.
- M-2 [r2-fold] X1.2 `bc` for a bare seat in `export` with two or more seeds of letter `l`.
  The reused `!fps` candidate arm puts candidates on every open seat of letter `l`
  (`seating.rs:3866-3868`), including fingerprinted used seats, which then never take their
  fingerprint seed (`open` is false). Conditions: (1) `export`, (2) a set with two seeds that
  share a letter, (3) the addendum read without a parent-side card. It is an undecided
  seating, not a wrong key. Fix: in that arm, keep `seats` to `j` with `self.bare_unused(j)`.
- M-3 [r2-fold] X4's no-keys sentence (L6366-6368) says a Pubkeys-keyed seat's value "is
  checked against that key". That holds only when card `c` is fully keyed. On a partly keyed
  `c`, `value_check` is keyless and the value gets `no_key_warning`. That is today's one-card
  behaviour, which the spec asks for, so only the prose is wrong. Fix: add "(on a card whose
  every seat is keyed; otherwise as `apply_seat_checks` warns)".

## Nit
- N-1 [r2-fold] L6233-6234: "the `finish` and `seat::unconfirmed_seed_seats` skips above".
  Both bullets are below (L6240, L6262).
- N-2 [r2-fold] L6363-6365: the no-keys arm's refusals are `verify.rs:871-879`, and `for k`
  is `:882` (not `:871-878` / `:879`). The content anchors are right.
- N-3 [r2-fold] L6664: "UK and AK built as `fj1_later_card_pubkeys` builds them" names no
  `fj1_common` helper, so the construction is copied, not shared. Either works.

## Mandatory checks

**1. Create-input table** (new or changed commands; r2's table, measured on a scratch build,
still covers the unchanged ones).

| Command | Flags vs CLI | Result |
|---|---|---|
| `mr verify AK --network testnet --card UK --seat-check <u>` (L6664) | positional `card` `num_args 1..`; `--card` is V8's `chain_card`, conflicting only with `--seat-lines` and `--hot-record`; `--seat-check` has no `requires` | ok; `<u>`'s source fails (I-1) |
| the same, `<u>` last char changed | as above | exit 1 measured (one-card form) |
| step 7/8 gate blocks (L6086, L6746) | home-table parse run: 194 rows, X 42, V 31; the four rows above resolve to X | ok |

**2. Case tables.**

*Bare unused seat (X1.2): an fps card, seat in `out.unused`, no `seat_fp`:*

| Seeds of letter `l` | Plan | Spec |
|---|---|---|
| 0 | unfilled; `unused_parent_seat` line | same |
| 1, any fp (B or B′) | fills unconfirmed; AT11 line; unrequired | same (TRACE L6249) |
| 2+, not `export` | `SharedLetterNoFingerprints` | "as (c) says" |
| 2+, `export` | candidates, spilling onto fingerprinted seats (M-2) | candidates at the seat |
| plate/record + seed | (a) compares via `plate_checked` → `would_fill` | TRACE's B0r0 legs hold |
| fingerprint borrowed (card given) | fps arm, confirmed | same |

*X4 in `verify` (both arms):*

| Arm | Card `c` | Outcome |
|---|---|---|
| keys | fully filled by the run | compared; wrong refuses before the unconfirmed check |
| keys | a seat unfilled | `no_key_warning` |
| no-keys | fully Pubkeys-keyed | compared (measured path) |
| no-keys | partly keyed / unkeyed | warnings (M-3's prose) |
| either | value at `c`'s unused seat | `seat_check_unused_seat` |

All cells are decided.

**3. Advice lens.** The r2 fold adds no advice text in this slice. `unused_parent_seat` and
`seat_check_unused_seat` are unchanged and name no command. X4's refusals are today's
`value_check` texts ("compare each seat's value with its holder's …"), unchanged.

**4. Run what you print.**
- Rows that run a printed command: r2's list, plus the no-keys leg, which as written cannot
  run (I-1). With the fix it runs, per the measured one-card form.
- `fj1_at11_unused_parent_seat_seed`'s AX-alone legs were traced through the folded
  `would_fill`/`bc`. B and B′ fill @0 unconfirmed, and AT11 plus `unused_parent_seat` print.
  The B0r0 legs compare through `plate_checked`.
- Text-only rows: unchanged since r2 (AT7, AT74 overlap, AT13, AT75,
  `fj1_current_later_card_line`, `unused_parent_seat`, `seat_check_unused_seat`).

**5.** Not this slice.

**6. External protocol facts.** No new fact in the fold. AT75's Core `importdescriptors`
`active` claim is unchanged (checked in r2).

## Out of slice
No Critical.

## Design concern (ungraded)
A bare unused seat takes, by letter, a seed whose fingerprint is another seat's (spec
"(c)"). With a shared-letter set, the holder of the used seat's seed silently "fills" the
unused one. This is harmless, since it reaches no address, but it reads oddly beside
`plate_checked`'s "a seed whose fingerprint is another seat's is that seat's".

0 / 1 / 3 / 3
