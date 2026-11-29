# Build fold J slice J1: stop 6 (step X, six questions)

Written by the implementer at step 8 (GREEN X). Step V is closed (`f44e9405`,
`3931 tests run: 3884 passed, 47 failed, 34 skipped`, `step-ok`; the STOP 5
rulings are in `e600d819`). Step X code is written (X1 to X6) and committed as
`WIP GREEN X`; step X is not closed. Gate at the WIP head
(`target/gate/X.log`; build, clippy, rustdoc exit 0, fmt clean after
`cargo fmt`): `3931 tests run: 3906 passed, 25 failed, 34 skipped`.

```
rows homed at or before X that fail: ['fj1_add_at4_runs', 'fj1_add_at5_passphrase_route', 'fj1_add_at5_runs', 'fj1_add_kit_sheet_new_kit_part', 'fj1_kit_sheet_new_kit_keyed']
other failing tests: ['jf6_items::jf6_s50_1_export_two_cards_values_by_set_id', 'm11_verify::m11_verify_vec_swapped_map']
```

The other 18 failures are rows homed at K (8) and P (10). 37 of the 42 rows the plan's table homes at X pass
(the prose says 39; the WIP commit message's "34 of 39" is wrong). The 7
failures above fall under the six questions below; no code was changed to hide
any of them.

## Q1: member's policy heading prints the shape-local seat number (`fj1_add_at5_runs`, `fj1_add_at5_passphrase_route`)

Plan/TRACE lines: TRACE L6306 (`fj1_add_at5_runs`: "stdout's first line exactly
'policy (for registration on a signer holding one of seats @0, @3; your seed:
@3):'"), L6308 (`fj1_add_at5_passphrase_route`: "... one of seats @0, @3:").
Plan X6 says only "X1-X4 give them [member, address, export] the stub check
across a chain, AT10, the unused parent seats and the chain's `--seat-check`
values"; no text there maps seat numbers.

Measured: `member` on addendum A (shape 0 uses card seats [0, 3]) prints
`policy (for registration on a signer holding one of seats @0, @1; your seed:
@1):` (fj1_add.rs:913, :1072). `member.rs` `Form::Policy` prints `p.card` of
`Bip388Policy::seats()`, and `Seating::bip388_policy_shape` builds the policy
over the shape's own seat list, so `p.card` is the index in `shape_seats`
(local), not the card seat. Print sites that use it: the "seat @{}: xpub
text" note (`member.rs` ~415), "seat @{c}'s xpub text is the card's master
form", "policy key @{k} = seat @{c}" (`PolicyKey::Card(c)`), the heading's
`holders` and `yours`, and two `seeds.contains(..)` tests that compare the
local index with a card-seat set. `render.rs` `registration_note` also prints
`s.card`. Every row that passed so far uses an identity-mapped shape, so the
bug was never visible.

Probe (reverted): mapping `p.card` through `shape_seats` in the heading's
`holders` and `yours` only makes both rows pass (together with the helper fix
under "Applied without asking").

Options (no choice made):
1. `member.rs` maps through `shape_seats` at every print site and test listed
   above (printed text of the other three notes changes for non-identity
   shapes).
2. `member.rs` maps the heading (`holders`, `yours`) only; the three notes keep
   local numbers.
3. `Bip388Policy`/`PolicySeat.card` carries the card seat (an mr-codec change in
   `bip388_policy_shape`; also corrects `registration_note` and the
   `with_letters` indexing).
4. The two rows are changed to expect `@0, @1` (contradicts TRACE).

## Q2: X1.4's cross-card stub rule breaks `export` of unrelated cards (`jf6_items::jf6_s50_1_export_two_cards_values_by_set_id`, an existing test)

Plan lines: X1.4 (`carries(k)` "a plate carries when `stub.matched_by(stubs) ||
card.chain.other_stubs.iter().any(..)`"), X1 `SeatChain.other_stubs` ("The
stubs of every other card given to the run"), X6 ("`export` per card:
`chain_seating_card(&all, ci, network)`"), V1's `chain_seating_card` ("every
other card `c` given (in order, retired ones included)"). Spec §5d *The stub
check across a chain*: "In a chain run the stub check passes a plate when it
carries any stub of any shape of any card given".

Measured: the test gives `export A --card B ...` with two cards that are not
a chain (two first cards, same seeds, so plate 1 of A and plate 4 of B have
one key at one path) and all four plates. Before X, for card A, plate 4 (B's
stub) was a surplus plate (set aside, another plate at its path carries A's
stub). Now `other_stubs` holds B's stubs, plate 4 "carries", is not surplus,
and seating refuses: `mr: plate 1 and plate 4 carry the same key: the same key
is given twice; drop one` (exit 1, want 0; jf6_items.rs:1682). This is a
regression of an existing test the plan does not name (plan §6 item 4).
`verify`, `member` and `address` are unaffected: `chain_checks` refuses cards
that are not one chain.

Options (no choice made):
1. `chain_seating_card` fills `other_stubs` and `parent_missing` only from the
   cards in card `i`'s chain group (`Chain::groups()` of the cards given; for
   `verify`/`member`/`address` that is every card, since they refuse an unlinked
   card; for `export`, which reads with `read_all`, it excludes unrelated
   cards). The rows pass either way; the existing test keeps passing.
2. The existing test is changed (give it a pair that does not share a path).
3. Leave as is and `export` of unrelated cards sharing a seat path refuses.

## Q3: `m11_verify::m11_verify_vec_swapped_map` asserts `lacks(&o, "letter")` on a `verify --seeds` run

Plan lines: AT11 is printed by `verify` on every run with `--seeds` or
`--keys` (X5.3; spec §5d "AT11, every `verify` run"); P.6: "A golden test that
pins an inline literal (no snapshot file) is re-pinned by hand only by adding
the J1 line(s) the failure shows and nothing else"; plan §6 item 4.

Measured: the run now prints `seat @0 (letter B): sits in shape 0` (and @1, @2)
on stdout; the test fails at m11_verify.rs:366 `unexpected "letter"`. The
assertion is a negative one ("the letter check alone does not see it"), not a
pinned literal, so P.6's "add the J1 line" does not apply as written.

Options (no choice made):
1. The assertion checks the output with the AT11 lines
   (`): sits in shape`) removed, nothing else changed.
2. The assertion becomes `lacks(&o, "letter ")` style on the error text it
   means (a different needle).
3. The test is left failing and listed as owed.

## Q4: `fj1_kit_sheet_new_kit_keyed` asserts two things the real tools do not do

Plan lines: TRACE L6379 ("One-card guard, runnable today, on UK with C's words
alone: `mr verify <UK's strings> --network testnet --seeds \"<C words>\"`:
exit 0, stderr holds \"seat @0: confirmed by the Pubkeys TLV\""; and "`mk
encode --xpub <that xpub> ...`: exit 1, stderr begins \"error: xpub
origin-path mismatch: xpub depth 0\"").

Measured (the row's earlier legs, the AK sheet lines, pass):
(a) `verify` prints the per-seat report on stdout (`r.lines(
seating.confirmation_report())`, unchanged by J1; stderr holds the seed print
and the KEEP_APART note only); `holds(&err(&o), ...)` at fj1_kits.rs:~681
fails. With `all(&o)` in its place that line passes (probe, reverted).
(b) Then fj1_kits.rs:751 `assert_eq!(rc, 1)` fails with rc 2: `mk 0.13.0
encode` with a depth-0 xpub and a 3-step origin path exits 2 with
`error: xpub origin-path mismatch: xpub depth 0 / child 0 vs origin_path depth
3 / last Some(Hardened { index: 0 })` (run by hand). The stderr start matches
the TRACE text; the exit code does not.

Options (no choice made): (a) the stream is `all(&o)`/stdout, or `verify`
prints that report line to stderr (a change of `verify`'s output for every
run: no); (b) the row expects exit 2, or drops the exit assertion and keeps the
stderr prefix. TRACE's text for both would be corrected in the same PR.

## Q5: `fj1_add_kit_sheet_new_kit_part` asserts a plate TRACE does not claim

Plan lines: TRACE L6313 ends "(run what you print) seat @1's (@2's) command
with XPUB C1r0's (F2r0's) xpub, run under mk, prints N's 'kit mk1 plate for seat
@1' (@2) plate, byte for byte". It says nothing of seat @0.

Measured: the test has also `assert_eq!(p0, n.plate(0))` (fj1_add.rs:1459). Seat
@0's printed command carries `--policy-id-stub <N0> --policy-id-stub <N1>
--policy-id-stub <A0>` (the row's own `cmd0`), N's plate for seat @0 carries
N0 and N1 only, so the two cannot be equal. With that one line deleted
(probe, reverted) the row passes in full.

Options (no choice made): 1. delete the p0 assertion; 2. replace it by
`assert_ne!` or by a check that p0 verifies against N and A; 3. other.

## Q6: `fj1_add_at4_runs`, Eve's leg uses `hn.plate(1)`, which HN does not print

Plan lines: TRACE L6302 ("Eve's kit (`<X1 ms1>`, the @0, @1 and HN's @2
plates)").

Measured: after the AT4 fix under "Applied without asking" the row passes
through Alice's, Erin's and the HNE legs, and fails in Eve's leg
(fj1_add.rs:~679, `fj1_common/mod.rs:230`): `hn.plate(1)` looks for a stdout
line "kit mk1 plate for seat @1:", and HN prints none: its kit mk1 plates are
seats @0 and @2 (bob), seat @1's plate is an "extra mk1 plate for seat @1 (seed
D): store it ..." line that carries no `mk encode` command. With Eve's leg
removed (probe, reverted) the row passes in full (including the HNE legs).
HN1E's own "if new to this set" lines are not used by the leg.

Options (no choice made): 1. Eve's @1 plate is minted from HN's `mk encode`
lines (`kitrun::mk_encode_lines` prints a mint line for every seat; the row
would take it from there); 2. it is taken from HN1E's sheet; 3. the leg is
reduced to the plates HN prints.

## Applied without asking (step X so far)

- X1 to X6 as written, in `seating.rs`, `seatcheck.rs`, `seat.rs`,
  `verify.rs`, `member.rs`, `address.rs`, `export.rs` and
  `common.rs::chain_seating_card` (written at X as V1 allows).
- `SeatCheckArgs::for_chain(cards, leave_out, r)` takes `leave_out` (the plan
  shows `(cards, r)` and says `member --for-spend` passes `leave_out = true`);
  `resolve` stays as a wrapper over a private `resolve_as`.
- X4's per-card body is a pub `seat::other_cards_checks` (shared by `verify`,
  `member`, `address`); `verify.rs` has the private
  `other_card_seat_checks` the plan names, a thin wrapper.
- `no_seat_check_line`'s "undecided" list leaves out `unused` seats (an unused
  parent seat nothing fills is not undecided); `verify`'s no-keys arm warns
  `seat_check_unused_seat` for a `--seat-check` value naming an unused seat,
  as `apply_seat_checks` does (a value for it would otherwise refuse as
  "key half differs"). Both reuse X1 texts for the case X1 names.
- `seat::{off_path_bindings, check_bindings, filler_text}` find a key by
  `position` (X5.1's text).
- Existing-test signature adaptation: `jf7_r72.rs` passes `positional = false`
  to `resolve`.
- `fj1_common`: `Cmd::seeds(&[])` appends nothing (a bare `--seeds` is a clap
  usage error; `fj1_at11_unused_parent_seat_seed`'s "left out" leg needs it; the
  row passes); `mk_cmd_of` finds "`mk encode --xpub" (it picked the first
  backtick pair "`mk encode`" of the member refusal text).
- `create.rs`: a successor's AT4 now gets `hot_path` (the hot seat's path on
  the new card, via `show_path`) for a shape that uses the hot seat, which plan
  S-6 specifies ("`hot_path` = the hot seat's path on the new card when shape k
  uses it, filled") and step S passed as `None`; `fj1_add_at4_runs` needs it.
- P.6 re-pins: `cli_tests__m11_golden__verify_oh_seeds.snap` gains AT11 +2
  (INSTA_UPDATE=always; `repin-check: OK`);
  `fi4_shapes::fi_verify_one_shape_card_output_byte_unchanged` gains the two AT11
  lines by hand (logged in `target/gate/repins.txt`).

## Toolkit manual note (STOP 5 prefix)

The "card <n>: " prefix on a card-read refusal under `--card` is step 12's
manual work (`45-mr.md`, edits T1 to T8). Whether T1 to T8 name it is to be
checked at step 12; if not, it is listed in the final return.
