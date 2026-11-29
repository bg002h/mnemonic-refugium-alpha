r2-s7-8: 0C/2I/4M/4N

# J1 build plan review r2, slice s7-8 (Steps 7 V and 8 X)

Reviewer: Opus, adversarial, independent. Worktree `/scratch/code/shibboleth/mr-plan-fold-j1`
at `0cd8c953`, read-only. Scope: `design/PLAN_build_fold-j1.md` L5324-6603 plus the §8
blocks those steps apply (R31-R36, R39, R40, R43), the row table §4.3 and §3.5, and the
real code at `53113fef` (crates are unchanged in this PR).

Probes run in a scratch worktree, `/scratch/code/shibboleth/scratch-j1-r2-s7-8` off
`0cd8c953`, since removed. It replayed step 1.1 and 1.2, applied edits L D R E U W C A S H V
(each "applied"; A needs step 4's `touch chainrun.rs` first), and ran `cargo build --locked
-p mr-cli` (exit 0). Then:
- `mr <verb> --help` for decode, verify, member, address, current, child and export: each
  shows `--card <mr1>`; member and address also show `--kits-updated <digest>`.
- `--kits-updated 12ab`: exit 2, "invalid value for '--kits-updated <digest>' at position 12
  (not echoed): `--kits-updated` takes the card's digest: 16 hex digits".
- Upper-case digest: no value error.
- `member … --for-spend --kits-updated …`: exit 2, "the argument '--for-spend' cannot be
  used with '--kits-updated <digest>'".
- `verify --seat-lines … --card …`: exit 2.
- `child --network testnet --card …`: exit 2, `--check` required.
- The V8 snippets were pasted into member, address, current and export, with `let cards =
  vec![read_card(..)?]; let card = &cards[0];` standing in for V4/V5's read. The build exits
  0, so the snippets and the `&Card` re-binding compile.

Fold accounting: the r1 fold (`587108a9`, Opus high) closed r1 s7-8 I-1 to I-7, and each fix
checks out (details under "r1 fixes" below). The r1-STOPs fold (`6369afdb`, Opus high) did
not touch L5324-6603. None of this round's findings comes from either fold. I-2 sits next to
the r1 fold's I-4 text (X5.1, which names verify's two branch arms) but is about X4's
placement, which is author text.

## Important

### I-1 [author] X1 never fills an addendum's fingerprint-less unused parent seat by letter, so `fj1_at11_unused_parent_seat_seed` fails at GREEN X

- **Where:**
  - PLAN L5407-5421 (V1 `chain_seating_card`: "no such card: the entry stays `None`").
  - PLAN L6062-6099 (X1.2's bullets).
  - Spec §5d *Its unused parent seats*, L20438-20448: "When no card given has such a
    seat (the addendum alone, …) …, the seat has no fingerprint: the given seed of its
    letter fills it as §5c (c) fills a lettered seat on a card without the Fingerprints
    TLV (two given seeds of its letter: as (c) says)".
- **What the code does:** on a card with the Fingerprints TLV (`Seater.fps`, set at
  `seating.rs:2446`), precedence (b) seats a seed only where `Some(self.fp(si)) ==
  self.seat_fp[i]`. See `Seater::would_fill` `seating.rs:2508-2520` and `Seater::bc` `:3841-3856`
  (the `if self.fps` arm). A seat whose `seat_fp` is `None` is therefore never filled by a
  seed. No J1 step changes this. Grepping the plan for `would_fill`, `bc`, `fps`, `seat_fp`
  and "§5c (c)" finds nothing; only edit B's FOLLOWUPS text for Build impact (34) (L8499)
  restates the rule.
- **Failure:** TRACE row `fj1_at11_unused_parent_seat_seed` (homed X, TRACE L6249) has the leg
  `mr verify AX --network testnet --seeds "<B words>" "<C words>" "<F words>"`. AX carries
  the TLV for @1 and @2; @0 (letter B) is in no shape of AX, so with no card given it has no
  fingerprint. The row expects exit 0 and stdout "seat @0 (letter B): sits in no shape of
  this card", and the same two lines with `<B′ words>`. As planned, seed B fills nothing:
  - X5.3's AT11 needs `seating.seats[0]` filled or `seed_seats` naming @0, so it prints no
    line for @0.
  - The B′ leg likewise relies on the letter fill.

  So step 8's gate prints `step-FAIL`, and Sonnet must invent the fallback, or stop. A
  holder running `verify` on an addendum alone with their own seed also gets their seed
  reported as filling nothing, where the spec says it fills the seat, unconfirmed.
- **Fix (add a bullet to X1.2, after the `retie` bullet):**

  > - Seed precedence at an unused parent seat with no fingerprint (spec §5d *Its unused
  >   parent seats*, the "(c)" sentence). In `Seater::would_fill(i)` (`seating.rs:2508`),
  >   when `self.fps && self.seat_fp[i].is_none() && self.out.unused.contains(&(i as u8))`,
  >   return the list the `!self.fps` arm returns: `self.letter_seed.get(&l)` when set, else
  >   every live seed of letter `l`. In `Seater::bc` (`:3841`), take the `!self.fps` arm for
  >   such a seat: one seed is `fill_seed(i, si, false)`; two or more are
  >   `SharedLetterNoFingerprints` outside `export` and candidates in `export`. A seed so
  >   filled has no confirmation, and the X1.2 skips above leave it unrequired. Rows:
  >   `fj1_at11_unused_parent_seat_seed` (its AX-alone legs) and
  >   `fj1_add_hot_parent_seat_unused`'s `<X0 ms1>` leg without `--card`.

  Check that `letter_seed` is filled on an `fps` card. If it is not, use the "every live
  seed of letter `l`" branch alone.

### I-2 [author] X4 does not say whether verify's no-keys arm checks another card's `--seat-check` values; the literal placement drops them without a word

- **Where:**
  - PLAN L6172-6187 (X4: "after the positional card's seating and values: seat `c` as a
    one-card run checks it").
  - PLAN L6189-6264 (X5's ordered steps 1-5, which never place X4).
  - `verify.rs:726` (`if inputs_given {`, per X5.1) and its `else` arm `verify.rs:829-877`,
    which applies card 0's values with no seating.
- **Undecided cell:**

  | Input | Decided? |
  |---|---|
  | `mr verify S --network testnet --card N --seat-check <idN>:@1=sc:<y>`, no `--seeds` or `--keys` | no |

  "After the positional card's seating" exists only in the `if` arm. Two readings follow:
  - X4 inside the `if` arm. The no-keys run resolves N's value through `for_chain` (no
    warning, since it names a card given) and never checks it. The run ends `verify:
    passed` and nothing tells the user that the value checked nothing.
  - X4 after both arms. N is seated with no inputs, so on a card keyed by its Pubkeys TLV
    the value is checked against the card's xpubs, and on any other card it gets today's
    "nothing fills it, so `--seat-check` value <p> checks nothing" warning.

  The spec (§5d *`--seat-check` in a chain run*) says a value "is checked against the card
  its set id names … as a one-card run of that card checks it", and a one-card no-keys
  `verify` warns (`verify.rs:862-866`) or refuses (`:870-877`). Under the first reading, a
  wrong value for a keyed `--card` card is never refused: a check that cannot fail. It is
  rare (no kit prints a keyless `verify` with values), but it is not a clean refusal, so the
  likelihood test does not apply. It is also an implementer-must-choose gap.
- **Fix (append to X4):**

  > In `verify`, X4 runs after the `if inputs_given { … } else { … }` of `verify.rs:726`, in
  > both arms (right before `for k in 0..card.shape_count()` at `verify.rs:879`). In the
  > no-keys arm `keys_given` and `seeds_given` are empty, so card `c` is seated with no
  > inputs: a seat its Pubkeys TLV keys is filled from it, and every other value warns as
  > `apply_seat_checks` does. In the keys arm it runs after `r.lines(seating.confirmation_report())`
  > and X5's AT11 and AT12 lines, before the unconfirmed check (`verify.rs:797`).

## Minor

- M-1 [author] X1.3 (L6119-6125) gives `value_check` an `unused` parameter only for
  `keyless`. A held value at an unused seat that an input fills is still compared with that
  seat's empty entry, so `export` (`export.rs:2508`) drops the candidate and refuses with a
  key-half text. `verify`'s no-keys arm warns "nothing fills it" in place of
  `seat_check_unused_seat`. The spec ignores such a value "before any comparison". Fix:
  `value_check` skips a value whose seat is in `unused`, and `export` and the no-keys arm
  print `chain_text::seat_check_unused_seat(p, i)` for it. Conditions: (1) a value naming an
  addendum's unused seat, which no kit prints; (2) an input filling that seat in `export`.
  It fails closed.
- M-2 [author] X5.4 (L6252-6255): the retired branch lists `ch.is_retired(c)`, `fills(c,
  i, g)` and "some shape of `c` using `i`", but not the live branch's `i < m_c`. `fills`
  indexes `seat_letters[i]` and `paths()?[i]`, so a literal build panics for `i ≥ m_c`.
  `fj1_at12_replaced_one_line_per_retired_card` (N, m 3, retired; seat 3 from A) reaches
  this at the step gate. Fix: add "`i < m_c`," before `fills(c, i, g)` in the retired
  branch.
- M-3 [author] V7.4 (L5550) prints AT13 when `ch.room() > 0`, which is the positional
  card's chain room. Spec L21295 says "On a card with room above 0", and `export` reads
  every card. A bundle export whose positional card has room 0 and another set's card has
  room > 0 omits AT13. Conditions: (1) a bundle of two sets; (2) the positional card made
  with `--room 0`. The result is a missing advisory line only.
- M-4 [author] X6 (L6270-6272) claims that `missing` and `retie` also suppress the
  fingerprint-disputed lines at unused seats. They do not suppress `member --for-spend`'s
  "seat {seat} is fingerprint-disputed: the policy is offered for display only"
  (`seating.rs:943`, `:3581`, `:3626`). Spec L20473-20474: "`export` and `member
  --for-spend` print no … fingerprint-disputed line for it". Conditions: (1) a plate with a
  conflicting origin fingerprint at an unused parent seat; (2) `--for-spend` or `export`.
  The result is a spurious warning only (the policy stays exportable, since the member does
  not use the seat).

## Nit

- N-1 [author] X3 (L6168) says "`verify.rs:702`'s `sc`", but `let sc = … seating_card` is at
  `verify.rs:699`.
- N-2 [author] V4 AT3 (L5499-5500) compares `a.kits_updated.as_deref()` (`Option<&str>`)
  with `Some(&card.digest().to_hex())` (`Option<&String>`), which does not compile as
  written.
- N-3 [r1-fold `587108a9`] X5.1's new row leg (L6231-6235) names "C-plate" without saying
  whose (N's or S's). Either passes.
- N-4 [author] X6 (L6268-6270) says a kit seed that fills no seat "is refused as today".
  Today it is a warning (`seating.rs:5137` `other_letter_seed`) unless no given seed fills
  any seat (`NoSeedChecked`). No code follows from the sentence.

## r1 fixes (587108a9), checked

- **I-1** `confirmation_report`: matches spec L20475-20484. `SeedSeat.seat` (u8) and
  `agrees_with` (`Option<String>`) exist.
- **I-2** `unconfirmed_seed_seats`: the closure edit fits `seat.rs:1054-1063`. Its one caller
  is `verify.rs:797`.
- **I-3** position lookups: under X5.1's removal, the only `pos - 1` lookups `verify` reaches
  are `seat.rs:971`, `:995`, `:1004` and `:1047`, all covered.
  - The other mr-codec ones (`seating.rs:674`, `:695`, `:865`, `:886`, `:1102`, `:1641`) are
    in `apply_bindings`, `enumerate` and `undecided_plate_lines`. Those run only for
    `export` and `--for-spend`, where nothing is removed.
  - `Keys`/`SeedSet` are not `Clone`; `KeyInput`/`Seed` are. `SeedSet: Default`. Confirmed.
  - The row leg traces: S is a carry-over with @2 at round 1 (`m/270028'/1'/34'`), so
    F-plate (`2'`) fills only N's @2 and is removed. `@1=C-plate` stays bound, exit 0, and
    `at12_replaced(2,'F',dS,dN)` is printed.
- **I-4** `inputs_given`: `verify.rs:726` is the branch test. A run whose every input
  belongs to another card is refused SeatMissing ("no seed and no plate given").
- **I-5** `Error::AddendumPlateNoStub(u8)`: exists after D102 (`error.rs:3278` in the
  scratch build).
- **I-6** `fj1_gate_malformed_usage`: the exit is unpinned at V, and the upper-case leg
  shows no value error.
- **I-7** step 8 no longer runs `plan-edits.py --step X`.

## Mandatory checks

**1. Create-input table.** Clap structure was measured on the scratch build; seating was
traced by hand.

| Command (slice) | Flags vs real CLI | Result |
|---|---|---|
| `mr verify X/N/A/S --network testnet --card …` (R31, V/X tables) | `--card` id `chain_card` (V8); conflicts with `--seat-lines` (V6, exit 2 measured) and `--hot-record` (V7) | ok |
| `mr address S --card N --card S′ --epoch 0 --slot 0 --index 0 --seeds …` + tip | V4 flags; tip gives `--height`/`--time` (required, measured) | ok |
| `mr member … --for-spend --kits-updated <dA>` | conflict, exit 2, measured text | ok |
| `mr address A … --kits-updated 12ab` | value parser, exit 2, measured text holds `KITS_UPDATED_USAGE` | ok |
| `mr current S --card N --card S′ --lead 2y` + tip | V5 | ok |
| `mr decode S --card N` | `DecodeArgs` (V10-V13) | ok |
| `mr child --check --network testnet S --card N --card S′` | V9 `requires_all = ["check","card"]`; without `--check`: exit 2 measured | ok |
| `mr export S --card N --seeds … --keys …` + tip | existing `--card` (help text V14) | ok |
| R35/R36/R39/R40 `--seat-check <id>:@i=sc:<x>` | exists; chain resolution X1.5/X4 | ok |
| X5.1 row leg `--keys F-plate @1=C-plate H-plate` | `@i=` binding syntax, positions from 1 | ok |
| `fj1_set_e_hi_*` (V8): `address NT --card AQ --epoch 45/46`, `current NT --card AQ --lead 30y` | V8 snippets compile; `row_check` still runs per hand-out epoch | ok |
| `python3 scripts/plan-edits.py … --step V` | "applied 16 edit(s) of step V to 10 file(s)" | ok |
| Step 7/8 gate blocks | POSIX shell; `target/gate` made at step 0 (L1135) | ok |

**2. Case tables.**

*Chain findings per verb:*

| Verb | not-linked | AT7 / AT74 / chain-wide | Decided at |
|---|---|---|---|
| verify, child --check | refuse | refuse | L5465, L5523 |
| member and address hand-outs | refuse | refuse | L5491 |
| member --for-spend, decode, current | refuse | warn and go on | L5491, L5437, L5512 |
| export | read as is | warn and go on | L5531-5533 |

*Hand-out gate:* retired positional card → AT6 before AT3; later card with no or a wrong
value → AT3; any card with a value that is not its digest → AT3; first card with no value →
runs; malformed value → exit 2; `--for-spend` → no AT6, no AT3, and `--kits-updated` is a
conflict. All decided.

*Seat on an addendum not used by its shapes (X1):*

| Fill | Plan | Spec |
|---|---|---|
| seed with the borrowed fingerprint | fills, confirmed | same |
| seed, no fingerprint, card has the TLV | **nothing fills (I-1)** | fills by letter, unconfirmed |
| seed, card without the TLV | fills by letter (c) | same |
| plate or record alone | unused line, not untied | same |
| value naming it, via `apply_seat_checks` | warning `seat_check_unused_seat` | same |
| value naming it, in `export` or verify's no-keys arm | refusal or another warning (M-1) | warning |

*X4 values for another card:* the keys arm is decided; the no-keys arm is undecided (I-2).

*AT12 seat lines:* the live and retired branches are decided, except the retired branch's
bound (M-2).

**3. Advice lens.**
- **AT6** "(`--kits-updated <d'>`)": followed in R39's rerun, it runs (exit 0 traced at V and
  X).
- **AT10** "give the parent card with `--card`": runs in `fj1_stub_at10_then_runs` and
  `_card_not_parent`. With only the parent's successor given, S passes and R5 refuses, as
  traced.
- **AT3**:
  - `--for-spend --as policy`: runs.
  - The watch sentence: runs (`fj1_export_watch_runs_without_gate`).
  - `mr verify --digest <d>` is a bare fragment, spec r1 M-1, not re-graded.
- **`current_later_card`**: the same fragment as AT3.
- **Step C's texts printed here** (not-linked, AT74 gap): reruns traced.
- **AT13, AT75, `unused_parent_seat`, `seat_check_unused_seat`**: name no command.

No new advice text in the slice prints a wrong card, a wrong seat binding or an unrunnable
command.

**4. Run what you print.**
- Rows that run the printed command:
  - `fj1_read_retired_handout_refused_then_runs` (R39)
  - `fj1_stub_at10_then_runs`
  - `fj1_stub_at10_card_not_parent`
  - `fj1_chain_not_linked_names_set_then_runs`
  - `fj1_chain_contiguity_gap_refused_then_runs`
  - `fj1_gate_verify_digest_runs`
  - `fj1_export_watch_runs_without_gate`
  - the `fj1_add_*` AT4/AT5 rows homed X (step A's texts)
- Rows that pin text only:
  - AT7 ("ask the creator")
  - the AT74 overlap form
  - AT13, AT75
  - `fj1_current_later_card_line`
  - `unused_parent_seat`, `seat_check_unused_seat`
- Every V-homed row was traced at GREEN V (no X1 dependence left after r1 I-6).
- X rows traced against X1-X5: they pass, except `fj1_at11_unused_parent_seat_seed` (I-1) and
  the panic risk in `fj1_at12_replaced_one_line_per_retired_card` (M-2).

**5. Deferred minors in touched text.**
- The r1 folds changed X1.2, X1.4 and X5.1 in this slice. The only open deferred minor
  whose subject that text touches is r1 s7-8 M-3: X4's `inputs_c.seeds` omits card `c`'s hot
  parent, and X5.1 now names their source. It stays Minor: X4's seeds sentence is unchanged,
  and the outcome is a "checks nothing" warning, not a wrong result.
- r1 s7-8 M-1, M-2 and M-4 to M-10, and N-1 to N-5: text unchanged, so not re-graded. M-10's
  count is still 39 named against 42 homed: `fj1_add_hot_parent_seat_unused` and the two
  `fj1_set_e_hi_*` rows are named only in V8.

**6. External protocol facts.** AT75 cites Bitcoin Core `importdescriptors` `active`
("Set this descriptor to be the active descriptor for the corresponding output
type/externality", default false), and `getnewaddress`/`getrawchangeaddress` use active
descriptors. This is unchanged spec text and matches Core's RPC help. No other protocol
fact is in the slice.

## Out of slice

No Critical found.

## Design concern (ungraded)

AT13 ("do not destroy any seed or plate because a balance is zero") is kept out of the
`--heir-file` fallback, by author choice. The heir file is where that advice may matter most.

0 / 2 / 4 / 4
