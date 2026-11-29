r1-s7-8: 0C/7I/10M/5N

# J1 build plan review r1, slice s7-8 (Steps 7 V and 8 X)

Reviewer: Opus, adversarial, independent. Worktree `/scratch/code/shibboleth/mr-plan-fold-j1`
at `9b9763c3`, read-only. Slice: `design/PLAN_build_fold-j1.md` L4936-6169 plus the
§8 blocks those steps apply (R31-R36, R39, R40, R43) and the step C/A code they call
(`chain.rs` C4/C5, D102, D116, A18). No scratch worktree was made and no edits were
applied: V/X bodies are prose that depends on steps W/C/A, so the checks below are
traces against the code at `53113fef` (crates are unchanged at the head) and the
built base binary (`target/debug/mr`, `mr 0.1.0-dev (eb0092dc)`).

Origin of every finding: [author] (`e35a06a9`, Opus high), except where marked.
No finding comes from a previous round's fix commit (this is r1).

## Important

### I-1 [author] X1.2's per-seat-report rule prints "confirmed by plate k" for an unused parent seat that a plate alone fills

- **Where:** PLAN L5686-5689 (X1.2, `confirmation_report` bullet).
- **Rule as written:** for `i` in `unused`, today's "seat @{i}: confirmed by …" when
  `Some(f)` with `!f.confirmations.is_empty()` and `i` in neither `untied` nor `tied`.
- **Failure:** every plate or record fill carries its own `Confirmation::Plate(pos)` /
  `Record(pos)` (`seating.rs:3360-3368`, `:968-975`). Today such a seat never reaches
  the last arm, because `retie` marks it untied first. X1.2 makes `retie` skip unused
  seats, so a plate alone at an unused parent seat now falls through to the last arm
  and prints "seat @1: confirmed by plate 2". The spec says that line is kept only
  "where something confirms the seed there" (§5d *Its unused parent seats need no key*,
  SPEC L20475-20484). Since R7-1 a plate never confirms (`seating.rs` comment at the
  last arm). Two TRACE rows fail at GREEN X:
  - `fj1_at11_unused_parent_seat_seed`: `mr verify A --card N --seeds F --keys B-plate C-plate G-plate`
    pins "seat @1: in no shape of this card, which needs no key there; …". The plan
    prints "seat @1: confirmed by plate 2".
  - `fj1_x2_unused_parent_seats_need_no_key`: in the `mr member` leg, C's @1 plate of
    NP is at an unused seat of AP, and the row pins the same unused line.
  Outside the rows, the output wrongly tells the holder that a seat is confirmed when
  nothing confirms it.
- **Fix (replace the bullet):** "`confirmation_report`: for `i` in `self.unused`, the
  line is today's 'seat @{i}: confirmed by …' (the last arm) only when the seat is
  `Some(f)` with `!f.confirmations.is_empty()` and a given seed confirms there:
  `f.filler` is `Filler::Seed(_)` or `Filler::Child { .. }`, or some
  `self.seed_seats` entry `x` has `usize::from(x.seat) == i` and
  `x.agrees_with.is_some()`. Otherwise the line is `chain_text::unused_parent_seat(i)`:
  nothing fills it, a seed that nothing confirms, or a plate or record alone. A
  plate's own `Confirmation::Plate(k)` never confirms (spec §5d; journeys r8 R8-21)."

### I-2 [author] X1.2 misses `seat::unconfirmed_seed_seats`, so `verify` still refuses an unconfirmed seed at an unused parent seat

- **Where:** PLAN L5682-5685 (X1.2 lists only `finish`'s list, which serves
  `member`/`address`) and L5827-5829 (X5.5: "X1 makes them skip unused parent seats").
- **Failure:** `verify`'s check is in the CLI: `verify.rs:797`
  `seat::unconfirmed_seed_seats(&seating)` (`seat.rs:1054-1065`), which X1 does not
  touch. On a `--no-fingerprints` addendum, a seed that fills an unused parent seat by
  its letter is unconfirmed: the positional card has no fingerprint, and per X4 a
  value checked at another card neither ties nor confirms. So `verify` exits 1 with
  "seat @2 is not confirmed: give its device record…" and the warning "seeds not
  confirmed against any key". Both are things the spec says to leave out (SPEC
  L20465-20470). Row `fj1_x2_unused_parent_seats_need_no_key` fails at GREEN X: Carol's
  run `mr verify <AP> --card <NP> --seeds "<F words>" --keys … <her NP values>` and
  Bob's run with seed C both pin "exit 0, stderr holds no 'is not confirmed'".
- **Fix:** add an X1.2 bullet: "mr-cli `seat::unconfirmed_seed_seats` (`seat.rs:1054`):
  add `&& !seating.unused.contains(&(i as u8))` to its filter. `verify`'s 'seat @<i> is
  not confirmed' refusal and its 'seeds not confirmed against any key' warning
  (`verify.rs:797-835`) then leave unused parent seats out (spec §5d *Its unused parent
  seats need no key*)." Change X5.5 to say "X1, and this bullet, make them skip".

### I-3 [author] X5.1's in-place removal from `keys.inputs` breaks the CLI's position-indexed key lookups (panic, or the wrong key checked)

- **Where:** PLAN L5785-5794 (X5.1: "is removed from `keys.inputs` (`keys` becomes
  `let mut keys`)").
- **Failure:** `KeyInput.position` keeps the position as typed. The CLI's binding code
  assumes `inputs[pos - 1]` is that key:
  - `seat.rs:995` `keys[pos - 1].label()`
  - `seat.rs:1004` `keys[pos - 1].xpub`
  - `seat.rs:971` `keys.get(pos - 1)` (`off_path_bindings`)
  - `seat.rs:1047` `keys.get(k - 1)` (`filler_text`)

  `seat::run` calls the first three in verify (`:707`, `:881`). Case: `mr verify S
  --network testnet --card N --seeds "<B words>" --keys <F-plate of N> @1=<C-plate>
  <H-plate>`. F-plate is at position 1, fills only N's @2, and is removed. `inputs` is
  now `[C(pos 2), H(pos 3)]` and `bindings` is `{1: 2}`.
  - `off_path_bindings` reads `inputs[1]` (H-plate) as the bound key and refuses
    "binding off path" while naming the wrong plate.
  - If the bound key is the last one typed, `check_bindings`' `keys[pos - 1]` is out of
    bounds and the run panics.
  - On a keyed seat, `:1004` compares the wrong key's xpub with the TLV, so a binding
    check can pass or fail on another key.

  This is a refusal that does not check what it claims, or an unnamed panic.
- **Fix (append to X5.1):** "Because the removal leaves gaps in the positions, make
  mr-cli `seat.rs`'s `off_path_bindings` (:971), `check_bindings` (:995, :1004) and
  `filler_text` (:1047) look a key up by its position, `keys.iter().find(|k| k.position
  == pos)`, as `seating.rs:2569` does. When none is found, `off_path_bindings` skips
  the binding, `check_bindings` refuses with today's `Error::BindingRefused { seat,
  reason: format!("there is no key {pos}") }`, and `filler_text` keeps its `key {k}`
  fallback. `keys.firsts`, `bytecodes` and `texts` are not touched (verify reads none
  of them)." Add a leg to `fj1_verify_at12_replaced` or to a unit test:
  `mr verify S --network testnet --card N --seeds "<B words>" --keys <F's @2 plate of N> @1=<C-plate> <H-plate>`:
  exit 0, no panic, and the AT12 "replaced" line for @2.

### I-4 [author] Once X5.1 has removed inputs, the plan does not say which inputs X4 and verify's branch test read; the natural reading fails a TRACE row and can pass a run that should refuse

- **Where:** PLAN L5766-5781 (X4: `inputs_c.keys` = "the run's keys whose path is one
  of c's seat paths", `inputs_c.seeds` = "the run's seeds …") and L5785-5794 (X5.1).
  Only AT12 is told to use "the run's inputs before step 1's removal" (L5814). The
  `Given` copy cannot feed `SeatingInputs`.
- **Failure 1 (a TRACE row):** `fj1_verify_seat_check_in_chain_run` (ii), edit R40:
  `mr verify S --card N --seeds "<B words>" --keys C-plate H-plate F-plate
  --seat-check <idN>:@1=sc:<y>`, with one hex digit changed, pins exit 1 ("today's
  refusal naming it").
  - X5.1 removes F-plate, because it fills only N's @2.
  - X4 then seats N from the reduced keys, so N's @2 is missing.
  - `value_check` finds a keyless seat, warns that the value checks nothing, and the
    run exits 0. The row fails.
- **Failure 2 (wrong result):** `mr verify S --network testnet --card N --keys <F's @2 plate of N>`.
  - The plate is removed and no `--seeds` was given, so `keys.is_empty() &&
    seeds.is_none()` sends the run into the no-keys branch (`verify.rs:723`/`:836`).
  - It ends "verify: passed", with no AT12 line, although `--keys` was given.
  - The spec says verify runs today's checks on the positional card (SPEC
    L21266-21273), and that is the "no seed and no plate given" refusal for S's seats.
- **Fix (append to X5.1):** "Before the removal keep `keys_given = keys.clone()` and
  `seeds_given` (the run's inputs as read). The branch test at `verify.rs:723` reads
  them (`if !keys_given.is_empty() || seeds_given.is_some()`), so a run whose every
  input belongs to another card seats the positional card with none and meets today's
  'no seed and no plate given'. X4's `inputs_c.keys` and `inputs_c.seeds` are filtered
  from `keys_given` and `seeds_given`, never from the reduced inputs."

### I-5 [author] X1.4 adds a second AT10 error variant; step C already built `Error::AddendumPlateNoStub`, `chain::at10_applies` and `chain::chain_stubs`

- **Where:** PLAN L5733-5737 (X1.4: "New `Error` variant (`error.rs`, beside
  `StubMismatchVerify`): `#[error("{}", crate::chain_text::at10(*seat))]
  StubAddendumParent { seat: u8 }`").
- **What exists:** step C's D102 (PLAN L8980-8985) already declares
  `AddendumPlateNoStub(u8)` with the same text, and D103 adds its `every_error` fixture.
  C's hand-off (L2328-2337) tells X to refuse with `Error::AddendumPlateNoStub(i)` using
  `chain_stubs`/`at10_applies`.
- **Failure:** the implementer has to choose between two contradictory instructions.
  If it follows X1.4 literally, the new variant has no fixture in `m9_guard.rs`
  `every_error()`, so `m9_guard_separators_error_display` fails ("no fixture for
  [\"StubAddendumParent\"]", `m9_guard.rs:5775-5777`). That test is not a J1 row, so
  the step gate prints `step-FAIL` with a failure the step's text does not explain.
  Step C's variant and functions would also be left unused.
- **Fix (replace the X1.4 sentence):** "return `Err(Error::AddendumPlateNoStub(seat))`
  (step C's edit D102; text `chain_text::at10`), `seat` the lowest card seat … Add no
  `Error` variant. `card.chain.parent_missing` is this card's form of step C's
  `chain::at10_applies`, and `card.chain.other_stubs` with the card's own stubs is
  `chain::chain_stubs`."

### I-6 [author] `fj1_gate_malformed_usage` is homed V but its second leg needs X1.2: step 7's gate prints `step-FAIL`

- **Where:** PLAN L5238 (V table: "the same with `<dA>` in upper case: no usage error
  (exit 0)") and §4.3 L965 (home V).
- **Failure:** `mr address A --network testnet --card N --epoch 0 --slot 0 --index 0
  --seeds "<B words>" "<G words>" --kits-updated <DA>` + tip.
  - At GREEN V, AT3 passes (V1 lower-cases the value).
  - `Seater::new` then seats all four card seats of A (`n = card.letters.len()`,
    `seating.rs:2276`).
  - Seats @1 (C) and @2 (F) are empty, and `hands_out()` covers Verify, Member and
    Address (`seating.rs:2480-2484`), so `finish` returns `Error::SeatMissing`: exit 1.
  - Skipping unused parent seats is X1.2 (step 8). Step 4 builds only X1.1 and X1.3
    (L3420).

  So a row homed V fails at V, and step 7 has to stop and ask. The other V-homed rows
  that run A or an addendum through a seating verb were checked and are fine:
  `fj1_chain_not_linked_names_set_then_runs` and `fj1_gate_verify_digest_runs` take the
  no-keys branch, and `fj1_current_later_card_line` does not seat.
- **Fix:** move `fj1_gate_malformed_usage` to home X (§4.3 L965: `| V |` → `| X |`)
  and move its V-table line to step 8's table. Alternatively, reword the leg: "the
  same with `<dA>` in upper case: exit ≠ 2 and stderr holds no `KITS_UPDATED_USAGE`"
  (TRACE says only "accepted").

### I-7 [author] Step 8's first command fails as printed: `plan-edits.py --step X` exits 2

- **Where:** PLAN L6121-6125 ("Expected: `plan-edits: applied 0 edit(s) of step X …`").
- **Ran:** `python3 scripts/plan-edits.py design/PLAN_build_fold-j1.md --step X --check`
  printed `plan-edits: no edit of step X` and exited 2. `scripts/plan-edits.py:101-104`
  returns 2 when no edit has the step's letter, and step X has none (R31-R36 are step
  R's). The output does not match Expected, so the implementer stops and asks at the
  start of step 8.
- **Fix:** replace L6121-6126 with: "Step X applies no edit block (its TRACE edits
  R31-R36 are step 1's). Write this step's code as its 'What to build' says." Keep the
  gate run that follows.

## Minor

- M-1 [author] PLAN L5063-5065 and L5158-5161 call `chain::report(&ch, &cards, i)`,
  "empty when …", with AT8 tuples `(k, id, j, older)`. Step C builds
  `report(cards, succ) -> Option<Report>`, with `Carried { k, id, holder, j }` and
  `holder` already a digest (L9611-9629). There is one obvious mapping
  (`if let Some(rep) = chain::report(&cards, i)`; `export_carried(c.k, &c.id, &d(i),
  c.j, &c.holder)`), but the call as written does not compile.
- M-2 [author] PLAN L5747-5750 and L5768-5769: `SeatCheckArgs::for_chain(&self, cards,
  r)` has no `leave_out` parameter, yet "`member --for-spend` passes `leave_out =
  true`". Give it `leave_out: bool`. With the wrong flag only the former-form refusal
  text loses "or leave the value out".
- M-3 [author] PLAN L5776: X4's `inputs_c.seeds` = "seeds of a letter c's seats use"
  leaves out card c's hot parent (`SeatingCard::hot.parent`). On a card whose hot
  parent letter is on no seat, a value for card c then finds c's hot seat unfilled and
  only warns. It fails closed, with a warning. Conditions: (1) hot parent letter on no
  seat, (2) a `--seat-check` value for a non-positional card.
- M-4 [author] PLAN L5804-5806: AT11's test, "`f.filler` not `Filler::PubkeysTlv`",
  drops a keyed seat that a given plate supplied (`f.supplied`). The spec says "each
  seat a given … plate … fills". Conditions: (1) a card with a Pubkeys TLV, (2) a
  plate given for a keyed seat. The only result is a missing informational line.
- M-5 [author] PLAN L5761-5764 move `verify.rs:702`'s `sc` to `chain_seating_card`, but
  `card_checks` stays `render::seat_checks_of` over all seats. On an addendum with a
  Pubkeys TLV, a no-keys `verify` prints no check on the keyed lines, and its "no seat
  check printed" note names unused parent seats. Conditions: (1) an addendum with
  Pubkeys entries, (2) no keys. Use `seat_checks_used(&sc.set_id, &card_keys,
  &sc.chain.unused)`.
- M-6 [author] PLAN L5019-5038 (V1) and L5666-5670 (X1.1): `chain_seating_card` and
  `SeatingCard::of` return a plain `SeatingCard`, but `CardStubSet::of_card` and
  `card.shape(k)` return `Result`, and the text writes `?`. The error handling is not
  decided (skip, or `expect`). The cards are already decoded, so it is unreachable in
  practice.
- M-7 [author] V1 `read_chain_cards` (L4984-4994) does not drop a card given twice,
  unlike `export` ("scanned once", `export.rs:766-772`). `mr verify A --card N --card N`
  forms two linked groups and refuses with "card <dN> names no card given: it is not a
  later card of this set; ask the sender", which is wrong advice for a duplicate. It
  fails closed and the rerun converges. Condition: (1) one card given twice. That is
  one unusual condition, so this is graded Minor on ordinary grounds, not by the
  likelihood test. The not-linked rule itself is spec text.
- M-8 [fold-Q1-15, `eba86fb9`] V8 (L5175-5200): `member`/`address`'s deadline refusal
  prints a `mr current` command built from the positional card's strings only
  (`handout::CardCall`, `member.rs:207-221`). Run as printed, `current` reads a smaller
  set's e_hi than the refusing run, which is conservative: never a later epoch. Advice
  lens: the printed command is not wrong, but on a set with addenda it can answer
  "beyond the heir's default scan" where the set-wide run would answer. Conditions:
  (1) a set with addenda, (2) a deadline refusal.
- M-9 [author/fold] Step 8 X1.1 and X1.3 (L5640-5727) re-instruct work that step 4
  already built (L3420), with no "already present: check it, do not re-add". Items
  (22) at L5606-5608 is a garbled sentence. V1's L5041-5043 says the `sc.chain` fields
  "exist only from X1", though step 4 builds them.
- M-10 [author] Step 8 says "Rows homed here: 39" (L5621), but §4.3 homes 42 rows at X.
  `fj1_add_hot_parent_seat_unused` (Q1 = A, home X, edit U1) is not in step 8's table.
  It passes under X1 as written (traced), but the step does not name it.

## Nit

- N-1 [author] L6019-6024: the list "Its items (also in edit R43)" includes `at10`, but
  R43 omits it because D116 has it (diffed: R43 is step X's block minus `at10`).
- N-2 [author] L6116-6117: "beyond the two defects above" points at nothing in the step.
- N-3 [author] Line numbers mix bases: member.rs:96 and address.rs:75/:90 count after
  edits V3/V4, while member.rs:120/:140 and address.rs:99 count from `53113fef`.
- N-4 [author] L5665: `create/sibling.rs:524` is a functional-update literal
  (`..SeatingCard::of(c, network)`) and needs no new fields. Writing
  `shape0_seats: None` there would override `of`'s value. Harmless today: sibling.rs
  reads only `paths`, `fingerprint` and `keyed_xpub`.
- N-5 [author] L5056-5059: `decode_link_addendum` takes `u16`s, but
  `header.slot_sum()` is `u32` (`header.rs:501`). The conversion is not stated.

## Mandatory checks

**1. Create-input table** (base binary, clap definitions, and edits V1-V16 read):

| Command (slice) | Flags vs real CLI | Result |
|---|---|---|
| `mr verify X/N/A/S --network testnet --card …` | `--card` added by V8 (`chain_card` id); conflicts with `--seat-lines`/`--hot-record` (V6, V7) | ok |
| `mr address S --card N --card S′ --epoch 0 --slot 0 --index 0 --seeds … + tip` | all exist; `--card` added by V4 | ok |
| `mr member … --for-spend --seeds …`, `--as policy` | exist | ok |
| `mr member … --for-spend --kits-updated <dA>` | `conflicts_with = "for_spend"` (V3) | exit 2, as pinned |
| `mr address A … --kits-updated 12ab` | `parse_kits_updated` (V1) | exit 2, as pinned |
| `mr current S --card N --card S′ --lead 2y` + tip | `--lead` exists (`current --help`); `2y` parses (probe reached card read) | ok |
| `mr decode S --card N` | `DecodeArgs` (V10-V13) | ok |
| `mr child --check --network testnet S --card N --card S′` / `A2 --card N` | V9 `requires_all = ["check","card"]`; `mr child --network testnet --card N` exit 2 | ok |
| `mr export S --card N --seeds … --keys …` + tip | existing `--card` | ok |
| R35/R36/R39/R40 `--seat-check <id>:@i=sc:<x>` | exists (`SeatCheckArgs`) | ok |
| `python3 scripts/plan-edits.py … --step V` | `--check`: "all 16 edit(s) of step V apply" | ok |
| `python3 scripts/plan-edits.py … --step X` | exits 2, "no edit of step X" | **fails as printed (I-7)** |
| step 7/8 gate shell blocks | POSIX shell (plan §5 L1093) | ok |

**2. Case tables.**

*Chain findings per verb (V1 `ChainUse`, V2-V7):*

| Verb | not-linked | AT7 / AT74 / chain-wide | Decided at |
|---|---|---|---|
| verify, child --check | refuse | refuse | L5077, L5134 |
| member and address hand-outs | refuse | refuse | L5103 |
| member --for-spend, decode, current | refuse | `warning:` and go on | L5103, L5049, L5124 |
| export | read as is | `warning:` and go on | L5143-5145 |

*Hand-out gate (V4):*

| Case | Outcome |
|---|---|
| retired positional card | AT6 (before AT3) |
| later card, no value or a wrong value | AT3 |
| any card with a value ≠ its digest | AT3 |
| first card, no value | runs |
| value of the wrong form | exit 2 (clap) |
| `--for-spend` | no AT6, no AT3; `--kits-updated` is a clap conflict |

All decided.

*X5.1 removal:*

| Input | Outcome |
|---|---|
| fills a positional seat | kept |
| fills only another card | removed |
| fills no card | kept, then today's refusal or set-aside |
| bound `@i=` | kept |

Undecided cells: what X4 reads after the removal, and what the branch test reads
after it (I-4); the position lookups (I-3).

*Per-seat line at an unused seat (X1.2):*

| What fills it | Plan's line | Spec's line |
|---|---|---|
| nothing | unused | unused |
| seed, fingerprint-confirmed | confirmed | confirmed |
| seed, unconfirmed | unused | unused |
| plate alone | "confirmed by plate k" | unused (**I-1**) |
| plate with an agreeing seed | confirmed | confirmed |

*Unconfirmed check at an unused seat:* `member`/`address` skip it (decided). `verify`
does not skip it (**I-2**).

**3. Advice lens.**
- **AT6:** "take addresses from the successor (`--kits-updated <d'>`)". Followed in
  R39's rerun, with S's values added by Q9 = A. It runs.
- **AT10:** "give the parent card with `--card`". Run in `fj1_stub_at10_then_runs` and
  `fj1_stub_at10_card_not_parent`. It runs, including in X4's per-card seating.
- **AT3:**
  - "run `mr member` with `--for-spend --as policy` instead": runs, no gate.
  - "import the descriptors `mr export` prints, given every card …":
    `fj1_export_watch_runs_without_gate`, runs.
  - "`mr verify --digest <d>`": as a bare fragment it is a clap usage error. This is
    spec text, deferred as r1 M-1 (`mr-fold-j1-spec-r1-deferred-minors`); not
    re-graded, since this PR did not change it. The TRACE row runs it with the card.
- **`current_later_card`:** the same fragment as AT3.
- **AT7, AT74, not-linked (step C's texts, printed by V's verbs):** the remedies run.
  The duplicate-card case misdirects (M-7).
- **AT13 / AT75:** no command.
- **`unused_parent_seat`:** "check … with a card that uses it" names no command;
  `mr verify N …` runs.
- **Deadline refusal's printed `mr current` under V8:** M-8.

**4. Run what you print.**
- Rows that run a printed command, traced against code (V/X are not compiled, so
  nothing was executed):
  - R39 (`fj1_read_retired_handout_refused_then_runs`): AT6 rerun.
  - `fj1_stub_at10_then_runs` and `fj1_stub_at10_card_not_parent`: AT10 rerun.
  - `fj1_chain_not_linked_names_set_then_runs`.
  - `fj1_chain_contiguity_gap_refused_then_runs`.
  - `fj1_gate_verify_digest_runs` (AT3's verify, with the card).
  - `fj1_export_watch_runs_without_gate` (AT3's watch sentence).
  - The `fj1_add_*` AT4/AT5 rows homed X (step A's texts).
- Rows that pin text only:
  - AT7's "ask the creator" (`fj1_chain_two_successors_*`).
  - AT74's overlap form.
  - AT13 and AT75.
  - `fj1_current_later_card_line` (its `--kits-updated`/`mr verify --digest` are not run).
  - `unused_parent_seat` and `seat_check_unused_seat`.
- Traced failures: `fj1_at11_unused_parent_seat_seed` (I-1),
  `fj1_x2_unused_parent_seats_need_no_key` (I-1, I-2),
  `fj1_verify_seat_check_in_chain_run` (ii) (I-4), `fj1_gate_malformed_usage` at V (I-6).

**5. Deferred minors in this slice's text.** This PR changed none of their FOLLOWUPS
text. Re-graded anyway, since the plan text cites them:
- r2 M-11 (AT6 before AT3): stays Minor.
- r1 M-13, second half, and r4 M-5 (AT10 refuses in every verb, whatever
  `--accept-stub-mismatch` says): stay Minor. It fails closed and its `--card` remedy
  runs.
- r4 M-3 (a replaced kit seed is refused by hand-outs): stays Minor. AT4 is a template;
  the text is step A/S's.

**6. External protocol facts.** The only one in the slice is AT75's claim about
Core's `importdescriptors` `active` field ("Set this descriptor to be the active
descriptor for the corresponding output type/externality", default false, and
`getnewaddress` draws only from active descriptors). This matches Bitcoin Core's RPC
help. Spec text, unchanged.

## Out of slice

No Critical found.

## Design concern (ungraded)

`read_chain_cards` could drop a repeated digest the way `export` does, which would
make M-7 moot. That is a change to what the spec says, not a plan defect.

0 / 7 / 10 / 5
