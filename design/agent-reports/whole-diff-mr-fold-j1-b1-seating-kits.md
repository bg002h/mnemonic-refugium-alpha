r1 b1-seating-kits: 0C/3I/5M/1N

# Whole-diff review, fold J1 build, slice b1-seating-kits (r1)

Scope: `git diff 29d99ab8..69082217` of mr-codec `kits.rs`, `seating.rs`,
`render.rs`, `seatcheck.rs`, and mr-cli `member.rs`, `seat.rs`,
`export.rs`. This is a read-only review on `build/fold-j1` at 69082217. The
probes ran in a `git archive` copy of 69082217 at
`/scratch/code/shibboleth/.b1-review` (4.1 GB with `target/`; a hook
blocked `rm -rf`, so remove it by hand). The probe file there is
`crates/mr-cli/tests/zz_probe.rs`, and `probe*.log` holds its output.
This is round r1, so no finding comes from a previous fold's fix commit.

## What I checked and found correct

- **STOP 6 Q1 (render/seating).** `into_card_seats` and
  `bip388_policy_shape` match the recommendation word for word, and the
  identity branch is unchanged. I measured this on addendum A (Dan's AT5
  line, run as printed). The heading is `policy (for registration on a
  signer holding one of seats @0, @3; your seed: @3)`. The notes read `seat
  @0: … seat check sc:ecc3-…-f8bc` and `seat @3: … sc:064d-…-e30a`, and they
  equal Dan's kit value for @0, Alice's A-kit value for @3, and `verify`'s
  seed and plate lines. The map line reads `policy key @1 = seat @3 (your
  seed)`. In `registration_note` and `NotRegistrable*`, the letters are
  now indexed by card seat.
- **No-key text.** `member --shape 1 --for-spend --as policy` on N with
  no key for @2 prints `seat @0: xpub text X` with no clause. This matches
  the ruling.
- **`seat_checks_used`.** With `unused` empty it is byte-identical to
  `seat_check_over`. On an addendum, i is the card seat and n is the number
  of used seats (spec §5d *Its seat checks*). `sc_tail`, `plate_lines` and
  `seat_check_of` filter the empty entries.
- **STOP 8 Q2.** The `seeded` line and the `card.unused` skip are exactly
  as ruled. The passphrase block is untouched.
- **STOP 9.** `record_verb` reaches all three callers: verify passes
  `Verify`, member passes its own verb (`Member` or `ForSpend`), and
  address passes `Address`.
- **X1.4.** `across`, AT10 and the second `owned` filter follow plan X1.4.
  `chain_seating_card` (common.rs) restricts the stubs to the linked group,
  as STOP 6 Q2 ruled.
- **`seatcheck::resolve(positional)`.** A value with no set id names card 0
  only, and NEEDS_ID is skipped.
- **Re-mint note of A, run literally.** I ran it with `--word1 @3=` and
  `@3=` A's plate, and again with `--seeds <G>`. Both give digest
  dfb52d99… = A.

## False-PASS hunt (mutations in the archive copy, fj1/member/kit filters)

| mutation | result |
|---|---|
| `seeded = holds_seed` | `fj1_kit_addendum_check_line_names_parent` FAILS |
| `card.unused` skip removed | the same row FAILS |
| `inputs.record_verb` not set (seat.rs) | the same row FAILS |
| member caller passes `Export` | the same row FAILS |
| address caller passes `Export` | the same row FAILS |
| policy seat checks kept shape-local (render.rs) | `fj1_guard::fj1_first_card_outputs_gain_only_j1_lines` FAILS (first card only) |
| addendum policy checks computed over all card seats, unused ignored (seating.rs:1384) | **374/374 PASS** (I-3) |

## Important

### I-1 [build] `member --for-spend` recipe commands drop `--card`: on an addendum both fail as printed

`crates/mr-cli/src/member.rs:579-588` (`RecipeCall.head`) and the `tail`
at :548-575.

The recipe's two commands, "save the JSON … `mr member …`" and "(4) sign
on the signers that registered … run `mr member …`", are built from
`a.card` alone. They never carry the run's `--card` values, and the tail
keeps only the positional card's `--seat-check` values.

**Measured.** Dan runs his kit's AT5 line on A exactly as printed (A
`--card N`, KIT_PLATES being A's three "if new to this set" plates). It
exits 0. I then ran both recipe commands with only GIVEN_SEED_1 filled in.
Both exit 1 with:

`mr: seat @1's plate carries no stub of this addendum's shapes: it was
minted for the parent card; give the parent card with `--card``

That is AT10, a J1 refusal. The same commands with `--card "<N's
strings>"` appended exit 0.

Every holder who runs AT5 on an addendum, then follows its recipe, meets
this. A printed command that fails is graded I.

**Fix.** In `head`, after `--for-spend…`, append ` --card "<the canonical
strings of that card, joined by spaces>"` for each `a.chain.card` value,
in the order given. That is spec §5d's one-quoted-value form. In `tail`,
push a `--seat-check` value for every card's values (`all_checks[c]`,
each with its own set id), not only `checks`. Add a row that runs both
recipe commands as printed from `fj1_add_at5_runs`.

### I-2 [build] `export` spend lines for an addendum bind parent plates and drop `--card`: they fail as printed

`crates/mr-cli/src/export.rs:2900-2935` (`spend_command`).

**Measured.** I ran:

`mr export A --card N --network testnet --seeds <B>,<G> --keys <N@1 plate> <N@2 plate> --height … --time …`

It exits 0. The "spend line of [card dfb52d99]" command is
`mr member <A> … --seeds "GIVEN_SEED_1,GIVEN_SEED_2" --keys "@1=<N's @1
plate>" …`. Filled as `SPEND_LINE_HOW` says, it exits 1 with the same AT10
refusal. With `--card "<N>"` appended it exits 0.

The heir's documented path fails. There is also a related risk, which I
did not measure because the fixture has no epoch axis. `export` now
evaluates every card with the set-wide e_hi
(`chain::set_evaluator(&all, ci, …)`). The printed `mr member <card>`
without the other cards runs with that card's own e_hi. On an epoch-axis
set, a member the export lists can therefore be one the spend line
refuses.

**Fix (needs a spec line: §5d *`export` on a chain* is silent, so the
implementer must not choose).** `spend_command` should append ` --card
"<strings>"` for every other card in card `ci`'s linked group
(`Chain::read_all(&all).groups()`), in run order. It should also keep
`--seat-check` values for those cards that the run was given. Add a row
that runs the A spend line as printed.

### I-3 [stop-6] The STOP 6 Q1 fix is unpinned on an addendum: a wrong seat check would pass every test

The rows for STOP 6 Q1 (`fj1_add_at5_runs`, `fj1_add_at5_passphrase_route`)
assert only the heading. The guard (STOP 10) pins only first cards.

**Mutation.** At `seating.rs:1384` I passed `seat_checks_in(&self.seats,
&self.set_id, &BTreeSet::new())`, which hashes A's unused @1 and @2 into
every wallet half. That is the "second wrong value" the STOP 6
recommendation names, and it would print to Dan a seat check that matches
no kit value. Result: 374/374 PASS. This is a test that cannot fail on the
Critical's own value.

**Fix.** In `fj1_add_at5_runs`, after the heading assertion, add two
lines (values measured at 69082217):

- `holds(&err(&o), &format!("seat @3: xpub text {}; seat check {}", xpub_of(&rec('G',3,0)), <A's alice kit value for @3>))`
- `holds(&err(&o), &format!("seat @0: xpub text …; seat check {}", dan[0] value))`

`fj1_add_at5_passphrase_route` and the `--seat-check` gate rows need the
same treatment.

## Case table (rules this slice implements)

| input | decided output | spec |
|---|---|---|
| policy, non-identity shape, every card seat keyed | card seat numbers, card seat checks | §3 *Shapes*; STOP 6 Q1 |
| same, a card seat unkeyed | `seat @c: xpub text X` (no clause); card-only note ends "by design" | STOP 6 Q1 ruling |
| addendum unused seat in `--seat-check` | warning `seat_check_unused_seat`, ignored before comparing | §5d L20475 |
| addendum unused seat filled, nothing confirms it | report line `unused_parent_seat`; not missing, untied or unconfirmed | §5d *need no key* |
| addendum, parent not given, plate matches no chain stub | AT10, before the stub check | §5d |
| later card, co-signer/open heir, kept seed, no seed plate on main list | NOFP note + check line; no device-record line for unused seats | STOP 8 Q2 |

Refusal order: in `Seater::new`, AT10 is checked before `check_stubs_on`,
so the stub-mismatch refusal never shows for a parent plate. That is
correct, because AT10 names the remedy.

## Create-input table (printed commands, run)

| printed command | ran as printed | result |
|---|---|---|
| AT5 (create stdout and co-signer kit copy) | yes | exit 0 |
| addendum check line, AT53 | via the rows (mutations above) | exit 0 |
| re-mint note of A (create flags) | yes, two forms | same digest |
| member recipe "save the JSON" / "(4)" on A | yes | **exit 1 (I-1)** |
| export spend line, card A | yes | **exit 1 (I-2)** |
| export spend lines, card N | yes | exit 0 |

## Minor

- **M1** [build] `member.rs:538-544`: on an addendum the `--for-spend`
  recipe's seat-check block prints `  seat @1: ` and `  seat @2: ` with
  nothing after them, because `seat_checks()` now gives "" for unused
  seats. Measured on A. Fix: filter out empty entries.
- **M2** [build] `member.rs:371-378`: the descriptor hand-out note reads
  `compare seat checks: @0 sc:…, @1 , @2 , @3 sc:…`. Measured with
  `--kits-updated`. Fix: filter out empty entries.
- **M3** [build] `kits.rs:1958-1968`: a carry-over successor that keeps the
  hot child puts `hot child 24/0 of seed B` on erin's and eve's MAIN ms1
  list, and `create` prints its mint lines. Spec §5d instead puts a kept
  hot child under "if this kit is new to this set: ms1 plates" and has
  `create` print no line for it. Measured: HN `--supersedes`,
  `--replace @1 --word1 @1=<D>`, HNE roles. The effect is extra secret
  copies, which is secret-handling class.
- **M4** [stop-6/stop-11] The ruling and manual T15 say the seat check is
  left out when "the run holds no key for some seat the policy uses". The
  code leaves it out when any card seat is unkeyed. Measured: N `--shape 1`,
  which uses @0 and @1, with keys for both but none for @2; no clause is
  printed. The code is right (a check covers every seat). T15's wording is
  wrong.
- **M5** [stop-6] No test reaches the no-key branches
  (`member.rs:418-438`, `p.seat_check.is_empty()`); `grep` finds no row.

## Nit

- **N1** [build] `seat.rs:513` `language_fold` reads
  `seating_card`, not `chain_seating_card`. The fingerprint of an
  addendum's unused parent seat therefore never reaches the 0x00
  language hint. Unmeasured.

## Outside the slice (ungraded, for the create slice)

- `create.rs:4921`: the creator's checklist command, `mr verify MR1_CARD
  … --keys "KEY_1" "KEY_2"` "given a key for every seat", fails on A with
  AT10 when N's @1 and @2 plates are given (measured, exit 1). It needs
  `--card CHAIN_CARD`, as the addendum check line has. Spec "kit texts are
  unchanged" forces this; a spec erratum is needed.
- `create --addendum-to` with unprefixed `--keys` refuses with
  "`--keys @0=KEY @1=KEY @2=KEY @3=KEY`". Following that refusal, it then
  refuses `@1` as unused (measured).

0 / 3 / 5 / 1
