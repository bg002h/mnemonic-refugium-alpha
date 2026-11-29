# Build addendum: fold J, slice J1 (mechanism and wire)

**What this is.** The plan for building spec "Fold J, slice J1"
(`design/SPEC_refugium_mr1.md`, status entry **Fold J, slice J1** and its
**Build impact** (1) to (37); §3 *Shapes*, §4, §5a, §5c, §5d, §7).
`design/IMPLEMENTATION_PLAN_mr_v0_1.md` is frozen at M15; by Brian's
ruling of 2026-10-11 every later build gets its own addendum, authored and
reviewed on Opus, which the implementer (Sonnet, high effort) follows with
no independent judgement. The spec is normative: where this plan and the
spec disagree, this plan is wrong, and the implementer stops and asks.

**Status.** Draft for an Opus review, with the spec change of
`mr-fold-j1-r6-at53-hot-record` in the same PR (its first commit). Steps
2, 3 and 10's sections, step 1's codec rows and the fixtures were
written and run by their authors; steps 4 to 9 are specified in prose
with edit blocks for their exact parts (§3.1 D2). The
build starts only after this PR has passed its review at 0 Critical / 0
Important, Brian has answered every `J1-PLAN-OPEN` question (§3.2), and
it has merged. Every citation below is by file and function, with the
line at `53113fef`; step 0 re-resolves all of them against the build's
base before anything is edited.

**How to read it.** §1 scope, base and inputs; §2 the items and where
each is built; §3 the decisions this plan made and the questions it
leaves open; §4 how tests are written (every row, its file and its step);
§5 the steps, each with its commands, expected output and edit blocks;
§6 "Stop and ask"; §7 gate coverage; §8 step 1's edit blocks (the GREEN
steps' blocks sit in their steps). Every file change that the plan can
state exactly is an edit block, applied by `scripts/plan-edits.py` (its
grammar is in its docstring) with the step's letter; every other change
(function bodies, test bodies) is specified in prose with exact names,
texts, order and edge cases, and pinned by the step's TRACE rows (§3
decision D2, confirmed by Q2 = A).

## 1. Scope, base and inputs

- **Items:** Build impact (1) to (37) of spec "Fold J, slice J1"
  (FOLLOWUPS `mr-fold-j1-build`, one `owed-to-build` line each), and that
  entry's further lines: **O-2**, **r4 I-2**, **r4 I-3**, **r4 I-4**,
  **r5 I-4** (TRACE row-text fixes, applied in the RED commit) and **X2R
  O-4** (a new TRACE row). §2 maps each to its step.
- **Decided here:** FOLLOWUPS `mr-fold-j1-r6-at53-hot-record` (decision D1:
  the reviewer's fix text, adopted; this PR's first commit changed the
  spec, TRACE and FOLLOWUPS). **Left open:** FOLLOWUPS
  `mr-fold-j1-addendum-hot-parent-seat` (its own text: "stop and ask the
  owner; do not choose"): question Q1, §3.2.
- **Base:** `origin/master` after this PR merges (written against
  `53113fef`). The J2 and J3 specs are merged too; this build plans no J2
  or J3 item (§3.1 D6).
- **Branch:** `build/fold-j1`. **Worktree:**
  `/scratch/code/shibboleth/mr-fold-j1-build` (never under `/tmp`;
  `target/` stays in it).
- **Toolkit branch:** `build/mr-fold-j1-manual` in bg002h/mnemonic-toolkit,
  worktree `/scratch/code/shibboleth/mt-mr-fold-j1-manual`, from that
  repo's `origin/master` (`68a4de1e` when this plan was written).
- **New files:** mr-codec `src/chain.rs`, `src/chain_text.rs`,
  `tests/fj1_wire.rs`, `tests/fj1_chain.rs`, `tests/fj1_codec/mod.rs`,
  `tests/vectors/fold_j1_identity.json`; mr-cli `src/create/chainrun.rs`,
  `src/procedure.rs`, `tests/fj1_common/mod.rs`, `tests/fj1_read.rs`,
  `tests/fj1_gate.rs`, `tests/fj1_add.rs`, `tests/fj1_succ.rs`,
  `tests/fj1_hot.rs`, `tests/fj1_kits.rs`, `tests/fj1_proc.rs`,
  `tests/fj1_guard.rs` and the guard rows' base files (step 1); the script
  `scripts/fold-j1-identity.py`. Each test file is listed in its crate's
  `tests/all.rs` by `#[path]` (CLAUDE.md; `every_test_file_is_listed`).
- **Wire change: yes** (the successor and addendum link fields; a first
  card's bytes, set id, digest and display ids are unchanged, which
  `fj1_first_card_bytes_unchanged` guards). No dependency change (no
  `cargo vendor`). No `.github/` or CI change.
- **Flag changes:** `create --addendum-to`, `--supersedes`, `--replace`,
  `--card`, `--no-other-addenda`; `--card` on `decode`, `verify`,
  `member`, `address`, `current` and `child`; `--kits-updated` on
  `member` and `address`; the verb `mr procedure`; `--room`'s help (AT19)
  on `create` and `upgrade`. The toolkit manual's `mr` chapter changes in
  lockstep (Build impact (17); step 12).
- **Toolchain (papercut, `/scratch/code/papercuts.md` 2026-10-01,
  2026-10-08):** on 13764k `/usr/bin/cargo` (Arch) precedes rustup and
  ignores `rust-toolchain.toml` (1.85.0). Every cargo command runs in a
  shell that first ran

  ```sh
  export PATH=$HOME/.rustup/toolchains/1.85.0-x86_64-unknown-linux-gnu/bin:$HOME/.cargo/bin:$PATH
  ```

  and `cargo clippy --version` must print `clippy 0.1.85 (4d91de4e48
  2025-02-17)`; any other version: stop and ask.
- **Tools for the "run under mk" legs:** `mk` 0.13.0 at
  `/scratch/cache/ci-tools/bin/mk` (or `MR_TEST_MK_BIN`), reached through
  `crate::jf8_pr64::tool_bin`; every local gate run of this plan sets
  `MR_REQUIRE_TOOLS=1`, so a missing tool fails instead of skipping.

## 2. The items and where each is built

The GREEN steps (§5) are, in order: **W** the wire (step 2), **C** the
chain in mr-codec (step 3), **A** `create --addendum-to` (step 4), **S**
`create --supersedes` (step 5), **H** the hot seat on a successor (step
6), **V** the reading verbs (step 7), **X** seating in a chain run (step
8), **K** kit notes (step 9), **P** `mr procedure`, help and the guards
(step 10); then **B** bookkeeping and the phase-close gate (step 11),
**T** the toolkit (step 12), the draft PRs and the hand-off (step 13).
Each FOLLOWUPS line is closed by the GREEN commit after which every row it
names passes (the later of the latest §4.3 home of its rows and the step
that builds the last part it names (`FOLD_J_PAGES` and the pages: P), or
the last step named when it names neither; plan review r1 s11-13 I-1, r2
s11-13 I-1); step 11's edits write that commit's hash into it.

| Item | What | Built in | Closing GREEN |
|---|---|---|---|
| **(1)** | header link fields (`Header::link`, `CardLink`), shape 0's mapping and m on an addendum, canonical rules 1, 2, 4, 5, 9, the eight decode texts, the floor flag alone reserved, the `header.rs:436` comment; `scripts/fold-j1-identity.py` | R (skeleton, script, rows), W | W |
| **(2)** | `chain.rs`: `Chain::read`, `warnings`, links, groups, live and retired, AT7 and a forked chain, AT74, the chain-wide checks, the room, the next free slot | R (skeleton), C | X |
| **(3)** | the stub check across a chain and AT10 (codec in C; the verbs in X) | C, X | X |
| **(4)** | `--card` on `decode`, `verify`, `member`, `address`, `current`, `child --check` (`ChainArgs`); AT1, AT2, AT6; each verb's refuse-or-warn policy | V | V |
| **(5)** | `--kits-updated` on `member` and `address` (AT3, its usage text, the `--for-spend` conflict) | V | X |
| **(6)** | `decode`'s link line, AT8, AT9 | C (report), V | V |
| **(7)** | `verify`: AT11, AT12, seating in a chain run | X | X |
| **(8)** | `export`: live, retired, carried lines, AT13, AT75, inactive imports; the `export.rs:751` and `network.rs:136` comments | V | X |
| **(9)** | `current`'s later-card line | V | V |
| **(10)** | `create --addendum-to`, `--card`, `--no-other-addenda` (`create/chainrun.rs`) and its refusals, letters, kit sheets, AT4, AT5, the order of an addition | A | X |
| **(11)** | `create --supersedes`, `--replace`: both kinds, AT76, AT77, AT88, AT89, rounds, no-key texts, the order of a successor, AT14, AT8, AT9 | S | X |
| **(12)** | the hot seat on a successor (`create/hotrun.rs`), AT80 to AT85, the hot-parent no-letter form, AT77's hot forms, `chain::hot_flags`, `chain::source_line` | H | H |
| **(13)** | kit notes: AT1/AT2, AT53, AT54; AT5 in co-signer notes; golden kit outputs re-pinned | K | K |
| **(14)** | `mr procedure`, `FOLD_J_PAGES`, `mr --help`'s pages, the name rule, the unknown-name text | P | P |
| **(15)** | `--room`'s help AT19 (`create.rs:77`, `upgrade.rs:36`), the `create.rs:2322` comment | P | P |
| **(16)** | `create/policy.rs:283`'s slot-table line | P | P |
| **(17)** | the toolkit manual's `mr` chapter in lockstep | T (step 12) | (toolkit PR) |
| **(18)** | every golden output a room > 0 card changes, re-pinned by name; the two guard rows | R (capture), K, P | P |
| **(19)** | the kit sheets' "if this kit is new to this set" part, the chain-key lines, a successor's new hot child's ms1 plate | A, S, H | X |
| **(20)** | AT4's KIT_SEEDS and HOT_RECORD clauses, a chunked card as one quoted value, AT53's MR1_CARD and THEIR_SEEDS glosses | A, K, P | P |
| **(21)** | `--seat-check` in a chain run of `verify`, `member`, `address` | X | K |
| **(22)** | an addendum's seat-check wallet half over the seats its shapes use | A (codec part), X | X |
| **(23)** | the Pubkeys TLV on later cards | A, S | X |
| **(24)** | an addendum's m = 1 + its highest mapped card seat; m > 16 refused only under seat = letter | W | W |
| **(25)** | `--compromised` on a `--supersedes` run naming the `--supersedes` card or a `--card` | H | H |
| **(26)** | a positional template and `--template-preset` with `--supersedes` refused after parsing | S | S |
| **(27)** | the kept-hot-child warning | H | H |
| **(28)** | the successor's kind read from its rounds (`chain::report`), in `decode`, `export`, `create --supersedes` | C, S, V | V |
| **(29)** | a seat's round on a card without the path convention, read from its origin path | S | S |
| **(30)** | AT5's keys, its omissions, its passphrase and hot clauses | A | X |
| **(31)** | a Pubkeys-keyed seat takes the entry as its key; a differing key refused | A, S | X |
| **(32)** | AT12's seat lines in card order, replaced lines after still-live ones, identical lines once | X | X |
| **(33)** | AT12's replaced lines per retired card that uses the seat | X | X |
| **(34)** | an addendum's unused parent seats: the fingerprint rule and AT11/AT12 pointers | X | X |
| **(35)** | the addendum kit check line (K); a `--seat-check` value confirming only seats its wallet half hashes (X) | K, X | K |
| **(36)** | the X-2 rule: an addendum's unused parent seats need no key, everywhere | X | K |
| **(37)** | AT53's THEIR_KIT_MK1_PLATES gloss as decided (D1), the co-signer page's copy | K, P | P |
| **O-2** | rows `fj1_gate_missing_refused`, `fj1_gate_wrong_value_refused` rewritten | R (TRACE) | X |
| **r4 I-2** | fixture commands carrying `--hot-cold-seed`, NP for N0, the rerun's role | R (TRACE) | V |
| **r4 I-3** | `fj1_chain_not_linked_first_card`'s two runs | R (TRACE) | V |
| **r4 I-4** | the Z-plate controls of two stub rows | R (TRACE) | X |
| **r5 I-4** | `fj1_kit_room_line_at53_at54`'s sealed heir | R (TRACE) | K |
| **X2R O-4** | the new row `fj1_kit_at53_sheet_values_confirm_without_fingerprints` | R (TRACE) | P |

The command check that every item maps to a step (run by the author;
step 0 runs it again):

```sh
python3 - <<'PY'
import re
plan = open("design/PLAN_build_fold-j1.md").read()
table = plan[plan.index("| Item | What |"):]
table = table[: table.index("\n\n")]
items = re.findall(r"^\| \*\*\((\d+)\)\*\* \|", table, re.M)
print(len(items), sorted(set(map(int, items))) == list(range(1, 38)))
PY
```

Expected: `37 True`.

## 3. Decisions and open questions

### 3.1 Decisions this plan made

1. **D1: `mr-fold-j1-r6-at53-hot-record` is decided: the reviewer's fix
   text is adopted as written** (FOLLOWUPS, review r6 I-1). AT53's record
   clause, in the kit notes and on the "For a co-signer" page, now reads
   "the `[fingerprint/path]xpub` record of each of your seats that a shape
   of the new card uses, at that seat's path on the new card (the \"seat
   @<i> (letter <L>): origin path\" line of that kit sheet): your signer's
   for a seat your seed fills, and the hot device's for the hot seat (one
   quoted value each)". This PR's first commit changed the spec (the gloss,
   the page copy, Build impact (37)), FOLLOWUPS (37) and the entry's
   disposition, and TRACE `fj1_kit_at53_record_where_sheet_gives_no_value`
   (quote, "contains" text, the fix's HN1 run). **Measured, not argued**
   (a one-card analogue at HN on `53113fef`, now a guard leg of the same
   row): Alice's `mr verify <HN> --seeds "<B words>" "<D words>" --keys
   "<B0r0>" "<D1r0>" "<X0rec>"` exits 0 with "seat @2: confirmed by record
   3"; with seed B's own record at the hot path, m/270028'/1'/2', in
   `"<X0rec>"`'s place it exits 1 with "mr: seat @2: seed 1 derives its key,
   but its master fingerprint is 8d8cd58a, not the 4dd82b15 declared for
   it: the fingerprint was mistyped; … re-mint the card and plates …".
   So the pre-fix text, followed literally in a hot kit, not only fails: it
   tells the holder to re-mint the card. The fix sends them to the hot
   device's record, which passes. Nothing measured contradicts the fix
   text; it also closes deferred minor r6 M-1 (the pointer to the
   origin-path line). Step 10's P-D1 prints the pointer's `@<i>` and `<L>`
   as written (`mr` cannot fill them for "each of your seats").
2. **D2: the plan's granularity** (open question Q2 asks Brian to confirm
   it): steps W, C, K and P, every codec row, the guard and procedure rows,
   the fixtures and every text are complete edit blocks, compiled and run
   by this plan's author; steps A, S, H, V and X give their small changes
   as edit blocks and their function bodies in prose, with exact names,
   signatures, order, texts and rows; the implementer writes the CLI rows
   of `fj1_read`, `fj1_gate`, `fj1_add`, `fj1_succ`, `fj1_hot` and
   `fj1_kits` from TRACE as §4 says.
3. **D3: one RED commit, then nine GREEN commits** in the order W, C, A, S,
   H, V, X, K, P (each needs the one before it: the wire, then the chain
   that reads it, then the `create` runs that make the fixtures every
   verb row needs, then the verbs, then seating, kits and pages), each
   with its home rows (§4.2), then the close commit.
4. **D4: test files** (closes deferred minor r1 M-5): TRACE's files, with
   every codec row in `fj1_wire.rs` or `fj1_chain.rs` and every CLI row of
   the `fj1_chain_*` family in `fj1_read.rs`; two more files for the rows
   TRACE gave none, `fj1_proc.rs` (procedure, help, slot-table and flag
   rows) and `fj1_guard.rs` (the two guard rows); the codec helper dir
   `fj1_codec/` (`mod.rs`, `hand.rs`; `hand.rs` is shared with the CLI
   fixtures by `#[path]`).
5. **D5: TRACE's count row FJ1** and its paragraph (closes deferred minor
   r1 M-6), written by step 1.6's script.
6. **D6: no J2 or J3 item is planned.** The J3 spec PR left
   `fi_help_prints_the_thirteen_procedures_word_for_word` and
   `fh_1_help_prints_the_procedure_word_for_word` `#[ignore]`d, owed to
   the J3 build (FOLLOWUPS `mr-fold-j3-build`); step 10 extends both to
   the three pages (edits P13, P14) and leaves them ignored with their J3
   reason, and its own row `fj1_proc_help_appends_pages` checks the pages
   now (step 10, P-D2). `--root-letters`, `--root-first-card`, AT17's way
   out, AT18 whole and every other J2/J3 text stay unbuilt.
7. **D7: `--supersedes` leaves `REMOVED_FLAGS`** (`common.rs:2108`): the
   spec defines it. `m13a_create_removed_flags_rejected` drops its
   `--supersedes` case and TRACE's row of that name drops `--supersedes`
   from its list (edits R24, R25; S1).
8. **D8: `tests/synopses.txt` and `flag_coverage.rs` are unchanged**, as
   fold I left them (its `--shapes`, `--room`, `mr root` and `mr child`
   are not in them either): the J1 flag rows are TRACE's `fj1_*_flag_*`
   rows, which `flag_coverage`'s `m<N>_<verb>_flag_<flag>` pattern does not
   read.
9. **D9: fixture conventions** (TRACE leaves them open): a seed that fills
   no seat of its fixture is `own_seed(L, 31, "")` (`fj1_common::NO_SEAT`);
   every `create` gets `"Alice's phone\n"` on stdin (the hot device's
   label); `hot_children()` asserts X0, X1 and Y0 differ from every
   fixture seed.
10. **D10: the `mk` legs** of "run under mk" rows go through
    `jf8_pr64::tool_bin` (skipped where the tool is absent, as
    `jf8_b_advice.rs` does today); every local gate run of this plan sets
    `MR_REQUIRE_TOOLS=1`, so none skips there. CI has no `mk`: CI runs
    those legs skipped (§7).
11. **D11: one home for every printed text**: `mr_codec::chain_text`
    (pure functions and constants, each citing its spec line); the eight
    decode texts are `Error` variants (Build impact (1)).
12. **D12: every new `Failure::usage` site** (steps A, S, V) is added to
    `m12_fold_usage_error_closed_list`'s closed list (`m12_fold_e45.rs:120`)
    in the same commit, as that test requires.
13. **D13: steps' own decisions within the spec** are listed under each
    step's "Author choices" and "Decisions" (step 2-3's tie-breaks, step
    4-5's D-AS1 to D-AS12, step 6's, step 7-8's print positions, step
    9-10's K-D1, K-C1, P-D1 to P-D3, P-C1 to P-C6). Each is either forced
    by the spec's text or a placement the spec leaves free; none changes
    what a row pins.

### 3.2 Open questions for Brian (`J1-PLAN-OPEN`)

The build does not start until every question below is answered; the
plan fold that records an answer writes the line `<!-- J1-PLAN-OPEN Qn
ANSWERED: <option> -->` under the question and applies its consequence
(step 0 counts those lines). Q1 is the FOLLOWUPS must-decide the plan may
not decide; the others are choices beyond the spec's text, or row-text
defects, that the steps found.

### J1-PLAN-OPEN Q1: an addendum's parent hot seat (FOLLOWUPS `mr-fold-j1-addendum-hot-parent-seat`)

<!-- J1-PLAN-OPEN Q1 -->
<!-- J1-PLAN-OPEN Q1 ANSWERED: A -->

**The question** (the FOLLOWUPS entry, verbatim in substance): §5d's
bullets *Its unused parent seats* and *Its unused parent seats need no
key* never say whether an addendum's parent **hot** seat (found only
through the bundle entry, §5c) can be an unused parent seat, and, if it
can, whether AT4's `"HOT_RECORD"` clause then prints. The entry says:
stop and ask the owner; do not choose. This plan does not choose.

**Facts the options rest on** (spec text, not choices):
- On an addendum the hot seat is always a parent seat no shape of the
  addendum uses: chain-wide check 4 ("the hot seat in exactly one shape"
  over the chain) refuses any addendum shape that uses it, and `create
  --addendum-to` runs the chain-wide checks with the new card in the chain
  (§5d *What `create` checks*, step 10).
- An addendum carries no bundle list (J1 Q4 A; canonical rule 1), so its
  own bytes hold no hot entry; its seat map repeats the parent's letters,
  the hot seat's being the child's letter (`<X0>` on an addendum of HN).
- AT4 prints `"HOT_RECORD"` and its clause "only when shape <k> uses the
  hot seat", which no addendum shape does.
- No J1 row reaches the case today except AH (`fj1_add_at4_chunked_card_runs`),
  whose Alice run gives no key at @2 and needs none under every option
  below.

**Options** (each needs the new row below, in `fj1_add.rs`, homed at step
X, on fixture AH with HN given, Alice's kit; `<idAH>` values from AH's
kit sheet for Alice):

- **A (recommended): the hot seat is an unused parent seat like any
  other.** Nothing requires a key there; the per-seat report gives it the
  unused-parent-seat line; a seed fills it only by its letter (the hot
  child's own ms1 plate, `<X0 ms1>`), confirmed by the fingerprint the
  parent declares for it when the parent is given; the hot parent's words
  do not fill it on the addendum (no bundle entry there); a record or
  plate fills it by path as on any card; AT4 never prints `"HOT_RECORD"`
  on an addendum. Code: nothing beyond step X's unused-parent-seat rules.
  Row `fj1_add_hot_parent_seat_unused`: `mr verify <AH's strings> --card
  <HN's strings> --network testnet --seeds "<B words>" "<D words>" --keys
  <G's @3 plate of AH> <Alice's AH values>`: exit 0; stdout holds "seat @1
  (letter D): sits in no shape of this card" and "seat @2: in no shape of
  this card, which needs no key there; check this seat's seed or plate
  with a card that uses it", and no line beginning "seat @2 (letter";
  the same with `"<X0 ms1>"` added to `--seeds`: exit 0, stdout holds
  "seat @2 (letter <X0>): sits in no shape of this card" and "seat @2:
  confirmed by the Fingerprints TLV"; AH's AT4 contains no "HOT_RECORD".
- **B: the hot parent fills it through the live base card's hot entry**
  when that card is given (reading "the chain's bundle list … is the live
  base card's" as reaching seating). As A, but seed B with HN given fills
  AH's @2 through HN's entry and is confirmed. Code: step X passes the
  given live base card's hot entry into the addendum's seating
  (`SeatingCard` gains it). Row: as A's, but the first run prints "seat
  @2 (letter <X0>): sits in no shape of this card" and "seat @2: confirmed
  by the Fingerprints TLV" without `<X0 ms1>`; without `--card <HN's
  strings>` it prints A's lines.
- **C: the hot seat is left out of an addendum's seating**: nothing fills
  it (a plate or record at its path is set aside as "no seat of this
  card"), and the per-seat report prints no line for it. This contradicts
  *Its unused parent seats need no key*'s "gives it, whether or not an
  input fills it", so it needs a spec text change (a J1 spec PR). Row: the
  first run prints no line containing "seat @2"; with `"<X0rec>"` in
  `--keys`, stderr holds "no seat of this card" for it.

Under every option AT4's `"HOT_RECORD"` clause does not print on an
addendum (no addendum shape uses the hot seat). **Recommendation: A**,
the literal reading: it adds no mechanism, nothing requires a key there
(the X-2 ruling), and a kit that holds the hot child's ms1 plate can
still confirm it. Brian's answer (2026-10-15): **A**. Step 0's count of answered
questions (17, §5 step 0) gates the build; step 1.3 applies this row's
edit as letter `U` (§8.5), the option A row.

### J1-PLAN-OPEN Q2: the plan's granularity

<!-- J1-PLAN-OPEN Q2 -->
<!-- J1-PLAN-OPEN Q2 ANSWERED: A -->

Batch 1's plan carried every changed line of code as an edit block, so
the implementer never edited a file by hand. J1 is about thirty times
batch 1 (37 Build impact items, 188 TRACE rows, a new module of chain
logic, two new `create` runs and seating changes across five verbs). This
plan carries as edit blocks everything it can state exactly and check by
machine: the codec skeleton (types, fields, signatures), every printed
text (`chain_text.rs` and the eight decode `Error` variants), the CLI
flags and their help, the fixtures module, the identity script, every
TRACE, FOLLOWUPS and toolkit-manual change, comments and constants. It
specifies function bodies and test bodies in prose: exact names and
signatures, the decided behaviour and order with every edge case, the
texts by name, and the rows that pin each behaviour; the implementer
writes the bodies test-first against those rows.

- **A (recommended, as written):** the above. Every observable behaviour
  is decided in the plan or the spec; what is left is code structure
  inside named functions, which the rows pin.
- **B:** every line of code and test as an edit block (estimated 15,000
  lines of Rust in the plan): the plan becomes the build, written without
  a compiler's feedback loop across steps, and unreviewable in one round.
- **C:** split J1 into three plan-and-build rounds (W+C; A+S+H; V+X+K+P),
  each planned with full edit blocks against the previous round's built
  code: about three times the review rounds and calendar time of A.

**Recommendation: A.** If the review finds a step where A leaves a
behaviour to the implementer, that step's text gets the missing
decision (a plan fold), not B.

#### From Steps 2 and 3 (W, C)

<!-- J1-PLAN-OPEN Q10 -->
<!-- J1-PLAN-OPEN Q10 ANSWERED: A -->

- **Q10 (row-text defect in a row of step X, `fj1_add_member_chain_formula`).**
  The row pins "member (0, 0) at chain 4, (1, 0) at chain 40 (S_total 18,
  σ 2); N's shape 1 (1, 0) at chain 38 … the receive address 0 of each …
  equals `mr address`'s". A's and N's shapes have no epoch axis (no
  `after()`, no delta), so epoch 1 is not a member: measured on the W
  build, `Evaluator::member(1, 0)` refuses "epoch 1 does not exist: this
  card has no epoch axis, so only epoch 0 exists (spec §5)", and `mr
  address --epoch 1` refuses with it. Options: **A** the row checks (1, 0)
  on the chain layout only (`chain_layout()` gives (18, 2): 2·(18·1 + 2) =
  40, as the identity row here does) and compares addresses at (0, 0)
  only; **B** give A, N an epoch axis (changes every fixture's bytes and
  most rows). Recommend A (the row's chain values are right; only its
  address leg is unrunnable).
<!-- J1-PLAN-OPEN Q11 -->
<!-- J1-PLAN-OPEN Q11 ANSWERED: A -->

- **Q11 (chain-wide check 2's count).** The spec does not define "card
  seats" of a chain. Max m over the live chain can never exceed 32 (each
  card's m is ≤ 32), so TRACE's "33 card seats" case is unbuildable under
  that reading. Options: **A** the live base card's m + Σ n_new of its live
  addenda (equal to the highest seat + 1 on any chain `mr` makes; counts
  overlapping addenda's seats twice, so it fires before check 3 on two
  addenda each adding the top seats); **B** the max m (check 2 never fires;
  the row cannot be built). Recommend A (built, `wide_check_cases`).
<!-- J1-PLAN-OPEN Q12 -->
<!-- J1-PLAN-OPEN Q12 ANSWERED: as stated -->

- **Q12 (check 7's purpose number).** Version 0 decodes only purpose
  number 270028, so no card can repeat it differently; TRACE lists it among
  the hand-built cases. Recommend: the row pins that form through
  `chain_text::repeats` (done in `fj1_chain_wide_checks_texts`), and the
  check stays in the code for a later version.

#### From Steps 4 and 5 (A, S)

<!-- J1-PLAN-OPEN Q3 -->
<!-- J1-PLAN-OPEN Q3 ANSWERED: A (fixture NT; owner ruling 2026-10-15: an addendum's horizon is its set's, and the no-epoch-axis refusal does not apply to an addendum) -->

- **Q3 (row text; rows `fj1_add_horizon_and_s_total`, `fj1_succ_room_takes_fields`).** "N made with `--horizon 20`" cannot be made: N's shapes have no epoch axis, and today's `create` refuses it (measured at `53113fef`: exit 1, "mr: `--horizon`: this card has no epoch axis, so no e_hi to move (§3)"; `create.rs:2261-2265`). Options: **A** (recommended) a fixture NH: N's command with N.shapes's block 0 given `epochs`, `delta-blocks 52560` and `anchor-height 1000000` (measured: with `--horizon 20 --bundle-account B:84:0` it exits 0 and prints "horizon: 20 years: …"), and both rows read "NH" for "N made with `--horizon 20`" (A's and R's commands then `--addendum-to NH`/`--supersedes NH`, R's `<file>` NH's blocks); **B** drop the horizon halves of both rows (the spec's horizon rules for later cards would then be untested). Either way a TRACE edit in step R.

  **Answer (owner, 2026-10-15): A, the fixture named NT** (NH is step
  K's helper fixture, K-C2), **and an addendum's horizon is set-wide**
  (owner ruling 3): an addendum always carries a copy of its parent's
  horizon (absent exactly when the parent's is), whether or not its own
  shapes have an epoch axis, so the per-card no-epoch-axis refusal (spec
  §3 *Horizon*; `card::check_header_flags`; `create.rs:2262`) does not
  apply to an addendum. Chain check 7 (equality) is unchanged; a first
  card keeps today's refusal (a horizon on an epoch-less first card was
  not chosen). This PR's spec commit writes the rule (§3 *Horizon*, the
  decode order, §5d's seat-map bullet and *An addendum's horizon and
  S_total*); edit A13 builds it in `check_header_flags`, A-4 item 10 in
  `create`. Fixture NT is edit R10; the rows are edits R37 and R38, A's
  block unchanged (no epoch axis). No must-decide is filed for it (an
  architect's proposed `mr-fold-j1-addendum-horizon-epoch-axis` is
  decided by this ruling).
<!-- J1-PLAN-OPEN Q4 -->
<!-- J1-PLAN-OPEN Q4 ANSWERED: A, extended (step K, K.5) -->

- **Q4 (kit notes' re-mint lines on a later card).** Today's kit notes print a re-mint note (`kits.rs` *re-mint*, `create::remint_inputs` `create.rs:4325`) naming `create`'s inputs; on an addendum or successor it names no `--addendum-to`/`--supersedes`/`--card`/`--replace`/`--no-other-addenda`, so the note re-mints a first card, and its "the same inputs give the same card" is false. The spec says nothing. Options: **A** (recommended) append the chain flags to the note's inputs, as given (`--addendum-to` or `--supersedes` with the card's strings, each `--card`, each `--replace`, `--no-other-addenda`), which re-mints the same card; **B** print no re-mint note on a later card, and a line "this card was made by `create --addendum-to`/`--supersedes`: re-mint it from the same command with every card it was given"; **C** leave it (a wrong re-mint note). Section K or the lead owns the kit-note text; it touches the golden rows of no first card.
<!-- J1-PLAN-OPEN Q5 -->
<!-- J1-PLAN-OPEN Q5 ANSWERED: B (exit 1) -->

- **Q5 (a `--keys` value at an addendum's unused parent seat).** The spec says `create --addendum-to` "takes a key for every seat its shapes use" but not what a key given for a parent seat no shape uses does. Options: **A** (recommended) read and check it as any seat's (path at the parent's round, letter), let it confirm the seat's letter, and write nothing for it (no shape uses it); **B** refuse it, usage, with a new text ("`--keys @<i>=`: seat @<i> is in no shape of this addendum, which takes no key there"). No TRACE row gives one.

#### From Step 6 (H)

<!-- J1-PLAN-OPEN Q6 -->
<!-- J1-PLAN-OPEN Q6 ANSWERED: C (owner ruling 2026-10-15, plan review r1 edits-r I-1; was B) -->

**Q6. AT80's seatless form when no letter is fresh** (FOLLOWUPS
`mr-fold-j1-spec-r1-deferred-minors` r1 M-2). The form ends with AT16's
list form on its own line; with no `--hot-child` and every letter used the
list is empty, which the spec does not render. (A) print AT16's list form
as written, "free letters: . Choose word 1 from a free letter's words, and
dice or pills for the rest"; (B) on that line print AT17's first sentence
with <what> "the hot seat's new parent seed" in place of the empty list;
(C) refuse with AT17's hot form alone, in place of AT80. No row reaches it.
Recommendation **B** (the H-K half of AT80 stays true; the second line says
why no new parent can be made, as *When no letter is fresh* does).

**Answer: C** (owner ruling 2026-10-15, on plan review r1 edits-r I-1; it
replaces the earlier answer B). B's premise is false: with every letter
named by the chain's cards, the child search counts every one of them as
taken (spec §5d L20774-20776, step H's H5b), so no child of <P> at any
index can take a letter, and AT80's H-K half ("give `--hot-child E:24`,
with seed E in `--seeds`") fails as printed. The run refuses with AT17's
first sentence alone, <what> "the hot seat's new child" (a new
`NoLetterFor::HotChild`), in place of AT80; row
`fj1_hot_at80_seatless_no_free_letter` (edit R52) pins it.

Plan review r1 STOP 3 extends the refusal (step H item 4b) to every
`--replace @<h>` run whose AT16 list would be empty: a parent kept at a
seat (AT80 H-K's remedy reaches the child search, which then refuses), a
source given (the search's or the record route's refusal), and the run's
own `--seeds`/`--word1` taking the last fresh letter (review r1 O2).
`<list>` is then the letters the cards given name. The spec's *When no
letter is fresh* gains the form (a plan-owned edit); rows
`fj1_hot_at80_seatless_no_free_letter` (its source leg) and
`fj1_hot_at17_new_child_seated_parent` (edit R58) pin it.

<!-- J1-PLAN-OPEN Q7 -->
<!-- J1-PLAN-OPEN Q7 ANSWERED: C -->

**Q7. A hot parent filling two seats** (`--same-seed`; r1 M-16). `@<p>` is
"the seat `<P>` fills on the predecessor", undefined when it fills two, and
so is the parent's fate when one of them is seed-replaced. (A) `@<p>` = the
lowest seat `<P>` fills; replaced iff that seat is seed-replaced; (B)
replaced only when every seat `<P>` fills is seed-replaced, `@<p>` the lowest
of them; (C) replaced when any seat `<P>` fills is seed-replaced, `@<p>` the
lowest seed-replaced one (AT83 and H-S name it). No row reaches it.
Recommendation **C**: it never keeps or re-derives a child of a seed any
seat of this run replaced (AT83's reason), at the cost of a new parent the
owner may not have meant.

<!-- J1-PLAN-OPEN Q8 -->
<!-- J1-PLAN-OPEN Q8 ANSWERED: A (refused; owner ruling 2026-10-15: its unrunnable `--sibling-keys` remedy is replaced in J1, step H's H2b) -->

**Q8. Confirming the kept child's card** (`SameChild`, H2). The kept child
runs today's `--hot-on` checks, which confirm the named card's hot child
through a seat of `<P>`'s letter whose key or declared fingerprint is the
seed's, or through the hot seat's own declared fingerprint or key against
the derived child (`history::confirm`, `history.rs:447-494`). Every card
`create` makes declares the hot seat's fingerprint, so HS confirms
(measured by both architects: `confirm(E, HS) = Confirmed`). Only a
predecessor without the Fingerprints TLV and without a Pubkeys key at the
hot seat is `Unconfirmed` (measured: HS made with `--no-fingerprints`),
and today's refusal there, "cannot confirm the hot child of set …: pass
its `--sibling-keys`" (`Error::HotOnCannotConfirm`), names a remedy that
does not run: `--sibling-keys` binds only to a `--sibling`, and a
`--sibling` equal to the `--supersedes` card is dropped (A-4 item 5). (A)
refused, as the spec reads; (B) the `--supersedes` card counts as
confirmed for its own entry (a wrong seed of letter `<P>` would then pass
about 1 time in 16, when its child's letter matches by chance: 15 of 320
wrong seeds measured, `design/agent-reports/plan-fold-j1-architect-compare.md`).
The kept child of HS confirms under either (row
`fj1_hot_at81_then_room_keeps_child`'s Q8 leg, edit R55).

**Answer (owner, 2026-10-15): A**, and the refusal's remedy is fixed in
J1, not deferred: a kept child the predecessor cannot confirm is refused
with `chain_text::kept_child_unconfirmed` (step H, H2b), whose remedy is
the H-K run, "add `--replace @<h>` for a new child", with Q14's
`--sibling` sentence. It runs as printed against the J1 CLI: `--replace`
with `--room` is no clap conflict and meets no usage check (rows
`fj1_hot_at85_then_runs` and `fj1_hot_at85_child_below_a_retired_child`
run the same pair). Row `fj1_hot_room_keeps_unconfirmed_child_then_runs`
(fixture HSP, edit R11; row edit R53) runs the printed command. The
`--hot-record` form of the same refusal is Q17's (edit H11).

#### From Steps 7 and 8 (V, X)

<!-- J1-PLAN-OPEN Q9 -->
<!-- J1-PLAN-OPEN Q9 ANSWERED: A -->

**Q9. Two more row-text defects of O-2's class** (found by this
section; TRACE rows the spec, as frozen, makes false). Hand-outs
(`address`, `member` without `--for-spend`) refuse a plate that nothing
ties (spec §5c, today's untied refusal, `seat.rs:911`): (1)
`fj1_read_retired_handout_refused_then_runs`'s second run, `mr address S
--network testnet --card N --kits-updated <dS> … --keys B-plate C-plate
H-plate` (S is keyless; no seed, no value), pins exit 0 but is refused
"nothing on this card ties this key to this wallet" at @0, @1 and @2;
(2) `fj1_verify_seat_check_in_chain_run`'s `mr address S --card N …
--kits-updated <dS>` legs (Alice's kit: seed B, plates C, H, F): in (i)
@2's H-plate is untied, in (ii) and (iii) @1's and @2's are, so "the
same outcomes" (exit 0) fail.
- **A (recommended):** O-2's fix pattern, as R-step TRACE edits: (1) add
  `--seat-check <idS>:@0=sc:<s0> --seat-check <idS>:@1=sc:<s1>
  --seat-check <idS>:@2=sc:<s2>` to the second run (S's values as S's kit
  sheets print them); (2) in the address legs, add Alice's S values:
  `--seat-check <idS>:@2=sc:<s2>` in (i), and `--seat-check
  <idS>:@1=sc:<s1> --seat-check <idS>:@2=sc:<s2>` in (ii) and (iii); the
  `member … --for-spend` legs unchanged (`--for-spend` never refuses an
  untied seat). Rows touched: these two; no fixture change.
- **B:** give the address legs the seeds instead (`--seeds "<B words>"
  "<C words>" "<H words>"`), which changes what (ii)/(iii) check.
- **C:** leave the rows; the build stops at GREEN X.

**Framework additions this section asked for, and where the plan put them** (not questions): `Chain::live_bases_of` and `chain::report` are step 3's (built there); X1.1's `SeatingCard` chain fields and `shape0_seats` and X1.3's `render::seat_checks_used` are built in step 4 (its *From step 8* note), which needs them first; `CardShape::seats()` returning `shape0_mapping` is step 2's (built). The section's own words for them were: a `Chain` method listing the live base cards a retired card descends to (now `live_bases_of`), a codec function listing a successor's AT8 shapes (now `chain::report(cards, i)`'s `carried`), the seating fields X1.1 and X1.3 moved before step 4 (now built in step 4), and `CardShape::seats()` on an addendum (step 2).

#### From Step 9 (K)

None of step K's own (the page's quoting is step P's Q; see there).

#### From Step 10 (P)

<!-- J1-PLAN-OPEN Q13 -->
<!-- J1-PLAN-OPEN Q13 ANSWERED: A -->

**Q13. `--seeds THEIR_SEEDS` on the "For a co-signer" page: quoted or as
§5d writes it?** §7 *Input and output* (L26104-26111, *default*, E53
M-k): "A printed `--seeds` placeholder is also double-quoted … this spec's
command texts that show a bare `--seeds` placeholder for seed words are
printed so". AT53 in the kit notes is decided by that rule (K-D1: the GREEN
row `jf3_mk_printed_seed_placeholders_are_quoted` refuses an unquoted one in
`create`'s output, measured: it FAILS on the bare form). The page is also a
printed command text, but TRACE `fj1_proc_page_cosigner` says "exactly as
§5d gives them" (bare).
- **A (recommended)**: the page prints `--seeds "THEIR_SEEDS"`, as the kit
  note does (the generator and the test's `spec_page` each apply the one
  replacement; written so in P10 and E105). One printed form for one
  command; follows §7's rule; the toolkit manual's copy the same.
- **B**: the page prints §5d verbatim (bare). Drop the `.replace(…)` in
  P10 and in `spec_page`; the page and the kit note then differ.
Rows: `fj1_proc_page_cosigner`, `fj1_proc_help_appends_pages` (both
follow whichever the generator writes); the toolkit chapter's page copy.

### 3.3 Re-graded deferred minors (texts this plan touches)

RULES "Re-grade deferred minors": each open `mr-fold-j1-*` deferred minor
whose text this plan changes, or whose undecided cell a step decides.

| Minor | Text this plan touches | Grade now |
|---|---|---|
| r6 M-1 (the record clause has no pointer to the origin-path line) | AT53's gloss (D1) | **closed** by D1's text |
| r6 N-1 (a helper's AT53 keeps the record clause) | AT53's gloss | Nit (a helper has no seat; the clause yields nothing) |
| r6 N-2 (THEIR_KIT_MK1_PLATES now also carries records) | AT53's gloss | Nit |
| r1 M-4 (rule 1 vs rule 2 at bit 5) | step 2 decides rule 1 first, as `fj1_hdr_link_without_convention_refused` pins | Minor, decided |
| r1 M-5, r1 M-6 (TRACE files; no FJ1 count row) | D4, D5 | **closed** |
| r1 M-7, r1 M-11, r3 M-2, r3 M-4 (under-specified fixtures) | step 4-5's row table (D-AS11) | Minor, decided |
| r1 M-15 (an addendum's link on a forked chain) | step 3's tie-break (the first card given) | Minor, decided; fails closed |
| r1 M-2, M-14, M-16; r2 M-6, M-12 | step 6 (Q6, Q7 for M-2, M-16) | Minor |
| **r2 M-7** (AT85's "add `--replace @<h>`" omits H-K's `--sibling` sentence) | AT85 and AT84 take H-K's `--sibling` sentence (Q14 = A, with AT84; this PR's spec commit) | **Important by the likelihood test** (it does not fail closed: a holder who follows AT85's remedy without giving another set's card that holds a child of <P> can get a new hot child at an index that set already uses, silently): fixed by Q14 = A (AT85's two forms and AT84's first remedy end with H-K's sentence; rows `fj1_hot_at85_*`, `fj1_hot_at84_then_each_remedy`) |
| r2 M-1 (export's kind reader without the predecessor) | `chain::report` returns `None` when the `pred_digest` card is not given, so `export` prints no carried-shape line | **closed** as the minor proposed |
| r2 M-3 (order of two refusals on one kept key) | D-AS7: fingerprint first | Minor, decided |
| r2 M-11 (AT6 vs AT3 on a retired later card) | step 7: AT6 first | Minor, decided |
| r4 M-1 (AT3 against the hand-out's warnings) | step 7: chain checks, AT1/AT2, AT6, AT3, then the run, so AT3 refuses before any seating line | Minor, decided |
| r4 M-5, r1 M-13 second half (AT10 with `--accept-stub-mismatch`; AT10 in `export` and `member --for-spend`) | step 8 builds AT10 literally: it refuses in every verb that seats | Minor (fails closed, its remedy runs) |
| r4 M-8 ("N0" names two things) | edit R22 renames the no-fingerprints card NP in its row | Minor (the room-0 card and the stub keep the name) |
| r4 M-9 (AT53 with another set's card in the kit) | step 9 | **Important** (plan review r1 s9-10 I-7: §4's order of a move step (4) keeps the old set's card in every kit, so AT53's "every card in this kit as `--card`" includes a card the run refuses as not linked; an `upgrade` kit's md1 likewise): filed as spec must-decide `mr-fold-j1-at53-other-set-card` (owner ruling 2026-10-15); J1 builds AT53 as written |
| r1 M-9, r2 M-9 (AT84's, the no-convention text's, the carry-over-flags text's and Q6's `NO_REPLACE` `--room` fail as printed) | AT84 (rewritten by Q14); `no_path_convention` and `carry_over_flag` (plan review r2 front I-1); `NO_REPLACE` (plan review r3 front I-1) | **Important** (plan review r1 front I-3 and r2 front I-1: a printed remedy fails as printed, a clap error without a value, then `ROOM_WITHOUT_SHAPES`, and for the flags text a clap conflict of `--shapes` with the named flag): AT84 fixed in this PR's spec text (owner ruling 2026-10-15, R3): "or `--room 16 --shapes <file>` for a room successor (<file> every shape you keep, in card seats, keys at the new round's paths)"; `chain_text::at84`, row `fj1_hot_at84_then_each_remedy` (edit R51) and step H's leg (c) run it as printed. The no-convention, carry-over-flags and `NO_REPLACE` texts fixed in this PR's spec text (owner ruling 2026-10-15, R4; then the J1 build addendum, owner rulings 2026-10-15 U1 to U4, `design/PLAN_build_fold-j1-addendum.md`): "give `--room 16 --shapes <file>` in place of every shape or field flag given but `--horizon` (<file> every shape you keep, in card seats, keys at the new round's paths; 16 keeps the default room)", "drop it and every other shape or field flag given, or give `--room 16 --shapes <file>` in place of every one of them but `--horizon` for a room successor (a full move; <file> every shape you keep, in card seats, keys at the new round's paths; a room successor takes `--horizon`)" and "or `--room 16 --shapes <file>` for a room successor (a full move; <file> every shape you keep, in card seats, keys at the new round's paths)"; `chain_text::no_path_convention`, `chain_text::carry_over_flag`, `chain_text::NO_REPLACE`, rows `fj1_succ_no_path_convention_then_runs`, `fj1_succ_carry_over_shape_flags_usage` and `fj1_succ_no_replace_refused` run them as printed. AT74's "(`--supersedes … --room`)" stays Minor (an ellipsis shape, not a command) |
| §6 NOFP kit note on a later card (plan review r2 s9-10 I-2; not a deferred minor) | step 9 (K.4: `kc.fingerprints = fps_on` makes it print on every later card of a chain without the Fingerprints TLV) | **Important** (its remedy, a re-mint "with the right `--seat-map`", is a parser conflict on a later card in J1): filed as spec must-decide `mr-fold-j1-nofp-note-later-card` (owner ruling 2026-10-15, R5); J1 builds the note as written |
| r3 N-1 (plates undefined) | edits R33-R35 define the Z-plate | Nit |
| r5 M-3 (the "AT53 at Bob's NP kit" label) | not changed | (not re-graded) |

### 3.4 Q14: AT85's remedy and another set's children (re-graded r2 M-7)

<!-- J1-PLAN-OPEN Q14 -->
<!-- J1-PLAN-OPEN Q14 ANSWERED: A, with AT84 -->

AT85 ends "add `--replace @<h>` for a new child"; the run so made is an
H-K new child of <P>, whose source line elsewhere (AT80) adds "give every
card of another set that holds a child of <P> as `--sibling`: the new
child must sit above that set's children too". `create`'s child search
reads only the cards given (§5c), and the sibling question
(`--no-other-cards-on-these-paths`) is about origin paths, not about the
hot parent's children. A holder who follows AT85 literally on a parent
whose newest child is on another set's card, not given, can be given that
child's index again: the same hot key in two sets. It needs two
conditions (a hot parent shared with another set; that set's card not
given), and nothing refuses it.

- **A (recommended): a spec text change** (a one-paragraph J1 spec PR, or
  this plan's PR if Brian says so): AT85's two forms end "add `--replace
  @<h>` for a new child, and give every card of another set that holds a
  child of <P> as `--sibling`: the new child must sit above that set's
  children too" (H-K's sentence, verbatim); TRACE rows
  `fj1_hot_at85_then_runs`, `fj1_hot_at85_child_below_a_retired_child`,
  `fj1_hot_at85_compromised_forms` take the new ending; the kept-hot-child
  warning's "which then names the way to a new child" is then true of it.
- **B: keep AT85 as written** (Minor, as review r2 graded it): the
  exposure is the one every `--hot-child` run has when a sibling card is
  left out.

**Answer (owner, 2026-10-15): A, with AT84.** AT84's first remedy ("add
`--replace @<h>` for a new child …") leads to the same H-K run with the same
hole, so it takes the same sentence. This PR's spec commit changes AT85's
two forms and AT84; step 6 builds them (`chain_text::at84`, `at85_own`,
`at85_below`, each taking `<P>`; edit R42) and rows
`fj1_hot_at85_then_runs`, `fj1_hot_at85_child_below_a_retired_child`,
`fj1_hot_at85_compromised_forms` (edits R47 to R50) and
`fj1_hot_at84_then_each_remedy` (edit R51) take the new endings. The spec
change strands no TRACE quote (`trace-quote-check`: 0 new).

### 3.5 Q15: one scan range for a set with addenda (owner ruling 2026-10-15)

<!-- J1-PLAN-OPEN Q15 -->
<!-- J1-PLAN-OPEN Q15 ANSWERED: as ruled (one set-wide e_hi) -->

The spec gave e_hi per shape of one card and still read "In this version
a set has one card" (§7 *Recovery*), so a main card and an addendum with
different deltas had no scan range defined together
(`design/agent-reports/plan-fold-j1-delta-recon.md` §4). **Owner ruling
(2026-10-15):** for a set with addenda, the heir's default scan and every
owner guardrail use ONE set-wide e_hi, the largest e_k over every shape of
every card in the set (main card plus all addenda), each e_k capped as
today; recovery ranges still run per shape. This PR's spec commit writes
it (§7 *Recovery*, in place of "In this version a set has one card"; §6
*Members beyond the heir's default scan*; §3 *Shapes*' `export`
sentence). How it is built:

- **The set among the cards given.** A card's set is the card whose set
  id is S and every addendum whose `parent_set_id` is S, among the cards
  the run is given (`chain::set_key`: an addendum's `parent_set_id`, any
  other card's own set id). `mr` reads only the cards given, as the
  chain's room does (§5d *The room signal*); AT1 and AT2 already tell the
  holder to give every card of the set. A set with no addendum among the
  cards given keeps each shape's own e_hi, unchanged (first cards,
  successors, `upgrade`; row `fj1_first_card_outputs_gain_only_j1_lines`).
- **The codec (step A, edits A14 to A18).** An `Evaluator` carries its set
  peers (`Evaluator::with_set_peers`, `Evaluator::set_peers`);
  `guard::e_hi` is the largest of the shape's own e_hi and each peer's,
  capped at the shape's own last valid epoch, so a shape with no epoch
  axis stays at 0 and no shape's range passes its own last valid epoch.
  Every function that calls `guard::e_hi` on such an evaluator then reads
  the set-wide value with no other change: `guard::beyond_horizon_verdict`
  (through `handout::checks`: `member`, `address`), `current::answer`'s
  e_hi cap (`current::e_hi_less`), `handout::deadline_current_line`,
  `guard::sweep_cap`, `guard::min_delta_verdict`, and `create`'s
  `policy::scan_lines`, `policy::classic_repeat_warning`,
  `policy::signer_prints` and horizon lines. `chain::set_key`,
  `chain::set_shapes` and `chain::set_evaluator` give the peers.
- **`create --addendum-to` (step A, A-4 item 11).** The new card's
  evaluators take as peers every shape of the parent's set among the chain
  cards given and the new card's other shapes, before any guardrail runs.
- **The verbs (step V, V8).** `member`, `address`, `current` and `export`
  take each shape's evaluator from `chain::set_evaluator`.
- **Rows** (home X, file `fj1_read.rs`): `fj1_set_e_hi_export` (the heir's
  default scan) and `fj1_set_e_hi_owner_guardrails` (`address`'s
  beyond-horizon refusal, `current`'s answer, an addendum's `create`
  horizon line), each with the three cases the owner named: a main card
  of Δ = 1 year (NT, 52,560 blocks) with an addendum of Δ = 6 months (AQ,
  26,280 blocks); an addendum with an epoch axis (AE) on a main card
  without one (N); a plain-shape addendum (A on NT) on a horizon card
  (NT). Measured at `670373bc` on first cards with the same axes (the
  per-shape `guard::e_hi` at the fixture tip and at the tip less 180 days:
  NT's shape 0 23 and 23, NT's shape 1 0 and 0, AQ's shape 46 and 45, AE's
  shape 12 and 12; `mr address NT --epoch 24` refused "e_hi = 23 at the tip
  less 180 days (horizon 20 years)"; at epochs 24, 45, 46 and 47 with
  `--beyond-horizon` it exits 0, so no other guardrail refuses those
  members; `mr current NT --lead 30y` answers epoch 23 with "lead 20.6
  years: the most the heir's default scan covers", and with
  `--beyond-horizon` epoch 34). The set-wide values are their maxima: 46
  at the tip and 45 at the tip less 180 days for NT with AQ.
- **The parent's sweeps are not re-run.** A new addendum can raise the
  parent's set-wide e_hi past the epochs the parent's `create` swept (§6
  *How far `create` checks*), but an epoch past a card's cap is tested
  when `member` or `address` hands it out, by the same reorder and lock-up
  window tests (§6, "so no epoch is handed out untested"): the raised cap
  changes only when a problem is reported, so `create --addendum-to`
  re-runs nothing on the parent.

### 3.6 Questions the answers' fold raised (Q16, Q17; answered)

The fold that recorded Q1 to Q15 found two points that need a decision
beyond those answers. Brian answered both on 2026-10-15 (below); step 0
counts their markers with the others.

<!-- J1-PLAN-OPEN Q16 -->
<!-- J1-PLAN-OPEN Q16 ANSWERED: A1 and B3 (owner, 2026-10-15: a successor's horizon is its header's, and a successor, room or carry-over, carries it whatever its own shapes' epoch axis, as an addendum does; the no-epoch-axis refusal is a first card's only) -->

**Q16. The horizon of a successor** (found folding Q3). `create`'s
guardrails and printed lines read the horizon from `--horizon` only
(`create.rs:2249-2268`: `horizon_years` is 10 without it), while a
successor's header takes the predecessor's (step 5, S-2 item 4: "`horizon`
= `cards[0]`'s, a room successor's `--horizon` replacing it"; spec §5d).
So (a) a carry-over successor, or a room successor without `--horizon`, of
a card with a horizon runs its guardrails, scan lines and sweeps at 10
years while its card says the predecessor's (spec §3: the horizon is "the
card's horizon field when present"), and (b) a room successor without
`--horizon` whose new shapes have no epoch axis, of a card with a horizon,
writes a horizon that its own self-decode refuses
(`card::check_header_flags`, `Error::HorizonNoEpochAxis`, after
encoding): exit 1 with a decode text and no remedy. Q3's ruling exempts
addenda only; a successor is a base card. Options: for (a), **A1**
`horizon` = the header's (the predecessor's, or `--horizon`'s on a room
successor), as A-4 item 10 does for an addendum; **A2** leave it. For (b),
**B1** a clean refusal before encoding, naming the remedy (give a shape of
the `--shapes` file an epoch axis); **B2** such a room successor writes no
horizon; **B3** exempt successors as addenda (a spec change to §3).
**Recommendation: A1 and B1** (A1 is the spec's literal reading; B1 fails
closed with a remedy that runs, and keeps the base-card rule that Q3's
ruling kept for first cards).

**Answer (owner, 2026-10-15): A1 and B3**, on the principle, verbatim:
"The existence of a horizon should not constrain our shapes." (a) A1: a
successor's one `horizon` value is its header's: the predecessor's
(`cards[0]`'s), or a room successor's `--horizon` replacing it. Step S,
S-3 item 8, builds it, and every guardrail, `policy::scan_lines`, the
sweeps, the "horizon:" lines and S-3 item 4's header read it. (b) B3: a
successor, room or carry-over, carries that horizon whatever its own
shapes' epoch axis, exactly as an addendum does after Q3's ruling 3: a
room successor whose shapes have no epoch axis keeps the predecessor's
horizon, and `--horizon N` given to it is taken (today's range checks,
11 … 31), not refused. §3's per-card no-epoch-axis refusal applies to
first cards only. This PR's spec commit writes it (§3 *Horizon*, the
decode order, §5d *A room successor's card-wide fields*); edit A13
builds it in `card::check_header_flags` (a card with a link field is
exempt), and S-3 item 8 in `create` (today's no-epoch-axis arm runs only
when `chain` is `None`). No new text, no new row. Q15's set-wide e_hi is
unchanged; on a set where no shape has an epoch axis a horizon moves
nothing: `guard::e_hi` is 0 for a shape without an axis
(`guard.rs:2284-2286`), so the heir's default scan is epoch 0, as
today. Row `fj1_succ_room_takes_fields` (edit R38) pins the A1 legs
(NT's room successor with NT's blocks, with and without `--horizon 25`;
NT's carry-over), the B3 legs (RT, NT's room successor with N's blocks
and no `--horizon`: horizon 20, and the card decodes; the same with
`--horizon 25`: 25; RT's carry-over: 20, and it decodes), and a first
card's refusal, unchanged (N's command with `--horizon 20`: exit 1).
Expected values: the "0 … 23 (" and "0 … 29 (" lines were measured on
first cards with NT's blocks (`plan-fold-j1-q16-q17-compare.md` P3, the
Opus architect's probe), and the first card's refusal at this fold. The
"0 … 0 (" lines and the decode legs are derived from a first card with
N's blocks and both refusals lifted in a scratch build (this fold:
`--horizon 20` and `25` exit 0, header horizon `Some(20)` and `Some(25)`,
one "horizon:" line each, "horizon: 20 years: the heir's default scan
covers epochs 0 … 0 (2 descriptors, about 61 s)"; `mr decode` exit 0,
"horizon: 20 years"). No successor run was made (`--supersedes` is
unbuilt).

<!-- J1-PLAN-OPEN Q17 -->
<!-- J1-PLAN-OPEN Q17 ANSWERED: C (refused in check (d), before the predecessor's hot-seat path is asked of `--hot-key`; the text drops every record flag) -->

**Q17. The `--hot-record` form of Q8's refusal** (found folding Q8). A
room successor keeping its child through `--hot-record` (no seed `<P>`) on
a predecessor without the Fingerprints TLV meets `history::hot_on_plan`'s
`Parent::Record` arm, `card_holds` `None`: "cannot confirm the hot child of
set {id}: pass its `--sibling-keys` and the child's `--hot-key` at its hot
seat's path", whose `--sibling-keys` does not bind to the `--supersedes`
card (the same dead end Q8's ruling fixed for the seed form). H2b's text
does not fit as written: its remedy, `--replace @<h>` for a new child, does
not run with a `--hot-record` that names the kept child. Options: **A**
leave today's text (a refusal; its hint does not run); **B** H2b's text for
this arm too; **C** a record-form text: "… so a room successor cannot keep
that child: add `--replace @<h>` for a new child, give seed <P> with
`--seeds` in place of `--hot-record`, and give every card of another set
that holds a child of <P> as `--sibling`: …", with a row that runs it.
**Recommendation: C** (owner ruling 2 asks for a remedy that runs as
printed; C's does, B's does not).

**Answer (owner, 2026-10-15): C**, placed and worded so it runs: check (d)
of `hotrun::plan_from_record` asks `--hot-key` for the hot-seat path of
every `--hot-on` card without a fingerprint there, so on the kept card it
would refuse first with a text that says the card's key confirms the
child, which such a card does not hold. Edit H11 refuses in (d), for the
kept card only (`successor_keeps`) when it has no fingerprint and no key
at its hot seat, with `chain_text::kept_child_record_unconfirmed` (edit
R42). Its remedy is the Q8 remedy run with the record flags dropped
(`--hot-key`, `--hot-parent-passphrase` and `--hot-parent-fp` fail clap
without `--hot-record`). A kept card with a key at its hot seat is
confirmed by the record at its path as today. Row
`fj1_hot_room_keeps_unconfirmed_child_then_runs` (edit R53), a leg.

## 4. Tests: how each row is written, and where

### 4.1 One row, one test

Every row of TRACE section "Fold J, slice J1" (193 rows after step 1's
edits, plus Q1's row: §3.2) is one `#[test] fn <row name>()` in the file
§4.3 gives it, in that crate's `tests/`, and **no other** `#[test]` in
the `fj1_*` files: so `cargo nextest run --locked -E 'test(/(^|::)fj1_/)'`
runs exactly the J1 rows, and its count is checked against TRACE. A row's
test does what the row's Rule column says, in the order it says, and
nothing the row does not say:

- **Fixtures.** Cards come from `crate::fj1_common` (§5 step 1, edit
  R-fixtures): `n()`, `np()`, `x()`, `n1p()`, `hn()`, `hs()`, `a(&n)`,
  `ap(&np)`, `a2(&n, &a)`, `a2p(&np, &ap)`, `ax(&n)`, `s_(&n)`, `se(&n,
  &s)`, `sa(&n, &a)`, `r(&n)`, `s1p(&n1p)`, `hne(&hn)`, `hn1(&hn)`,
  `hn1e(&hn, &hn1)`, `ah(&hn)`, `nt()`, `aq(&nt)`, `ae(&n)`, `hsp()`; a
  row's own card (R2, R4, R5, SC, AK, UK,
  …) is made with `create`/`create_output` and the `*_args` builders,
  exactly as the row writes its command. Seeds are `seed(L, i)` for seat
  i (`NO_SEAT` for a seed that fills no seat), records `rec(L, i, r)` (=
  TRACE's `L<i>r<r>`), plates `<card>.plate(i)` (TRACE's B-plate = 
  `n.plate(0)`, C-plate `n.plate(1)`, F-plate `n.plate(2)`, H-plate
  `s.plate(2)`, G-plate `a.plate(3)`), kit values
  `<card>.seat_check_args("<kit>")`, `<dX>` `x.digest`, `<idX>` `x.set_id`,
  `<X ms1>` `ms1(&seed)`, X0/X1/Y0 `hot_children()`.
- **A card given to a flag** (`--card`, `--addendum-to`, `--supersedes`,
  `--sibling`) is one argument, `<card>.value()` (its strings joined by
  one space, as a shell's double quotes give it); a card given
  positionally is its strings, one argument each.
- **The tip** (`+ tip`, "H and T the tip") is `root_fixtures::tip_args("testnet")`.
- **Reading TRACE's verbs of comparison:**
  - "exit N": `fj1_common::exit(&o, N)`.
  - "exactly "T"" for a line: some line equals T (`has_line`); "stderr
    exactly "T"" or "stderr is exactly …": the whole stderr equals the
    text(s) given, one per line, and nothing else.
  - "holds "T"", "contains "T"": `holds(text, T)` (a substring);
    "no "T"" / "holds no": `lacks`.
  - "a line beginning "T"": some line starts with T.
  - "in this order": the lines' first positions are ascending.
  - "clap's conflict text": `clap_conflict(&o)` (exit 2 and stderr
    containing "cannot be used with"); "clap's text" for a missing
    argument: exit 2 and stderr containing "the following required
    arguments were not provided"; for a second positional: exit 2 and
    stderr containing "unexpected argument".
  - "mr: " opens every refusal line on stderr: a row's refusal text T is
    checked as the line "mr: T" unless the row prints the "mr: " itself.
  - A `<x>` in a row's text is filled from the fixtures before the
    comparison; the build may mask nothing.
- **Run what you print.** Where a row runs a command a `create` run
  printed (AT4, AT5, AT53, the check line, an `mk encode` line), the test
  takes the command from that run's stdout, fills its CAPITALS as the row
  says, splits it into arguments by POSIX shell quoting (a value in double
  quotes is one argument; `fj1_common::shell_words`, edit R-fixtures), and
  runs that, never a hand-written copy. An `mk encode` line is run under
  the `mk` tool where the row says "run under mk" (`tool_bin`; §1), and is
  otherwise turned into its plate with `plate_of`.
- **A row that cannot be written as its text says** (a fixture command
  that today's `create` refuses for a reason the row does not name, a
  value no output prints, two readings of a sentence): stop and ask; never
  adapt the row.

### 4.2 Where a row first passes

Each row has a **home step**: the GREEN step after which it first passes.
After step N's GREEN commit, every row homed at N or earlier passes; a row
homed later may already pass (that is not a failure). At RED (step 1)
every row fails except the rows §5 step 1 lists as passing at RED (the
guard rows and rows whose every check is an absence). A row homed at or
before the current step that fails only because something a later step
builds is missing: stop and ask (this plan homed it wrongly).

The filter of a step's rows, and of every row homed at or before it, is
printed by this command (it reads §4.3's table from the plan; `S` the step
letter):

```sh
python3 - "$S" <<'PY'
import re, sys
order = "WCASHVXKP"
s = sys.argv[1]
t = open("design/PLAN_build_fold-j1.md").read()
t = t[t.index("\n| Row | File | Home |\n|---") + 1:]
t = t[: t.index("\n\n")]
rows = re.findall(r"^\| `(fj1_[a-z0-9_]+)` \| `[a-z0-9_]+\.rs` \| ([A-Z]) \|", t, re.M)
own = [r for r, h in rows if h == s]
upto = [r for r, h in rows if order.index(h) <= order.index(s)]
f = lambda rs: "test(/(^|::)(" + "|".join(rs) + ")$/)"
print(len(own), len(upto))
print(f(own))
print(f(upto))
PY
```

It prints the two counts, then the step's filter, then the cumulative
filter; step N's block stores them as `$OWN` and `$UPTO`.

### 4.3 The row table

| Row | File | Home |
|---|---|---|
| `fj1_hdr_grammar_link_fields` | `fj1_wire.rs` | W |
| `fj1_first_card_bytes_unchanged` | `fj1_guard.rs` | W |
| `fj1_hdr_both_flags_refused` | `fj1_wire.rs` | W |
| `fj1_hdr_addendum_without_shape_table_refused` | `fj1_wire.rs` | W |
| `fj1_hdr_link_without_convention_refused` | `fj1_wire.rs` | W |
| `fj1_hdr_addendum_bundle_flag_refused` | `fj1_wire.rs` | W |
| `fj1_hdr_sigma_base_zero_refused` | `fj1_wire.rs` | W |
| `fj1_hdr_addendum_s_total_below_slots_refused` | `fj1_wire.rs` | W |
| `fj1_hdr_addendum_n_new_above_m_refused` | `fj1_wire.rs` | W |
| `fj1_hdr_floor_flag_still_refused` | `fj1_wire.rs` | W |
| `fj1_hdr_addendum_shape0_rules_4_and_9` | `fj1_wire.rs` | W |
| `fj1_hdr_addendum_rule_5_new_seats_only` | `fj1_wire.rs` | W |
| `fj1_hdr_addendum_m_from_shapes` | `fj1_wire.rs` | W |
| `fj1_hdr_addendum_m_is_highest_mapped_plus_one` | `fj1_wire.rs` | W |
| `fj1_id_link_fields_in_set_id_and_digest` | `fj1_wire.rs` | W |
| `fj1_id_addendum_shape0_display_id` | `fj1_wire.rs` | W |
| `fj1_hdr_identity_matches_independent_script` | `fj1_wire.rs` | W |
| `fj1_add_member_chain_formula` | `fj1_add.rs` | X |
| `fj1_chain_links_and_groups` | `fj1_chain.rs` | C |
| `fj1_chain_live_and_retired` | `fj1_chain.rs` | C |
| `fj1_chain_not_linked_first_card` | `fj1_read.rs` | V |
| `fj1_chain_not_linked_names_set_then_runs` | `fj1_read.rs` | V |
| `fj1_chain_two_successors_refused` | `fj1_read.rs` | V |
| `fj1_chain_two_successors_warned_in_recovery_verbs` | `fj1_read.rs` | V |
| `fj1_chain_forked_chain_reading` | `fj1_read.rs` | V |
| `fj1_chain_contiguity_gap_refused_then_runs` | `fj1_read.rs` | V |
| `fj1_chain_contiguity_overlap_refused` | `fj1_read.rs` | V |
| `fj1_chain_contiguity_warned_in_recovery_verbs` | `fj1_read.rs` | X |
| `fj1_chain_wide_checks_texts` | `fj1_chain.rs` | C |
| `fj1_chain_room_is_the_chains` | `fj1_read.rs` | V |
| `fj1_read_room_line_decode_verify` | `fj1_read.rs` | V |
| `fj1_read_room_line_handout_stderr` | `fj1_read.rs` | V |
| `fj1_read_room_line_addendum` | `fj1_read.rs` | V |
| `fj1_read_no_room_line_at_room_0` | `fj1_read.rs` | V |
| `fj1_read_retired_handout_refused_then_runs` | `fj1_read.rs` | V |
| `fj1_read_retired_for_spend_not_refused` | `fj1_read.rs` | V |
| `fj1_decode_link_line_successor` | `fj1_read.rs` | V |
| `fj1_decode_link_line_addendum` | `fj1_read.rs` | V |
| `fj1_decode_report_carried_and_swept` | `fj1_read.rs` | V |
| `fj1_decode_report_dropped_and_new` | `fj1_read.rs` | V |
| `fj1_decode_kind_from_rounds` | `fj1_read.rs` | V |
| `fj1_stub_plate_passes_across_chain` | `fj1_read.rs` | X |
| `fj1_stub_at10_then_runs` | `fj1_read.rs` | X |
| `fj1_stub_at10_card_not_parent` | `fj1_read.rs` | X |
| `fj1_stub_surplus_only_without_any_cards_stub` | `fj1_read.rs` | X |
| `fj1_child_check_chain_checks_first` | `fj1_read.rs` | V |
| `fj1_verify_at11_shapes` | `fj1_read.rs` | X |
| `fj1_verify_at11_addendum_parent_seats` | `fj1_read.rs` | X |
| `fj1_at11_unused_parent_seat_seed` | `fj1_read.rs` | X |
| `fj1_x2_unused_parent_seats_need_no_key` | `fj1_read.rs` | X |
| `fj1_verify_at11_none_without_keys` | `fj1_read.rs` | X |
| `fj1_verify_at12_link_line_either_order` | `fj1_read.rs` | X |
| `fj1_verify_at12_link_line_addendum` | `fj1_read.rs` | X |
| `fj1_verify_at12_still_live` | `fj1_read.rs` | X |
| `fj1_verify_at12_replaced` | `fj1_read.rs` | X |
| `fj1_verify_at12_no_seat_lines_without_keys` | `fj1_read.rs` | X |
| `fj1_at12_seat_lines_card_order` | `fj1_read.rs` | X |
| `fj1_at12_replaced_after_still_live` | `fj1_read.rs` | X |
| `fj1_at12_replaced_names_a_card_that_uses_the_seat` | `fj1_read.rs` | X |
| `fj1_at12_replaced_one_line_per_retired_card` | `fj1_read.rs` | X |
| `fj1_at12_replaced_none_when_no_card_uses_the_seat` | `fj1_read.rs` | X |
| `fj1_export_chain_lines` | `fj1_read.rs` | V |
| `fj1_export_at13` | `fj1_read.rs` | V |
| `fj1_export_at75_and_inactive` | `fj1_read.rs` | V |
| `fj1_export_watch_runs_without_gate` | `fj1_read.rs` | X |
| `fj1_set_e_hi_export` | `fj1_read.rs` | X |
| `fj1_set_e_hi_owner_guardrails` | `fj1_read.rs` | X |
| `fj1_gate_missing_refused` | `fj1_gate.rs` | X |
| `fj1_gate_wrong_value_refused` | `fj1_gate.rs` | X |
| `fj1_gate_malformed_usage` | `fj1_gate.rs` | V |
| `fj1_gate_with_for_spend_usage` | `fj1_gate.rs` | V |
| `fj1_gate_verify_digest_runs` | `fj1_gate.rs` | V |
| `fj1_current_later_card_line` | `fj1_read.rs` | V |
| `fj1_add_makes_addendum` | `fj1_add.rs` | A |
| `fj1_add_conflicts_usage` | `fj1_add.rs` | A |
| `fj1_add_hot_and_bundle_flags_usage` | `fj1_add.rs` | A |
| `fj1_add_horizon_and_s_total` | `fj1_add.rs` | A |
| `fj1_add_addenda_answer_then_runs` | `fj1_add.rs` | A |
| `fj1_add_no_other_addenda_with_addendum_refused` | `fj1_add.rs` | A |
| `fj1_add_parent_retired_then_runs` | `fj1_add.rs` | S |
| `fj1_add_parent_is_addendum_then_runs` | `fj1_add.rs` | A |
| `fj1_add_no_room_refused` | `fj1_add.rs` | A |
| `fj1_add_eight_shapes_refused` | `fj1_add.rs` | A |
| `fj1_add_letter_used_refused` | `fj1_add.rs` | A |
| `fj1_add_letter_free_then_runs` | `fj1_add.rs` | A |
| `fj1_add_free_list_leaves_out_run_letters` | `fj1_add.rs` | A |
| `fj1_add_no_free_letter_refused` | `fj1_add.rs` | A |
| `fj1_hot_no_free_letter_for_new_parent` | `fj1_hot.rs` | H |
| `fj1_later_card_no_fingerprints_refused` | `fj1_succ.rs` | S |
| `fj1_later_card_after_card_without_fingerprints` | `fj1_succ.rs` | S |
| `fj1_later_card_pubkeys` | `fj1_add.rs` | X |
| `fj1_later_card_root_and_seat_map_usage` | `fj1_succ.rs` | S |
| `fj1_add_at4_text` | `fj1_add.rs` | S |
| `fj1_add_at4_runs` | `fj1_add.rs` | X |
| `fj1_add_at4_chunked_card_runs` | `fj1_add.rs` | X |
| `fj1_add_at5_text` | `fj1_add.rs` | S |
| `fj1_add_at5_runs` | `fj1_add.rs` | X |
| `fj1_add_at5_hot_shape_runs` | `fj1_add.rs` | X |
| `fj1_add_at5_passphrase_route` | `fj1_add.rs` | X |
| `fj1_add_at5_seat_checks_no_fingerprints` | `fj1_add.rs` | X |
| `fj1_add_order_of_an_addition` | `fj1_add.rs` | A |
| `fj1_add_order_commands_run` | `fj1_add.rs` | X |
| `fj1_add_kit_sheets_new_seats_only` | `fj1_add.rs` | A |
| `fj1_add_kit_sheet_new_kit_part` | `fj1_add.rs` | X |
| `fj1_succ_kit_sheet_new_kit_retired_seat` | `fj1_succ.rs` | X |
| `fj1_add_seat_check_wallet_half` | `fj1_add.rs` | X |
| `fj1_add_chain_checks_on_new_card` | `fj1_add.rs` | A |
| `fj1_add_sibling_exemption` | `fj1_add.rs` | A |
| `fj1_succ_carry_over_makes_successor` | `fj1_succ.rs` | S |
| `fj1_succ_at77_seed_replacement` | `fj1_succ.rs` | S |
| `fj1_succ_at77_privacy_replacement` | `fj1_succ.rs` | S |
| `fj1_succ_privacy_fingerprint_refused` | `fj1_succ.rs` | S |
| `fj1_succ_at88_then_runs` | `fj1_succ.rs` | S |
| `fj1_succ_at76_then_runs` | `fj1_succ.rs` | S |
| `fj1_succ_rounds_computed` | `fj1_succ.rs` | S |
| `fj1_succ_round_usage` | `fj1_succ.rs` | S |
| `fj1_succ_replace_usage` | `fj1_succ.rs` | S |
| `fj1_succ_no_replace_refused` | `fj1_succ.rs` | S |
| `fj1_succ_no_path_convention_then_runs` | `fj1_succ.rs` | S |
| `fj1_succ_explicit_convention_path_round` | `fj1_succ.rs` | S |
| `fj1_succ_carry_over_shape_flags_usage` | `fj1_succ.rs` | S |
| `fj1_succ_room_template_refused` | `fj1_succ.rs` | S |
| `fj1_succ_room_without_shapes_usage` | `fj1_succ.rs` | S |
| `fj1_succ_room_line_before_at76` | `fj1_succ.rs` | S |
| `fj1_succ_room_successor_makes_card` | `fj1_succ.rs` | V |
| `fj1_succ_room_dropped_top_seat` | `fj1_succ.rs` | S |
| `fj1_succ_room_lower_seat_then_runs` | `fj1_succ.rs` | S |
| `fj1_succ_room_kept_fingerprint_refused` | `fj1_succ.rs` | S |
| `fj1_succ_contiguity_by_kind` | `fj1_succ.rs` | S |
| `fj1_succ_overlap_with_new_seats_refused` | `fj1_succ.rs` | S |
| `fj1_succ_retired_or_addendum_then_runs` | `fj1_succ.rs` | S |
| `fj1_succ_report_at8_at9` | `fj1_succ.rs` | S |
| `fj1_succ_order_and_at14` | `fj1_succ.rs` | S |
| `fj1_succ_kit_sheets_changed_seats_only` | `fj1_succ.rs` | S |
| `fj1_succ_no_key_texts` | `fj1_succ.rs` | S |
| `fj1_succ_sibling_exemption` | `fj1_succ.rs` | S |
| `fj1_succ_role_old_letter_refused` | `fj1_succ.rs` | S |
| `fj1_succ_bundle_flags_usage` | `fj1_succ.rs` | S |
| `fj1_succ_room_takes_fields` | `fj1_succ.rs` | S |
| `fj1_succ_at4_at5` | `fj1_succ.rs` | S |
| `fj1_hot_at80_parent_kept` | `fj1_hot.rs` | H |
| `fj1_hot_at80_flags_run` | `fj1_hot.rs` | H |
| `fj1_hot_replace_next_child` | `fj1_hot.rs` | H |
| `fj1_hot_at80_parent_replaced_then_runs` | `fj1_hot.rs` | H |
| `fj1_hot_at80_seatless_then_runs` | `fj1_hot.rs` | H |
| `fj1_hot_at80_seatless_fresh_then_runs` | `fj1_hot.rs` | H |
| `fj1_hot_at15_seatless_used_letter` | `fj1_hot.rs` | H |
| `fj1_hot_at81_then_room_keeps_child` | `fj1_hot.rs` | H |
| `fj1_hot_at82_reasons_then_run` | `fj1_hot.rs` | H |
| `fj1_hot_at83_then_runs` | `fj1_hot.rs` | H |
| `fj1_hot_at84_then_each_remedy` | `fj1_hot.rs` | H |
| `fj1_hot_at85_then_runs` | `fj1_hot.rs` | H |
| `fj1_hot_at85_child_below_a_retired_child` | `fj1_hot.rs` | H |
| `fj1_hot_at85_compromised_forms` | `fj1_hot.rs` | H |
| `fj1_hot_at80_seatless_no_free_letter` | `fj1_hot.rs` | H |
| `fj1_hot_at17_new_child_seated_parent` | `fj1_hot.rs` | H |
| `fj1_hot_room_keeps_unconfirmed_child_then_runs` | `fj1_hot.rs` | H |
| `fj1_hot_room_keeps_child_warning` | `fj1_hot.rs` | H |
| `fj1_hot_carry_over_kept_hot_key` | `fj1_hot.rs` | H |
| `fj1_hot_flags_usage` | `fj1_hot.rs` | H |
| `fj1_hot_room_successor_without_hot_seat` | `fj1_hot.rs` | H |
| `fj1_hot_kit_sheet_new_kit_part` | `fj1_hot.rs` | H |
| `fj1_kit_room_line_at53_at54` | `fj1_kits.rs` | K |
| `fj1_kit_at53_runs` | `fj1_kits.rs` | K |
| `fj1_kit_addendum_check_line_names_parent` | `fj1_kits.rs` | K |
| `fj1_kit_at53_record_where_sheet_gives_no_value` | `fj1_kits.rs` | K |
| `fj1_verify_seat_check_in_chain_run` | `fj1_read.rs` | X |
| `fj1_kit_helper_at53_runs` | `fj1_kits.rs` | K |
| `fj1_kit_cosigner_at5` | `fj1_kits.rs` | K |
| `fj1_kit_upgrade_room_lines` | `fj1_kits.rs` | K |
| `fj1_kit_sheet_new_kit_keyed` | `fj1_kits.rs` | X |
| `fj1_proc_list` | `fj1_proc.rs` | P |
| `fj1_proc_page_cosigner` | `fj1_proc.rs` | P |
| `fj1_proc_page_heir` | `fj1_proc.rs` | P |
| `fj1_proc_the_journal_page_word_for_word` | `fj1_proc.rs` | P |
| `fj1_proc_unknown_name_usage` | `fj1_proc.rs` | P |
| `fj1_proc_help_appends_pages` | `fj1_proc.rs` | P |
| `fj1_room_help_text` | `fj1_proc.rs` | P |
| `fj1_create_slot_table_line` | `fj1_proc.rs` | P |
| `fj1_first_card_outputs_gain_only_j1_lines` | `fj1_guard.rs` | P |
| `fj1_create_flag_addendum_to` | `fj1_add.rs` | A |
| `fj1_create_flag_supersedes` | `fj1_succ.rs` | S |
| `fj1_create_flag_replace` | `fj1_succ.rs` | S |
| `fj1_create_flag_card` | `fj1_succ.rs` | S |
| `fj1_create_flag_no_other_addenda` | `fj1_add.rs` | A |
| `fj1_verify_flag_card` | `fj1_read.rs` | V |
| `fj1_decode_flag_card` | `fj1_read.rs` | V |
| `fj1_member_flags_card_and_kits_updated` | `fj1_read.rs` | X |
| `fj1_address_flags_card_and_kits_updated` | `fj1_read.rs` | X |
| `fj1_current_flag_card` | `fj1_read.rs` | V |
| `fj1_child_flag_card` | `fj1_read.rs` | V |
| `fj1_procedure_verb` | `fj1_proc.rs` | P |
| `fj1_kit_at53_sheet_values_confirm_without_fingerprints` | `fj1_kits.rs` | K |
| `fj1_add_hot_parent_seat_unused` | `fj1_add.rs` | X |

## 5. Steps

Every command runs in the build worktree unless it says otherwise, in a
POSIX shell (bash or zsh; not fish, where `$?` is `$status`) with the
toolchain `PATH` of §1 and `export MR_REQUIRE_TOOLS=1`. Capture each gate
run once to a file under `target/gate/` and grep that file; never run a
suite twice for its counts. "Stop and ask" means: stop, write what you
saw in the status file `status/mr-fold-j1-build.md` of the coordinator
worktree (its format: `status/README.md` there), and ask Brian; do not
choose. Commit messages end with the attribution lines of your session's
system reminder.

### Step 0: worktree, base, re-check before build

```sh
cd /scratch/code/shibboleth/mnemonic-refugium && git fetch origin
git worktree add -b build/fold-j1 ../mr-fold-j1-build origin/master
cd ../mr-fold-j1-build
export PATH=$HOME/.rustup/toolchains/1.85.0-x86_64-unknown-linux-gnu/bin:$HOME/.cargo/bin:$PATH
export MR_REQUIRE_TOOLS=1
cargo clippy --version
mkdir -p target/gate
test -f design/PLAN_build_fold-j1.md && test -f scripts/plan-edits.py && echo inputs-present
grep -c 'the hot device'"'"'s for the hot' design/SPEC_refugium_mr1.md
grep -c '^- \*\*Status:\*\* `resolved` (branch `plan/fold-j1`' design/FOLLOWUPS.md
grep -c 'J1-PLAN-OPEN Q[0-9]* ANSWERED' design/PLAN_build_fold-j1.md
/scratch/cache/ci-tools/bin/mk --version
```

Expected: `clippy 0.1.85 (4d91de4e48 2025-02-17)`; `inputs-present`; `3`
(this plan's spec commit has merged: the AT53 gloss, the page copy and
Build impact (37)); `1`; `17`, the number of `J1-PLAN-OPEN` questions of §3.2 to §3.6 (Q1 to Q17)
(each answered question's marker line reads `<!-- J1-PLAN-OPEN Qn
ANSWERED: <option> -->`, written by the plan fold that records Brian's
answer; any question without it: stop and ask); `mk 0.13.0`.

**Re-check before build.** Every citation of this plan is by file and
function at `53113fef`; re-resolve the main ones against this base, then check
that step 1's first edit (L1) applies (every later edit is checked by
applying it at its step, which stops on any FAIL):

```sh
grep -cF 'pub struct Header {' crates/mr-codec/src/header.rs
grep -cF 'fn read_header(' crates/mr-codec/src/header.rs
grep -cF 'pub fn encode_with_lengths(' crates/mr-codec/src/header.rs
grep -cF 'pub fn decode_card_bits(' crates/mr-codec/src/card.rs
grep -cF 'pub fn seats(&self) -> Vec<u8>' crates/mr-codec/src/card.rs
grep -cF 'pub fn shape_display_id(' crates/mr-codec/src/identity.rs
grep -cF 'pub const ROOT_PROCEDURES' crates/mr-codec/src/error.rs
grep -cF 'pub fn help_procedures()' crates/mr-codec/src/error.rs
grep -cF 'pub fn build_kits(' crates/mr-codec/src/kits.rs
grep -cF 'fn mk1_seats(' crates/mr-codec/src/kits.rs
grep -cF 'pub fn seat(card: &SeatingCard' crates/mr-codec/src/seating.rs
grep -cF 'pub fn confirmation_report(' crates/mr-codec/src/seating.rs
grep -cF 'pub fn resolve(' crates/mr-codec/src/seatcheck.rs
grep -cF 'pub fn import_object(' crates/mr-codec/src/export.rs
grep -cF 'pub fn run(a: &CreateArgs' crates/mr-cli/src/create.rs
grep -cF 'fn run_numbered(' crates/mr-cli/src/create.rs
grep -cF 'pub struct CreateArgs {' crates/mr-cli/src/create.rs
grep -cF 'const REMOVED_FLAGS' crates/mr-cli/src/common.rs
grep -cF 'pub fn read_card(' crates/mr-cli/src/common.rs
grep -cF 'pub fn card_value_strings(' crates/mr-cli/src/common.rs
grep -cF 'pub fn unconfirmed_seed_seats(' crates/mr-cli/src/seat.rs
grep -cF 'fn untied_refusal(' crates/mr-cli/src/seat.rs
grep -cF 'fn closing_line(' crates/mr-cli/src/verify.rs
grep -cF 'pub fn read_all(' crates/mr-cli/src/create/sibling.rs
grep -cF 'fn read_one(' crates/mr-cli/src/create/sibling.rs
grep -cF 'pub fn print_kits(' crates/mr-cli/src/create/kitrun.rs
grep -cF 'pub fn mk_encode_lines(' crates/mr-cli/src/create/kitrun.rs
grep -cF 'pub fn run(a: &ExportArgs' crates/mr-cli/src/export.rs
grep -cF 'fn m12_fold_usage_error_closed_list' crates/mr-cli/tests/m12_fold_e45.rs
grep -cF 'fn m13a_create_removed_flags_rejected' crates/mr-cli/tests/m13a_create_core.rs
grep -cF 'pub fn tool_bin(' crates/mr-cli/tests/jf8_pr64.rs
python3 scripts/plan-edits.py design/PLAN_build_fold-j1.md --step L --check
```

Expected: each `grep -cF` prints `1` (31 lines of `1`); `plan-edits: all 1 edit(s) of step L apply (--check: nothing written)`. The steps re-resolve the other cited lines themselves: every edit block is applied at its step, and one that does not apply is a stop.

```sh
cargo nextest run --locked > target/gate/base.log 2>&1; echo "base exit $?"
grep -E '^ +Summary' target/gate/base.log
python3 scripts/trace-quote-check.py
```

Run the re-check lines in the order given: the baseline runs **before**
step 1 touches any file. Expected: every `grep -n` prints exactly the
number of lines its comment says; the baseline exits 0 (`base exit 0`);
write down its `N tests run: N passed, S skipped` as **N0** and **S0**;
the quote check exits 0 with `0 new` and `0 stale allowlist entries`. Any
other output: stop and ask (the cited code moved; this plan must be
re-checked before it is applied).

### Step 1: RED (the skeleton, the fixtures, every row, TRACE)

One commit. It adds the codec skeleton (types, fields and signatures whose
bodies are `todo!()`), every printed text (`chain_text.rs`) and the eight
decode `Error` variants, the fixtures, every J1 row's test, the identity
script and its JSON, the guard rows' base capture, and the TRACE edits;
it changes no behaviour. Its edit blocks are in §8 (letters **L**, **D**,
**R**, **E** and Q1's option letter); apply them only with the commands
below, in this order.

**1.1 New files and the link fields.**

```sh
touch crates/mr-codec/src/chain.rs crates/mr-codec/src/chain_text.rs
mkdir -p crates/mr-codec/tests/fj1_codec crates/mr-cli/tests/fj1_common crates/mr-cli/tests/fj1_base
touch crates/mr-codec/tests/fj1_codec/mod.rs crates/mr-codec/tests/fj1_codec/hand.rs crates/mr-codec/tests/fj1_wire.rs crates/mr-codec/tests/fj1_chain.rs
touch crates/mr-cli/tests/fj1_common/mod.rs crates/mr-cli/tests/fj1_read.rs crates/mr-cli/tests/fj1_gate.rs crates/mr-cli/tests/fj1_add.rs crates/mr-cli/tests/fj1_succ.rs crates/mr-cli/tests/fj1_hot.rs crates/mr-cli/tests/fj1_kits.rs crates/mr-cli/tests/fj1_proc.rs crates/mr-cli/tests/fj1_guard.rs
touch scripts/fold-j1-identity.py scripts/fold-j1-repin-check.py
python3 scripts/plan-edits.py design/PLAN_build_fold-j1.md --step L
```

Expected: `plan-edits: applied 1 edit(s) of step L to 1 file(s)`.

**1.2 The twenty `Header` literals.** Every existing `Header { … }`
struct literal (not a pattern, not one ending in `..x` struct update)
gains `link: None,` and `shape0_mapping: None,` as its last two fields,
by this script (it brace-matches each literal):

```sh
python3 - <<'PY'
import re
from pathlib import Path
LIT = re.compile(r"(?<![A-Za-z0-9_])Header \{")
changed = {}
for path in sorted(Path("crates").rglob("*.rs")):
    s = path.read_text()
    out, n = [], 0
    for m in LIT.finditer(s):
        line_start = s.rfind("\n", 0, m.start()) + 1
        before = s[line_start:m.start()]
        if before.rstrip().endswith("->") or re.search(r"\b(struct|impl|for|enum|fn)\b", before) or before.rstrip().endswith(("::", "<")) and "header::" not in before:
            continue
        depth, j = 0, m.end() - 1
        while True:
            c = s[j]
            if c == "{":
                depth += 1
            elif c == "}":
                depth -= 1
                if depth == 0:
                    break
            j += 1
        body = s[m.end():j]
        if body.rstrip().rsplit("\n", 1)[-1].strip().startswith(".."):
            continue
        if "link:" in body or "room" not in body:
            continue
        last_line = body.rstrip().rsplit("\n", 1)[-1]
        indent = re.match(r"\s*", last_line).group(0)
        out.append((s.rfind("\n", 0, j) + 1, f"{indent}link: None,\n{indent}shape0_mapping: None,\n"))
        n += 1
    for k, ins in sorted(out, reverse=True):
        s = s[:k] + ins + s[k:]
    if n:
        path.write_text(s)
        changed[str(path)] = n
for p, n in changed.items():
    print(f"{p}: {n}")
print("total", sum(changed.values()))
PY
```

Expected, exactly: `crates/mr-cli/src/create.rs: 1`,
`crates/mr-cli/tests/fi1_cards.rs: 1`, `crates/mr-cli/tests/fi4_shapes.rs:
1`, `crates/mr-cli/tests/m11_common/mod.rs: 1`,
`crates/mr-codec/src/corpus_m4.rs: 2`, `crates/mr-codec/src/corpus_m5.rs:
1`, `crates/mr-codec/src/corpus_m6.rs: 1`, `crates/mr-codec/src/header.rs:
1`, `crates/mr-codec/tests/fi1_layout.rs: 3`,
`crates/mr-codec/tests/fi5_stubs.rs: 1`,
`crates/mr-codec/tests/m13b_upgrade.rs: 1`,
`crates/mr-codec/tests/m4_common/mod.rs: 1`,
`crates/mr-codec/tests/m4_header.rs: 1`, `crates/mr-codec/tests/m4_props.rs:
1`, `crates/mr-codec/tests/m5_fold.rs: 1`, `crates/mr-codec/tests/m5_props.rs:
1`, `crates/mr-codec/tests/m5_rows.rs: 1`, `total 20` (measured at
`53113fef`; the list is in path order). Any other list: stop and ask.

**1.3 The skeleton, texts, fixtures, tests and TRACE edits.**

```sh
python3 scripts/plan-edits.py design/PLAN_build_fold-j1.md --step D
python3 scripts/plan-edits.py design/PLAN_build_fold-j1.md --step R
python3 scripts/plan-edits.py design/PLAN_build_fold-j1.md --step E
python3 scripts/plan-edits.py design/PLAN_build_fold-j1.md --step "$Q1"
python3 scripts/fold-j1-identity.py
chmod +x scripts/fold-j1-identity.py scripts/fold-j1-repin-check.py
```

`$Q1` is `U` (Q1 = A, §3.2; `Y` and `Z` are kept in §8.5 as the record of
the options not taken). Expected: `plan-edits: applied 31 edit(s) of
step D …`, `… applied 44 edit(s) of step R …`, `… applied
8 edit(s) of step E …`, `… applied 1 edit(s) of step <$Q1> to 1
file(s)`; `fold-j1-identity: wrote
crates/mr-codec/tests/vectors/fold_j1_identity.json (6 cards)`.

**1.4 The rows the plan does not write.** Edits D and E write the codec
rows (`fj1_wire.rs`, `fj1_chain.rs`) and the CLI rows of `fj1_guard.rs`
and `fj1_proc.rs` in full. Edit R writes the six other CLI files' headers
(their `use` lines) and nothing else: write, in each, one `#[test] fn` per
row §4.3 assigns to that file, in the order of the TRACE table, as §4.1
says and as the step that homes the row details it (its "Rows homed
here" table). Write nothing but the rows; a helper a row needs goes in
`fj1_common/mod.rs` with a `///` line naming the row (`fj1_common` is
listed by every step that adds to it: its names are binding).

**1.5 The base capture** (Build impact (18); step 10, P.7, explains the
guard rows):

```sh
FJ1_CAPTURE=1 cargo nextest run --locked --run-ignored only -E 'test(/fj1_capture_base$/)' > target/gate/capture.log 2>&1; echo "capture exit $?"
ls -l crates/mr-cli/tests/fj1_base/
```

Expected: `capture exit 0`; two files, `cards.json` (about 3.4 kB) and
`runs.json` (about 675 kB, 77 runs). Never re-capture after this commit.

**1.6 TRACE's count row and paragraph.**

```sh
python3 - <<'PY'
import pathlib
p = pathlib.Path("design/TRACE_mr_v0_1.md"); s = p.read_text(); lines = s.split("\n")
tot = [i for i, l in enumerate(lines) if l.startswith("| **Total** |")]
assert len(tot) == 1, tot
c = lines[tot[0]].split("|")
num = lambda x: int(x.strip().strip("*"))
rows, cols = num(c[3]), [num(c[k]) for k in range(4, 11)]   # D P W O F V A
assert rows == sum(cols), (rows, cols)
add = [11, 66, 5, 73, 12, 2, 25]                             # D P W O F V A of the 194 FJ1 rows
new_rows, new_cols = rows + sum(add), [a + b for a, b in zip(cols, add)]
old = lines[tot[0]]
c[3] = f" **{new_rows}** "
for k, v in zip(range(4, 11), new_cols): c[k] = f" {v} "
lines[tot[0]] = "|".join(c)
row = "| **FJ1** | fold J slice J1 build: link fields, the chain, `create --addendum-to` and `--supersedes`, the hot seat on a successor, the reading verbs' chain runs, seating in a chain run, kit notes, `mr procedure` | **194** | 11 | 66 | 5 | 73 | 12 | 2 | 25 | — | 0 |"
lines.insert(tot[0], row)
last = [i for i, l in enumerate(lines) if l.startswith("**Batch 1 build, review r2 K-2 fold**")]
assert len(last) == 1, "no single count paragraph of batch 1's r2 fold: stop and ask"
names = ["D", "P", "W", "O", "F", "V", "A"]
delta = ", ".join(f"{n} +{a}" for n, a in zip(names, add))
para = (f"**Fold J, slice J1 build** (spec \"Fold J, slice J1\"; plan `design/PLAN_build_fold-j1.md`; RED `<FJ1-RED>`, last GREEN `<FJ1-GREEN>`) adds 194 rows ({delta}) in a new phase row FJ1: the 192 rows of section \"Fold J, slice J1\" (five of them added by the J1 plan: its answers' Q6's, Q8's and Q15's two, and plan review r1 STOP 3's), the row `fj1_kit_at53_sheet_values_confirm_without_fingerprints` (FOLLOWUPS `mr-fold-j1-build` X2R O-4) and Q1's row (`mr-fold-j1-addendum-hot-parent-seat`): the Total {rows:,} to **{new_rows:,}**. It retires no row; it rewrites the quotes of the five rows of \"Rows J1 changes\" and the rule of `m13a_create_removed_flags_rejected` (`--supersedes` is no longer removed). The columns sum to the Total: {new_rows:,} = " + " + ".join(f"{n} {v:,}" for n, v in zip(names, new_cols)) + ".")
lines.insert(last[0] + 1, para)
assert new_rows == sum(new_cols)
p.write_text("\n".join(lines))
print("old:", old); print("new:", lines[tot[0] + 1]); print("para:", para)
PY
grep -cE '^\| §[^|]*\| L[0-9]+ \|.*\| FJ1 \| fj1_[a-z0-9_]+ \| \|$' design/TRACE_mr_v0_1.md
```

Expected: the old Total line (`| **Total** |  | **3054** | 112 | 1248 |
136 | 645 | 226 | 225 | 462 | — | 14 |` on a base where only this plan's
PR merged after `53113fef`; otherwise whatever the earlier builds left, and
the script adds the deltas) and the new one (3054 → **3248**); the
paragraph; then `194` (the FJ1 rows: the 192, the X2R O-4 row and Q1's).

**1.7 Checks, then the RED run.**

```sh
cargo build --locked --all-targets > target/gate/red-build.log 2>&1; echo "build exit $?"
cargo fmt --check; echo "fmt exit $?"
cargo clippy --locked --all-targets -- -D warnings > target/gate/red-clippy.log 2>&1; echo "clippy exit $?"
RUSTDOCFLAGS="-D warnings" cargo doc --locked --workspace --no-deps --document-private-items --all-features > target/gate/red-rustdoc.log 2>&1; echo "rustdoc exit $?"
python3 scripts/trace-quote-check.py
python3 scripts/fold-j1-identity.py --check
cat crates/mr-codec/tests/fj1_*.rs crates/mr-cli/tests/fj1_*.rs | grep -oE '^fn fj1_[a-z0-9_]+\(\)' | sort | uniq -d
cat crates/mr-codec/tests/fj1_*.rs crates/mr-cli/tests/fj1_*.rs | grep -cE '^fn fj1_[a-z0-9_]+\(\)'
MR_REQUIRE_TOOLS=1 cargo nextest run --locked --no-fail-fast > target/gate/red.log 2>&1; echo "red exit $?"
grep -E '^ +Summary' target/gate/red.log
grep -E '^ +FAIL \[' target/gate/red.log | sed -E 's/.*\) //' | sort -u > target/gate/red-fail.txt
grep -vE ' fj1_[a-z0-9_]+::fj1_' target/gate/red-fail.txt
grep -E '^ +PASS \[' target/gate/red.log | sed -E 's/.*\) //' | grep -E ' fj1_[a-z0-9_]+::fj1_' | sort -u
```

Expected: `build exit 0`; `fmt exit 0`; `rustdoc exit 0` (CI's `doc` job); `clippy exit 0` (the skeleton's
`todo!()` bodies take `let _ = …`; a test file whose rows are not yet
written leaves its `use crate::fj1_common::*;` unused, which clippy
refuses: write every row first); the quote check exits 0 with `0 new`
and `0 stale allowlist entries`; `fold-j1-identity: … matches (6 cards)`;
the `uniq -d` line prints nothing (no row name twice); the count `195`
(the 194 rows and the `#[ignore]`d capture test); `red exit 100`. The
first `grep` after the summary prints exactly the four existing tests
whose rule J1 changes, which step 2 makes pass (edits D107 to D114 rewrite
them): `mr-codec::codec_tests fi1_layout::fi_card_canon_1_successor_addendum_floor_refused`,
`mr-codec::codec_tests m4_header::m4_hdr_corpus_family`,
`mr-codec::codec_tests m4_header::m4_hdr_corpus_refusal_kinds`,
`mr-codec::codec_tests m4_header::m4_hdr_reserved_successor_flag`
(measured with every edit of this step applied: `3766 tests run: 3733
passed, 33 failed, 34 skipped` before the six implementer-written files
held rows). The last `grep` prints the J1 rows that pass at RED; each must
hold only on today's code, as a guard or a row whose every check is an
absence: `fj1_first_card_bytes_unchanged` (measured), and possibly
`fj1_verify_at11_none_without_keys` and `fj1_read_no_room_line_at_room_0`
(first cards only). Any other passing row: stop and ask (its test does
not check its rule). List the passing rows in the commit message.

```sh
git add -A crates scripts design
git status --short | grep -vE '^(A|M)  (crates|scripts|design)/' ; echo "unexpected: $?"
git commit -F target/gate/red-msg.txt
```

`git status --short` lists only added and modified paths under `crates/`,
`scripts/` and `design/` (the `grep -v` prints nothing and `unexpected:
1`). `target/gate/red-msg.txt`:

```text
RED: fold J slice J1 (spec "Fold J, slice J1")

Plan design/PLAN_build_fold-j1.md, step 1: edits L1, D101-D131, R1-R<n>,
E101-E112 and Q1's (<letter>); the Header literal script (20 sites); the
identity script's JSON; the base capture (fj1_base/cards.json, runs.json);
the 194 FJ1 rows (TRACE section "Fold J, slice J1", the X2R O-4 row and
Q1's), the TRACE row-text fixes O-2, r4 I-2, r4 I-3, r4 I-4, r5 I-4, the
Counts row FJ1.

<Summary line of red.log>
J1 rows passing at RED: <names>
trace-quote-check: <its one line>
```

### Step 2: GREEN W, the wire (letter W)

#### Items

- Build impact **(1)** (mr-codec `header.rs` and `error.rs`: `Header::link`,
  `CardLink`, shape 0's mapping on an addendum, m on an addendum, canonical
  rules 1, 2, 4, 5 and 9 as §3 writes them, the eight decode texts as
  `Error` variants, `ReservedFlag` kept for the floor flag only, the
  `header.rs:436` comment reworded; rows `fj1_hdr_*`, `fj1_id_*`,
  `fj1_first_card_bytes_unchanged`; `scripts/fold-j1-identity.py`).
- Build impact **(24)** (an addendum's m equals 1 + its highest mapped card
  seat; m > 16 refused only under seat = letter; row
  `fj1_hdr_addendum_m_is_highest_mapped_plus_one`).
- TRACE "Rows J1 changes": `m4_hdr_flag_bit11_position`,
  `m4_hdr_reserved_successor_flag`, `m4_hdr_writer_reserved_zero`,
  `m4_hdr_rounds_without_convention_refused`,
  `fi_card_canon_1_successor_addendum_floor_refused` (their TRACE rows and
  allowlist entries are rewritten at RED, edits D122-D131; their tests at
  RED, D107-D114; their code at W).
- Closes the W half of FOLLOWUPS `mr-fold-j1-build` (1) and (24) (the
  bookkeeping step B writes "GREEN <W commit>").

#### What exists (at `53113fef`)

- `crates/mr-codec/src/header.rs`: `pub struct Header` L409-439 (no link
  field; L405-407 "The reserved successor and floor flags are not
  represented"); `card_flag::SUCCESSOR = 1`, `ADDENDUM = 2` L73-90;
  `Header::base` L519 (Σ_{j<k} S_j, no σ_base); `has_shape_table` L529
  (`!more_shapes.is_empty() || room > 0`); `shape_fields` L534 (`mapping:
  None` for k = 0); `card_flags` L557 (successor and addendum never set);
  `encode_form` L594 (no link field written); `read_header` L1079: the flag
  loop L1094-1110 refuses `ReservedFlag("successor")` and
  `ReservedFlag("addendum")`; horizon L1112-1123; shape loop reads (j)/(k)
  only `if k >= 1` L1136; canonical rule 2's S_total checks L1160-1167;
  m read L1172.
- `crates/mr-codec/src/card.rs`: `round_of` L285 (private);
  `CardShape::seats` L1130-1137 (shape 0 = 0 … n − 1); `decode_card_bits`
  L1313: per-shape `seats` only for k ≥ 1 (L1327-1329), `shape_seats`
  L1364-1369, `seat_letters` (K = 1) or `card_seat_letters` (K ≥ 2)
  L1370-1374, `check_shape_order` for k ≥ 1 only L1386-1388, single-shape
  `CardSeats::of_descriptor` when K = 1 L1414; `card_seat_letters` L1509
  (rule 5 over every seat); `writer_parts` L2041 (one-shape writer).
- `crates/mr-codec/src/identity.rs`: `shape_block` L278, shape 0's
  mapping `0 … n₀ − 1` at L292.
- `crates/mr-codec/src/chunked.rs`: `encode_card_shapes` L655 and
  `check_capacity_shapes` L691 take the one-shape path for `[d]`
  (L667, L697); `shapes_parts` L719 maps shape 0 to `0 … n − 1` (L729).
- `crates/mr-codec/src/error.rs`: `ReservedFlag(&'static str)` L3207-3212.
- `crates/mr-codec/src/corpus_m4.rs` L490-496: the vector
  `m4_hdr_vec_successor_flag_refused` ("a v1 card with the successor flag
  set"); `crates/mr-codec/tests/vectors/m4_hdr_vec_successor_flag_refused.json`
  holds its refusal.
- Tests that change (their rule changes; found by running the suite on the
  W code): `m4_header.rs` `m4_hdr_reserved_successor_flag` L699,
  `m4_hdr_corpus_family` (its loop L1683-1688), `m4_hdr_corpus_refusal_kinds`
  (L1787 `assert_eq!(flags, ["floor", "successor"])`); `fi1_layout.rs`
  `fi_card_canon_1_successor_addendum_floor_refused` L596;
  `m9_guard.rs` `m9_guard_separators_error_display` (every `Error` variant
  needs a fixture in `every_error`, L5358 area); `mr-cli/tests/m1_cli.rs`
  `corpus_drift_gate` (L92-99: every file in `tests/vectors` but
  `fold_i_identity.json` must be `mr vectors`'s, so the new
  `fold_j1_identity.json` must be excluded too). TRACE's "Rows J1 changes"
  names only the first five; the other four are test code, not rows.

#### What to build

All of W is the edit blocks W1-W31 (they were applied, built and run, see
*Machine checks*), then one command. In order:

1. `header.rs` (W1-W16): the constants `LINK_ID_BITS = 64`,
   `SIGMA_BASE_BITS = 8`, `NEW_SEAT_BITS = 5`; `Header::is_addendum`,
   `Header::is_successor`; `base(k)` = σ_base + Σ_{j<k} S_j on an addendum
   (spec §5d: "σ = σ_base + Σ_{j<k} S_j + s"); `has_shape_table` true on an
   addendum; `shape_fields(0)` carries `shape0_mapping`; `card_flags` sets
   the successor and addendum flags from `link`; `encode_form` refuses, in
   this order, a `shape0_mapping` present without the addendum link or
   absent with it (`HeaderEncode`), `AddendumWithBundle`,
   `SuccessorWithoutConvention` / `AddendumWithoutConvention`,
   `SigmaBaseZero`, `AddendumSlotsBeyondTotal`, an `n_new` ≥ 32
   (`HeaderEncode`), `AddendumNewSeats`, then the existing checks, and
   writes the link fields right after the horizon field in both forms (the
   set id's form keeps them: spec §3 *Identity*, "the successor and
   addendum flags are not among them"); `read_header`'s flag loop applies
   canonical rule 1 at the later flag of each pair, rule 1's convention
   texts before rule 2's `ShapeTableWithoutConvention` at bit 5 (TRACE
   `fj1_hdr_link_without_convention_refused` pins the addendum text on A,
   which has the shape table); the link fields read after the horizon
   (`SigmaBaseZero` when σ_base is read); (j)/(k) read for shape 0 too on
   an addendum; the S_total rule on an addendum is `t < σ_base + Σ S_k`
   (`AddendumSlotsBeyondTotal`, no K = 1 clause); `AddendumNewSeats` when m
   is read (before the letters); the decoded `Header` carries `link` and
   `shape0_mapping`. The doc comments at L405-407 and L436-437 are
   reworded (Build impact (1): "room: slots in [Σ S_k, S_total) that an
   addendum's shapes take, spec §5d").
2. `card.rs` (W17-W25): `CardShape::seats` for shape 0 returns
   `shape0_mapping` when present; `decode_card_bits` hands shape 0's
   mapping to the payload layer, checks n₀ against it (`ShapeSeatCount`
   with `written` = the mapping's length), reads an addendum as a mapped
   card (`card_seat_letters`, `multi_shape_seats`, `check_shape_hot_seat`
   whenever `K > 1 || is_addendum`), and applies rules 4 and 9
   (`check_shape_order`) to shape 0 of an addendum; `card_seat_letters`
   applies canonical rule 5 on an addendum: `AddendumNewSeats` (m worked
   out under seat = letter), `CardSeatUnused(m − 1)` unless m = 1 + the
   highest mapped seat, and the unused-seat clause over the new seats
   `m − n_new … m − 1` only; `writer_parts` refuses an addendum header
   (it is written by `chunked::encode_card_shapes`).
3. `identity.rs` (W26): B_0's mapping is `shape0_mapping` when present.
4. `chunked.rs` (W27-W29): the one-shape shortcut of `encode_card_shapes`
   and `check_capacity_shapes` is skipped on an addendum; `shapes_parts`
   maps shape 0 by `shape0_mapping`.
5. `corpus_m4.rs` (W30): the successor vector's note becomes "a
   successor-flagged card without the path convention (fold J, slice
   J1)". `error.rs` (W31): `ReservedFlag`'s doc (the floor flag only).
6. Regenerate the committed corpus (the vector's refusal and note change):

   ```sh
   cargo run --locked -q -p mr-cli -- vectors --out crates/mr-codec/tests/vectors
   git status --short crates/mr-codec/tests/vectors
   ```

   Expected: exactly ` M crates/mr-codec/tests/vectors/m4_hdr_vec_successor_flag_refused.json`
   (its `"refusal"` becomes `"malformed: a successor card without the path
   convention"` and its `"note"` the new note; nothing else). Any other
   file: stop and ask.

Decided edge cases (all in the blocks): both flags set is refused at bit 2
even when bit 1's successor would also fail a later rule; a card ending
right after the successor flag is `HeaderTruncated("flags")` ("the card
header ends inside its flags field…"), no rule having fired; a successor
with K = 1 and no room has no shape table and no link rule needs one; the
`n_new` ≥ 32 writer refusal is `HeaderEncode` (no card decodes so: the
field is 5 bits); `ReservedFlag` keeps its `&'static str` field, now only
ever `"floor"` from decode (tests may still build other values).

**Hand-off (steps A, S, V, X, K; not W's to change).** An addendum's shape
0 is a mapped shape: its local `@j` is card seat `shape0_mapping[j]`, not
`j`. W makes `CardShape::seats()`, decode, identity and the writer right.
Every other place that takes shape 0's local `@j` as card seat `j` is wrong
on an addendum and belongs to the step that first runs it on one. At
`53113fef` (`grep -rn "(0\.\.[a-z_.]*\.n)\|(0\.\.n0)\|0\.\.self\.descriptor\.n" --include='*.rs' crates/*/src`):
`mr-codec/src/seating.rs` L136 (`SeatingCard::stubs`), L150
(`sorted_groups`), and `SeatingCard::of` L78-131 (shape 0 is `descriptor`,
not one of `more_shapes`); `mr-cli/src/verify.rs` L167;
`mr-cli/src/create.rs` L3132 and L3916 (`create` builds an addendum's
shape 0 with its mapping). The lead routes each to its step.

#### The edits of step 2 (letter W)

#### Edit W1: `crates/mr-codec/src/header.rs` (replace)

````
pub const HORIZON_MIN: u8 = 11;
/// Width of the U field (spec §3: "U, the unit count (5 bits, 1…16").
````

````
pub const HORIZON_MIN: u8 = 11;
/// A link field's set id or card digest: 64 bits (spec §3 *Shapes*, fold J
/// slice J1: `pred_digest`, `pred_set_id`, `parent_set_id`).
pub const LINK_ID_BITS: usize = 64;
/// An addendum's `σ_base`: 8 bits (1 … 255).
pub const SIGMA_BASE_BITS: usize = 8;
/// An addendum's `n_new`: 5 bits (0 … 31).
pub const NEW_SEAT_BITS: usize = 5;
/// Width of the U field (spec §3: "U, the unit count (5 bits, 1…16").
````

#### Edit W2: `crates/mr-codec/src/header.rs` (replace)

````
/// The reserved successor and floor flags are not represented: they are 0 on
/// every card this version reads or writes.
````

````
/// The reserved floor flag is not represented: it is 0 on every card this
/// version reads or writes. The successor and addendum flags are
/// [`Header::link`] (fold J, slice J1, spec §5d).
````

#### Edit W3: `crates/mr-codec/src/header.rs` (replace)

````
    /// The room: slots in [Σ S_k, S_total) reserved for fold J (spec §3
    /// *Shapes*); 0 on a card with no room.
````

````
    /// The room: slots in [Σ S_k, S_total) that an addendum's shapes take,
    /// spec §5d; 0 on a card with no room.
````

#### Edit W4: `crates/mr-codec/src/header.rs` (replace)

````
    /// (spec §3 *Shapes*: "σ = base_k + s").
    pub fn base(&self, k: usize) -> u16 {
        let mut b = 0u16;
````

````
    /// (spec §3 *Shapes*: "σ = base_k + s"); on an addendum σ_base +
    /// Σ_{j<k} S_j (spec §5d: "σ = σ_base + Σ_{j<k} S_j + s").
    pub fn base(&self, k: usize) -> u16 {
        let mut b = match self.link {
            Some(CardLink::Addendum { sigma_base, .. }) => u16::from(sigma_base),
            _ => 0u16,
        };
````

#### Edit W5: `crates/mr-codec/src/header.rs` (replace)

````
        !self.more_shapes.is_empty() || self.room > 0
````

````
        !self.more_shapes.is_empty() || self.room > 0 || self.is_addendum()
    }

    /// Whether the header is an addendum's (spec §5d).
    pub fn is_addendum(&self) -> bool {
        matches!(self.link, Some(CardLink::Addendum { .. }))
    }

    /// Whether the header is a successor's (spec §5d).
    pub fn is_successor(&self) -> bool {
        matches!(self.link, Some(CardLink::Successor { .. }))
````

#### Edit W6: `crates/mr-codec/src/header.rs` (replace)

````
                mapping: None,
````

````
                mapping: self
                    .shape0_mapping
                    .as_ref()
                    .map(|m| (u8::try_from(m.len()).unwrap_or(u8::MAX), m)),
````

#### Edit W7: `crates/mr-codec/src/header.rs` (replace)

````
        f[card_flag::HORIZON] = h.horizon.is_some();
        f[card_flag::SHAPE_TABLE] = h.has_shape_table();
````

````
        f[card_flag::HORIZON] = h.horizon.is_some();
        f[card_flag::SUCCESSOR] = h.is_successor();
        f[card_flag::ADDENDUM] = h.is_addendum();
        f[card_flag::SHAPE_TABLE] = h.has_shape_table();
````

#### Edit W8: `crates/mr-codec/src/header.rs` (replace)

````
        }
        if h.has_shape_table() && !h.path_convention {
````

````
        }
        // Fold J, slice J1 (spec §3 *Shapes*, canonical rules 1, 2 and 5):
        // every link rule decode applies.
        if h.shape0_mapping.is_some() != h.is_addendum() {
            return bad("shape 0's mapping is written exactly on an addendum".into());
        }
        if h.is_addendum() && h.bundle.is_some() {
            return Err(Error::AddendumWithBundle);
        }
        if h.link.is_some() && !h.path_convention {
            return Err(if h.is_addendum() {
                Error::AddendumWithoutConvention
            } else {
                Error::SuccessorWithoutConvention
            });
        }
        if let Some(CardLink::Addendum {
            sigma_base, n_new, ..
        }) = h.link
        {
            if sigma_base == 0 {
                return Err(Error::SigmaBaseZero);
            }
            if u32::from(sigma_base) + h.slot_sum() > total {
                return Err(Error::AddendumSlotsBeyondTotal {
                    total,
                    first: u32::from(sigma_base),
                    last: u32::from(sigma_base) + h.slot_sum() - 1,
                });
            }
            if usize::from(n_new) >= 1 << NEW_SEAT_BITS {
                return bad(format!("n_new {n_new} does not fit {NEW_SEAT_BITS} bits"));
            }
            let m = match &h.seat_map {
                SeatMap::Written(l) => l.len(),
                SeatMap::Identity => {
                    1 + usize::from(
                        h.shape0_mapping
                            .iter()
                            .chain(h.more_shapes.iter().map(|x| &x.mapping))
                            .flatten()
                            .copied()
                            .max()
                            .unwrap_or(0),
                    )
                }
            };
            if usize::from(n_new) > m {
                return Err(Error::AddendumNewSeats { n_new, m });
            }
        }
        if h.has_shape_table() && !h.path_convention {
````

#### Edit W9: `crates/mr-codec/src/header.rs` (replace)

````
            w.write_bits(0, 1); // the reserved floor flag
        }
````

````
            w.write_bits(0, 1); // the reserved floor flag
        }

        // The link fields, straight after the horizon field, in both forms
        // (spec §3 *Shapes*: they stay in B).
        match h.link {
            Some(CardLink::Successor {
                pred_digest,
                pred_set_id,
            }) => {
                w.write_bits(u64::from_be_bytes(pred_digest), LINK_ID_BITS);
                w.write_bits(u64::from_be_bytes(pred_set_id), LINK_ID_BITS);
            }
            Some(CardLink::Addendum {
                parent_set_id,
                sigma_base,
                n_new,
            }) => {
                w.write_bits(u64::from_be_bytes(parent_set_id), LINK_ID_BITS);
                w.write_bits(u64::from(sigma_base), SIGMA_BASE_BITS);
                w.write_bits(u64::from(n_new), NEW_SEAT_BITS);
            }
            None => {}
        }
````

#### Edit W10: `crates/mr-codec/src/header.rs` (replace)

````
        if i == card_flag::SUCCESSOR && f[i] {
            return Err(Error::ReservedFlag("successor"));
        }
        if i == card_flag::ADDENDUM && f[i] {
            return Err(Error::ReservedFlag("addendum"));
````

````
        // Canonical rule 1 (fold J, slice J1), each when the later of its
        // two flags is read.
        if i == card_flag::ADDENDUM && f[i] && f[card_flag::SUCCESSOR] {
            return Err(Error::SuccessorAndAddendum);
        }
        if i == card_flag::SHAPE_TABLE && f[card_flag::ADDENDUM] && !f[i] {
            return Err(Error::AddendumWithoutShapeTable);
        }
        if i == card_flag::BUNDLE && f[card_flag::ADDENDUM] && f[i] {
            return Err(Error::AddendumWithBundle);
        }
        if i == card_flag::PATH_CONVENTION && !f[i] {
            if f[card_flag::SUCCESSOR] {
                return Err(Error::SuccessorWithoutConvention);
            }
            if f[card_flag::ADDENDUM] {
                return Err(Error::AddendumWithoutConvention);
            }
````

#### Edit W11: `crates/mr-codec/src/header.rs` (replace)

````

    let (k_count, s_total) = if f[card_flag::SHAPE_TABLE] {
````

````

    // The link fields (fold J, slice J1), straight after the horizon field.
    let link = if f[card_flag::SUCCESSOR] {
        let pred_digest = read(r, LINK_ID_BITS, "pred_digest")?.to_be_bytes();
        let pred_set_id = read(r, LINK_ID_BITS, "pred_set_id")?.to_be_bytes();
        Some(CardLink::Successor {
            pred_digest,
            pred_set_id,
        })
    } else if f[card_flag::ADDENDUM] {
        let parent_set_id = read(r, LINK_ID_BITS, "parent_set_id")?.to_be_bytes();
        let sigma_base = read(r, SIGMA_BASE_BITS, "σ_base")? as u8;
        if sigma_base == 0 {
            return Err(Error::SigmaBaseZero);
        }
        let n_new = read(r, NEW_SEAT_BITS, "n_new")? as u8;
        Some(CardLink::Addendum {
            parent_set_id,
            sigma_base,
            n_new,
        })
    } else {
        None
    };
    let addendum = f[card_flag::ADDENDUM];

    let (k_count, s_total) = if f[card_flag::SHAPE_TABLE] {
````

#### Edit W12: `crates/mr-codec/src/header.rs` (replace)

````
        let mapping = if k >= 1 {
````

````
        let mapping = if k >= 1 || addendum {
````

#### Edit W13: `crates/mr-codec/src/header.rs` (replace)

````
    let room = match s_total {
        None => 0,
        Some(t) if t < sum => {
            return Err(Error::SlotTotalBelowShapes { total: t, sum });
        }
        Some(t) if k_count == 1 && t == sum => return Err(Error::ShapeTableNotCanonical),
        Some(t) => (t - sum) as u16,
````

````
    let room = match (s_total, link) {
        (None, _) => 0,
        // On an addendum (spec §3 canonical rule 2, fold J slice J1): S_total
        // < σ_base + Σ S_k in place of S_total < Σ S_k, and no K = 1 clause.
        (Some(t), Some(CardLink::Addendum { sigma_base, .. })) => {
            let first = u32::from(sigma_base);
            if t < first + sum {
                return Err(Error::AddendumSlotsBeyondTotal {
                    total: t,
                    first,
                    last: first + sum - 1,
                });
            }
            (t - sum) as u16
        }
        (Some(t), _) if t < sum => {
            return Err(Error::SlotTotalBelowShapes { total: t, sum });
        }
        (Some(t), _) if k_count == 1 && t == sum => return Err(Error::ShapeTableNotCanonical),
        (Some(t), _) => (t - sum) as u16,
````

#### Edit W14: `crates/mr-codec/src/header.rs` (replace)

````
        let m = read(r, SEAT_COUNT_BITS, "m")? as usize + 1;
        let mut letters = Vec::with_capacity(m);
````

````
        let m = read(r, SEAT_COUNT_BITS, "m")? as usize + 1;
        // Canonical rule 5 on an addendum (fold J, slice J1): `n_new` > m,
        // when m is read.
        if let Some(CardLink::Addendum { n_new, .. }) = link {
            if usize::from(n_new) > m {
                return Err(Error::AddendumNewSeats { n_new, m });
            }
        }
        let mut letters = Vec::with_capacity(m);
````

#### Edit W15: `crates/mr-codec/src/header.rs` (replace)

````
    let (s0, _) = shapes.next().expect("K ≥ 1");
````

````
    let (s0, m0) = shapes.next().expect("K ≥ 1");
````

#### Edit W16: `crates/mr-codec/src/header.rs` (replace)

````
            link: None,
            shape0_mapping: None,
````

````
            link,
            shape0_mapping: m0.map(|(_, m)| m),
````

#### Edit W17: `crates/mr-codec/src/card.rs` (replace)

````
    /// seat j).
    pub fn seats(&self) -> Vec<u8> {
        match self.k {
            0 => (0..self.card.payload.descriptor.n).collect(),
````

````
    /// seat j, but on an addendum, whose shape 0 writes its mapping).
    pub fn seats(&self) -> Vec<u8> {
        match self.k {
            0 => match &self.card.header.shape0_mapping {
                Some(m) => m.clone(),
                None => (0..self.card.payload.descriptor.n).collect(),
            },
````

#### Edit W18: `crates/mr-codec/src/card.rs` (replace)

````
        let seats = k
            .checked_sub(1)
            .map(|j| h.more_shapes[j].mapping.as_slice());
````

````
        let seats = match k.checked_sub(1) {
            Some(j) => Some(h.more_shapes[j].mapping.as_slice()),
            // An addendum's shape 0 writes its mapping (spec §5d).
            None => h.shape0_mapping.as_deref(),
        };
````

#### Edit W19: `crates/mr-codec/src/card.rs` (replace)

````
                    written: h.more_shapes[k - 1].n,
````

````
                    written: seats.len() as u8,
````

#### Edit W20: `crates/mr-codec/src/card.rs` (replace)

````
            0 => (0..payloads[0].descriptor.n).collect(),
            k => h.more_shapes[k - 1].mapping.clone(),
        })
        .collect();
    let seat_letters = if k_count == 1 {
        seat_letters(&h, d.n)?
    } else {
        card_seat_letters(&h, &shape_seats)?
````

````
            0 => h
                .shape0_mapping
                .clone()
                .unwrap_or_else(|| (0..payloads[0].descriptor.n).collect()),
            k => h.more_shapes[k - 1].mapping.clone(),
        })
        .collect();
    // A mapped shape 0 (an addendum's) reads as a card of several shapes.
    let mapped = k_count > 1 || h.is_addendum();
    let seat_letters = if mapped {
        card_seat_letters(&h, &shape_seats)?
    } else {
        seat_letters(&h, d.n)?
````

#### Edit W21: `crates/mr-codec/src/card.rs` (replace)

````
    for k in 1..k_count {
````

````
    // On an addendum, rules 4 and 9 apply to shape 0 too (spec §3 *Shapes*).
    let first = if h.is_addendum() { 0 } else { 1 };
    for k in first..k_count {
````

#### Edit W22: `crates/mr-codec/src/card.rs` (replace)

````
    if k_count == 1 {
````

````
    if !mapped {
````

#### Edit W23: `crates/mr-codec/src/card.rs` (replace)

````
    let card_seats = if k_count == 1 {
````

````
    let card_seats = if !mapped {
````

#### Edit W24: `crates/mr-codec/src/card.rs` (replace)

````
    if let Some(s) = (0..m).find(|&s| !shape_seats.iter().any(|v| v.contains(&(s as u8)))) {
````

````
    // Canonical rule 5 on an addendum (fold J, slice J1): `n_new` > m (m
    // worked out here under seat = letter), m equal to 1 + the highest
    // card seat any shape maps, and the first clause over its new seats
    // m − n_new … m − 1 only.
    let unused_from = match h.link {
        Some(header::CardLink::Addendum { n_new, .. }) => {
            if usize::from(n_new) > m {
                return Err(Error::AddendumNewSeats { n_new, m });
            }
            if m != usize::from(top) + 1 {
                return Err(Error::CardSeatUnused((m - 1) as u8));
            }
            m - usize::from(n_new)
        }
        _ => 0,
    };
    if let Some(s) = (unused_from..m).find(|&s| !shape_seats.iter().any(|v| v.contains(&(s as u8))))
    {
````

#### Edit W25: `crates/mr-codec/src/card.rs` (replace)

````
) -> Result<(HeaderBits, BitRun), Error> {
    if header.path_convention {
````

````
) -> Result<(HeaderBits, BitRun), Error> {
    if header.is_addendum() {
        return Err(Error::HeaderEncode(
            "an addendum card is written by `chunked::encode_card_shapes`".into(),
        ));
    }
    if header.path_convention {
````

#### Edit W26: `crates/mr-codec/src/identity.rs` (replace)

````
        0 => (0..payload_n(p)?).collect(),
````

````
        0 => match &h.shape0_mapping {
            Some(m) => m.clone(),
            None => (0..payload_n(p)?).collect(),
        },
````

#### Edit W27: `crates/mr-codec/src/chunked.rs` (replace)

````
    }
    if let [d] = ds {
        return encode_card_strings(header, d, network);
````

````
    }
    if let ([d], false) = (ds, header.is_addendum()) {
        return encode_card_strings(header, d, network);
````

#### Edit W28: `crates/mr-codec/src/chunked.rs` (replace)

````
    if let [d] = ds {
````

````
    if let ([d], false) = (ds, header.is_addendum()) {
````

#### Edit W29: `crates/mr-codec/src/chunked.rs` (replace)

````
                0 => (0..d.n).collect(),
````

````
                0 => header
                    .shape0_mapping
                    .clone()
                    .unwrap_or_else(|| (0..d.n).collect()),
````

#### Edit W30: `crates/mr-codec/src/corpus_m4.rs` (replace)

````
            "a v1 card with the successor flag set",
````

````
            "a successor-flagged card without the path convention (fold J, slice J1)",
````

#### Edit W31: `crates/mr-codec/src/error.rs` (replace)

````
    /// A reserved flag is set on a v1 card (spec §3 "Reserved flags (D)").
    /// The displayed text is exactly the spec's pinned text; the field names
    /// the flag (`"successor"`, or `"floor"` for the bit after the horizon)
    /// and is not displayed.
````

````
    /// The reserved floor flag is set on a v1 card (spec §3 "Reserved flags
    /// (D)"; fold J, slice J1 defines the successor and addendum flags, so
    /// only the floor flag stays reserved). The displayed text is exactly
    /// the spec's pinned text; the field names the flag (`"floor"`, the bit
    /// after the horizon) and is not displayed.
````

#### Step 2's run

```sh
python3 scripts/plan-edits.py design/PLAN_build_fold-j1.md --step W
```

Expected: `plan-edits: applied 31 edit(s) of step W …`.
Then write this step's code (and run its commands) as its "What to build" says. Then run:

```sh
cargo build --locked --all-targets > target/gate/W-build.log 2>&1; echo "build exit $?"
cargo fmt --check; echo "fmt exit $?"
cargo clippy --locked --all-targets -- -D warnings > target/gate/W-clippy.log 2>&1; echo "clippy exit $?"
RUSTDOCFLAGS="-D warnings" cargo doc --locked --workspace --no-deps --document-private-items --all-features > target/gate/W-rustdoc.log 2>&1; echo "rustdoc exit $?"
cargo nextest run --locked --no-fail-fast > target/gate/W.log 2>&1; echo "nextest exit $?"
grep -E '^ +Summary' target/gate/W.log
S=W; python3 - "$S" target/gate/W.log <<'PY'
import re, sys
order = "WCASHVXKP"
s, log = sys.argv[1], sys.argv[2]
t = open("design/PLAN_build_fold-j1.md").read()
t = t[t.index("\n| Row | File | Home |\n|---") + 1:]
t = t[: t.index("\n\n")]
home = dict(re.findall(r"^\| `(fj1_[a-z0-9_]+)` \| `[a-z0-9_]+\.rs` \| ([A-Z]) \|", t, re.M))
fails = set(re.sub(r".*\) ", "", l).strip() for l in open(log) if re.match(r"^ +FAIL \[", l))
fails = {f.split("::")[-1] if "::fj1_" in f else f for f in fails}
bad_old = sorted(f for f in fails if f in home and order.index(home[f]) <= order.index(s))
other = sorted(f for f in fails if f not in home)
print("rows homed at or before", s, "that fail:", bad_old or "none")
print("other failing tests:", other or "none")
print("step-ok" if not bad_old and not other else "step-FAIL")
PY
```

Expected: `build exit 0`, `fmt exit 0`, `clippy exit 0`, `rustdoc exit 0` (CI's `doc` job), `nextest exit 0`
when this step's rows are the last homed rows, else `nextest exit 100`;
the script's last line `step-ok` (every row homed at or before W
passes, every other test of the suite passes, and only rows homed later
fail). Any `step-FAIL`: fix this step's code; a failure that this step's
text does not explain: stop and ask. Then:

```sh
git add -A crates scripts design
git status --short | grep -vE '^(A|M|D)  (crates|scripts|design)/'; echo "unexpected: $?"
git commit -m "GREEN W: fold J slice J1, the wire" -m "Plan design/PLAN_build_fold-j1.md step 2. $(grep -E '^ +Summary' target/gate/W.log | sed 's/^ *//')"
```

Expected: `unexpected: 1` (nothing outside `crates/`, `scripts/` and
`design/`); one commit (add the attribution lines of your system reminder
with `-m`).

### Step 3: GREEN C, the chain in mr-codec (letter C)

#### Items

- Build impact **(2)** (`chain.rs`: `Chain::read`, `Chain::warnings`;
  links, groups and the not-linked texts, live and retired cards, AT7 and a
  forked chain's reading (J1 Q7), AT74, the chain-wide checks and their
  texts, the chain's room, the next free slot; rows `fj1_chain_*` of the
  codec).
- Build impact **(3)**, codec half: `chain::chain_stubs` (the stub set of
  every shape of every card given) and `chain::at10_applies` (AT10's
  trigger), `Error::AddendumPlateNoStub(seat)` (AT10's text). Step X wires
  them into seating (below, *Hand-off to X*).
- Build impact **(28)**, codec half: `chain::report` (AT8, AT9, its dropped
  and new forms, "its chain card was not given", the kind of *Which kind a
  reader sees*), which `decode`, `export` and `create --supersedes` call.
- The codec half of `fj1_add_chain_checks_on_new_card` (its cases are
  `fj1_codec::hand::wide_check_cases`, shared by `#[path]`).

#### What exists (at `53113fef`)

No successor/addendum chain type: every `chain` identifier in mr-codec is
the BIP-32 chain index (`eval.rs` L775 `with_chain`, L782 `chain_layout`,
L841 the formula), BIP-85 (`bip85.rs` L136 `ChainLink`, L160 `chain`) or
export's `chain_text`. `plates::CardStubSet` L931 (`pub shapes:
Vec<ShapeStubs>`, `of_card` L955, `matched_by` L964); seating takes the
card's stubs at `seating.rs` L2387 (surplus test) and L2432
(`check_stubs_on`), and keeps them for mint commands at L2471/L4390.
`identity::shape_block` L278 (B_k). `header::letter_char` L1768.

#### What to build

C is the edit blocks C1 (`card::round_of` made `pub(crate)`) and C2-C10
(the bodies of `crates/mr-codec/src/chain.rs`, replacing RED's `todo!()`s
and adding private helpers). The algorithm, for review and for the steps
that call it (every index is a position in `cards`, the positional card
first, then each `--card` in the order given):

0. **A card given twice** (J1 plan review r2 s1-3 I-1, owner ruling
   2026-10-15 R6; FOLLOWUPS `mr-fold-j1-card-given-twice`): a card whose
   digest equals an earlier card's is that card given again (`dup_of(i)`,
   its first copy's index). It has no link and no link targets it; its
   group, retired state and live base cards are its first copy's; AT7,
   AT74, the chain-wide checks, `live_bases()`, the layout and `report`'s
   chain shapes skip it. No text names it.
1. **Links** (spec §5d *Links*): a successor links to the first other card
   given whose digest is its `pred_digest`; an addendum to the first other
   **base** card (a first card or a successor) whose set id is its
   `parent_set_id`, else to the first successor given whose `pred_set_id`
   is its `parent_set_id`. `link_of(i)`; `links()` = every (i, link) pair,
   by i ascending (the newer card's order given).
2. **Groups**: union-find over the links, each group ascending, groups
   ordered by their lowest index.
3. **Not linked** (`Chain::read`'s only `Err`; `read_all` never refuses):
   with two or more groups, the named card is the lowest index whose group
   has one card, else the lowest index outside card 0's group; the text is
   `NotLinkedNames` with "card <pred digest>" / "set <parent set id>" for a
   later card, `NotLinkedFirst` for a first card. (TRACE's r4 I-3 fix: `mr
   verify X --card N` names <dX>, `mr verify N --card X` names <dN>.)
4. **Retired**: a base card some given successor links to; an addendum
   linked to its parent when that parent is retired; an addendum linked
   through a successor's `pred_set_id` (its parent is that successor's
   predecessor); an addendum linked to nothing given is not retired (a card
   read alone is its own live chain). `live_bases()`: base cards not
   retired, in order. `live_bases_of(i)`: for a live base, itself; for a
   live addendum, its parent; for a retired card, every live base reached
   by walking forward over successor links (a retired addendum walks to
   what it links to), ascending; `live_base_of(i)` the first (AT6's <d'>,
   and <d1>'s chain on a forked chain).
5. **Findings** (`warnings()`), in this order: (a) AT7, per predecessor
   digest in the order its first successor was given, naming that
   successor and the next one given with the same `pred_digest` (a third
   is not named); the predecessor need not be given. (b) AT74, per base
   card given (live or retired) in the order given, over the addenda whose
   parent given is that card (linked by set id), ordered by (σ_base, index):
   y starts at the base card's Σ S_k; x > y is `SlotGap`, x < y
   `SlotOverlap` naming the previous addendum (the base card itself when
   the first addendum overlaps it); then y = x + that addendum's Σ S_k
   (spec: "the previous addendum's σ_base + its Σ S_k"); every failing
   addendum is a finding. Addenda linked through a successor's
   `pred_set_id` have no base card given and are not checked. (c) The
   chain-wide checks, per live base card in the order given, over that
   base card and its live addenda in (σ_base, index) order (the chain's σ
   order: the base's shapes by k, then each addendum's), each check's first
   failure only: 1 shapes > 8; 2 card seats = the base card's m + Σ n_new
   of its live addenda > 32 (Q11 = A); 3 each addendum with n_new ≥ 1
   whose first new seat m − n_new differs from the running next seat
   (start: the base card's m; after each addendum: max(next, its m));
   4 the base card's hot seat (`chain::hot_seat`: the seat whose letter is
   its bundle list's child entry's child letter) used by shapes of two
   cards: the first such shape in σ order and the first later one on
   another card; 5 two shapes on different cards with equal B_k
   (`identity::shape_block`), the pair with the lowest later index, then
   the lowest earlier one; 6 for Fingerprints then Pubkeys, card seats
   ascending, the first shape (σ order) that uses the seat against each
   later shape on another card: presence differs → `TlvMissing` (the shape
   that has the entry first), values differ → `TlvDiffers`; 7 per live
   addendum in σ order: each seat i < its m against the card that set it
   (the base card for i < its m, else the earlier addendum whose new seats
   cover i; none given: skipped), letter then round; then the purpose
   number, S_total and the horizon against the base card; a round prints
   as its number, a letter as one capital, an absent horizon as "none".
   `create` reads `[given cards…, new card]` so a failing check names the
   new card (spec §5d: "each text naming the new card by its digest").
6. **Layout** (AT1/AT2's <r>, `next_free_slot`, `next_seat`), for card 0's
   live chain: L = card 0 when it is a live base, else `live_base_of(0)`.
   With L: the room is S_total − (σ_base + Σ S_k) of L's last live addendum
   in (σ_base, index) order, or L's own room when it has none given;
   `next_free_slot` = Σ S_k of L + Σ S_k of its live addenda (the spec's
   sum); `next_seat` = the largest m over L and its live addenda. Without
   L (an addendum given without its chain): its own S_total − (σ_base +
   Σ S_k), σ_base + Σ S_k, its m. Saturating at 0.
7. **`room_line(chain, cards)`**: `None` when the room is 0; AT2 with the
   addendum's `parent_set_id` when card 0 is an addendum (spec: "<parent
   set id> the addendum's `parent_set_id`", also on a retired addendum:
   FOLLOWUPS r1 M-3 stays Minor); else AT1 with the set id of card 0, or of
   `live_base_of(0)` when card 0 is retired (TRACE
   `fj1_chain_forked_chain_reading`: `decode N --card S --card S′` names
   <idS>).
8. **`report(cards, succ)`**: `None` unless `cards[succ]` is a successor
   and the card whose digest is its `pred_digest` (the predecessor P) is
   given (FOLLOWUPS r2 M-1's reading: no kind and no carried-shape line
   without P). Kind: room when P has no path convention or every card seat
   below min(m_P, m_succ) has a higher round on the successor; else
   carry-over. The chain shapes: P's shapes, then the given addenda whose
   parent given is P in (σ_base, index) order, each with its first chain
   slot (`Header::base(k)`, which W makes σ_base-aware). Per successor
   shape k in order: carry-over → the chain shape whose first slot equals
   the successor's `base(k)`; none → "its chain card was not given"; found
   → AT8 when no seat of shape k differs (letter or round, or a seat past
   the holder's m) between the holder card and the successor, else AT9.
   Room → the first chain shape not yet replaced with the same display id
   (AT9), none → "new on this card". Then every chain shape not replaced,
   in σ order, AT9's dropped form. `Report.carried` lists the AT8 shapes
   for `export`'s carried-shape line.
9. **`chain_stubs(cards)`**: every `CardStubSet::of_card(c).shapes`
   concatenated, cards in order. **`at10_applies(cards)`**: card 0 is an
   addendum and no card given is a base card whose set id is its
   `parent_set_id`.

**Hand-off to X (seating; the codec half of (3) is done here).** In
`seating.rs` `Seater::new` (L2385-2440 at `53113fef`): the surplus-plate
test (L2387-2416) and `check_stubs_on` (L2432) must match against the
chain's stub set (`chain::chain_stubs` of the run's cards) in a chain run,
while `stubs: stub` (L2471, mint commands through `for_seat`) stays the
positional card's own; and when the run's `at10_applies`, right before
`check_stubs_on` and after the surplus filter and the no-seat-path filter
(`owned`), a plate in `owned` that the chain set does not match refuses the
run with `Error::AddendumPlateNoStub(i)`, `i` the lowest card seat whose
path (`paths`) one such plate is at, whatever the order of `--keys` and
`--accept-stub-mismatch` (FOLLOWUPS r4 M-5: the literal reading). Step X
chooses how the cards reach `SeatingCard`/`SeatingInputs`.

#### Texts (for chain_text.rs)

Every text of this section is in edit **D116**, which creates
`crates/mr-codec/src/chain_text.rs` with a two-line module doc and these
functions, each copied from the spec (the line cited in its `///` at the
`plan/fold-j1` head): `not_linked_names`, `not_linked_first`, `at7`,
`at74_gap`, `at74_overlap(…, remedy)` (the room-successor form drops "; a
room successor (`--supersedes … --room`) given every card moves both"),
`chain_shapes`, `chain_seats`, `new_seats_start(…, room_successor)` (with
J1 Q8's ending "; a room successor cannot absorb both: start a new seed
set, giving every card of this set as `--sibling`"),
`hot_seat_two_cards`, `same_shape`, `tlv_missing`, `tlv_differs`,
`repeats`, `at1`, `at2`, `at8`, `at9`, `at9_dropped`, `at9_new`,
`at9_not_given`, `at10`. Other sections append their texts after D116's.
The eight decode texts and AT10's error are `Error` variants (D102):
`SuccessorAndAddendum`, `AddendumWithoutShapeTable`,
`SuccessorWithoutConvention`, `AddendumWithoutConvention`,
`AddendumWithBundle`, `SigmaBaseZero`, `AddendumSlotsBeyondTotal { total,
first, last }`, `AddendumNewSeats { n_new, m }`, `AddendumPlateNoStub(u8)`
(its text `chain_text::at10`). Compiled: see *Machine checks*.

#### Rows homed here

| Row | File | Decided beyond TRACE's text | Helper |
|---|---|---|---|
| `fj1_hdr_grammar_link_fields` | `fj1_wire.rs` | the spec writer `fj1_codec::Spec` written in the test; positions checked on the bit string (no horizon: the link starts at bit 11) | `f::spec`, `f::header`, `f::card` |
| `fj1_hdr_both_flags_refused` | `fj1_wire.rs` | the truncated case is a hand-written 3 + 3 bits, padded | `f::spec`, `f::W` |
| `fj1_hdr_addendum_without_shape_table_refused` | `fj1_wire.rs` | — | `f::spec("A")`, `shape_table = None` |
| `fj1_hdr_link_without_convention_refused` | `fj1_wire.rs` | — | |
| `fj1_hdr_addendum_bundle_flag_refused` | `fj1_wire.rs` | the one-entry list is `fj1_codec::child_bundle(1, 6)` | |
| `fj1_hdr_sigma_base_zero_refused` | `fj1_wire.rs` | — | |
| `fj1_hdr_addendum_s_total_below_slots_refused` | `fj1_wire.rs` | — | |
| `fj1_hdr_addendum_n_new_above_m_refused` | `fj1_wire.rs` | — | |
| `fj1_hdr_floor_flag_still_refused` | `fj1_wire.rs` | — | |
| `fj1_hdr_addendum_shape0_rules_4_and_9` | `fj1_wire.rs` | rule 9's card: `fj1_codec::raw_addendum` of N, σ_base 2, n_new 1, seat map B, C, F, G, template `tr(@0,{pk(@1),pk(@2)})` on card seats 1, 3, 0 (the leaves on 3, 0); canonical 1, 0, 3 decodes | `f::raw_addendum` |
| `fj1_hdr_addendum_rule_5_new_seats_only` | `fj1_wire.rs` | — | |
| `fj1_hdr_addendum_m_from_shapes` | `fj1_wire.rs` | A's spec header with the seat map left out (seat = letter) | |
| `fj1_hdr_addendum_m_is_highest_mapped_plus_one` | `fj1_wire.rs` | AM is `raw_addendum(N, 2, 0, …)` with `wsh(multi(1,@0,@1))` on seats 0, 1 | |
| `fj1_id_link_fields_in_set_id_and_digest` | `fj1_wire.rs` | "S with the link fields zeroed" is S's spec header with both ids zero; the bit flipped is pred_digest's last bit | |
| `fj1_id_addendum_shape0_display_id` | `fj1_wire.rs` | B_0 hashed in the test with `sha2`; N's ids are the literals measured at `53113fef` (`1160cd94`, `8ab2d409`) | |
| `fj1_hdr_identity_matches_independent_script` | `fj1_wire.rs` | every (e, s) of the script's `chains` is checked on `Evaluator::chain_layout` (the six cards have no epoch axis, so only e = 0 is a member, also checked with `member`) | `fj1_codec` |
| `fj1_first_card_bytes_unchanged` | `fj1_guard.rs` | written in full at RED by edit E104 (step 1.4); passes at RED and must keep passing | |
| `fj1_chain_links_and_groups` | `fj1_chain.rs` | — | |
| `fj1_chain_live_and_retired` | `fj1_chain.rs` | — | |
| `fj1_chain_wide_checks_texts` | `fj1_chain.rs` | the 11 cases of `wide_check_cases(N)` (one per check; check 6 and 7 several forms); the purpose number's form through `chain_text::repeats` (Q12: version 0 decodes one purpose number, so the form is pinned on `chain_text::repeats` alone; the check stays) | `f::wide_check_cases` |
| `fj1_add_chain_checks_on_new_card` (codec half; the row is step A's) | `fj1_add.rs` | the CLI fixture N decoded, `fj1_common::hand::wide_check_cases(&n)`, each `Chain::read(&cards).unwrap().warnings()[0]` equal to the text, the failing card last; `fj1_common/mod.rs` declares `#[allow(dead_code)] #[path = "../../../mr-codec/tests/fj1_codec/hand.rs"] pub mod hand;` (checked: compiles and passes in `cli_tests` with the CLI-made N) | |

`fj1_first_card_bytes_unchanged` (guard, edit E104, written at RED): it
remakes each guard card of E104's `guard_cards()` at HEAD and compares its
bytes, set id, digest and display ids with
`crates/mr-cli/tests/fj1_base/cards.json`, which `fj1_capture_base` wrote at
step 1.5, and `fold_i_identity.json`'s SHA-256 with the same file's
`fold_i_identity_sha256`. Step 3 changes nothing for it.

#### The step's edit blocks

Step 1 applies L1, the Header-literal script, D101-D131 and the identity
script (step 1.1-1.3); step 2 applies W1-W31 and runs the `mr vectors`
command of *What to build* 6; this step applies C1-C10. Nothing else.

#### Stop questions

This step's questions are in §3.2 (Q10, Q11, Q12).


#### Author choices

- Tie-breaks taken from the spec's "first card given" convention: a link's
  target is the first matching card given (this decides deferred minor
  r1 M-15: an addendum on a forked chain whose parent is not given links
  to the first successor given whose `pred_set_id` matches; every outcome
  fails closed, so it stays Minor); addenda of one σ_base sort in the order
  given (room, contiguity, σ order); the not-linked singleton is the lowest
  index; AT7 names the first two successors of a predecessor.
- AT74's x < y on the first addendum names the base card (unreachable from
  `create`, which computes σ_base).
- Contiguity skips addenda linked only through a successor's
  `pred_set_id` (no base card given to measure against).
- Canonical rule 1's convention texts before rule 2's at bit 5 (TRACE
  `fj1_hdr_link_without_convention_refused` pins it; deferred minor r1
  M-4 is decided by that row and stays Minor).
- `Chain` fields, `ChainError` variant names, `Kind`, `Carried`, `Report`,
  `hot_seat`, `chain_stubs`, `at10_applies`, `Chain::read_all`,
  `links()`, `live_bases_of`, `is_empty`; `Header::is_addendum` /
  `is_successor`; constants `LINK_ID_BITS`, `SIGMA_BASE_BITS`,
  `NEW_SEAT_BITS`; the test helper `fj1_codec` (`Spec`, `Block`, `RawLink`,
  `W`, `raw_addendum`, `child_bundle`, `hand::{Hand, addendum_of,
  wide_check_cases}`); new seats' fake fingerprints `[0xA0 + s, 0, 0, 1]`.
- The successor vector keeps its name; its note changes.

#### Not covered

- Rows of other steps that read `chain::*` (V, X, A, S, H) were not built;
  only their codec inputs here are tested.
- `chain::report` is exercised only by a probe on S/SA/R (lines equal to
  TRACE's `fj1_decode_report_carried_and_swept` texts); its rows are V's
  and S's.
- Check 4 (hot seat) is tested on a hand-built hot base card, not on HN.
- CI's macOS job and the regtest job were not run.

#### Machine checks (run by this section's author)

(The section author's pre-merge run, kept as a record; its letters and
counts predate step 1's final letters L, D, E and are not expected output.)

- Throwaway worktrees `/scratch/code/shibboleth/mr-plan-j1-sec-wc` (the
  code written) and `/scratch/code/shibboleth/mr-plan-j1-sec-wc2` (the
  blocks applied to `53113fef` + the lead's skeleton with
  `scripts/plan-edits.py`), toolchain 1.85.0 (`clippy 0.1.85`).
- Step R: `plan-edits: applied 21 edit(s) of step R to 14 file(s)`, the
  script wrote the JSON; `cargo fmt --check` clean; `cargo clippy --locked
  --all-targets -- -D warnings` exit 0; `cargo nextest run --locked
  --no-fail-fast`: `3755 tests run: 3732 passed, 23 failed, 33 skipped`,
  the 23 being the 16 `fj1_wire` rows, the 3 `fj1_chain` rows,
  `m4_hdr_reserved_successor_flag`, `m4_hdr_corpus_refusal_kinds`,
  `m4_hdr_corpus_family` and `fi_card_canon_1_successor_addendum_floor_refused`
  (and no other test: `every_test_file_is_listed`, `corpus_drift_gate` and
  `m9_guard_separators_error_display` pass).
- Step W: `applied 31 edit(s) of step W to 6 file(s)`; the vectors command
  changed exactly the one file; fmt clean, clippy exit 0; nextest `3755
  tests run: 3752 passed, 3 failed` (the three `fj1_chain` rows).
- Step C: `applied 10 edit(s) of step C to 2 file(s)`; fmt clean, clippy
  exit 0; nextest `3755 tests run: 3755 passed, 33 skipped`; `cargo test
  --locked --doc` exit 0; `python3 scripts/fold-j1-identity.py --check`:
  "matches (6 cards)"; `diff -r` of the two worktrees' `crates/`: no
  difference (the blocks reproduce the code written).
- D122-D131 applied to a copy of `plan/fold-j1`'s TRACE, spec and
  allowlist: `applied 10 edit(s) of step R to 2 file(s)`;
  `trace-quote-check.py`: `192 rows with a quote the spec does not hold
  (194 pieces: 0 new, 194 allowlisted); 0 stale allowlist entries; 0
  unparsed` (5 fewer than the branch's 197/199).
- The identity script reproduces N's set id `90ecb16b70a1bf19`, digest
  `f79525197a3787c2` and display ids measured from `mr create` at
  `53113fef`; the build reproduces all six cards' header bits, set ids,
  digests, display ids and chain indexes.
- The shared `hand.rs` compiles in `cli_tests` by `#[path]` and its 11
  cases pass with the CLI-made N's strings (probe, removed).
- Counts here are of the codec and CLI binaries at `53113fef` with only this
  section's R part; the lead's other R rows change the totals.

#### The edits of step 3 (letter C)

#### Edit C1: `crates/mr-codec/src/card.rs` (replace)

````
fn round_of(rounds: Option<&[SeatRound]>, seat: u8) -> u32 {
````

````
pub(crate) fn round_of(rounds: Option<&[SeatRound]>, seat: u8) -> u32 {
````

#### Edit C2: `crates/mr-codec/src/chain.rs` (replace)

````
use crate::chain_text;

````

````
use crate::chain_text;
use crate::header::{AccountSeed, BundleEntry, CardLink, letter_char};

````

#### Edit C3: `crates/mr-codec/src/chain.rs` (replace)

````
    warnings: Vec<ChainError>,
    /// The chain's room for the positional card.
````

````
    warnings: Vec<ChainError>,
    /// The not-linked refusal, when the cards form more than one group.
    not_linked: Option<ChainError>,
    /// The chain's room for the positional card.
````

#### Edit C4: `crates/mr-codec/src/chain.rs` (replace)

````
    pub fn read(cards: &[Card]) -> Result<Chain, ChainError> {
        let _ = cards;
        todo!("fold J J1 step C")
    }
````

````
    pub fn read(cards: &[Card]) -> Result<Chain, ChainError> {
        let chain = Chain::read_all(cards);
        match chain.not_linked.clone() {
            Some(e) => Err(e),
            None => Ok(chain),
        }
    }
````

#### Edit C5: `crates/mr-codec/src/chain.rs` (replace)

````
        let _ = cards;
        todo!("fold J J1 step C")
````

````
        let n = cards.len();
        let base: Vec<bool> = cards.iter().map(|c| !c.header.is_addendum()).collect();
        // A card given twice (J1 plan review r2 s1-3 I-1, owner ruling
        // 2026-10-15 R6): a card whose digest equals an earlier card's is
        // that card given again, read once.
        let dup: Vec<Option<usize>> = (0..n)
            .map(|i| (0..i).find(|&j| cards[j].digest() == cards[i].digest()))
            .collect();
        // Links (spec §5d *Links*): a successor to the card whose digest is
        // its `pred_digest`; an addendum to the base card whose set id is
        // its `parent_set_id`, else to a successor whose `pred_set_id` is;
        // the first such card in the order given. A copy links to nothing
        // and no card links to a copy.
        let link: Vec<Option<usize>> = (0..n)
            .map(|i| match cards[i].header.link {
                _ if dup[i].is_some() => None,
                Some(CardLink::Successor { pred_digest, .. }) => (0..n).find(|&j| {
                    j != i && dup[j].is_none() && *cards[j].digest().as_bytes() == pred_digest
                }),
                Some(CardLink::Addendum { parent_set_id, .. }) => (0..n)
                    .find(|&j| {
                        j != i
                            && dup[j].is_none()
                            && base[j]
                            && *cards[j].set_id().as_bytes() == parent_set_id
                    })
                    .or_else(|| {
                        (0..n).find(|&j| {
                            j != i
                                && dup[j].is_none()
                                && matches!(cards[j].header.link,
                                    Some(CardLink::Successor { pred_set_id, .. })
                                        if pred_set_id == parent_set_id)
                        })
                    }),
                None => None,
            })
            .collect();
        // Linked groups: either direction, any number of links.
        let mut group: Vec<usize> = (0..n).collect();
        fn root(g: &mut [usize], i: usize) -> usize {
            let mut r = i;
            while g[r] != r {
                r = g[r];
            }
            g[i] = r;
            r
        }
        for (i, l) in link.iter().enumerate() {
            if let Some(j) = *l {
                let (a, b) = (root(&mut group, i), root(&mut group, j));
                let (lo, hi) = (a.min(b), a.max(b));
                group[hi] = lo;
            }
        }
        for i in 0..n {
            group[i] = root(&mut group, i);
        }
        // A copy is in its first copy's group (its first copy comes first).
        for i in 0..n {
            if let Some(o) = dup[i] {
                group[i] = group[o];
            }
        }
        // Retired (spec §5d *Live and retired*): a base card a given
        // successor names, and an addendum whose parent is retired (its link
        // a retired base card, or a successor through its `pred_set_id`).
        let names_it =
            |b: usize| (0..n).any(|j| link[j] == Some(b) && cards[j].header.is_successor());
        let mut retired: Vec<bool> = (0..n)
            .map(|i| match (base[i], link[i]) {
                (true, _) => names_it(i),
                // Its parent given: retired with it.
                (false, Some(t)) if parent_is(cards, i, t) => names_it(t),
                // Linked through a successor's `pred_set_id`: its parent
                // is that successor's predecessor, which it replaced.
                (false, Some(_)) => true,
                // Linked to no card given: a card read alone is its own
                // live chain.
                (false, None) => false,
            })
            .collect();
        for i in 0..n {
            if let Some(o) = dup[i] {
                retired[i] = retired[o];
            }
        }
        // Each card's live base cards, in the order given.
        let mut live_of: Vec<Vec<usize>> = vec![Vec::new(); n];
        for (i, out) in live_of.iter_mut().enumerate() {
            let mut seen = vec![false; n];
            let mut stack = vec![i];
            let mut found = Vec::new();
            while let Some(c) = stack.pop() {
                if std::mem::replace(&mut seen[c], true) {
                    continue;
                }
                if base[c] && !retired[c] {
                    found.push(c);
                    continue;
                }
                if base[c] {
                    // Retired: every successor that names it.
                    stack.extend((0..n).filter(|&j| link[j] == Some(c) && base[j]));
                } else if let Some(t) = link[c] {
                    stack.push(t);
                }
            }
            found.sort_unstable();
            *out = found;
        }
        for i in 0..n {
            if let Some(o) = dup[i] {
                live_of[i] = live_of[o].clone();
            }
        }
        let mut chain = Chain {
            link,
            group,
            base,
            retired,
            warnings: Vec::new(),
            not_linked: None,
            room: 0,
            next_slot: 0,
            next_seat: 0,
            live_of,
            dup,
        };
        chain.not_linked = chain.not_linked_error(cards);
        chain.warnings = chain.findings(cards);
        chain.layout(cards);
        chain
````

#### Edit C6: `crates/mr-codec/src/chain.rs` (replace)

````
    let _ = (chain, cards);
    todo!("fold J J1 step C")
````

````
    let c = cards.first()?;
    if chain.room() == 0 {
        return None;
    }
    Some(match c.header.link {
        Some(CardLink::Addendum { parent_set_id, .. }) => {
            chain_text::at2(chain.room(), &hex8(&parent_set_id))
        }
        _ => {
            let live = if chain.is_retired(0) {
                chain.live_base_of(0).unwrap_or(0)
            } else {
                0
            };
            chain_text::at1(chain.room(), &cards[live].set_id().to_hex())
        }
    })
````

#### Edit C7: `crates/mr-codec/src/chain.rs` (replace)

````
    let _ = card;
    todo!("fold J J1 step C")
````

````
    card.header.bundle.iter().flatten().find_map(|e| match e {
        BundleEntry::Account {
            seed: AccountSeed::Letter { child: Some(c), .. },
            ..
        } => card
            .seat_letters
            .iter()
            .position(|&l| l == c.child_letter)
            .map(|i| i as u8),
        _ => None,
    })
````

#### Edit C8: `crates/mr-codec/src/chain.rs` (replace)

````
    let _ = (cards, succ);
    todo!("fold J J1 step C")
````

````
    let s = cards.get(succ)?;
    let Some(CardLink::Successor { pred_digest, .. }) = s.header.link else {
        return None;
    };
    let p =
        (0..cards.len()).find(|&j| j != succ && *cards[j].digest().as_bytes() == pred_digest)?;
    let pred = &cards[p];
    // The kind (spec §5d *Which kind a reader sees*).
    let common = m(pred).min(m(s)) as u8;
    let kind = if !pred.header.path_convention || (0..common).all(|i| round(s, i) > round(pred, i))
    {
        Kind::Room
    } else {
        Kind::CarryOver
    };
    // The chain shapes given, in σ order: (card, k, first chain slot).
    // A card given twice counts once (J1 plan review r2 s1-3 I-1, R6).
    let mut addenda: Vec<usize> = (0..cards.len())
        .filter(|&a| {
            cards[a].header.is_addendum()
                && parent_is(cards, a, p)
                && (0..a).all(|j| cards[j].digest() != cards[a].digest())
        })
        .collect();
    addenda.sort_by_key(|&a| (sigma_base(&cards[a]), a));
    let chain: Vec<(usize, usize, u16)> = std::iter::once(p)
        .chain(addenda)
        .flat_map(|c| (0..cards[c].shape_count()).map(move |k| (c, k, cards[c].header.base(k))))
        .collect();
    let id = |c: usize, k: usize| {
        cards[c]
            .shape(k)
            .map(|x| x.display_hex())
            .unwrap_or_default()
    };
    let mut replaced = vec![false; chain.len()];
    let mut lines = Vec::new();
    let mut carried = Vec::new();
    for k in 0..s.shape_count() {
        let my = id(succ, k);
        let hit = match kind {
            Kind::CarryOver => {
                let slot = s.header.base(k);
                chain.iter().position(|x| x.2 == slot)
            }
            Kind::Room => {
                (0..chain.len()).find(|&x| !replaced[x] && id(chain[x].0, chain[x].1) == my)
            }
        };
        let Some(x) = hit else {
            lines.push(match kind {
                Kind::CarryOver => chain_text::at9_not_given(k, &my),
                Kind::Room => chain_text::at9_new(k, &my),
            });
            continue;
        };
        replaced[x] = true;
        let (c, j, _) = chain[x];
        let holder = cards[c].digest().to_hex();
        let changed = s
            .shape(k)
            .map(|sh| sh.seats())
            .unwrap_or_default()
            .iter()
            .any(|&i| {
                usize::from(i) >= m(&cards[c])
                    || cards[c].seat_letters[usize::from(i)] != s.seat_letters[usize::from(i)]
                    || round(&cards[c], i) != round(s, i)
            });
        if kind == Kind::CarryOver && !changed {
            lines.push(chain_text::at8(k, &my, &holder));
            carried.push(Carried {
                k,
                id: my,
                holder,
                j,
            });
        } else {
            lines.push(chain_text::at9(k, &my, j, &holder));
        }
    }
    for (x, &(c, j, _)) in chain.iter().enumerate() {
        if !replaced[x] {
            lines.push(chain_text::at9_dropped(
                j,
                &id(c, j),
                &cards[c].digest().to_hex(),
            ));
        }
    }
    Some(Report {
        kind,
        lines,
        carried,
    })
````

#### Edit C9: `crates/mr-codec/src/chain.rs` (replace)

````
pub fn chain_stubs(cards: &[Card]) -> Result<crate::plates::CardStubSet, crate::Error> {
    let _ = cards;
    todo!("fold J J1 step C")
}
````

````
pub fn chain_stubs(cards: &[Card]) -> Result<crate::plates::CardStubSet, crate::Error> {
    let mut shapes = Vec::new();
    for c in cards {
        shapes.extend(crate::plates::CardStubSet::of_card(c)?.shapes);
    }
    Ok(crate::plates::CardStubSet { shapes })
}
````

#### Edit C10: `crates/mr-codec/src/chain.rs` (replace)

````
    let _ = cards;
    todo!("fold J J1 step C")
}
````

````
    match cards.first().and_then(|c| c.header.link) {
        Some(CardLink::Addendum { parent_set_id, .. }) => !cards
            .iter()
            .any(|c| !c.header.is_addendum() && *c.set_id().as_bytes() == parent_set_id),
        _ => false,
    }
}

/// Whether card `t` is addendum `i`'s parent: a base card whose set id is
/// its `parent_set_id`.
fn parent_is(cards: &[Card], i: usize, t: usize) -> bool {
    matches!(cards[i].header.link,
        Some(CardLink::Addendum { parent_set_id, .. })
            if !cards[t].header.is_addendum() && *cards[t].set_id().as_bytes() == parent_set_id)
}

/// An addendum's `σ_base` (0 on a base card).
fn sigma_base(c: &Card) -> u16 {
    match c.header.link {
        Some(CardLink::Addendum { sigma_base, .. }) => u16::from(sigma_base),
        _ => 0,
    }
}

/// An addendum's `n_new` (0 on a base card).
fn n_new(c: &Card) -> usize {
    match c.header.link {
        Some(CardLink::Addendum { n_new, .. }) => usize::from(n_new),
        _ => 0,
    }
}

/// Σ S_k of a card.
fn slot_sum(c: &Card) -> u16 {
    u16::try_from(c.header.slot_sum()).unwrap_or(u16::MAX)
}

/// A card's m.
fn m(c: &Card) -> usize {
    c.seat_letters.len()
}

/// Seat `i`'s round on a card.
fn round(c: &Card, i: u8) -> u32 {
    crate::card::round_of(c.header.rounds.as_deref(), i)
}

fn hex8(b: &[u8; 8]) -> String {
    bitcoin::hex::DisplayHex::to_lower_hex_string(&b[..])
}

impl Chain {
    /// The addenda given whose parent given is base card `b`, in σ_base
    /// order (two with one σ_base in the order given).
    fn addenda_of(&self, cards: &[Card], b: usize) -> Vec<usize> {
        let mut v: Vec<usize> = (0..cards.len())
            .filter(|&a| {
                !self.base[a]
                    && self.dup[a].is_none()
                    && self.link[a] == Some(b)
                    && parent_is(cards, a, b)
            })
            .collect();
        v.sort_by_key(|&a| (sigma_base(&cards[a]), a));
        v
    }

    /// Spec §5d *Not linked*: with more than one linked group, the first
    /// card in the order given linked to no other card given, or, when
    /// each is linked to another, the first card outside the positional
    /// card's group.
    fn not_linked_error(&self, cards: &[Card]) -> Option<ChainError> {
        let groups = self.groups();
        if groups.len() < 2 {
            return None;
        }
        let i = groups
            .iter()
            .filter(|g| g.len() == 1)
            .map(|g| g[0])
            .min()
            .unwrap_or_else(|| {
                (0..cards.len())
                    .find(|&i| self.group[i] != self.group[0])
                    .expect("two groups")
            });
        let card = cards[i].digest().to_hex();
        Some(match cards[i].header.link {
            Some(CardLink::Successor { pred_digest, .. }) => ChainError::NotLinkedNames {
                card,
                names: format!("card {}", hex8(&pred_digest)),
            },
            Some(CardLink::Addendum { parent_set_id, .. }) => ChainError::NotLinkedNames {
                card,
                names: format!("set {}", hex8(&parent_set_id)),
            },
            None => ChainError::NotLinkedFirst { card },
        })
    }

    /// AT7, AT74 and the chain-wide checks, in [`Chain::warnings`]'s order.
    fn findings(&self, cards: &[Card]) -> Vec<ChainError> {
        let n = cards.len();
        let d = |i: usize| cards[i].digest().to_hex();
        let mut out = Vec::new();
        // AT7: per predecessor digest, the first two successors given.
        let succ: Vec<usize> = (0..n)
            .filter(|&i| cards[i].header.is_successor() && self.dup[i].is_none())
            .collect();
        let mut done: Vec<[u8; 8]> = Vec::new();
        for &a in &succ {
            let Some(CardLink::Successor { pred_digest, .. }) = cards[a].header.link else {
                continue;
            };
            if done.contains(&pred_digest) {
                continue;
            }
            done.push(pred_digest);
            if let Some(&b) = succ.iter().find(|&&b| {
                b > a
                    && matches!(cards[b].header.link,
                        Some(CardLink::Successor { pred_digest: p, .. }) if p == pred_digest)
            }) {
                out.push(ChainError::TwoSuccessors {
                    pred: hex8(&pred_digest),
                    first: d(a),
                    second: d(b),
                });
            }
        }
        // AT74: per base card given, in the order given.
        for b in (0..n).filter(|&b| self.base[b] && self.dup[b].is_none()) {
            let mut y = slot_sum(&cards[b]);
            let mut prev: Option<usize> = None;
            for a in self.addenda_of(cards, b) {
                let x = sigma_base(&cards[a]);
                match x.cmp(&y) {
                    std::cmp::Ordering::Greater => {
                        out.push(ChainError::SlotGap { x, card: d(a), y });
                    }
                    std::cmp::Ordering::Less => out.push(ChainError::SlotOverlap {
                        x,
                        card: d(a),
                        y,
                        other: d(prev.unwrap_or(b)),
                    }),
                    std::cmp::Ordering::Equal => {}
                }
                y = x + slot_sum(&cards[a]);
                prev = Some(a);
            }
        }
        // The chain-wide checks, per live chain in the order its base card
        // was given; the first failing pair per check.
        for b in self.live_bases() {
            let mut members = vec![b];
            members.extend(self.addenda_of(cards, b));
            out.extend(wide_checks(cards, &members));
        }
        out
    }

    /// The room, the next free slot and the next seat of the positional
    /// card's live chain (spec §5d *The room signal*, *The addendum*).
    fn layout(&mut self, cards: &[Card]) {
        if cards.is_empty() {
            return;
        }
        let live = if self.base[0] && !self.retired[0] {
            Some(0)
        } else {
            self.live_base_of(0)
        };
        match live {
            Some(b) => {
                let addenda = self.addenda_of(cards, b);
                self.room = match addenda.last() {
                    Some(&a) => {
                        let c = &cards[a];
                        c.header
                            .s_total()
                            .saturating_sub(sigma_base(c) + slot_sum(c))
                    }
                    None => cards[b].header.room,
                };
                self.next_slot =
                    slot_sum(&cards[b]) + addenda.iter().map(|&a| slot_sum(&cards[a])).sum::<u16>();
                self.next_seat = std::iter::once(b)
                    .chain(addenda)
                    .map(|i| m(&cards[i]))
                    .max()
                    .unwrap_or(0) as u8;
            }
            None => {
                // An addendum read without its chain is its own live chain.
                let c = &cards[0];
                self.room = c
                    .header
                    .s_total()
                    .saturating_sub(sigma_base(c) + slot_sum(c));
                self.next_slot = sigma_base(c) + slot_sum(c);
                self.next_seat = m(c) as u8;
            }
        }
    }
}

/// A shape (card, k) that uses a seat, with its TLV entry there.
type TlvUse = ((usize, usize), Option<Vec<u8>>);

/// The chain-wide checks 1 to 7 over one live chain: `members` the live
/// base card, then its live addenda in σ_base order (spec §5d *Chain-wide
/// checks*).
fn wide_checks(cards: &[Card], members: &[usize]) -> Vec<ChainError> {
    let d = |i: usize| cards[i].digest().to_hex();
    let b = members[0];
    let addenda = &members[1..];
    // The chain's shapes in σ order: (card, k).
    let shapes: Vec<(usize, usize)> = members
        .iter()
        .flat_map(|&c| (0..cards[c].shape_count()).map(move |k| (c, k)))
        .collect();
    let seats_of = |(c, k): (usize, usize)| -> Vec<u8> {
        cards[c].shape(k).map(|s| s.seats()).unwrap_or_default()
    };
    let mut out = Vec::new();
    // 1.
    if shapes.len() > 8 {
        out.push(ChainError::TooManyShapes(shapes.len()));
    }
    // 2. "Card seats" of a chain (J1 plan Q11 = A): the live base card's m
    // plus Σ n_new of its live addenda, overlapping addenda counted twice (the
    // check fails closed before check 3).
    let seats = m(&cards[b]) + addenda.iter().map(|&a| n_new(&cards[a])).sum::<usize>();
    if seats > 32 {
        out.push(ChainError::TooManySeats(seats));
    }
    // 3.
    let mut next = m(&cards[b]);
    for &a in addenda {
        let c = &cards[a];
        if n_new(c) >= 1 && m(c) - n_new(c) != next {
            out.push(ChainError::NewSeatsStart {
                card: d(a),
                first: (m(c) - n_new(c)) as u8,
                next: next as u8,
            });
            break;
        }
        next = next.max(m(c));
    }
    // 4. The live base card's hot seat in shapes of two cards.
    if let Some(h) = hot_seat(&cards[b]) {
        let using: Vec<(usize, usize)> = shapes
            .iter()
            .copied()
            .filter(|&s| seats_of(s).contains(&h))
            .collect();
        if let Some(&first) = using.first() {
            if let Some(&other) = using.iter().find(|s| s.0 != first.0) {
                out.push(ChainError::HotSeatTwoCards {
                    seat: h,
                    a: (first.1, d(first.0)),
                    b: (other.1, d(other.0)),
                });
            }
        }
    }
    // 5. Two equal B_k on two cards.
    let block = |(c, k): (usize, usize)| -> Option<Vec<u8>> {
        let p = cards[c].shape(k).ok()?.payload().p.clone();
        crate::identity::shape_block(&cards[c].header, &crate::rows::CardRows, k, &p).ok()
    };
    let blocks: Vec<Option<Vec<u8>>> = shapes.iter().map(|&s| block(s)).collect();
    'equal: for j in 1..shapes.len() {
        for i in 0..j {
            if shapes[i].0 != shapes[j].0 && blocks[i].is_some() && blocks[i] == blocks[j] {
                out.push(ChainError::SameShape {
                    a: (shapes[i].1, d(shapes[i].0)),
                    b: (shapes[j].1, d(shapes[j].0)),
                });
                break 'equal;
            }
        }
    }
    // 6. Each card seat's Fingerprints, then Pubkeys, entries.
    let top = members.iter().map(|&c| m(&cards[c])).max().unwrap_or(0);
    'tlv: for (kind, pubkeys) in [("Fingerprints", false), ("Pubkeys", true)] {
        for seat in 0..top as u8 {
            let using: Vec<TlvUse> = shapes
                .iter()
                .copied()
                .filter_map(|s| {
                    let j = seats_of(s).iter().position(|&x| x == seat)? as u8;
                    let tlv = &cards[s.0].shape(s.1).ok()?.descriptor().tlv;
                    let e = if pubkeys {
                        tlv.pubkeys
                            .as_ref()
                            .and_then(|v| v.iter().find(|(i, _)| *i == j))
                            .map(|(_, x)| x.to_vec())
                    } else {
                        tlv.fingerprints
                            .as_ref()
                            .and_then(|v| v.iter().find(|(i, _)| *i == j))
                            .map(|(_, x)| x.to_vec())
                    };
                    Some((s, e))
                })
                .collect();
            let Some((s0, e0)) = using.first().cloned() else {
                continue;
            };
            for (s, e) in using.iter().skip(1) {
                if s.0 == s0.0 || *e == e0 {
                    continue;
                }
                out.push(match (&e0, e) {
                    (Some(_), None) => ChainError::TlvMissing {
                        seat,
                        kind,
                        with: (s0.1, d(s0.0)),
                        without: (s.1, d(s.0)),
                    },
                    (None, Some(_)) => ChainError::TlvMissing {
                        seat,
                        kind,
                        with: (s.1, d(s.0)),
                        without: (s0.1, d(s0.0)),
                    },
                    _ => ChainError::TlvDiffers {
                        seat,
                        kind,
                        a: (s0.1, d(s0.0)),
                        b: (s.1, d(s.0)),
                    },
                });
                break 'tlv;
            }
        }
    }
    // 7. Every value an addendum repeats, against the card that set it.
    'repeat: for (x, &a) in addenda.iter().enumerate() {
        let c = &cards[a];
        for i in 0..m(c) {
            let setter = if i < m(&cards[b]) {
                Some(b)
            } else {
                addenda[..x]
                    .iter()
                    .copied()
                    .find(|&e| m(&cards[e]) - n_new(&cards[e]) <= i && i < m(&cards[e]))
            };
            let Some(t) = setter else { continue };
            let o = &cards[t];
            if c.seat_letters[i] != o.seat_letters[i] {
                out.push(ChainError::Repeats {
                    card: d(a),
                    what: format!("seat @{i}'s letter"),
                    its: letter_char(c.seat_letters[i]).to_string(),
                    other: d(t),
                    value: letter_char(o.seat_letters[i]).to_string(),
                });
                break 'repeat;
            }
            if round(c, i as u8) != round(o, i as u8) {
                out.push(ChainError::Repeats {
                    card: d(a),
                    what: format!("seat @{i}'s round"),
                    its: round(c, i as u8).to_string(),
                    other: d(t),
                    value: round(o, i as u8).to_string(),
                });
                break 'repeat;
            }
        }
        let base = &cards[b];
        let shown = |p: Option<u32>| p.map_or("none".to_owned(), |v| v.to_string());
        for (what, its, value) in [
            (
                "the purpose number",
                shown(c.header.purpose_number()),
                shown(base.header.purpose_number()),
            ),
            (
                "S_total",
                c.header.s_total().to_string(),
                base.header.s_total().to_string(),
            ),
            (
                "the horizon",
                shown(c.header.horizon.map(u32::from)),
                shown(base.header.horizon.map(u32::from)),
            ),
        ] {
            if its != value {
                out.push(ChainError::Repeats {
                    card: d(a),
                    what: what.to_owned(),
                    its,
                    other: d(b),
                    value,
                });
                break 'repeat;
            }
        }
    }
    out
}
````

#### Step 3's run

```sh
python3 scripts/plan-edits.py design/PLAN_build_fold-j1.md --step C
```

Expected: `plan-edits: applied 10 edit(s) of step C …`.
Then write this step's code (and run its commands) as its "What to build" says. Then run:

```sh
cargo build --locked --all-targets > target/gate/C-build.log 2>&1; echo "build exit $?"
cargo fmt --check; echo "fmt exit $?"
cargo clippy --locked --all-targets -- -D warnings > target/gate/C-clippy.log 2>&1; echo "clippy exit $?"
RUSTDOCFLAGS="-D warnings" cargo doc --locked --workspace --no-deps --document-private-items --all-features > target/gate/C-rustdoc.log 2>&1; echo "rustdoc exit $?"
cargo nextest run --locked --no-fail-fast > target/gate/C.log 2>&1; echo "nextest exit $?"
grep -E '^ +Summary' target/gate/C.log
S=C; python3 - "$S" target/gate/C.log <<'PY'
import re, sys
order = "WCASHVXKP"
s, log = sys.argv[1], sys.argv[2]
t = open("design/PLAN_build_fold-j1.md").read()
t = t[t.index("\n| Row | File | Home |\n|---") + 1:]
t = t[: t.index("\n\n")]
home = dict(re.findall(r"^\| `(fj1_[a-z0-9_]+)` \| `[a-z0-9_]+\.rs` \| ([A-Z]) \|", t, re.M))
fails = set(re.sub(r".*\) ", "", l).strip() for l in open(log) if re.match(r"^ +FAIL \[", l))
fails = {f.split("::")[-1] if "::fj1_" in f else f for f in fails}
bad_old = sorted(f for f in fails if f in home and order.index(home[f]) <= order.index(s))
other = sorted(f for f in fails if f not in home)
print("rows homed at or before", s, "that fail:", bad_old or "none")
print("other failing tests:", other or "none")
print("step-ok" if not bad_old and not other else "step-FAIL")
PY
```

Expected: `build exit 0`, `fmt exit 0`, `clippy exit 0`, `rustdoc exit 0` (CI's `doc` job), `nextest exit 0`
when this step's rows are the last homed rows, else `nextest exit 100`;
the script's last line `step-ok` (every row homed at or before C
passes, every other test of the suite passes, and only rows homed later
fail). Any `step-FAIL`: fix this step's code; a failure that this step's
text does not explain: stop and ask. Then:

```sh
git add -A crates scripts design
git status --short | grep -vE '^(A|M|D)  (crates|scripts|design)/'; echo "unexpected: $?"
git commit -m "GREEN C: fold J slice J1, the chain in mr-codec" -m "Plan design/PLAN_build_fold-j1.md step 3. $(grep -E '^ +Summary' target/gate/C.log | sed 's/^ *//')"
```

Expected: `unexpected: 1` (nothing outside `crates/`, `scripts/` and
`design/`); one commit (add the attribution lines of your system reminder
with `-m`).


### Step 4: GREEN A, `create --addendum-to` (letter A)

#### Items

- Build impact **(10)**: `create --addendum-to`, `--card`, `--no-other-addenda` (`create/chainrun.rs`): the conflicts, σ_base, the shapes from `--shapes` in card seats, the new seats and their round 0, the repeated values, fresh letters (AT15, AT16), the kit sheets of a later card, the order of an addition, AT4, AT5, *What J1's `create` refuses until J2* (AT18's first sentence, AT30, `--root`/`--seat-map` conflicts, the Fingerprints and Pubkeys rules), the no-letter text (AT17's first sentence), *An addendum's horizon and S_total*.
- **(19)** (shared with S and H): the kit sheets' "if this kit is new to this set" part, the chain-key lines, the main lists restricted to new seats (`kits.rs`, `create/kitrun.rs`, `chainrun.rs`).
- **(20)** as `create` prints it: AT4 (KIT_SEEDS with the hot child's ms1 clause, `"HOT_RECORD"` and its clause on a shape that uses the hot seat), `<chain cards>` with a chunked card in one double-quoted value. (AT53's glosses are step K's.)
- **(23)**, **(31)**: the Pubkeys TLV on later cards; a given key at a Pubkeys-keyed seat must equal the entry.
- **(30)** as `create` prints it: AT5's text, its `--seeds`/`--keys` omissions and its hot clauses.
- FOLLOWUPS `mr-fold-j1-build` **r4 I-2** (row text; its three TRACE replacements are step R edits R21 to R23, given below for the lead to number).

#### What exists (at `53113fef`)

- Clap args: `crates/mr-cli/src/create.rs:58-324` `pub struct CreateArgs` (`#[derive(Args, Default)]`, `#[command(mut_arg("keys", …))]` at :59-61); `room: Option<u16>` at :79-80; ids used below: `template`, `template_preset`, `shapes`, `room`, `root`, `round`, `seat_map`, `hot_child`, `hot`, `hot_on`, `hot_record`, `hot_key`, `hot_parent_passphrase`, `hot_parent_fp`, `retire_child`, `first_hot_child`, `compromised`, `bundle_card`, `bundle_account`, `horizon`, `sibling`, `no_other_cards_on_these_paths` (:121), `word1` (:157), `accept_typed_letter` (:161), `no_fingerprints` (:214). `CreateArgs::record_order` :~305 calls `card_order(m)` (:343). `upgrade.rs:255` `fn split` builds a `CreateArgs` as a full struct literal (no `..Default`), so every new field must be added there.
- Entry: `create::run` :1638 → `run_mapped` :1653 → `run_numbered` :1728 (≈2,460 lines). `run_upgrade` :1644 calls `run_mapped(a, Some(raw), …)`.
- Shapes: `create/shapes.rs:38` `pub struct ShapeSpec { template, preset, slots, epochs, delta_blocks, delta_seconds, anchor_height, anchor_time, own_wallet }`, `shapes::read` :62, `shapes::canonical_order` :220, `shapes::renumber` :198. In `run_numbered`: `specs` from `shapes::read` :1767-1770; shape 0's template parsed :1784-1798 into `t` and `nb = Numbering::new(t.typed_to_stored)`; later shapes :1801-1824 (`canonical_order(renumber(..))`, `mapping[local] = card seat`); `n0 = t.descriptor.n` :2020 and its five other uses :2023, :2904, :3132, :3149, :3916.
- Given cards: `sibling::read_all` `create/sibling.rs:862` (called `create.rs:1967`), private `read_one(flag, k, text, keys, network, r)` :481 (its refusal is `"{label}: {message}"`, `label = common::nth(flag, k + 1)` :501); `Given` :20 (`card: Option<Card>`, `set_id`, `letters`, …); `collision_check` :966 (called `create.rs:3037`); `set_id_check` :1156 (called `create.rs:3215`); the sibling question `create.rs:1908`.
- Keys and rounds: `rounds(a, nb)` `create.rs:634`; `seat_keys(..)` :1171, its no-key texts :1206-1209 (all seats) and `no_key_text` :1158 (one seat, called :1285, :2179); keys read `create.rs:2048-2054` (`a.keys.read_no_fingerprints(..)` / `read_typed` / `read`); seeds read `seedrun::read(a, r)` :2094; `--word1` parsed :2116-2129; letters `seating::create_letters(&seats, &li)` :2744 (`LetterInputs` `crates/mr-codec/src/seating.rs:5180`, `CreateSeat` :5166).
- Header and payloads: `build_card` closure `create.rs:2886-2958` (Header literal :2927-2957, `create_payload(&t.descriptor, …)` for shape 0, `fps` `.take(n0)` :2904); `more_payloads` :2961-2996 (`with_convention_seat_paths(&x.template.descriptor, &x.mapping, …)`, Fingerprints by mapping); `encode` :2998; `let (h, d, fps_added) = build_card()?` :3157; capacity :3175-3199; `let strings = encode(&h, &d)?` :3217; `let c: Card = chunked::decode_strings(&strings, network)?` :3219.
- Kits: `KitCard::new(&ev, ctx, &letters.letters, network)` :3394; `kits::build_kits(&kc, &roles)` :3571 (`crates/mr-codec/src/kits.rs:1729`); `Kit` `kits.rs:1281` (`mk1: Vec<u8>`, `ms1`, `mode`, `bag`); `mk1_seats` `kits.rs:3173`; `kitrun::print_kits` `create/kitrun.rs:257` ("  mk1 plates: …" line :295-307); `kitrun::mk_encode_cmd` :381; `kitrun::mk_encode_lines` :399 ("kit mk1 plate for seat" :421, "extra plate for seat" :430); `kitrun::keep_old_extra_plates` :24, printed `create.rs:3946`; stubs `plates::CardStubSet::of_card(&c)` `create.rs:3539` (`crates/mr-codec/src/plates.rs:931`, `for_seat` :999).
- Output: `card digest:` `create.rs:3684`; card strings :3741-3748; the order of a move loop :3960-4002 (`sibling::order_of_move`); spending cost :4010.
- Helpers: `seeds::block_bounds(letter)` `crates/mr-codec/src/seeds.rs:1418`; `seeds::and_list` :1378; `plates::show_path` `plates.rs:1364`; `Network`'s `Display` is `as_str()` (`network.rs:72-76`: `main`, `testnet`, …).
- Report: `Report::note` `common.rs:720` (stderr, no prefix, printed before every warning; `Report::write` :751); a refusal's `mr: …` line prints after `report.write()` (`main.rs:391`).

#### What to build

Apply edits A1 to A12 first (below; they add the flags, thread `chain: Option<chainrun::ChainRun>` through `run_mapped` and `run_numbered`, and add `create/chainrun.rs`'s types). Then:

**A-1. Clap (spec §5d step 1).** Edits A1, A2 give every usage conflict of step 1 for `--addendum-to` and `--card`/`--no-other-addenda` (`requires = "later_card"`, the group of `addendum_to` and `supersedes`), and `--addendum-to` without `--shapes` (`requires = "shapes"`, clap's missing-argument text). Rows: `fj1_add_conflicts_usage`, `fj1_add_hot_and_bundle_flags_usage`, `fj1_add_horizon_and_s_total`'s two conflict runs, `fj1_later_card_root_and_seat_map_usage` (addendum half). Nothing else is a clap conflict (`--no-fingerprints` is AT30, exit 1).

**A-2. `chainrun::prelude` (spec §5d steps 2 to 8), in this order; each refusal returns before the next step:**

1. *Step 2, read every card.* `--addendum-to` (or `--supersedes`) value, then each `--card` value in order: `sibling::read_one(flag, k, value, &[], network, r)` (edit A11 makes it `pub(crate)`), keep `strings = common::card_value_strings(value)`, the decoded card and `read_one`'s `Given` in a `ChainCard { flag, position: k + 1, strings, card, given }` (`card` is the `Given`'s `card`, cloned and `.expect`ed `Some` since `CardString { mr1_only: true }` refuses an md1; `given` is kept whole, its `flag` "--addendum-to", "--supersedes" or "--card": step H's history reads it, H3). Then `given = sibling::read_all(a, network, r)?` (the `--sibling` and `--bundle-card` cards; step 10 uses this vector in place of its own `read_all` call at `create.rs:1967`).
2. *Step 3.* `let chain = Chain::read(&cards)` (cards in run order); `Err(e)` → `Failure::fail(e.to_string())` (the not-linked texts, section C). Then the first `ChainError` of `chain.warnings()` that is AT7 → `Failure::fail` (exit 1). Then AT6's `create` forms on the base card (`cards[0]`): it is an addendum → `chain_text::at6_create_addendum(flag, d, parent_set_id_hex)`; it is retired by a given `--card` (`chain.is_retired(0)`) → `at6_create_retired(flag, d, d_live)`, `d_live` the digest of `chain.live_base_of(0)`; it is named by some `given` `--sibling` card's `CardLink::Successor { pred_digest }` → `at6_create_retired(flag, d, that sibling's digest)`. `flag` is `ChainFlag::AddendumTo` or `ChainFlag::Supersedes`. Exit 1.
3. *Step 4, the addenda answer (usage, exit 2).* `addenda` = the `--card` cards that are addenda whose `parent_set_id` is `cards[0]`'s set id (spec §5d *Live and retired*: the live addenda of the live base card, which `cards[0]` is after step 3; an addendum linked to `cards[0]` only through a successor's `pred_set_id` is retired and is not counted, plan review r1 s4-6 I-3). `addenda` empty and no `--no-other-addenda` → `Failure::usage(chain_text::addenda_answer_needed(flag, d0))`; `addenda` non-empty and `--no-other-addenda` → `Failure::usage(no_other_addenda_with_addendum(d_first_addendum, d0))`, `d_first_addendum` the first such card in run order.
4. *Step 5, AT74* (the contiguity `ChainError`s of `chain.warnings()`, section C): an addendum run refuses with the first (exit 1). (Successor policies: step 5 of S.)
5. *Step 6, chain-wide checks on the cards given:* the first chain-wide `ChainError` refuses (exit 1).
6. *Step 7 (addendum).* First AT30 (author choice D-AS4: AT30 is checked at the start of step 7): `a.no_fingerprints` and `cards[0]` carries the Fingerprints TLV (`cards[0].card.card_seats().fingerprints.iter().any(Option::is_some)`) → `Failure::fail(chain_text::AT30)`. Then `fingerprints` (A-3's field) is computed here, before step 8's key read (plan review r1 STOP 2). Then `specs = shapes::read(a.shapes)` (as today); `sigma_base = chain.next_free_slot()`; `need = Σ specs' S_k`, each block's slot count computed by the helpers `run_numbered` uses for it (`slots_of` `create.rs:760`, `table_rows_of` :781; a block whose table fails to read is refused with today's text); `chain_shapes = Σ over the live chain of shape_count()` (the live base card and its live addenda among `cards`, a card `chain.dup_of(i)` names as a copy counted once: J1 plan review r2 s1-3 I-1, R6). Refusals: `chain_shapes + specs.len() > 8` → `AT18_EIGHT_SHAPES`; else `need > chain.room()` → `at18_slots(need, chain.room())`; exit 1 each, first sentence only.
7. *Step 8, letters.* Read the keys once by the card's Fingerprints decision: `a.keys.read_no_fingerprints(true, r)` when `fingerprints` (item 6) is false, else `a.keys.read_typed(r)` (today's two `create` arms, `create.rs:2048-2054`, with the card's decision in place of `a.no_fingerprints`: a seat-key line of a card without the TLV carries no fingerprint and is taken with `00000000`, never refused as cut, `seatkey.rs:186`; plan review r1 STOP 2), and the seeds once (`seedrun::read(a, r)`); store both in `ChainRun` (step 10 uses them in place of its own reads at :2048 and :2094). The new seats are `next_seat … m − 1`, `next_seat = chain.next_seat()`, `m = 1 + max card seat any block maps` (canonical rule 5; a block mapping a seat in `next_seat..m` that no block uses is left to rule 5's decode refusal at step 10). Each new seat's letter: from `--word1 @i=` (today's parse, `create.rs:2116-2129`, card seats) or from a seed in `--seeds` that the seat's key matches, as today's `create_letters` reads it (step 10). A new seat whose letter the run cannot read: today's refusal of a seat with no letter (step 10, unchanged). **Fresh letters:** `used = every letter any card given (chain cards, then `given`) names in its seat map (all seats, retired cards included) or in a bundle entry (an account entry's letter; a child entry's parent letter and child letter)`; a new seat whose letter is in `used` → `at15_seat(L, i, d, &free)`, `d` the digest of the first card in run order (chain cards, then `--sibling`, then `--bundle-card`) that names L, `free = (0..16) − used − letters the run's --seeds and --word1 give`, ascending. When `(0..16) − used` is empty: `at17_first(NoLetterFor::Seat(i), &used_sorted)` in AT15's place (`i` the first new seat in ascending order that has no letter left). Exit 1.
8. *Step 9 (hot)*: none on an addendum (its hot flags are clap conflicts).
9. Fill `ChainRun` (below) and return `Some`.

**A-3. What `ChainRun` holds for an addendum** (fields of edit A12): `kind: Kind::Addendum`; `link: CardLink::Addendum { parent_set_id: cards[0]'s set id bytes, sigma_base, n_new: m − next_seat }`; `s_total = cards[0].card.header.s_total()`; `shapes = specs` (templates in card seats); `shape0_mapping = Some(block 0's mapping)` (the card seat of each local `@j` after `canonical_order(renumber(..))`, as `create.rs:1801-1824` computes a later shape's); `m`; `kept_letters[i] = Some(the base card's letter)` for `i < next_seat`, `None` for new seats; `rounds[i]` = the base card's round for `i < next_seat` (`card::round_of(header.rounds, i)`), 0 for new seats; `changed = next_seat..m`; `used` = the union of every block's mapping; `keyed` (below, A-6); `fingerprints = cards[0] carries the Fingerprints TLV` (an addendum of a card without it writes none, with or without `--no-fingerprints`; spec §5d L21930-21934); `pubkeys = cards[0] carries a Pubkeys TLV entry`; `seat_lines` empty.

**A-4. Step 10 on an addendum (`run_numbered` with `chain = Some`).** Every change below is guarded by `chain.is_some()`; a first card's and `upgrade`'s runs are unchanged (rows `fj1_first_card_bytes_unchanged`, `fj1_first_card_outputs_gain_only_j1_lines`).
1. `specs = chain.shapes` (in place of `shapes::read`, :1767). Numbering: `nb = Numbering::new((0..m).map(|c| (u32::from(c), c)).collect())` (identity: on a chain run every `@<i>` of `--keys`, `--word1`, `--replace` and `--accept-typed-letter` is a card seat, spec §5d L20597-20599); shape 0 is built exactly as a later shape is (:1801-1824) with its mapping `chain.shape0_mapping`, so `t` is shape 0's local template; `uses(c)` (:2021-2026), the hot-cold guard's shape 0 entry (:3132), the root report view (:3916) and `fps` (:2904) read shape 0's seats as `shape0_mapping` in place of `0..n0`; shape 0's payload is `card::with_convention_seat_paths(&t.descriptor, mapping0, rounds, network)` with its Fingerprints by mapping, as `more_payloads` builds a later shape's (in place of `create_payload`, :2919).
2. Keys: the run takes a key for every seat in `used` but `keyed` (spec §5d *Keys on a chain run*). A parent seat in no block ("an unused parent seat") takes no key, and a key given there is refused (J1 plan Q5): before `seat_keys` (:1171) is called on an addendum run, for each typed `j` in `keys.bindings` in ascending order with `j < u32::from(chain.m)`, `chain.kept_letters[j]` `Some` and `!chain.used.contains(&(j as u8))`: `Failure::fail(chain_text::addendum_key_unused(j as u8))`, exit 1 (a `j ≥ m` falls to today's `nb.stored` refusal). Row `fj1_add_chain_checks_on_new_card`'s Q5 leg. The per-seat vectors of `run_numbered` (`cold_inputs`, `seats`, `letters`) keep one entry per card seat 0 … m − 1; an unused parent seat's entry is the "no key" entry the hot seat has today (`cold_inputs[i] = None`), its letter is `kept_letters[i]` (given to `create_letters` through `LetterInputs::seat_map` = `kept_letters` with each new seat's entry taken from its `--word1`/seed), and every consumer that indexes a key by seat skips a seat with no key (the implementer lists them with `grep -n "seats\[\|cold_inputs\[\|letters.fingerprints\[" crates/mr-cli/src/create.rs`; one that cannot skip it: stop and ask). The typed-letter rule (`--accept-typed-letter`) applies to the new seats only: a kept seat's letter is the card's, not typed (decision D-AS5; fixture AP needs none for @0). The mechanism is item 12e's `LetterInputs.chain_kept`.
3. Rounds: `rounds = chain.rounds` (in place of `rounds(a, &nb)`, :2071); a key not at its seat's path is refused with today's path text (the key at the parent's round, `fj1_add_chain_checks_on_new_card`'s `@0=B0r1` run).
4. The no-key texts: on a chain run, `seat_keys`'s all-seats text (:1206-1209) is `chain_text::no_keys_chain(&entries, seeds_given)` with `entries = chain_text::no_key_entry(i, path, false)` for each seat in `used − keyed`, ascending, and the one-seat text (`no_key_text`) is `chain_text::no_key_seat_chain(i, path)`; `<path>` is `plates::show_path` of the seat's path at its round.
5. The sibling check: before the collision test (:3037) and `set_id_check` (:3215), `given.retain(|g| g.card.as_ref().is_none_or(|c| !chain.cards.iter().any(|x| x.card.digest() == c.digest())))` (a `--sibling` equal to a chain card is that card, spec §5d *The sibling check*); the sibling question (:1908) counts a `--sibling` so dropped as given. Rows `fj1_add_sibling_exemption`, `fj1_succ_sibling_exemption`.
6. `--role`: today's refusals, with the live base card's hot entry standing in for the addendum's in exactly three tests (an addendum has no bundle list, so `kc.hot` is `None`; spec §5d *Kit sheets of a later card*: a role holds "the hot seat's key of every card whose hot entry's parent is a seed it lists"; plan review r2 s4-6 I-3), and in `KitCard::seat_seed`, so that an addendum of a hot card gets its extra plates (spec §5d *Kit sheets of a later card*: "its extra plates (§5c C1) at today's places"; owner ruling 2026-10-15, plan review r2 fold STOP 2). Nothing else reads `chain_hot`: no hot slot, plate or note changes.
   - `crates/mr-codec/src/kits.rs`, `KitCard` gains, after `pub hot: Option<KitHot>,`:
     ```rust
         /// On an addendum (fold J, slice J1): the live base card's hot
         /// entry, its seat that card's hot seat. `kits::check_roles` reads
         /// it in three tests and `KitCard::seat_seed` maps its seat to its
         /// parent (plan review r2 s4-6 I-3, r2 fold STOP 2); `None` on every
         /// other card.
         pub chain_hot: Option<KitHot>,
         /// On an addendum (fold J, slice J1): its new seats (`ChainRun.changed`,
         /// `LaterKits.main_seats` on an addendum), the only seats that get extra
         /// plates (spec §5d; owner ruling 2026-10-15), and the mark
         /// `kits::check_roles` reads an addendum by (J1 build addendum STOP
         /// 2); `None` on every other card.
         pub addendum_seats: Option<BTreeSet<u8>>,
     ```
     and `KitCard::new` sets `chain_hot: None,` and then `addendum_seats: None,` after `hot: None,`. `build_kits` reads `addendum_seats` (A-5, *Extra plates on an addendum*).
   - `check_roles` (`kits.rs:2082`), four changes and no other:
     (1) the child-letter test (:2126-2135, from `if let Some(h) = card.hot {` through its closing `}`) becomes the block below: a role listing the hot child's letter is refused with today's `RoleChildLetter` on a card with its own hot entry (`card.hot` is `Some`), and on an addendum (`card.hot` is `None`, `card.chain_hot` is `Some`: the base card's hot child letter) with `RoleChildLetterAddendum`, whose remedy is to leave the letter out of the role (or the role out when that letter is all it lists), since an addendum cannot change the hot seat (J1 build addendum U7; it names neither `hot` nor `--hot-child`, which an addendum refuses):
       ```rust
                   if let Some(h) = card.hot.or(card.chain_hot) {
                       if h.seat.is_some() && s.letter == h.child_letter {
                           let (name, letter, child, parent) = (
                               r.name.clone(),
                               letter_char(s.letter),
                               h.child_text(),
                               letter_char(h.parent),
                           );
                           return Err(if card.hot.is_none() {
                               Error::RoleChildLetterAddendum {
                                   name,
                                   letter,
                                   child,
                                   parent,
                               }
                           } else {
                               Error::RoleChildLetter {
                                   name,
                                   letter,
                                   child,
                                   parent,
                               }
                           });
                       }
                   }
       ```
       and `crates/mr-codec/src/error.rs` gains the variant `RoleChildLetterAddendum` right after `RoleChildLetter` (edit A19), with its fixture in `m9_guard_separators_error_display`'s list (edit A20; that test requires one of every declared `Error` variant, as edit H10 gives `HotOnKeptUnconfirmed` its).
     (2) the `used` test (:2148-2156) gains, after `|| card.hot.is_some_and(|h| h.parent == s.letter)`, the clause `|| card.chain_hot.is_some_and(|h| h.parent == s.letter)` (the base card's hot parent counts as used; `ListedLetterUnused`'s printed letter list reads `seat_seed`, so with the `seat_seed` change below it gives the parent's letter at the base card's hot seat, where it gave the hot child's);
     (3) the seat loop (:2198-2206) skips the base card's hot seat: `if card.hot_seat() == Some(i) || card.chain_hot.is_some_and(|h| h.seat == Some(i)) { continue; }` in place of `if card.hot_seat() == Some(i) { continue; }` (no `SeatUnlisted` for it).
     (4) the `Listed::Hot` arm (:2115-2123, from `Listed::Hot => {` through its `continue;` and closing `}`) becomes the block below: on an addendum (`card.addendum_seats.is_some()`: the `run_numbered` block below sets it on every addendum, whatever its base card's hot entry) a role listing `hot` is refused with the `why` "`<name>`: `hot` names no hot child on an addendum, which cannot change the hot seat: leave `hot` out of this role, or the role out when `hot` is all it lists" (`<name>` the role's name, since `common::public_text` prints a `RoleGrammar` as "`--role`: {why}; write `--role NAME=ROLE[:LETTERS]`" without its token, `common.rs:95-97`; J1 build addendum STOP 2 and review r1 I-1, I-2; the same principle as change (1): it never points at `--hot-child`, which an addendum refuses); on every other card today's text:
       ```rust
                       Listed::Hot => {
                           if card.hot.is_none() {
                               let why = if card.addendum_seats.is_some() {
                                   format!(
                                       "`{}`: `hot` names no hot child on an addendum, which cannot change the hot seat: leave `hot` out of this role, or the role out when `hot` is all it lists",
                                       r.name
                                   )
                               } else {
                                   "`hot` names no hot child: this run has no `--hot-child`".to_owned()
                               };
                               return Err(Error::RoleGrammar {
                                   token: r.text(),
                                   why,
                               });
                           }
                           continue;
                       }
       ```
   - `KitCard::seat_seed` (`kits.rs:1084-1099`): its doc comment and first statement (`kits.rs:1084-1089`, from `/// The seed that fills seat` through the first `}`) become, the rest of the fn unchanged:
     ```rust
         /// The seed that fills seat `i`: the hot seat's is its parent's (on an
         /// addendum, the live base card's hot seat's, through `chain_hot`); a
         /// shared letter's carries its fingerprint.
         pub fn seat_seed(&self, i: u8) -> SeedRef {
             if let Some(h) = self.hot.or(self.chain_hot).filter(|h| h.seat == Some(i)) {
                 return SeedRef::letter(h.parent);
             }
     ```
     (`card.hot` and `card.chain_hot` are never both `Some`: `chain_hot` is set on an addendum only, where `kc.hot` is `None`.) Every caller then reads the base card's hot seat on an addendum as it reads a first card's hot seat, its seed the parent's, and needs no change of its own: `build_kits`' extra plates (:1744 `every`, :1752 each plate's seed, :1757 its place); `covered` (:1131: a role listing the parent holds the seat, as §5d's sentence quoted above says; through it `mk1_seats`, the seat-check values, the sheets and `heir_tests`); `Kits::survivable` (:1470); `stored_with_covers_every_seat` (:3345); `check_roles`' `used` test (:2149, the parent already counted by change (2)) and `ListedLetterUnused`'s letter list (:2162, change (2)'s note); the seat loop (:2202) still skips the seat by change (3). `hot_parent_warnings` (:4365) and `no_cold_owner_key` (:4408) return before reading it when `card.hot` is `None`.
   - `crates/mr-cli/src/create.rs`, `run_numbered`, right after `kc.creator_lines = true;` (:3388):
     ```rust
         // An addendum's role checks read the live base card's hot entry
         // (fold J, slice J1; plan review r2 s4-6 I-3), and its extra plates
         // go to its new seats only (owner ruling 2026-10-15).
         if let Some(run) = chain
             .as_ref()
             .filter(|x| x.kind == chainrun::Kind::Addendum)
         {
             kc.addendum_seats = Some(run.changed.clone());
             let base = mr_codec::history::HistoryCard::from_card(&run.cards[0].card, &[])
                 .map_err(Failure::from)?;
             if let (Some(e), Some(h)) = (base.child, base.hot_seat()) {
                 kc.chain_hot = Some(mr_codec::kits::KitHot {
                     seat: Some(h),
                     parent: e.parent,
                     length: e.child.length,
                     index: u32::from(e.child.index),
                     child_letter: e.child.child_letter,
                     parent_fingerprint: None,
                     parent_passphrase: false,
                 });
             }
         }
     ```
     (`cards[0]` is the live base card after step 3.) Rows reached: the HS and HN addenda of `fj1_hot_no_free_letter_for_new_parent`, `fj1_hot_at80_seatless_no_free_letter` and `fj1_hot_at17_new_child_seated_parent` (roles `alice=creator:B,D[,E]` plus the new letters, `bob=heir:D`: before this, `ListedLetterUnused` for E on HS's, `SeatUnlisted` for J on HN's), and AH (`fj1_add_at4_chunked_card_runs`, `fj1_add_hot_parent_seat_unused`). A role listing the base card's hot child letter on an addendum is refused with `RoleChildLetterAddendum` (change (1); row `fj1_add_hot_and_bundle_flags_usage`'s role leg). The `seat_seed` change is pinned by `fj1_hot_at17_new_child_seated_parent`'s extra-plates leg (HN's first addendum prints seat @3's extra plate; without the change it prints none). If a row needs `chain_hot` read anywhere but these three tests and `seat_seed`: stop and ask.
7. The header (`build_card`, :2927): `link: Some(chain.link)`, `shape0_mapping: chain.shape0_mapping.clone()`, `horizon: cards[0]'s horizon` (`--horizon` is a clap conflict), `bundle: None`, `room = s_total − Σ S_k of the new card` (so the header's S_total is the parent's), `rounds` from `chain.rounds` (entries with round > 0, as today), `seat_map` = the letters, Fingerprints only when `chain.fingerprints`, and, when `chain.pubkeys`, each shape's payload `tlv.pubkeys` holding, for every seat that shape uses, the chain's entry for a kept seat (`keyed`, or the base card's TLV entry) or the run's key for a new seat (the 65-byte chain code ‖ compressed key form of `md_codec`'s TLV, as `upgrade` writes a keyed md1's, `mr_codec::upgrade::payload`, `upgrade.rs:410`).
8. After `let c: Card = chunked::decode_strings(&strings, network)?;` (:3219): `Chain::read(&[chain cards…, c])` and its first chain-wide `ChainError` refuses, exit 1 (its text names the new card by its digest; spec step 10's last check). Row `fj1_add_chain_checks_on_new_card` (codec half: section C's).
9. Kits: A-5. Prints: A-7.
10. *The horizon on an addendum* (owner ruling 2026-10-15, J1 plan Q3). In `run_numbered`, `let horizon = match a.horizon { … };` (`create.rs:2249-2266`) becomes:
   ```rust
    let horizon = match &chain {
        // An addendum's horizon is its set's, a copy of its parent's,
        // whether or not its shapes have an epoch axis (spec §3 *Horizon*,
        // §5d; owner ruling 2026-10-15, J1 plan Q3).
        Some(ch) if ch.kind == chainrun::Kind::Addendum => ch.cards[0].card.header.horizon,
        _ => match a.horizon {
            // today's four arms, unchanged
        },
    };
   ```
   `a.horizon` is `None` on an addendum run (`--horizon` is a clap conflict of `--addendum-to`), so none of today's three refusals runs on it. `horizon_years` follows from `horizon` as today, so every guardrail and printed line of the run uses the parent's horizon (10 years when the parent has none), and item 7's header horizon is this same value. The horizon line prints by today's rule (shape 0's whenever the horizon is present; a later shape's when it has an epoch axis), with the set-wide e_hi of item 11. The run's self-decode (`card::check_header_flags`, `create.rs:3173`) accepts the card by edit A13. A first card's and `upgrade`'s runs keep today's block; a successor's is S-3 item 8 (J1 plan Q16). Rows `fj1_add_horizon_and_s_total` (A on NT: horizon 20 with no epoch axis), `fj1_set_e_hi_owner_guardrails` (AQ's horizon line).
11. *One set-wide e_hi* (owner ruling 2026-10-15, J1 plan Q15, §3.5). Right after `more_evs` is built (`create.rs:2365-2373`) and before `let first = ev.try_first_receivable_epoch(…)` (:2374), on an addendum run each of the new card's evaluators takes its set peers (edits A14 to A18):
   ```rust
    // One set-wide e_hi on a set with addenda (spec §7 *Recovery*; owner
    // ruling 2026-10-15, J1 plan Q15): every shape of the parent's set among
    // the chain cards given, and this card's other shapes.
    let (ev, more_evs) = match &chain {
        Some(ch) if ch.kind == chainrun::Kind::Addendum => {
            let given: Vec<Card> = ch.cards.iter().map(|x| x.card.clone()).collect();
            let key = mr_codec::chain::set_key(&given[0]);
            let set = mr_codec::chain::set_shapes(&given, &key)?;
            let own: Vec<Evaluator> = std::iter::once(ev.clone())
                .chain(more_evs.iter().cloned())
                .collect();
            let peers = |k: usize| -> Vec<Evaluator> {
                set.iter()
                    .cloned()
                    .chain(
                        own.iter()
                            .enumerate()
                            .filter(|(j, _)| *j != k)
                            .map(|(_, e)| e.clone()),
                    )
                    .collect()
            };
            let more: Vec<Evaluator> = more_evs
                .iter()
                .enumerate()
                .map(|(j, e)| e.clone().with_set_peers(peers(j + 1)))
                .collect();
            (ev.with_set_peers(peers(0)), more)
        }
        _ => (ev, more_evs),
    };
   ```
   (`given[0]` is the `--addendum-to` card, a base card: AT6 refused an addendum there at step 3, so its `set_key` is its own set id; `set_shapes` keeps the given addenda of it and drops a retired card's.) Nothing else of the run changes: every later use of `ev` and `more_evs` reads the set-wide e_hi through `guard::e_hi` (§3.5's list), the new card's own reorder and lock-up sweeps included (`guard::sweep_cap`). The checked snippet compiled (§7). Rows `fj1_set_e_hi_owner_guardrails` (AQ's horizon line), `fj1_set_e_hi_export`.
12. *The card's fingerprints in step 10* (plan review r1 STOP 2; spec §5c
    L15475-15481 and §5d L21976-21979: a later card's Fingerprints TLV is
    its chain's, and every text and rule that depends on it reads the card,
    not the flag). `run_numbered` reads one value, `fps_on`; nothing in it
    derives the card's Fingerprints decision a second way.
    a. In `run_numbered`, right after `let verb = …;` (:1735):
       ```rust
           // Whether the card this run writes carries the Fingerprints TLV: a
           // first card's and `upgrade`'s `--no-fingerprints`, a later card's
           // chain run (spec §5d: an addendum or a carry-over of a card without
           // the TLV writes none whatever the flag; AT30 refuses the flag after
           // a card with it).
           let fps_on = chain
               .as_ref()
               .map_or(!a.no_fingerprints, |ch| ch.fingerprints);
       ```
    b. Every one of the 19 reads of `a.no_fingerprints` in `run_numbered`
       (`grep -n 'a\.no_fingerprints' crates/mr-cli/src/create.rs` at
       `53113fef`: :1762, :2050, :2065, :2580, :2730, :2786, :2819, :2824,
       :2838, :2896, :2913, :2980, :3030, :3192, :3360, :3422, :3489, :3694,
       :3736), decided one by one:
       - **Become `fps_on`** (`!a.no_fingerprints` → `fps_on`,
         `a.no_fingerprints` → `!fps_on`), 15 reads: :2050 (the key read;
         a chain run reads its keys in `chainrun`, A-2 step 8, by the same
         rule); :2580 and :2730 (`LetterInputs.fingerprints`); :2786 (the
         `00000000` warnings of a replaced fingerprint); :2819 (`card_fps`'s
         `_ if !fps_on => None` arm); :2838 (a record's `00000000` notes);
         :2896 (`build_card`'s `fps`: A-4 item 7's "Fingerprints only when
         `chain.fingerprints`" is this read); :2980 (`more_payloads`'
         Fingerprints); :3030 (`sibling::NewSeat.fingerprint`); :3192 (the
         capacity lever: item c below); :3360 (`kc.fingerprints = fps_on;`);
         :3422 (`needs_consent`: K.4); :3489 (the mk1 plate fingerprints);
         :3694 (the closing `--no-fingerprints` lines: item d below); :3736
         (the passphrase line).
       - **Stay `a.no_fingerprints`**, 4 reads, each `upgrade`'s alone:
         :1762 (inside `if let Some(u) = up`: the md1's TLV refusal), :2065
         (the `uprun` call of the `Some(u)` arm), :2824
         (`uprun::rule_on_card`, inside `if let Some(u) = up`), :2913
         (`fps_added`, `up.is_some_and(..) && …`). `chain` is `None` on every
         `upgrade` run (`run_upgrade` passes `None`, edit A7), where `fps_on`
         equals the flag; these name the flag `upgrade` was given.
       Then run `cargo fmt` (it puts :3489's `if !fps_on { None } else {
       printed_fps[i] }` on one line). Check, after the step: `grep -n 'a\.no_fingerprints'
       crates/mr-cli/src/create.rs` prints exactly 5 lines: `fps_on`'s
       definition and those four. Any other count: stop and ask.
    c. :3192's arm `None => !a.no_fingerprints && !root_mode,` becomes
       ```rust
               None => {
                   fps_on
                       && !root_mode
                       && chain.as_ref().is_none_or(|ch| {
                           ch.kind == chainrun::Kind::Room
                               && !ch.cards[0]
                                   .card
                                   .card_seats()
                                   .fingerprints
                                   .iter()
                                   .any(Option::is_some)
                       })
               }
       ```
       (the capacity refusal names `--no-fingerprints` only where the flag
       runs: a first card, or a room successor of a card without the TLV;
       AT30 refuses it after a card with the TLV, and an addendum or a
       carry-over follows its chain, so the flag would change nothing).
    d. `nofp_consequences`' `keyed` (:3705-3709) becomes
       ```rust
               let keyed = match (up, &chain) {
                   (Some(u), _) if u.md1.fully_keyed() => seedrun::Keyed::All,
                   (Some(u), _) if (0..letters.letters.len() as u8).any(|i| u.keyed(i)) => {
                       seedrun::Keyed::Some
                   }
                   (None, Some(ch)) if ch.pubkeys && (0..ch.m).all(|i| ch.used.contains(&i)) => {
                       seedrun::Keyed::All
                   }
                   (None, Some(ch)) if ch.pubkeys => seedrun::Keyed::Some,
                   _ => seedrun::Keyed::None,
               };
       ```
       (by item b the block now prints on a later card without the TLV; a
       later card of a chain with the Pubkeys TLV keys every seat its
       shapes use, spec §5d L21980-21983, so its plates clause is the
       keyed one).
    e. D-AS5's mechanism (the typed-letter rule skips a kept seat; without
       it a kept seat on a card without the TLV, whose letter comes in
       through `seat_map = kept_letters` with no seed, is refused with
       `LetterTypedUnconfirmed`, `seating.rs:5761-5779`, and AP fails).
       mr-codec `crates/mr-codec/src/seating.rs`, `pub struct LetterInputs`
       (:5180) gains, after `skip_seat`:
       ```rust
           /// A chain run's kept seats (J1 plan D-AS5; plan review r1 STOP 2):
           /// the stored seats whose letter a card given to the run fixes
           /// (`ChainRun.kept_letters`). The typed-letter rule skips them: no
           /// "typed, not checked" line, no refusal, no consent. Empty on every
           /// other run.
           pub chain_kept: BTreeSet<u8>,
       ```
       Its `Debug` impl gains `.field("chain_kept", &self.chain_kept)` after
       `.field("skip_seat", &self.skip_seat)`. In `create_letters`, the
       typed-letter loop's head (`seating.rs:5722`,
       `if by_seed[i].is_some() || skip(i) || by_record[i] {`) becomes
       ```rust
               if by_seed[i].is_some() || skip(i) || by_record[i] || inputs.chain_kept.contains(&(i as u8))
               {
                   continue;
               }
       ```
       (rustfmt's form; the same condition also heads the loop at :5411,
       the key-mismatch check after "A given seed with a seat's fingerprint
       that does not derive the key", which stays unchanged: change the one
       at :5722, right after `let zero_unkeyed = …;` and `for i in 0..n {`)
       `crates/mr-codec/src/corpus_m10a.rs:1864`'s literal gains
       `chain_kept: BTreeSet::new(),` after `skip_seat: None,`. `create.rs`'s
       two literals (:2575, :2725) gain, after `skip_seat`:
       ```rust
           chain_kept: chain.as_ref().map_or_else(BTreeSet::new, |ch| {
               ch.kept_letters
                   .iter()
                   .enumerate()
                   .filter_map(|(i, l)| l.map(|_| i as u8))
                   .collect()
           }),
       ```
       (`kept_letters[i]` is `Some` exactly at a kept seat, A-3 and S-2 item
       7; a changed seat is `None`, so its letter is checked as today). The
       other `LetterInputs` literals (`m10a_seating.rs:2015`, `:2940`,
       `jf_seating.rs:534`) end in `..LetterInputs::default()` and are
       unchanged. A kept seat named in `--accept-typed-letter` on a card
       without the TLV is then taken with no line (FOLLOWUPS
       `mr-fold-j1-plan-r1-stops-deferred-minors`, M-1).
13. *The in-run layout* (plan review r1 O1): S-3 item 9's `(s_total, base0)`
    block sets the evaluators' chain layout for every kind of card. Right
    after the self-decode `let c: Card = chunked::decode_strings(&strings,
    network)?;` (:3219), before item 8's chain check:
    ```rust
        // The in-run evaluators' chain layout is the card's (plan review r1
        // O1): S_total and each shape's chain base.
        debug_assert_eq!(ev.chain_layout(), c.evaluator().chain_layout());
        for (k, e) in more_evs.iter().enumerate() {
            debug_assert_eq!(
                Some(e.chain_layout()),
                c.shape(k + 1).ok().map(|s| s.evaluator().chain_layout())
            );
        }
    ```
    Every FJ1 addendum and successor row then checks it (the test profile
    keeps debug assertions, §1); it holds on every first card and `upgrade`
    at `53113fef` (the full suite passed with it inserted, at the r1 STOPs
    fold).

**A-5. Kit sheets of a later card** (Build impact (19); spec §5d *Kit sheets of a later card* L21753-21846). Codec `kits.rs`:
- `KitCard` gains `pub later: Option<LaterKits>`; `pub struct LaterKits { pub main_seats: BTreeSet<u8> /* the new or changed seats */, pub main_letters: BTreeSet<u8> /* the letters of those seats' new seeds */, pub copies: Vec<(String, String)> /* (digest, set id) of each chain card given, in run order */, pub chain_keys: Vec<ChainKey>, pub hot_child: Option<(u8, ChildLength, u32)> /* the new card's hot entry (parent, length, index) */ }`; `pub struct ChainKey { pub name: chain_text::ChainKeyName, pub path: DerivationPath, pub fingerprint: Option<Fingerprint>, pub xpub: Option<Xpub> /* the run holds it at this path */, pub stubs: Vec<[u8; 4]>, pub first_card: String /* <d> */, pub source: chain_text::KeySource, pub hot_of: Option<(u8, ChildLength, u32)> /* this key is a card's hot seat: that card's hot entry */ }`.
- `mk1_seats` (:3173): with `later`, the result is filtered to `main_seats` (a sheet lists only the new or changed seats' plates). The kit's ms1 main list keeps only seeds whose letter is in `main_letters` (and, on a successor, H's new hot child, section H).
- *Extra plates on an addendum* (owner ruling 2026-10-15, accepting the r2 STOP 2 fold's STOP; spec §5d L22645: "extra plates for new seats follow §5c C1's placement"): on an addendum, extra plates go to its new seats only, `kc.addendum_seats` (set in A-4 item 6's `run_numbered` block); a first card's, a successor's and `upgrade`'s are unchanged (`addendum_seats` is `None`). In `build_kits` (`kits.rs:1747-1782`), the `if every {` line and the `keyed` statement after it become:
  ```rust
      if every {
          // On an addendum, extra plates go to its new seats only (spec §5d:
          // "extra plates for new seats follow §5c C1's placement"; owner
          // ruling 2026-10-15); on every other card, to every seat.
          let plated: Vec<u8> = (0..n)
              .filter(|i| card.addendum_seats.as_ref().is_none_or(|s| s.contains(i)))
              .collect();
          let keyed: Vec<u8> = plated
              .iter()
              .copied()
              .filter(|&i| card.seats[usize::from(i)].keyed)
              .collect();
  ```
  then `for j in (0..n).filter(|i| !keyed.contains(i)) {` becomes `for j in plated.iter().copied().filter(|i| !keyed.contains(i)) {` (its body unchanged: each plate's place still scans every seat, `(1..n)`); `keyed.len() == usize::from(n)` becomes `keyed.len() == plated.len()`; and the `unkeyed` statement becomes:
  ```rust
              let unkeyed: Vec<u8> = plated
                  .iter()
                  .copied()
                  .filter(|i| !keyed.contains(i))
                  .collect();
  ```
  `every` (:1744) is unchanged: it still asks whether the creator lists every seat's seed. Every other reader of extra plates reads `Kits.extras` (or `build_kits`' `extras`) and so follows with no change of its own: the label and placement lines (:1983-1994), the count line (:1996-2003), the `SEED_` lines (:2009), `Kits::total_line` (:1456), the creator's `EXTRA_PLATES_NOTE` notes (:2768), `executor_only_plates` (:3219: a parent seat now has no extra plate, and its holders by `mk1_seats` are none, so no line), the no-`mr` sheet's `SECOND_CARD_COPY` (:2970), `stored_with_covers_every_seat` (:3346), `Kits::survivable` (:1498, corpus and tests only), and in mr-cli `kitrun::mk_encode_lines` (`kitrun.rs:428`), `keep_old_extra_plates(!kits.extras.is_empty())` (`create.rs:3946`) and the closing checklist's extra seeds (`create.rs:4056`). On an addendum `keyed` and `unkeyed` hold new seats only, so `EVERY_XPUB` and the "this card carries the xpubs of …" line speak of the new seats. Pinned by `fj1_hot_at17_new_child_seated_parent`'s extra-plates leg.
- `Kit` gains `pub new_kit: Option<NewKitPart>`, `pub struct NewKitPart { pub mk1: Vec<ChainKeyName>, pub ms1: Vec<String> }`, built in `build_kits` for every kit when `later` is `Some`, `None` for an executor-mode heir (`card_mode(r)` with `executor()`). `mk1` = every chain key, ascending by seat then round, that the kit needs: (a) some shape of a card that has it uses the seat (true of every chain key by construction); (b) the main list does not give it (not: `key.name.seat ∈ kit.mk1` and `key.path` is that seat's path on the new card); (c) the role does not hold it: the role lists its letter; or `hot_of` is `Some((p, ..))` and the role lists `p`; or the role lists `hot` and `hot_of == later.hot_child`. `ms1` = each seed the role lists whose ms1 plate the main list does not give, labelled as the main list labels it ("seed B"; for `hot`, the kept hot child's label, "hot child 24/0 of seed B"), in the main list's order.
- `kitrun::print_kits`, right after the "  mk1 plates: …" line, when `kit.new_kit` is `Some`: `"  " + chain_text::new_kit_copies(&later.copies)`, `"  " + chain_text::new_kit_mk1(&part.mk1)`, and, when `part.ms1` is non-empty, `"  " + chain_text::new_kit_ms1(&part.ms1)`.
- `kitrun::mk_encode_lines` gains `later: Option<&LaterKits>`: after the "kit mk1 plate for seat" lines and before the "extra plate for seat" lines, one line per chain key some kit's part lists, ascending by seat then round: `chain_text::chain_key_filled(&k.name, &mk_encode_cmd(&PlateKey { xpub, path, fingerprint }, &k.stubs), &kits)` when `k.xpub` is `Some`, else `chain_key_copy_or_mint(&k.name, &k.first_card, origin, &show_path(&k.path), &plates::stub_flags(&k.stubs), k.source, &kits)`, `origin` = `--origin-fingerprint <fp>` or `--privacy-preserving`, `kits` = the names of the kits whose part lists it, in `--role` order. (With no kit lines and no extra lines they print right before `keep_old_extra_plates`'s line, which follows.) `Kits::total_line` and the count line at `kits.rs:1996` are unchanged (main lists only).
- `chainrun` builds `chain_keys`: for each card in run order (the chain cards given, then the new card), each shape k, each card seat i its shape uses: the key `(i, path)`, `path` the seat's origin path on that card (`card.card_seats().paths[i]` resolved, as `hot::derivation_path`); one `ChainKey` per distinct `(seat, path)`, the first card's letter and round; `stubs` = for each card in run order then each shape ascending that uses the key, that shape's stub (`CardStubSet::of_card(card).for_seat(i)` gives them in shape order), each stub once; `first_card` = the digest of the first chain card given whose shape uses it (a key the new card alone has is always in a main list); `fingerprint` = the Fingerprints entry any card that has the key declares there; `xpub` = the run's `--keys` value for seat i when its path is `path`, or a `--hot-key` value at `path`, or the new card's hot child's key at `path` when the run derives it (section H); `source` = `KeySource::Seed(letter)`, or `KeySource::HotChild` from that card's hot entry when `i` is its hot seat; `hot_of` likewise.
- Rows: `fj1_add_kit_sheets_new_seats_only` (A), `fj1_add_kit_sheet_new_kit_part` (X: its runs), `fj1_succ_kit_sheet_new_kit_retired_seat` (X), `fj1_hot_kit_sheet_new_kit_part` (H), `fj1_kit_sheet_new_kit_keyed` (X), `fj1_succ_kit_sheets_changed_seats_only` (S).

**A-6. Pubkeys on later cards** (Build impact (23), (31)): `keyed[i] = (entry, d)` for every card seat i whose path on the new card equals its path on a card given whose Pubkeys TLV keys it, `d` the first such card in run order. Step 10: such a seat needs no `--keys`, the no-key texts leave it out, its seat checks use the entry; a key given for it that is not the entry (compare xpubs at the path) is refused right after the seat's key is read: `chain_text::pubkeys_mismatch(i, d, letter, path)`, exit 1. Row `fj1_later_card_pubkeys` (X).

**A-7. What an addendum run prints** (spec §5d *`create` prints no address*, *The order of an addition*; decision D-AS6 places them): after `kitrun::keep_old_extra_plates`'s line (`create.rs:3946`) and before the order-of-a-move loop (:3960): the three `chain_text::order_of_an_addition(set_id, d)` lines, then `chain_text::at4(..)` once per shape (k ascending; `shape = (K ≥ 2).then_some(k)`; `hot_path = None` on an addendum), then `chain_text::at5(..)` per shape and per seat the shape uses that is not the hot seat (shapes ascending, seats ascending; `shape_flag_k = (K ≥ 2).then_some(k)`; `hot = false` on an addendum). `card_strings` = the run's printed card strings (`strings`, :3217); `chain_cards_given` = each `ChainCard.strings` in run order (`chain_text::card_value` quotes a chunked card). `<net>` = `network.to_string()`. Rows `fj1_add_order_of_an_addition`, `fj1_add_at4_text`, `fj1_add_at5_text` (S, through SA), and the X rows that run them.


**Bindings step 9 uses** (`kits`' K.4): `chainrun::chain_cards(chain: &Option<ChainRun>) -> Vec<Card>` (each `ChainCard.card` in run order, empty without a chain run) and `chainrun::at5_lines(run: &ChainRun, card: &Card, strings: &[String], network: Network) -> Vec<(u8, String)>` (the AT5 lines of A-7, seat and line, in print order); A-7 prints exactly `at5_lines`' lines. Write both in this step.

**From step 8** (needed here first, by an addendum's kit-sheet seat checks): build step 8's X1.1 (`SeatingCard`'s chain fields and `shape0_seats`) and X1.3 (`render::seat_checks_used`) in this step, as step 8 specifies them; step 8 then uses them.

#### The edits of step 4 (letter A)

#### Edit A1: `crates/mr-cli/src/create.rs` (insert-after)

````
    pub room: Option<u16>,
````

````rust
    /// Make an addendum of the live base card given, its shapes from
    /// `--shapes` (required; spec §5d).
    #[arg(long = "addendum-to", value_name = "mr1", value_parser = crate::common::CardString { mr1_only: true, md1: false }, requires = "shapes", conflicts_with_all = ["supersedes", "round", "template", "template_preset", "root", "seat_map", "hot_child", "hot", "hot_on", "hot_record", "hot_key", "hot_parent_passphrase", "hot_parent_fp", "retire_child", "first_hot_child", "compromised", "bundle_card", "bundle_account", "horizon", "room"])]
    pub addendum_to: Option<String>,
    /// Make a successor of the live base card given: a carry-over
    /// successor without `--room`, a room successor with it (spec §5d).
    #[arg(long, value_name = "mr1", value_parser = crate::common::CardString { mr1_only: true, md1: false }, conflicts_with_all = ["round", "hot", "hot_on", "root", "seat_map", "bundle_card", "bundle_account"])]
    pub supersedes: Option<String>,
    /// A seat the successor replaces, in card seats (repeatable; only with
    /// `--supersedes`).
    #[arg(long, value_name = "@i", requires = "supersedes")]
    pub replace: Vec<String>,
    /// Another card of the chain: each addendum of the live base card and
    /// any retired card (repeatable; one card per value, a chunked card's
    /// strings in one value separated by spaces).
    #[arg(long = "card", value_name = "mr1", value_parser = crate::common::CardString { mr1_only: true, md1: false }, requires = "later_card")]
    pub card: Vec<String>,
    /// Attest that the live base card has no addendum (required when no
    /// `--card` is an addendum of it).
    #[arg(long, requires = "later_card")]
    pub no_other_addenda: bool,
    /// The flags a carry-over successor refuses, in command-line order
    /// (spec §5d *The shapes a room successor takes*: "the first such flag
    /// on the command line"), recorded by [`CreateArgs::record_order`].
    #[arg(skip)]
    pub shape_flag_order: Vec<String>,
````

#### Edit A2: `crates/mr-cli/src/create.rs` (insert-before)

````
pub struct CreateArgs {
````

````rust
#[command(group(clap::ArgGroup::new("later_card").args(["addendum_to", "supersedes"])))]
````

#### Edit A3: `crates/mr-cli/src/create.rs` (replace)

````
        (self.card_order, self.key_owner) = card_order(m);
````

````rust
        (self.card_order, self.key_owner) = card_order(m);
        self.shape_flag_order = shape_flag_order(m);
````

#### Edit A4: `crates/mr-cli/src/create.rs` (insert-before)

````
/// A `--hot-record` value's syntax (spec §5c (a), §9 Q43): a usage error
````

````rust
/// The shape and field flags a carry-over successor refuses (spec §5d *The
/// shapes a room successor takes*), each as its refusal prints it (`None`
/// for a positional template), in command-line order.
pub(crate) const CARRY_OVER_FLAGS: [(&str, Option<&str>); 12] = [
    ("shapes", Some("--shapes")),
    ("template", None),
    ("template_preset", Some("--template-preset")),
    ("slots", Some("--slots")),
    ("preset", Some("--preset")),
    ("epochs", Some("--epochs")),
    ("delta_blocks", Some("--delta-blocks")),
    ("delta_seconds", Some("--delta-seconds")),
    ("anchor_height", Some("--anchor-height")),
    ("anchor_time", Some("--anchor-time")),
    ("own_wallet", Some("--own-wallet")),
    ("horizon", Some("--horizon")),
];

/// The ids of [`CARRY_OVER_FLAGS`] given on the command line, in
/// command-line order (each by its first index). A default value has an
/// index too (`--epochs` is a `SetTrue` flag whose default `false` clap
/// indexes), so only a value typed on the command line counts.
pub(crate) fn shape_flag_order(m: &clap::ArgMatches) -> Vec<String> {
    let mut v: Vec<(usize, &str)> = CARRY_OVER_FLAGS
        .iter()
        .filter(|(id, _)| m.value_source(id) == Some(clap::parser::ValueSource::CommandLine))
        .filter_map(|(id, _)| m.index_of(id).map(|i| (i, *id)))
        .collect();
    v.sort_unstable();
    v.into_iter().map(|(_, id)| id.to_owned()).collect()
}

````

#### Edit A5: `crates/mr-cli/src/create.rs` (insert-before)

````
pub(crate) mod hotrun;
````

````rust
pub(crate) mod chainrun;
````

#### Edit A6: `crates/mr-cli/src/create.rs` (replace)

````
pub fn run(a: &CreateArgs, network: Network, r: &mut Report) -> Result<u8, Failure> {
    run_mapped(a, None, network, r)
}
````

````rust
pub fn run(a: &CreateArgs, network: Network, r: &mut Report) -> Result<u8, Failure> {
    // Spec §5d *What `create` checks, in order*, steps 2 to 9: a chain run
    // (`--addendum-to` or `--supersedes`) checks the chain before today's
    // checks run on the new card (step 10).
    let chain = chainrun::prelude(a, network, r)?;
    run_mapped(a, None, chain, network, r)
}
````

#### Edit A7: `crates/mr-cli/src/create.rs` (replace)

````
    run_mapped(a, Some(raw), network, r)
````

````rust
    run_mapped(a, Some(raw), None, network, r)
````

#### Edit A8: `crates/mr-cli/src/create.rs` (replace)

````
fn run_mapped(
    a: &CreateArgs,
    raw: Option<&uprun::UpgradeRaw>,
    network: Network,
    r: &mut Report,
) -> Result<u8, Failure> {
    let mut nbx: Option<Numbering> = None;
    let res = run_numbered(a, raw, network, r, &mut nbx);
````

````rust
fn run_mapped(
    a: &CreateArgs,
    raw: Option<&uprun::UpgradeRaw>,
    chain: Option<chainrun::ChainRun>,
    network: Network,
    r: &mut Report,
) -> Result<u8, Failure> {
    let mut nbx: Option<Numbering> = None;
    let res = run_numbered(a, raw, chain, network, r, &mut nbx);
````

#### Edit A9: `crates/mr-cli/src/create.rs` (replace)

````
fn run_numbered(
    a: &CreateArgs,
    raw: Option<&uprun::UpgradeRaw>,
    network: Network,
    r: &mut Report,
    nbx: &mut Option<Numbering>,
) -> Result<u8, Failure> {
````

````rust
fn run_numbered(
    a: &CreateArgs,
    raw: Option<&uprun::UpgradeRaw>,
    chain: Option<chainrun::ChainRun>,
    network: Network,
    r: &mut Report,
    nbx: &mut Option<Numbering>,
) -> Result<u8, Failure> {
    let mut chain = chain;
````

#### Edit A10: `crates/mr-cli/src/upgrade.rs` (insert-after)

````
            room: self.room,
````

````rust
            addendum_to: None,
            supersedes: None,
            replace: Vec::new(),
            card: Vec::new(),
            no_other_addenda: false,
            shape_flag_order: Vec::new(),
````

#### Edit A11: `crates/mr-cli/src/create/sibling.rs` (replace)

````
fn read_one(
````

````rust
pub(crate) fn read_one(
````

#### Edit A12: `crates/mr-cli/src/create/chainrun.rs` (append)

````rust
//! Spec §5d *What `create` checks, in order*: a chain run of `create`
//! (`--addendum-to` or `--supersedes`). [`prelude`] runs steps 2 to 9 and
//! hands [`ChainRun`] to `create::run_numbered`, which runs step 10 (today's
//! checks on the new card) with the chain's inputs.

use std::collections::{BTreeMap, BTreeSet};

use mr_codec::Network;
use mr_codec::card::Card;
use mr_codec::chain::Chain;
use mr_codec::header::CardLink;
use mr_codec::seeds::SeedSet;

use super::CreateArgs;
use super::shapes::ShapeSpec;
use super::sibling::Given;
use crate::common::{Failure, Report};
use crate::keys::Keys;

/// The card a chain run makes (spec §5d *The three card kinds*, *Two
/// kinds*).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Kind {
    /// `--addendum-to`.
    Addendum,
    /// `--supersedes` without `--room`.
    CarryOver,
    /// `--supersedes` with `--room`.
    Room,
}

/// One card given to the chain run (spec §5d step 2): the `--addendum-to`
/// or `--supersedes` card first, then each `--card` in the order given.
pub(crate) struct ChainCard {
    /// `--addendum-to`, `--supersedes` or `--card`.
    pub flag: &'static str,
    /// Its value's position among its flag's values, from 1.
    pub position: usize,
    /// Its strings, as `common::card_value_strings` splits the value.
    pub strings: Vec<String>,
    /// The decoded card.
    pub card: Card,
    /// `sibling::read_one`'s `Given` for it (its `flag` the chain flag):
    /// `hotrun::history` resolves `--compromised` and `--hot-on` over these
    /// first (step H, H3), and nothing else reads it.
    pub given: Given,
}

/// What steps 2 to 9 decided, for step 10 (`create::run_numbered`).
pub(crate) struct ChainRun {
    /// The kind of card made.
    pub kind: Kind,
    /// The chain cards given, in the run's order.
    pub cards: Vec<ChainCard>,
    /// `Chain::read` over `cards` (the not-linked refusal already passed).
    pub chain: Chain,
    /// The `--sibling` and `--bundle-card` cards (`sibling::read_all`, step
    /// 2), a `--sibling` equal to a chain card left out (*The sibling
    /// check*).
    pub given: Vec<Given>,
    /// `--keys`, read once (step 8).
    pub keys: Option<Keys>,
    /// `--seeds`, read once (step 8).
    pub seed_set: Option<SeedSet>,
    /// The new card's link fields.
    pub link: CardLink,
    /// The new card's S_total.
    pub s_total: u16,
    /// The new card's shapes, each template in card seats (spec §5d).
    pub shapes: Vec<ShapeSpec>,
    /// For a carry-over successor: for each new shape, the chain card
    /// (index into `cards`) and shape it carries, whose header fields
    /// (a) … (i) it copies.
    pub carried: Vec<(usize, usize)>,
    /// An addendum's shape 0 mapping (fields (j) and (k)).
    pub shape0_mapping: Option<Vec<u8>>,
    /// The new card's m.
    pub m: u8,
    /// Each card seat's letter a card given fixes (kept seats), `None` for
    /// a changed seat, whose letter the run reads.
    pub kept_letters: Vec<Option<u8>>,
    /// Each card seat's round on the new card.
    pub rounds: BTreeMap<u8, u32>,
    /// The changed seats (an addendum's new seats, a carry-over's
    /// `--replace` seats, every seat of a room successor).
    pub changed: BTreeSet<u8>,
    /// The seats the new card's shapes use.
    pub used: BTreeSet<u8>,
    /// The seats a given card's Pubkeys TLV keys at the seat's path on the
    /// new card: (the entry's xpub, the first such card's digest).
    pub keyed: BTreeMap<u8, (bitcoin::bip32::Xpub, String)>,
    /// Whether the new card writes the Fingerprints TLV.
    pub fingerprints: bool,
    /// Whether the new card writes the Pubkeys TLV.
    pub pubkeys: bool,
    /// AT77's lines and AT89's dropped lines, by seat (stdout).
    pub seat_lines: Vec<(u8, String)>,
}

/// Steps 2 to 9 of *What `create` checks, in order* (spec §5d); `None`
/// when the run gives neither `--addendum-to` nor `--supersedes`.
pub(crate) fn prelude(
    a: &CreateArgs,
    network: Network,
    r: &mut Report,
) -> Result<Option<ChainRun>, Failure> {
    if a.addendum_to.is_none() && a.supersedes.is_none() {
        return Ok(None);
    }
    let _ = (network, r);
    todo!("GREEN A and S: steps 2 to 9, as the plan's step 4 and 5 give them")
}
````

#### Edit A13: `crates/mr-codec/src/card.rs` (replace)

(Q3 = A, owner ruling 3: the no-epoch-axis refusal does not apply to an addendum; Q16 = B3, owner ruling 2026-10-15: nor to a successor, so it is a first card's only.)

````rust
    if h.horizon.is_some() && !axes.iter().any(|a| a.has_axis()) {
        return Err(Error::HorizonNoEpochAxis);
    }
````

````rust
    // Only a first card (no link field) refuses a horizon with no epoch
    // axis: an addendum carries its parent's horizon and a successor its
    // predecessor's (or a room successor its `--horizon`), whether or not
    // its own shapes have an epoch axis (spec §3 *Horizon*, §5d; owner
    // rulings 2026-10-15, J1 plan Q3 and Q16 = B3).
    let first_card = h.link.is_none();
    if h.horizon.is_some() && first_card && !axes.iter().any(|a| a.has_axis()) {
        return Err(Error::HorizonNoEpochAxis);
    }
````

#### Edit A14: `crates/mr-codec/src/eval.rs` (replace)

(Q15, owner ruling 4: the set-wide e_hi's codec half, edits A14 to A18.)

````rust
    /// inputs.
    caches: std::sync::Arc<SlotCaches>,
}
````

````rust
    /// inputs.
    caches: std::sync::Arc<SlotCaches>,
    /// The other shapes of this shape's set when the set has addenda (spec
    /// §7 *Recovery*; J1 plan Q15), [`Evaluator::with_set_peers`]; empty
    /// otherwise.
    set_peers: Vec<Evaluator>,
}
````

#### Edit A15: `crates/mr-codec/src/eval.rs` (replace)

````rust
            caches: std::sync::Arc::default(),
        };
        ev.chain_slots = ev.rows.len() as u64 + 1;
````

````rust
            caches: std::sync::Arc::default(),
            set_peers: Vec::new(),
        };
        ev.chain_slots = ev.rows.len() as u64 + 1;
````

#### Edit A16: `crates/mr-codec/src/eval.rs` (insert-after)

````rust
    /// S_total and base_k ([`Evaluator::with_chain`]).
    pub fn chain_layout(&self) -> (u16, u16) {
        (
            u16::try_from(self.chain_slots).unwrap_or(u16::MAX),
            u16::try_from(self.chain_base).unwrap_or(u16::MAX),
        )
    }
````

````rust

    /// This shape with `peers` as its set peers (spec §7 *Recovery*, a set
    /// with addenda; J1 plan Q15): [`crate::guard::e_hi`] is then the
    /// largest of its own and every peer's, capped at its own last valid
    /// epoch, so every guardrail and scan that reads e_hi reads the
    /// set-wide one. Each peer's own peers are dropped. The reorder memo is
    /// replaced, since a sweep's cap reads e_hi (spec §6 *How far `create`
    /// checks*); the slot caches depend on no e_hi and are kept.
    pub fn with_set_peers(mut self, peers: Vec<Evaluator>) -> Evaluator {
        self.set_peers = peers
            .into_iter()
            .map(|mut p| {
                p.set_peers = Vec::new();
                p
            })
            .collect();
        self.reorder_memo = ReorderMemo::default();
        self
    }

    /// The set peers ([`Evaluator::with_set_peers`]); empty unless given.
    pub fn set_peers(&self) -> &[Evaluator] {
        &self.set_peers
    }
````

#### Edit A17: `crates/mr-codec/src/guard.rs` (replace)

````rust
/// the largest, capped at the set's last valid epoch. 0 with no epoch axis.
pub fn e_hi(ev: &Evaluator, tip: Tip, horizon_years: u32) -> u64 {
    if !ev.axis().has_axis() {
        return 0;
    }
````

````rust
/// the largest, capped at the set's last valid epoch. 0 with no epoch axis.
/// On a shape with set peers (a set with addenda, spec §7 *Recovery*; J1
/// plan Q15; [`Evaluator::with_set_peers`]): the set-wide e_hi, the
/// largest of its own and each peer's, capped at its own last valid epoch.
pub fn e_hi(ev: &Evaluator, tip: Tip, horizon_years: u32) -> u64 {
    let own = shape_e_hi(ev, tip, horizon_years);
    if ev.set_peers().is_empty() || !ev.axis().has_axis() {
        return own;
    }
    let Some(last) = ev.set_last_valid_epoch() else {
        return own;
    };
    ev.set_peers()
        .iter()
        .map(|p| shape_e_hi(p, tip, horizon_years))
        .fold(own, u64::max)
        .min(last)
}

/// One shape's own e_hi: [`e_hi`] without set peers.
fn shape_e_hi(ev: &Evaluator, tip: Tip, horizon_years: u32) -> u64 {
    if !ev.axis().has_axis() {
        return 0;
    }
````

#### Edit A18: `crates/mr-codec/src/chain.rs` (append)

````rust

/// The set id a card's set is named by (spec §7 *Recovery*, a set with
/// addenda; J1 plan Q15): an addendum's `parent_set_id`, any other card's
/// own set id.
pub fn set_key(card: &Card) -> [u8; 8] {
    match card.header.link {
        Some(crate::header::CardLink::Addendum { parent_set_id, .. }) => parent_set_id,
        _ => *card.set_id().as_bytes(),
    }
}

/// Every shape of every card among `cards` whose [`set_key`] is `key`, in the
/// order given, shapes ascending (J1 plan Q15: a new addendum's set peers in
/// `create`).
pub fn set_shapes(
    cards: &[Card],
    key: &[u8; 8],
) -> Result<Vec<crate::eval::Evaluator>, crate::Error> {
    let mut out = Vec::new();
    for c in cards.iter().filter(|c| set_key(c) == *key) {
        for k in 0..c.shape_count() {
            out.push(c.shape(k)?.evaluator().clone());
        }
    }
    Ok(out)
}

/// Shape `k` of card `i` with its set's other shapes as set peers (spec §7
/// *Recovery*; J1 plan Q15): when some card among `cards` with card `i`'s
/// [`set_key`] is an addendum, the peers are every shape of every such card
/// but shape `k` of card `i`; otherwise none, and a set without addenda
/// keeps each shape's own e_hi.
pub fn set_evaluator(
    cards: &[Card],
    i: usize,
    k: usize,
) -> Result<crate::eval::Evaluator, crate::Error> {
    let key = set_key(&cards[i]);
    let ev = cards[i].shape(k)?.evaluator().clone();
    let has_addendum = cards.iter().any(|c| {
        set_key(c) == key
            && matches!(
                c.header.link,
                Some(crate::header::CardLink::Addendum { .. })
            )
    });
    if !has_addendum {
        return Ok(ev);
    }
    let mut peers = Vec::new();
    for (j, c) in cards.iter().enumerate().filter(|(_, c)| set_key(c) == key) {
        for kk in 0..c.shape_count() {
            if (j, kk) != (i, k) {
                peers.push(c.shape(kk)?.evaluator().clone());
            }
        }
    }
    Ok(ev.with_set_peers(peers))
}
````

#### Edit A19: `crates/mr-codec/src/error.rs` (insert-after)

(J1 build addendum U7, A-4 item 6 change (1): the text of a role on an addendum that lists the live base card's hot child letter.)

````rust
    /// A role that lists the hot child's own letter (spec §5c L3069).
    #[error(
        "role {name} lists letter {letter}, the hot child's own: list `hot` to hold child {child} of seed {parent}"
    )]
    RoleChildLetter {
        /// The participant.
        name: String,
        /// The child's letter.
        letter: char,
        /// `<len>/<i>`.
        child: String,
        /// The parent's letter.
        parent: char,
    },
````

````rust
    /// A role on an addendum that lists the live base card's hot child
    /// letter (fold J, slice J1; J1 build addendum U7): an addendum cannot
    /// change the hot seat.
    #[error(
        "role {name} lists letter {letter}, the hot child's own: an addendum cannot change the hot seat (child {child} of seed {parent}), so leave {letter} out of this role, or the role out when {letter} is all it lists"
    )]
    RoleChildLetterAddendum {
        /// The participant.
        name: String,
        /// The child's letter.
        letter: char,
        /// `<len>/<i>`.
        child: String,
        /// The parent's letter.
        parent: char,
    },
````

#### Edit A20: `crates/mr-codec/tests/m9_guard.rs` (insert-after)

(J1 build addendum U7: edit A19's variant's fixture, which `m9_guard_separators_error_display` requires of every declared `Error` variant.)

````rust
        Error::RoleChildLetter {
            name: s("bob"),
            letter: 'K',
            child: s("24/0"),
            parent: 'A',
        },
````

````rust
        Error::RoleChildLetterAddendum {
            name: s("bob"),
            letter: 'K',
            child: s("24/0"),
            parent: 'A',
        },
````

#### Step 4's run

```sh
touch crates/mr-cli/src/create/chainrun.rs
python3 scripts/plan-edits.py design/PLAN_build_fold-j1.md --step A
```

Expected: `plan-edits: applied 20 edit(s) of step A …`.
Then write this step's code (and run its commands) as its "What to build" says. Then run:

```sh
cargo build --locked --all-targets > target/gate/A-build.log 2>&1; echo "build exit $?"
cargo fmt --check; echo "fmt exit $?"
cargo clippy --locked --all-targets -- -D warnings > target/gate/A-clippy.log 2>&1; echo "clippy exit $?"
RUSTDOCFLAGS="-D warnings" cargo doc --locked --workspace --no-deps --document-private-items --all-features > target/gate/A-rustdoc.log 2>&1; echo "rustdoc exit $?"
cargo nextest run --locked --no-fail-fast > target/gate/A.log 2>&1; echo "nextest exit $?"
grep -E '^ +Summary' target/gate/A.log
S=A; python3 - "$S" target/gate/A.log <<'PY'
import re, sys
order = "WCASHVXKP"
s, log = sys.argv[1], sys.argv[2]
t = open("design/PLAN_build_fold-j1.md").read()
t = t[t.index("\n| Row | File | Home |\n|---") + 1:]
t = t[: t.index("\n\n")]
home = dict(re.findall(r"^\| `(fj1_[a-z0-9_]+)` \| `[a-z0-9_]+\.rs` \| ([A-Z]) \|", t, re.M))
fails = set(re.sub(r".*\) ", "", l).strip() for l in open(log) if re.match(r"^ +FAIL \[", l))
fails = {f.split("::")[-1] if "::fj1_" in f else f for f in fails}
bad_old = sorted(f for f in fails if f in home and order.index(home[f]) <= order.index(s))
other = sorted(f for f in fails if f not in home)
print("rows homed at or before", s, "that fail:", bad_old or "none")
print("other failing tests:", other or "none")
print("step-ok" if not bad_old and not other else "step-FAIL")
PY
```

Expected: `build exit 0`, `fmt exit 0`, `clippy exit 0`, `rustdoc exit 0` (CI's `doc` job), `nextest exit 0`
when this step's rows are the last homed rows, else `nextest exit 100`;
the script's last line `step-ok` (every row homed at or before A
passes, every other test of the suite passes, and only rows homed later
fail). Any `step-FAIL`: fix this step's code; a failure that this step's
text does not explain: stop and ask. Then:

```sh
git add -A crates scripts design
git status --short | grep -vE '^(A|M|D)  (crates|scripts|design)/'; echo "unexpected: $?"
git commit -m "GREEN A: fold J slice J1, create --addendum-to" -m "Plan design/PLAN_build_fold-j1.md step 4. $(grep -E '^ +Summary' target/gate/A.log | sed 's/^ *//')"
```

Expected: `unexpected: 1` (nothing outside `crates/`, `scripts/` and
`design/`); one commit (add the attribution lines of your system reminder
with `-m`).

### Step 5: GREEN S, `create --supersedes` (letter S)

#### Items

- Build impact **(11)**: the two kinds and their refusals, the absorbed shapes in σ order, the room successor's `<file>`, dropping a seat (AT89), rounds computed, AT76, AT77, AT88, the no-key texts of a chain run, the Fingerprints TLV after a card without it, the sibling exemption, the kit sheets of a later card (changed seats), the order of a successor, AT14, AT8 and AT9 (printed from section C's `chain::report`).
- **(26)**: a positional template and `--template-preset` refused after parsing with the carry-over or room text.
- **(28)** `create` half: `create --supersedes` prints `chain::report`'s lines (the kind a reader sees), never its run's own kind.
- **(29)**: a seat's round on a card without the path convention, read from its origin path's form.
- `--supersedes` leaves `REMOVED_FLAGS` (S1) and `m13a_create_removed_flags_rejected` and its TRACE row (R24, R25).

#### What exists

As step A, plus: `common.rs:2094-2109` `REMOVED_FLAGS` holds `"--supersedes"` (:2108); `tests/m13a_create_core.rs:1140` passes `&["--supersedes", "abcd"]` and asserts "error: unexpected argument '--supersedes' found"; TRACE row `m13a_create_removed_flags_rejected` lists `--supersedes` among removed flags. `card::round_of(rounds, seat)` `crates/mr-codec/src/card.rs:285`; `card::convention_path(seat, round, network)`. The `--room` default: `create.rs:2325-2329` (`a.room.unwrap_or(CREATE_ROOM)`).

#### What to build

**S-1. Clap.** Edit A1's `supersedes` conflicts (`round`, `hot`, `hot_on`, `root`, `seat_map`, `bundle_card`, `bundle_account`), `replace` `requires = "supersedes"`. A positional template, `--template-preset` and the shape flags are NOT clap conflicts with `--supersedes` (they are refused in step 7 with §5d's texts); `--shapes` with a positional template or `--template-preset` stays today's clap conflict (:75), which fires first. Rows `fj1_succ_round_usage`, `fj1_succ_bundle_flags_usage`, `fj1_hot_flags_usage` (H), `fj1_later_card_root_and_seat_map_usage`.

**S-2. `prelude` for `--supersedes`.** Steps 2 to 4 as A-2 (flag `ChainFlag::Supersedes`). Then:
1. *Step 5, AT74* (spec §5d L21043-21048): `kind` = `Room` when `a.room.is_some()`, else `CarryOver`. A carry-over refuses on either contiguity failure (its full text). A room successor refuses a gap (x > y) and, on an overlap (x < y), prints `r.warn(e.room_successor_text())` (section C's method: the AT74 overlap text without "; a room successor (`--supersedes … --room`) given every card moves both") and goes on; remember `overlap_warned = true`.
2. *Step 6*: the first chain-wide `ChainError` refuses, exit 1; when it is check 3 and `overlap_warned`, its text is section C's room-successor form (ending "; a room successor cannot absorb both: start a new seed set, giving every card of this set as `--sibling`"). Row `fj1_succ_overlap_with_new_seats_refused`.
3. *AT30* (D-AS4): `a.no_fingerprints` and `cards[0]` carries the Fingerprints TLV → `chain_text::AT30`, exit 1 (carry-over and room alike; spec L21926-21930). Row `fj1_later_card_no_fingerprints_refused`. Then `fingerprints` (item 7's field) is computed here, before step 8's key read (plan review r1 STOP 2).
4. *Step 7, in this order* (spec L21880-21891):
   a. `cards[0]` has no path convention (`!header.path_convention`) and `kind == CarryOver` → `chain_text::no_path_convention(d0)`, exit 1.
   b. `kind == CarryOver` and `a.shape_flag_order` (edit A3) is non-empty → `Failure::usage(chain_text::carry_over_flag(flag))` for its first id, `flag` from `CARRY_OVER_FLAGS` (`None` for `template`).
   c. `kind == Room` and a positional template or `--template-preset` is given (first of the two by `shape_flag_order`) → `Failure::usage(chain_text::room_template(flag))`.
   d. `kind == Room` and no `--shapes` → `Failure::usage(chain_text::ROOM_WITHOUT_SHAPES)`.
   e. `kind == CarryOver` and `a.replace` empty → `Failure::usage(chain_text::NO_REPLACE)`.
   f. Each `--replace` value parsed as `@<i>` (or `<i>`, `typed_j`, :628): a seat no card given has (`i ≥ m` of every chain card) → `Failure::usage(replace_no_seat(i))`; a seat given twice → `Failure::usage(replace_twice(i))`; in the order given.
   g. Room: `specs = shapes::read(--shapes)`, every block in card seats (each block's mapping as a later shape's, block 0 included: a successor is a base card, so block 0 must use `@0 … @(n₀−1)` exactly, today's rule at step 10); `kept = ∪ mappings`; a card seat below `max(kept)` not in `kept` → `chain_text::at89_lower_seat(i)` (the lowest such seat), exit 1; the dropped seats are the chain's seats above `max(kept)` (each prints `at89_dropped(i, letter)` on stdout, ascending, into `seat_lines`); seats a block maps above the chain's highest seat are added seats.
   h. Rounds (spec L20628-20648, Build impact (29)): the changed seats are `--replace`'s (carry-over) or every seat of the new card (room). For each changed seat i: `1 + max(round of i on c)` over every card c given with `--supersedes` or `--card` on which i has a round, else 0. The round of seat i on a card with the path convention is `card::round_of(header.rounds, i)` (0 when absent); on a card without it, `r` when its origin path is `m/270028'/<coin>'/(32·r + i)'` (`<coin>` = `network.coin_type()`; each step hardened; `r = (n − i) / 32` when `n ≥ i` and `(n − i) % 32 == 0`), and none otherwise. A kept seat (carry-over) keeps its round. Rows `fj1_succ_rounds_computed`, `fj1_succ_explicit_convention_path_round`, `fj1_succ_no_path_convention_then_runs`.
5. *Step 8, letters* (spec L21892-21901):
   a. Keys and seeds read once (as A-2 step 8).
   b. **AT76** on stderr (`r.note`), for every changed seat but the hot seat (section H decides when the hot seat is derived) whose key is missing or whose key's path is not `convention_path(i, round_i)`, ascending: `chain_text::at76(i, letter_i, path_i)`, `letter_i` the seat's letter on the successor (kept for a room successor's kept seat; the run's `--word1`/seed letter for a `--replace` seat, `None` when nothing names it). On a room successor, when at least one AT76 line prints, `r.note(chain_text::ROOM_LINE)` first.
   c. **AT88**: a `--replace` seat (not the hot seat) whose letter neither `--word1 @i=` nor a seed in `--seeds` names → `chain_text::at88(i)`, exit 1 (the first, ascending). A seat a room successor adds with no letter: today's no-letter refusal at step 10.
   d. **Fresh letters**: a `--replace` seat's letter equal to the seat's old letter is a privacy replacement (no freshness test); any other letter, and an added seat's, must be fresh (A-2 step 8's rule, the cards given being the chain cards and `given`): else `at15_seat(..)`, or `at17_first(NoLetterFor::Seat(i), ..)` when no letter is fresh at all.
6. *Step 9*: section H (`hotrun`), when the predecessor has a hot entry.
7. `ChainRun` for a successor: `link = CardLink::Successor { pred_digest: cards[0]'s digest bytes, pred_set_id: cards[0]'s set id bytes }`; carry-over: `s_total = cards[0]'s S_total`, `shapes` = the chain's shapes in σ order (the live base card's shapes 0 … K−1, then each live addendum's shapes in `σ_base` order (a card `chain.dup_of(i)` names as a copy is skipped: J1 plan review r2 s1-3 I-1, R6; J1 build addendum U8)), each as `chainrun::carried_spec(&cards[c].card, j, template)` (S-3 item 9; `template` the chain shape's template in card seats, `CardShape::in_card_seats(describe::template_text(&walk))` of that shape's payload), and `carried[k] = (c, j)` (card index, shape); room: `s_total = Σ S_k + a.room` (`--room n`, 16 when the run gives `--room 16`), `shapes = specs`; `kept_letters` = each kept seat's letter on the chain; `rounds`; `changed`; `used`; `keyed` (A-6); `fingerprints` = carry-over: `cards[0]` carries the TLV; room: `!a.no_fingerprints` (spec L21930-21934); `pubkeys` as A-3; `seat_lines` = the AT77 lines (S-3) and AT89's dropped lines, by seat.

**S-3. Step 10 for a successor** (as A-4, with these differences):
1. Numbering: identity over `0..m`; shape 0 is the successor's shape 0 (`@0 … @(n₀−1)`), so it is built as today (a successor is a base card; no `shape0_mapping`).
2. Keys: the run takes a key for every seat of the successor but the hot seat when the run derives it (section H) and but `keyed`: a kept seat's at its unchanged path (carry-over), every changed seat's at its computed round. No-key texts as A-4 step 4, the entries over every seat needing a key, a carry-over's kept hot seat as `no_key_entry(h, path, true)` and its one-seat text `no_key_hot_chain(..)` (section H). Row `fj1_succ_no_key_texts`.
3. Right after a seat's key is read (today's key-at-path checks, `seat_keys`), when the cards given carry the Fingerprints TLV (`cards[0].card.card_seats().fingerprints.iter().any(Option::is_some)`; not `chain.fingerprints`, which on a room successor is this run's `--no-fingerprints` decision; spec L20648-20651 "on a chain with the Fingerprints TLV"; plan review r2 s4-6 I-4) and the seat has a fingerprint there (`fp_seat` = the first `Some` of `x.card.card_seats().fingerprints.get(usize::from(i)).copied().flatten()` over the cards given `x` in run order, printed as hex; a seat with none is not tested): a kept seat (not in `--replace`; on a room successor every seat the chain has) whose key's master fingerprint differs from `fp_seat` → `chain_text::at89_kept_fingerprint(i, fp, L, fp_seat)`, exit 1; a privacy replacement (`--replace @i` with the old letter) whose key's fingerprint differs from `fp_seat`, under the same condition → `at15_seat(L, i, d, free)` (`d` the first card naming L). Then A-6's Pubkeys mismatch. (FOLLOWUPS r2 M-3 records that their order on one key is unstated: author choice D-AS7, fingerprint first.) Rows `fj1_succ_room_kept_fingerprint_refused`, `fj1_succ_privacy_fingerprint_refused`.
4. The header: `link`; `horizon` = the run's `horizon` (item 8: `cards[0]`'s, a room successor's `--horizon` replacing it; carry-over refuses `--horizon` in step 7); `bundle` = `cards[0]`'s bundle list (its hot entry by section H); per shape, a carry-over copies fields (a) … (i) of the chain shape (`axis`, `units`, `slots`, `table`, `own_wallet`) verbatim from `cards[carried[k].0]`'s header (shape 0's fields are `Header`'s own; shape k ≥ 1's its `ShapeHeader`), and its mapping (an addendum's shape 0: its `shape0_mapping`); a room successor builds its shapes from `<file>` as a `--shapes` run does; `room = s_total − Σ S_k`; rounds from `chain.rounds`.
5. The sibling exemption, the role checks and the guardrails per shape as A-4 (a carry-over's guardrails run on the copied fields: S-3 item 9 gives step 10 those fields).
6. Prints, after `card digest:` (:3684) (D-AS6): the `chain::report` lines (section C: AT8, AT9, its dropped and new forms, "its chain card was not given"; computed on `[cards…, c]` as a reader of the new card sees them), then `seat_lines` in seat order (AT77 forms, section H's hot forms at the hot seat, AT89's dropped lines). After `keep_old_extra_plates`'s line: the five `chain_text::order_of_a_successor(set_id, d, old_set_id)` lines, then `chain_text::at14(old_set_id, d)`, then AT4 per shape (`hot_path` = the hot seat's path on the new card when shape k uses it, filled), then AT5 (A-7; `hot` when the shape uses the hot seat, the hot seat itself skipped). The order of a move (:3960) prints only for `given` `--sibling` cards, as today (the `--supersedes` card is not in `given`).
7. AT77 (non-hot forms; S-2 step 7): per `--replace` seat but the hot seat, ascending: `at77_privacy(i, L, r)` when the letter is the old one, else `at77_seed(i, L', L, r)`.
8. *The horizon on a successor* (J1 plan Q16 = A1 and B3; owner ruling 2026-10-15: "The existence of a horizon should not constrain our shapes"). A-4 item 10's block becomes, in full:
   ```rust
    let horizon = match &chain {
        // An addendum's horizon is its set's (A-4 item 10, unchanged).
        Some(ch) if ch.kind == chainrun::Kind::Addendum => ch.cards[0].card.header.horizon,
        // A successor without `--horizon` takes its predecessor's horizon
        // (spec §5d: a carry-over changes no other field; a room successor
        // takes the predecessor's horizon), whatever its own shapes' epoch
        // axis, and its guardrails and printed lines read it (spec §3
        // *Horizon*, §6: "the card's horizon field when present"; J1 plan
        // Q16 = A1 and B3).
        Some(ch) if a.horizon.is_none() => ch.cards[0].card.header.horizon,
        _ => match a.horizon {
            None => None,
            Some(y) if y < u32::from(header::HORIZON_MIN) => {
                return Err(Failure::fail(format!(
                    "`--horizon {y}`: the horizon is at least 11 years; 10 is the default and is written by omitting the field, and no card sets a horizon below it (§3)"
                )));
            }
            Some(y) if y > 31 => {
                return Err(Failure::fail(format!(
                    "`--horizon {y}`: the horizon field holds 11 … 31 years (§3)"
                )));
            }
            // A first card's refusal only: a room successor's `--horizon` is
            // taken whatever its shapes' epoch axis (spec §3 *Horizon*; J1
            // plan Q16 = B3).
            Some(_) if !any_axis && chain.is_none() => {
                return Err(Failure::fail(
                    "`--horizon`: this card has no epoch axis, so no e_hi to move (§3)",
                ));
            }
            Some(y) => Some(y as u8),
        },
    };
   ```
   The inner match is today's four arms (`create.rs:2249-2266`) with the no-epoch-axis arm's guard extended by `&& chain.is_none()`; its texts are unchanged. Which arm each run takes: a first card's and `upgrade`'s runs (`chain` is `None`) take the inner match, exactly today's block; an addendum the first arm; a carry-over the second (it refuses `--horizon` in step 7, so `a.horizon` is `None`); a room successor without `--horizon` the second, whatever `any_axis` is; a room successor with `--horizon` the inner match, so `--horizon 10` and `--horizon 32` are refused with today's texts, and `--horizon 25` on shapes with no epoch axis is taken. `horizon_years` follows as today, so every guardrail, `policy::scan_lines`, the sweeps and the "horizon:" lines use this value, and item 4's header horizon is this value. The run's self-decode (`card::check_header_flags`, `create.rs:3173`) accepts a successor whose shapes have no epoch axis by edit A13. On a set where no shape has an epoch axis the horizon moves nothing: `guard::e_hi` is 0 for a shape without an axis (`guard.rs:2284-2286`), so shape 0's horizon line reads "horizon: <y> years: the heir's default scan covers epochs 0 … 0 (…)" (a later shape without an axis prints none, today's rule) and every shape's default scan is epoch 0, as today; the set-wide e_hi (A-4 item 11, Q15) is unchanged. Row `fj1_succ_room_takes_fields` (edit R38).

9. *A carry-over's shapes in step 10* (plan review r1 s4-6 I-5). Step 10
   builds every shape of a carry-over from its `ShapeSpec` exactly as it
   builds a `--shapes` block's (the axis from the delta and anchor fields,
   the rows through `slots_of`, `guard::writer_policy`, `rows::resolve`,
   the evaluator, the own-wallet marks, the guardrails, the horizon lines),
   so S-2 item 7 fills each spec with the chain shape's own fields:
   - `crates/mr-cli/src/create/shapes.rs`: `Slots` gains a third variant,
     after `File`:
     ```rust
         /// A carried shape's rows 1 … S − 1 (a carry-over successor, step S of
         /// the J1 plan: `chainrun::carried_spec`); never read from a file.
         Rows(Vec<mr_codec::eval::Row>),
     ```
   - `create.rs` `slots_of` (:760) gains, after the `Preset` arm:
     ```rust
             // A carried shape's rows (a carry-over successor): no file and no
             // flag names them (plan review r1 STOP 1).
             shapes::Slots::Rows(r) => {
                 Ok((r.clone(), "the carried shape's rows".to_owned(), Vec::new()))
             }
     ```
     so `policy::table_lines` prints "slot table (the carried shape's rows):
     <S> slots" for it (the spec defines no `<source>` text: this plan
     decides it, a constant that quotes no value). The empty line list
     means `slots_lines` rewrites no refusal with a `--slots` line number
     (`create.rs:742-757`). A carried preset prints today's "slot table
     (preset <name>): …".
   - `crates/mr-cli/src/create/chainrun.rs` gains (compiled and fmt-clean at
     the fold of review r1, with every block of steps L to P applied):
     ```rust
     /// A carry-over successor's shape: card `card`'s shape `j` as the
     /// `ShapeSpec` step 10 reads exactly as it reads a `--shapes` block (spec
     /// §5d *Two kinds*: a carry-over changes no field of a shape), with
     /// `template` its template in card seats: the epoch axis, the slot table (a
     /// preset by its name, else its rows) and the own-wallet rows. `epochs` is
     /// true: `--epochs` is refused on a carry-over (step 7(b)) and the card that
     /// holds the shape was made with whatever its delta needed.
     pub(crate) fn carried_spec(card: &Card, j: usize, template: String) -> Result<ShapeSpec, Failure> {
         let shape = card.shape(j)?;
         let axis = shape.evaluator().axis();
         let slots = match shape.table() {
             mr_codec::header::SlotTable::Preset(id) => {
                 super::shapes::Slots::Preset(mr_codec::rows::Preset::from_id(*id)?.name().to_owned())
             }
             mr_codec::header::SlotTable::Rows(r) => super::shapes::Slots::Rows(r.clone()),
         };
         let own_wallet = shape.own_wallet().map_or_else(Vec::new, |m| {
             m.iter()
                 .enumerate()
                 .filter(|(_, x)| matches!(x, mr_codec::header::OwnMark::Marked { .. }))
                 .map(|(i, _)| i + 1)
                 .collect()
         });
         Ok(ShapeSpec {
             template,
             preset: None,
             slots,
             epochs: true,
             delta_blocks: axis.delta_height,
             delta_seconds: axis.delta_time,
             anchor_height: axis.anchor_height,
             anchor_time: axis.anchor_time,
             own_wallet,
         })
     }
     ```
     A preset table's rows, given to `writer_policy` again, give the same
     preset, and a rows table its rows (`rows::writer_table`'s canonical
     table; the card's table was written canonical), so the evaluator,
     guardrails and lines are the carried shape's. `writer_policy`'s
     tip-dependent refusals (a slot ending before the first receivable
     epoch) and the guardrails then run at this run's tip, as this item 5
     says.
   - `create.rs`, the in-run chain layout (plan review r1 O1: an addendum's
     evaluators took `Σ S_k + room` and base 0, not its parent's S_total and
     σ_base, so `index_limit_epoch`, the set-end guard and the BIP 388 text's
     chain index ran on another layout than the card's). Today's lines
     :2359-2366, from `// S_total = Σ S_k + room; shape k's chain base Σ_{j<k} S_j.`
     through `let mut base = u16::from(s_count);`, become (compiled with the
     blocks applied):
     ```rust
         // S_total = Σ S_k + room; shape k's chain base Σ_{j<k} S_j. A later card
         // keeps its chain's layout (spec §3 *Shapes*, §5d): a carry-over
         // successor its predecessor's S_total, an addendum its parent's S_total
         // with its shapes from σ_base on (plan review r1 O1).
         let (s_total, base0) = match &chain {
             Some(ch) if ch.kind == chainrun::Kind::CarryOver => (ch.s_total, 0),
             Some(ch) if ch.kind == chainrun::Kind::Addendum => {
                 let mr_codec::header::CardLink::Addendum { sigma_base, .. } = ch.link else {
                     unreachable!("an addendum's ChainRun.link is CardLink::Addendum (A-3)")
                 };
                 (ch.s_total, u16::from(sigma_base))
             }
             _ => (
                 u16::from(s_count) + built.iter().map(|b| u16::from(b.s_count)).sum::<u16>() + room,
                 0,
             ),
         };
         let ev = Evaluator::from_walk(walk.clone(), axis, expanded)
             .map_err(|e| at_line(Failure::from(e)))?
             .with_chain(s_total, base0);
         let mut more_evs: Vec<Evaluator> = Vec::with_capacity(more.len());
         let mut base = base0 + u16::from(s_count);
     ```
     (the loop that follows is unchanged). A carry-over is a `--supersedes`
     run without `--room`, and `--room` is a clap conflict of
     `--addendum-to`, so `room` is today's default on both and these arms
     leave it unused; item 4's and A-4 item 7's header `room = s_total − Σ
     S_k` use this `s_total`: the predecessor's or the parent's room left.
     A-4 item 13's debug assertion checks the layout against the card the
     run decodes.
   - Row `fj1_succ_carry_over_makes_successor` asserts, for each shape k of
     the new card, that `axis()` of its evaluator, `table()`, `own_wallet()`,
     `seats()` and `evaluator().walk().units` equal those of the chain
     card's shape `carried[k]` (read from the decoded cards: N's shapes for
     S), and `header.s_total()` equals N's.

#### Texts (for chain_text.rs)

edit R41 (one block, ≈560 lines): `card_value`, `chain_cards`, `at4`, `at5`, `order_of_an_addition`, `order_of_a_successor`, `at14`, `ChainFlag`, `at6_create_retired`, `at6_create_addendum`, `addenda_answer_needed`, `no_other_addenda_with_addendum`, `at16_list`, `at16_one`, `at15_seat`, `at15_hot_parent`, `NoLetterFor`, `at17_first`, `at18_slots`, `AT18_EIGHT_SHAPES`, `AT30`, `pubkeys_mismatch`, `at76`, `at77_privacy`, `at77_seed`, `at88`, `at89_lower_seat`, `at89_dropped`, `at89_kept_fingerprint`, `no_path_convention`, `carry_over_flag`, `room_template`, `ROOM_WITHOUT_SHAPES`, `ROOM_LINE`, `NO_REPLACE`, `replace_no_seat`, `replace_twice`, `no_key_entry`, `no_keys_chain`, `no_key_seat_chain`, `no_key_hot_chain`, `new_kit_copies`, `ChainKeyName`, `new_kit_mk1`, `new_kit_ms1`, `kits_named`, `chain_key_filled`, `KeySource`, `chain_key_copy_or_mint`. Each `///` cites its spec line.

Checked: in worktree `mr-plan-j1-sec-as` (`53113fef` + the lead's `add_link_fields.py` and `fix_literals.py` + a stub `pub mod chain;`), the block as `crates/mr-codec/src/chain_text.rs` (`pub mod chain_text;` in `lib.rs`): `cargo build --locked -p mr-codec` and `cargo clippy --locked -p mr-codec -- -D warnings` (clippy 0.1.85) both clean. A scratch test printed every text with spec-placeholder arguments; each printed text was found verbatim in the spec's §5d (whitespace and `\"` normalised) except where the spec writes a placeholder the function fills (`<chain cards>`, `<flag>`, `<list>`, `<L'>`, `<P>/<len>/<j>`) or a bracketed optional part (`[; `--seeds` …]`), each of which was checked by eye.

#### Rows homed here

| Row | File | What the implementer must decide beyond TRACE's text (decided here) | Helper calls |
|---|---|---|---|
| fj1_add_makes_addendum | fj1_add.rs | Read A's header with `mr_codec::chunked::decode_strings`; assert `header.link == Some(CardLink::Addendum { parent_set_id: <N's set id bytes>, sigma_base: 2, n_new: 1 })`, `s_total() == 18`, `seat_letters == [B, C, F, G]`, `rounds == None`, `horizon == None`; A2 the same with `sigma_base: 3, n_new: 0` | `fj1_common::a()`, `a2()`, `n()` |
| fj1_add_conflicts_usage | fj1_add.rs | Each run: exit 2 and stderr begins "error: " (clap's text); the first-card run is N's command plus `--card <A's strings>` / `--no-other-addenda` | `fj1_common::create_args("A")` |
| fj1_add_hot_and_bundle_flags_usage | fj1_add.rs | exit 2, stderr begins "error: " for each of the eight flags; the role leg (J1 build addendum U7; step A change (1)): `hn = fj1_common::hn()`, `j = char::from(b'A' + fj1_common::hot_children().0.letter())` (X0's letter, HN's hot child's own), and AH's command as `fj1_common::ah` builds it with one more role: `v = s(&["--addendum-to", &hn.value(), "--no-other-addenda", "--shapes", &shapes(&["wsh(multi(2,@0,@3))"]), "--word1", &format!("@3={}", word1('G', 3)), "--keys"])`, then `v.extend([key('B', 0, 0), key('G', 3, 0)])`, then `v.extend(roles(&["alice=creator:B,D", "bob=heir:D", "dan=cosigner:G", &format!("eve=cosigner:G,{j}")]))`: exit 1, a stderr line exactly `format!("mr: role eve lists letter {j}, the hot child's own: an addendum cannot change the hot seat (child 24/0 of seed B), so leave {j} out of this role, or the role out when {j} is all it lists")`; the remedy run as printed, the same vector with `eve=cosigner:G` for `eve=cosigner:G,{j}`: exit 0, and its `strings` equal `fj1_common::ah(&hn).strings` (a role changes no card byte, as HNE's strings equal HN's); the `hot` leg (J1 build addendum STOP 2 and review r1 I-1; step A change (4)): the same vector with `eve=cosigner:G,hot` for `eve=cosigner:G,{j}`: exit 1, a stderr line exactly "mr: `--role`: `eve`: `hot` names no hot child on an addendum, which cannot change the hot seat: leave `hot` out of this role, or the role out when `hot` is all it lists; write `--role NAME=ROLE[:LETTERS]`" (`common::public_text`'s `RoleGrammar` form); its remedy as printed is the `eve=cosigner:G` run above (exit 0); the role-is-all leg (review r1 I-2): the same vector with `eve=cosigner:hot` for `eve=cosigner:G,{j}`: exit 1, the same stderr line exactly; its remedy as printed, the role out (the vector with no `eve` role, `fj1_common::ah`'s): exit 0, and its `strings` equal `fj1_common::ah(&hn).strings` | as above, `hn`, `ah`, `hot_children` |
| fj1_add_horizon_and_s_total | fj1_add.rs | Q3 = A (edit R37): the horizon half on NT (`fj1_common::nt()`) and `fj1_common::a_args(&nt, &[])`, its decode leg `mr decode <its strings> --network testnet`; the codec read of A's header and the two conflict runs as written | NT |
| fj1_add_addenda_answer_then_runs | fj1_add.rs | exit 2, stderr exactly the one `mr:` line | |
| fj1_add_no_other_addenda_with_addendum_refused | fj1_add.rs | as written | |
| fj1_add_parent_retired_then_runs (S) | fj1_add.rs | after R23: the rerun is `--addendum-to S --card N` with A's other flags and `--role carol=cosigner:H` | `s()` |
| fj1_add_parent_is_addendum_then_runs | fj1_add.rs | the rerun keeps A2's other flags (A2's command) | |
| fj1_add_no_room_refused | fj1_add.rs | "N made with `--room 1`": N's command plus `--room 1`; "two blocks": `template wsh(multi(2,@0,@3))` and `template wsh(multi(2,@1,@3))`, each `slots none` | |
| fj1_add_eight_shapes_refused | fj1_add.rs | The six addenda (FOLLOWUPS r1 M-7, decided): one block each, in this order, each given `--card` every earlier one (none `--no-other-addenda` but the first), keys at round 0 for its seats, roles as N's: `wsh(multi(2,@0,@1))`, `wsh(multi(2,@0,@2))`, `wsh(multi(2,@1,@2))`, `wsh(sortedmulti(2,@0,@1))`, `wsh(sortedmulti(2,@0,@2))`, `wsh(sortedmulti(2,@1,@2))`; the seventh `wsh(sortedmulti(2,@0,@1,@2))` with every one as `--card`: exit 1, stderr exactly "mr: " + `AT18_EIGHT_SHAPES` | |
| fj1_add_letter_used_refused | fj1_add.rs | "seed C's record" at @3 = `record_at(own_seed('C', 1, ""), 3, 0, testnet)`; the free list exactly as TRACE prints it | `fj1_common::record_at` |
| fj1_add_letter_free_then_runs | fj1_add.rs | asserts `seeds::letter_of(G's entropy) == 6` and that G's word 1 is between `block_bounds(6)` | |
| fj1_add_free_list_leaves_out_run_letters | fj1_add.rs | `--seeds "<G words>"` added; assert the list has no "G = words" | |
| fj1_add_no_free_letter_refused | fj1_add.rs | The chain (FOLLOWUPS r1 M-11, decided, CLI-made over X): XA (`--addendum-to X --no-other-addenda`, new seats @3 … @7 letters A, B, C, D, E, one block `wsh(multi(2,@3,@4,@5,@6,@7))`), XB (`--card XA`, @8 … @11 F, G, H, I, `wsh(multi(2,@8,@9,@10,@11))`), XC (`--card XA --card XB`, @12 … @15 J, N, O, P, `wsh(multi(2,@12,@13,@14,@15))`); each new seat's seed `own_seed(L, i, "")`, `--word1 @i=<its word 1>`, key at round 0, roles: X's plus `alice` listing every new letter; then `--addendum-to X --card XA --card XB --card XC`, block `wsh(multi(2,@0,@16))`, `--word1 @16=abandon --keys @0=K0r0 @16=<own_seed('A',16)'s record at round 0>`: exit 1, stderr exactly "mr: " + `at17_first(Seat(16), A … P)` | `fj1_common::create(..)` |
| fj1_later_card_no_fingerprints_refused (S) | fj1_succ.rs | exit 1, stderr exactly "mr: " + AT30, for A's and S's commands | |
| fj1_later_card_after_card_without_fingerprints (S) | fj1_succ.rs | after R22: NP throughout (read "on N0", "N0's" as NP's); "A carries no Fingerprints TLV" = every shape's payload `tlv.fingerprints == None`; the STOP 2 legs (edit R22; plan review r1 STOP 2) compare `stdout`, `stderr` and `strings` of each pair of runs with `assert_eq!` (A's command on NP is `let v = a_args(&np, &[])`, S's `let v = s_args(&np, &s(&["--no-other-addenda"]), "bob=heir:C", &[])`; each pair's second run is the same `v` with `"--no-fingerprints"` pushed, so both runs read one `--shapes` file), and assert, on each run's stdout, one line equal to the quoted passphrase line (`lines().any(|l| l == …)`) and no line with `starts_with("this card declares fingerprints")` | `np()`, `ap()` |
| fj1_later_card_root_and_seat_map_usage (S) | fj1_succ.rs | stdin is empty (`run_with_stdin(args, "")`); exit 2 and "error: " | |
| fj1_add_at4_text | fj1_add.rs | `<N's strings>` is `"s1 s2"` (N is 2 strings, measured at `53113fef`): the expected text is `chain_text::at4(&a_strings, "testnet", None, &dA, None, &[n_strings])`, compared exactly; SA's three with `Some(k)` | |
| fj1_add_at5_text (S) | fj1_add.rs | the two A lines are `at5(0, 0, B, …)` and `at5(0, 3, G, …)`, `shape_flag_k = None`, `hot = false` | |
| fj1_add_order_of_an_addition | fj1_add.rs | the three lines are consecutive stdout lines; the last "kit …" line or chain-key line comes before them and AT4 after | |
| fj1_add_kit_sheets_new_seats_only | fj1_add.rs | the main list's "  mk1 plates:" line of each kit is "  mk1 plates: seat @3" (Alice, Bob, Carol) or "  mk1 plates: none" (Dan); Dan's "  ms1 plates:" line names seed G | |
| fj1_add_chain_checks_on_new_card | fj1_add.rs | CLI half: the `@0=B0r1` run's stderr holds "m/270028'/1'/0'"; codec half: section C; Q5 leg (edit R54): `a_args(&n, &[])` with `key('C', 1, 0)` inserted after `key('G', 3, 0)` | |
| fj1_add_sibling_exemption | fj1_add.rs | exit 0 and stderr holds no "collide" | |
| fj1_create_flag_addendum_to, fj1_create_flag_no_other_addenda | fj1_add.rs | `mr create --help` stdout holds `--addendum-to <mr1>`, `--supersedes <mr1>`, `--replace <@i>`, `--card <mr1>`, `--no-other-addenda`; A's run exit 0 | |
| fj1_create_flag_supersedes, fj1_create_flag_replace, fj1_create_flag_card (S) | fj1_succ.rs | S's (SA's) run exit 0 | |
| fj1_succ_carry_over_makes_successor | fj1_succ.rs | as `fj1_add_makes_addendum`, `CardLink::Successor { pred_digest, pred_set_id }` = N's; and S-3 item 9's field assertions (each shape k of S against N's shape k: evaluator `axis()`, `table()`, `own_wallet()`, `seats()`, `evaluator().walk().units`; `header.s_total()` = N's); the rows-table leg (plan review r1 STOP 1): NR = `n_args(&[])` with its `--shapes` value (`[1]`) replaced by `shapes(&[N_BLOCKS[0], &format!("{}\nslots {}", N_BLOCKS[1], crate::root_fixtures::write_shapes_file("keep off\n"))])` (block 1's table a rows file of the one line `keep off`), made with `create`; SR = `create(&s_args(&nr, &s(&["--no-other-addenda"]), "bob=heir:C", &[]))`: SR's stdout holds "slot table (preset none): 1 slot" and "slot table (the carried shape's rows): 2 slots", and no "the `--slots` rows file"; SR's shape 1 `table()` equals NR's shape 1's, a `SlotTable::Rows` (NR's stdout holds "slot table (the `--slots` rows file): 2 slots": measured at `53113fef` at the r1 STOPs fold); the card-given-twice leg (J1 build addendum U8; S-2 item 7): SA's command as `fj1_common::sa` builds it with a second `"--card", &a.value()` right after the first: exit 0, and its `strings` equal `fj1_common::sa(&n, &a).strings` (the copy's shapes are not carried twice) | `n_args`, `s_args`, `sa` |
| fj1_succ_at77_seed_replacement, _privacy_replacement | fj1_succ.rs | stdout holds the line exactly | |
| fj1_succ_privacy_fingerprint_refused | fj1_succ.rs | "another seed of letter F" = `own_seed('F', 9, "")`, its record at m/270028'/1'/34' | |
| fj1_succ_at88_then_runs, fj1_succ_at76_then_runs | fj1_succ.rs | stderr lines: the AT76 note comes before the `mr:` line (Report order) | |
| fj1_succ_rounds_computed | fj1_succ.rs | both runs carry `--hot-cold-seed` (R21); read rounds with `card::round_of` | |
| fj1_succ_round_usage, fj1_succ_replace_usage | fj1_succ.rs | exit 2; the `--replace` texts exactly | |
| fj1_succ_no_replace_refused | fj1_succ.rs | the refused command is S's with `--replace @2`, `--word1 @2=H1` dropped, `@2=F2r0` for `@2=H2r1` and `carol=cosigner:F` for `carol=cosigner:H` (N's roles: the room remedy runs this command, and a room successor of N has no seat H); the `--replace` remedy: `s_(&n)`, exit 0; the room remedy run as printed (J1 build addendum U1): the refused command's vector with `"--room"`, `"16"`, `"--shapes"`, `shapes(&N_BLOCKS)` appended and its three keys replaced by `key('B', 0, 1)`, `key('C', 1, 1)` and `key('F', 2, 1)` (every seat at round 1's path, the text's "keys at the new round's paths"): exit 0, and its `strings` equal `fj1_common::r(&n).strings` (the same inputs as R's command, in another order) | `s_`, `r`, `key` |
| fj1_succ_no_path_convention_then_runs | fj1_succ.rs | U = `m13b_common::Up::new(m13a_common::OH)` with `paths = Paths::Divergent([m/48'/1'/0'/2', m/48'/1'/1'/2'])` and `--delta-blocks 65536` (the fold I identity script's `upgrade-bip48`), on testnet; the room successor's `<file>`: one block `template <OH>`, `delta-blocks 65536`, `slots none`; its keys are U's two owners' seeds' records at the paths named (the text's "keys at the new round's paths": round 0, since no seat of U has a round; J1 build addendum U2); roles as Up's; the flags leg (J1 build addendum STOP 1): the refused command with `--delta-blocks 65536 --horizon 20` added: exit 1, the same `mr:` line (the no-convention refusal comes before the flags'); its remedy run as printed: the exit-0 room successor run with `--horizon 20` added (`--delta-blocks 65536` replaced by `--room 16 --shapes <file>`, `--horizon 20` kept): exit 0, and `made.card().header.horizon` is `Some(20)` | `fj1_common::u_bip48()` |
| fj1_succ_explicit_convention_path_round | fj1_succ.rs | UM3/UM0 as written (`Paths::Divergent`) | |
| fj1_succ_carry_over_shape_flags_usage | fj1_succ.rs | twelve runs, one flag each appended to S's command; the flag values: `--shapes <N.shapes>`, `wsh(multi(2,@0,@1,@2))`, `--template-preset owner-heir`, `--slots f`, `--preset none`, `--epochs`, `--delta-blocks 52560`, `--delta-seconds 9830400`, `--anchor-height 900000`, `--anchor-time 1750000000`, `--own-wallet 1`, `--horizon 20`; and S's command as written exits 0 (no flag is listed when none is typed: `--epochs`'s default has a clap index, plan review r1 s4-6 I-1; it is also the remedy's "drop it" run as printed); the remedy's second form run as printed (plan review r2 front I-1, owner ruling 2026-10-15 R4): S's command, `s_args(&n, &s(&["--no-other-addenda"]), "bob=heir:C", &["--room", "16", "--shapes", <N.shapes>])` (the `--slots f` run's flag replaced by `--room 16 --shapes <file>`, <file> = N's shapes file, every shape kept, in card seats), with `key('B', 0, 0)` and `key('C', 1, 0)` in the vector replaced by `key('B', 0, 1)` and `key('C', 1, 1)` (every seat at round 1's path; `key('H', 2, 1)` stays): exit 0, a room successor (`--room` given), and stderr holds no "a carry-over successor takes"; the three-flag leg (J1 build addendum U3, U4): `s_args(&n, &s(&["--no-other-addenda"]), "bob=heir:C", &["--slots", "f", "--delta-blocks", "52560", "--horizon", "20"])`: exit 2, the stderr line exactly "mr: " followed by `chain_text::carry_over_flag(Some("--slots"))`; its "drop" remedy is S's command as written (above); the horizon leg, run as printed, the room remedy of both the `--horizon 20` run (`--horizon` kept, `--room 16 --shapes <file>` added) and the three-flag run (`--slots f` and `--delta-blocks 52560` replaced, `--horizon 20` kept): `s_args(&n, &s(&["--no-other-addenda"]), "bob=heir:C", &["--horizon", "20", "--room", "16", "--shapes", <N.shapes>])` with the same two keys replaced as in the leg above: exit 0, and `made.card().header.horizon` is `Some(20)` (a room successor takes `--horizon` on shapes with no epoch axis: S-3 item 8) | `fj1_common::s_args`, `key` |
| fj1_succ_room_template_refused, _room_without_shapes_usage, _room_line_before_at76 | fj1_succ.rs | as written ("<file>" printed literally) | |
| fj1_succ_room_successor_makes_card | fj1_succ.rs | `decode R --card N` lines from section C's report | |
| fj1_succ_room_dropped_top_seat, _room_lower_seat_then_runs, _room_kept_fingerprint_refused | fj1_succ.rs | keys `@0=B0r1 @1=C1r1` (R3), the lower-seat run's keys `@0=B0r1 @1=C1r1 @2=F2r1`, roles as N's | |
| fj1_succ_contiguity_by_kind | fj1_succ.rs | (FOLLOWUPS r3 M-4, decided) room successor: `--supersedes N --card A --card AX --room 16 --shapes` N's two blocks, `template wsh(multi(2,@0,@3))`, `template wsh(multi(2,@1,@2))` (each `slots none`), `--keys @0=B0r1 @1=C1r1 @2=F2r1 @3=G3r1`, roles as A's, `--hot-cold-seed`; the carry-over: SA's command with `--card AX` added | |
| fj1_succ_overlap_with_new_seats_refused | fj1_succ.rs | the room successor: `--supersedes N --card A --card AY --room 16 --shapes N.shapes --keys @0=B0r1 @1=C1r1 @2=F2r1 --hot-cold-seed`, roles as N's (step 6 refuses before `<file>` is read) | |
| fj1_succ_retired_or_addendum_then_runs | fj1_succ.rs | (author choice) refused run 1: `fj1_succ_rounds_computed`'s first command with `--supersedes N --card S`; its remedy that command; refused run 2: SA's command with `--supersedes A --card N`; its remedy SA's command | |
| fj1_succ_report_at8_at9, _order_and_at14, _kit_sheets_changed_seats_only, _at4_at5 | fj1_succ.rs | AT5 for S: exactly five lines, shape 0 @0, @1, @2 then shape 1 @0, @1 (FOLLOWUPS r3 M-2, decided) | |
| fj1_succ_no_key_texts, _sibling_exemption, _role_old_letter_refused, _bundle_flags_usage | fj1_succ.rs | as written | |
| fj1_succ_room_takes_fields | fj1_succ.rs | Q3 = A (edit R38): NT and `with_shapes(r_args(&nt, &[]), &NT_BLOCKS)`; the `--horizon 25` run `with_shapes(r_args(&nt, &["--horizon", "25"]), &NT_BLOCKS)`; the bundle entry compared with NT's `card().header.bundle`. Q16 (A1 and B3): each horizon field read as `made.card().header.horizon` (`Some(20)`, `Some(25)`); each horizon line by `holds(&made.stdout, …)`; NT's carry-over `s_(&nt)`; RT = `create(&r_args(&nt, &[]))` (N's blocks, no epoch axis), its `--horizon 25` run `create(&r_args(&nt, &["--horizon", "25"]))`; "exactly one line that begins": the number of `rt.lines()` entries that start with `"horizon: "` is 1; each `mr decode` leg is `let o = run(&v)` with `v` = `s(&["decode"])`, then `v.extend(made.strings.iter().cloned())`, then `v.extend(s(&["--network", "testnet"]))`, checked by `exit(&o, 0)` and `holds(&m11_common::out(&o), "horizon: 20 years")` (`out` and `err` are `crate::m11_common`'s, as `fj1_common` imports them); RT's carry-over is `create(&v)` with `v` = `s(&["--supersedes", &rt.value(), "--card", &nt.value(), "--no-other-addenda", "--replace", "@2", "--word1", &format!("@2={}", word1('H', 2)), "--keys"])`, then `v.extend([key('B', 0, 1), key('C', 1, 1), key('H', 2, 2)])`, `v.extend(roles(&["alice=creator:B", "bob=heir:C", "carol=cosigner:H"]))`, `v.push("--hot-cold-seed".to_owned())` (the pattern of `fj1_succ_rounds_computed`'s successor of S: `--card` the retired card, kept seats at their round 1, @2 at round 2); the first-card run `create_output(&n_args(&["--horizon", "20"]))`, `exit(&o, 1)`, `has_line(&m11_common::err(&o), "mr: `--horizon`: this card has no epoch axis, so no e_hi to move (§3)")` | NT |

The create side of the X rows that run what `create` printed (`fj1_add_at4_runs`, `fj1_add_at4_chunked_card_runs`, `fj1_add_at5_*`, `fj1_add_order_commands_run`, `fj1_add_kit_sheet_new_kit_part`, `fj1_succ_kit_sheet_new_kit_retired_seat`, `fj1_kit_sheet_new_kit_keyed`): each test splits the printed command with POSIX shell quoting (`fj1_common::shell_words(&str) -> Vec<String>`, single and double quotes, no expansion), replaces each CAPITALS placeholder by its fixture values as the row says, and runs `mr` with the result.

#### The step's edit blocks

Applied by `plan-edits.py`; FINDs checked to occur once at `53113fef` (python `str.count`), and the whole A and S sets applied with `--step A` / `--step S` to the worktree above and built (`cargo build --locked --all-targets`: clean but for the skeleton's expected unused warnings, which GREEN code removes).

- **A1** `crates/mr-cli/src/create.rs` (insert-after `    pub room: Option<u16>,`): the five flags and `shape_flag_order` (`#[arg(skip)]`), help texts in the blocks file.
- **A2** create.rs (insert-before `pub struct CreateArgs {`): `#[command(group(clap::ArgGroup::new("later_card").args(["addendum_to", "supersedes"])))]`.
- **A3** create.rs `record_order`: also `self.shape_flag_order = shape_flag_order(m);`.
- **A4** create.rs: `CARRY_OVER_FLAGS` (12 entries) and `fn shape_flag_order(m) -> Vec<String>` (by `ArgMatches::index_of`).
- **A5** create.rs: `pub(crate) mod chainrun;`.
- **A6–A9** create.rs: `run` calls `chainrun::prelude` and passes `chain`; `run_upgrade` passes `None`; `run_mapped` and `run_numbered` take `chain: Option<chainrun::ChainRun>`.
- **A10** `crates/mr-cli/src/upgrade.rs` `split`: the six new fields' defaults.
- **A11** `crates/mr-cli/src/create/sibling.rs`: `pub(crate) fn read_one(`.
- **A12** `crates/mr-cli/src/create/chainrun.rs` (append to an empty file the step touches first): `Kind`, `ChainCard`, `ChainRun`, `prelude`'s signature.
- **S1** `crates/mr-cli/src/common.rs` (delete `    "--supersedes",` from `REMOVED_FLAGS`).

The blocks follow at the end of step 5.

Step 1's edits of this section are R21 to R25 (§8.3).

#### Stop questions

This step's questions are in §3.2 (Q3, Q4, Q5) and §3.6 (Q16; answered).


#### Author choices

- D-AS1 `chainrun::prelude` runs from `create::run` before `run_mapped`, and hands `ChainRun` (owned) to `run_numbered`; `upgrade` passes `None`.
- D-AS2 the chain cards are read with `sibling::read_one` (made `pub(crate)`) for its refusal text; `prelude` also calls `sibling::read_all` (step 2's order) and step 10 uses that vector.
- D-AS3 keys and seeds are read once, in `prelude` (step 8), and passed to step 10 (no duplicate prints).
- D-AS4 AT30 is checked at the start of step 7 (the spec lists it under *What J1's `create` refuses until J2* without a step).
- D-AS5 the typed-letter rule applies to new or changed seats only (a kept seat's letter is the card's; fixture AP needs no `--accept-typed-letter`). Its mechanism is `LetterInputs.chain_kept` (A-4 item 12e; plan review r1 STOP 2).
- D-AS6 where the prints go: the report lines, then AT77/AT89 lines (seat order) right after `card digest:`; the order of an addition or successor (then AT14) right after `keep_old_extra_plates`'s line, then AT4 per shape, then AT5; the closing checklist's "check the first `mr address` on a signer's screen" line is unchanged.
- D-AS7 on one kept seat's key: AT89's fingerprint test, then AT15's privacy test, then the Pubkeys mismatch (FOLLOWUPS r2 M-3).
- D-AS8 a carry-over's shape fields (a) … (i) are copied verbatim from the chain card's header; only its template text is re-read.
- D-AS9 `CARRY_OVER_FLAGS`, `shape_flag_order` (first flag by `ArgMatches::index_of`); a positional template prints "a positional template".
- D-AS10 help texts of the five flags (edit A1), from spec §7 `create` *Later cards* (L26399-26410): `--addendum-to`: "Make an addendum of the live base card given, its shapes from `--shapes` (required; spec §5d)"; `--supersedes`: "Make a successor of the live base card given: a carry-over successor without `--room`, a room successor with it (spec §5d)"; `--replace`: "A seat the successor replaces, in card seats (repeatable; only with `--supersedes`)"; `--card`: "Another card of the chain: each addendum of the live base card and any retired card (repeatable; one card per value, a chunked card's strings in one value separated by spaces)"; `--no-other-addenda`: "Attest that the live base card has no addendum (required when no `--card` is an addendum of it)". (New printed wordings: FOLLOWUPS `mr-fold-j1-wordings-fable-review` covers them.)
- D-AS11 row details decided in the table (the six eight-shape addenda, the no-free-letter chain, the contiguity and overlap commands, the `fj1_succ_retired_or_addendum_then_runs` reruns, U's construction, S's five AT5 lines), each a FOLLOWUPS deferred minor's undecided cell: r1 M-7, r1 M-11, r3 M-2, r3 M-4.
- D-AS12 "<file>" in `ROOM_WITHOUT_SHAPES` and "@<i>"/"<file>" in `NO_REPLACE` print literally (no file or seat was given; TRACE pins them so).

#### Not covered

- The integration into `run_numbered` (A-4, S-3) is prose: no edit block can be compiled before steps W and C exist; the per-seat "no key" consumers are found by the grep given, not listed.
- `slots_of`/`table_rows_of` reuse for step 7's slot count was not compiled.
- Section C's `ChainError` names (AT7, AT74's `room_successor_text`, check 3's room form) and `chain::report` are assumed, not checked.
- Re-grades: FOLLOWUPS r1 M-7, M-11, r3 M-2, M-4 (row cells) are decided here, not re-graded; r2 M-3 (order on one key) decided by D-AS7; r4 M-2 (fixtures without `slots`: every fixture `create` in `fj1_common` writes `slots none` in each block, `root_fixtures::shapes`'s rule) stays Minor.

#### The edits of step 5 (letter S)

#### Edit S1: `crates/mr-cli/src/common.rs` (delete)

````
    "--supersedes",
````

#### Step 5's run

```sh
python3 scripts/plan-edits.py design/PLAN_build_fold-j1.md --step S
```

Expected: `plan-edits: applied 1 edit(s) of step S …`.
Then write this step's code (and run its commands) as its "What to build" says. Then run:

```sh
cargo build --locked --all-targets > target/gate/S-build.log 2>&1; echo "build exit $?"
cargo fmt --check; echo "fmt exit $?"
cargo clippy --locked --all-targets -- -D warnings > target/gate/S-clippy.log 2>&1; echo "clippy exit $?"
RUSTDOCFLAGS="-D warnings" cargo doc --locked --workspace --no-deps --document-private-items --all-features > target/gate/S-rustdoc.log 2>&1; echo "rustdoc exit $?"
cargo nextest run --locked --no-fail-fast > target/gate/S.log 2>&1; echo "nextest exit $?"
grep -E '^ +Summary' target/gate/S.log
S=S; python3 - "$S" target/gate/S.log <<'PY'
import re, sys
order = "WCASHVXKP"
s, log = sys.argv[1], sys.argv[2]
t = open("design/PLAN_build_fold-j1.md").read()
t = t[t.index("\n| Row | File | Home |\n|---") + 1:]
t = t[: t.index("\n\n")]
home = dict(re.findall(r"^\| `(fj1_[a-z0-9_]+)` \| `[a-z0-9_]+\.rs` \| ([A-Z]) \|", t, re.M))
fails = set(re.sub(r".*\) ", "", l).strip() for l in open(log) if re.match(r"^ +FAIL \[", l))
fails = {f.split("::")[-1] if "::fj1_" in f else f for f in fails}
bad_old = sorted(f for f in fails if f in home and order.index(home[f]) <= order.index(s))
other = sorted(f for f in fails if f not in home)
print("rows homed at or before", s, "that fail:", bad_old or "none")
print("other failing tests:", other or "none")
print("step-ok" if not bad_old and not other else "step-FAIL")
PY
```

Expected: `build exit 0`, `fmt exit 0`, `clippy exit 0`, `rustdoc exit 0` (CI's `doc` job), `nextest exit 0`
when this step's rows are the last homed rows, else `nextest exit 100`;
the script's last line `step-ok` (every row homed at or before S
passes, every other test of the suite passes, and only rows homed later
fail). Any `step-FAIL`: fix this step's code; a failure that this step's
text does not explain: stop and ask. Then:

```sh
git add -A crates scripts design
git status --short | grep -vE '^(A|M|D)  (crates|scripts|design)/'; echo "unexpected: $?"
git commit -m "GREEN S: fold J slice J1, create --supersedes" -m "Plan design/PLAN_build_fold-j1.md step 5. $(grep -E '^ +Summary' target/gate/S.log | sed 's/^ *//')"
```

Expected: `unexpected: 1` (nothing outside `crates/`, `scripts/` and
`design/`); one commit (add the attribution lines of your system reminder
with `-m`).

### Step 6: GREEN H, the hot seat on a successor (letter H)

Runs after step S (the successor runs exist: kinds, `--replace`, rounds,
letters, the bundle list, AT77's ordinary lines, the no-key texts) and
before step V. It adds step 9 of spec §5d *What `create` checks, in order*
and routes its outcome into today's hot-child machinery.

#### Items

- **(12)** `create --supersedes`, the hot seat (`create/hotrun.rs`): the new
  child, the kept child, the stolen child retired, the history input, AT80
  to AT85 (AT85's two forms), the no-letter text's hot-parent form (AT17
  "the hot seat's new parent seed") and its hot-child form (AT17 "the hot
  seat's new child", Q6 = C), AT77's hot forms; mr-codec
  `chain::hot_flags` and `chain::source_line` (part 5 of the successor
  command and its source lines H-K, H-S, H-N, H-R). Rows `fj1_hot_*`.
- **(25)** `--compromised` on a `--supersedes` run naming the `--supersedes`
  card or a `--card` without `--sibling`. Row `fj1_hot_at85_compromised_forms`.
- **(27)** the kept-hot-child warning. Rows `fj1_hot_room_keeps_child_warning`,
  `fj1_hot_at81_then_room_keeps_child`.
- **(19)**, its hot half only: a successor's new hot child's own ms1 plate
  in a `hot` kit, and the hot rules of the "if this kit is new to this set"
  part (the part itself is step A's). Row `fj1_hot_kit_sheet_new_kit_part`.

#### What exists (resolved at `53113fef`, by grep)

- `crates/mr-cli/src/create/hotrun.rs`: `pub fn parse_hot_child(text) ->
  Result<(u8, ChildLength), Failure>` (L32); `pub fn history(a: &CreateArgs,
  given: &[Given]) -> Result<HotHistory, Failure>` (L71; reads `given`'s mr1
  cards into `HotHistory::cards`, `--retire-child`, `--first-hot-child`,
  `--compromised` and `--hot-on` through `sibling::resolve_id`); `pub struct
  HotRun` (L263); `pub struct HotInput` (L309); `pub fn plan(inp, hist, t) ->
  Result<HotRun, Failure>` (L415; seed route → `history::plan_hot_child`;
  record route `plan_from_record` L661); `pub fn own_card_questions` (L505;
  asks on stdin for each unconfirmed card naming the parent, not given with
  `--compromised`, unless `owner_own`); `HotRun::kit_hot()` (L980),
  `child_letter()` (L947), `seed()` (L932).
- `crates/mr-cli/src/create.rs`: `hot_req` from `a.hot_child` (L2010-2014);
  `hot_seat` from `a.hot` (L2015-2018); `let mut history =
  hotrun::history(a, &given)?` (L2475); `let hot_run = match hot_req {…}`
  (L2522-2628); the new hot entry pushed into `bundle` (L2630-2636); the hot
  seat's key derived from the child, a given `@h` key refused unless equal,
  "drop its `--keys`" (L2644-2694); `record_letters` (L2737-2740);
  `kitrun::check_count` (L2879-2880); `kc.hot` from `h.kit_hot()` (L3455);
  `kitrun::bundle_lines(.., hot_run.map(|h| h.plan.child.parent))`
  (L3848-3852).
- `crates/mr-cli/src/create/sibling.rs`: `pub struct Given` (L20, `flag:
  &'static str` L22); `pub fn resolve_id(flag, k, text, given)` (L1565).
- `crates/mr-codec/src/hot.rs`: `pub struct HotHistory` (L211, `#[non_exhaustive]`,
  `Default`; fields `cards`, `retire`, `first_hot_child`, `compromised`,
  `hot_on`, …).
- `crates/mr-codec/src/history.rs`: `ChildRef {parent, length, index}` (L37,
  `text()` "B/24/0", `child_text()` "24/0"); `HistoryCard` (L163; `owner_own`,
  `child: Option<ChildEntry>`, `set_id`, `digest`); `HistoryCard::from_card`
  (L279); `floors` (L580; `Floors::retired` lists every `--retire-child` of
  the parent in order, then each `--compromised` card's child); `plan_hot_child`
  (L1062; `--hot-on` → `hot_on_plan` L1236); `check_flag_ids` (L700:
  `--compromised` and `--hot-on` must name a card in `history.cards`, else
  `Error::CompromisedCardNotGiven` "… give set {0} as `--sibling` too …");
  `HotChildPlan::creator_notes` (L1954: "set {id} is compromised: never pass
  `--hot-on {id}`" for each `compromised` id that has a child entry).
- `crates/mr-codec/src/kits.rs`: `pub struct KitHot` (L540: `seat, parent,
  length, index, child_letter, parent_fingerprint, parent_passphrase`);
  `Listed::Hot` puts `Ms1Plate::HotChild` in a kit's ms1 list (L1797-1809).

#### What to build

**H0. `p_seat` and `p_new`** (Q7 = C; FOLLOWUPS r1 M-16). `p_seats` = every
card seat of the predecessor whose letter is `<P>`, the hot seat excluded
(the hot entry's parent letter; `card.seat_letters`), ascending; usually
one, two or more only on a card made with `--same-seed`. `p_seat` = `None`
when `p_seats` is empty (the parent fills no seat). Else, when any seat of
`p_seats` is in `--replace` with a letter other than `<P>` (a seed
replacement; `--word1 @<i>=` or a seed of another letter names it; a
privacy replacement keeps `<P>` and does not count): `p_seat` = the lowest
such seat and `p_new` = its new letter; else `p_seat` = `p_seats[0]` and
`p_new` = `None`. So AT83 fires when any seat of `<P>` is seed-replaced
while `@<h>` is kept, naming that seat; AT80 (parent replaced), AT82
(`ParentReplaced`) and H-S name the lowest seed-replaced seat and its
letter, which `--hot-child` must then name; a second seed-replaced seat of
`<P>` with another new letter is an ordinary new seed (AT77's seed form).
No row: no fixture has a hot parent at two seats (a Minor, deferred:
FOLLOWUPS `mr-fold-j1-spec-r1-deferred-minors` M-16).

**H1. Texts.** The section-H items of `chain_text.rs` (below; added at RED).
`crates/mr-codec/src/chain.rs` re-exports the two Build impact names so
`mr_codec::chain::hot_flags` and `mr_codec::chain::source_line` exist:

```rust
pub use crate::chain_text::{HotClause, HotClauseIn, hot_flags, source_line};
```

(edit H6). J2's and J3's composed successor commands call
`hot_flags`/`source_line` with their own `HotClauseIn` (J3's AT47 sets
`retire_index: Some("I".into())`); J1 always passes `retire_index: None`.

**H2. The codec: a kept child as `--hot-on`.** `HotHistory` gains
`pub successor_keeps: Option<String>` and `history::hot_on_plan` skips the
newer-or-shared-index clause and the history-floor `debug_assert` for that
card (edits H1 to H3; spec §5d *A room successor that keeps the hot seat*:
"as `--hot-on <predecessor set id>` would, with §5c's `--hot-on` checks run
over this run's history inputs except the history-floor clause and the
newer-or-shared-index clause"). Every other `--hot-on` check is unchanged
(the confirmation of the card, the length and letter of its entry, its hot
seat's test, a retired child at or above it — which AT85 has already
refused in H4). A predecessor without the Fingerprints TLV and without a
Pubkeys key at the hot seat is refused here with H2b's text (Q8 = A).

**H2b. The kept child the predecessor cannot confirm** (Q8 = A; owner
ruling 2026-10-15: the remedy runs as printed). Edits H7 to H10 (H10 gives
the new variant its fixture in `m9_guard_separators_error_display`'s list):
`Error::HotOnKeptUnconfirmed(String)` (`#[error("{0}")]`); in
`history::hot_on_plan`, the loop over `history.hot_on` binds `kept` (the
card is the `successor_keeps` one, as H2's `kept` after the loop), and the
`Parent::Seed` confirmation's `Standing::Unconfirmed` arms gain, first,
`Standing::Unconfirmed if kept` → `HotOnKeptUnconfirmed(chain_text::kept_child_unconfirmed(h,
P, "<P>/<len>/<j>", id))` (edit R42's text: `h` the predecessor's hot
seat, `P` the parent's letter, `id` its set id). Everything else of the
confirmation is unchanged: `Confirmed` keeps the child, `Disproved`
refuses with today's `HotOnParentMismatch`, and a card that is not the kept
one meets today's texts. The `--hot-record` form (Q17 = C) is refused earlier, in check (d) of `hotrun::plan_from_record` (edit H11): the kept card with no real fingerprint and no key at its hot seat → `chain_text::kept_child_record_unconfirmed(h, P, "<P>/<len>/<j>", id)` (edit R42), exit 1, before (d) asks `--hot-key` for that card's hot-seat path. The `Parent::Record` arm (`card_holds` `None`) is unchanged and no longer reached for the kept card. Row `fj1_hot_room_keeps_unconfirmed_child_then_runs`.

**H3. The chain cards in the hot history.** Steps A and S keep each chain
card's `Given` in `ChainCard.given` (A-2 step 1; its `flag` "--supersedes"
or "--card"); `ChainRun.given` stays the `--sibling` and `--bundle-card`
cards only (plan review r1 s4-6 I-4). Build impact (25): a `--compromised`
value may name the `--supersedes` card or a `--card` without `--sibling`.

- `sibling::resolve_id`'s last parameter becomes `given: impl
  IntoIterator<Item = &'a Given>` (signature `pub fn resolve_id<'a>(flag:
  &str, k: usize, text: &str, given: impl IntoIterator<Item = &'a Given>)
  -> Result<String, Failure>`; its body's `given.iter()` becomes
  `given.into_iter()`); today's callers, which pass `&[Given]` or
  `&Vec<Given>`, compile unchanged.
- `hotrun::history(a, &given)` becomes `hotrun::history(a, &given,
  &chain_givens)`, signature `pub fn history(a: &CreateArgs, given:
  &[Given], chain_givens: &[&Given]) -> Result<HotHistory, Failure>`, at
  every call site (`create.rs:2089` and `:2475`, and
  `verify/parentage.rs:172`, which passes `&[]`: no chain run there), with
  `let chain_givens:
  Vec<&Given> = chain.as_ref().map_or_else(Vec::new, |c|
  c.cards.iter().map(|x| &x.given).collect());` (run order; empty without
  a chain run). In it, `--compromised` and `--hot-on` resolve over
  `chain_givens.iter().copied().chain(given.iter())` (chain cards first).
  The kit-notes resolve at `create.rs:3555` and step 9's
  `SuccessorHotIn.compromised` resolve the same way.
- In `hotrun::history`, when `a.supersedes` is given, `h.cards` gets, after
  today's loop over `given`:
  1. the `--supersedes` card (`chain_givens[0]`): `HistoryCard::from_card(card,
     &g.identified_keys)` with `owner_own = true` (spec §5d *History*:
     "The `--supersedes` card satisfies the mandatory history input (§5c)
     for the parent its entry names, so the "history is missing" refusal
     never fires on a successor for that parent"; with `owner_own` set,
     `own_card_questions` asks nothing for it);
  2. each `--card` card (`chain_givens[1..]`) whose set id a resolved
     `--compromised` value equals, the same way with `owner_own` false (it
     is then a history input as a compromised card is); no other `--card`
     card is a history card (spec: only the `--supersedes` card is named a
     history input), and none adds to `other_card_letters`;
  3. `--sibling` and `--bundle-card` cards go in as today (the loop over
     `given`).
- `collision_check` (`create.rs:3037`), `set_id_check` (:3215), the sibling
  question (:1908) and the order-of-a-move loop (:3960) read `given` alone,
  as today.

**H4. Step 9: `hotrun::successor_hot`.** New in
`crates/mr-cli/src/create/hotrun.rs`:

```rust
/// Spec §5d *The hot seat on a successor*: what a `--supersedes` run reads
/// for step 9 of *What `create` checks, in order* (built by `chainrun` on a
/// predecessor whose bundle list has a hot entry).
pub struct SuccessorHotIn<'a> {
    /// `@<h>`, the predecessor's hot seat (card seat).
    pub h: u8,
    /// `<P>/<len>/<j>`, the predecessor's hot entry.
    pub entry: mr_codec::history::ChildRef,
    /// `<X>`, the entry's child letter.
    pub child_letter: u8,
    /// `@<p>`: the seat `<P>` fills on the predecessor (H0: the lowest
    /// seed-replaced seat of `<P>`, else the lowest seat `<P>` fills),
    /// `None` when it fills none.
    pub p_seat: Option<u8>,
    /// `<P'>`: `@<p>`'s new letter when `@<p>` is in `--replace` with a
    /// letter other than `<P>` (a seed replacement); `None` otherwise.
    pub p_new: Option<u8>,
    /// A room successor (`--room` given).
    pub room: bool,
    /// The `--replace` seats (card seats).
    pub replaced: &'a std::collections::BTreeSet<u8>,
    /// Whether the successor's shapes use `@<h>` (a carry-over: always).
    pub shapes_use_h: bool,
    /// `@<h>`'s round on the successor (computed when changed).
    pub round: u32,
    /// `@<h>`'s path at that round, printed (`m/270028'/<coin>'/(32·r+h)'`).
    pub path: String,
    /// The predecessor's digest and set id (hex).
    pub pred_digest: &'a str,
    pub pred_set_id: &'a str,
    /// The run's `--hot-child`, parsed.
    pub hot_child: Option<(u8, mr_codec::header::ChildLength)>,
    /// A source for it: a seed of its letter in `--seeds`, or `--hot-record`.
    pub has_source: bool,
    /// Each letter a card given to the run names (seat map or bundle entry),
    /// with the digest of the first card, in the order given, that names it.
    pub named: &'a [(u8, String)],
    /// AT16's list form for this run (step A's function, filled): `""`
    /// exactly when A-2 step 8's `free` (`(0..16) − used −` the letters the
    /// run's `--seeds` and `--word1` give) is empty, else `at16_list(&free)`.
    /// When it is empty, item 4 or 4b refuses with AT17's first sentence
    /// alone (Q6 = C, plan review r1 STOP 3); `at16_list(&[])` is never
    /// printed.
    pub free_list: &'a str,
    /// A-2 step 8's `free`, ascending (AT16's letters; `free_list` is
    /// `at16_list(free)` when it is not empty). Plan review r2 STOP 2.
    pub free: &'a [u8],
    /// `--retire-child`, parsed, in the order given.
    pub retire: &'a [mr_codec::history::ChildRef],
    /// `--compromised`, resolved, in the order given: each card's set id
    /// and its hot entry's child, when it has one.
    pub compromised: &'a [(String, Option<mr_codec::history::ChildRef>)],
}

/// Step 9's outcome.
pub enum SuccessorHot {
    /// The successor's shapes do not use `@<h>` (a room successor that
    /// drops it, by *Dropping a seat*): no hot seat, no child entry.
    Dropped,
    /// A carry-over keeping `@<h>`: its key carried, the entry repeated.
    Kept,
    /// `@<h>` in `--replace`: a new hot child of `parent` (a `--hot-child`
    /// letter), first child of a new parent when `first` (H-S, H-N).
    NewChild { parent: u8, first: bool },
    /// A room successor keeping `@<h>`: the same child at a new round.
    SameChild,
}

pub fn successor_hot(i: &SuccessorHotIn, r: &mut Report) -> Result<SuccessorHot, Failure>;
```

Its body, in this order (each refusal `Failure::fail(<text>)`, exit 1; the
texts are `chain_text`'s, filled; `P` = `letter_char(i.entry.parent)`):

0. `!i.shapes_use_h` → return `Dropped` (no hot check runs; a
   `--hot-child` given then is today's cheap-wallet-only form, step S
   passes it through with no `--hot`). Else let `in_r =
   i.replaced.contains(&i.h)`, `len` = the `--hot-child` length when given,
   else `i.entry.length` (spec L20865-20867).
1. **AT84**: `!i.room && !in_r && i.hot_child.is_some()` →
   `at84(h, P)` (Q14).
2. **AT83**: `!in_r && i.p_new.is_some()` → `at83(p_seat, h, &hs)`, `hs`
   the H-S `HotClauseIn` with `new_parent` = `<P'>`, `parent_fills_seat`
   unused, `path` = `i.path`.
3. **AT82**, when `i.hot_child = Some((x, glen))`:
   - `in_r`, `p_seat` Some and `p_new` None (parent kept): `x != P` →
     `at82(x, glen, h, &At82Reason::ParentKept{parent: P, p_seat})`;
   - `in_r` and `p_new = Some(q)`: `x != q` →
     `At82Reason::ParentReplaced{new_parent: q, parent: P, p_seat}`;
   - `!in_r` (a room successor, by 1): `x != P || glen != i.entry.length` →
     `At82Reason::SameChild{parent: P, len: entry len, index: j}`.
4. **AT15's second form / AT17** (`in_r`, `p_seat` None, `--hot-child` X
   with `x != P`, `x` in `named`): `i.free` empty →
   `at17_first(NoLetterFor::HotParent, &used)` (`used` = the named letters
   ascending, each once); else `at15_hot_parent(x, <its digest>, i.free)`
   (`<its digest>` the digest `named` pairs with `x`). `x` not in `named`
   falls to items 4b and 5. (Plan review r2 STOP 2: the test is `i.free`
   empty, not "every letter A … P is in `named`", so the run's own
   `--seeds`/`--word1` letter taking the last fresh letter gives AT17,
   never AT15's second form with an empty list.)
4b. **AT17 for the new child** (Q6 = C, extended by plan review r1 STOP 3
   and O2): `in_r` and `i.free` empty (no letter is fresh: every
   letter A … P is named by a card given or given by the run's `--seeds`
   or `--word1`) → `at17_first(NoLetterFor::HotChild, &used)`, `used` the
   letters of `i.named`, ascending, each once; exit 1. It applies
   whatever `p_seat`, `p_new`, `hot_child` and `has_source` are: every one
   of those letters is taken for the new child (H5b's `chain_taken`, and
   the new card's cold seats in `taken_letters`, `hotrun.rs:388-405`), so
   no child of any parent can take one, and AT80's H-K remedy, the child
   search's refusal (`history::search_above` refuses with
   `HotChildExhaustedFloor`, `HotChildNoFreeLetter` or
   `HotChildExhaustedAll`, `history.rs:647-674`) and the record route's
   "give child … too, as tried" (mr-codec `hotrecord.rs:619-627`) would each print a
   remedy that cannot run.
5. **AT80** (`in_r`, and `hot_child` None or `!has_source`):
   - `p_seat` Some, `p_new` None → `at80_parent_kept(h, &hk)` (H-K,
     `parent_fills_seat: true`);
   - `p_new` Some(q) → `at80_parent_replaced(h, p_seat, &hs)` (H-S, `q`);
   - `p_seat` None and (`hot_child` None or its letter is `P`):
     `at80_seatless(h, &hk, &hn, i.free_list)` (item 4b has refused when
     no letter is fresh, so `i.free` and `i.free_list` are never empty here) (H-K with
     `parent_fills_seat: false`; H-N with `new_parent: "LETTER"`);
   - `p_seat` None and `hot_child` names a fresh `q != P` →
     `at80_seatless_fresh(h, &hn)` (H-N, `new_parent` `q`).
   All four with `len` as in 0 and `path` `i.path`.
6. **AT81** (`i.room && !in_r && hot_child.is_none()`) → `at81(h, j, &hr)`
   (H-R, `parent_fills_seat = p_seat.is_some()`). A `--hot-child <P>:<len>`
   with no source falls to §5c's existing parent refusal in the plan
   (`hot::hot_child_parent`), as spec L20790-20795 reads (FOLLOWUPS r1
   M-14: re-graded below, stays Minor).
7. **AT85** (`i.room && !in_r`): the retired children of `<P>` at index
   `>= j`, of either length: each `i.retire` value with `parent == P`, in
   order, then each `i.compromised` card whose child has `parent == P`, in
   order; take the one with the lowest index, the first in that order of
   two at it. When it equals `i.entry` exactly (parent, length and index) →
   `at85_own(h, P, &entry.text(), &input)`, else `at85_below(h, P,
   &entry.text(), &retired.text(), &input)` (Q14); `input` `At85Input::RetireChild(retired.text())`
   or `At85Input::Compromised(set_id)`.
8. **The kept-hot-child warning** (`i.room && !in_r`, `i.retire` empty and
   `i.compromised` empty) → `r.warn(kept_hot_child_warning(h,
   &entry.text(), i.round, i.pred_digest, i.pred_set_id))`, once, and go on
   (spec L20807-20819: "given neither `--retire-child` nor
   `--compromised`", literally; FOLLOWUPS r2 M-6 re-graded below).
9. Return: `in_r` → `NewChild { parent: x or P, first: p_new.is_some() ||
   (p_seat.is_none() && x != P) }` (`x` the `--hot-child` letter); a room
   successor not `in_r` → `SameChild`; else (a carry-over not `in_r`) →
   `Kept`.

`chainrun` (step S) calls `successor_hot` right after step 8 (letters,
AT76, AT88, AT15's first form) and before step 10, only on a `--supersedes`
run whose predecessor has a hot entry; a predecessor without one runs none
of this (a `--hot-child` there is today's run).

**H5. Routing the outcome into today's run** (`create::run_numbered`; the
chain run sets these before L2475's `history`/L2522's `hot_run`):

| Outcome | `hot_seat` | `hot_req` | history | bundle list S passes | `hot_run` |
|---|---|---|---|---|---|
| `Dropped` | `None` | `a.hot_child` as today (cheap wallet only) | as today | the predecessor's, its hot entry left out | as today |
| `Kept` | `Some(h)` | `None` | as today | the predecessor's, hot entry kept | `None` |
| `NewChild` | `Some(h)` | `Some(parse_hot_child(a.hot_child))` | the `--supersedes` set id appended to `history.compromised` when not already there (spec L20761-20765: its child is retired "as a `--compromised` card's child is", and the creator's kit notes get "set <id> is compromised: never pass `--hot-on <id>`") | the predecessor's, hot entry left out (today's L2630 pushes the new one) | `hotrun::plan(..)` with `HotInput.chain_taken` filled (H5b) |
| `SameChild` | `Some(h)` | `Some(parse_hot_child(a.hot_child))` | `history.hot_on = [pred set id]` and `history.successor_keeps = Some(pred set id)` (H2) | the predecessor's, hot entry left out (today's L2630 pushes the same child's entry back) | `hotrun::plan(..)` as today |

**H5b. The new hot child's taken letters** (spec §5d *The hot seat on a
successor*, L20774-20776: "The hot seat takes the new child's own letter on
the successor's seat map, and the child search counts every letter any card
given to the run names as taken"; plan review r1 s4-6 C-1 = edits-r C-1).
Today's search takes as taken only the new card's cold seats and lettered
entries (`hotrun::taken_letters`, `hotrun.rs:388`), and a `--sibling` or
`--bundle-card` card's letters never make a letter not free (§5c's ruled
base rule, `hot.rs:243-248`). On a successor's `NewChild` outcome the spec's
rule replaces that: every letter any card given to the run names is taken.
Measured (BIP-85, `own_seed('B', 0, "")`'s 24-word children 0 … 4: J, F, N,
J, G): without this, HN's carry-over `--replace @2 --hot-child B:24 --seeds
"<B words>" --retire-child B/24/1 --retire-child B/24/2` mints B/24/3,
letter J, which HN's seat @2 names; with it, B/24/4, letter G.

1. mr-codec `crates/mr-codec/src/history.rs`, `enum TakenBy` (L786) gains a
   third variant after `Entry`, and `TakenBy::text` its arm (the doc line
   above `text` becomes `/// "seat @j's", "lettered entry \<entry\>'s" or
   "card \<d\>'s".`):
   ```rust
       /// A card given to the run names it (a successor's new hot child, spec
       /// §5d *The hot seat on a successor*: "the child search counts every
       /// letter any card given to the run names as taken"): the first such
       /// card's digest.
       Card(crate::identity::CardDigest),
   ```
   ```rust
               TakenBy::Card(d) => format!("card {}'s", d.to_hex()),
   ```
2. `crates/mr-cli/src/create/hotrun.rs`, `pub struct HotInput` (L309) gains,
   after `bundle`:
   ```rust
       /// A successor's new hot child only (J1 plan step H, H5b): each letter a
       /// card given to the run names, with the first such card's digest; empty
       /// on every other run.
       pub chain_taken: Vec<(u8, mr_codec::identity::CardDigest)>,
   ```
   and `taken_letters` appends them after the lettered entries, each letter
   once:
   ```rust
       for (l, d) in &inp.chain_taken {
           if !taken.iter().any(|(x, _)| x == l) {
               taken.push((*l, TakenBy::Card(*d)));
           }
       }
   ```
3. `create.rs`'s one `hotrun::HotInput { … }` literal (:2609) sets
   `chain_taken`: on a `--supersedes` run whose
   step 9 outcome is `NewChild`, A-2 step 7's `used` letters, each with the
   digest of the first card in run order (chain cards, then `--sibling`, then
   `--bundle-card`) that names it (the `d` AT15 prints; `card.digest()`);
   on every other run (first cards, `upgrade`, addenda, `Kept`, `SameChild`,
   `Dropped`) `Vec::new()`. `SameChild` keeps today's taken letters: the
   predecessor names the kept child's own letter, which `hot_on_plan`'s
   letter check must not see.
4. Effects, all through `taken_letters`: the seed route's search
   (`history::plan_hot_child` → `search_above`) skips those letters and
   prints today's skip line for each, "child <len>/<i> of seed <P>
   skipped: its letter <X> is card <d>'s" (spec §5c J6 §4's "<by>"); the
   record route's tried-children check (`hr::check_tried`, check (c)) and
   letter check (`hr::check_letter`, check (h)) take the same set. Compiled
   at the fold of review r1 (items 1 to 3 with `Vec::new()` at the literal,
   every block of steps L to P applied): `cargo build --locked --all-targets`
   exit 0, `cargo clippy -p mr-codec --lib -- -D warnings` exit 0.
5. Row: `fj1_hot_replace_next_child`'s chain-letter leg (its cell below).

`hot_path` (L2541-2547) is `convention_path(h, rounds[&h], network)` with
step S's computed round, so a new or kept child's key is derived at the new
round's path. The `--hot` flag is never given on a successor (H edit H4/H5:
a parser conflict); `run_numbered` reads `hot_seat` from the chain run, not
from `a.hot`, when `a.supersedes` is set.

`Kept` with `hot_run` `None` (every other site keeps today's behaviour for
a hot seat):
- the hot seat's key is a cold input (step S carries it: the `--keys @h=`
  record or the predecessor's Pubkeys entry), so L2651's `expect` is never
  reached; step S's no-key texts call `no_key_entry` and
  `no_key_hot_chain` for `@h` (spec L20712-20720);
- `record_letters` (L2737) is `{h: <X>}` (the predecessor's child letter,
  as a record's hot seat takes the record's letter);
- `kc.hot` (L3455) is `Some(KitHot { seat: Some(h), parent: <P>, length:
  <len>, index: <j>, child_letter: <X>, parent_fingerprint: None,
  parent_passphrase })`, `parent_passphrase` = the given seed `<P>`'s
  `has_passphrase()` when `--seeds` holds it, else `true` (the base text
  "with its passphrase", which kits.rs L4237/L4271 use when no hot child is
  known);
- `kitrun::bundle_lines`' parent argument (L3851) is `Some(<P>)`;
- no hot report, words, cheap-wallet print or device question (the child
  is on its device already).

**H6. AT77's hot line** (`hotrun::at77_hot_line(outcome, plan: Option<&HotChildPlan>, i)
-> Option<String>`): printed by step S's AT77 loop at `@h`'s place in
ascending seat order (spec L20828-20830), after planning:
- `NewChild`, parent kept (`p_seat` Some, `p_new` None, or seatless with the
  `--hot-child` letter `P`): `at77_hot_same_parent(h, plan.child.child_text(),
  P, letter_char(plan.child_letter), entry.child_text(), X, round)`;
- `NewChild` with `p_new` Some or a fresh seatless parent:
  `at77_hot_new_parent(h, new, P', X', old, P, X, round, p_seat)` (`p_seat`
  `Some` → "a child of seat @<p>'s new seed", `None` → "a child of the new
  parent seed");
- `SameChild`: `at77_hot_kept(h, entry.child_text(), P, X, round)`;
- `Kept`, `Dropped`: none (`Dropped`'s line is step S's AT89 "seat @<h>
  (letter <X>): dropped by this card").

**H7. Kit sheets** (the hot half of Build impact (19); step A owns the
part's builder and its lines):
- `NewChild`: `kc.hot` from `h.kit_hot()` as today, so a role listing `hot`
  gets the new child's own ms1 plate in its MAIN list with §5c's label line
  and no mk1 plate for the hot seat (kits.rs L1797-1809; `mk1_seats`
  excludes held seats), and every other kit's main list gets the new hot
  seat's mk1 plate (a changed seat).
- `Kept` and `SameChild`: the child is not new, so no main-list ms1 plate
  for it; a role listing `hot` gets it in the part's third line ("ms1
  plates: …, hot child <len>/<j> of seed <P>", step A).
- For step A's chain keys (assumption on A, stated so A provides it): a
  chain key at a card's hot seat is held by a role that lists that card's
  hot entry's parent, and by a role listing `hot` only when that card's
  hot entry names the NEW card's hot child (same parent, length and
  index; spec L21773-21777: "an older hot child is not held by `hot`"); its
  line is the filled form only where the run holds its xpub at that path (a
  `--keys` or `--hot-key` value there, or the new card's own hot child
  derived from `--seeds`); an older hot child's key always prints the
  copy-or-mint form, "even where `--seeds` would derive it" (L21820), its
  <source> `KeySource::HotChild(&entry.text(), P)`.

#### Texts (for chain_text.rs)

The section-H text items are edit R42 verbatim (372 lines:
`HotClause`, `HotClauseIn`, `hot_flags`, `source_line`, `at80_parent_kept`,
`at80_parent_replaced`, `at80_seatless`, `at80_seatless_fresh`, `at81`,
`At82Reason`, `at82`, `at83`, `at84`, `At85Input`, `at85_own`,
`at85_below`, `kept_hot_child_warning`, `kept_child_unconfirmed`,
`kept_child_record_unconfirmed`, `at77_hot_same_parent`,
`at77_hot_new_parent`, `at77_hot_kept`, `no_key_hot_chain`,
`no_key_entry`, `at15_hot_parent`, `NoLetterFor::HotParent`,
`at17_first`, `KeySource::HotChild`). Each cites its spec line.
`at17_first` duplicates step A's AT17 text if A writes one: the
lead keeps one name. `at15_hot_parent` takes the fresh letters
(`SuccessorHotIn.free`) and fills AT16's list itself (R41).

Checked: worktree `/scratch/code/shibboleth/mr-plan-j1-sec-h` (from
`53113fef`), the file as `crates/mr-codec/src/chain_text.rs` with `pub mod
chain_text;` in `lib.rs`, plus edits H1, H2: `cargo build --locked
--all-targets` exit 0, `cargo clippy --locked -p mr-codec --all-targets --
-D warnings` exit 0 (clippy 0.1.85), `cargo fmt --check` clean (the file is
rustfmt's output). A throwaway `#[cfg(test)]` module compared eleven texts
with the TRACE rows' literal strings (`at80_parent_kept`,
`at80_parent_replaced`, `at81`, `at82` third form, `at83`'s head,
`at85_below`, `at85_own`, `at77_hot_same_parent`, `no_key_hot_chain`,
`at80_seatless_fresh`'s head, `at17_first`): 1 test, passed; the
module was then removed (not part of the deliverable).

#### Rows homed here

Every new-child run (`NewChild`) asks the hot device's name on stdin: the
test passes `"Alice's phone\n"` through `m13a_common::run_with_stdin`, as
the fixture HN does. A seed that fills no seat (E of HS, the fresh J of
`fj1_hot_at80_seatless_fresh_then_runs`) is `own_seed(L, 31, "")` (an
author choice for `fj1_common`, below). `<HN base>` below is
`--supersedes <HN> --no-other-addenda --network testnet` + the tip +
`--no-other-cards-on-these-paths` + `--role alice=creator:B,D --role
bob=heir:D`; `<HS base>` the same on HS with `--role alice=creator:B,D,E`.

| Row | File | Decided beyond TRACE's text | Helper calls |
|---|---|---|---|
| fj1_hot_no_free_letter_for_new_parent | fj1_hot.rs | The 16-letter chain over HS: the 12 letters HS does not name (HS names B, D, E and Y0), ascending, go to new seats @3 … @14, four per addendum, three addenda made in turn (the first `--addendum-to HS --no-other-addenda`, each later one `--addendum-to HS --card` the earlier ones, one block `template wsh(multi(4,@a,@b,@c,@d))` `slots none`, `--word1 @i=<L1>` and `--keys @i=<L i r0>` per new seat, roles: alice=creator:B,D,E plus every new letter, bob=heir:D), built by step A's helper for `fj1_add_no_free_letter_refused` with HS as its base (stop and ask if A's helper takes no base). The successor: `<HS base>` with `--no-other-addenda` left out (addenda are given; plan review r2 STOP 1), then `--card <A1> --card <A2> --card <A3> --replace @2 --hot-child K:24 --keys @0=B0r0 @1=D1r0` (AT17 fires at step 9, before keys). Run's-own-letter leg (plan review r2 STOP 2): a second chain over HS, built the same way from the eleven letters HS does not name but P (A, C, F, H, I, J, K, L, M, N, O, ascending) at new seats @3 … @13, four, four and three per addendum (the third addendum's block `template wsh(multi(3,@a,@b,@c))` `slots none`); P stays unnamed. The successor: `<HS base>` with `--no-other-addenda` left out, then `--card` each of its three addenda, `--replace @1 --replace @2 --word1 @1=<P word 1> --hot-child K:24 --keys @0=B0r0 @1=P1r1`, P = `own_seed('P', 1, "")`: exit 1, stderr exactly the one `mr:` line `at17_first(NoLetterFor::HotParent, &(0..15).collect::<Vec<u8>>())` (A … O, the letters the cards given name; P is the run's own `--word1`, so `free` is empty), and stderr does not contain "free letters: .". | `fj1_common::hs()`, A's addenda helper, `word1('P', 1)`, `key('P', 1, 1)` |
| fj1_hot_at80_parent_kept | fj1_hot.rs | Command: `<HN base> --replace @2 --keys @0=B0r0 @1=D1r0`; stderr exactly one line. | `fj1_common::hn()` |
| fj1_hot_at80_flags_run | fj1_hot.rs | Seed run: the row's command + `--hot-child B:24 --seeds "<B words>"`, stdin the device name; this is HN1 (`fj1_common::hn1()` returns it). Record run: `--hot-record B/24/1=<X1 word 1> --hot-key` the five records of child B/24/1 at m/86'/1'/0', m/84'/1'/0', m/49'/1'/0', m/44'/1'/0' and m/270028'/1'/34' `--hot-parent-passphrase no --hot-parent-fp 8d8cd58a` (B's fp read from the seed, not typed), no `--seeds`; both exit 0 and their strings equal. | `fj1_common::hot_key_records(child, seat_path)` (new: the five records) |
| fj1_hot_replace_next_child | fj1_hot.rs | Reads HN1's run (`hn1()`): the AT77 line with X1, X0 the letters of children 24/1 and 24/0 of B; the entry and seat letter from `mr_codec::chunked::decode_strings`; the creator's kit notes are the kit sheet block of kit `alice` in stdout. Chain-letter leg (H5b; plan review r1 C-1): HN1's command (`<HN base> --replace @2 --keys @0=B0r0 @1=D1r0 --hot-child B:24 --seeds "<B words>"`) + `--retire-child B/24/1 --retire-child B/24/2`, stdin the device name: exit 0; stdout holds `format!("child 24/3 of seed B skipped: its letter J is card {}'s", hn.digest)`; the decoded card's hot entry is B/24/4 and seat @2's letter is G (`hot_children()`'s X0 letter J is HN's seat @2's; B/24/3's letter is J, B/24/4's G: measured at the fold of review r1). | `hn1()` |
| fj1_hot_at80_parent_replaced_then_runs | fj1_hot.rs | `@0=A0r1` is `--keys @0=A0r1` (r2 M-12): command `<HN base with roles alice=creator:A,D, bob=heir:D> --replace @0 --word1 @0=<A word 1> --replace @2 --keys @0=A0r1 @1=D1r0`, A = `own_seed('A', 0, "")`; rerun adds `--hot-child A:24 --first-hot-child A --seeds "<A words>"`, stdin the device name; XA read from the minted card's seat map. | `fj1_common::record_at` |
| fj1_hot_at80_seatless_then_runs | fj1_hot.rs | `<HS base> --replace @2 --keys @0=B0r0 @1=D1r0`; stderr's first line the seatless form, its second line AT16's list form (A's function over the letters HS names); rerun + `--hot-child E:24 --seeds "<E words>"`, stdin the device name. | `hs()` |
| fj1_hot_at80_seatless_fresh_then_runs | fj1_hot.rs | J = `own_seed('J', 31, "")` (fills no seat); both runs with `--role alice=creator:B,D,J --role bob=heir:D` (E named by nothing on the successor); rerun adds `--first-hot-child J --seeds "<J words>"`, stdin the device name. | `hs()` |
| fj1_hot_at15_seatless_used_letter | fj1_hot.rs | `<HS base> --replace @2 --hot-child D:24 --keys @0=B0r0 @1=D1r0`; the list is A's AT16 over HS. | `hs()` |
| fj1_hot_at81_then_room_keeps_child | fj1_hot.rs | `<HN base> --room 16 --shapes <HN.shapes> --keys @0=B0r1 @1=D1r1`; rerun + `--hot-child B:24 --seeds "<B words>"` (no device question: the child is kept); Q8 leg (edit R55): `<HS base>` as the HN one, roles `alice=creator:B,D,E`, `bob=heir:D`, `--seeds words('E', NO_SEAT)`; Y0 = `hot_children().2`; the entry from `card().header.bundle` | `fj1_common::hn_shapes()`, `hs()` |
| fj1_hot_at82_reasons_then_run | fj1_hot.rs | Each first run carries its source so "as it says" changes only `--hot-child`: room form with `--seeds "<B words>"`; carry-over `--replace @2 --hot-child D:24 --seeds "<B words>"`; parent-replaced form (the A command above) with `--hot-child B:24 --first-hot-child A --seeds "<A words>"`; each rerun with the named `--hot-child`, stdin the device name for the two new-child runs. | as above |
| fj1_hot_at83_then_runs | fj1_hot.rs | First: `<HN base, roles A,D> --replace @0 --word1 @0=<A word 1> --keys @0=A0r1 @1=D1r0`; rerun adds `--replace @2 --hot-child A:24 --first-hot-child A --seeds "<A words>"`, stdin the device name. | as above |
| fj1_hot_at84_then_each_remedy | fj1_hot.rs | First: `<HN base with roles alice=creator:B,K, bob=heir:K> --replace @1 --word1 @1=<K word 1> --keys @0=B0r0 @1=K1r1 @2=<X0rec> --hot-child B:24 --seeds "<B words>"`, K = `own_seed('K', 1, "")`. Remedies, each run as printed, each exit 0 (plan review r2 front I-2): (a) + `--replace @2`, `@2=<X0rec>` dropped (AT84's first remedy: "with no `--keys` value at @2"; kept, the new child's derived key would refuse it with today's "… drop its `--keys`", create.rs L2682), stdin the device name; (b) `--hot-child B:24` and `--seeds` dropped; (c) + `--room 16 --shapes <HN.shapes>`, `@0=B0r1`, `@1=K1r1`, `@2=` X0's record at round 1's path, `fj1_common::record_at(&hot_children().0, 2, 1)` (m/270028'/1'/34'; the derived key of the kept child X0 there, which create.rs L2671's comparison takes) (AT84's third remedy as printed: <file> = HN's shapes file, every shape kept; every seat's key at round 1's path). | as above |
| fj1_hot_at85_then_runs | fj1_hot.rs | The AT81 rerun + `--retire-child B/24/0`; then + `--replace @2`, stdin the device name; the new entry B/24/1. | |
| fj1_hot_at85_child_below_a_retired_child | fj1_hot.rs | As the row; the `--replace @2` run's new entry is B/24/4 (index above the floor 3; asserted only as "index > 3"). | |
| fj1_hot_at85_compromised_forms | fj1_hot.rs | X2 = `fj1_common::x2()`: `mr create --network testnet --shapes <HN.shapes> --seat-map K,L,hot --keys @0=K0r0 @1=L1r0 --hot @2 --hot-child B:24 --seeds "<B words>" --retire-child B/24/2 --sibling <HN> --role alice=creator:K,L,B` + tip, stdin the device name; K = `own_seed('K', 0, "")`, L = `own_seed('L', 1, "")`; the fixture asserts its entry is B/24/3 (stop and ask if not). (ii)'s remedy run (edit R50; plan review r1 edits-r I-2): (ii)'s below-form command with `--replace @2` added, `--sibling X2` and `--compromised <idX2>` kept, stdin the device name: exit 0, the decoded card's hot entry B/24/4 (above X2's B/24/3; its letter G is named by no card given: HN names B, D, J, X2 names K, L, B, J). | `x2()` |
| fj1_hot_room_keeps_child_warning | fj1_hot.rs | The warning counted with `matches("warning: seat @2 keeps hot child").count() == 1`; "no warning" on `fj1_hot_room_successor_without_hot_seat`'s run, on HN1 and on R. | `hn1()`, `fj1_common::r()` |
| fj1_hot_carry_over_kept_hot_key | fj1_hot.rs | `<HN base with roles alice=creator:B,K, bob=heir:K> --replace @1 --word1 @1=<K word 1> --keys @0=B0r0 @1=K1r1`; then + `@2=<X0rec>` (X0's record at m/270028'/1'/2'). | |
| fj1_hot_flags_usage | fj1_hot.rs | HN1's seed command + `--hot @2`; + `--hot-on <idHN>`: exit 2 and stderr holds "cannot be used with" (clap's conflict text). | |
| fj1_hot_room_successor_without_hot_seat | fj1_hot.rs | `<HN base> --room 16 --shapes <file with only J1_TEMPLATE's block> --keys @0=B0r1 @1=D1r1`; "no child entry": the decoded card's `header.bundle` is `None`. | |
| fj1_hot_kit_sheet_new_kit_part | fj1_hot.rs | HN1E = `fj1_common::hn1e()`; the `mk` legs through `jf8_pr64::tool_bin`. | `hn1e()` |
| fj1_hot_at80_seatless_no_free_letter | fj1_hot.rs | (Q6 = C, edit R52) The chain and successor of fj1_hot_no_free_letter_for_new_parent (`--no-other-addenda` left out, as in that row) without `--hot-child K:24`; stderr is exactly the one `mr:` line `at17_first(NoLetterFor::HotChild, &(0..16).collect::<Vec<u8>>())` (HS names B, D, E and G, Y0's letter; the addenda the other twelve); STOP 3 leg (plan review r1 STOP 3): the same command with `--hot-child E:24 --seeds words('E', NO_SEAT)` added, stdin the device name: the same exact stderr | `hs()`, A's addenda helper |
| fj1_hot_at17_new_child_seated_parent | fj1_hot.rs | (plan review r1 STOP 3 and O2; edit R58) The chain over HN as `fj1_hot_no_free_letter_for_new_parent`'s over HS: the twelve letters HN does not name but P (HN names B, D and J, X0's letter): A, C, E, F, G, H, I, K, L, M, N, O, ascending, go to new seats @3 … @14, four per addendum, three addenda made in turn by step A's helper for `fj1_add_no_free_letter_refused` with HN as its base (the first `--addendum-to HN --no-other-addenda`, each later one `--addendum-to HN --card` the earlier ones, one block `template wsh(multi(4,@a,@b,@c,@d))` `slots none`, `--word1 @i=<L1>` and `--keys @i=<L i r0>` per new seat, roles alice=creator:B,D plus every new letter, bob=heir:D); P stays unnamed. Run 1: `<HN base>` with `--no-other-addenda` left out (addenda are given), then `--card <A1> --card <A2> --card <A3> --replace @1 --replace @2 --word1 @1=<P word 1> --keys @0=B0r0 @1=P1r1`, P = `own_seed('P', 1, "")` (the run refuses at step 9, before keys and roles): exit 1, stderr exactly the one `mr:` line `at17_first(NoLetterFor::HotChild, &(0..15).collect::<Vec<u8>>())` (A … O, the letters the cards given name; P is the run's own; no AT80 text, though the hot parent B fills seat @0). Run 2: run 1 + `--hot-child B:24 --seeds words('B', 0)`, stdin the device name: the same stderr exactly (not a child search refusal). Extra-plates leg (plan review r2 fold STOP 2, owner ruling 2026-10-15; step A's `KitCard::seat_seed` change): the chain's first addendum (`--addendum-to HN --no-other-addenda`, new seats @3 A, @4 C, @5 E, @6 F, alice listing B, D and the four new letters) exited 0 when made, and its create stdout (that addendum's `Made.stdout`; stop and ask if A's helper does not return each addendum's `Made`) holds the line exactly "extra mk1 plate for seat @3 (seed A): store it with the creator's copy of seed C's ms1 plate, never with seed A's; if seed A's ms1 plate or its passphrase is lost, the other seeds find every address only with this plate" and a line beginning "extra plate for seat @3: `mk encode --xpub " (without the change `every` is false, seat @2's seed being J, and the run prints no extra plate). New seats only (A-5 *Extra plates on an addendum*, owner ruling 2026-10-15): the same stdout holds a line beginning "extra plate for seat @4: `mk encode --xpub ", one beginning "extra plate for seat @5: `mk encode --xpub " and one beginning "extra plate for seat @6: `mk encode --xpub ", and a line ending " + 4 extra plates"; it holds no line beginning "extra plate for seat @0: ", "extra plate for seat @1: " or "extra plate for seat @2: ", and none beginning "extra mk1 plate for seat @0 (", "extra mk1 plate for seat @1 (" or "extra mk1 plate for seat @2 (" (@0, @1 and @2 are parent seats no shape of the addendum uses; without the filter `every` gives them plates too, and the count is 7). | `hn()`, A's addenda helper, `word1('P', 1)`, `key('P', 1, 1)`, `words('B', 0)` |
| fj1_hot_room_keeps_unconfirmed_child_then_runs | fj1_hot.rs | (Q8 = A, edit R53) HSP = `fj1_common::hsp()` (measured at `e66ab6f1`: exit 0, one string); the command is `<HS base>` with `--supersedes <HSP>` (roles `alice=creator:B,D,E`, `bob=heir:D`) and `--room 16 --shapes <HN.shapes> --keys @0=B0r1 @1=D1r1 --hot-child E:24 --seeds "<E words>"`; the rerun is the printed remedy, `--replace @2` added, stdin the device name; <idHSP> = `hsp.set_id`; the entry from `card().header.bundle` as `fj1_hot_at85_then_runs` reads it. Q17 leg: Y0 = fj1_common::child(&seed('E', NO_SEAT), 0); <Y0 word 1> = Y0.word1(); records = hot_key_records(&Y0, "m/270028'/1'/34'") (HSP's hot seat @2 at round 1); <idHSP> = hsp.set_id; the remedy run is the Q8 leg's own. In every run of this row no stderr line begins "mr: seat @0: this key's fingerprint" or "mr: seat @1: this key's fingerprint" (HSP has no Fingerprints TLV, so S-3 item 3 tests no kept seat; plan review r2 s4-6 I-4) | `hsp()` |

#### The step's edit blocks

The `hot` and `hot_on` lines are the ones step A's edit leaves (A adds
`conflicts_with = "addendum_to"`; this assumes A's text is exactly the two
FIND lines below; if A writes them otherwise the lead aligns the FIND):

#### Edit H1: `crates/mr-codec/src/hot.rs` (replace)

````rust
    /// `--hot-on <set-id>` (repeatable): given cards, by set id.
    pub hot_on: Vec<String>,
}
````

````rust
    /// `--hot-on <set-id>` (repeatable): given cards, by set id.
    pub hot_on: Vec<String>,
    /// The `--supersedes` card's set id when a room successor keeps its hot
    /// child (spec §5d *A room successor that keeps the hot seat*): it is
    /// in `hot_on`, and the `--hot-on` checks run without the history-floor
    /// clause and the newer-or-shared-index clause.
    pub successor_keeps: Option<String>,
}
````

#### Edit H2: `crates/mr-codec/src/history.rs` (replace)

````rust
    // The newest other history input (the first given at the highest index).
    let mut newest: Option<&CardStanding> = None;
    for k in f.cards.iter().filter(|k| k.history_input && k.child != c) {
````

````rust
    // A room successor keeping its predecessor's hot child (spec §5d) runs
    // the `--hot-on` checks without the newer-or-shared-index clause and
    // the history-floor clause.
    let kept = history.successor_keeps.as_deref() == Some(id);
    // The newest other history input (the first given at the highest index).
    let mut newest: Option<&CardStanding> = None;
    for k in f
        .cards
        .iter()
        .filter(|k| !kept && k.history_input && k.child != c)
    {
````

#### Edit H3: `crates/mr-codec/src/history.rs` (replace)

````rust
    debug_assert_eq!(
        f.history_floor,
        Some(c.index),
        "--hot-on at the history floor"
    );
````

````rust
    debug_assert!(
        kept || f.history_floor == Some(c.index),
        "--hot-on at the history floor"
    );
````

Edits H4 and H5 of the section draft are dropped: step 4's edit A1 already makes `--hot` and `--hot-on` argument parser conflicts of `--supersedes` (its `conflicts_with_all`).

#### Edit H6: `crates/mr-codec/src/chain.rs` (append)

````rust

/// The successor command's part 5 and its source lines (spec §5d *The
/// successor command*; Build impact (12)), which J2 and J3 reuse.
pub use crate::chain_text::{HotClause, HotClauseIn, hot_flags, source_line};
````

Checked: H1, H2 and H3 applied at `53113fef` (build, clippy -D warnings, fmt clean); H6 applies after step 3 (§7).

#### Edit H7: `crates/mr-codec/src/error.rs` (insert-after)

(Q8 = A, H2b.)

````rust
        "cannot confirm the hot child of set {0}: its `--sibling-keys` fill its hot seat's origin path without telling which seat each is: {pointer}",
        pointer = SEAT_KEY_POINTER
    )]
    HotOnCannotConfirmUnbound(String),
````

````rust

    /// A room successor's kept hot child that the card it replaces cannot
    /// confirm (spec §5d; J1 plan Q8 = A): the text is
    /// [`crate::chain_text::kept_child_unconfirmed`]'s.
    #[error("{0}")]
    HotOnKeptUnconfirmed(String),
````

#### Edit H8: `crates/mr-codec/src/history.rs` (replace)

````rust
    for id in &history.hot_on {
        let card = history
````

````rust
    for id in &history.hot_on {
        // A room successor keeping its predecessor's hot child (spec §5d; J1
        // plan Q8 = A): an unconfirmed child is refused with a remedy that
        // runs.
        let kept = history.successor_keeps.as_deref() == Some(id.as_str());
        let card = history
````

#### Edit H9: `crates/mr-codec/src/history.rs` (replace)

````rust
                    Standing::Unconfirmed if card.hot_seat_undecided() => {
                        return Err(Error::HotOnCannotConfirmUnbound(id.clone()));
                    }
````

````rust
                    Standing::Unconfirmed if kept => {
                        return Err(Error::HotOnKeptUnconfirmed(
                            crate::chain_text::kept_child_unconfirmed(
                                card.hot_seat().expect("the hot-seat branch"),
                                lc,
                                &c.text(),
                                id,
                            ),
                        ));
                    }
                    Standing::Unconfirmed if card.hot_seat_undecided() => {
                        return Err(Error::HotOnCannotConfirmUnbound(id.clone()));
                    }
````

#### Edit H10: `crates/mr-codec/tests/m9_guard.rs` (insert-after)

(Q8 = A, H2b: the new variant's fixture, which `m9_guard_separators_error_display` requires of every declared `Error` variant.)

````rust
        Error::HotOnCannotConfirmUnbound(s("S1")),
````

````rust
        Error::HotOnKeptUnconfirmed(s("S1")),
````

#### Edit H11: `crates/mr-cli/src/create/hotrun.rs` (insert-after)

(Q17 = C: the record form of Q8's refusal, before check (d) asks for the kept card's hot-seat path.)

````rust
        let fp = card.fingerprints.get(seat).copied().flatten();
        if fp.is_some_and(|f| f != Fingerprint::default()) {
            continue;
        }
````

````rust
        // A room successor's kept hot child that the card it replaces
        // cannot confirm from a record: no real fingerprint (above) and no
        // key at its hot seat (J1 plan Q17 = C; owner ruling 2026-10-15:
        // the remedy runs as printed). Refused before its path is asked of
        // `--hot-key`, which could confirm nothing here.
        if let (true, None, Some(entry)) = (
            hist.successor_keeps.as_deref() == Some(id.as_str()),
            card.xpubs.get(seat).copied().flatten(),
            card.child,
        ) {
            return Err(Failure::fail(
                mr_codec::chain_text::kept_child_record_unconfirmed(
                    card.hot_seat().expect("a hot seat, above"),
                    letter_char(entry.parent),
                    &entry.child_ref().text(),
                    id,
                ),
            ));
        }
````

#### Stop questions

This step's questions are in §3.2 (Q6, Q7, Q8; all answered) and §3.6 (Q17; answered).


#### Author choices

- `successor_hot`, `SuccessorHotIn`, `SuccessorHot`, `at77_hot_line` names
  and placement in `hotrun.rs`; `HotHistory::successor_keeps`.
- The chain cards as `Given` with `flag` "--supersedes"/"--card", and
  which of them are history cards (H3: the `--supersedes` card with
  `owner_own = true`; a `--card` only when `--compromised` names it).
- `Kept`'s `KitHot.parent_passphrase` default `true` when seed `<P>` is not
  given (the kit texts' existing default for an unknown child).
- Fixture seeds: a seed that fills no seat is `own_seed(L, 31, "")`; K at
  @1 `own_seed('K', 1, "")`; X2's K and L at seats 0 and 1; A at @0
  `own_seed('A', 0, "")` (a letter fresh on HN, whose child 24/0, letter
  E, is fresh there too: J is X0's letter, which HN names; plan review r1
  s4-6 I-2); the hot device name "Alice's phone".
- `fj1_common::hot_key_records(child, seat_path) -> Vec<String>` (the five
  records in m/86', 84', 49', 44' then the seat path order, as
  `jf7_rr.rs::hot_keys` builds them), `hn()`, `hn1()`, `hn1e()`, `hs()`,
  `x2()`, `hn_shapes()` (the lead's `fj1_common` owns the names).
- Row commands decided in the table above (roles after a replacement, the
  sources carried by AT82's first runs; AT84's remedy (a) dropping `@2=` is
  now AT84's own text, plan review r2 front I-2).

#### Re-graded deferred minors (text this section touches)

- r1 M-2 (AT80 seatless with an empty AT16 list): Minor. Fails closed (a
  refusal), prints no command, needs a seatless hot parent and all 16
  letters used. Raised as Q6 because the build must print something.
  Decided C (Q6, owner ruling 2026-10-15, on plan review r1 edits-r I-1;
  was B); row `fj1_hot_at80_seatless_no_free_letter`.
- r1 M-14 (AT81 with `--hot-child` and no source): Minor; falls to §5c's
  parent refusal (`hot_child_parent`), which names the missing seed.
- r1 M-16 (hot parent at two seats): Minor; decided C by Q7 (H0), no
  row (no fixture has a hot parent at two seats).
- r2 M-6 (the warning suppressed by any `--retire-child`/`--compromised`):
  Minor; literal build; only the warning is lost, and the inputs given
  are the ones that retire children.
- r2 M-7: re-graded Important (§3.3) and fixed by Q14 = A, with AT84 (the
  spec commit of this PR).
- r2 M-12 (`--word1 @0=J1 @0=J0r1` shorthand): Minor; decided in the rows
  (the `@0=` value is a `--keys` entry).

#### Not covered

- The `create.rs` integration (H5's table) is prose: no compile check is
  possible before steps A and S exist.
- AT84's first remedy says "with no `--keys` value at @<h>" (plan review
  r2 front I-2, a plan-owned spec edit under R3's "AT84 runnable"): kept,
  the `@2=` record would meet today's "…, the hot seat: … is not the key
  of hot child … at this seat's path: … drop its `--keys`" (create.rs
  L2682). Not measured (needs J1 code). The row runs remedy (a) as printed,
  without `@2=`.
- The `--hot-on` relaxations (H2) are compiled, not run against a row
  (rows exercise them only once step H's routing exists).
- Step A's chain-key part builder and step S's AT77 loop, bundle carry and
  no-key texts are assumed as stated in H3, H5, H6, H7.

#### Step 6's run

```sh
python3 scripts/plan-edits.py design/PLAN_build_fold-j1.md --step H
```

Expected: `plan-edits: applied 9 edit(s) of step H …`.
Then write this step's code (and run its commands) as its "What to build" says. Then run:

```sh
cargo build --locked --all-targets > target/gate/H-build.log 2>&1; echo "build exit $?"
cargo fmt --check; echo "fmt exit $?"
cargo clippy --locked --all-targets -- -D warnings > target/gate/H-clippy.log 2>&1; echo "clippy exit $?"
RUSTDOCFLAGS="-D warnings" cargo doc --locked --workspace --no-deps --document-private-items --all-features > target/gate/H-rustdoc.log 2>&1; echo "rustdoc exit $?"
cargo nextest run --locked --no-fail-fast > target/gate/H.log 2>&1; echo "nextest exit $?"
grep -E '^ +Summary' target/gate/H.log
S=H; python3 - "$S" target/gate/H.log <<'PY'
import re, sys
order = "WCASHVXKP"
s, log = sys.argv[1], sys.argv[2]
t = open("design/PLAN_build_fold-j1.md").read()
t = t[t.index("\n| Row | File | Home |\n|---") + 1:]
t = t[: t.index("\n\n")]
home = dict(re.findall(r"^\| `(fj1_[a-z0-9_]+)` \| `[a-z0-9_]+\.rs` \| ([A-Z]) \|", t, re.M))
fails = set(re.sub(r".*\) ", "", l).strip() for l in open(log) if re.match(r"^ +FAIL \[", l))
fails = {f.split("::")[-1] if "::fj1_" in f else f for f in fails}
bad_old = sorted(f for f in fails if f in home and order.index(home[f]) <= order.index(s))
other = sorted(f for f in fails if f not in home)
print("rows homed at or before", s, "that fail:", bad_old or "none")
print("other failing tests:", other or "none")
print("step-ok" if not bad_old and not other else "step-FAIL")
PY
```

Expected: `build exit 0`, `fmt exit 0`, `clippy exit 0`, `rustdoc exit 0` (CI's `doc` job), `nextest exit 0`
when this step's rows are the last homed rows, else `nextest exit 100`;
the script's last line `step-ok` (every row homed at or before H
passes, every other test of the suite passes, and only rows homed later
fail). Any `step-FAIL`: fix this step's code; a failure that this step's
text does not explain: stop and ask. Then:

```sh
git add -A crates scripts design
git status --short | grep -vE '^(A|M|D)  (crates|scripts|design)/'; echo "unexpected: $?"
git commit -m "GREEN H: fold J slice J1, the hot seat on a successor" -m "Plan design/PLAN_build_fold-j1.md step 6. $(grep -E '^ +Summary' target/gate/H.log | sed 's/^ *//')"
```

Expected: `unexpected: 1` (nothing outside `crates/`, `scripts/` and
`design/`); one commit (add the attribution lines of your system reminder
with `-m`).

### Step 7: GREEN V, the reading verbs (letter V)

#### Items

- Build impact **(4)**: `--card` on `decode`, `verify`, `member`, `address`,
  `current` and `child --check` (`common.rs` `ChainArgs`), AT1 and AT2,
  AT6, and each verb's refuse-or-warn policy for the not-linked refusal,
  AT7, AT74 and the chain-wide checks.
- **(5)**: `member` and `address` `--kits-updated` (AT3, its usage text, the
  conflict with `--for-spend`).
- **(6)**: `decode`'s link line, AT8 and AT9 (the AT8/AT9 lines come from
  step C's `chain::report`; V prints them).
- **(8)**: `export`'s live, retired (forked: "replaced by <list>") and
  carried-shape lines, AT13 and AT75, the comments at `export.rs:751` and
  mr-codec `network.rs:136` reworded "imports, inactive, to watch".
- **(9)**: `current`'s later-card line.
- FOLLOWUPS `mr-fold-j1-build` **r4 I-3** (R-step TRACE edit, below).
- Rows homed here: 31 (table below).

#### What exists (resolved at `53113fef`)

| Hook | Where | What is there |
|---|---|---|
| verbs | `crates/mr-cli/src/main.rs:106-141` `enum Command`, dispatch `fn run` `main.rs:143-165` | `Decode(CardArg)` (`struct CardArg` `main.rs:66-72`, positional only); `Command::Decode(a) => decode::run(&a.card, cli.network, r)` `main.rs:149` |
| argv hoist | `main.rs:257` `card_out_of_variadics` | only moves an `mr1` string typed among the values of `--keys`/`--seeds`/`--sibling-keys`/`--try-seatings`/`--hot-key`; `--card` is a non-variadic flag, so its value is never hoisted (no change needed) |
| card read | `crates/mr-cli/src/common.rs:212` `pub fn read_card(strings: &[String], network) -> Result<Card, Failure>`; `common.rs:461` `pub fn card_value_strings(value: &str) -> Vec<String>` | one flag value holding a whole (possibly chunked) card |
| report | `common.rs:630-647` `struct Report` (`out`, `warnings`, `notes`, `trailer`); `Report::write` `common.rs:751` prints seed prints, then `notes` as they are, then `warning: <w>`, then stdout, then the trailer; the `mr: <failure>` line is printed by `main.rs` after `write` | |
| decode | `crates/mr-cli/src/decode.rs:10` `pub fn run(strings, network, r)` | prints `set id:` `:48`, policy id `:49-52`, `card digest:` `:53`, then `network: …` `:56` |
| verify | `crates/mr-cli/src/verify.rs:592` `pub fn run(a: &VerifyArgs, …)` | `set id:` `:625`, `card digest:` `:626`; `seat::run` `:729-742`; seat/plate/seed lines `:757-787`; `apply_seat_checks` `:790`; `confirmation_report` `:794`; unconfirmed refusal `:797-835`; no-keys branch `:836-879`; closing lines `:893-910`; `fn closing_line` `:919` |
| member | `crates/mr-cli/src/member.rs:90` `pub fn run` (line numbers after edit V3) | `read_card` then `check_tlv_handout`, no-keys usage, `--compromised`, tip check, `set id:`/`card digest:` into `info` |
| address | `crates/mr-cli/src/address.rs:71` `pub fn run` | reads the card at `:75` or `:90` (no-keys branch first), `check_tlv_handout` |
| current | `crates/mr-cli/src/current.rs:135` `pub fn run` | `read_card` then card warnings, shape, tip |
| child | `crates/mr-cli/src/child.rs:80` `fn run_checks` | reads the positional card (`child.rs:87-91`), then `ask_until_empty` (the root prompt) `:92-95`; a refusal goes to `r.trailer` as `mr: …` (`child.rs:66-78`) |
| export | `crates/mr-cli/src/export.rs:720` `pub fn run`; `ExportArgs::more` (`--card`) `export.rs:35-40` | cards read in the loop `:740-777` into `runs: Vec<CardRun>` (a repeated digest is read once); bundle checklists `:902-907`; tip line; `net_line`; per-card `card {n}: set id …` `:1032-1039`; `r.lines(call_notes)` `:1776` right before `list_descs` and the calls (`quick_calls` `:1787`, `history_calls` `:1784`); `"active": false` is written by mr-codec `export.rs:93-100` `import_object` for every entry already |
| comments | `crates/mr-cli/src/export.rs:751`; `crates/mr-codec/src/network.rs:135-136` | "wallet imports and hands out from" / "imports\n/// and hands out from" |

#### What to build

Every text below is a `mr_codec::chain_text` item (section V's texts, in
"Texts"); AT1/AT2 come from step C's `mr_codec::chain::room_line`, the
chain texts (not linked, AT7, AT74, chain-wide) from step C's
`ChainError` `Display`, the AT8/AT9 lines from step C's `chain::report`.

**V1. Shared CLI helpers** (`crates/mr-cli/src/common.rs`; edit blocks V1,
V2 put `ChainArgs`, `parse_kits_updated` and `Report::first_notes` in).
Add, right after `parse_kits_updated`:

```rust
/// The cards of a chain run (spec §5d *Terms*): the positional card first,
/// then each `--card` value in the order given, each read with
/// [`card_value_strings`] and [`read_card`]. A `--card` value that does
/// not decode is refused with `read_card`'s text prefixed "card <n>: ",
/// <n> its place in the run (the positional card is card 1), as `export`
/// names a card that cannot be read (`export.rs:744-746`).
pub fn read_chain_cards(
    positional: &[String],
    more: &[String],
    network: Network,
) -> Result<Vec<mr_codec::card::Card>, Failure>;

/// How a verb meets the chain's findings (spec §5d *Reading a chain*).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ChainUse {
    /// `verify`, `child --check`, `member` and `address` in their hand-out
    /// forms: the not-linked refusal, AT7, AT74 and the chain-wide checks
    /// each refuse, exit 1, with the first of `Chain::warnings()`.
    Refuse,
    /// `decode`, `current`, `member --for-spend`: the not-linked refusal
    /// refuses; every finding of `Chain::warnings()` is printed with
    /// `r.warn` (so "warning: " first) and the run goes on.
    Warn,
}

/// [`mr_codec::chain::Chain::read`] over `cards` under `use_`: `Err` of
/// `Chain::read` → `Failure::fail(e.to_string())`; then, `Refuse`: the first
/// of `chain.warnings()`, if any, → `Failure::fail(it.to_string())`;
/// `Warn`: `r.warn(w.to_string())` for each, in order. Returns the chain.
pub fn chain_checks(
    cards: &[mr_codec::card::Card],
    use_: ChainUse,
    r: &mut Report,
) -> Result<mr_codec::chain::Chain, Failure>;

/// The seating view of card `i` of a chain run (spec §5d *The stub check
/// across a chain*, *Its unused parent seats*): [`seating_card`] of
/// `cards[i]`, then (step X's fields, sub-step X1) `sc.chain.other_stubs`
/// = `plates::CardStubSet::of_card(c)` of every other card `c` given (in
/// order, retired ones included); `sc.chain.parent_missing` = `cards[i]`
/// is an addendum and no other card given is a base card (link `None` or
/// `Successor`) whose set id equals its `parent_set_id`; and, on an
/// addendum whose `SeatingCard::has_fingerprints()`, each seat `s` of
/// `sc.chain.unused` takes the master fingerprint of the first card `c`
/// given, in order (`cards[i]` skipped), with `s < c.seat_letters.len()`,
/// `c.seat_letters[s] == cards[i].seat_letters[s]`, some shape `k` of `c`
/// with `c.shape(k)?.seats().contains(&s)`, and
/// `c.card_seats().fingerprints[s] == Some(fp)`: `sc.seats.fingerprints[s]
/// = Some(fp)` (Build impact (34); no such card: the entry stays `None`).
/// On a one-card run (`cards.len() == 1`) it equals [`seating_card`].
pub fn chain_seating_card(
    cards: &[mr_codec::card::Card],
    i: usize,
    network: Network,
) -> mr_codec::seating::SeatingCard;
```

`chain_seating_card` is written at V but its `sc.chain` fields exist only
from X1: at V write it as `seating_card(&cards[i], network)` (the body
above lands in X1, edit-free prose). The order below is V's.

**V2. `decode`** (`decode.rs`; edits V10-V13 give `DecodeArgs` and the new
signature `run(strings, chain, network, r)`).
1. `let cards = crate::common::read_chain_cards(strings, chain, network)?;`
   `let card = &cards[0];` (replaces today's `read_card`).
2. `let ch = crate::common::chain_checks(&cards, ChainUse::Warn, r)?;`
   (before any other line; `decode` refuses only the not-linked case).
3. Today's lines unchanged up to and including `card digest:` (`:53`).
4. Right after it, in this order:
   - the link line, when `card.header.link` is `Some`:
     `Successor { pred_digest, pred_set_id }` →
     `chain_text::decode_link_successor(&hex(pred_digest), &hex(pred_set_id))`;
     `Addendum { parent_set_id, sigma_base, n_new }` →
     `chain_text::decode_link_addendum(&hex(parent_set_id), sigma_base,
     sigma_base + Σ S_k − 1, &new_seats)`, Σ S_k = `card.header.slot_sum()`
     (`header.rs:501`), `new_seats` = `(m − n_new … m − 1)`, m =
     `card.seat_letters.len()`. `hex` is `crate::common::hex`. Printed
     with or without `--card`.
   - `mr_codec::chain::room_line(&ch, &cards)` when `Some` (AT1 or AT2).
   - when `card` is a successor: `mr_codec::chain::report(&ch, &cards, 0)`'s
     lines (step C: empty when no card given is the one its
     `pred_digest` names), each a stdout line, in its order.
   Then today's lines from `network:` on, unchanged.
5. No other change (`decode` prints no AT11, AT12, AT13).

**V3. `verify`** (`verify.rs`; edits V6-V8).
1. At the top of `run`, after the `--seat-lines` and `--hot-record`
   branches (clap refuses `--card` with either, edits V6, V7): replace
   `let card = read_card(&a.card, network)?;` with
   `let cards = crate::common::read_chain_cards(&a.card, &a.chain.card, network)?;
   let card = &cards[0];` (the parentage branch keeps today's `read_card`:
   it runs before this point; move the `read_card` it needs into its
   branch unchanged).
2. `let ch = crate::common::chain_checks(&cards, ChainUse::Refuse, r)?;`
   before any line is printed.
3. Right after `r.line(format!("card digest: {digest}"))` (`:626`): the
   room line (`chain::room_line`) when `Some`, then the AT12 link lines
   (V3a). Everything else of the run is step X's (X4, X5); at V the run
   seats as today on `cards[0]`.
4. **V3a, AT12's link lines.** For each `(newer, older)` of `ch.links()`
   (in the order given of the newer card): `newer` a successor →
   `chain_text::at12_link_successor(&d(newer), &hex(pred_digest of newer))`;
   `newer` an addendum → `chain_text::at12_link_addendum(&d(newer), &x)`,
   `x` = `d(older)` when `cards[older]`'s set id is its `parent_set_id`,
   else (`cards[older]` is a successor whose `pred_set_id` is it) the hex
   of `cards[older]`'s `pred_digest`. `d(i)` = `cards[i].digest().to_hex()`.
   A run with one card prints none.

**V4. `member` and `address` hand-outs, `member --for-spend`** (edits V3 and
V4 put `--card` and `--kits-updated` on both; clap refuses
`--kits-updated` with `--for-spend`, verified: "error: the argument
'--for-spend' cannot be used with '--kits-updated <digest>'", exit 2).
Right after the positional card is read (member: replace `member.rs:96`
`let card = read_card(&a.card, network)?;`; address: both reads `:75`
and `:90`, the no-keys branch included, become one read placed before the
`if seat::no_keys` test, which then tests `&cards[0]`), in this order,
before `check_tlv_handout` and before any other line:
1. `let cards = read_chain_cards(&a.card, &a.chain.card, network)?;
   let card = &cards[0];`
2. `let ch = chain_checks(&cards, if a.for_spend { ChainUse::Warn } else { ChainUse::Refuse }, r)?;`
   (`address`: always `Refuse`).
3. AT1/AT2: `if let Some(l) = chain::room_line(&ch, &cards) { r.first_notes(vec![l]); }`
   (stderr, before any other line; `Report::write` prints notes before
   warnings, and only seed prints before notes).
4. Hand-out forms only (`address`; `member` without `--for-spend`):
   - **AT6**: when `ch.is_retired(0)`: `Err(Failure::fail(
     chain_text::at6_handout(&d(0), &d(ch.live_base_of(0).expect("a retired card has a live base"))))`.
   - **AT3**: when `card.header.link.is_some()` and `a.kits_updated.as_deref()
     != Some(&card.digest().to_hex())`, or when `a.kits_updated` is `Some(v)`
     with `v != card.digest().to_hex()` on any card:
     `Err(Failure::fail(chain_text::at3_gate(&card.digest().to_hex())))`.
     AT6 is checked before AT3 (author choice: on a retired later card
     both refuse; AT6 names the card to use, FOLLOWUPS r2 M-11 stays
     Minor).
5. Today's run, unchanged, but its `SeatRun` takes the chain (X3).
`member --for-spend` takes no `--kits-updated` (clap) and never meets AT6
or AT3 (spec §5d *Registering to sign is not a hand-out*).

**V5. `current`** (edit V5): replace `current.rs:136`'s read with
`read_chain_cards(&a.card, &a.chain.card, network)?`, then
`chain_checks(&cards, ChainUse::Warn, r)?`, then
`r.first_notes(lines)`, `lines` = the room line when `Some`, then, when
`card.header.link.is_some()`,
`chain_text::current_later_card(&card.digest().to_hex())`. The rest is
today's.

**V6. `child --check`** (edit V9: `--card` on `child`, `requires_all =
["check", "card"]`, clap's own text, verified: `mr child --network testnet
--card X` exits 2). In `run_checks`, right after the positional card is
read (`child.rs:87-91`) and before `ask_until_empty`: when `!a.chain.is_empty()`,
`let cards = read_chain_cards(&a.card, &a.chain, network)?;
chain_checks(&cards, ChainUse::Refuse, r)?;` (an `Err` reaches the trailer
as `mr: …` as today, and no root prompt is printed). The rest checks
`cards[0]` as today. A `child --check` with a card and no `--card` runs no
chain check (a one-card run has none to fail).

**V7. `export`** (`export.rs`; edit V14 its `--card` help).
1. After the card loop (`runs` built, `export.rs:777`), before anything is
   printed: `let all: Vec<Card> = runs.iter().map(|c| c.card.clone()).collect();
   let ch = mr_codec::chain::Chain::read_all(&all);` then
   `for w in ch.warnings() { r.warn(w.to_string()); }` (export refuses
   nothing on the chain; not-linked groups are read as they are).
   `Card: Clone` holds (`card.rs` `#[derive(Debug, Clone)]` on `Card`; if
   not, STOP).
2. AT1/AT2: `if let Some(l) = chain::room_line(&ch, &all) { r.first_notes(vec![l]); }`.
3. The chain lines, as the first stdout lines (right before the bundle
   checklists, `export.rs:902`), only when some card given has
   `header.link.is_some()` or is named by one: first every live base card
   in the order given, `chain_text::export_live(&d, &set_id)`; then every
   retired card in the order given, `chain_text::export_retired(&d,
   &set_id, &replaced_by)`, `replaced_by` = the digests of
   `ch.live_bases_of(i)` (step C: every live base card that descends from
   card `i` by successor links, in the order given; one on a chain that is
   not forked; FRAMEWORK ADDITION, see "Stop questions"); then, for each
   successor in the order given, each line of `chain::report(&ch,
   &all, i)` (step C: `(k, id, j, older)` per shape its report reads as AT8,
   successor shapes ascending) as `chain_text::export_carried(k, &id,
   &d(i), j, &d(older))`.
4. **AT13** when `ch.room() > 0` or some card given is a successor; then
   **AT75** when some card given is an addendum or a successor: both
   right before `r.lines(call_notes)` (`export.rs:1776`), AT13 first, so
   they print after the chain lines, checklists and descriptor heads and
   before the first call (author choice: TRACE pins "before its first
   `scantxoutset`" and "stdout begins live card …, then the checklists").
   Neither goes into the heir file (`--heir-file`), which the spec does not
   name (author choice).
5. Each card's seating takes the chain (X3, `export.rs:2353` →
   `chain_seating_card(&all, ci, network)`, `ci` the card's index in
   `runs`).
6. The comments (edits V15, V16).

**V8. One set-wide e_hi** (owner ruling 2026-10-15, J1 plan Q15, §3.5;
spec §7 *Recovery*, §6 *Members beyond the heir's default scan*). Each verb
below takes the evaluator of the shape it reads from
`mr_codec::chain::set_evaluator` (step A's edit A18) in place of the card's
borrowed one. The peers change only `guard::e_hi`, so every guardrail and
range that reads it is set-wide, and nothing else of the run changes:
1. `member` (`member.rs:140`), `address` (`address.rs:99`) and `current`
   (`current.rs:153`): replace `let ev = shape.evaluator();` with
   ```rust
    // One set-wide e_hi on a set with addenda (spec §7 *Recovery*; J1 plan Q15).
    let ev_set = mr_codec::chain::set_evaluator(&cards, 0, shape.index())?;
    let ev = &ev_set;
   ```
   (`cards` the run's chain cards, V4 and V5). `member.rs:120`'s
   `guard::policy_warnings(shape.evaluator(), …)` reads no e_hi and stays.
2. `export`, in the per-card loop `for (ci, c) in runs.iter().enumerate()`
   (`export.rs:992`): replace `let ev = card.evaluator();` (`:994`) with
   `let ev_set = mr_codec::chain::set_evaluator(&all, ci, 0)?; let ev =
   &ev_set;`, and `let sev = card.shape(k)?.evaluator();` (`:1141`) with
   `let sev_set = mr_codec::chain::set_evaluator(&all, ci, k)?; let sev =
   &sev_set;` (`all` is V7.1's, `runs`' cards in order, so `ci` indexes
   it). `export`'s other evaluator reads (`:813`, `:824`, `:878`, `:884`,
   `:1165`, `:1852`, `:2290`, `:2893`) read no e_hi and stay.
3. `decode` and `verify` print no e_hi: unchanged.
Rows `fj1_set_e_hi_export`, `fj1_set_e_hi_owner_guardrails` (home X:
their runs seat chain cards).

#### Texts (for chain_text.rs)

The section V and X texts are one block, in
edit R43 (copied here under step X's "Texts"). Owned by
V: `at3_gate`, `KITS_UPDATED_USAGE`, `at6_handout`, `current_later_card`,
`decode_link_successor`, `decode_link_addendum`, `at12_link_successor`,
`at12_link_addendum`, `AT13`, `AT75`, `export_live`, `export_retired`,
`export_carried`.

#### Rows homed here (V)

All in `crates/mr-cli/tests/fj1_read.rs` but the three `fj1_gate_*`
(`fj1_gate.rs`). "the tip" = `root_fixtures::tip_args("testnet")`; fixture
cards come from `fj1_common` (N, A, A2, AX, S, S′, R, R2, R4, SC, SC2, X,
N with `--room 0`); `d(X)`/`id(X)` read from `mr decode`.

| Row | What the implementer must decide beyond TRACE | Decided |
|---|---|---|
| `fj1_chain_not_linked_first_card` | which card is named | the r4 I-3 replacement (edit R31): `mr verify X --network testnet --card N` → <dX>; `mr verify N --network testnet --card X` → <dN> |
| `fj1_chain_not_linked_names_set_then_runs` | the rerun's cards | `mr verify A --network testnet --card N` (X left out, r4 M-10), exit 0 |
| `fj1_chain_two_successors_refused` | the hand-out and child commands | `mr address S --network testnet --card N --card S′ --epoch 0 --slot 0 --index 0 --seeds "<B words>" "<C words>" "<H words>"` + tip; `mr member` the same without `--index 0`; `mr child --check --network testnet S --card N --card S′` with empty stdin: each exit 1, stderr holds `mr: ` + AT7 and (child) no line containing "root: type its" |
| `fj1_chain_two_successors_warned_in_recovery_verbs` | keys | `export N --card S --card S′ --seeds` B, C, F, H, J words + tip; `member S --card N --card S′ --epoch 0 --slot 0 --for-spend --seeds B C H words` + tip; `decode S --card N --card S′`; `current S --card N --card S′ --lead 2y` + tip; each exit 0, stderr holds `warning: ` + AT7 |
| `fj1_chain_forked_chain_reading` | — | as TRACE |
| `fj1_chain_contiguity_gap_refused_then_runs` | — | as TRACE (no keys) |
| `fj1_chain_contiguity_overlap_refused` | — | as TRACE |
| `fj1_chain_room_is_the_chains` | — | as TRACE |
| `fj1_read_room_line_decode_verify` | `--keys …` | `mr verify N --network testnet --keys B-plate C-plate F-plate` |
| `fj1_read_room_line_handout_stderr` | the four commands; "stdout unchanged from HEAD" | member `N --epoch 0 --slot 0 --seeds B C F words`, address the same `--index 0`, current `--lead 2y`, export `--seeds B C F words`, each + tip, exit 0; asserts: stderr's first line is AT1 exactly; no stdout line is AT1; export's stdout holds AT13 once. "Unchanged from HEAD" is pinned by `fj1_first_card_outputs_gain_only_j1_lines` (step P) |
| `fj1_read_room_line_addendum` | — | as TRACE |
| `fj1_read_no_room_line_at_room_0` | the commands | N made with `--room 0` (`fj1_common::n_room0()`; TRACE's "N0", r4 M-8); `decode`, `verify --keys B-plate C-plate F-plate` (that card's plates), and the four commands of the row above on it: no line in stdout or stderr contains "may have addenda" |
| `fj1_read_retired_handout_refused_then_runs` | second run untied | Q9 = A (edit R39): <s0> = the value naming `@0` in `kit_values(&s.stdout, "carol")`; <s1>, <s2> = those naming `@1`, `@2` in `kit_values(&s.stdout, "alice")` (STOP if any is missing) |
| `fj1_read_retired_for_spend_not_refused` | — | as TRACE |
| `fj1_decode_link_line_successor`, `…_addendum` | — | as TRACE |
| `fj1_decode_report_carried_and_swept`, `fj1_decode_report_dropped_and_new`, `fj1_decode_kind_from_rounds` | R2, R4, SC, SC2 fixtures | section S's fixtures (r4 I-2's `--hot-cold-seed` list); the R4 export run's plates are N's and R4's main-list plates read from their `create` stdout by `fj1_common` |
| `fj1_child_check_chain_checks_first` | stdin | empty stdin (`run_with_stdin(args, "")`); asserts exit 1, AT74's x > y text with `mr: `, no line containing "root: type its" |
| `fj1_export_chain_lines`, `fj1_export_at13`, `fj1_export_at75_and_inactive` | where AT13 sits | AT13's line index is below every `live card:`/`retired card:`/`carried shape:` line and above the first line containing `scantxoutset`; "every importdescriptors entry" = every `"active":` in the run's stdout is `"active": false` |
| `fj1_gate_malformed_usage` | — | `mr address A --network testnet --card N --epoch 0 --slot 0 --index 0 --seeds B G words --kits-updated 12ab` + tip: exit 2, stderr holds `KITS_UPDATED_USAGE`; the same with `<dA>` in upper case: no usage error (exit ≠ 2 and stderr holds no `KITS_UPDATED_USAGE` text; at GREEN V the run then stops at A's unused parent seats, which step X's X1.2 seats, so its exit is not pinned here: plan review r1 s7-8 I-6) |
| `fj1_gate_with_for_spend_usage` | the command | `mr member A --network testnet --card N --epoch 0 --slot 0 --for-spend --seeds B G words --kits-updated <dA>` + tip: exit 2, stderr holds "cannot be used with" |
| `fj1_gate_verify_digest_runs` | — | as TRACE |
| `fj1_current_later_card_line` | — | stderr line 1 AT2, line 2 `current_later_card(<dA>)` |
| `fj1_verify_flag_card`, `fj1_decode_flag_card`, `fj1_current_flag_card`, `fj1_child_flag_card` | — | the run named, exit as pinned; plus `mr <verb> --help` stdout holds `--card <mr1>` |

#### The step's edit blocks (V)

Each FIND/ANCHOR was checked to occur once at `53113fef` (python `str.count`
on the file) and applied in a scratch worktree; edits V1-V16 together
build (`cargo build --locked -p mr-cli`), and `mr <verb> --help` exits 0
for decode, verify, member, address, current and child (clap's debug
asserts accept every `conflicts_with`/`requires` id). Alone they leave two
dead-code warnings (`Report::first_notes`, decode's `chain` parameter),
which V2-V5's code uses: they land in the same commit. Their numbers are
section-local; the lead renumbers.

#### Edit V1: `crates/mr-cli/src/common.rs` (insert-before)

````
/// One flag value that holds a whole `mr1` card (`export --card`, `create
/// --sibling`), as strings: split at each `mr1` start ([`card_strings`]),
````

````rust
/// `--card` on `decode`, `verify`, `member`, `address` and `current` (spec
/// §5d *Giving the chain*, Build impact (4)): the other cards of the chain,
/// one card per value, a chunked card's strings in that one value separated
/// by spaces ([`card_value_strings`]).
#[derive(clap::Args, Debug, Default, Clone)]
pub struct ChainArgs {
    /// Another card of this set's chain, one card per value (a chunked
    /// card's strings in one value, separated by spaces); repeat for each
    /// card.
    #[arg(id = "chain_card", long = "card", value_name = "mr1", value_parser = CardString { mr1_only: true, md1: false })]
    pub card: Vec<String>,
}

/// `--kits-updated`'s parser (spec §5d *The `--kits-updated` gate*): 16 hex
/// digits, either case, read in lower case; anything else is the usage
/// error [`mr_codec::chain_text::KITS_UPDATED_USAGE`], exit 2.
pub fn parse_kits_updated(s: &str) -> Result<String, String> {
    if s.len() == 16 && s.bytes().all(|b| b.is_ascii_hexdigit()) {
        Ok(s.to_ascii_lowercase())
    } else {
        Err(mr_codec::chain_text::KITS_UPDATED_USAGE.to_owned())
    }
}

````

#### Edit V2: `crates/mr-cli/src/common.rs` (replace)

````
    /// Adds a stderr note.
    pub fn note(&mut self, s: impl Into<String>) {
        self.notes.push(s.into());
    }
````

````rust
    /// Adds a stderr note.
    pub fn note(&mut self, s: impl Into<String>) {
        self.notes.push(s.into());
    }

    /// Puts `lines` first among the stderr notes, in their order (spec §5d
    /// *The room signal*: AT1 or AT2 "on stderr, before any other line";
    /// `current`'s later-card line right after it). Only the seed prints,
    /// which [`Report::write`] always prints first, come before them.
    pub fn first_notes(&mut self, lines: Vec<String>) {
        let rest = std::mem::take(&mut self.notes);
        self.notes = lines;
        self.notes.extend(rest);
    }
````

#### Edit V3: `crates/mr-cli/src/member.rs` (replace)

````
    /// Declare this card's hot device lost or stolen (§7a): refuses unless
    /// --for-spend, which prints the destination rule.
    #[arg(long)]
    pub compromised: bool,
}
````

````rust
    /// Declare this card's hot device lost or stolen (§7a): refuses unless
    /// --for-spend, which prints the destination rule.
    #[arg(long)]
    pub compromised: bool,
    #[command(flatten)]
    pub chain: crate::common::ChainArgs,
    /// The card's digest (16 hex digits), given only once every holder has
    /// told you that `mr verify --digest` passed at their kit: a member of
    /// an addendum or a successor needs it (not with --for-spend).
    #[arg(long, value_name = "digest", value_parser = crate::common::parse_kits_updated, conflicts_with = "for_spend")]
    pub kits_updated: Option<String>,
}
````

#### Edit V4: `crates/mr-cli/src/address.rs` (replace)

````
    /// Declare this card's hot device lost or stolen (§7a): refuses at every
    /// row.
    #[arg(long)]
    pub compromised: bool,
}
````

````rust
    /// Declare this card's hot device lost or stolen (§7a): refuses at every
    /// row.
    #[arg(long)]
    pub compromised: bool,
    #[command(flatten)]
    pub chain: crate::common::ChainArgs,
    /// The card's digest (16 hex digits), given only once every holder has
    /// told you that `mr verify --digest` passed at their kit: an address of
    /// an addendum or a successor needs it.
    #[arg(long, value_name = "digest", value_parser = crate::common::parse_kits_updated)]
    pub kits_updated: Option<String>,
}
````

#### Edit V5: `crates/mr-cli/src/current.rs` (replace)

````
    /// Answer an epoch beyond the heir's default scan.
    #[arg(long)]
    pub beyond_horizon: bool,
}
````

````rust
    /// Answer an epoch beyond the heir's default scan.
    #[arg(long)]
    pub beyond_horizon: bool,
    #[command(flatten)]
    pub chain: crate::common::ChainArgs,
}
````

#### Edit V6: `crates/mr-cli/src/verify.rs` (replace)

````
    #[arg(long, value_name = "lines")]
    pub seat_lines: Option<String>,
````

````rust
    #[arg(long, value_name = "lines", conflicts_with = "chain_card")]
    pub seat_lines: Option<String>,
````

#### Edit V7: `crates/mr-cli/src/verify.rs` (replace)

````
        requires_all = ["hot_key", "hot_parent_passphrase"],
        conflicts_with_all = ["digest", "set_id"],
        value_parser = parse_hot_record
    )]
    pub hot_record: Option<String>,
````

````rust
        requires_all = ["hot_key", "hot_parent_passphrase"],
        conflicts_with_all = ["digest", "set_id", "chain_card"],
        value_parser = parse_hot_record
    )]
    pub hot_record: Option<String>,
````

#### Edit V8: `crates/mr-cli/src/verify.rs` (replace)

````
    #[command(flatten)]
    pub seat_checks: seat::SeatCheckArgs,
    /// The parentage form: the hot child's public record this card was
````

````rust
    #[command(flatten)]
    pub seat_checks: seat::SeatCheckArgs,
    #[command(flatten)]
    pub chain: crate::common::ChainArgs,
    /// The parentage form: the hot child's public record this card was
````

#### Edit V9: `crates/mr-cli/src/child.rs` (replace)

````
    /// The card (its mr1 strings), to check the children against.
    #[arg(num_args = 0.., value_name = "MR1_CARD", value_parser = CardString { mr1_only: false, md1: false })]
    pub card: Vec<String>,
}
````

````rust
    /// The card (its mr1 strings), to check the children against.
    #[arg(num_args = 0.., value_name = "MR1_CARD", value_parser = CardString { mr1_only: false, md1: false })]
    pub card: Vec<String>,
    /// With --check and a card: another card of this set's chain, one card
    /// per value (a chunked card's strings in one value, separated by
    /// spaces); repeat for each card.
    #[arg(id = "chain_card", long = "card", value_name = "mr1", value_parser = CardString { mr1_only: true, md1: false }, requires_all = ["check", "card"])]
    pub chain: Vec<String>,
}
````

#### Edit V10: `crates/mr-cli/src/main.rs` (replace)

````
/// A card: one `mr1` string, or every string of a chunk set.
#[derive(Args)]
struct CardArg {
    /// The card's strings (one, or each chunk of a chunked card).
    #[arg(required = true, num_args = 1.., value_name = "mr1", value_parser = CardString { mr1_only: false, md1: false })]
    card: Vec<String>,
}
````

````rust
/// `decode`'s arguments: a card (one `mr1` string, or every string of a
/// chunk set) and the other cards of its chain (spec §5d).
#[derive(Args)]
struct DecodeArgs {
    /// The card's strings (one, or each chunk of a chunked card).
    #[arg(required = true, num_args = 1.., value_name = "mr1", value_parser = CardString { mr1_only: false, md1: false })]
    card: Vec<String>,
    #[command(flatten)]
    chain: common::ChainArgs,
}
````

#### Edit V11: `crates/mr-cli/src/main.rs` (replace)

````
    Decode(CardArg),
````

````rust
    Decode(DecodeArgs),
````

#### Edit V12: `crates/mr-cli/src/main.rs` (replace)

````
        Command::Decode(a) => decode::run(&a.card, cli.network, r),
````

````rust
        Command::Decode(a) => decode::run(&a.card, &a.chain.card, cli.network, r),
````

#### Edit V13: `crates/mr-cli/src/decode.rs` (replace)

````
pub fn run(strings: &[String], network: Network, r: &mut Report) -> Result<u8, Failure> {
````

````rust
pub fn run(
    strings: &[String],
    chain: &[String],
    network: Network,
    r: &mut Report,
) -> Result<u8, Failure> {
````

#### Edit V14: `crates/mr-cli/src/export.rs` (replace)

````
    /// Another card of the bundle, scanned with the same keys or seeds (a
    /// chunked card's strings in one value, separated by spaces); repeat
    /// for each card.
````

````rust
    /// Another card of the bundle or of this set's chain, scanned with the
    /// same keys or seeds (a chunked card's strings in one value, separated
    /// by spaces); repeat for each card.
````

#### Edit V15: `crates/mr-cli/src/export.rs` (replace)

````
        // wallet imports and hands out from, so a path-convention card that
````

````rust
        // wallet imports, inactive, to watch, so a path-convention card that
````

#### Edit V16: `crates/mr-codec/src/network.rs` (replace)

````
/// to spend) or an `export` (whose descriptors a watch-only wallet imports
/// and hands out from) from a card with the path-convention flag that fills
````

````rust
/// to spend) or an `export` (whose descriptors a watch-only wallet imports,
/// inactive, to watch) from a card with the path-convention flag that fills
````

(Step 1's edit R31, §8.3.)

#### Step 7's run

```sh
python3 scripts/plan-edits.py design/PLAN_build_fold-j1.md --step V
```

Expected: `plan-edits: applied 16 edit(s) of step V …`.
Then write this step's code (and run its commands) as its "What to build" says.
Before the run below, and again before the commit, re-pin the golden outputs this step changes by step 10's procedure P.6 (never by hand but as P.6 says). Then run:

```sh
cargo build --locked --all-targets > target/gate/V-build.log 2>&1; echo "build exit $?"
cargo fmt --check; echo "fmt exit $?"
cargo clippy --locked --all-targets -- -D warnings > target/gate/V-clippy.log 2>&1; echo "clippy exit $?"
RUSTDOCFLAGS="-D warnings" cargo doc --locked --workspace --no-deps --document-private-items --all-features > target/gate/V-rustdoc.log 2>&1; echo "rustdoc exit $?"
cargo nextest run --locked --no-fail-fast > target/gate/V.log 2>&1; echo "nextest exit $?"
grep -E '^ +Summary' target/gate/V.log
S=V; python3 - "$S" target/gate/V.log <<'PY'
import re, sys
order = "WCASHVXKP"
s, log = sys.argv[1], sys.argv[2]
t = open("design/PLAN_build_fold-j1.md").read()
t = t[t.index("\n| Row | File | Home |\n|---") + 1:]
t = t[: t.index("\n\n")]
home = dict(re.findall(r"^\| `(fj1_[a-z0-9_]+)` \| `[a-z0-9_]+\.rs` \| ([A-Z]) \|", t, re.M))
fails = set(re.sub(r".*\) ", "", l).strip() for l in open(log) if re.match(r"^ +FAIL \[", l))
fails = {f.split("::")[-1] if "::fj1_" in f else f for f in fails}
bad_old = sorted(f for f in fails if f in home and order.index(home[f]) <= order.index(s))
other = sorted(f for f in fails if f not in home)
print("rows homed at or before", s, "that fail:", bad_old or "none")
print("other failing tests:", other or "none")
print("step-ok" if not bad_old and not other else "step-FAIL")
PY
```

Expected: `build exit 0`, `fmt exit 0`, `clippy exit 0`, `rustdoc exit 0` (CI's `doc` job), `nextest exit 0`
when this step's rows are the last homed rows, else `nextest exit 100`;
the script's last line `step-ok` (every row homed at or before V
passes, every other test of the suite passes, and only rows homed later
fail). Any `step-FAIL`: fix this step's code; a failure that this step's
text does not explain: stop and ask. Then:

```sh
git add -A crates scripts design
git status --short | grep -vE '^(A|M|D)  (crates|scripts|design)/'; echo "unexpected: $?"
git commit -m "GREEN V: fold J slice J1, the reading verbs" -m "Plan design/PLAN_build_fold-j1.md step 7. $(grep -E '^ +Summary' target/gate/V.log | sed 's/^ *//')"
```

Expected: `unexpected: 1` (nothing outside `crates/`, `scripts/` and
`design/`); one commit (add the attribution lines of your system reminder
with `-m`).

### Step 8: GREEN X, seating in a chain run (letter X)

#### Items

- Build impact **(7)**: `verify`'s AT11, AT12 and seating in a chain run.
- **(21)**: `--seat-check` in a chain run of `verify`, `member` and
  `address`.
- **(22)**: an addendum's seat-check wallet half over the seats its shapes
  use (mr-codec; the kit sheets' values use the same function, see "Stop
  questions" the placement note (X1.1 and X1.3 are now built in step 4) on its step).
- **(32)**, **(33)**: AT12's seat-line order, its replaced lines.
- **(34)**, CLI and seating halves: an addendum's unused parent seat takes
  the fingerprint of the first card given (V1's `chain_seating_card`).
- **(35)**'s `--seat-check` clause: a value confirms only a seat of the card
  it names whose key its wallet half hashes, never an unused parent seat
  (`confirm_seeds_by_values`).
- **(36)**: the X-2 rules, site by site.
- **(3)**, the verb half: the stub check across a chain and the
  surplus-plate test over every card given, in `verify`, `member`,
  `address` and `export`, and AT10 (one line, the lowest seat).
- FOLLOWUPS `mr-fold-j1-build` **O-2** and **r4 I-4** (R-step TRACE edits,
  below).
- Rows homed here: 39 (table below).

#### What exists (resolved at `53113fef`)

| Hook | Where |
|---|---|
| `SeatingCard` | `crates/mr-codec/src/seating.rs:35-65` (fields `descriptor`, `letters`, `hot`, `named`, `network`, `set_id`, `network_given`, `seats: CardSeats`, `more_shapes`); `SeatingCard::of` `:78-131`; `stubs()` `:135-143` (shape 0 as `(0..self.descriptor.n)`); `sorted_groups()` `:149-` (`identity` = `0..descriptor.n` `:150`); `fingerprint(i)` `:201`; `has_fingerprints()` `:210`; `paths()` `:191`. Struct literals: `crates/mr-cli/src/create/sibling.rs:524` and `:530`, `crates/mr-codec/src/corpus_m10a.rs:1483`, `crates/mr-codec/tests/m10a_seating.rs:2534` (fn `card_of`) |
| `Seating` | `seating.rs:700-800` (`seats`, `untied`, `tied`, `deferred_unconfirmed` `:791`, `set_id`); `Seating::missing` `:1348`; `confirmation_report` `:1492`; `retie` `:1590`; `apply_seat_checks` `:1662`; `confirm_seeds_by_values` `:1711`; `confirm_by_values` `:1726`; `seed_fill_lines` `:1744`; `seat_checks` `:1766`; `seat_check_of` `:1771`; `keyless` `:1777`; `no_seat_check_line` `:1791`; free `seat_checks_in` `:1823`; `sc_tail` `:1829`; `value_check` `:1908` (keyless = first `None` seat) |
| `Enumerated` | `seating.rs:535-550` (`missing` `:546`), built at `:1241` |
| Seater | `Seater::new` `seating.rs:2280-2478`: surplus test `:2385-2417` (`carries` = `stub.matched_by`), `owned` `:2418-2425`, `plates::check_stubs_on` `:2432-2439`; `finish` `seating.rs:4634`: `let missing = self.out.missing()` `:4782`, the hand-out `Error::SeatMissing` `:4847`, the recovery verbs' "missing" warnings `:4886-4891`, the unconfirmed list `:4905-4915` and `SeatsUnconfirmed` `:4934`, "nothing on this card checks these seeds" `:4944` |
| stub check | `crates/mr-codec/src/plates.rs:931` `CardStubSet` (`matched_by` `:964`, `of_card` `:955`); `check_stubs_on` `:1143` (`verify` → `Error::StubMismatchVerify`, hand-outs refuse, recovery warns) |
| seat-check math | `crates/mr-codec/src/render.rs:590` `seat_check_over(set_id, i, keys)` (wallet half hashes `[i, keys.len()]` then every key); `:619` `seat_check_xpubs`; `:627` `seat_checks_of(set_id, keys) -> Option<Vec<String>>` (callers: `kits.rs:1110`, `crates/mr-cli/src/verify.rs:702`, `crates/mr-cli/src/seat.rs:730`, `seating.rs:1825`) |
| `--seat-check` | `crates/mr-codec/src/seatcheck.rs:146` `resolve(values, cards, leave_out)` (a value without a set id on a run of more than one card is `NEEDS_ID`, `:155-160`); `crates/mr-cli/src/seat.rs:113` `SeatCheckArgs::resolve`, `:133` `for_card` |
| CLI seating | `crates/mr-cli/src/seat.rs:357` `struct SeatRun` (literals: `verify.rs:729`, `member.rs:281`, `address.rs:258`); `seat.rs:616` `pub fn run` (builds `seating_card(s.card, …)` `:617`); `plate_lines` `:186`; `untied_refusal` `:911`; `unconfirmed_seed_seats` `:1054` |
| verify | as step V; no-keys branch `verify.rs:836-879` (value warnings `:862-866`, `value_check` `:870`); `closing_line` `:919` |
| export | `export.rs:2345` `fn seat` (`seating_card(card, network)` `:2353`); `value_check` at `:2508` |

#### What to build

**X1. mr-codec seating carries the chain and the unused parent seats**
(`seating.rs`, `render.rs`, `seatcheck.rs`).
1. In `seating.rs`, a new type and two new `SeatingCard` fields:
   ```rust
   /// What a chain run adds to a card's seating (spec §5d).
   #[derive(Debug, Clone, Default)]
   pub struct SeatChain {
       /// An addendum's unused parent seats: the card seats no shape of it
       /// uses (spec §5d *Its unused parent seats*); empty on any other card.
       pub unused: BTreeSet<u8>,
       /// The stubs of every other card given to the run, retired ones
       /// included (spec §5d *The stub check across a chain*).
       pub other_stubs: Vec<crate::plates::CardStubSet>,
       /// AT10's condition: the card is an addendum and its parent (the base
       /// card whose set id is its `parent_set_id`) is not among the cards
       /// given.
       pub parent_missing: bool,
   }
   // in SeatingCard:
   /// Shape 0's card seats, `None` for 0 … n₀ − 1 (an addendum's: its
   /// written mapping, spec §3 *Shapes*).
   pub shape0_seats: Option<Vec<u8>>,
   /// The chain run's additions ([`SeatChain`]).
   pub chain: SeatChain,
   ```
   The four struct literals above get `shape0_seats: None, chain: SeatChain::default(),`.
   `SeatingCard::of` sets `shape0_seats = card.header.shape0_mapping.clone()`,
   `chain.unused` = on an addendum (`card.header.link` is `Some(CardLink::Addendum { .. })`)
   every `s in 0..card.seat_letters.len()` that no `card.shape(k)?.seats()`
   contains, else empty; `chain.other_stubs` empty; `chain.parent_missing`
   = the card is an addendum (read alone, its parent is not given).
   `stubs()` and `sorted_groups()` use `self.shape0_seats.clone().unwrap_or((0..self.descriptor.n).collect())`
   in place of `(0..self.descriptor.n).collect()` (`:136`, `:150`).
2. `Seating` and `Enumerated` gain `pub unused: BTreeSet<u8>`;
   `Seater::new` sets `out.unused = card.chain.unused.clone()`; the
   `Enumerated` literal (`:1241`) takes the seating's. Then:
   - `Seating::missing` and `Enumerated::missing` and `Seating::keyless`:
     `&& !self.unused.contains(i)`. So `finish`'s hand-out
     `SeatMissing` ("no seed and no plate given") and the recovery verbs'
     "missing" warnings skip it (spec §5d, the first X-2 bullet).
   - `retie`: `continue` for a seat in `self.unused` (never untied), and
     the Seater's first untied computation (it calls `retie`).
   - Seed precedence at an unused parent seat with no fingerprint (spec
     §5d *Its unused parent seats*: "the seat has no fingerprint: the
     given seed of its letter fills it as §5c (c) fills a lettered seat on
     a card without the Fingerprints TLV (two given seeds of its letter:
     as (c) says)"; plan review r2 s7-8 I-1). Add to `impl Seater`:
     ```rust
     /// An addendum's unused parent seat with no fingerprint on a card
     /// with the Fingerprints TLV: (c) fills it by letter (spec §5d *Its
     /// unused parent seats*).
     fn bare_unused(&self, i: usize) -> bool {
         self.fps && self.seat_fp[i].is_none() && self.out.unused.contains(&(i as u8))
     }
     ```
     In `Seater::would_fill` (`seating.rs:2508`) the first test reads
     `if self.fps && !self.bare_unused(i) {` in place of `if self.fps {`
     (such a seat takes the `!self.fps` arms: `letter_seed`, which is
     empty on a card with the TLV, then every live seed of letter `l`).
     In `Seater::bc` (`:3841`) the test reads `if self.fps &&
     !self.bare_unused(i) {` in place of `if self.fps {`, so such a seat
     takes the `!self.fps` match: one seed is `fill_seed(i, si, false)`
     (unconfirmed); two or more are `SharedLetterNoFingerprints` outside
     `export` and candidates in `export`, as (c) says. A seed so filled
     has no confirmation, and the `finish` and
     `seat::unconfirmed_seed_seats` skips above leave it unrequired; its
     `confirmation_report` line is `chain_text::unused_parent_seat(i)`
     (no seed confirms there). Rows: `fj1_at11_unused_parent_seat_seed`
     (its AX-alone legs: seed B fills @0, so X5.3's AT11 line "seat @0
     (letter B): sits in no shape of this card" prints) and
     `fj1_add_hot_parent_seat_unused`'s `<X0 ms1>` leg without `--card`.
   - `finish`'s unconfirmed list (`:4905-4915`): leave out seats in
     `self.out.unused` (so neither `SeatsUnconfirmed`, nor
     `deferred_unconfirmed`, nor "nothing on this card checks these seeds"
     counts them).
   - `confirmation_report`: for `i` in `self.unused`, the line is today's
     "seat @{i}: confirmed by …" (the last arm) only when the seat is
     `Some(f)` with `!f.confirmations.is_empty()` and a given seed confirms
     there: `f.filler` is `Filler::Seed(_)` or `Filler::Child { .. }`, or
     some `self.seed_seats` entry `x` has `usize::from(x.seat) == i` and
     `x.agrees_with.is_some()`. Otherwise the line is
     `chain_text::unused_parent_seat(i)`: nothing fills it, a seed that
     nothing confirms, or a plate or record alone (every plate or record
     fill carries its own `Confirmation::Plate`/`Record`, `seating.rs:968-975`
     and `:3360-3368`; a plate never confirms, spec §5d *Its unused parent
     seats need no key*, journeys r8 R8-21; plan review r1 s7-8 I-1).
   - `apply_seat_checks`: in its first loop, before the filled test, a value
     whose seat is in `self.unused` is skipped with
     `warnings.push(chain_text::seat_check_unused_seat(*p, i))` (no other
     warning for it, X2R M-4's suggestion; it is never compared).
   - `confirm_seeds_by_values`: iterate with the seat index and skip a seat
     in `self.unused` (Build impact (35): a value confirms only a seat
     whose key its wallet half hashes).
   - mr-cli `seat::unconfirmed_seed_seats` (`crates/mr-cli/src/seat.rs:1054`):
     its `filter_map` closure's condition becomes `(by_seed && !f.confirmed()
     && !seating.unused.contains(&(i as u8))).then_some(i as u8)`. `verify`'s
     "seat @<i> is not confirmed" refusal and its "seeds not confirmed
     against any key" warning (`verify.rs:797-835`) then leave unused
     parent seats out (spec §5d *Its unused parent seats need no key*; plan
     review r1 s7-8 I-2).
3. The wallet half over the used seats (Build impact (22)). In `render.rs`:
   ```rust
   /// Each seat's seat check over the seats not in `unused`, ascending (an
   /// addendum's: spec §5d *Its seat checks*): `None` when such a seat has
   /// no key; an entry for a seat in `unused` is the empty string, which no
   /// caller prints. The key half of seat i hashes i and seat i's key; the
   /// wallet half hashes i, the number of used seats and their keys in
   /// ascending card-seat order. With `unused` empty it is `seat_checks_of`.
   pub fn seat_checks_used(
       set_id: &[u8; 8],
       keys: &[Option<Xpub>],
       unused: &BTreeSet<u8>,
   ) -> Option<Vec<String>>;
   ```
   (Body: `used: Vec<(u8, SeatKey)>` = each seat not in `unused` with
   `seat_key` of its key, `?` on a missing one; for seat i in `used`, the
   key half as `seat_check_over` writes it for seat i, the wallet half's
   `[i, used.len() as u8]` then each used `(cc, key)`; implement it as a
   copy of `seat_check_over` taking the used list, not by changing
   `seat_check_over`.) `seat_checks_of` becomes `seat_checks_used(set_id,
   keys, &BTreeSet::new())`. Then: `seat_checks_in(seats, set_id, unused)`
   gains the parameter; `Seating::seat_checks` passes `&self.unused`;
   `value_check(seats, set_id, checks, leave_out, unused)` gains it (its
   keyless = the first `None` seat not in `unused`; `verify.rs:870` and
   `export.rs:2508` pass `&sc.chain.unused`, the two seating call sites
   `&self.unused`); `seat_check_of` and `sc_tail` treat an empty entry as
   none; `crates/mr-cli/src/seat.rs` `plate_lines` prints no ", <check>"
   for an empty entry; `seat.rs:730` uses `seat_checks_used(&sc.set_id,
   &f.seats, &sc.chain.unused)`. So "the run holds every seat's key"
   counts only the used seats, and an unused seat's plate, record or seed
   line ends with no ", sc:<x>".
4. AT10 and the stub check across a chain, in `Seater::new`:
   - `carries(k)` (the surplus test, `:2388-2391`): a plate carries when
     `stub.matched_by(stubs) || card.chain.other_stubs.iter().any(|c| c.matched_by(stubs))`.
   - Right after `owned` (`:2418-2425`): `let failing: Vec<&KeyInput> =
     owned.iter().filter(|k| matches!(&k.source, KeySource::Plate { stubs } if !stub.matched_by(stubs) && !card.chain.other_stubs.iter().any(|c| c.matched_by(stubs)))).collect();`
     When `card.chain.parent_missing && !failing.is_empty()`: return
     `Err(Error::AddendumPlateNoStub(seat))` (step C's edit D102, its text
     `chain_text::at10`, its `every_error` fixture D103), `seat` the lowest
     card seat `i` whose path (`paths[i]`) is a failing plate's path. Add no
     `Error` variant (plan review r1 s7-8 I-5). `card.chain.parent_missing`
     is this card's form of step C's `chain::at10_applies`, and
     `card.chain.other_stubs` with the card's own stubs is
     `chain::chain_stubs`.
     It refuses whatever `--accept-stub-mismatch` says and in every verb
     that seats (the literal spec text: "is refused, exit 1"; FOLLOWUPS
     r1 M-13's second half and r4 M-5 stay Minor: it fails closed and its
     remedy, `--card`, runs). Otherwise `check_stubs_on` is called with
     `owned` minus the plates any `other_stubs` matches (they pass across
     the chain; §2's text is unchanged for the rest).
5. `seatcheck.rs`: `resolve` gains `positional: bool`; with it, a value
   without a set id names card 0 only (no `NEEDS_ID`). Every existing
   caller passes `false`; `SeatCheckArgs` gains
   `pub fn for_chain(&self, cards: &[(String, usize)], r) -> Result<Vec<CardChecks>, Failure>`
   passing `leave_out = false, positional = true` (spec §5d *`--seat-check`
   in a chain run*: "a value without `<set-id>` names the positional
   card"; `member --for-spend` passes `leave_out = true`).

**X2. V1's `chain_seating_card` body** (as written in V1) now fills
`sc.chain.other_stubs`, `sc.chain.parent_missing` and the unused parent
seats' fingerprints (Build impact (34)).

**X3. Every chain run seats with it.** `SeatRun` gains `pub cards: &'a [Card]`
(every card of the run, `cards[0]` the positional; a one-card run passes
`std::slice::from_ref(card)`), and `seat::run` builds
`crate::common::chain_seating_card(s.cards, 0, s.network)` in place of
`seating_card(s.card, s.network)` (`seat.rs:617`; `s.card` stays
`&s.cards[0]`). The three literals (`verify.rs:729`, `member.rs:281`,
`address.rs:258`) pass the run's `cards`. `verify.rs:702`'s `sc` and
`export.rs:2353` use `chain_seating_card` too (export: `&all`, the card's
index).

**X4. `--seat-check` in a chain run** (`verify`, `member`, `address`).
When `cards.len() > 1`, the values are resolved with
`a.seat_checks.for_chain(&ids, r)?` (`ids` = each card's set id hex and
seat count, in run order; `member --for-spend` with `leave_out = true`):
card 0's are today's `checks` (applied as today); a value naming no card
given warns as today (`resolve`). For each other card `c` (in run order)
whose `CardChecks` is not empty, after the positional card's seating and
values: seat `c` as a one-card run checks it (spec §5d): `seating::seat_reporting(&chain_seating_card(&cards, c, network), &inputs_c)`,
`inputs_c.verb = SeatVerb::Export` (so a missing seat is not refused),
`inputs_c.keys` = the run's keys whose path is one of `c`'s seat paths,
`inputs_c.seeds` = the run's seeds of a letter `c`'s seats use; print
nothing of it but: its `Err` refuses the run with its text; then
`seating.apply_seat_checks(&checks_c, false)`: `Err(t)` refuses the run
with `t` (today's refusal, naming the value by its position), each `Ok`
warning is printed with `r.warn`. A value checked at another card neither
ties nor confirms a seat of the positional card.
In `verify`, X4's body is written once, as a private fn
`other_card_seat_checks` in `verify.rs`, and called in both arms of `if
inputs_given { … } else { … }` (`verify.rs:726`; plan review r2 s7-8
I-2): in the keys arm right after X5's AT11 and AT12 lines (which follow
`r.lines(seating.confirmation_report())`) and before the unconfirmed
check (`let unconfirmed = seat::unconfirmed_seed_seats(&seating);`,
`verify.rs:797`); in the no-keys arm as the arm's last statement, after
its `value_check` refusals (`verify.rs:871-878`) and before `for k in
0..card.shape_count()` (`:879`). In the no-keys arm `keys_given` and
`seeds_given` are empty, so card `c` is seated with no inputs: a seat
its Pubkeys TLV keys is filled from it (precedence (a0)) and its value is
checked against that key (a wrong value refuses with today's text); every
other value warns as `apply_seat_checks` does ("seat @<i>: nothing fills
it, so `--seat-check` value <p> checks nothing"). The leg is in `fj1_verify_seat_check_in_chain_run`'s
cell below (its no-keys leg).

**X5. `verify` in a chain run** (spec §5d *Verify's seat-and-shape lines*,
*Seating in a chain run*), in `verify.rs::run`, with `cards`, `ch` from V3:
1. **Inputs that belong to another card.** Before `seat::run`: build for
   each key input and each given seed whether it **fills** a seat of a
   card (the definition below). A key input not bound by `@i=`
   (`keys.bindings` names none at its position) that fills no seat of
   `cards[0]` but fills a seat of another card given is removed from
   `keys.inputs` (`keys` becomes `let mut keys`); a seed that fills no seat
   of `cards[0]` (its letter on no seat and it is not `cards[0]`'s hot
   parent) but fills a seat of another card is removed from `seeds.seeds`
   (`retain`). They are kept (copied before the removal, as `Given` values:
   kind, letter or path, xpub, master fingerprint, stubs) for AT12.
   **Fills**: a seed fills seat `i` of card `c` when `c.seat_letters[i]`
   is its letter and, when `chain_seating_card(&cards, c, …)
   .fingerprint(i)` is `Some(fp)` with `fp != 00000000`, its master
   fingerprint is `fp`; a plate or record fills seat `i` of `c` when its
   origin path is `chain_seating_card(&cards, c, …).paths()?[i]` and (a
   record, or a plate whose stubs some card given matches: `CardStubSet::of_card(c')?.matched_by(stubs)`
   for some `c'` in `cards`).

   **What still reads the inputs as given** (plan review r1 s7-8 I-3,
   I-4). Before the removal keep `let inputs_given = !keys.is_empty() ||
   seeds.is_some();`, `let keys_given: Vec<KeyInput> = keys.inputs.clone();`
   and `let seeds_given: Option<Vec<Seed>> = seeds.as_ref().map(|s|
   s.seeds.clone());` (`Keys` and `SeedSet` are not `Clone`; `KeyInput` and
   `Seed` are). The branch test at `verify.rs:726` becomes `if inputs_given
   {`, so a run whose every input belongs to another card seats the
   positional card with none and meets today's "no seed and no plate
   given". X4's `inputs_c.keys` and `inputs_c.seeds` are filtered from
   `keys_given` and `seeds_given` (`inputs_c.seeds` = `SeedSet { seeds:
   <the filtered seeds>, ..SeedSet::default() }`), never from the reduced
   inputs. The removal leaves gaps in the positions (`KeyInput.position`
   keeps the position as typed), so mr-cli `seat.rs`'s position lookups
   find a key by its position, as `seating.rs:2569` does:
   `off_path_bindings` (:971) `let key = keys.iter().find(|k| k.position ==
   pos)?;` (a binding with no such key is skipped, as today's `get` does);
   `check_bindings` (:995, :1004) `let key = keys.iter().find(|k| k.position
   == pos).expect("a bound key is never removed (X5.1)");` then `key.label()`
   and `&key.xpub` (a key bound by `@i=` is never removed, so the lookup
   cannot miss); `filler_text` (:1047) `keys.iter().find(|x| x.position ==
   k).map_or_else(|| format!("key {k}"), KeyInput::label)`. `keys.firsts`,
   `bytecodes` and `texts` are not touched (verify reads none of them).
   Row leg (in `fj1_verify_at12_replaced`, beyond its TRACE text): `mr
   verify S --network testnet --card N --seeds "<B words>" --keys F-plate
   @1=C-plate H-plate` (F-plate N's @2 plate, removed by this step, at
   position 1; the bound C-plate at position 2): exit 0, no panic, and
   stdout holds `chain_text::at12_replaced(2, 'F', &dS, &dN)`.
2. Today's run on `cards[0]` (with X3's chain seating card).
3. **AT11**, right after `r.lines(seating.confirmation_report())`
   (`:794`): for each seat `i` ascending that a given input fills on the
   positional card (`seating.seats[i]` is `Some(f)` with `f.filler` not
   `Filler::PubkeysTlv`, or `seating.seed_seats` names `i`):
   `chain_text::at11(i, letter, &shapes)`, `letter` =
   `letter_char(card.seat_letters[i])`, `shapes` = every `k` with
   `card.shape(k)?.seats().contains(&i)`, ascending (empty on an unused
   parent seat). A run with neither `--seeds` nor `--keys` prints none
   (the no-keys branch is untouched).
4. **AT12's seat lines**, right after AT11, only when `cards.len() > 1`:
   for each seat `i` ascending (0 … the largest m of the cards given − 1):
   for each given input `g` (the run's inputs before step 1's removal, in
   the order seeds then keys, as given): `live` = every card `c` with
   `!ch.is_retired(c)`, `i < m_c`, `fills(c, i, g)` and some shape of `c`
   uses `i`; for each, the line `chain_text::at12_still_live(i, L(c,i),
   &d(c), &shapes(c,i))`; when `live` is empty, for every card `c` with
   `ch.is_retired(c)`, `i < m_c`, `fills(c, i, g)` and some shape of `c`
   using `i`, tested in that order (`fills` indexes `seat_letters[i]`;
   J1 build addendum U5), the line `chain_text::at12_replaced(i, L(c,i),
   &d(ch.live_base_of(c).expect("retired")), &d(c))`. Within the seat,
   print the still-live lines sorted by `c` (the order given; a stable
   sort), then the replaced lines sorted by `c`; a line equal to one
   already printed in this run is not printed again. `L(c,i)` =
   `letter_char(cards[c].seat_letters[i])` (the seat's letter on that
   card).
5. The unconfirmed check, `closing_line` and the rest as today (X1,
   including X1.2's `seat::unconfirmed_seed_seats` bullet, makes them skip
   unused parent seats; `closing_line` takes `untied`, which
   X1's `retie` never fills with one).

**X6. `member`, `address`, `export`**: X1-X4 give them the stub check
across a chain, AT10, the unused parent seats and the chain's `--seat-check`
values; they get no AT11, AT12 or input removal (spec: `verify` only; a
kit seed that fills no seat of the positional card is refused as today,
FOLLOWUPS r4 M-3 stays Minor). `export` per card: `chain_seating_card(&all, ci, network)`;
its missing-seat warnings and untied and fingerprint-disputed lines skip
`sc.chain.unused` through X1 (`missing`, `retie`).

#### Texts (for chain_text.rs)

Compiled: `crates/mr-codec/src/chain_text.rs` holding exactly this block
(plus a module doc line) and `pub mod chain_text;` in `lib.rs`, on
`53113fef`, toolchain 1.85.0: `cargo clippy --locked -p mr-codec -p mr-cli
-- -D warnings` clean, `cargo fmt --check` clean. Every fixed fragment
of every text (the parts between `{…}` placeholders, ≥ 6 characters) was
checked present in the spec on branch `plan/fold-j1`, whitespace- and
blockquote-normalised (a python check: 0 misses).

```rust
// ---- Section V and X texts (spec §5d at plan/fold-j1; line numbers are
// the spec's on branch plan/fold-j1). Every `<x>` is a parameter; digests
// and set ids are passed as their 16 lower-case hex digits; a `<list>` is
// passed already joined by `crate::seeds::and_list`.

/// AT3 (spec §5d *The `--kits-updated` gate*, L21280-21289), `<d>` the
/// positional card's digest. Refusal, exit 1 (the CLI adds "mr: ").
pub fn at3_gate(d: &str) -> String {
    format!(
        "every kit must hold the card with digest {d} before an address is taken from it: an heir whose kit lacks it never finds these funds. Give `--kits-updated {d}` only after every holder has told you that `mr verify --digest {d}` passed at their kit; mailing the card is not enough. To register this card on a signer to sign, run `mr member` with `--for-spend --as policy` instead: it needs no `--kits-updated`. To watch this card's funds, import the descriptors `mr export` prints, given every card of this set with `--card`: your node hands out no address from them, so that needs no `--kits-updated`"
    )
}

/// `--kits-updated`'s value refusal (spec §5d, L21291-21293): a usage
/// error, exit 2, as the value parser's reason.
pub const KITS_UPDATED_USAGE: &str = "`--kits-updated` takes the card's digest: 16 hex digits";

/// AT6, the hand-out form (spec §5d *Hand-out on a retired card*,
/// L21013-21015): `<d>` the positional (retired) card's digest, `<d'>` the
/// live base card's.
pub fn at6_handout(d: &str, live: &str) -> String {
    format!(
        "card {d} is retired: successor {live} replaces it; take addresses from the successor (`--kits-updated {live}`)"
    )
}

/// `current`'s later-card line (spec §5d, L21380-21383), on stderr after
/// AT1 or AT2, `<d>` the card's digest.
pub fn current_later_card(d: &str) -> String {
    format!(
        "this card is a later card: `mr address` and `mr member` take addresses from it only with `--kits-updated {d}`, once every holder has told you that `mr verify --digest {d}` passed at their kit"
    )
}

/// `decode`'s link line of a successor (spec §5d *`decode` of a later
/// card*, L20987-20990).
pub fn decode_link_successor(pred_digest: &str, pred_set_id: &str) -> String {
    format!("successor of card {pred_digest} (set {pred_set_id})")
}

/// `decode`'s link line of an addendum (spec §5d, L20990-20992):
/// `new_seats` the new seats' numbers (empty: "none").
pub fn decode_link_addendum(
    parent_set_id: &str,
    sigma_base: u16,
    sigma_last: u16,
    new_seats: &[u8],
) -> String {
    let list = if new_seats.is_empty() {
        "none".to_owned()
    } else {
        let v: Vec<String> = new_seats.iter().map(|i| format!("@{i}")).collect();
        crate::seeds::and_list(&v)
    };
    format!(
        "addendum of set {parent_set_id}: chain slots {sigma_base} … {sigma_last}, new seats {list}"
    )
}

/// "in shape <k>" or "in shapes <list>" (spec §5d AT11 and AT12: "("in
/// shape <k>" when one does, as AT11's forms read)"); `shapes` ascending,
/// never empty.
fn in_shapes(shapes: &[usize]) -> String {
    match shapes {
        [one] => format!("in shape {one}"),
        _ => format!("in shapes {}", crate::seeds::and_list(shapes)),
    }
}

/// AT11 (spec §5d *Verify's seat-and-shape lines*, L21181-21189):
/// `shapes` the positional card's shapes that use seat @<i>, ascending;
/// empty on an addendum's unused parent seat ("sits in no shape of this
/// card").
pub fn at11(i: u8, letter: char, shapes: &[usize]) -> String {
    if shapes.is_empty() {
        format!("seat @{i} (letter {letter}): sits in no shape of this card")
    } else {
        let tail = in_shapes(shapes);
        format!("seat @{i} (letter {letter}): sits {tail}")
    }
}

/// AT12's link line of a successor (spec §5d, L21194-21195): `newer` the
/// successor's digest, `older` the card it names.
pub fn at12_link_successor(newer: &str, older: &str) -> String {
    format!("card {newer} is the successor of card {older}: it belongs to your set")
}

/// AT12's link line of an addendum (spec §5d, L21195-21199): `older` the
/// card it names (through a successor's `pred_set_id`: that successor's
/// `pred_digest`).
pub fn at12_link_addendum(newer: &str, older: &str) -> String {
    format!("card {newer} is an addendum of card {older}: it belongs to your set")
}

/// AT12's "still live" seat line (spec §5d, L21210-21215): `shapes` the
/// live card's shapes that use the seat, ascending, never empty.
pub fn at12_still_live(i: u8, letter: char, live: &str, shapes: &[usize]) -> String {
    format!(
        "seat @{i} (letter {letter}): still live on card {live}, {}",
        in_shapes(shapes)
    )
}

/// AT12's "replaced" seat line (spec §5d, L21216-21221): `live` the live
/// base card's digest, `old` the retired card's, `letter` the seat's letter
/// on the retired card.
pub fn at12_replaced(i: u8, letter: char, live: &str, old: &str) -> String {
    format!(
        "seat @{i} (letter {letter}): replaced on card {live}; your seed still spends card {old}'s funds until they are swept: keep it"
    )
}

/// AT10 (spec §5d *The stub check across a chain*, L21111-21113): `<i>`
/// the lowest card seat of the addendum whose plate fails the stub check.
pub fn at10(i: u8) -> String {
    format!(
        "seat @{i}'s plate carries no stub of this addendum's shapes: it was minted for the parent card; give the parent card with `--card`"
    )
}

/// AT13 (spec §5d *`export` on a chain*, L21257-21260), on stdout once.
pub const AT13: &str = "if a scan below finds nothing in a shape: the shape may have been moved to a newer card that still uses your seed. Do not destroy any seed or plate because a balance is zero; ask the card's creator or check the journal";

/// AT75 (spec §5d, L21262-21266), on stdout right after AT13.
pub const AT75: &str = "the descriptors below are imported inactive (\"active\": false): your node watches them and hands out no address from them. Take addresses only with `mr address`, which on an addendum or a successor needs `--kits-updated` and that card's digest";

/// `export`'s live line (spec §5d, L21248-21249).
pub fn export_live(d: &str, set_id: &str) -> String {
    format!("live card: {d} (set {set_id})")
}

/// `export`'s retired line (spec §5d, L21249-21250; forked chain, J1 Q7,
/// L21008-21010): `replaced_by` every live base card that descends from it
/// by successor links (its chain's live base card on a chain that is not
/// forked), in the order given, joined by `and_list`.
pub fn export_retired(d: &str, set_id: &str, replaced_by: &[String]) -> String {
    format!(
        "retired card: {d} (set {set_id}), replaced by {}",
        crate::seeds::and_list(replaced_by)
    )
}

/// `export`'s carried-shape line (spec §5d, L21252-21254): shape `k`
/// (display id `id`) of successor `d` is shape `j` of chain card `older`.
pub fn export_carried(k: usize, id: &str, d: &str, j: usize, older: &str) -> String {
    format!(
        "carried shape: shape {k} (id {id}) of card {d} is shape {j} of card {older}: the same addresses, scanned on both cards"
    )
}

/// The per-seat report's line for an addendum's unused parent seat (spec
/// §5d *Its unused parent seats need no key*, L20458-20460).
pub fn unused_parent_seat(i: u8) -> String {
    format!(
        "seat @{i}: in no shape of this card, which needs no key there; check this seat's seed or plate with a card that uses it"
    )
}

/// The warning for a `--seat-check` value naming an addendum's unused
/// parent seat (spec §5d, L20472-20476), `<p>` the value's position as in
/// the warning for a value naming no card given.
pub fn seat_check_unused_seat(p: usize, i: u8) -> String {
    format!(
        "`--seat-check` value {p} names seat @{i}, which no shape of this card uses, so it checks nothing"
    )
}
```

Its items (also in edit R43): `at3_gate`,
`KITS_UPDATED_USAGE`, `at6_handout`, `current_later_card`,
`decode_link_successor`, `decode_link_addendum`, private `in_shapes`,
`at11`, `at12_link_successor`, `at12_link_addendum`, `at12_still_live`,
`at12_replaced`, `at10`, `AT13`, `AT75`, `export_live`, `export_retired`,
`export_carried`, `unused_parent_seat`, `seat_check_unused_seat`).

#### Rows homed here (X)

`fj1_read.rs` unless named. Values "as the kit sheets print them": the
kit-note lines `set <id>, seat @<i>'s seat check: \`--seat-check <id>:@<i>=sc:<x>\` …`
(`kits.rs:3262`); `fj1_common::sheet_values(stdout: &str) ->
BTreeMap<(String, u8), String>` collects every such line of a `create`
run's stdout, keyed by (set id, seat), value the whole
`<id>:@<i>=sc:<x>` argument (author choice of name).

| Row | Decided beyond TRACE |
|---|---|
| `fj1_stub_plate_passes_across_chain` | r4 I-4's replacement (edit R33): Z-plate in B-plate's place, exit 1, `verify`'s §2 text (`Error::StubMismatchVerify`'s "verify fails: …"), not AT10 |
| `fj1_stub_at10_then_runs` | as TRACE; asserts exactly one stderr line starts `mr: ` |
| `fj1_stub_at10_card_not_parent` | R5 fixture as TRACE |
| `fj1_stub_surplus_only_without_any_cards_stub` | r4 I-4's replacement (edit R34); F-plate "reported against N": stdout holds no line starting "plate 4" with "set aside" (author reading: it is not set aside; AT12 names it) |
| `fj1_verify_at11_shapes` | as TRACE |
| `fj1_verify_at11_addendum_parent_seats` | "N's four plates and G's" read as B-plate C-plate F-plate G-plate (TRACE r1 M-7 class; N has three seats) |
| `fj1_at11_unused_parent_seat_seed`, `fj1_x2_unused_parent_seats_need_no_key` | AP, NP, AX fixtures section A's; "her values" = `sheet_values` of her kits' cards, each as `--seat-check <value>` |
| `fj1_verify_at11_none_without_keys`, `fj1_verify_at12_*` (5), `fj1_at12_*` (5) | as TRACE |
| `fj1_verify_seat_check_in_chain_run` | its address legs: Q9 = A (edit R40), <s1>, <s2> from `kit_values(&s.stdout, "alice")`; no-keys leg (X4 in verify's no-keys arm; plan review r2 s7-8 I-2): UK and AK built as `fj1_later_card_pubkeys` builds them, <u> = `<idUK>:@1=<c>`, where <idUK> is the text after "set id: " and <c> the text after "seat @1 (keyed by the card): " in the stdout of `mr verify <UK's strings> --network testnet` (a fully keyed card prints each seat's check there; its kits print no `--seat-check` value, since no seat of UK is untied-possible; J1 build addendum U6): `mr verify AK --network testnet --card UK --seat-check <u>` (no `--seeds`, no `--keys`): exit 0; the same with <u>'s last character replaced ('0' → '1', any other → '0'): exit 1, stderr holds a line beginning "mr: " (UK's Pubkeys TLV keys @1, so the value is checked, not passed over) |
| `fj1_export_watch_runs_without_gate` | as TRACE |
| `fj1_gate_missing_refused`, `fj1_gate_wrong_value_refused` (`fj1_gate.rs`) | O-2's replacement (edits R35, R36); <a0>, <a3> = `sheet_values(A's create stdout)[(idA, 0)]`, `[(idA, 3)]`; <n0> … <n2> from N's |
| `fj1_member_flags_card_and_kits_updated`, `fj1_address_flags_card_and_kits_updated` | the runs: `fj1_add_at4_runs`'s Alice run (address), and the same with `mr member` and `--index 0` left out: exit 0; plus `mr member --help` and `mr address --help` stdout hold `--card <mr1>` and `--kits-updated <digest>` |
| `fj1_chain_contiguity_warned_in_recovery_verbs` | gap case (A2 given N): `export A2 --card N --seeds B C F G words` + tip; `member A2 --card N --epoch 0 --slot 0 --for-spend --seeds C G words` + tip; `decode A2 --card N`; `current A2 --card N --lead 2y` + tip. Overlap case: the same four with `A --card N --card AX`, member `--seeds B G words`. Each exit 0, stderr holds `warning: ` + AT74; "every card read": `export`'s stdout holds a `card <n>: set id` line per card |
| `fj1_add_member_chain_formula` (`fj1_add.rs`) | the address legs at epoch 0 only: `mr address A --network testnet --card N --kits-updated <dA> --epoch 0 --slot 0 --index 0 --seeds "<B words>" "<G words>"` + tip, and `mr address N --network testnet --shape 1 --epoch 0 --slot 0 --index 0 --seeds B C F words` + tip; the (1, 0) chain indexes as `2 * (s_total * 1 + base)` from `card.shape(k)?.evaluator().chain_layout()` (A's shape 0: (18, 2) → 40; N's shape 1: (18, 1) → 38), and (0, 0)'s from `evaluator().member(0, 0)?.chain` (4 and 2); no member at epoch 1 (A and N have no epoch axis; Q10 = A, edit R45) |
| `fj1_later_card_pubkeys`, `fj1_add_at4_runs`, `fj1_add_at4_chunked_card_runs`, `fj1_add_at5_*` (4), `fj1_add_order_commands_run`, `fj1_add_kit_sheet_new_kit_part`, `fj1_add_seat_check_wallet_half`, `fj1_succ_kit_sheet_new_kit_retired_seat`, `fj1_kit_sheet_new_kit_keyed` | homed here only because their runs seat an addendum or a chain; their fixtures and printed commands are sections A, S, H and K's |

#### The step's edit blocks (X; RED-step TRACE edits)

The R31 to R36 edits belong in step R (RED); each FIND/ANCHOR occurs once in
`design/TRACE_mr_v0_1.md` on branch `plan/fold-j1` (checked with `grep
-cF`, each `1`). X's code edits are prose (X1-X6).

(Step 1's edit R32, §8.3.)

(Step 1's edit R33, §8.3.)

(Step 1's edit R34, §8.3.)

(Step 1's edit R35, §8.3.)

(Step 1's edit R36, §8.3.)

#### Stop questions

This step's questions are in §3.2 (Q9).


#### Author choices

- `--card`'s help ("Another card of this set's chain, one card per value
  (a chunked card's strings in one value, separated by spaces); repeat
  for each card."), `child --card`'s ("With --check and a card: …"),
  `--kits-updated`'s help (two forms, member's ending "(not with
  --for-spend)"), and `export --card`'s help gaining "or of this set's
  chain" (spec §7 `export`: "`--card` also carries the other cards of a
  chain"). `ChainArgs`'s parser is `CardString { mr1_only: true, … }`
  (as `export --card`; the framework sketch said `false`): a chain card is
  always `mr1`.
- `--card` with `verify --seat-lines` or `--hot-record` is clap's conflict
  (the spec's synopsis gives `--card` to the card form only).
- `--kits-updated`'s malformed value is clap's value error carrying
  `KITS_UPDATED_USAGE` (exit 2, "invalid value for '--kits-updated
  <digest>' at position N (not echoed): `--kits-updated` takes the card's
  digest: 16 hex digits"; measured with the scratch build).
- Print positions the spec does not fix: `decode`'s AT8/AT9 lines right
  after AT1/AT2 (else the link line); AT13/AT75 right before `export`'s
  call notes; AT11 right after the per-seat report, AT12's seat lines
  right after AT11; `export`'s chain lines grouped live, then retired,
  then carried (each in the order given), which TRACE
  `fj1_export_chain_lines` pins.
- Order on a hand-out: chain checks, AT1/AT2, AT6, AT3, then today's run
  (r2 M-11's AT6-vs-AT3 order: AT6 first).
- A `--card` value that does not decode: `read_card`'s text prefixed
  "card <n>: " (export's existing wording).
- `fj1_common::sheet_values`, `fj1_common::n_room0`, `Given` (the AT12
  input copy), `SeatChain`, `ChainUse`, `chain_checks`,
  `read_chain_cards`, `chain_seating_card`, `Report::first_notes`,
  `seatcheck::resolve`'s `positional` flag, `SeatCheckArgs::for_chain`.

#### Not covered

- No V/X Rust behaviour was compiled beyond edits V1-V16 and the texts
  (the bodies of V2-V7 and X1-X6 depend on steps W and C, absent at
  `53113fef`).
- Seed prints (`Report::write`'s first stderr lines: expanded words,
  consent warnings) still precede AT1/AT2; no TRACE row gives a seed
  that prints one, so "AT2 is stderr's first line" holds for the rows.
- The X-2 sites in `kits.rs` (create's values) are not this section's.
- I did not re-derive every TRACE row's expected text against the code
  paths (beyond the two defects above); a row that fails at GREEN X for a
  reason outside X1-X6 is a stop-and-ask.

#### Step 8's run

Step X has no edit block (its TRACE edits R31 to R36 are step 1's;
`plan-edits.py --step X` would exit 2 with `plan-edits: no edit of step
X`: do not run it). Write this step's code (and run its commands) as its
"What to build" says.
Before the run below, and again before the commit, re-pin the golden outputs this step changes by step 10's procedure P.6 (never by hand but as P.6 says). Then run:

```sh
cargo build --locked --all-targets > target/gate/X-build.log 2>&1; echo "build exit $?"
cargo fmt --check; echo "fmt exit $?"
cargo clippy --locked --all-targets -- -D warnings > target/gate/X-clippy.log 2>&1; echo "clippy exit $?"
RUSTDOCFLAGS="-D warnings" cargo doc --locked --workspace --no-deps --document-private-items --all-features > target/gate/X-rustdoc.log 2>&1; echo "rustdoc exit $?"
cargo nextest run --locked --no-fail-fast > target/gate/X.log 2>&1; echo "nextest exit $?"
grep -E '^ +Summary' target/gate/X.log
S=X; python3 - "$S" target/gate/X.log <<'PY'
import re, sys
order = "WCASHVXKP"
s, log = sys.argv[1], sys.argv[2]
t = open("design/PLAN_build_fold-j1.md").read()
t = t[t.index("\n| Row | File | Home |\n|---") + 1:]
t = t[: t.index("\n\n")]
home = dict(re.findall(r"^\| `(fj1_[a-z0-9_]+)` \| `[a-z0-9_]+\.rs` \| ([A-Z]) \|", t, re.M))
fails = set(re.sub(r".*\) ", "", l).strip() for l in open(log) if re.match(r"^ +FAIL \[", l))
fails = {f.split("::")[-1] if "::fj1_" in f else f for f in fails}
bad_old = sorted(f for f in fails if f in home and order.index(home[f]) <= order.index(s))
other = sorted(f for f in fails if f not in home)
print("rows homed at or before", s, "that fail:", bad_old or "none")
print("other failing tests:", other or "none")
print("step-ok" if not bad_old and not other else "step-FAIL")
PY
```

Expected: `build exit 0`, `fmt exit 0`, `clippy exit 0`, `rustdoc exit 0` (CI's `doc` job), `nextest exit 0`
when this step's rows are the last homed rows, else `nextest exit 100`;
the script's last line `step-ok` (every row homed at or before X
passes, every other test of the suite passes, and only rows homed later
fail). Any `step-FAIL`: fix this step's code; a failure that this step's
text does not explain: stop and ask. Then:

```sh
git add -A crates scripts design
git status --short | grep -vE '^(A|M|D)  (crates|scripts|design)/'; echo "unexpected: $?"
git commit -m "GREEN X: fold J slice J1, seating in a chain run" -m "Plan design/PLAN_build_fold-j1.md step 8. $(grep -E '^ +Summary' target/gate/X.log | sed 's/^ *//')"
```

Expected: `unexpected: 1` (nothing outside `crates/`, `scripts/` and
`design/`); one commit (add the attribution lines of your system reminder
with `-m`).

### Step 9: GREEN K, kit notes (letter K)

#### Items

- **(13)** mr-codec `kits.rs`: AT1 or AT2, AT53 and AT54 in every kit's
  notes of a card `create` or `upgrade` makes with room above 0 and of
  every later card (`create` and `upgrade`); a sealed or executor-mode
  heir's kit AT1/AT2 and AT54 only; a helper's AT53 without `--seeds`; AT5
  in each co-signer's kit of a later card; the golden kit outputs re-pinned
  (the re-pin procedure is step P's sub-step P.6, run at every step that
  adds lines).
- **(35)**, the kit half: an addendum's check line names the parent and
  every other card of the set in the kit (`kits.rs`). Its `--seat-check`
  half (`confirm_seeds_by_values`) is step X's.
- **(37)**: AT53's THEIR_KIT_MK1_PLATES gloss with the record clause as the
  J1 plan decided it (`mr-fold-j1-r6-at53-hot-record`, decision D1; the
  spec on `plan/fold-j1` holds it); the page copy is step P's
  (`FOLD_J_PAGES`, generated from that spec).
- **FOLLOWUPS `mr-fold-j1-build` r5 I-4**: TRACE row
  `fj1_kit_room_line_at53_at54` gets review r5's exact replacement (edit
  E111, applied at RED, step 1).
- **FOLLOWUPS `mr-fold-j1-build` X2R O-4**: the new row
  `fj1_kit_at53_sheet_values_confirm_without_fingerprints` (edit E112,
  RED; home K).

#### What exists (at `53113fef`)

- `crates/mr-codec/src/kits.rs:671` `pub struct KitCard<'a>`; its one
  literal is `KitCard::new` (`kits.rs:968`, the literal at 969-1011); every
  caller uses `new` then sets fields (`create.rs:3327` `let mut kc =
  KitCard::new(&ev, ctx, &letters.letters, network);`).
- `kits.rs:2518` `fn kit_notes(card, r, roles, ms1, extras, other_rows,
  hot_slots, hot_path_needed)`: `let closed = mode.as_ref().is_some_and(CardMode::closed);`
  (sealed or executor heir), `let filled = card.seed_filled(r);`
  (`kits.rs:1177`), the §5c check line at `kits.rs:2632-2648` (`if
  !own.is_empty() && !closed {` … `format!("your check: `mr verify {} --network {} …")`,
  printed only on a card without the Fingerprints TLV, for a co-signer or
  heir holding a seed), and the notes' end at `kits.rs:2867-2871`: the
  creator's `sibling_notes`, then `notes.extend(seeds::block_table());`.
- Two GREEN rows fix where new lines may go: `m13a_create_kits.rs:169`
  ("The block table ends every kit's notes") and
  `m13a_create_sibling.rs:393` (the block table right after the creator's
  sibling lines). So the J1 lines go before the creator's sibling lines.
- `crates/mr-cli/src/create.rs:3219` `let c: Card =
  chunked::decode_strings(&strings, network)?;` (the minted card, for
  `create` and `upgrade` alike: `upgrade` runs `create::run_upgrade` →
  `run_numbered`); `create.rs:3388` `kc.creator_lines = true;`.
- How kit notes print: `create/kitrun.rs:257` `print_kits`: `kit <name>
  (<role>):`, … `  notes:`, each note `    <note>` (4 spaces).
- `crate::guard::CARD_PLACEHOLDER` is `"MR1_CARD"` (`guard.rs:2801`).

#### What to build

**K.1 `KitCard` gains four fields** (edits K1, K2): `room_line:
Option<String>` (AT1 or AT2, `None` by default), `newer_card_notes: bool`
(AT53 and AT54, `false` by default), `addendum: bool` (`false`),
`at5_lines: Vec<(u8, String)>` (empty). The defaults keep every M10a kit
vector and every codec kit test unchanged.

**K.2 the notes** (edit K4), in `kit_notes`, right before the creator's
`sibling_notes` (the block table stays last; both existing rows above stay
GREEN):
1. `card.room_line`, when `Some`;
2. when `card.newer_card_notes`: AT53 (`chain_text::at53(card.network,
   r.role == Role::Helper)`) unless the kit is closed (a sealed or
   executor-mode heir's), then `chain_text::AT54` (every kit, closed ones
   included);
3. in a co-signer's kit (`r.role == Role::Cosigner`) only: each
   `card.at5_lines` entry whose seat is in `filled` (`card.seed_filled(r)`:
   the seats its seeds fill, the hot seat only when the role lists the hot
   parent), in the order given.
So a creator, co-signer, open heir or heir with no card mode gets AT1/AT2,
AT53, AT54; a sealed or executor-mode heir AT1/AT2, AT54; a helper AT1/AT2,
AT53 (helper form), AT54. A later card whose chain's room is 0 gets AT53 and
AT54 with no room line (spec: "of every addendum and successor, carry,
after AT1 or AT2"; AT1/AT2 only "whose chain's room is above 0").

**K.3 the addendum check line** (edit K3): where today's rule prints the
check line (unchanged condition, `own` non-empty, kit not closed), on an
addendum (`card.addendum`) print `chain_text::addendum_check_line(card.network,
!kit_gives_values(card, r))` in its place; on any other card today's line,
unchanged. The record part prints exactly where today's rule prints it.

**K.4 `create` sets the fields** (prose; `crates/mr-cli/src/create.rs`,
right after `kc.creator_lines = true;` at `create.rs:3388`, in
`run_numbered`, which serves `create` and `upgrade`):

```rust
    // Spec §5d *The room signal*, *Kit notes and pages* (fold J, slice J1,
    // Build impact (13)): AT1 or AT2, AT53 and AT54 in every kit of a card
    // with room above 0 and of every later card; AT5 in co-signers' kits.
    let kit_chain: Vec<Card> = std::iter::once(c.clone())
        .chain(crate::create::chainrun::chain_cards(&chain))
        .collect();
    let kit_ch = mr_codec::chain::Chain::read(&kit_chain)
        .expect("the chain was read and checked at step 3 of the chain run");
    kc.room_line = mr_codec::chain::room_line(&kit_ch, &kit_chain);
    kc.newer_card_notes = c.header.room > 0 || c.header.link.is_some();
    kc.addendum = matches!(
        c.header.link,
        Some(mr_codec::header::CardLink::Addendum { .. })
    );
    kc.at5_lines = chain
        .as_ref()
        .map(|x| crate::create::chainrun::at5_lines(x, &c, &strings, network))
        .unwrap_or_default();
```

`chain` stays the run's `Option<ChainRun>` (the chain read here is
`kit_ch`); K.5's `if let Some(ch) = &chain` reads it. `kc.fingerprints`
(today `!a.no_fingerprints`, `create.rs:3360` at the base) is
`kc.fingerprints = fps_on;` (A-4 item 12b, plan review r1 STOP 2): the
kits read the card a later run makes (an addendum of a card without the
Fingerprints TLV writes none, with or without `--no-fingerprints`; plan
review r1 s9-10 I-2). The re-mint consent follows the card too: `create.rs`'s
`needs_consent` closure (`:3421` at the base) becomes

```rust
    let needs_consent = |i: u8| {
        !fps_on || (card_fps[usize::from(i)] == Some(zero) && !up.is_some_and(|u| u.keyed(i)))
    };
```

(`card_fps` is all `None` when `!fps_on`, A-4 item 12b, so the first
clause decides there. Both compiled, clippy- and fmt-clean on these lines
at the r1 STOPs fold, with `chainrun::chain_cards`/`at5_lines` stood in and
every block of steps L to P applied.) Row `fj1_kit_addendum_check_line_names_parent` gains
the leg: Carol's AP kit notes hold `kits::NOFP_LETTER_NOTE` and no
`PASSPHRASE_TEST_NOTE`. J1 prints `NOFP_LETTER_NOTE` as §6 writes it;
its later-card remedy is spec must-decide `mr-fold-j1-nofp-note-later-card`
(owner ruling 2026-10-15, R5; plan review r2 s9-10 I-2).

`chainrun::chain_cards(&chain)` (step 4's binding) is the run's chain cards as step A names them (the
`--addendum-to` or `--supersedes` card, then each `--card`, in the order
given; empty on a first card or an `upgrade`); `chainrun::at5_lines` (step 4's binding) is step A's
`Vec<(u8, String)>` of the AT5 lines `create` prints (seat, line), in print
order, empty on a first card. `c.header.room > 0` is the card's own room (S_total −
Σ S_k), which for a first card or an `upgrade` card is its room; for a later
card `link.is_some()` decides. A `Chain::read` error here is impossible on a
card `create` made from cards that passed step 3 (not linked) of *What
`create` checks*; the `expect` documents that (no new text).

**K.5. The re-mint note of a later card** (J1 plan Q4; the spec is silent). On a later card the note names the chain inputs by digest and none of the inputs its kind refuses (`--seat-map`, `--round`, `--horizon` on an addendum and a carry-over, `--room` on an addendum, `--hot`, `--hot-on`, `--bundle-card`, `--bundle-account`, and a carry-over's shape and field flags).

1. `crates/mr-codec/src/kits.rs`: `RemintInputs` gains `pub chain: Option<RemintChain>` (`None` on a first card and on `upgrade`; the `Default` gives `None`), and:

   /// A later card's chain inputs for its re-mint note (J1 plan Q4).
   #[derive(Debug, Clone, PartialEq, Eq)]
   pub struct RemintChain {
       /// `--addendum-to` or `--supersedes`.
       pub flag: &'static str,
       /// That card's digest (16 hex digits).
       pub base: String,
       /// Each `--card`'s digest, in the order given.
       pub cards: Vec<String>,
       /// `--no-other-addenda` was given.
       pub no_other_addenda: bool,
       /// `--room` as given: `Some` exactly on a room successor.
       pub room: Option<u16>,
       /// The `--replace` seats, ascending.
       pub replace: Vec<u8>,
       /// The seats whose letter the run read (`ChainRun::kept_letters[i]` is `None`), the hot seat left out, ascending.
       pub letter_seats: Vec<u8>,
       /// An addendum's unused parent seats (`kept_letters[i]` is `Some` and no shape uses `i`), ascending; empty on a successor.
       pub unused: Vec<u8>,
       /// A carry-over successor that keeps the hot seat (step H's
       /// `SuccessorHot::Kept`): that seat; `None` otherwise (plan review
       /// r2 s9-10 I-1).
       pub hot_kept: Option<u8>,
   }

2. `crates/mr-cli/src/create/chainrun.rs`: `pub(crate) fn remint_chain(run: &ChainRun, a: &CreateArgs, hot_seat: Option<u8>) -> mr_codec::kits::RemintChain`, filling each field from `run` (`flag` = `run.cards[0].flag`; `base` = `run.cards[0].card.digest().to_hex()`; `cards` = `run.cards[1..]`'s digests; `room` = `a.room` when `run.kind == Kind::Room`, else `None`; `replace` = the `--replace` seats step S parsed; `letter_seats`, `unused` as their docs say; `no_other_addenda` = `a.no_other_addenda`; `hot_kept` = `hot_seat` when `run.kind == Kind::CarryOver` and `hot_seat` is `Some(h)` with `h` not among the `--replace` seats, else `None`). `create.rs`, right after `kc.remint = remint_inputs(..);` (:3404-3411): `if let Some(ch) = &chain { kc.remint.chain = Some(chainrun::remint_chain(ch, a, hot_seat)); }` (`hot_seat` the run's, H5).

3. `remint_note` with `inputs.chain = Some(ch)`:
   - The keys clause is `chain_text::remint_later_keys(&remint_sheet_keys(sheet))` in place of `remint_create_keys(..)` (no horizon in it).
   - `have` starts with, in this order: `format!("`{}` with card {}, whose strings this kit keeps", ch.flag, ch.base)`; then, for each `d` in `ch.cards` in order, `format!("`--card` with card {d}")`; then, when `ch.no_other_addenda`, the item `"`--no-other-addenda`"` (both print when both were given: spec step 4 takes `--no-other-addenda` beside a retired `--card`, and L23526-23529 lists "`--card` with each other card given … then `--no-other-addenda`"; plan review r1 s9-10 I-6); then, when `ch.room` is `Some(r)`, `format!("`--room {r}`")`; then, when `ch.replace` is non-empty, the one item `` `--replace @i` `` per seat joined by " " inside one pair of backticks (`` `--replace @1 --replace @2` ``); then, when `ch.letter_seats` is non-empty, `chain_text::remint_letter_seats(&ch.letter_seats)`; then, when `ch.room` is `Some`, `` `--horizon N` `` when `inputs.horizon` is `Some(N)`, else `format!("no `--horizon` (the horizon of card {})", ch.base)`.
   - Then the items of today's note, in today's order, but these are not printed on a later card: the `--room` item (printed above), the template, template-preset, axis (`--delta-*`, `--anchor-*`), `--slots`, `--preset` and "a card of slot 0 alone" items, the seat map item, the `--own-wallet` item, the rounds item and the bundle item. The hot item loses its " with `--hot @{j}`" part. When `ch.hot_kept` is `Some(h)`, the hot item is not printed (AT84 refuses `--hot-child` on that run, step H item 1); in its place, at the hot item's position, the item `format!("no `--hot-child` (seat @{h} keeps its hot child: give its key in `--keys` as `@{h}=` the `[fingerprint/path]xpub` record the hot device exports at seat @{h}'s origin path, as any kept seat's)")` (plan review r2 s9-10 I-1). All other items (the shapes file, the roles, the heir card modes, `--no-fingerprints`, the hot item and its history, the tip, the consents and checked letters, `--check-all-epochs`, the sibling item) print as today.

4. `seat_sources` (`kits.rs:3952`): when `card.remint.chain` is `Some(ch)`, a seat in `ch.unused` gets no line (an addendum's unused parent seat takes no key: J1 plan Q5).

5. chain_text (edit block R41/R42) appends `remint_later_keys` and `remint_letter_seats` (below).

Row: `fj1_kit_room_line_at53_at54` (its added leg, in edit E111's text).

**K.6 order of work**: apply edits K1-K4 (`python3 scripts/plan-edits.py
design/PLAN_build_fold-j1.md --step K`), write K.4 and K.5, then run the rows of
this step and the re-pin procedure (P.6).

#### Texts (for chain_text.rs)

Delivered with step P's texts in one block (edit R44): K
uses `at53`, `AT54`, `addendum_check_line`; AT1/AT2 come from
`chain::room_line` (step C/V's `chain_text` items).

#### Rows homed here

All in `crates/mr-cli/tests/fj1_kits.rs`. Every expected text is a literal
copied from the spec into the test file (never a call into
`mr_codec::chain_text`): `fn at53(net: &str) -> String` and `fn
at53_helper(net: &str) -> String` (the helper form), `const AT54`, `fn
at1(r: u32, id: &str) -> String`, `fn at2(r: u32, id: &str) -> String` and
`const CHECK_LINE_AP` (the addendum check line, `--network testnet`, no
record), exactly as edit R44 and the spec give them, with
`--seeds "THEIR_SEEDS"` double-quoted (decision K-D1). Helpers they use,
which `fj1_common` must hold (code below): `kit_notes(stdout, name)`,
`kit_values(stdout, name)`, each taking a stdout `&str` (a fixture's
`Made::stdout`; `fj1_common::Made` has no `Output`; plan review r1 s9-10
I-5). The rows' fixtures: `n = fj1_common::n()`, `a = fj1_common::a(&n)`,
`s = fj1_common::s_(&n)` (fixture S; `fj1_common::s` is the argument helper), `np = fj1_common::np()`, `axp = fj1_common::ax(&np)`.

| row | file | decided beyond TRACE's text | helpers / fixtures |
|---|---|---|---|
| `fj1_kit_room_line_at53_at54` | fj1_kits.rs | after E111: for kits alice and carol of N, the three lines are consecutive in the notes (`n[k] == at1(16, idN)`, `n[k+1] == at53("testnet")`, `n[k+2] == AT54`); for bob, `n[k] == at1(…)`, `n[k+1] == AT54`, and no note starts "When a newer card"; every kit of A has a note equal to `at2(15, idN)`; Q4 leg: `kit_notes(&a.stdout, "alice")` (A's create stdout), likewise S's and R's; "A's command run twice" = `a(&n).strings == a(&n).strings`; kept-hot-seat leg (plan review r2 s9-10 I-1): the card the (b) remedy of `fj1_hot_at84_then_each_remedy` makes (that row's first command with `--hot-child B:24` and `--seeds "<B words>"` dropped; exit 0): `kit_notes(&o.stdout, "alice")` holds a note containing "no `--hot-child` (seat @2 keeps its hot child", and no note of any kit of that run contains "`--hot-child B:24`" | N, A, S, R; `kit_notes`; `fj1_common::hn()` |
| `fj1_kit_at53_runs` | fj1_kits.rs | "her values" = `kit_values(&n.stdout, "carol")`; "one of them changed in one hex digit" = her first value with its last character replaced (`'0'` → `'1'`, any other → `'0'`), given first among the `--seat-check` values, so the refusal names position 1: stderr holds "not `--seat-check` value 1"; "no usage error" = exit is not 2 | N, S, A, `<H ms1>`, B-/C-/G-plates |
| `fj1_kit_addendum_check_line_names_parent` | fj1_kits.rs | the check line compared with `CHECK_LINE_AP`; "<her AP @0 value's 32 hex digits>" = the `sc:` hex of her AP value for @0; that extra value is given last, so <p> is the count of her values + 1 | NP, AP, A2P; plates of NP and AP; `kit_values` |
| `fj1_kit_at53_record_where_sheet_gives_no_value` | fj1_kits.rs | as written after D1 (the HN1 run and the one-card guard at HN); "B's record at m/270028'/1'/34'" = `fj1_common::record_at(seed B, 2, 1, testnet)`'s path form (seat 2, round 1); "B's record at m/270028'/1'/2'" = seat 2, round 0 | N1P, S1P, HN, HN1; `record_at` |
| `fj1_kit_helper_at53_runs` | fj1_kits.rs | (closes deferred r3 M-3) NH = N's command plus `--role hal=helper` (the test asserts NH's strings equal N's); SH = S's command plus `--role hal=helper` (strings equal S's); hal's NH notes hold exactly one note starting "When a newer card for this set reaches you: ", and it equals `at53_helper("testnet")` (which holds no `--seeds`; today's re-mint note already holds "`--seeds`", plan review r1 s9-10 I-4); run as printed: `mr verify <S's strings> --card <N's strings> --network testnet --keys B-plate C-plate F-plate H-plate <hal's NH values> <hal's SH values>` (hal's kit holds every N plate, and SH's sheet gives hal the H-plate and its values): exit 0 | NH, SH (new fixture names), plates; `kit_values` |
| `fj1_kit_cosigner_at5` | fj1_kits.rs | Dan's A notes hold exactly the stdout lines of A's run that start "to sign for shape " and contain "seat @3 (letter G)", in order, and no other such line; Carol's A notes and every N kit's notes hold no line starting "to sign for shape " | A, N |
| `fj1_kit_upgrade_room_lines` | fj1_kits.rs | the upgrade card is `m13b_common::Up::new(m13b_common::OH)` with `paths = Paths::Convention(BTreeMap::new())` (the convention, every seat round 0, which `--room` needs) and `.with(&["--room", "4"])`; its one kit `alice` (Up's default role) holds `at1(4, idU)`, then `at53("testnet")`, then `AT54`, consecutive; the same `Up` without `--room`: no note starts with any of the three. Written and run (code below): passes once K.4 sets the fields | none |
| `fj1_kit_at53_sheet_values_confirm_without_fingerprints` | fj1_kits.rs | (new row, E112) "her NP values" = `kit_values(&np.stdout, "carol")`; "her AXP value" = `kit_values(&axp.stdout, "carol")` (exactly one: seat @1; STOP if it is not exactly one) | NP, AXP (new fixture: AX's command with `--addendum-to NP`) |

`fj1_common` helpers (the lead adds them to `fj1_common/mod.rs`):

```rust
/// Kit `name`'s notes in `create`'s or `upgrade`'s stdout, each without
/// its four-space indent (as `m13a_create_kits.rs`'s helper). `stdout` is a
/// fixture's `Made::stdout`, or `crate::m11_common::out(&o)` of a run.
pub fn kit_notes(stdout: &str, name: &str) -> Vec<String> {
    let ls: Vec<String> = stdout
        .replace("\r\n", "\n")
        .split('\n')
        .map(str::to_owned)
        .collect();
    let at = ls
        .iter()
        .position(|l| l.starts_with(&format!("kit {name} (")))
        .unwrap_or_else(|| panic!("no kit {name}:\n{stdout}"));
    let notes = at
        + ls[at..]
            .iter()
            .position(|l| l == "  notes:")
            .expect("notes");
    ls[notes + 1..]
        .iter()
        .take_while(|l| l.starts_with("    "))
        .map(|l| l[4..].to_owned())
        .collect()
}

/// Kit `name`'s `--seat-check` values, `<set-id>:@<i>=sc:<hex>`, from its
/// notes' lines "set <id>, seat @<i>'s seat check: `--seat-check <value>`
/// (…)" (`kits.rs` `seat_check_values`), in order.
pub fn kit_values(stdout: &str, name: &str) -> Vec<String> {
    kit_notes(stdout, name)
        .iter()
        .filter_map(|n| {
            let (_, rest) = n.split_once("seat check: `--seat-check ")?;
            rest.split_once('`').map(|(v, _)| v.to_owned())
        })
        .collect()
}
```

`fj1_kit_upgrade_room_lines`, as written and run (with the shared
literals):

```rust
use crate::fj1_common::kit_notes;
use crate::m11_common::code;
use crate::m13b_common::{OH, Paths, Up, minted_card};
use mr_codec::Network;
use std::collections::BTreeMap;

#[test]
fn fj1_kit_upgrade_room_lines() {
    // Spec §5d *The room signal*: the kits of an `upgrade` card made with
    // `--room 4` carry AT1 (4 slots), AT53 and AT54; without `--room`, none.
    let mut u = Up::new(OH);
    u.paths = Paths::Convention(BTreeMap::new());
    let o = u.clone().with(&["--room", "4"]).run();
    code(&o, 0);
    let id = minted_card(&o, Network::Testnet).set_id().to_hex();
    let n = kit_notes(&crate::m11_common::out(&o), "alice");
    let k = n
        .iter()
        .position(|l| *l == at1(4, &id))
        .unwrap_or_else(|| panic!("no AT1 in:\n{}", n.join("\n")));
    assert_eq!(n[k + 1], at53("testnet"));
    assert_eq!(n[k + 2], AT54);
    let o = u.run();
    code(&o, 0);
    let n = kit_notes(&crate::m11_common::out(&o), "alice");
    for start in [
        "this set may have addenda: ",
        "When a newer card for this set reaches you: ",
        "If a shape shows no funds: ",
    ] {
        assert!(!n.iter().any(|l| l.starts_with(start)), "{start}");
    }
}
```

#### The step's edit blocks

K1-K4 (`crates/mr-codec/src/kits.rs`) are in the edit-block section;
their FIND blocks occur once at `53113fef` (checked by applying them). If
an earlier step (A's kit-sheet part, X's seating) edits the same lines of
`kits.rs`, the lead re-anchors K1-K4 when merging (STOP for the
implementer if `--step K --check` reports a FAIL).

#### Stop questions

This step's questions are in §3.2 ().


#### Author choices

- K-C1: the J1 notes sit right before the creator's sibling lines (two
  GREEN rows pin the block table last and right after the sibling lines);
  AT5 lines after AT54.
- K-C2: fixture names NH, SH (the helper row) and AXP (the new row).
- K-C3: in `fj1_kit_at53_runs`, the changed value is her first, with its
  last hex digit flipped as above.

#### Not covered

- K.4 could not be compiled: `Chain`, `room_line`, `chainrun::chain_cards` and
  `chainrun::at5_lines` are steps C and A's. Compiled instead: K1-K4 against a
  stand-in that set `room_line`/`newer_card_notes` for a first card in
  `run_numbered` (AT1 written out by hand); with it the full suite ran
  (below).
- The six other K rows need later-card fixtures (steps A, S, H), so they
  were not written as code; their rows are TRACE's with the decisions in
  the table.

#### The edits of step 9 (letter K)

#### Edit K1: `crates/mr-codec/src/kits.rs` (replace)

````rust
    /// On a later card (an addendum or a successor): what its kit sheets
    /// add ([`LaterKits`]); `None` on a first card.
    pub later: Option<LaterKits>,
}

/// What a later card's kit sheets add to a first card's (spec §5d *Kit sheets
````

````rust
    /// On a later card (an addendum or a successor): what its kit sheets
    /// add ([`LaterKits`]); `None` on a first card.
    pub later: Option<LaterKits>,
    /// AT1 or AT2 (spec §5d *The room signal*), its own kit-note line on a
    /// card `create` or `upgrade` makes with room above 0 and on an
    /// addendum or a successor whose chain's room is above 0 (`create`
    /// sets it from `mr_codec::chain::room_line`); `None` by default: no
    /// line.
    pub room_line: Option<String>,
    /// Whether the kit notes carry AT53 and AT54 (spec §5d *Kit notes and
    /// pages*): a card `create` or `upgrade` makes with room above 0, and
    /// every addendum and successor. `false` by default, so the M10a kit
    /// vectors are unchanged.
    pub newer_card_notes: bool,
    /// Whether the card is an addendum: the §5c check line names the
    /// parent and the set's other cards too (spec §5d, Build impact (35)).
    /// `false` by default.
    pub addendum: bool,
    /// AT5's lines of an addendum or a successor, `(seat, line)` in the
    /// order `create` prints them (spec §5d, AT5): each co-signer's kit
    /// notes repeat the lines of the seats its seeds fill. Empty by
    /// default.
    pub at5_lines: Vec<(u8, String)>,
}

/// What a later card's kit sheets add to a first card's (spec §5d *Kit sheets
````

#### Edit K2: `crates/mr-codec/src/kits.rs` (replace)

````rust
            root_label_set_id: false,
            seat_stubs: Vec::new(),
            more_shapes: Vec::new(),
            chain_hot: None,
            addendum_seats: None,
            shape0_map: None,
            unused: BTreeSet::new(),
            later: None,
        }
    }

````

````rust
            root_label_set_id: false,
            seat_stubs: Vec::new(),
            more_shapes: Vec::new(),
            chain_hot: None,
            addendum_seats: None,
            shape0_map: None,
            unused: BTreeSet::new(),
            later: None,
            room_line: None,
            newer_card_notes: false,
            addendum: false,
            at5_lines: Vec::new(),
        }
    }

````

#### Edit K3: `crates/mr-codec/src/kits.rs` (replace)

````rust
        // checklist gives that holder's command (spec §5c, spec PR 67 (10)'s
        // kept changes, review r258 M-6, r260 M-7: a kit value confirms the
        // holder's seat as the device record does, journeys r8 R8-5).
        if !own.is_empty() && !closed {
            let record = !kit_gives_values(card, r);
            notes.push(format!(
                "your check: `mr verify {} --network {} --seeds \"THEIR_OWN_SEED\" --keys THEIR_KIT_MK1_PLATES {}THEIR_KIT_SEAT_CHECKS`, {} being this card's strings, THEIR_OWN_SEED your seed's words or its ms1 plate, THEIR_KIT_MK1_PLATES this kit's mk1 plates (one quoted value each){} and THEIR_KIT_SEAT_CHECKS the `--seat-check` arguments this kit's notes give, each with its flag",
````

````rust
        // checklist gives that holder's command (spec §5c, spec PR 67 (10)'s
        // kept changes, review r258 M-6, r260 M-7: a kit value confirms the
        // holder's seat as the device record does, journeys r8 R8-5).
        if !own.is_empty() && !closed && card.addendum {
            // Spec §5d *Kit notes and pages* (Build impact (35)): on an
            // addendum the line names the parent and every other card of
            // this set in the kit; the record where today's rule prints it.
            notes.push(crate::chain_text::addendum_check_line(
                card.network,
                !kit_gives_values(card, r),
            ));
        } else if !own.is_empty() && !closed {
            let record = !kit_gives_values(card, r);
            notes.push(format!(
                "your check: `mr verify {} --network {} --seeds \"THEIR_OWN_SEED\" --keys THEIR_KIT_MK1_PLATES {}THEIR_KIT_SEAT_CHECKS`, {} being this card's strings, THEIR_OWN_SEED your seed's words or its ms1 plate, THEIR_KIT_MK1_PLATES this kit's mk1 plates (one quoted value each){} and THEIR_KIT_SEAT_CHECKS the `--seat-check` arguments this kit's notes give, each with its flag",
````

#### Edit K4: `crates/mr-codec/src/kits.rs` (replace)

````rust
            ));
        }
    }
    if r.role == Role::Creator {
        notes.extend(card.sibling_notes.iter().cloned());
    }
````

````rust
            ));
        }
    }
    // Spec §5d *Kit notes and pages* (fold J, slice J1, Build impact (13)):
    // before the creator's sibling lines and the block table, which end the
    // notes: AT1 or AT2; then AT53, in every kit but a sealed or
    // executor-mode heir's (a helper's without `--seeds "THEIR_SEEDS"`),
    // and AT54; then, in a co-signer's kit, AT5's lines for the seats its
    // seeds fill.
    notes.extend(card.room_line.iter().cloned());
    if card.newer_card_notes {
        if !closed {
            notes.push(crate::chain_text::at53(
                card.network,
                r.role == Role::Helper,
            ));
        }
        notes.push(crate::chain_text::AT54.to_owned());
    }
    if r.role == Role::Cosigner {
        notes.extend(
            card.at5_lines
                .iter()
                .filter(|(i, _)| filled.contains(i))
                .map(|(_, l)| l.clone()),
        );
    }
    if r.role == Role::Creator {
        notes.extend(card.sibling_notes.iter().cloned());
    }
````

#### Step 9's run

```sh
python3 scripts/plan-edits.py design/PLAN_build_fold-j1.md --step K
```

Expected: `plan-edits: applied 4 edit(s) of step K …`.
Then write this step's code (and run its commands) as its "What to build" says.
Before the run below, and again before the commit, re-pin the golden outputs this step changes by step 10's procedure P.6 (never by hand but as P.6 says). Then run:

```sh
cargo build --locked --all-targets > target/gate/K-build.log 2>&1; echo "build exit $?"
cargo fmt --check; echo "fmt exit $?"
cargo clippy --locked --all-targets -- -D warnings > target/gate/K-clippy.log 2>&1; echo "clippy exit $?"
RUSTDOCFLAGS="-D warnings" cargo doc --locked --workspace --no-deps --document-private-items --all-features > target/gate/K-rustdoc.log 2>&1; echo "rustdoc exit $?"
cargo nextest run --locked --no-fail-fast > target/gate/K.log 2>&1; echo "nextest exit $?"
grep -E '^ +Summary' target/gate/K.log
S=K; python3 - "$S" target/gate/K.log <<'PY'
import re, sys
order = "WCASHVXKP"
s, log = sys.argv[1], sys.argv[2]
t = open("design/PLAN_build_fold-j1.md").read()
t = t[t.index("\n| Row | File | Home |\n|---") + 1:]
t = t[: t.index("\n\n")]
home = dict(re.findall(r"^\| `(fj1_[a-z0-9_]+)` \| `[a-z0-9_]+\.rs` \| ([A-Z]) \|", t, re.M))
fails = set(re.sub(r".*\) ", "", l).strip() for l in open(log) if re.match(r"^ +FAIL \[", l))
fails = {f.split("::")[-1] if "::fj1_" in f else f for f in fails}
bad_old = sorted(f for f in fails if f in home and order.index(home[f]) <= order.index(s))
other = sorted(f for f in fails if f not in home)
print("rows homed at or before", s, "that fail:", bad_old or "none")
print("other failing tests:", other or "none")
print("step-ok" if not bad_old and not other else "step-FAIL")
PY
```

Expected: `build exit 0`, `fmt exit 0`, `clippy exit 0`, `rustdoc exit 0` (CI's `doc` job), `nextest exit 0`
when this step's rows are the last homed rows, else `nextest exit 100`;
the script's last line `step-ok` (every row homed at or before K
passes, every other test of the suite passes, and only rows homed later
fail). Any `step-FAIL`: fix this step's code; a failure that this step's
text does not explain: stop and ask. Then:

```sh
git add -A crates scripts design
git status --short | grep -vE '^(A|M|D)  (crates|scripts|design)/'; echo "unexpected: $?"
git commit -m "GREEN K: fold J slice J1, kit notes" -m "Plan design/PLAN_build_fold-j1.md step 9. $(grep -E '^ +Summary' target/gate/K.log | sed 's/^ *//')"
```

Expected: `unexpected: 1` (nothing outside `crates/`, `scripts/` and
`design/`); one commit (add the attribution lines of your system reminder
with `-m`).

### Step 10: GREEN P, `mr procedure`, help and the guards (letter P)

#### Items

- **(14)** `mr procedure` (`crates/mr-cli/src/procedure.rs`), the three
  pages `mr_codec::error::FOLD_J_PAGES` generated from §5d by
  `scripts/fold-i-clean-procedures.py --fold-j` (a new mode; the 13-section
  mode is unchanged: its `--rust` output was re-made and is byte-equal to
  `root_procedures.in`), `mr --help`'s after-help with the three pages
  appended, the name rule (`mr_codec::error::page_name`), the unknown-name
  text; `fi_help_prints_the_thirteen_procedures_word_for_word` and
  `fh_1_help_prints_the_procedure_word_for_word` extended to the pages
  (both stay `#[ignore]`d as owed to the J3 build: see P-D2).
- **(15)** `--room`'s help AT19 in `create.rs:77` and `upgrade.rs:36`
  (both forms of help), the `create.rs:2322` comment reworded ("room for
  later shapes, spec §5d").
- **(16)** `create/policy.rs:283`'s slot-table line (§5a's new text);
  `m13a_create_print_table_fixed` (`m13a_create_guard.rs:423`) re-pinned to
  it.
- **(18)** the guard rows `fj1_first_card_bytes_unchanged` (home W) and
  `fj1_first_card_outputs_gain_only_j1_lines` (home P), the base capture,
  and the re-pin procedure of every golden output (P.6) with its check
  script `scripts/fold-j1-repin-check.py`.

#### What exists (at `53113fef`)

- `crates/mr-codec/src/error.rs:18` `SEAT_KEY_PROCEDURE` (its first line the
  title, then an empty line, then the body); `error.rs:197`
  `pub const ROOT_PROCEDURES: [(&str, &str); 13] = include!("root_procedures.in");`;
  `error.rs:202` `help_procedures()` (fold H's block, then each section).
- `crates/mr-cli/src/main.rs:107-141` `enum Command` (`Child` at 133),
  dispatch `main.rs:143-165` (`Command::Child(a)` at 163); `Cli`'s
  `after_help = mr_codec::error::help_procedures()`.
- `scripts/fold-i-clean-procedures.py` reads
  `design/PROCEDURES_refugium_root_mode.md`, not the spec; it has no mode
  for §5d.
- `create.rs:77-80` and `upgrade.rs:36-38`: `--room`'s doc comment "(fold
  J)"; `create.rs:2322` the comment; `create/policy.rs:283` the old line.
- Help tests: `fi10_pointer.rs:323` and `fh_items.rs:515` are
  `#[ignore = "owed-to-build: mr-fold-j3-build (J3 §5c help text)"]`;
  each asserts the help ENDS with the thirteenth section, which J1's pages
  break; FOLLOWUPS `mr-fold-j3-build` "Un-ignore" line owns their un-ignore.
- `m12_fold_e45.rs:120` `m12_fold_usage_error_closed_list`: a closed list
  of every `Failure::usage` site (a new usage site must be listed: its
  message literal, `""` when the message is built outside the call).
- `m13a_create_print_table_fixed` (`m13a_create_guard.rs:423`) pins the old
  slot-table line's prefix.
- `m15_offline.rs:31` `const TIP`, `:34` `const PARTITION`, `:46` `fn
  seed`, `:67` `fn record` (private; edits E101-E103 make them `pub(crate)` for
  the guard rows).
- Snapshot regeneration exists for three families: `MR_R5_BASELINE_BIN`
  (`m13a_fold_r5.rs:366`), `MR_GS_BASELINE_BIN` (`gs_items.rs:74`),
  `MR_PE_BASELINE_BIN` (`pe_items.rs:110`): each, set to an `mr` binary,
  rewrites its `tests/snapshots/*.txt` from that binary; insta snapshots
  (`cli_tests__m11_golden__*.snap`, `cli_tests__m12_golden__*.snap`)
  rewrite with `INSTA_UPDATE=always`.

#### What to build

**P.1 pages and help** (edit P8, `error.rs`): `pub const FOLD_J_PAGES:
[(&str, &str); 3] = include!("fold_j_pages.in");` right after
`ROOT_PROCEDURES`; `pub fn procedure_pages() -> Vec<(&'static str,
&'static str)>` (the seat-key procedure split at its first empty line,
its body `trim_end`ed; the thirteen; the three); `pub fn page_name(title:
&str) -> String` (lower case; each run of characters other than a-z, 0-9
one "-"; none at either end); `help_procedures()` iterates
`ROOT_PROCEDURES.into_iter().chain(FOLD_J_PAGES)`.

**P.2 the generator** (edits P9-P10, `scripts/fold-i-clean-procedures.py`):
`fold-i-clean-procedures.py --fold-j SPEC FILE` reads the three pages from
SPEC's §5d (bullet `- **<title>** (…), body:`, its quoted paragraphs, each
kept on the spec's own lines with its indent and outer quotes removed and
`\"` read as `"`; paragraphs separated by one empty line; `--seeds
THEIR_SEEDS` printed `--seeds "THEIR_SEEDS"`, P-Q1), writes FILE as
`// Generated by scripts/fold-i-clean-procedures.py --fold-j; do not edit.`
then the `[(title, r####"body"####), …]` array, prints the pages on
stdout, exit 0; a missing page, an unclosed paragraph or `"####` in a body:
exit 1. Run after P1-P15:

```sh
python3 scripts/fold-i-clean-procedures.py --fold-j design/SPEC_refugium_mr1.md crates/mr-codec/src/fold_j_pages.in > target/gate/fold-j-pages.txt; echo "pages exit $?"
python3 scripts/fold-i-clean-procedures.py --rust target/gate/rp.in > /dev/null 2>&1; cmp target/gate/rp.in crates/mr-codec/src/root_procedures.in && echo "root_procedures.in unchanged"
head -3 crates/mr-codec/src/fold_j_pages.in
```

Expected: `pages exit 0`; `root_procedures.in unchanged`; the file's first
line `// Generated by scripts/fold-i-clean-procedures.py --fold-j; do not
edit.`, then `[`, then `    ("For a co-signer", r####"You are a
co-signer. When a new card of this set reaches you: check`. The file is
committed with the GREEN P commit.

**P.3 the verb** (edits P5-P7, P15): `mod procedure;`, `Command::Procedure(procedure::ProcedureArgs)`
(doc "Print one procedure page by its name, or the list of pages.", after
`Child`), dispatch `Command::Procedure(a) => procedure::run(&a, r)`;
`procedure.rs` (P15, full file): no name → one line per page,
`chain_text::procedure_list_line(&page_name(title), title)`; a known name →
title, an empty line, the body's lines (exactly `mr --help`'s section); an
unknown name → `Failure::usage(chain_text::unknown_procedure(name))`
(exit 2; `mr: ` added by the CLI); a second name → clap's error (exit 2,
measured: `error: unexpected argument at position 3 (not echoed)`). The
global `--network` is accepted and ignored (it is `Cli`'s). Edit P12 adds
`("procedure.rs", "")` to `m12_fold_usage_error_closed_list`.

**P.4 `--room`'s help** (edits P1, P3): `#[arg(long, value_name = "n", help
= mr_codec::chain_text::ROOM_HELP)]` on both, the doc comment replaced by
a `//` comment (an explicit `help` prints in `-h` and `--help`; measured:
both forms print AT19, no "fold J"). Edit P2 rewords the `create.rs:2322`
comment.

**P.5 the slot-table line** (edits P4, P11): `create/policy.rs` pushes
`mr_codec::chain_text::SLOT_TABLE_LINE`; `m13a_create_print_table_fixed`
pins the new line.

**P.6 the re-pin procedure** (Build impact (18); run at the end of steps V,
X, K and P, the steps that add lines to existing outputs, before each
GREEN commit):

```sh
cargo nextest run --locked --no-fail-fast > target/gate/<step>-full.log 2>&1; echo "exit $?"
grep -E '^\s+FAIL \[' target/gate/<step>-full.log | sed -E 's/.*\) //' | sort -u
```

For each failing pre-existing test (not an `fj1_` row), find its golden
mechanism and re-pin it from HEAD's binary, never by hand:

```sh
B=$PWD/target/debug/mr
MR_R5_BASELINE_BIN=$B MR_GS_BASELINE_BIN=$B MR_PE_BASELINE_BIN=$B cargo nextest run --locked -E 'test(/^(m13a_fold_r5|gs_items|pe_items)::/)' > target/gate/<step>-repin.log 2>&1
INSTA_UPDATE=always cargo nextest run --locked -E 'test(/^(m11_golden|m12_golden)::/)' >> target/gate/<step>-repin.log 2>&1
python3 scripts/fold-j1-repin-check.py <RED>
```

`fold-j1-repin-check.py` must print `repin-check: OK`; it lists each
changed golden file with its J1 lines (AT1/AT2, AT11, AT13, AT53, AT54, the
slot line) and every changed `.rs` test file for review. A golden test that
pins an inline literal (no snapshot file) is re-pinned by hand only by
adding the J1 line(s) the failure shows and nothing else; list it in
`target/gate/repins.txt` (`<test name>: <lines added>`). A failure whose
diff holds any other change: STOP and ask. Measured on this section's
stand-in (K for first cards and all of P): exactly these fail before
re-pinning, and all pass after: `gs_items::gs_create_height31_output_unchanged`,
`pe_items::pe_create_height_table_output_unchanged`, eight
`m13a_fold_r5::*` rows (golden_create, nums/decaying/older12/stress
template, block_table_not_masked, word1_block_line_kept,
role_beside_phrase_word: 12 snapshot files), `m13a_create_print_table_fixed`
(edit P11), `m12_fold_usage_error_closed_list` (edit P12); with
`repin-check: OK` and each create snapshot gaining exactly AT1 +1, AT53 +1,
AT54 +1 and the slot line. Steps V and X will add others (AT1 on
`decode`/`verify`, AT11 on `verify_oh_seeds.snap`): their re-pins follow
the same procedure. The B step writes the re-pinned names into TRACE's
notes from `target/gate/repins.txt` and the script's output.

**P.7 the base capture** (step 1, RED; Build impact (18)). After every
step-R edit is applied and before the RED commit (the RED commit changes no
output):

```sh
FJ1_CAPTURE=1 cargo nextest run --locked --run-ignored only -E 'test(/fj1_capture_base$/)' > target/gate/capture.log 2>&1; echo "capture exit $?"
ls -l crates/mr-cli/tests/fj1_base/
cargo nextest run --locked --no-fail-fast -E 'test(/^fj1_guard::/)' > target/gate/guard-red.log 2>&1
grep -E '^\s+(PASS|FAIL) \[' target/gate/guard-red.log | sed -E 's/.*\) //' | sort -u
```

Expected: `capture exit 0`; two files, `cards.json` (about 3.4 kB) and
`runs.json` (about 675 kB, 77 runs); `fj1_first_card_bytes_unchanged`
PASS and `fj1_first_card_outputs_gain_only_j1_lines` FAIL (its "not
vacuous" check: `oh/decode: no line starting "this set may have addenda: 16
slots of room are free"`). Both files go in the RED commit. Never
re-capture after RED. The guard's eleven cards and seven runs per card are
fixed in `fj1_guard.rs` (E104): the eight cards of
`m15_offline_presets_and_q13` (oh, tr, p23, p35, pruned, addwait, twoseat,
heir; signet, m15's tip, keys inline) and journeys J1, J3, J4 (root mode,
testnet, `root_fixtures` tip); per card `create`, `decode`, `verify
--seeds`, `member --for-spend --as policy --seeds` and `address --index 0
--seeds` at its `GOLDEN` member (with the `GOLDEN` hand flags:
`--lockup-slot` on addwait, `--accept-deadline` on heir), `current --lead
2y`, `export --seeds --epochs 0..0`; outputs with this machine's target and
manifest paths written `<TMP>` and `<DIR>`; `export`'s stdout kept as the
SHA-256 and line count of its lines (hundreds of kB each). The gain-only
rule: per run, the exit code equals the base's; stdout and stderr with
every J1 line removed (after the indent and any `shape <k>: ` prefix: a
line starting "this set may have addenda: ", "this set may have more
addenda: ", "if a scan below finds nothing in a shape: ", "When a newer
card for this set reaches you: ", "If a shape shows no funds: ", or AT11's
"seat @<i> (letter <L>): sits in …") equal the base's with the old
slot-table line read as the new one; plus five "not vacuous" lines on card
oh and AT1 first on `oh/current`'s stderr.

#### Texts (for chain_text.rs)

edit R44 (compiled; `cargo clippy --all-targets -D
warnings` and `cargo fmt --check` clean with 1.85.0): `at53(network,
helper)`, `AT54`, `addendum_check_line(network, record)`, `ROOM_HELP`
(AT19), `SLOT_TABLE_LINE`, `procedure_list_line(name, title)`,
`unknown_procedure(name)`. Each doc comment cites the spec line on
`plan/fold-j1`.

#### Rows homed here

All but the guard in `crates/mr-cli/tests/fj1_proc.rs`, written in full
(edit E105) and run: at RED all nine FAIL (measured at `53113fef` plus R);
after P all nine PASS (measured on the K+P stand-in).

| row | file | decided beyond TRACE's text |
|---|---|---|
| `fj1_proc_list` | fj1_proc.rs | the 17 lines as literals (const `LIST`), stdout exactly them, stderr empty |
| `fj1_proc_page_cosigner` / `_heir` / `fj1_proc_the_journal_page_word_for_word` | fj1_proc.rs | the expected page is extracted from the spec by the test's own reader (`spec_page`, the generator's rule written again in Rust, with P-Q1's quoting), 3 / 2 / 4 paragraphs; stdout is `title\n\nbody\n` exactly |
| `fj1_proc_unknown_name_usage` | fj1_proc.rs | stderr exactly `mr: no procedure page is named "nothing": run `mr procedure` for the list\n`, stdout empty; the two-name run: stderr starts `error: unexpected argument` |
| `fj1_proc_help_appends_pages` | fj1_proc.rs | each listed page, as `mr procedure <name>` prints it (trimmed), occurs in `mr --help` after "Commands:", in list order, each after an empty line; the help (trimmed) ends with the three fold J pages joined by an empty line |
| `fj1_procedure_verb` | fj1_proc.rs | a line of `mr --help`'s Commands block starts `procedure ` |
| `fj1_room_help_text` | fj1_proc.rs | for `create` and `upgrade`, `--help` and `-h`: stdout with whitespace runs squeezed holds AT19 exactly once; no "fold J" |
| `fj1_create_slot_table_line` | fj1_proc.rs | N's command written inline (a first card: no fixture needed); two lines end with the new line (K = 2: one table per shape), none with the old |
| `fj1_first_card_outputs_gain_only_j1_lines` | fj1_guard.rs | as P.7; home P (it needs every J1 line) |
| `fj1_first_card_bytes_unchanged` (home W) | fj1_guard.rs | each of the eleven guard cards made at HEAD has the base's strings, set id, digest and display ids; `fold_i_identity.json`'s SHA-256 equals the base's (the codec row `fi_card_identity_matches_independent_script` rebuilds those cards with the build) |

#### The step's edit blocks

E101-E103 (`m15_offline.rs` visibility), E104-E106 (new files
`fj1_guard.rs`, `fj1_proc.rs`, `scripts/fold-j1-repin-check.py`; `touch`
each first), E111
(TRACE r5 I-4), E112 (TRACE new row), K1-K4, P1-P15 follow. `all.rs`
needs `#[path = "fj1_guard.rs"] mod fj1_guard;` and `#[path =
"fj1_proc.rs"] mod fj1_proc;` in alphabetical place (rustfmt sorts the
list: right after `fi_final`), which the lead's all.rs edit carries. The
four `touch`es: `crates/mr-cli/tests/fj1_guard.rs`,
`crates/mr-cli/tests/fj1_proc.rs`, `scripts/fold-j1-repin-check.py` (step
R), `crates/mr-cli/src/procedure.rs` (step P, before `--step P`).

#### Stop questions

This step's questions are in §3.2 (Q13).


#### Decisions (within the spec)

- **K-D1.** AT53 in the kit notes prints `--seeds "THEIR_SEEDS"` (spec §7
  *Input and output*, quoted above; the GREEN row
  `jf3_mk_printed_seed_placeholders_are_quoted` pins every `--seeds`
  placeholder `create` prints double-quoted). The helper form has no
  `--seeds`.
- **P-D1.** AT53's line form "seat @<i> (letter <L>): origin path" prints
  as written, angle brackets included: `mr` cannot fill one <i> for "each of
  your seats" of a card that does not exist yet; the build's precedent is
  `error.rs:240`'s "(this kit's 'seat @<i> (letter <L>): origin path'
  line)", printed so today.
- **P-D2.** The two `#[ignore]`d help tests are extended (P13 in
  `fi10_pointer.rs`, P14 in `fh_items.rs`) to "the thirteenth section,
  then the three fold J pages, end the help" and stay ignored with their
  J3 reason; J1 needs no J3 item: its own non-ignored row
  `fj1_proc_help_appends_pages` checks the pages against `mr procedure`, and
  `fj1_proc_page_*` against §5d. The J3 build's un-ignore (FOLLOWUPS
  `mr-fold-j3-build`, "Un-ignore") then checks them whole.
- **P-D3.** The pages keep §5d's own line breaks ("wrapped as the §5c
  sections are": those keep their source's breaks; the script has no width
  rule).

#### Author choices

- P-C1: the generator is a new mode `--fold-j SPEC FILE` of
  `fold-i-clean-procedures.py`; the generated file is
  `crates/mr-codec/src/fold_j_pages.in`.
- P-C2: `procedure_pages()` and `page_name()` live in `mr_codec::error`
  beside `ROOT_PROCEDURES`.
- P-C3: `--room`'s help is a `help = ROOM_HELP` attribute (one text for both
  verbs; the doc comment becomes a `//` comment).
- P-C4: the guard rows' card and run set (P.7), the `<TMP>`/`<DIR>`
  normalisation, `export`'s stdout kept as a hash; the capture is an
  `#[ignore]`d test run once with `FJ1_CAPTURE=1`; files
  `crates/mr-cli/tests/fj1_base/cards.json` and `runs.json`.
- P-C5: `scripts/fold-j1-repin-check.py` (snapshot files only; `.rs`
  re-pins listed for review).
- P-C6: `fj1_create_slot_table_line` writes N's command inline.

#### Re-graded deferred minors (texts this section touches)

- r6 M-1 (the record clause gives no pointer to the sheet's origin-path
  line): closed by D1's fix text, which adds the pointer.
- r6 N-1 (the helper's AT53 keeps the record clause): unchanged, Nit (a
  helper has no seat, so the clause yields nothing; the run works).
- r5 N-2 (the page's "keep the older card too" vs the note's "keep this
  card too"): the generator copies §5d, so both differ as §5d does; Nit.
- r2 N-2 (`--seeds "KIT_SEEDS"` quoting a several-value placeholder): AT53
  now prints `--seeds "THEIR_SEEDS"` the same way (K-D1); the gloss says
  "each … in one quoted value", so a user who replaces the quoted
  placeholder by several quoted values runs it; stays Nit.
- r4 M-9: re-graded Important (plan review r1 s9-10 I-7). §4's order of
  a move step (4) keeps the old set's card in every kit, so AT53's "every
  card in this kit as `--card`" includes a card the run refuses as not
  linked (an `upgrade` kit's md1 likewise). Filed as spec must-decide
  `mr-fold-j1-at53-other-set-card` (FOLLOWUPS, status `open`, owning
  phase: the next J1 spec round, as AT81 was; owner ruling 2026-10-15);
  J1 builds AT53 as written.
- X2C M-1 (the own-seat note in AP's kits): not touched; Minor.

#### Gate (what was run, for both steps)

In a throwaway worktree from `53113fef` (removed after):

- `scripts/plan-edits.py` on this section's blocks, in order `--step R`
  (after `touch` of the three new files), `--step K`, `--step P` (after
  `touch crates/mr-cli/src/procedure.rs`): `applied 6 edit(s) of step R to
  4 file(s)`, `applied 4 edit(s) of step K to 1 file(s)`, `applied 15
  edit(s) of step P to 11 file(s)`; each resulting file byte-equal to the
  hand-built worktree's. E111 and E112 applied to the TRACE of branch
  `plan/fold-j1` (`applied 2 edit(s) of step R to 1 file(s)`), and then
  `python3 scripts/trace-quote-check.py`: `4043 rows with a Quote column:
  3422 quote spec text, …; 0 new, 199 allowlisted; 0 stale allowlist
  entries; 0 unparsed`.
- With `texts-KP.rs` as `crates/mr-codec/src/chain_text.rs` (`pub mod
  chain_text;` in lib.rs) and `fold_j_pages.in` generated from the
  `plan/fold-j1` spec: `cargo clippy --locked --all-targets -- -D warnings`
  clean, `cargo fmt --check` clean (1.85.0, clippy 0.1.85).
- The full suite (`cargo nextest run --locked --no-fail-fast`) on the
  stand-in (K for first cards via a hand-written AT1 in `run_numbered`, all
  of P, the re-pins): `3747 tests run: 3745 passed, 2 failed, 34 skipped`,
  the two being `fj1_first_card_outputs_gain_only_j1_lines` (its "not
  vacuous" check wants step V's AT1 on `decode`) and
  `fj1_create_slot_table_line` before its count fix (now 2, PASS). Before
  the re-pins: 14 failed, all listed in P.6 (plus
  `jf3_mk_printed_seed_placeholders_are_quoted` and
  `m13a_create_sibling_letter_reuse_warn`/`m13a_create_kitnote_placement_creator_lines`,
  which led to K-D1 and K-C1; GREEN after them).
- `fj1_kit_upgrade_room_lines` (as written above, with a local
  `kit_notes`): PASS on the stand-in.
- The base capture on `53113fef` + R: `capture exit 0`, `runs.json` 674,594
  bytes, `cards.json` 3,373 bytes, 77 runs all exit 0; then the guard rows
  at base: bytes PASS, outputs FAIL (not vacuous: no AT1 on `oh/decode`);
  the same base files under the stand-in: bytes PASS and every run's
  J1-filtered output equal (FAIL only at the "not vacuous" AT1-on-decode
  line, step V's).
- `fold-j1-repin-check.py 53113fef` after the re-pins: `repin-check: OK`
  (12 snapshot files, each `AT1/AT2 +1, AT53 +1, AT54 +1, slot +1`); with
  a junk line added, and with a block-table line altered: `repin-check:
  FAIL`.
- The `--fold-j` generator: exit 0, three pages; the 13-section `--rust`
  output byte-equal to `root_procedures.in`.

#### Not covered (step P)

- `fi_help_prints_the_thirteen_procedures_word_for_word` and
  `fh_1_help_prints_the_procedure_word_for_word` were compiled, not run:
  they are ignored (J3's spec text), so their new assertion is first
  checked by the J3 build's un-ignore.
- CI never runs the mk tool; the guard rows need none.
- The guard's outputs were captured on this machine; a CI runner's paths
  differ only in the normalised `<TMP>`/`<DIR>`; a CI-only output
  difference (none known) would fail the outputs row there.

#### The edits of step 10 (letter P)

#### Edit P1: `crates/mr-cli/src/create.rs` (replace)

````rust
    /// its table flags.
    #[arg(long, value_name = "file", conflicts_with_all = ["template", "template_preset", "slots", "preset", "epochs", "delta_blocks", "delta_seconds", "anchor_height", "anchor_time", "own_wallet"])]
    pub shapes: Option<PathBuf>,
    /// The slots reserved for later shapes (fold J): `create`'s default 16,
    /// `upgrade`'s 0.
    #[arg(long, value_name = "n")]
    pub room: Option<u16>,
````

````rust
    /// its table flags.
    #[arg(long, value_name = "file", conflicts_with_all = ["template", "template_preset", "slots", "preset", "epochs", "delta_blocks", "delta_seconds", "anchor_height", "anchor_time", "own_wallet"])]
    pub shapes: Option<PathBuf>,
    // The slots kept for later shapes: AT19 (spec §7 `create`), its text
    // `mr_codec::chain_text::ROOM_HELP`, in both forms of help.
    #[arg(long, value_name = "n", help = mr_codec::chain_text::ROOM_HELP)]
    pub room: Option<u16>,
````

#### Edit P2: `crates/mr-cli/src/create.rs` (replace)

````rust
            )));
        }
    }
    // Spec §3 *Shapes* (plan D8): `create` reserves room for fold J, 16
    // slots by default; `upgrade` none. Members at e ≥ 1 sit at
    // c = 2·(S_total·e + s), S_total = S + room.
    let room = a.room.unwrap_or(if up.is_none() {
        mr_codec::layout::CREATE_ROOM
````

````rust
            )));
        }
    }
    // Spec §3 *Shapes* (plan D8): `create` reserves room for later shapes,
    // spec §5d, 16 slots by default; `upgrade` none. Members at e ≥ 1 sit at
    // c = 2·(S_total·e + s), S_total = S + room.
    let room = a.room.unwrap_or(if up.is_none() {
        mr_codec::layout::CREATE_ROOM
````

#### Edit P3: `crates/mr-cli/src/upgrade.rs` (replace)

````rust
    /// The md1 card: its string, or each string of its chunk set.
    #[arg(required = true, num_args = 1.., value_name = "md1 card", value_parser = crate::common::Md1String)]
    pub md1: Vec<String>,
    /// The slots reserved for later shapes (fold J); default 0.
    #[arg(long, value_name = "n")]
    pub room: Option<u16>,
    /// Admit a delta that no slot uses (anchor-only epochs).
    #[arg(long)]
````

````rust
    /// The md1 card: its string, or each string of its chunk set.
    #[arg(required = true, num_args = 1.., value_name = "md1 card", value_parser = crate::common::Md1String)]
    pub md1: Vec<String>,
    // The slots kept for later shapes: AT19 (spec §7 `create`), its text
    // `mr_codec::chain_text::ROOM_HELP`, in both forms of help.
    #[arg(long, value_name = "n", help = mr_codec::chain_text::ROOM_HELP)]
    pub room: Option<u16>,
    /// Admit a delta that no slot uses (anchor-only epochs).
    #[arg(long)]
````

#### Edit P4: `crates/mr-cli/src/create/policy.rs` (replace)

````rust
    for s in 0..ev.slot_count() {
        out.extend(describe::slot_lines(ev, s, marks));
    }
    out.push(
        "the slot table can never change for this set: a new slot needs a new set on new origin paths (new mk1 plates and a new card, §4, §5)"
            .to_owned(),
    );
    out
}

````

````rust
    for s in 0..ev.slot_count() {
        out.extend(describe::slot_lines(ev, s, marks));
    }
    // Spec §5a (fold J, slice J1, Build impact (16)).
    out.push(mr_codec::chain_text::SLOT_TABLE_LINE.to_owned());
    out
}

````

#### Edit P5: `crates/mr-cli/src/main.rs` (replace)

````rust
mod member;
mod noecho;
mod out;
mod repair;
mod root;
mod seat;
````

````rust
mod member;
mod noecho;
mod out;
mod procedure;
mod repair;
mod root;
mod seat;
````

#### Edit P6: `crates/mr-cli/src/main.rs` (replace)

````rust
    Root(root::RootArgs),
    /// Re-find a root's children, on the offline computer.
    Child(child::ChildArgs),
    /// Write the test-vector corpus (developer verb).
    #[command(hide = true)]
    Vectors {
````

````rust
    Root(root::RootArgs),
    /// Re-find a root's children, on the offline computer.
    Child(child::ChildArgs),
    /// Print one procedure page by its name, or the list of pages.
    Procedure(procedure::ProcedureArgs),
    /// Write the test-vector corpus (developer verb).
    #[command(hide = true)]
    Vectors {
````

#### Edit P7: `crates/mr-cli/src/main.rs` (replace)

````rust
        Command::Export(a) => export::run(&a, cli.network, r),
        Command::Root(a) => root::run(&a, cli.network, r),
        Command::Child(a) => child::run(&a, cli.network, r),
    }
}

````

````rust
        Command::Export(a) => export::run(&a, cli.network, r),
        Command::Root(a) => root::run(&a, cli.network, r),
        Command::Child(a) => child::run(&a, cli.network, r),
        Command::Procedure(a) => procedure::run(&a, r),
    }
}

````

#### Edit P8: `crates/mr-codec/src/error.rs` (replace)

````rust
/// creator's kit notes print section 9, "Recovery without mr", from here.
pub const ROOT_PROCEDURES: [(&str, &str); 13] = include!("root_procedures.in");

/// What `mr --help` prints after its list of verbs (spec §5c): fold H's
/// [`SEAT_KEY_PROCEDURE`], a blank line, then the thirteen sections, each its
/// name, a blank line, its body, the sections separated by a blank line.
pub fn help_procedures() -> String {
    let mut t = SEAT_KEY_PROCEDURE.trim_end().to_owned();
    for (name, body) in ROOT_PROCEDURES {
        t.push_str("\n\n");
        t.push_str(name);
        t.push_str("\n\n");
````

````rust
/// creator's kit notes print section 9, "Recovery without mr", from here.
pub const ROOT_PROCEDURES: [(&str, &str); 13] = include!("root_procedures.in");

/// The fold J pages (spec §5d *Kit notes and pages*): "For a co-signer",
/// "For an heir" and "The journal", `(title, body)`. Generated from the
/// spec's §5d by `scripts/fold-i-clean-procedures.py --fold-j`; `mr --help`
/// prints them after the thirteen sections ([`help_procedures`]) and
/// `mr procedure` lists them last ([`procedure_pages`]).
pub const FOLD_J_PAGES: [(&str, &str); 3] = include!("fold_j_pages.in");

/// Every page `mr procedure` lists and `mr --help` prints after its list of
/// verbs, `(title, body)`, in their order (spec §5d *Kit notes and pages*):
/// [`SEAT_KEY_PROCEDURE`] (its first line the title, then an empty line,
/// then its body), the thirteen [`ROOT_PROCEDURES`], then [`FOLD_J_PAGES`].
pub fn procedure_pages() -> Vec<(&'static str, &'static str)> {
    let (title, body) = SEAT_KEY_PROCEDURE
        .split_once("\n\n")
        .unwrap_or((SEAT_KEY_PROCEDURE, ""));
    let mut v = vec![(title, body.trim_end())];
    v.extend(ROOT_PROCEDURES);
    v.extend(FOLD_J_PAGES);
    v
}

/// A page's name (spec §5d *Kit notes and pages*): its title in lower case,
/// each run of characters other than a-z and 0-9 replaced by one "-", with
/// no "-" at either end ("If a seat's key is in doubt" is
/// `if-a-seat-s-key-is-in-doubt`).
pub fn page_name(title: &str) -> String {
    let mut out = String::new();
    let mut dash = false;
    for c in title.to_lowercase().chars() {
        if c.is_ascii_lowercase() || c.is_ascii_digit() {
            if dash && !out.is_empty() {
                out.push('-');
            }
            dash = false;
            out.push(c);
        } else {
            dash = true;
        }
    }
    out
}

/// What `mr --help` prints after its list of verbs (spec §5c, §5d): fold H's
/// [`SEAT_KEY_PROCEDURE`], a blank line, then the thirteen sections and the
/// three [`FOLD_J_PAGES`], each its name, a blank line, its body, the
/// sections separated by a blank line.
pub fn help_procedures() -> String {
    let mut t = SEAT_KEY_PROCEDURE.trim_end().to_owned();
    for (name, body) in ROOT_PROCEDURES.into_iter().chain(FOLD_J_PAGES) {
        t.push_str("\n\n");
        t.push_str(name);
        t.push_str("\n\n");
````

#### Edit P9: `scripts/fold-i-clean-procedures.py` (replace)

````python
  expression (crates/mr-codec/src/root_procedures.in, `include!`d by
  `mr_codec::error::ROOT_PROCEDURES`) from the cleaned text, so the held
  constant and the spec copy are one text.
"""
import re
import sys
````

````python
  expression (crates/mr-codec/src/root_procedures.in, `include!`d by
  `mr_codec::error::ROOT_PROCEDURES`) from the cleaned text, so the held
  constant and the spec copy are one text.

Fold J pages (spec §5d *Kit notes and pages*; plan
`design/PLAN_build_fold-j1.md` step P):

  fold-i-clean-procedures.py --fold-j SPEC FILE

reads the pages "For a co-signer", "For an heir" and "The journal" from
SPEC's §5d (from the line "### 5d." to the line before "### 5e."): each
page is the bullet "- **<title>** (…), body:" and its quoted paragraphs,
each a run of lines from one whose text (indent removed) starts with `"`
to one whose text ends with an unescaped `"`; a paragraph keeps the
spec's own line breaks (as the §5c sections keep their source's), with
its two-space indent and its two outer quote marks removed and every
`\"` read as `"`. A page's body is its paragraphs, separated by one empty
line, with `--seeds THEIR_SEEDS` printed `--seeds "THEIR_SEEDS"` (spec §7
*Input and output*: a printed `--seeds` placeholder for seed words is
double-quoted). It writes the three (title, body) pairs to FILE as a Rust array
expression (crates/mr-codec/src/fold_j_pages.in, `include!`d by
`mr_codec::error::FOLD_J_PAGES`) and prints each page (its title, an
empty line, its body; pages separated by an empty line) on stdout. A
page that is missing, has no paragraph, or holds `"####` is an error
(exit 1).
"""
import re
import sys
````

#### Edit P10: `scripts/fold-i-clean-procedures.py` (replace)

````python
DOC = "design/PROCEDURES_refugium_root_mode.md"


def main(argv):
    path, rep, check, rust = DOC, None, False, None
    a = list(argv[1:])
    while a:
````

````python
DOC = "design/PROCEDURES_refugium_root_mode.md"


FOLD_J_PAGES = ["For a co-signer", "For an heir", "The journal"]


def fold_j(spec, out):
    """The fold J pages of SPEC's §5d, written to OUT (see the module doc)."""
    lines = open(spec, encoding="utf-8").read().split("\n")
    s = next(i for i, l in enumerate(lines) if l.startswith("### 5d. "))
    e = next(i for i, l in enumerate(lines) if l.startswith("### 5e. "))
    sec = lines[s:e]
    pairs, shown = [], []
    for title in FOLD_J_PAGES:
        head = f"- **{title}** ("
        at = [i for i, l in enumerate(sec) if l.startswith(head) and l.endswith("body:")]
        if len(at) != 1:
            sys.stderr.write(f"fold-j: page {title!r}: {len(at)} heading lines\n")
            return 1
        paras, cur, i = [], None, at[0] + 1
        while i < len(sec):
            t = sec[i].strip()
            if cur is None:
                if not t.startswith('"'):
                    break
                cur = [t[1:]]
            else:
                cur.append(t)
            last = cur[-1]
            if last.endswith('"') and not last.endswith('\\"'):
                cur[-1] = last[:-1]
                paras.append("\n".join(x.replace('\\"', '"') for x in cur))
                cur = None
            i += 1
        if cur is not None or not paras:
            sys.stderr.write(f"fold-j: page {title!r}: no closed paragraph\n")
            return 1
        # Spec §7 *Input and output* (E53 M-k): a printed `--seeds`
        # placeholder for seed words is double-quoted.
        body = "\n\n".join(paras).replace("--seeds THEIR_SEEDS", '--seeds "THEIR_SEEDS"')
        if '"####' in body:
            sys.stderr.write(f"fold-j: page {title!r} holds \"####\n")
            return 1
        pairs.append(f'    ("{title}", r####"{body}"####),\n')
        shown.append(f"{title}\n\n{body}")
    open(out, "w", encoding="utf-8").write(
        "// Generated by scripts/fold-i-clean-procedures.py --fold-j; do not edit.\n[\n"
        + "".join(pairs) + "]\n")
    sys.stdout.write("\n\n".join(shown) + "\n")
    return 0


def main(argv):
    if len(argv) == 4 and argv[1] == "--fold-j":
        return fold_j(argv[2], argv[3])
    path, rep, check, rust = DOC, None, False, None
    a = list(argv[1:])
    while a:
````

#### Edit P11: `crates/mr-cli/tests/m13a_create_guard.rs` (replace)

````rust
fn m13a_create_print_table_fixed() {
    let o = oh().run();
    ok(&o);
    has(
        &o,
        "the slot table can never change for this set: a new slot needs a new set on new origin paths",
    );
}

````

````rust
fn m13a_create_print_table_fixed() {
    let o = oh().run();
    ok(&o);
    // Spec §5a (fold J, slice J1, Build impact (16)): the line J1 rewords.
    has(
        &o,
        "the slot table can never change for this set: a new slot needs a new shape, on an addendum card while the set has room, or a room successor or a new set on new origin paths (new mk1 plates and a new card, §4, §5d)",
    );
}

````

#### Edit P12: `crates/mr-cli/tests/m12_fold_e45.rs` (replace)

````rust
        ),
        // Fold I (spec §7 `mr root`): a flip count other than 237, read
        // from stdin ("usage, \"coins: give exactly 237 flips …\"").
        ("root.rs", "coins: {}"),
        ("seat.rs", "--seed-language {n}=…: no --seeds given"),
        ("seat.rs", "--accept-seed-language {n}: no --seeds given"),
````

````rust
        ),
        // Fold I (spec §7 `mr root`): a flip count other than 237, read
        // from stdin ("usage, \"coins: give exactly 237 flips …\"").
        // Fold J, slice J1 (spec §7 `mr procedure`): an unknown page name,
        // `mr_codec::chain_text::unknown_procedure`, built outside the call.
        ("procedure.rs", ""),
        ("root.rs", "coins: {}"),
        ("seat.rs", "--seed-language {n}=…: no --seeds given"),
        ("seat.rs", "--accept-seed-language {n}: no --seeds given"),
````

#### Edit P13: `crates/mr-cli/tests/fi10_pointer.rs` (replace)

````rust
        help.contains(&format!("{fold_h}\n\n{thirteen}")),
        "fold H's procedure, a blank line, then the thirteen sections word for word:\n{help}"
    );
    assert!(
        help.trim_end().ends_with(thirteen.trim_end()),
        "the thirteenth section ends the help:\n{help}"
    );
    // The held constant is the same text, section by section.
    for (i, (name, body)) in mr_codec::error::ROOT_PROCEDURES.iter().enumerate() {
````

````rust
        help.contains(&format!("{fold_h}\n\n{thirteen}")),
        "fold H's procedure, a blank line, then the thirteen sections word for word:\n{help}"
    );
    // Fold J, slice J1 (spec §5d *Kit notes and pages*): the three fold J
    // pages follow the thirteenth section and end the help.
    let fold_j: Vec<String> = mr_codec::error::FOLD_J_PAGES
        .iter()
        .map(|(t, b)| format!("{t}\n\n{b}"))
        .collect();
    assert!(
        help.trim_end().ends_with(&format!(
            "{}\n\n{}",
            thirteen.trim_end(),
            fold_j.join("\n\n")
        )),
        "the thirteenth section, then the three fold J pages, end the help:\n{help}"
    );
    // The held constant is the same text, section by section.
    for (i, (name, body)) in mr_codec::error::ROOT_PROCEDURES.iter().enumerate() {
````

#### Edit P14: `crates/mr-cli/tests/fh_items.rs` (replace)

````rust
    let at = help.find(&want).expect("the procedure in `mr --help`");
    let verbs = help.find("Commands:").expect("the verbs");
    assert!(verbs < at, "after the list of verbs: {help}");
    assert!(help.trim_end().ends_with(want.trim_end()), "{help}");
    // The pointer names the procedure's heading.
    assert!(POINTER.contains(&format!("\"{}\"", block[0])));
    // Fold I (FI-10, item (12)): fold H's block is followed immediately by
````

````rust
    let at = help.find(&want).expect("the procedure in `mr --help`");
    let verbs = help.find("Commands:").expect("the verbs");
    assert!(verbs < at, "after the list of verbs: {help}");
    // Fold J, slice J1 (spec §5d): the three fold J pages follow the
    // thirteenth section and end the help.
    let fold_j: Vec<String> = mr_codec::error::FOLD_J_PAGES
        .iter()
        .map(|(t, b)| format!("{t}\n\n{b}"))
        .collect();
    assert!(
        help.trim_end()
            .ends_with(&format!("{}\n\n{}", want.trim_end(), fold_j.join("\n\n"))),
        "{help}"
    );
    // The pointer names the procedure's heading.
    assert!(POINTER.contains(&format!("\"{}\"", block[0])));
    // Fold I (FI-10, item (12)): fold H's block is followed immediately by
````

#### Edit P15: `crates/mr-cli/src/procedure.rs` (append)

````rust
//! `mr procedure [<name>]` (spec §7 `mr procedure`, §5d *Kit notes and
//! pages*; fold J, slice J1, O30 = B): one procedure page by its name, or,
//! with no name, the list of pages, from the text `mr --help` prints after
//! its list of verbs ([`mr_codec::error::procedure_pages`]).

use crate::common::{Failure, Report};
use crate::exit_codes::SUCCESS;
use clap::Args;
use mr_codec::chain_text::{procedure_list_line, unknown_procedure};
use mr_codec::error::{page_name, procedure_pages};

/// `mr procedure`'s arguments.
#[derive(Args, Debug)]
pub struct ProcedureArgs {
    /// The page's name, as `mr procedure` lists it; none: the list.
    #[arg(value_name = "name")]
    pub name: Option<String>,
}

/// Prints the page `a.name` names (its title, an empty line, its body), or
/// the list of pages ("\<name\>: \<title\>", one line each); an unknown name is
/// a usage error, exit 2.
pub fn run(a: &ProcedureArgs, r: &mut Report) -> Result<u8, Failure> {
    let pages = procedure_pages();
    let Some(want) = a.name.as_deref() else {
        for (title, _) in &pages {
            r.line(procedure_list_line(&page_name(title), title));
        }
        return Ok(SUCCESS);
    };
    let Some((title, body)) = pages.iter().find(|(t, _)| page_name(t) == want) else {
        return Err(Failure::usage(unknown_procedure(want)));
    };
    r.line(*title);
    r.line("");
    for l in body.lines() {
        r.line(l);
    }
    Ok(SUCCESS)
}
````

#### Step 10's run

```sh
touch crates/mr-cli/src/procedure.rs
python3 scripts/plan-edits.py design/PLAN_build_fold-j1.md --step P
```

Expected: `plan-edits: applied 15 edit(s) of step P …`.
Then write this step's code (and run its commands) as its "What to build" says.
Before the run below, and again before the commit, re-pin the golden outputs this step changes by step 10's procedure P.6 (never by hand but as P.6 says). Then run:

```sh
cargo build --locked --all-targets > target/gate/P-build.log 2>&1; echo "build exit $?"
cargo fmt --check; echo "fmt exit $?"
cargo clippy --locked --all-targets -- -D warnings > target/gate/P-clippy.log 2>&1; echo "clippy exit $?"
RUSTDOCFLAGS="-D warnings" cargo doc --locked --workspace --no-deps --document-private-items --all-features > target/gate/P-rustdoc.log 2>&1; echo "rustdoc exit $?"
cargo nextest run --locked --no-fail-fast > target/gate/P.log 2>&1; echo "nextest exit $?"
grep -E '^ +Summary' target/gate/P.log
S=P; python3 - "$S" target/gate/P.log <<'PY'
import re, sys
order = "WCASHVXKP"
s, log = sys.argv[1], sys.argv[2]
t = open("design/PLAN_build_fold-j1.md").read()
t = t[t.index("\n| Row | File | Home |\n|---") + 1:]
t = t[: t.index("\n\n")]
home = dict(re.findall(r"^\| `(fj1_[a-z0-9_]+)` \| `[a-z0-9_]+\.rs` \| ([A-Z]) \|", t, re.M))
fails = set(re.sub(r".*\) ", "", l).strip() for l in open(log) if re.match(r"^ +FAIL \[", l))
fails = {f.split("::")[-1] if "::fj1_" in f else f for f in fails}
bad_old = sorted(f for f in fails if f in home and order.index(home[f]) <= order.index(s))
other = sorted(f for f in fails if f not in home)
print("rows homed at or before", s, "that fail:", bad_old or "none")
print("other failing tests:", other or "none")
print("step-ok" if not bad_old and not other else "step-FAIL")
PY
```

Expected: `build exit 0`, `fmt exit 0`, `clippy exit 0`, `rustdoc exit 0` (CI's `doc` job), `nextest exit 0`
when this step's rows are the last homed rows, else `nextest exit 100`;
the script's last line `step-ok` (every row homed at or before P
passes, every other test of the suite passes, and only rows homed later
fail). Any `step-FAIL`: fix this step's code; a failure that this step's
text does not explain: stop and ask. Then:

```sh
git add -A crates scripts design
git status --short | grep -vE '^(A|M|D)  (crates|scripts|design)/'; echo "unexpected: $?"
git commit -m "GREEN P: fold J slice J1, mr procedure, help and the guards" -m "Plan design/PLAN_build_fold-j1.md step 10. $(grep -E '^ +Summary' target/gate/P.log | sed 's/^ *//')"
```

Expected: `unexpected: 1` (nothing outside `crates/`, `scripts/` and
`design/`); one commit (add the attribution lines of your system reminder
with `-m`).

### Step 11: bookkeeping and the phase-close gate

```sh
RED=$(git rev-parse --short=8 "$(git log -1 --format=%H --grep='^RED: fold J slice J1')")
for L in W C A S H V X K P; do eval "G_$L=\$(git rev-parse --short=8 \"\$(git log -1 --format=%H --grep='^GREEN $L: fold J slice J1')\")"; done
echo "$RED $G_W $G_C $G_A $G_S $G_H $G_V $G_X $G_K $G_P"
python3 scripts/plan-edits.py design/PLAN_build_fold-j1.md --step B --subst RED=$RED --subst GW=$G_W --subst GS=$G_S --subst GH=$G_H --subst GV=$G_V --subst GX=$G_X --subst GK=$G_K --subst GP=$G_P
sed -i "s/<FJ1-RED>/$RED/; s/<FJ1-GREEN>/$G_P/" design/TRACE_mr_v0_1.md
grep -c "RED \`$RED\`, last GREEN \`$G_P\`" design/TRACE_mr_v0_1.md
```

Expected: ten 8-digit hashes on one line (a missing commit prints an
empty field: stop and ask); `plan-edits: applied 43 edit(s) of step B to
1 file(s)` (FOLLOWUPS `mr-fold-j1-build`: each line but (17) gets its
GREEN commit, and the entry's status line; (17) is closed by step 13's
edit M1); the `grep -c` prints `1`. Then record the re-pins of steps 7 to
10 (Build impact (18)) under TRACE's FJ1 count paragraph:

```sh
python3 scripts/fold-j1-repin-check.py $RED > target/gate/repin-final.txt; echo "repin exit $?"
python3 - <<'PY'
import pathlib
p = pathlib.Path("design/TRACE_mr_v0_1.md"); s = p.read_text()
lines = [l.strip() for l in pathlib.Path("target/gate/repin-final.txt").read_text().splitlines() if l.strip()]
extra = pathlib.Path("target/gate/repins.txt")
if extra.exists():
    lines += [l.strip() for l in extra.read_text().splitlines() if l.strip()]
para = "**FJ1 re-pins** (Build impact (18); `scripts/fold-j1-repin-check.py` and the hand re-pins of inline literals): " + "; ".join(lines) + "."
at = s.index("**Fold J, slice J1 build**")
end = s.index("\n", at)
p.write_text(s[: end + 1] + "\n" + para + "\n" + s[end + 1 :])
print(para)
PY
```

Expected: `repin exit 0` and the paragraph: first one item per changed
golden file and per `review (not checked here)` file (the script prints
them first), then `repin-check: OK` (its last line), then the lines of
`target/gate/repins.txt`, if any (plan review r1 s11-13 I-2).

The phase-close gate (the repo `CLAUDE.md` "Process gates"), each run once,
captured:

```sh
export MR_REQUIRE_TOOLS=1
cargo nextest run --locked > target/gate/nextest.log 2>&1; echo "nextest exit $?"
cargo test --locked --doc > target/gate/doc.log 2>&1; echo "doc exit $?"
cargo fmt --check > target/gate/fmt.log 2>&1; echo "fmt exit $?"
cargo clippy --locked --all-targets -- -D warnings > target/gate/clippy.log 2>&1; echo "clippy exit $?"
RUSTDOCFLAGS="-D warnings" cargo doc --locked --workspace --no-deps --document-private-items --all-features > target/gate/rustdoc.log 2>&1; echo "rustdoc exit $?"
bash ci/repro/vendor-freshness.sh > target/gate/vendor.log 2>&1; echo "vendor exit $?"
python3 scripts/trace-quote-check.py > target/gate/trace.log 2>&1; echo "trace exit $?"
python3 scripts/test_trace_quote_check.py > target/gate/trace-tests.log 2>&1; echo "trace-tests exit $?"
python3 scripts/fold-j1-identity.py --check > target/gate/identity.log 2>&1; echo "identity exit $?"
python3 scripts/fold-i-identity.py --check > target/gate/identity-i.log 2>&1; echo "identity-i exit $?"
S=P; python3 - "$S" > target/gate/filters.txt <<'PY'
import re, sys
order = "WCASHVXKP"
s = sys.argv[1]
t = open("design/PLAN_build_fold-j1.md").read()
t = t[t.index("\n| Row | File | Home |\n|---") + 1:]
t = t[: t.index("\n\n")]
rows = re.findall(r"^\| `(fj1_[a-z0-9_]+)` \| `[a-z0-9_]+\.rs` \| ([A-Z]) \|", t, re.M)
own = [r for r, h in rows if h == s]
upto = [r for r, h in rows if order.index(h) <= order.index(s)]
f = lambda rs: "test(/(^|::)(" + "|".join(rs) + ")$/)"
print(len(own), len(upto))
print(f(own))
print(f(upto))
PY
head -1 target/gate/filters.txt
cargo nextest run --locked -E "$(sed -n 3p target/gate/filters.txt)" > target/gate/rows.log 2>&1; echo "rows exit $?"
bash scripts/regtest-spend/run.sh /nix/store/h014588m81wq2q1pw5s81b8hv610ziy3-bitcoind-31.1/bin > target/gate/regtest.log 2>&1; echo "regtest exit $?"
grep -E '^ +Summary' target/gate/nextest.log target/gate/rows.log target/gate/regtest.log
grep -E '^test result' target/gate/doc.log
tail -1 target/gate/vendor.log; cat target/gate/trace.log target/gate/identity.log target/gate/identity-i.log; tail -1 target/gate/trace-tests.log
grep -cE '^\| §[0-9a-z ]+.*\| FJ1 \| fj1_[a-z0-9_]+ \|' design/TRACE_mr_v0_1.md
```

| Run | Expected |
|---|---|
| nextest | exit 0, `N tests run: N passed, S skipped` with N = N0 + 194 (the J1 rows; no other test is added or removed) and S = S0 + 1 (the `#[ignore]`d capture test `fj1_capture_base`; the two J3-owed help tests stay skipped, as in S0) |
| doc | exit 0, every `test result: ok` |
| fmt, clippy | exit 0 |
| rustdoc (CI's `doc` job: `RUSTDOCFLAGS="-D warnings"`, `--document-private-items --all-features`) | exit 0 |
| vendor-freshness | exit 0, `vendor-freshness: OK -- vendor/ satisfies Cargo.lock and both git sources are grounded.` |
| trace quote check | exit 0, `0 new`, `0 stale allowlist entries` |
| its tests | exit 0, `OK` |
| identity scripts | exit 0, `fold-j1-identity: crates/mr-codec/tests/vectors/fold_j1_identity.json matches (6 cards)` and fold I's `matches (7 cards)` |
| the J1 rows | `head -1` prints `10 194` (P's own rows, then every row; §4.2's script, so each row is run by its exact name, never by the `fj1_` prefix: a misnamed or missing row shortens the count; plan review r1 s11-13 I-4); exit 0, `194 tests run: 194 passed, <n> skipped` (nextest counts the filtered-out tests as skipped); TRACE holds 194 FJ1 rows (`194`), a match |
| regtest (Core rows) | exit 0, every row passed, first line `== Bitcoin Core daemon version v31.1.0` |

The regtest step needs Core v26 or later; `/usr/local/bin/bitcoind` on
13764k is Core 25 (papercut 2026-10-07): use the nix path above; if it is
gone, do not claim the step, say so in the PR, and stop and ask. Any other
count or exit: stop and ask.

Before the commit block, write `target/gate/close-msg.txt` (the text
below, its placeholders filled from the logs, your attribution lines last)
with your file-editing tool (plan review r1 s11-13 I-5: the block reads
it). Then run:

```sh
test -s target/gate/close-msg.txt && echo close-msg-written
git add design/FOLLOWUPS.md design/TRACE_mr_v0_1.md
git status --short
git commit -F target/gate/close-msg.txt && git push -u origin build/fold-j1 && echo close-pushed
```

Expected: `close-msg-written`; exactly those two files staged; the commit
and `close-pushed`. `target/gate/close-msg.txt` reads (the lines pasted
from the logs; the trailers your session's):

```text
fold J slice J1: bookkeeping and phase-close gate

Plan design/PLAN_build_fold-j1.md, edits B1-B43: FOLLOWUPS
mr-fold-j1-build (1)-(37) but (17), O-2, r4 I-2, r4 I-3, r4 I-4, r5 I-4
and X2R O-4 resolved by their GREEN commits (RED <RED>); TRACE count
paragraph hashes and the FJ1 re-pins paragraph.

Phase-close gate (toolchain 1.85.0, clippy 0.1.85, MR_REQUIRE_TOOLS=1):
nextest: <Summary line>
doc: <test result lines>
fmt: clean; clippy -D warnings: clean; rustdoc -D warnings: clean
vendor-freshness: <its last line>
trace-quote-check: <its line>; its tests: OK
identity scripts: <the two lines>
J1 rows by name: <Summary line> (TRACE: 194 FJ1 rows)
regtest (Core v31.1.0): <Summary line>
```

#### The edits of step 11 (letter B)

#### Edit B1: `design/FOLLOWUPS.md` (replace)

````text
  - **(1)** mr-codec `header.rs` and `error.rs`: the link fields (`Header::link`, `CardLink`), shape 0's mapping and m on an addendum, canonical rules 1, 2, 4, 5 and 9, the eight decode texts, the floor flag alone reserved, the `header.rs:436` comment; rows `fj1_hdr_*`, `fj1_id_*`, `fj1_first_card_bytes_unchanged`, and `scripts/fold-j1-identity.py`: `owed-to-build`.
````

````text
  - **(1)** mr-codec `header.rs` and `error.rs`: the link fields (`Header::link`, `CardLink`), shape 0's mapping and m on an addendum, canonical rules 1, 2, 4, 5 and 9, the eight decode texts, the floor flag alone reserved, the `header.rs:436` comment; rows `fj1_hdr_*`, `fj1_id_*`, `fj1_first_card_bytes_unchanged`, and `scripts/fold-j1-identity.py`: `resolved <GW>` (GREEN W of the J1 build, RED <RED>).
````

#### Edit B2: `design/FOLLOWUPS.md` (replace)

````text
  - **(2)** mr-codec `chain.rs` (`Chain::read`, `Chain::warnings`): links, groups, live and retired, AT7 and a forked chain's reading (each live chain, J1 Q7), AT74, the chain-wide checks, the chain's room, the next free slot; rows `fj1_chain_*`: `owed-to-build`.
````

````text
  - **(2)** mr-codec `chain.rs` (`Chain::read`, `Chain::warnings`): links, groups, live and retired, AT7 and a forked chain's reading (each live chain, J1 Q7), AT74, the chain-wide checks, the chain's room, the next free slot; rows `fj1_chain_*`: `resolved <GX>` (GREEN X of the J1 build, RED <RED>).
````

#### Edit B3: `design/FOLLOWUPS.md` (replace)

````text
  - **(3)** (review r3 Q1 consensus, AT10's seat and trigger) mr-codec: the stub check across a chain and AT10, which fires only without the addendum's parent card among the cards given and names the lowest card seat whose plate fails the stub check, in one line, whatever the order of `--keys`; rows `fj1_stub_*` (with `fj1_stub_at10_then_runs` and `fj1_stub_at10_card_not_parent`): `owed-to-build`.
````

````text
  - **(3)** (review r3 Q1 consensus, AT10's seat and trigger) mr-codec: the stub check across a chain and AT10, which fires only without the addendum's parent card among the cards given and names the lowest card seat whose plate fails the stub check, in one line, whatever the order of `--keys`; rows `fj1_stub_*` (with `fj1_stub_at10_then_runs` and `fj1_stub_at10_card_not_parent`): `resolved <GX>` (GREEN X of the J1 build, RED <RED>).
````

#### Edit B4: `design/FOLLOWUPS.md` (replace)

````text
  - **(4)** mr-cli `--card` on `decode`, `verify`, `member`, `address`, `current` and `child --check` (`common.rs` `ChainArgs`), AT1 and AT2, AT6, each verb's refuse-or-warn policy; rows `fj1_read_*`, `fj1_child_*`: `owed-to-build`.
````

````text
  - **(4)** mr-cli `--card` on `decode`, `verify`, `member`, `address`, `current` and `child --check` (`common.rs` `ChainArgs`), AT1 and AT2, AT6, each verb's refuse-or-warn policy; rows `fj1_read_*`, `fj1_child_*`: `resolved <GV>` (GREEN V of the J1 build, RED <RED>).
````

#### Edit B5: `design/FOLLOWUPS.md` (replace)

````text
  - **(5)** mr-cli `member` and `address` `--kits-updated` (AT3, its usage text, the `--for-spend` conflict); rows `fj1_gate_*`: `owed-to-build`.
````

````text
  - **(5)** mr-cli `member` and `address` `--kits-updated` (AT3, its usage text, the `--for-spend` conflict); rows `fj1_gate_*`: `resolved <GX>` (GREEN X of the J1 build, RED <RED>).
````

#### Edit B6: `design/FOLLOWUPS.md` (replace)

````text
  - **(6)** mr-cli `decode`: the link line, AT8 and AT9; rows `fj1_decode_*`: `owed-to-build`.
````

````text
  - **(6)** mr-cli `decode`: the link line, AT8 and AT9; rows `fj1_decode_*`: `resolved <GV>` (GREEN V of the J1 build, RED <RED>).
````

#### Edit B7: `design/FOLLOWUPS.md` (replace)

````text
  - **(7)** mr-cli `verify`: AT11, AT12 and seating in a chain run; rows `fj1_verify_*`: `owed-to-build`.
````

````text
  - **(7)** mr-cli `verify`: AT11, AT12 and seating in a chain run; rows `fj1_verify_*`: `resolved <GX>` (GREEN X of the J1 build, RED <RED>).
````

#### Edit B8: `design/FOLLOWUPS.md` (replace)

````text
  - **(8)** mr-cli `export`: the live, retired (with its forked-chain "replaced by <list>" form) and carried-shape lines, AT13, AT75, and the comments at `export.rs:751` and `network.rs:136` reworded ("imports, inactive, to watch"); rows `fj1_export_*`: `owed-to-build`.
````

````text
  - **(8)** mr-cli `export`: the live, retired (with its forked-chain "replaced by <list>" form) and carried-shape lines, AT13, AT75, and the comments at `export.rs:751` and `network.rs:136` reworded ("imports, inactive, to watch"); rows `fj1_export_*`: `resolved <GX>` (GREEN X of the J1 build, RED <RED>).
````

#### Edit B9: `design/FOLLOWUPS.md` (replace)

````text
  - **(9)** mr-cli `current`: the later-card line; row `fj1_current_later_card_line`: `owed-to-build`.
````

````text
  - **(9)** mr-cli `current`: the later-card line; row `fj1_current_later_card_line`: `resolved <GV>` (GREEN V of the J1 build, RED <RED>).
````

#### Edit B10: `design/FOLLOWUPS.md` (replace)

````text
  - **(10)** mr-cli `create --addendum-to`, `--card`, `--no-other-addenda` (`create/chainrun.rs`), with the J1 Q1 and Q5 rulings (the refusals of *What J1's `create` refuses until J2*, the Fingerprints TLV after a card without it, the no-letter text of *Fresh letters*, *An addendum's horizon and S_total*): rows `fj1_add_*`, `fj1_later_card_*`: `owed-to-build`.
````

````text
  - **(10)** mr-cli `create --addendum-to`, `--card`, `--no-other-addenda` (`create/chainrun.rs`), with the J1 Q1 and Q5 rulings (the refusals of *What J1's `create` refuses until J2*, the Fingerprints TLV after a card without it, the no-letter text of *Fresh letters*, *An addendum's horizon and S_total*): rows `fj1_add_*`, `fj1_later_card_*`: `resolved <GX>` (GREEN X of the J1 build, RED <RED>).
````

#### Edit B11: `design/FOLLOWUPS.md` (replace)

````text
  - **(11)** mr-cli `create --supersedes`, `--replace` (`create/chainrun.rs`), with the Fingerprints TLV after a card without it and Q6's remedy text: rows `fj1_succ_*`: `owed-to-build`.
````

````text
  - **(11)** mr-cli `create --supersedes`, `--replace` (`create/chainrun.rs`), with the Fingerprints TLV after a card without it and Q6's remedy text: rows `fj1_succ_*`: `resolved <GX>` (GREEN X of the J1 build, RED <RED>).
````

#### Edit B12: `design/FOLLOWUPS.md` (replace)

````text
  - **(12)** mr-cli `create --supersedes`, the hot seat (`create/hotrun.rs`), AT85's two forms (J1 Q3) and the no-letter text's hot-parent form (J1 Q1), and mr-codec `chain::hot_flags` and `chain::source_line`; rows `fj1_hot_*`: `owed-to-build`.
````

````text
  - **(12)** mr-cli `create --supersedes`, the hot seat (`create/hotrun.rs`), AT85's two forms (J1 Q3) and the no-letter text's hot-parent form (J1 Q1), and mr-codec `chain::hot_flags` and `chain::source_line`; rows `fj1_hot_*`: `resolved <GH>` (GREEN H of the J1 build, RED <RED>).
````

#### Edit B13: `design/FOLLOWUPS.md` (replace)

````text
  - **(13)** mr-codec `kits.rs`: AT1 or AT2, AT53, AT54 in kit notes, AT5 in co-signer kits of later cards, re-pinned kit goldens; rows `fj1_kit_*`: `owed-to-build`.
````

````text
  - **(13)** mr-codec `kits.rs`: AT1 or AT2, AT53, AT54 in kit notes, AT5 in co-signer kits of later cards, re-pinned kit goldens; rows `fj1_kit_*`: `resolved <GK>` (GREEN K of the J1 build, RED <RED>).
````

#### Edit B14: `design/FOLLOWUPS.md` (replace)

````text
  - **(14)** mr-cli `mr procedure` (`procedure.rs`), `mr_codec::error::FOLD_J_PAGES`, `mr --help`'s after-help with the three pages ("The journal", J1 Q2, the third), `scripts/fold-i-clean-procedures.py` extended to §5d; rows `fj1_proc_*`, `fj1_procedure_verb`: `owed-to-build`.
````

````text
  - **(14)** mr-cli `mr procedure` (`procedure.rs`), `mr_codec::error::FOLD_J_PAGES`, `mr --help`'s after-help with the three pages ("The journal", J1 Q2, the third), `scripts/fold-i-clean-procedures.py` extended to §5d; rows `fj1_proc_*`, `fj1_procedure_verb`: `resolved <GP>` (GREEN P of the J1 build, RED <RED>).
````

#### Edit B15: `design/FOLLOWUPS.md` (replace)

````text
  - **(15)** mr-cli `--room` help (AT19) in `create.rs:77` and `upgrade.rs:36`, the `create.rs:2322` comment; row `fj1_room_help_text`: `owed-to-build`.
````

````text
  - **(15)** mr-cli `--room` help (AT19) in `create.rs:77` and `upgrade.rs:36`, the `create.rs:2322` comment; row `fj1_room_help_text`: `resolved <GP>` (GREEN P of the J1 build, RED <RED>).
````

#### Edit B16: `design/FOLLOWUPS.md` (replace)

````text
  - **(16)** mr-cli `create/policy.rs:283` slot-table line; row `fj1_create_slot_table_line`: `owed-to-build`.
````

````text
  - **(16)** mr-cli `create/policy.rs:283` slot-table line; row `fj1_create_slot_table_line`: `resolved <GP>` (GREEN P of the J1 build, RED <RED>).
````

#### Edit B17: `design/FOLLOWUPS.md` (replace)

````text
  - **(18)** every existing golden output a card with room above 0 now changes, re-pinned by name, showing only the lines J1 adds; row `fj1_first_card_outputs_gain_only_j1_lines`: `owed-to-build`.
````

````text
  - **(18)** every existing golden output a card with room above 0 now changes, re-pinned by name, showing only the lines J1 adds; row `fj1_first_card_outputs_gain_only_j1_lines`: `resolved <GP>` (GREEN P of the J1 build, RED <RED>).
````

#### Edit B18: `design/FOLLOWUPS.md` (replace)

````text
  - **(19)** (review r1 C-1; re-cut by review r2 I-2) the kit sheets' "if this kit is new to this set" part: chain keys over the new card and every chain card given, retired and Pubkeys-keyed ones included, role-held ones left out; the two part lines; the third part line for a listed seed's ms1 plate; the stub order; one line per chain key after the "kit mk1 plate" lines, filled where the run holds the xpub at that path, copy-or-mint otherwise; no part for an executor-mode heir; a successor's new hot child's ms1 plate in a `hot` kit; the order of a successor's step 1 (mr-codec `kits.rs`, `create/chainrun.rs`, `create/kitrun.rs`); rows `fj1_add_kit_sheet_new_kit_part`, `fj1_succ_kit_sheet_new_kit_retired_seat`, `fj1_hot_kit_sheet_new_kit_part`, `fj1_kit_sheet_new_kit_keyed`, `fj1_add_at5_runs`: `owed-to-build`
````

````text
  - **(19)** (review r1 C-1; re-cut by review r2 I-2) the kit sheets' "if this kit is new to this set" part: chain keys over the new card and every chain card given, retired and Pubkeys-keyed ones included, role-held ones left out; the two part lines; the third part line for a listed seed's ms1 plate; the stub order; one line per chain key after the "kit mk1 plate" lines, filled where the run holds the xpub at that path, copy-or-mint otherwise; no part for an executor-mode heir; a successor's new hot child's ms1 plate in a `hot` kit; the order of a successor's step 1 (mr-codec `kits.rs`, `create/chainrun.rs`, `create/kitrun.rs`); rows `fj1_add_kit_sheet_new_kit_part`, `fj1_succ_kit_sheet_new_kit_retired_seat`, `fj1_hot_kit_sheet_new_kit_part`, `fj1_kit_sheet_new_kit_keyed`, `fj1_add_at5_runs`: `resolved <GX>` (GREEN X of the J1 build, RED <RED>)
````

#### Edit B19: `design/FOLLOWUPS.md` (replace)

````text
  - **(20)** (review r1 I-1, I-2) AT4's KIT_SEEDS (with the hot child's ms1 plate clause, r2 M-5) and HOT_RECORD; a chunked card's strings printed as one double-quoted value of `--card`, `--supersedes` or `--addendum-to` in every printed command; AT53's and the co-signer page's MR1_CARD gloss; AT53's and the co-signer page's THEIR_SEEDS gloss (review r3 I-4) (`kits.rs`, `FOLD_J_PAGES`); rows `fj1_add_at4_runs`, `fj1_add_at4_chunked_card_runs`, `fj1_kit_at53_runs`: `owed-to-build`.
````

````text
  - **(20)** (review r1 I-1, I-2) AT4's KIT_SEEDS (with the hot child's ms1 plate clause, r2 M-5) and HOT_RECORD; a chunked card's strings printed as one double-quoted value of `--card`, `--supersedes` or `--addendum-to` in every printed command; AT53's and the co-signer page's MR1_CARD gloss; AT53's and the co-signer page's THEIR_SEEDS gloss (review r3 I-4) (`kits.rs`, `FOLD_J_PAGES`); rows `fj1_add_at4_runs`, `fj1_add_at4_chunked_card_runs`, `fj1_kit_at53_runs`: `resolved <GP>` (GREEN P of the J1 build, RED <RED>).
````

#### Edit B20: `design/FOLLOWUPS.md` (replace)

````text
  - **(21)** (review r1 I-5) `--seat-check` in a chain run of `verify`, `member` and `address`: checked against the card its set id names, ignored with today's warning when it names no card given, the positional card's when unprefixed; rows `fj1_kit_at53_runs`, `fj1_verify_seat_check_in_chain_run`: `owed-to-build`.
````

````text
  - **(21)** (review r1 I-5) `--seat-check` in a chain run of `verify`, `member` and `address`: checked against the card its set id names, ignored with today's warning when it names no card given, the positional card's when unprefixed; rows `fj1_kit_at53_runs`, `fj1_verify_seat_check_in_chain_run`: `resolved <GK>` (GREEN K of the J1 build, RED <RED>).
````

#### Edit B21: `design/FOLLOWUPS.md` (replace)

````text
  - **(22)** (review r1 I-6) an addendum's seat-check wallet half over the seats its shapes use (mr-codec seat checks, the kit sheets' values, `member` and `verify`); row `fj1_add_seat_check_wallet_half`: `owed-to-build`.
````

````text
  - **(22)** (review r1 I-6) an addendum's seat-check wallet half over the seats its shapes use (mr-codec seat checks, the kit sheets' values, `member` and `verify`); row `fj1_add_seat_check_wallet_half`: `resolved <GX>` (GREEN X of the J1 build, RED <RED>).
````

#### Edit B22: `design/FOLLOWUPS.md` (replace)

````text
  - **(23)** (review r1 I-7) the Pubkeys TLV on later cards of a card that carries one (`create/chainrun.rs`); row `fj1_later_card_pubkeys`: `owed-to-build`.
````

````text
  - **(23)** (review r1 I-7) the Pubkeys TLV on later cards of a card that carries one (`create/chainrun.rs`); row `fj1_later_card_pubkeys`: `resolved <GX>` (GREEN X of the J1 build, RED <RED>).
````

#### Edit B23: `design/FOLLOWUPS.md` (replace)

````text
  - **(24)** (review r1 I-8) mr-codec `header.rs`: an addendum's m equals 1 + its highest mapped card seat (canonical rule 5's text), m > 16 refused only under seat = letter; row `fj1_hdr_addendum_m_is_highest_mapped_plus_one`: `owed-to-build`.
````

````text
  - **(24)** (review r1 I-8) mr-codec `header.rs`: an addendum's m equals 1 + its highest mapped card seat (canonical rule 5's text), m > 16 refused only under seat = letter; row `fj1_hdr_addendum_m_is_highest_mapped_plus_one`: `resolved <GW>` (GREEN W of the J1 build, RED <RED>).
````

#### Edit B24: `design/FOLLOWUPS.md` (replace)

````text
  - **(25)** (review r1 I-10) `--compromised` on a `--supersedes` run naming the `--supersedes` card or a `--card` without `--sibling` (`create/hotrun.rs`); row `fj1_hot_at85_compromised_forms`: `owed-to-build`.
````

````text
  - **(25)** (review r1 I-10) `--compromised` on a `--supersedes` run naming the `--supersedes` card or a `--card` without `--sibling` (`create/hotrun.rs`); row `fj1_hot_at85_compromised_forms`: `resolved <GH>` (GREEN H of the J1 build, RED <RED>).
````

#### Edit B25: `design/FOLLOWUPS.md` (replace)

````text
  - **(26)** (review r1 I-11) a positional template and `--template-preset` with `--supersedes` refused after argument parsing, with the carry-over text or the room successor's (`create/chainrun.rs`); rows `fj1_succ_carry_over_shape_flags_usage`, `fj1_succ_room_template_refused`: `owed-to-build`.
````

````text
  - **(26)** (review r1 I-11) a positional template and `--template-preset` with `--supersedes` refused after argument parsing, with the carry-over text or the room successor's (`create/chainrun.rs`); rows `fj1_succ_carry_over_shape_flags_usage`, `fj1_succ_room_template_refused`: `resolved <GS>` (GREEN S of the J1 build, RED <RED>).
````

#### Edit B26: `design/FOLLOWUPS.md` (replace)

````text
  - **(27)** (owner 2026-10-13, review r1's design concern) the kept-hot-child warning on a room successor that keeps the hot child with neither `--retire-child` nor `--compromised` (`create/hotrun.rs`); rows `fj1_hot_room_keeps_child_warning`, `fj1_hot_at81_then_room_keeps_child`: `owed-to-build`.
````

````text
  - **(27)** (owner 2026-10-13, review r1's design concern) the kept-hot-child warning on a room successor that keeps the hot child with neither `--retire-child` nor `--compromised` (`create/hotrun.rs`); rows `fj1_hot_room_keeps_child_warning`, `fj1_hot_at81_then_room_keeps_child`: `resolved <GH>` (GREEN H of the J1 build, RED <RED>).
````

#### Edit B27: `design/FOLLOWUPS.md` (replace)

````text
  - **(28)** (review r1 I-4, consensus Q1) the successor's kind read from its rounds (*Which kind a reader sees*) in `decode`, `export` and `create --supersedes`: a carry-over shape matched by its first chain slot, "its chain card was not given", `export`'s carried-shape line from the report; rows `fj1_decode_kind_from_rounds`, `fj1_decode_report_carried_and_swept`: `owed-to-build`.
````

````text
  - **(28)** (review r1 I-4, consensus Q1) the successor's kind read from its rounds (*Which kind a reader sees*) in `decode`, `export` and `create --supersedes`: a carry-over shape matched by its first chain slot, "its chain card was not given", `export`'s carried-shape line from the report; rows `fj1_decode_kind_from_rounds`, `fj1_decode_report_carried_and_swept`: `resolved <GV>` (GREEN V of the J1 build, RED <RED>).
````

#### Edit B28: `design/FOLLOWUPS.md` (replace)

````text
  - **(29)** (review r1 I-9, consensus Q2) a seat's round on a card without the path convention, read from its origin path's form (`create/chainrun.rs`); rows `fj1_succ_no_path_convention_then_runs`, `fj1_succ_explicit_convention_path_round`: `owed-to-build`.
````

````text
  - **(29)** (review r1 I-9, consensus Q2) a seat's round on a card without the path convention, read from its origin path's form (`create/chainrun.rs`); rows `fj1_succ_no_path_convention_then_runs`, `fj1_succ_explicit_convention_path_round`: `resolved <GS>` (GREEN S of the J1 build, RED <RED>).
````

#### Edit B29: `design/FOLLOWUPS.md` (replace)

````text
  - **(30)** (review r1 I-1 residual, consensus Q3; re-cut by review r2 I-1) AT5's keys `--seeds "KIT_SEEDS" --keys KIT_PLATES KIT_SEAT_CHECKS` with no record, each of `--seeds` and `--keys` left out when nothing is given for it, the passphrase clause, and the hot clauses on a shape that uses the hot seat (mr-codec `kits.rs`, `create/chainrun.rs`); rows `fj1_add_at5_text`, `fj1_add_at5_runs`, `fj1_add_at5_hot_shape_runs`, `fj1_add_at5_passphrase_route`, `fj1_add_at5_seat_checks_no_fingerprints`: `owed-to-build`
````

````text
  - **(30)** (review r1 I-1 residual, consensus Q3; re-cut by review r2 I-1) AT5's keys `--seeds "KIT_SEEDS" --keys KIT_PLATES KIT_SEAT_CHECKS` with no record, each of `--seeds` and `--keys` left out when nothing is given for it, the passphrase clause, and the hot clauses on a shape that uses the hot seat (mr-codec `kits.rs`, `create/chainrun.rs`); rows `fj1_add_at5_text`, `fj1_add_at5_runs`, `fj1_add_at5_hot_shape_runs`, `fj1_add_at5_passphrase_route`, `fj1_add_at5_seat_checks_no_fingerprints`: `resolved <GX>` (GREEN X of the J1 build, RED <RED>)
````

#### Edit B30: `design/FOLLOWUPS.md` (replace)

````text
  - **(31)** (review r1 I-7, owner choice 6) a seat a given card's Pubkeys TLV keys at its path takes that entry as its key, and a differing key is refused (`create/chainrun.rs`); row `fj1_later_card_pubkeys`: `owed-to-build`.
````

````text
  - **(31)** (review r1 I-7, owner choice 6) a seat a given card's Pubkeys TLV keys at its path takes that entry as its key, and a differing key is refused (`create/chainrun.rs`); row `fj1_later_card_pubkeys`: `resolved <GX>` (GREEN X of the J1 build, RED <RED>).
````

#### Edit B31: `design/FOLLOWUPS.md` (replace)

````text
  - **(32)** (review r2 I-4, architect Q1, MD-Q1; review r3 I-5) AT12's seat lines for one seat in the order the cards were given, the positional card first, the replaced lines after the still-live lines; identical lines once (mr-cli `verify`); rows `fj1_at12_seat_lines_card_order`, `fj1_add_order_commands_run`, `fj1_at12_replaced_after_still_live`, `fj1_verify_at12_replaced`: `owed-to-build`.
````

````text
  - **(32)** (review r2 I-4, architect Q1, MD-Q1; review r3 I-5) AT12's seat lines for one seat in the order the cards were given, the positional card first, the replaced lines after the still-live lines; identical lines once (mr-cli `verify`); rows `fj1_at12_seat_lines_card_order`, `fj1_add_order_commands_run`, `fj1_at12_replaced_after_still_live`, `fj1_verify_at12_replaced`: `resolved <GX>` (GREEN X of the J1 build, RED <RED>).
````

#### Edit B32: `design/FOLLOWUPS.md` (replace)

````text
  - **(33)** (review r4 I-1) AT12's replaced lines: when an input fills a seat on no live card some shape of which uses it, one line per retired card on which it fills the seat and some shape of that card uses it, in the order those cards were given, and none for a card whose shapes do not use the seat, and the *Seating in a chain run* sentence to match (mr-cli `verify`); rows `fj1_at12_replaced_names_a_card_that_uses_the_seat`, `fj1_at12_replaced_one_line_per_retired_card`, `fj1_at12_replaced_none_when_no_card_uses_the_seat`: `owed-to-build`.
````

````text
  - **(33)** (review r4 I-1) AT12's replaced lines: when an input fills a seat on no live card some shape of which uses it, one line per retired card on which it fills the seat and some shape of that card uses it, in the order those cards were given, and none for a card whose shapes do not use the seat, and the *Seating in a chain run* sentence to match (mr-cli `verify`); rows `fj1_at12_replaced_names_a_card_that_uses_the_seat`, `fj1_at12_replaced_one_line_per_retired_card`, `fj1_at12_replaced_none_when_no_card_uses_the_seat`: `resolved <GX>` (GREEN X of the J1 build, RED <RED>).
````

#### Edit B33: `design/FOLLOWUPS.md` (replace)

````text
  - **(34)** (review r4 I-1, the AT11 must-decide) an addendum's unused parent seats: on an addendum with the Fingerprints TLV, such a seat takes the master fingerprint declared for it by the first card given whose same seat has the same letter and is used by a shape of that card, and is seated, confirmed and refused as a seat declaring it; with no such card, or on an addendum without the TLV, the seed of its letter fills it by letter, unconfirmed; AT11's and AT12's pointers to the rule (mr-codec `seating.rs`, mr-cli `verify`, `member`, `address`, `export`); row `fj1_at11_unused_parent_seat_seed`: `owed-to-build`.
````

````text
  - **(34)** (review r4 I-1, the AT11 must-decide) an addendum's unused parent seats: on an addendum with the Fingerprints TLV, such a seat takes the master fingerprint declared for it by the first card given whose same seat has the same letter and is used by a shape of that card, and is seated, confirmed and refused as a seat declaring it; with no such card, or on an addendum without the TLV, the seed of its letter fills it by letter, unconfirmed; AT11's and AT12's pointers to the rule (mr-codec `seating.rs`, mr-cli `verify`, `member`, `address`, `export`); row `fj1_at11_unused_parent_seat_seed`: `resolved <GX>` (GREEN X of the J1 build, RED <RED>).
````

#### Edit B34: `design/FOLLOWUPS.md` (replace)

````text
  - **(35)** (review r4 I-1, Fable architect N-2; review r5 I-2) an addendum's kit check line (§5c) names the parent and every other card of this set in the kit: "your check: `mr verify MR1_CARD --card CHAIN_CARD --network <net> --seeds "THEIR_OWN_SEED" --keys THEIR_KIT_MK1_PLATES "THEIR_DEVICE_RECORD" THEIR_KIT_SEAT_CHECKS`", with every other card of this set in this kit as `--card` (one `--card CHAIN_CARD` each), CHAIN_CARD's gloss, THEIR_KIT_MK1_PLATES glossed as this kit's mk1 plates, and "THEIR_DEVICE_RECORD" printed only where today's rule prints it; and a `--seat-check` value confirming only a seat of the card it names whose key its wallet half hashes, never an addendum's unused parent seat (§7 `--seat-check`; mr-codec `kits.rs`, `seating.rs` `confirm_seeds_by_values`); row `fj1_kit_addendum_check_line_names_parent`: `owed-to-build`.
````

````text
  - **(35)** (review r4 I-1, Fable architect N-2; review r5 I-2) an addendum's kit check line (§5c) names the parent and every other card of this set in the kit: "your check: `mr verify MR1_CARD --card CHAIN_CARD --network <net> --seeds "THEIR_OWN_SEED" --keys THEIR_KIT_MK1_PLATES "THEIR_DEVICE_RECORD" THEIR_KIT_SEAT_CHECKS`", with every other card of this set in this kit as `--card` (one `--card CHAIN_CARD` each), CHAIN_CARD's gloss, THEIR_KIT_MK1_PLATES glossed as this kit's mk1 plates, and "THEIR_DEVICE_RECORD" printed only where today's rule prints it; and a `--seat-check` value confirming only a seat of the card it names whose key its wallet half hashes, never an addendum's unused parent seat (§7 `--seat-check`; mr-codec `kits.rs`, `seating.rs` `confirm_seeds_by_values`); row `fj1_kit_addendum_check_line_names_parent`: `resolved <GK>` (GREEN K of the J1 build, RED <RED>).
````

#### Edit B35: `design/FOLLOWUPS.md` (replace)

````text
  - **(36)** (the X-2 must-decide: owner ruling 2026-10-13, option (c), reversing review r3 I-2's ruling) an addendum's unused parent seats need no key: wherever `mr` seats an addendum, a parent seat no shape of it uses is skipped by the "no seed and no plate given" check, by `member`'s and `address`'s need for every seat supplied, by the missing-seat warnings of `export` and `member --for-spend`, by the unconfirmed-seed failure, refusal and warnings, and by the untied-seat refusal, ending and lines; the per-seat report of `verify`, `member` and `export` gives it, filled or not, "seat @<i>: in no shape of this card, which needs no key there; check this seat's seed or plate with a card that uses it" unless something confirms the seed there, which keeps today's "seat @<i>: confirmed by …"; a seed, plate or record line naming it carries no ", sc:<x>", and "the run holds every seat's key" counts only the seats the addendum's shapes use; a `--seat-check` value naming it is ignored with "`--seat-check` value <p> names seat @<i>, which no shape of this card uses, so it checks nothing"; every refusal of a given input is kept, a parent card's `--seat-check` value included (mr-codec `seating.rs` `missing` on `Seating` and `Enumerated`, `retie`, `confirmation_report`, `apply_seat_checks`, `SeatsUnconfirmed`; mr-cli `seat.rs` `unconfirmed_seed_seats` and `untied_refusal`, `verify.rs` `closing_line`, and `verify`, `member`, `address`, `export`); rows `fj1_x2_unused_parent_seats_need_no_key`, `fj1_at11_unused_parent_seat_seed`, `fj1_kit_addendum_check_line_names_parent`: `owed-to-build`.
````

````text
  - **(36)** (the X-2 must-decide: owner ruling 2026-10-13, option (c), reversing review r3 I-2's ruling) an addendum's unused parent seats need no key: wherever `mr` seats an addendum, a parent seat no shape of it uses is skipped by the "no seed and no plate given" check, by `member`'s and `address`'s need for every seat supplied, by the missing-seat warnings of `export` and `member --for-spend`, by the unconfirmed-seed failure, refusal and warnings, and by the untied-seat refusal, ending and lines; the per-seat report of `verify`, `member` and `export` gives it, filled or not, "seat @<i>: in no shape of this card, which needs no key there; check this seat's seed or plate with a card that uses it" unless something confirms the seed there, which keeps today's "seat @<i>: confirmed by …"; a seed, plate or record line naming it carries no ", sc:<x>", and "the run holds every seat's key" counts only the seats the addendum's shapes use; a `--seat-check` value naming it is ignored with "`--seat-check` value <p> names seat @<i>, which no shape of this card uses, so it checks nothing"; every refusal of a given input is kept, a parent card's `--seat-check` value included (mr-codec `seating.rs` `missing` on `Seating` and `Enumerated`, `retie`, `confirmation_report`, `apply_seat_checks`, `SeatsUnconfirmed`; mr-cli `seat.rs` `unconfirmed_seed_seats` and `untied_refusal`, `verify.rs` `closing_line`, and `verify`, `member`, `address`, `export`); rows `fj1_x2_unused_parent_seats_need_no_key`, `fj1_at11_unused_parent_seat_seed`, `fj1_kit_addendum_check_line_names_parent`: `resolved <GK>` (GREEN K of the J1 build, RED <RED>).
````

#### Edit B36: `design/FOLLOWUPS.md` (replace)

````text
  - **(37)** (review r5 I-3, I-1) AT53's THEIR_KIT_MK1_PLATES gloss, in the kit notes and on the "For a co-signer" page, adds "and, where the kit sheet that came with the new card gives this kit no `--seat-check` value, the `[fingerprint/path]xpub` record of each of your seats that a shape of the new card uses, at that seat's path on the new card (the "seat @<i> (letter <L>): origin path" line of that kit sheet): your signer's for a seat your seed fills, and the hot device's for the hot seat (one quoted value each)" ("your kit" on the page; review r6 I-1, decided by the J1 build plan, `mr-fold-j1-r6-at53-hot-record`), and the page's THEIR_KIT_SEAT_CHECKS gloss takes the new card's kit sheet's values as the kit notes' does (mr-codec `kits.rs`, `mr_codec::error::FOLD_J_PAGES`; the toolkit manual's `mr` chapter in lockstep); rows `fj1_kit_at53_record_where_sheet_gives_no_value`, `fj1_proc_page_cosigner`: `owed-to-build`.
````

````text
  - **(37)** (review r5 I-3, I-1) AT53's THEIR_KIT_MK1_PLATES gloss, in the kit notes and on the "For a co-signer" page, adds "and, where the kit sheet that came with the new card gives this kit no `--seat-check` value, the `[fingerprint/path]xpub` record of each of your seats that a shape of the new card uses, at that seat's path on the new card (the "seat @<i> (letter <L>): origin path" line of that kit sheet): your signer's for a seat your seed fills, and the hot device's for the hot seat (one quoted value each)" ("your kit" on the page; review r6 I-1, decided by the J1 build plan, `mr-fold-j1-r6-at53-hot-record`), and the page's THEIR_KIT_SEAT_CHECKS gloss takes the new card's kit sheet's values as the kit notes' does (mr-codec `kits.rs`, `mr_codec::error::FOLD_J_PAGES`; the toolkit manual's `mr` chapter in lockstep); rows `fj1_kit_at53_record_where_sheet_gives_no_value`, `fj1_proc_page_cosigner`: `resolved <GP>` (GREEN P of the J1 build, RED <RED>).
````

#### Edit B37: `design/FOLLOWUPS.md` (replace)

````text
  - **O-2** (row-text defect; the X-2 consensus, `design/agent-reports/fold-j1-x2-consensus-text.md`; must-fix in the J1 build's RED commit under the thrash breaker, not folded into TRACE) rows `fj1_gate_missing_refused` and `fj1_gate_wrong_value_refused` give `mr address` (and `mr member`) plates alone, with no seed and no `--seat-check` value, on keyless cards, so each plate at a seat a shape uses is untied and §7 `address` refuses it (exit 1, "nothing on this card ties this key to this wallet"). Measured at head 8aef25b1 on N built as TRACE's fixture: `mr address N --network testnet --epoch 0 --slot 0 --index 0 --keys B-plate C-plate F-plate` + tip exits 1 with that refusal at @0, @1 and @2, and exits 0 with N's three kit-note values added. So `fj1_gate_wrong_value_refused`'s last run (exit 0) is false, and both rows' AT3 pins hold only if the gate refuses before seating, which the spec does not order. The build rewrites them: in `fj1_gate_missing_refused` and in the first run of `fj1_gate_wrong_value_refused`, `--keys B-plate C-plate F-plate G-plate` becomes `--keys B-plate C-plate F-plate G-plate --seat-check <idA>:@0=sc:<a0> --seat-check <idA>:@3=sc:<a3>`, <a0> and <a3> A's @0 and @3 values as A's kit sheets print them; in both N runs of `fj1_gate_wrong_value_refused`, `--keys B-plate C-plate F-plate` becomes `--keys B-plate C-plate F-plate --seat-check <idN>:@0=sc:<n0> --seat-check <idN>:@1=sc:<n1> --seat-check <idN>:@2=sc:<n2>`, <n0>, <n1> and <n2> N's values as N's kit notes print them; every pinned exit and line is kept; and the parentheticals "(a key for every card seat of A, review r3 I-2)" in `fj1_gate_missing_refused` and "(a first card given a wrong value; review r3 I-2)" in `fj1_gate_wrong_value_refused` become "(N's @1 and @2 plates fill seats no shape of A uses, which nothing requires there, *Its unused parent seats need no key*)" and "(a first card given a wrong value)": `owed-to-build`.
````

````text
  - **O-2** (row-text defect; the X-2 consensus, `design/agent-reports/fold-j1-x2-consensus-text.md`; must-fix in the J1 build's RED commit under the thrash breaker, not folded into TRACE) rows `fj1_gate_missing_refused` and `fj1_gate_wrong_value_refused` give `mr address` (and `mr member`) plates alone, with no seed and no `--seat-check` value, on keyless cards, so each plate at a seat a shape uses is untied and §7 `address` refuses it (exit 1, "nothing on this card ties this key to this wallet"). Measured at head 8aef25b1 on N built as TRACE's fixture: `mr address N --network testnet --epoch 0 --slot 0 --index 0 --keys B-plate C-plate F-plate` + tip exits 1 with that refusal at @0, @1 and @2, and exits 0 with N's three kit-note values added. So `fj1_gate_wrong_value_refused`'s last run (exit 0) is false, and both rows' AT3 pins hold only if the gate refuses before seating, which the spec does not order. The build rewrites them: in `fj1_gate_missing_refused` and in the first run of `fj1_gate_wrong_value_refused`, `--keys B-plate C-plate F-plate G-plate` becomes `--keys B-plate C-plate F-plate G-plate --seat-check <idA>:@0=sc:<a0> --seat-check <idA>:@3=sc:<a3>`, <a0> and <a3> A's @0 and @3 values as A's kit sheets print them; in both N runs of `fj1_gate_wrong_value_refused`, `--keys B-plate C-plate F-plate` becomes `--keys B-plate C-plate F-plate --seat-check <idN>:@0=sc:<n0> --seat-check <idN>:@1=sc:<n1> --seat-check <idN>:@2=sc:<n2>`, <n0>, <n1> and <n2> N's values as N's kit notes print them; every pinned exit and line is kept; and the parentheticals "(a key for every card seat of A, review r3 I-2)" in `fj1_gate_missing_refused` and "(a first card given a wrong value; review r3 I-2)" in `fj1_gate_wrong_value_refused` become "(N's @1 and @2 plates fill seats no shape of A uses, which nothing requires there, *Its unused parent seats need no key*)" and "(a first card given a wrong value)": `resolved <GX>` (GREEN X of the J1 build, RED <RED>).
````

#### Edit B38: `design/FOLLOWUPS.md` (replace)

````text
  - **r4 I-2** (row-text defect; review r4, `design/agent-reports/fold-j1-spec-r4.md`, persisted in `1feb9f1c`, § I-2; must-fix in the J1 build's RED commit under the thrash breaker, not folded into TRACE) fixture `create` commands that today's create checks refuse, in rows that pin exit 0: R4, SC and SC2 in `fj1_decode_kind_from_rounds`, both runs of `fj1_succ_rounds_computed` and the room successor of `fj1_succ_contiguity_by_kind` carry N's two blocks without `--hot-cold-seed` (exit 1, the card-wide hot/cold refusal, `create.rs:3124-3139`); `fj1_later_card_after_card_without_fingerprints`'s N0 lacks the `--accept-typed-letter @0 @1 @2` that the typed-letter rule needs on a `--no-fingerprints` card (fixture NP carries it); `fj1_add_parent_retired_then_runs`'s rerun keeps `--role carol=cosigner:F` on an addendum of S, which has no seat F (step 10's role refusal). The build applies the report's three exact TRACE replacements (its **Fix (TRACE only)**: the preamble's `--hot-cold-seed` list; N0 becomes NP, read for every "on N0" and "N0's" of the row; the rerun with `--role carol=cosigner:H`). Each replaced string was checked present once at the X-2 fold: `owed-to-build`.
````

````text
  - **r4 I-2** (row-text defect; review r4, `design/agent-reports/fold-j1-spec-r4.md`, persisted in `1feb9f1c`, § I-2; must-fix in the J1 build's RED commit under the thrash breaker, not folded into TRACE) fixture `create` commands that today's create checks refuse, in rows that pin exit 0: R4, SC and SC2 in `fj1_decode_kind_from_rounds`, both runs of `fj1_succ_rounds_computed` and the room successor of `fj1_succ_contiguity_by_kind` carry N's two blocks without `--hot-cold-seed` (exit 1, the card-wide hot/cold refusal, `create.rs:3124-3139`); `fj1_later_card_after_card_without_fingerprints`'s N0 lacks the `--accept-typed-letter @0 @1 @2` that the typed-letter rule needs on a `--no-fingerprints` card (fixture NP carries it); `fj1_add_parent_retired_then_runs`'s rerun keeps `--role carol=cosigner:F` on an addendum of S, which has no seat F (step 10's role refusal). The build applies the report's three exact TRACE replacements (its **Fix (TRACE only)**: the preamble's `--hot-cold-seed` list; N0 becomes NP, read for every "on N0" and "N0's" of the row; the rerun with `--role carol=cosigner:H`). Each replaced string was checked present once at the X-2 fold: `resolved <GV>` (GREEN V of the J1 build, RED <RED>).
````

#### Edit B39: `design/FOLLOWUPS.md` (replace)

````text
  - **r4 I-3** (row-text defect; review r4, `design/agent-reports/fold-j1-spec-r4.md`, persisted in `1feb9f1c`, § I-3; must-fix in the J1 build's RED commit under the thrash breaker, not folded into TRACE) `fj1_chain_not_linked_first_card` pins <dX> for `mr verify N --network testnet --card X`, but the not-linked rule names the first card in the order given that is linked to no other card given, the positional N. The build applies the report's exact replacement (its **Fix (TRACE L6210)**: `mr verify X --network testnet --card N` pins the <dX> text, and `mr verify N --network testnet --card X` the same text with <dN>): `owed-to-build`.
````

````text
  - **r4 I-3** (row-text defect; review r4, `design/agent-reports/fold-j1-spec-r4.md`, persisted in `1feb9f1c`, § I-3; must-fix in the J1 build's RED commit under the thrash breaker, not folded into TRACE) `fj1_chain_not_linked_first_card` pins <dX> for `mr verify N --network testnet --card X`, but the not-linked rule names the first card in the order given that is linked to no other card given, the positional N. The build applies the report's exact replacement (its **Fix (TRACE L6210)**: `mr verify X --network testnet --card N` pins the <dX> text, and `mr verify N --network testnet --card X` the same text with <dN>): `resolved <GV>` (GREEN V of the J1 build, RED <RED>).
````

#### Edit B40: `design/FOLLOWUPS.md` (replace)

````text
  - **r4 I-4** (row-text defect; review r4, `design/agent-reports/fold-j1-spec-r4.md`, persisted in `1feb9f1c`, § I-4; must-fix in the J1 build's RED commit under the thrash breaker, not folded into TRACE) the negative controls of `fj1_stub_surplus_only_without_any_cards_stub` ("a plate carrying only X's stubs is set aside") and `fj1_stub_plate_passes_across_chain` ("a plate of another set (X's @0 plate) is still refused as today") use X's plate, whose stubs are N's template ids, so neither can fail on the rule it quotes (a false PASS). The build applies the report's exact replacements (its **Fix (TRACE)**: the Z-plate fixture with its distinct-stub assertion; Z-plate given after B-plate is set aside, exit 0; Z-plate in B-plate's place is §2's stub-check failure, exit 1, not AT10): `owed-to-build`.
````

````text
  - **r4 I-4** (row-text defect; review r4, `design/agent-reports/fold-j1-spec-r4.md`, persisted in `1feb9f1c`, § I-4; must-fix in the J1 build's RED commit under the thrash breaker, not folded into TRACE) the negative controls of `fj1_stub_surplus_only_without_any_cards_stub` ("a plate carrying only X's stubs is set aside") and `fj1_stub_plate_passes_across_chain` ("a plate of another set (X's @0 plate) is still refused as today") use X's plate, whose stubs are N's template ids, so neither can fail on the rule it quotes (a false PASS). The build applies the report's exact replacements (its **Fix (TRACE)**: the Z-plate fixture with its distinct-stub assertion; Z-plate given after B-plate is set aside, exit 0; Z-plate in B-plate's place is §2's stub-check failure, exit 1, not AT10): `resolved <GX>` (GREEN X of the J1 build, RED <RED>).
````

#### Edit B41: `design/FOLLOWUPS.md` (replace)

````text
  - **X2R O-4** (the X-2 ratify, `design/agent-reports/fold-j1-x2-consensus-ratify.md`, O-4, persisted in `14b9f279`; owner-approved wording 4, folded by the X-2 fold) AT53's THEIR_KIT_SEAT_CHECKS, and the For a co-signer page's copy (review r5 I-1, numbered as Build impact (37)), takes the `--seat-check` values the new card's kit sheet gives beside this kit's, and AT53 prints in every kit's notes of a card with room above 0 and of every later card, with or without the Fingerprints TLV (O-3, matching Build impact (13)) (mr-codec `kits.rs`; the toolkit manual's `mr` chapter in lockstep). The fold text adds no numbered Build impact item for it (the ratify left "(13) or a new item" open); this line tracks it. No row pins the failing case: a RED row needs a no-TLV later card that uses the holder's seat (the ratify's AXP, AX's command with `--addendum-to NP`, Carol's AT53 at her NP kit: exit 1 "seat @2 is not confirmed" without AXP's sheet values, exit 0 with them); the build adds it: `owed-to-build`.
````

````text
  - **X2R O-4** (the X-2 ratify, `design/agent-reports/fold-j1-x2-consensus-ratify.md`, O-4, persisted in `14b9f279`; owner-approved wording 4, folded by the X-2 fold) AT53's THEIR_KIT_SEAT_CHECKS, and the For a co-signer page's copy (review r5 I-1, numbered as Build impact (37)), takes the `--seat-check` values the new card's kit sheet gives beside this kit's, and AT53 prints in every kit's notes of a card with room above 0 and of every later card, with or without the Fingerprints TLV (O-3, matching Build impact (13)) (mr-codec `kits.rs`; the toolkit manual's `mr` chapter in lockstep). The fold text adds no numbered Build impact item for it (the ratify left "(13) or a new item" open); this line tracks it. No row pins the failing case: a RED row needs a no-TLV later card that uses the holder's seat (the ratify's AXP, AX's command with `--addendum-to NP`, Carol's AT53 at her NP kit: exit 1 "seat @2 is not confirmed" without AXP's sheet values, exit 0 with them); the build adds it: `resolved <GP>` (GREEN P of the J1 build, RED <RED>).
````

#### Edit B42: `design/FOLLOWUPS.md` (replace)

````text
  - **r5 I-4** (row-text defect; review r5, `design/agent-reports/fold-j1-spec-r5.md`, persisted in `3f96d253`, § I-4; must-fix in the J1 build's RED commit under the thrash breaker, not folded into TRACE; owner direction 2026-10-13) `fj1_kit_room_line_at53_at54` pins AT53 in every N kit, but Bob's (heir:C, no `--heir-card`, so `sealed` by default) is a sealed heir's kit, which carries AT1 and AT54 only (§5d *Kit notes and pages*). The build applies the report's exact replacement (its **Fix (TRACE only)**): "N's kits: each kit's notes hold AT1 (16 slots, <idN>), AT53 with <net> testnet, and AT54, in that order" becomes "N's kits: Alice's and Carol's notes each hold AT1 (16 slots, <idN>), AT53 with <net> testnet, and AT54, in that order; Bob's (heir:C, sealed by default) hold AT1 and AT54, in that order, and no AT53": `owed-to-build`.
````

````text
  - **r5 I-4** (row-text defect; review r5, `design/agent-reports/fold-j1-spec-r5.md`, persisted in `3f96d253`, § I-4; must-fix in the J1 build's RED commit under the thrash breaker, not folded into TRACE; owner direction 2026-10-13) `fj1_kit_room_line_at53_at54` pins AT53 in every N kit, but Bob's (heir:C, no `--heir-card`, so `sealed` by default) is a sealed heir's kit, which carries AT1 and AT54 only (§5d *Kit notes and pages*). The build applies the report's exact replacement (its **Fix (TRACE only)**): "N's kits: each kit's notes hold AT1 (16 slots, <idN>), AT53 with <net> testnet, and AT54, in that order" becomes "N's kits: Alice's and Carol's notes each hold AT1 (16 slots, <idN>), AT53 with <net> testnet, and AT54, in that order; Bob's (heir:C, sealed by default) hold AT1 and AT54, in that order, and no AT53": `resolved <GK>` (GREEN K of the J1 build, RED <RED>).
````

#### Edit B43: `design/FOLLOWUPS.md` (replace)

````text
- **Owning phase:** the fold J J1 build.
- **Status:** `owed-to-build`
````

````text
- **Owning phase:** the fold J J1 build.
- **Status:** `owed-to-build` for (17) only (the toolkit manual, closed by step 13's edit M1); every other line `resolved` by its GREEN commit (RED <RED>, last GREEN <GP>)
````

### Step 12: the toolkit PR (Build impact (17))

The `mr` chapter of bg002h/mnemonic-toolkit, in lockstep: AT19 in place
of the four "(fold J)" `--room` texts, the new flags in each verb's
table (their help, word for word as the build prints it), the section
`mr procedure` with its list and its three pages, the later-card texts,
and `mr procedure` in `tests/cli-subcommands.list`. The edits below were
generated from the chapter at `origin/master` `68a4de1e` and the `--help`
of a build with every edit block of this plan applied; their text cells
are the build's `--help` texts.

```sh
git -C /scratch/code/shibboleth/mnemonic-toolkit fetch origin
git -C /scratch/code/shibboleth/mnemonic-toolkit rev-parse --short=8 origin/master
```

Expected: the hash `68a4de1e` (any other: run `--step T --check` first;
a FAIL: stop and ask, the chapter moved). Then apply the edits and run the
toolkit's whole `manual` CI job locally (`.github/workflows/manual.yml`:
the guard's self-test, `make audit`, the flag-lint mutation test, `make
pdf`; RULES "Build gate = full CI"; plan review r1 s11-13 I-3), before
anything is committed (s11-13 I-5):

```sh
git -C /scratch/code/shibboleth/mnemonic-toolkit worktree add -b build/mr-fold-j1-manual ../mt-mr-fold-j1-manual origin/master
cd /scratch/code/shibboleth/mt-mr-fold-j1-manual
P=/scratch/code/shibboleth/mr-fold-j1-build
M=/scratch/code/shibboleth/mt-mr-fold-j1-manual/target/debug/mnemonic
python3 $P/scripts/plan-edits.py $P/design/PLAN_build_fold-j1.md --step T --root .
for v in create upgrade verify decode member address current child export procedure; do diff <($P/target/debug/mr $v --help | grep -oE -- '^ +(-[a-zA-Z], )?--[a-z][a-z0-9-]+' | sed 's/^ *//' | grep -v -- '--help' | sort -u) <(awk -v v="$v" 'BEGIN{h="## `mr " v "`"} index($0,h)==1{f=1;next} /^## /{f=0} f' docs/manual/src/40-cli-reference/45-mr.md | grep -oE -- '--[a-z][a-z0-9-]+' | sort -u) | grep '^<'; done; echo flags-checked
DOC_GATE_TEST_TMP=$P/target/gate/doc-gate-test bash ci/doc-gate-guard.test.sh > $P/target/gate/manual-guard.log 2>&1; echo "guard-test exit $?"
cargo build --bin mnemonic > $P/target/gate/manual-mnemonic.log 2>&1; echo "mnemonic-build exit $?"
cd docs/manual && make audit MR_BIN=$P/target/debug/mr MNEMONIC_BIN=$M MK_BIN=/scratch/cache/ci-tools/bin/mk MS_BIN=/scratch/cache/ci-tools/bin/ms MD_BIN=/scratch/cache/ci-tools/bin/md > $P/target/gate/manual-audit.log 2>&1; echo "audit exit $?"; cd ../..
tail -3 $P/target/gate/manual-audit.log
MNEMONIC_BIN=$M MD_BIN=/scratch/cache/ci-tools/bin/md MS_BIN=/scratch/cache/ci-tools/bin/ms MK_BIN=/scratch/cache/ci-tools/bin/mk bash ci/doc-flag-lint.test.sh > $P/target/gate/manual-flaglint.log 2>&1; echo "flag-lint-test exit $?"
tail -2 $P/target/gate/manual-flaglint.log
make -C docs/manual pdf MERMAID_FILTER=skip > $P/target/gate/manual-pdf.log 2>&1; echo "pdf exit $?"
git status --short
```

Expected: `plan-edits: applied 15 edit(s) of step T to 2 file(s)`; no line
beginning `<` and then `flags-checked` (every flag of every verb's
`--help` is in its section); `guard-test exit 0`; `mnemonic-build exit 0`
(the `mnemonic` binary built from this tree, as CI builds it); `audit exit
0` (`make audit` = lint, verify-examples and anchor-check; the lint's `mr`
flag coverage runs because `MR_BIN` is set, which CI does not set, so this
local run is the only one that checks the `mr` flags); `flag-lint-test
exit 0`; `pdf exit 0`; `git status --short` lists the two files as ` M`
(and nothing else; `target/` is ignored). Any other result: stop and ask,
and commit nothing. Then write `$P/target/gate/manual-msg.txt` (the text
below, your attribution lines last) with your file-editing tool, and run:

```sh
cd /scratch/code/shibboleth/mt-mr-fold-j1-manual && test -s /scratch/code/shibboleth/mr-fold-j1-build/target/gate/manual-msg.txt && git add docs/manual/src/40-cli-reference/45-mr.md docs/manual/tests/cli-subcommands.list && git status --short && git commit -F /scratch/code/shibboleth/mr-fold-j1-build/target/gate/manual-msg.txt && git push -u origin build/mr-fold-j1-manual && echo manual-pushed
```

Expected: the two files as `M `, the commit, then `manual-pushed`.
`$P/target/gate/manual-msg.txt`:

```text
manual: mr chapter, refugium fold J slice J1

In lockstep with bg002h/mnemonic-refugium build/fold-j1 (spec "Fold J,
slice J1", Build impact (17)): AT19 as --room's help in place of the four
"(fold J)" texts; create's --addendum-to, --supersedes, --replace, --card,
--no-other-addenda; --card on decode, verify, member, address, current,
child (export's --card text); --kits-updated on member and address; the
mr procedure section with its list and the three pages ("For a
co-signer", "For an heir", "The journal"); the later-card texts; the
"card 2: " place prefix (a paragraph after Conventions, and export's
--card row); member's no-key seat-check text; mr procedure in
tests/cli-subcommands.list. make audit MR_BIN=<the
build's mr>: OK; ci/doc-flag-lint.test.sh: OK; ci/doc-gate-guard.test.sh:
OK; make pdf: OK.
```

#### Edit T1: `docs/manual/src/40-cli-reference/45-mr.md` (replace)

````text
| `--room <n>` | The slots reserved for later shapes (fold J): `create`'s default 16, `upgrade`'s 0 |
````

````text
| `--room <n>` | The slots kept for later shapes (create's default 16, upgrade's 0). Above 0, every kit keeps every later card of this set, and `mr` prints "this set may have addenda" wherever the card is read. At 0 no addendum can be made: any later shape or seat needs a full move (a room successor; never a new first card from these seeds at round 0, which repeats this set's keys). Keep the default unless you have a reason to change it, such as: on `create`, 0 when no later shape or person will ever be added to this set (no "may have addenda" line, no later cards to keep); more than 16 when you expect later shapes to need more (a shape takes up to 32 slots, a card at most 256 in all, its own shapes' slots included, and a chain at most 8 shapes); on `upgrade`, more than 0 when you may add a shape or person later (refused unless the md1 card uses the Refugium path convention) |
| `--addendum-to <mr1>` | Make an addendum of the live base card given, its shapes from `--shapes` (required; spec §5d) |
| `--supersedes <mr1>` | Make a successor of the live base card given: a carry-over successor without `--room`, a room successor with it (spec §5d) |
| `--replace <@i>` | A seat the successor replaces, in card seats (repeatable; only with `--supersedes`) |
| `--card <mr1>` | Another card of the chain: each addendum of the live base card and any retired card (repeatable; one card per value, a chunked card's strings in one value separated by spaces) |
| `--no-other-addenda` | Attest that the live base card has no addendum (required when no `--card` is an addendum of it) |
````

#### Edit T2: `docs/manual/src/40-cli-reference/45-mr.md` (replace)

````text
`--room <n>` reserves n slots, past the shapes' own, for later shapes (fold J): the chain of
````

````text
`--room <n>` reserves n slots, past the shapes' own, for later shapes; its help (AT19):
``The slots kept for later shapes (create's default 16, upgrade's 0). Above 0, every kit keeps every later card of this set, and `mr` prints "this set may have addenda" wherever the card is read. At 0 no addendum can be made: any later shape or seat needs a full move (a room successor; never a new first card from these seeds at round 0, which repeats this set's keys). Keep the default unless you have a reason to change it, such as: on `create`, 0 when no later shape or person will ever be added to this set (no "may have addenda" line, no later cards to keep); more than 16 when you expect later shapes to need more (a shape takes up to 32 slots, a card at most 256 in all, its own shapes' slots included, and a chain at most 8 shapes); on `upgrade`, more than 0 when you may add a shape or person later (refused unless the md1 card uses the Refugium path convention)``.
The chain of
````

#### Edit T3: `docs/manual/src/40-cli-reference/45-mr.md` (replace)

````text
`--room <n>` reserves n slots for later shapes (fold J; default 0: `upgrade` reserves no room
````

````text
`--room <n>` reserves n slots for later shapes (its help, AT19: ``The slots kept for later shapes (create's default 16, upgrade's 0). Above 0, every kit keeps every later card of this set, and `mr` prints "this set may have addenda" wherever the card is read. At 0 no addendum can be made: any later shape or seat needs a full move (a room successor; never a new first card from these seeds at round 0, which repeats this set's keys). Keep the default unless you have a reason to change it, such as: on `create`, 0 when no later shape or person will ever be added to this set (no "may have addenda" line, no later cards to keep); more than 16 when you expect later shapes to need more (a shape takes up to 32 slots, a card at most 256 in all, its own shapes' slots included, and a chain at most 8 shapes); on `upgrade`, more than 0 when you may add a shape or person later (refused unless the md1 card uses the Refugium path convention)``; default 0: `upgrade` reserves no room
````

#### Edit T4: `docs/manual/src/40-cli-reference/45-mr.md` (replace)

````text
| `--room <n>` | The slots reserved for later shapes (fold J); default 0 |
````

````text
| `--room <n>` | The slots kept for later shapes (create's default 16, upgrade's 0). Above 0, every kit keeps every later card of this set, and `mr` prints "this set may have addenda" wherever the card is read. At 0 no addendum can be made: any later shape or seat needs a full move (a room successor; never a new first card from these seeds at round 0, which repeats this set's keys). Keep the default unless you have a reason to change it, such as: on `create`, 0 when no later shape or person will ever be added to this set (no "may have addenda" line, no later cards to keep); more than 16 when you expect later shapes to need more (a shape takes up to 32 slots, a card at most 256 in all, its own shapes' slots included, and a chain at most 8 shapes); on `upgrade`, more than 0 when you may add a shape or person later (refused unless the md1 card uses the Refugium path convention) |
````

#### Edit T5: `docs/manual/src/40-cli-reference/45-mr.md` (insert-before)

````text
| `--hot-record <letter/12\|24/i[=word]>` | The parentage form: the hot child's public record this card was minted from, `<letter>/<12\|24>/<i>[=<word>]` (its word 1 optional) |
````

````text
| `--card <mr1>` | Another card of this set's chain, one card per value (a chunked card's strings in one value, separated by spaces); repeat for each card |
````

#### Edit T6: `docs/manual/src/40-cli-reference/45-mr.md` (replace)

````text
mr decode [OPTIONS] <mr1>...
```

### Flags

| Flag | Purpose |
|---|---|
| `<mr1>...` | The card's strings (one, or each chunk of a chunked card) |
````

````text
mr decode [OPTIONS] <mr1>...
```

### Flags

| Flag | Purpose |
|---|---|
| `<mr1>...` | The card's strings (one, or each chunk of a chunked card) |
| `--card <mr1>` | Another card of this set's chain, one card per value (a chunked card's strings in one value, separated by spaces); repeat for each card |
````

#### Edit T7: `docs/manual/src/40-cli-reference/45-mr.md` (insert-after)

````text
| `--compromised` | Declare this card's hot device lost or stolen (§7a): refuses unless --for-spend, which prints the destination rule |
````

````text
| `--card <mr1>` | Another card of this set's chain, one card per value (a chunked card's strings in one value, separated by spaces); repeat for each card |
| `--kits-updated <digest>` | The card's digest (16 hex digits), given only once every holder has told you that `mr verify --digest` passed at their kit: a member of an addendum or a successor needs it (not with --for-spend) |
````

#### Edit T8: `docs/manual/src/40-cli-reference/45-mr.md` (insert-after)

````text
| `--compromised` | Declare this card's hot device lost or stolen (§7a): refuses at every row |
````

````text
| `--card <mr1>` | Another card of this set's chain, one card per value (a chunked card's strings in one value, separated by spaces); repeat for each card |
| `--kits-updated <digest>` | The card's digest (16 hex digits), given only once every holder has told you that `mr verify --digest` passed at their kit: an address of an addendum or a successor needs it |
````

#### Edit T9: `docs/manual/src/40-cli-reference/45-mr.md` (insert-after)

````text
| `--beyond-horizon` | Answer an epoch beyond the heir's default scan |
````

````text
| `--card <mr1>` | Another card of this set's chain, one card per value (a chunked card's strings in one value, separated by spaces); repeat for each card |
````

#### Edit T10: `docs/manual/src/40-cli-reference/45-mr.md` (insert-after)

````text
| `--letters <L,…>` | The letters to print or check, comma-separated (default: every letter of the root's mask) |
````

````text
| `--card <mr1>` | With --check and a card: another card of this set's chain, one card per value (a chunked card's strings in one value, separated by spaces); repeat for each card |
````

#### Edit T11: `docs/manual/src/40-cli-reference/45-mr.md` (replace)

````text
| `--card <mr1>` | Another card of the bundle, scanned with the same keys or seeds (a chunked card's strings in one value, separated by spaces); repeat for each card. With `--card`, a card that cannot be read, or that its TLV keys with no `--network` given, is named by its place (``card 2: the mr1 checksum does not verify …``), the positional card being card 1. A value may hold a string typed in groups, with spaces or hyphens: it is read as the positional card is, so it is counted without them |
````

````text
| `--card <mr1>` | Another card of the bundle or of this set's chain, scanned with the same keys or seeds (a chunked card's strings in one value, separated by spaces); repeat for each card. With `--card`, a card that cannot be read, or that its TLV keys with no `--network` given, is named by its place (``card 2: the mr1 checksum does not verify …``), the positional card being card 1. A value may hold a string typed in groups, with spaces or hyphens: it is read as the positional card is, so it is counted without them |
````

#### Edit T12: `docs/manual/src/40-cli-reference/45-mr.md` (insert-before)

````text
## Root-mode texts
````

````text
## `mr procedure`

Print one procedure page by its name, or, with no name, the list of pages (fold J, slice
J1): the pages `mr --help` prints after its list of verbs, from the same text. A page's
name is its title in lower case, each run of characters other than a-z and 0-9 replaced by
one `-`. An unknown name is a usage error (exit 2): ``no procedure page is named
"<name>": run `mr procedure` for the list``. Its list, word for word:

```text
if-a-seat-s-key-is-in-doubt: If a seat's key is in doubt
the-offline-computer: The offline computer
choosing-a-root-passphrase: Choosing a root passphrase
the-first-sitting: The first sitting
when-create-refuses-a-root: When create refuses a root
when-a-day-0-check-fails: When a day-0 check fails
where-each-item-is-stored: Where each item is stored
restoring-from-the-root-plate: Restoring from the root plate
re-minting-a-lost-card: Re-minting a lost card
recovery-without-mr: Recovery without mr
rehearsing-the-root: Rehearsing the root
rehearsing-a-seed-s-passphrase: Rehearsing a seed's passphrase
a-forgotten-passphrase: A forgotten passphrase
an-heir-spending: An heir spending
for-a-co-signer: For a co-signer
for-an-heir: For an heir
the-journal: The journal
```

The three pages fold J adds, word for word as `mr procedure <name>` prints them (the
thirteen root-mode procedures and "If a seat's key is in doubt" are above):

### For a co-signer

```text
For a co-signer

You are a co-signer. When a new card of this set reaches you: check
it with `mr verify`, register it on your signer to sign with `mr
member … --for-spend --as policy` (your kit notes give the command),
and keep both cards. You never need `mr export`: it is the heir's tool
for finding funds.

When a newer card for this set reaches you: 1. Run `mr verify
NEW_CARD --card MR1_CARD --network NET --seeds "THEIR_SEEDS" --keys
THEIR_KIT_MK1_PLATES THEIR_KIT_SEAT_CHECKS`, with every card in your
kit as `--card` (one `--card MR1_CARD` each, MR1_CARD one quoted
value each, a chunked card's strings together), NET the network your
kit notes name, THEIR_SEEDS your seeds, each its words or its ms1
plate in one quoted value: those this kit holds and any new seed of
yours, or hot child's ms1 plate, that came with the new card,
THEIR_KIT_MK1_PLATES your kit's mk1 plates and those that came with
the new card (one quoted value each), and, where the kit sheet that
came with the new card gives your kit no `--seat-check` value, the
`[fingerprint/path]xpub` record of each of your seats that a shape of
the new card uses, at that seat's path on the new card (the "seat
@<i> (letter <L>): origin path" line of that kit sheet): your
signer's for a seat your seed fills, and the hot device's for the hot
seat (one quoted value each),
leaving `--keys` out when there is none,
and THEIR_KIT_SEAT_CHECKS the `--seat-check` arguments your kit's
notes give and those the kit sheet that came with the new card gives,
each with its flag: it must say the new card belongs to
your set, and whether your seat is still live on it. 2. Put it in
your kit, and keep the older card too: late deposits can still arrive
on it. 3. Tell the sender it is in your kit.

If a shape shows no funds: it may have been moved to a newer card
that still uses your seed. Do not destroy any seed or plate because a
balance is zero; ask the card's creator or check the journal.
```

### For an heir

```text
For an heir

You are an heir. `mr export`, given every card in this kit with
`--card`, prints watch-only descriptors and the `scantxoutset` calls
that find funds on every card, retired cards included. Old cards and
plates may still hold funds: run it before you discard anything.

If a shape shows no funds: it may have been moved to a newer card
that still uses your seed. Do not destroy any seed or plate because a
balance is zero; ask the card's creator or check the journal.
```

### The journal

```text
The journal

Keep a journal: a paper notebook in which you write, by hand, one
dated entry for each event below. Keep it with your kit notes and a
copy of the card, apart from the root plate.

Write an entry when: a card is made (at the end of the sitting), and
when each kit is set up; a kit's `mr verify --digest` or `mr verify`
passes, on any card; an addendum is engraved; a card is mailed to a
holder ("mailed DIGEST_8 to HOLDER, DATE"), and when that holder
tells you `mr verify --digest` passed ("confirmed DIGEST_8 by HOLDER,
DATE"); every kit holds a new card (the day you first give
`--kits-updated`); a successor is made; every kit is updated; each
sweep is done; a card is retired; a retired card is removed (only once
`mr export` with every card of the set finds nothing in its swept or
dropped shapes); the first deposit to each shape is made (the card and
shape, the member, and, if you wish, the amount; never an address or a
transaction id).

Each entry: the date (UTC); the event; the cards, by set id and card
digest (the first 8 characters are enough); the kits or places, by the
names your kit notes use; what was done, by the `mr` verbs run, never
their secret inputs; the result: passed, or failed and what happened
next; the next step and when it is due; your initials.

Never write in it: seed words or any part of them; an ms1 plate's or
the root plate's string; any passphrase, or a hint to one; an xprv or
an mk1 plate's string; where the root plate is kept (you may write
"root plate checked", never where).
```

### Synopsis

```sh
mr procedure [OPTIONS] [name]
```

### Flags

| Flag | Purpose |
|---|---|
| `[name]` | The page's name, as `mr procedure` lists it; none: the list |
| `--network <NETWORK>` | Network: main (default; `mainnet` is accepted too), signet, testnet or regtest [default: main] |

---

## Later cards (fold J, slice J1)

An **addendum** (`mr create --addendum-to`) adds shapes and seats to a set in its room; a
**successor** (`mr create --supersedes`, with `--replace @<i>` for each seat it replaces, or
`--room` and `--shapes` for a full move) replaces a base card. `decode`, `verify`, `member`,
`address`, `current` and `child --check` take the other cards of the chain with `--card <mr1>`
(one card per value, a chunked card's strings in one value); `export`'s `--card` carries them
too. `member` and `address` hand out an address of a later card only with `--kits-updated
<digest>`; `member --for-spend` never needs it. The texts below are printed word for word,
`<x>` filled by `mr`, CAPITALS by you.

**The room line** (AT1; `decode` and `verify` on stdout after the card digest, the hand-out verbs, `current` and `export` first on stderr; AT2 on an addendum):

```text
this set may have addenda: <r> slots of room are free; an addendum card, if one exists, names set <set id>; keep every card of this set together in every kit and give each to `mr` with `--card`
```

```text
this set may have more addenda: <r> slots of room are free; an additional addendum card, if one exists, names set <parent set id>; keep every card of this set together in every kit and give each to `mr` with `--card`
```

**`decode`'s link line** of a successor, then of an addendum:

```text
successor of card <pred digest> (set <pred set id>)
```

```text
addendum of set <parent set id>: chain slots <σ_base> … <σ_last>, new seats <list>
```

**The gate** (AT3; `member` and `address` hand-outs of a later card, exit 1):

```text
every kit must hold the card with digest <d> before an address is taken from it: an heir whose kit lacks it never finds these funds. Give `--kits-updated <d>` only after every holder has told you that `mr verify --digest <d>` passed at their kit; mailing the card is not enough. To register this card on a signer to sign, run `mr member` with `--for-spend --as policy` instead: it needs no `--kits-updated`. To watch this card's funds, import the descriptors `mr export` prints, given every card of this set with `--card`: your node hands out no address from them, so that needs no `--kits-updated`
```

**A retired card's hand-out** (AT6, exit 1):

```text
card <d> is retired: successor <d'> replaces it; take addresses from the successor (`--kits-updated <d'>`)
```

**Reading a chain**: the not-linked refusal, two successors of one card (AT7; `export`, `member --for-spend`, `decode` and `current` warn and go on), and AT10 (an addendum given without its parent card):

```text
card <d new> names <x>, which was not given: give every card of this set with `--card`; if you did, it is not a later card of this set: ask the sender
```

```text
card <d new> names no card given: it is not a later card of this set; ask the sender
```

```text
two successors of card <d>: <d1> and <d2>; a set has one live chain: give only the cards of this set's chain, and ask the creator which successor is live
```

```text
seat @<i>'s plate carries no stub of this addendum's shapes: it was minted for the parent card; give the parent card with `--card`
```

**`verify`'s seat lines** (AT11 on every run with `--seeds` or `--keys`; AT12 in a chain run; an addendum's parent seat that no shape of it uses needs no key):

```text
seat @<i> (letter <L>): sits in shape <k>
```

```text
seat @<i> (letter <L>): sits in shapes <list>
```

```text
seat @<i> (letter <L>): sits in no shape of this card
```

```text
card <d new> is the successor of card <d old>: it belongs to your set
```

```text
card <d new> is an addendum of card <d old>: it belongs to your set
```

```text
seat @<i> (letter <L>): still live on card <d live>, in shapes <list>
```

```text
seat @<i> (letter <L>): replaced on card <d live>; your seed still spends card <d old>'s funds until they are swept: keep it
```

```text
seat @<i>: in no shape of this card, which needs no key there; check this seat's seed or plate with a card that uses it
```

**`export` on a chain** (its descriptors are imported inactive; AT13, AT75):

```text
live card: <d> (set <set id>)
```

```text
retired card: <d> (set <set id>), replaced by <d'>
```

```text
carried shape: shape <k> (id <id>) of card <d> is shape <j> of card <d'>: the same addresses, scanned on both cards
```

```text
if a scan below finds nothing in a shape: the shape may have been moved to a newer card that still uses your seed. Do not destroy any seed or plate because a balance is zero; ask the card's creator or check the journal
```

```text
the descriptors below are imported inactive ("active": false): your node watches them and hands out no address from them. Take addresses only with `mr address`, which on an addendum or a successor needs `--kits-updated` and that card's digest
```

**`current` on a later card**:

```text
this card is a later card: `mr address` and `mr member` take addresses from it only with `--kits-updated <d>`, once every holder has told you that `mr verify --digest <d>` passed at their kit
```

**What `create` prints for a later card**: no address, AT4 per shape in its place; AT5 per shape and seat; then, on a successor, AT14:

```text
no address is printed for this card yet. Once every holder has told you that `mr verify --digest <d>` passed at their kit (mailing the card is not enough), take addresses with `mr address <card strings> --network <net> --shape <k> --epoch E --slot S --index I --seeds 
```

```text
to sign for shape <k> with the signer holding seat @<i> (letter <L>), register its policy: `mr member <card strings> --network <net> --shape <k> --epoch 0 --slot 0 --for-spend --as policy --height H --time T --seeds 
```

```text
old set <old set id>, replaced by <d>: take no address from it; keep until `mr export` with the whole chain finds nothing in its swept or dropped shapes
```

**Kit notes** of a card with room above 0 and of every later card carry the room line, the newer-card steps (AT53, see "For a co-signer" above) and AT54:

```text
If a shape shows no funds: it may have been moved to a newer card that still uses your seed. Do not destroy any seed or plate because a balance is zero; ask the card's creator or check the journal
```

---

````

#### Edit T13: `docs/manual/tests/cli-subcommands.list` (insert-after)

````text
mr child
````

````text
mr procedure
````

#### Edit T14: `docs/manual/src/40-cli-reference/45-mr.md` (insert-before)

````text
### Exit codes
````

````text
With `--card`, a card that cannot be read is named by its place (`card 2: the mr1 checksum does not verify ...`), the positional card being card 1. This holds for `decode`, `verify`, `member`, `address`, `current`, `child` and `export`.

````

#### Edit T15: `docs/manual/src/40-cli-reference/45-mr.md` (replace)

````text
seat's xpub text and seat check and naming the seats filled only from
````

````text
seat's xpub text and seat check (the seat check is left out of a seat's note when the run holds no key for some seat the policy uses, and for a card-only seat the note ends at "by design") and naming the seats filled only from
````

### Step 13: the draft PRs and the hand-off

Each block is one Bash call: one `&&` chain that starts with an explicit
`cd`, so a failure stops it; a block whose last expected line does not
print has failed: stop and ask. Hashes and URLs are read from git or from
files under `target/gate/`, never copied by hand. The two PR bodies'
fixed texts sit between marker lines at the end of this step.

1. **The mr PR.**

   ```sh
   cd /scratch/code/shibboleth/mr-fold-j1-build && RED=$(git rev-parse --short=8 "$(git log -1 --format=%H --grep='^RED: fold J slice J1')") && LAST=$(git rev-parse --short=8 "$(git log -1 --format=%H --grep='^GREEN P: fold J slice J1')") && CLOSE=$(git rev-parse --short=8 "$(git log -1 --format=%H --grep='^fold J slice J1: bookkeeping and phase-close gate')") && test ${#RED} -eq 8 && test ${#LAST} -eq 8 && test ${#CLOSE} -eq 8 && { awk '/^<!-- mr-pr-body -->$/{f=!f;next} f' design/PLAN_build_fold-j1.md && printf '\n**How:** RED `%s`, nine GREEN commits W to P (last `%s`), close `%s` (plan `design/PLAN_build_fold-j1.md`). The phase-close gate, from the close commit:\n\n' "$RED" "$LAST" "$CLOSE" && git log -1 --format=%B "$CLOSE" | sed -n '/^Phase-close gate/,/^regtest/p' | sed 's/^/    /' && printf '\n%s\n' 'Toolkit manual PR: (added in step 13.2)'; } > target/gate/pr-body.md && cat target/gate/pr-body.md
   ```

   Expected: the fixed text, the **How** line with three 8-digit hashes,
   the gate lines from `Phase-close gate` to `regtest`, then the
   placeholder line. Append to `target/gate/pr-body.md`, with your
   file-editing tool, a blank line and the PR attribution lines your
   system reminder gives ("End pull request descriptions with:"). Then:

   ```sh
   cd /scratch/code/shibboleth/mr-fold-j1-build && grep -q '^Toolkit manual PR: (added in step 13.2)$' target/gate/pr-body.md && gh pr create --repo bg002h/mnemonic-refugium --draft --base master --head build/fold-j1 --assignee bg002h --title "build: fold J slice J1 (addendum and successor cards)" --body-file target/gate/pr-body.md > target/gate/mr-pr-url.txt && cat target/gate/mr-pr-url.txt
   ```

   Expected: one line, the new PR's URL.

2. **The toolkit PR, then its link in the mr PR.**

   ```sh
   cd /scratch/code/shibboleth/mr-fold-j1-build && test -s target/gate/mr-pr-url.txt && { awk '/^<!-- manual-pr-body -->$/{f=!f;next} f' design/PLAN_build_fold-j1.md && printf '\nmr PR: %s\n' "$(cat target/gate/mr-pr-url.txt)"; } > target/gate/manual-pr-body.md && cat target/gate/manual-pr-body.md
   ```

   Append the attribution lines to `target/gate/manual-pr-body.md` as in
   13.1. Then:

   ```sh
   cd /scratch/code/shibboleth/mt-mr-fold-j1-manual && W=/scratch/code/shibboleth/mr-fold-j1-build && grep -q '^mr PR: https://' $W/target/gate/manual-pr-body.md && gh pr create --repo bg002h/mnemonic-toolkit --draft --base master --head build/mr-fold-j1-manual --assignee bg002h --title "manual: mr chapter, refugium fold J slice J1" --body-file $W/target/gate/manual-pr-body.md > $W/target/gate/manual-pr-url.txt && cd $W && sed -i "s|^Toolkit manual PR: (added in step 13.2)\$|Toolkit manual PR: $(cat target/gate/manual-pr-url.txt)|" target/gate/pr-body.md && grep -q '^Toolkit manual PR: https://' target/gate/pr-body.md && gh pr edit "$(cat target/gate/mr-pr-url.txt)" --repo bg002h/mnemonic-refugium --body-file target/gate/pr-body.md
   ```

   Expected: the last line is the mr PR's URL. Then close FOLLOWUPS (17)
   with the toolkit commit (edits M1, M2):

   ```sh
   cd /scratch/code/shibboleth/mr-fold-j1-build && TKPR=$(sed -E 's|.*/pull/([0-9]+).*|\1|' target/gate/manual-pr-url.txt) && TKSHA=$(git -C /scratch/code/shibboleth/mt-mr-fold-j1-manual rev-parse --short=8 HEAD) && RED=$(git rev-parse --short=8 "$(git log -1 --format=%H --grep='^RED: fold J slice J1')") && GP=$(git rev-parse --short=8 "$(git log -1 --format=%H --grep='^GREEN P: fold J slice J1')") && python3 scripts/plan-edits.py design/PLAN_build_fold-j1.md --step M --subst TKPR=$TKPR --subst TKSHA=$TKSHA --subst RED=$RED --subst GP=$GP && python3 scripts/trace-quote-check.py && git add design/FOLLOWUPS.md && git commit -m "fold J slice J1: FOLLOWUPS (17) closed by toolkit PR $TKPR" && git push && echo m-pushed
   ```

   Expected: `plan-edits: applied 2 edit(s) of step M to 1 file(s)`, the
   quote check's line, `m-pushed`. (Add your attribution lines to the
   commit message with a second `-m`.)

#### Edit M1: `design/FOLLOWUPS.md` (replace)

````text
  - **(17)** the toolkit manual's `mr` chapter in lockstep (bg002h/mnemonic-toolkit `docs/manual/src/40-cli-reference/45-mr.md`): new flags, `mr procedure`, AT19 in place of the four "(fold J)" `--room` texts, the three pages, the later-card texts: `owed-to-build`.
````

````text
  - **(17)** the toolkit manual's `mr` chapter in lockstep (bg002h/mnemonic-toolkit `docs/manual/src/40-cli-reference/45-mr.md`): new flags, `mr procedure`, AT19 in place of the four "(fold J)" `--room` texts, the three pages, the later-card texts: `resolved <TKSHA>` (bg002h/mnemonic-toolkit PR <TKPR>).
````

#### Edit M2: `design/FOLLOWUPS.md` (replace)

````text
- **Owning phase:** the fold J J1 build.
- **Status:** `owed-to-build` for (17) only (the toolkit manual, closed by step 13's edit M1); every other line `resolved` by its GREEN commit (RED <RED>, last GREEN <GP>)
````

````text
- **Owning phase:** the fold J J1 build.
- **Status:** `resolved` (RED <RED>, last GREEN <GP>; (17) by bg002h/mnemonic-toolkit PR <TKPR>, <TKSHA>)
````

2b. **CI on both heads** (RULES "Build gate = full CI": the macOS and
   regtest jobs cannot run here; plan review r1 s11-13 I-3).

   ```sh
   cd /scratch/code/shibboleth/mr-fold-j1-build && gh pr checks "$(cat target/gate/mr-pr-url.txt)" --watch --fail-fast > target/gate/mr-ci.log 2>&1; echo "mr-ci exit $?"; gh pr checks "$(cat target/gate/manual-pr-url.txt)" --watch --fail-fast > target/gate/manual-ci.log 2>&1; echo "manual-ci exit $?"
   ```

   Expected: `mr-ci exit 0` and `manual-ci exit 0` (every check of each PR
   passed). Any other result: stop and ask; the PRs stay draft.

3. **Final check: both branches clean, pushed and in draft PRs.**

   ```sh
   cd /scratch/code/shibboleth/mr-fold-j1-build && T=/scratch/code/shibboleth/mt-mr-fold-j1-manual && git fetch -q origin && git -C $T fetch -q origin && test -z "$(git status --porcelain)" && test -z "$(git -C $T status --porcelain)" && test "$(git rev-parse HEAD)" = "$(git rev-parse origin/build/fold-j1)" && test "$(git -C $T rev-parse HEAD)" = "$(git -C $T rev-parse origin/build/mr-fold-j1-manual)" && test "$(gh pr view "$(cat target/gate/mr-pr-url.txt)" --repo bg002h/mnemonic-refugium --json isDraft,headRefOid --jq '"\(.isDraft) \(.headRefOid)"')" = "true $(git rev-parse HEAD)" && test "$(gh pr view "$(cat target/gate/manual-pr-url.txt)" --repo bg002h/mnemonic-toolkit --json isDraft,headRefOid --jq '"\(.isDraft) \(.headRefOid)"')" = "true $(git -C $T rev-parse HEAD)" && echo branches-clean-and-pushed && cat target/gate/mr-pr-url.txt target/gate/manual-pr-url.txt
   ```

   Expected: `branches-clean-and-pushed`, then the two URLs.

4. **Hand-off.** Write the status file (create it, or replace its seven
   lines) and push it:

   ```sh
   cd /scratch/code/shibboleth/refugium-coordinator/coordinator && git pull -q && W=/scratch/code/shibboleth/mr-fold-j1-build && F=status/mr-fold-j1-build.md && printf '%s\n' "# mr-fold-j1-build" "Repo / branch / head: mnemonic-refugium / build/fold-j1 / $(git -C $W rev-parse --short=8 HEAD)" "PR: $(cat $W/target/gate/mr-pr-url.txt) (draft); toolkit manual: $(cat $W/target/gate/manual-pr-url.txt) (draft)" "State: ready for review" "Next step: the coordinator runs the whole-diff review (Opus), the folds and the offer" "Waiting on: the coordinator" "Updated: $(date -u '+%Y-%m-%d %H:%M UTC')" > $F && grep -q '^State: ready for review$' $F && git add $F && git commit -m "status: mr-fold-j1-build ready for review" -- $F && git push origin coordinator && echo status-pushed
   ```

   Expected last line: `status-pushed`.

The coordinator runs the whole-diff review on Opus, the folds and the
offer; the implementer stops after step 13.4 and waits.

#### The fixed texts of step 13

<!-- mr-pr-body -->
**Before:** an `mr1` card could not be followed by a later card: the successor and addendum flags were reserved and refused, no verb read a chain of cards, and a change after the first card meant a new seed set.

**After:** fold J slice J1 (spec §3 *Shapes*, §5d, §7): `create --addendum-to` makes an addendum (new shapes and seats in the set's room) and `create --supersedes` a successor (carry-over or room), with the hot seat's rules, the kit sheets of a later card, AT4, AT5 and the orders; `decode`, `verify`, `member`, `address`, `current`, `child --check` and `export` read a chain given with `--card` (links, live and retired cards, AT1-AT3, AT6-AT13, AT74, AT75, the chain-wide checks, the stub check across a chain, an addendum's unused parent seats); kit notes carry AT1/AT2, AT53, AT54 and AT5; `mr procedure` prints the pages. A first card's bytes, set id, digest and display ids are unchanged.
<!-- mr-pr-body -->

<!-- manual-pr-body -->
**Before:** the `mr` chapter described `--room` as "(fold J)" and had no later cards, no `--card` on the reading verbs, no `--kits-updated`, and no `mr procedure`.

**After:** the chapter carries AT19 as `--room`'s help, the new flags in each verb's table, the later-card texts and the `mr procedure` section with its three pages, as `mr` builds them (refugium fold J slice J1).

**How:** the step T edits of bg002h/mnemonic-refugium `design/PLAN_build_fold-j1.md`, applied by its `scripts/plan-edits.py`; `make lint MR_BIN=<the build's mr>` (markdownlint, cspell, lychee, the `mr` flag coverage, glossary, index, root-shaped) passes, and `ci/doc-flag-lint.test.sh` passes.
<!-- manual-pr-body -->

## 6. Stop and ask

Stop, write what you saw in the status file, and ask Brian, never
choosing, when:

1. any expected output of §5 differs (a count, an exit, a line, an edit
   that does not apply, a FAIL a step does not explain);
2. a TRACE row cannot be written as its text says (§4.1), or a row homed
   at or before the current step fails for want of a later step's work
   (§4.2);
3. a behaviour the spec and this plan both leave open turns up (two
   readings of a sentence, an undecided order, a text with no home in
   `chain_text`): name it, with the readings;
4. a GREEN change would alter a first card's bytes, set id, digest or
   display ids (`fj1_first_card_bytes_unchanged`), or any existing test
   other than those the plan names (the four RED changes of step 1.7, the
   re-pins of steps 7 to 10 (procedure P.6), the closed list of D12, the
   two help tests of D6);
5. a J2 or J3 item seems needed (`--root-letters`, `--root-first-card`,
   `mr lost-or-stolen`, AT17's way out, AT18 whole, §5e/§5f texts);
6. the toolchain, `mk`, Bitcoin Core v31.1 or the toolkit's `origin/master`
   is not as §1 and step 12 say;
7. a question of §3.2 has no `ANSWERED` line (step 0).
8. at step A, apply FOLLOWUPS `mr-fold-j1-addendum-r2-creator-hot-only`
   (decided text and leg, no stop-and-ask) with A-4 change (4).

STOP 2 Q2 and STOP 3 rulings (Brian 2026-10-15), which S-2 and S-3 read with:

- A room successor treats a `--replace` seat exactly as a carry-over
  successor treats a replaced seat: its kept letter is open (so
  `--word1 @<h>=...` names the new seed), AT88, AT15 and AT77 apply to it
  (AT77 prints for it as for any replaced seat), and the AT89 kept-seat
  fingerprint test does not apply to it. AT89 still applies to every seat of
  a room successor not in `--replace`. `--replace` of the hot seat beside
  `--room` keeps AT81's existing behaviour.
- A `--replace @i` of a seat the room successor drops (a chain seat above
  `max(kept)` that the shapes file leaves out) is ignored for the new card:
  no letter, AT88, AT15 or AT77 for it. The seat still prints its AT89
  dropped line ("seat @i (letter L): dropped by this card") and the run
  exits 0. Every loop over `replace` that indexes per-new-card-seat data
  skips such seats. Build test (not a TRACE row):
  `fj1_succ_room_replace_dropped_seat_ignored` in `fj1_succ.rs`.

STOP 4 ruling (Brian 2026-10-15): in the second legs (the ones that pass
`--seeds`) of `fj1_hot_at17_new_child_seated_parent` and
`fj1_hot_at80_seatless_no_free_letter`, "exactly" means exactly but for the
"seed N read as <language>: <words>" lines (test helper
`stderr_is_but_seed_prints`); `Report::write` and every verb's output are
unchanged.

STOP 5 rulings (Brian 2026-10-15), all option 1, which V reads with:

- Q1, `fj1_read_room_line_handout_stderr`: AT1 is the first stderr line other
  than the "seed N read as <language>: <words>" lines (test helper
  `first_line_but_seed_prints`); `Report::write` is unchanged.
- Q2, `fj1_decode_report_carried_and_swept`: the row counts stdout lines
  starting `shape 2 (id <idSA2>): ` (with the colon: report lines only) and
  wants 1; the per-shape heading `shape 2 (id <idSA2>)` is not counted.
- Q3, `fj1_export_at75_and_inactive`: both runs get `--history` (so
  `importdescriptors` is printed); every other assert of the row is unchanged.
- Accepted: with `--card` given, a card read refusal in `read_chain_cards`
  carries the prefix "card <n>: " (positional card = card 1), as `export`'s
  does; without `--card` the refusal is unprefixed, as today.

STOP 6 rulings (Brian 2026-10-15, "I accept your recommendations"), which X reads
with; the exact code and instructions are in
`design/agent-reports/build-fold-j1-stop-6-recommend.md`:

- Q1 (Critical), option 3 extended: `Bip388Policy::into_card_seats` (mr-codec)
  gives a non-identity shape's policy card seat numbers and the card's own seat
  checks; the identity branch is unchanged; `member.rs` maps no numbers. When a
  policy seat's check is empty (the run lacks a used seat's key), `member`
  prints `seat @{c}: xpub text {xpub}` with no seat-check clause, and for a
  card-only seat the note ends at "by design" with no "; compare its seat check
  ..." clause.
- Q2, option 1: the cross-card stub rule (`other_stubs`, `parent_missing`, the
  unused-seat fingerprint lookup) applies only to cards in the checked card's
  linked group (`Chain::read_all(cards).groups()`).
- Q3, option 1: `m11_verify_vec_swapped_map`'s "letter" assertion ignores the
  AT11 lines (`): sits in `).
- Q4: `fj1_kit_sheet_new_kit_keyed` reads the `verify` report on stdout and
  asserts a non-zero `mk encode` exit; TRACE's row text is corrected.
- Q5, option 1: `fj1_add_kit_sheet_new_kit_part` drops its `p0 == n.plate(0)`
  assertion.
- Q6: Eve's @1 plate in `fj1_add_at4_runs` is `hne.plate(1)`.

STOP 8 rulings (Brian 2026-10-15, "I accept your recommendations"), which K
reads with; the exact code and instructions are in
`design/agent-reports/build-fold-j1-stop-8-recommend.md`:

- Q1, option 2 (test): `fj1_kit_upgrade_room_lines` is the plan's own code
  (kit `alice` of `Up::new(OH)`, with and without `--room 4`); `kit_notes` is
  added to `fj1_common`.
- Q2 (Important, code): a later card's co-signer or open-heir kit keeps the
  check line and `NOFP_LETTER_NOTE` for a kept seed
  (`seeded = holds_seed || (card.later.is_some() && !closed &&
  !filled.is_empty())`, the passphrase block unchanged), and the own-seat
  device-record lines skip `card.unused` seats; K.4's leg is added to
  `fj1_kit_addendum_check_line_names_parent`.
- Q3, option 1 (test): `fj1_kit_at53_runs` changes Carol's first value only
  and asserts "not `--seat-check` value 1".
- Q4, option 2 (test): `fj1_common::lines_starting` replaces `lines_with` at
  `fj1_add.rs` (five calls) and `fj1_succ.rs` (one call) for the AT5 lines.
STOP 9 rulings (Brian 2026-10-15), which K reads with; the exact code and
instructions are in `design/agent-reports/build-fold-j1-stop-9-recommend.md`:

- Leg 1 (Important, code; option 1 narrowed to records): a plan X4 defect,
  other-card seating ran as `Export`, so a record at another card's seat path
  was refused with `export`'s wording. X4's inner seating takes records as the
  run's verb (`SeatingInputs::record_verb`, set by `seat::other_cards_checks`,
  whose new `verb` parameter `verify` passes as `Verify`, `member` as its own
  verb and `address` as `Address`). No test text changes.
- Leg 2 (option 3, TRACE and test): the leg of
  `fj1_kit_addendum_check_line_names_parent` that left out G's @3 plate keeps
  `--card <AP>` (without it `verify` refuses the chain gap first, AT74); TRACE's
  leg text and the test say so.

STOP 10 ruling (Brian 2026-10-15): in `fj1_first_card_outputs_gain_only_j1_lines`
the guard's gain-only rule admits exactly six lines besides J1's, the STOP 6 Q1
seat-check notes ("seat @<i>: xpub text ...; seat check sc:...", stderr) of
`j3/member` (four) and `j4/member` (two); the row lists each (run, base line,
head line) in `SEAT_CHECK_LINES` and checks each new value against the card's
`verify --seeds` seat check; `fj1_base/runs.json` is not edited.

STOP 11 rulings (Brian 2026-10-15), which step 12 reads with; the question is
`design/agent-reports/build-fold-j1-stop-11.md`:

- Prefix (the STOP 5 accepted prefix): T11's new text for `export`'s `--card`
  row is the build's help text followed by master's sentences on the prefix
  and on a string typed in groups, word for word as on master line 4599. One
  prose paragraph (edit T14) is added to the `mr` chapter after the
  Conventions table: "With `--card`, a card that cannot be read is named by
  its place (`card 2: the mr1 checksum does not verify ...`), the positional
  card being card 1." then "This holds for <verbs>.", the verbs being exactly
  those whose code prints the prefix, found by measurement (a valid positional
  card, a `--card` value with a broken checksum, stderr starting "card 2: "):
  `decode`, `verify`, `member`, `address`, `current`, `child` and `export`
  (`create` prints "`--card` value 1: ", so it is not listed). No `--help` text
  changes.
- No-key text (the STOP 6 Q1 text): edit T15 inserts, in the `member`
  paragraph after "printing on stderr each seat's xpub text and seat check",
  ` (the seat check is left out of a seat's note when the run holds no key for
  some seat the policy uses, and for a card-only seat the note ends at "by
  design")`.
- Both new wordings are appended to `design/WORDING_REVIEW.md` (J1-W32,
  J1-W33), citing STOP 11. Step 12 now applies 15 edits (T1 to T15).

## 7. Gate coverage

**What the author ran** (scratch worktrees under
`/scratch/code/shibboleth/`, never `/tmp`, removed after; toolchain
1.85.0, `clippy 0.1.85`):

- **Every edit block applies, in order, on this plan's branch head**
  (`a3897a77`, master `53113fef` plus this PR's spec commit): step 1's L,
  the Header literal script (`total 20`), D, R, E and U (`applied 1`, `31`,
  `24`, `8`, `1` edits), the identity script (`wrote … (6 cards)`); then W
  (31), C (10), the corpus command (exactly
  `m4_hdr_vec_successor_flag_refused.json` changed), A (12, after its
  `touch`), S (1), H (4), V (16), K (4), P (15, after its `touch`), the
  pages generator (`pages exit 0`); then B (43, with placeholder hashes)
  and M (2). Y and Z were checked to apply in U's place.
- **It compiles at every stage**: `cargo build --locked --all-targets`
  with no error after step 1, after step 3, and with every edit block of
  steps 4 to 10 applied on top (their bodies `todo!()`): only unused-code
  warnings of the prose steps and the six empty row files remain.
- **Step 1 (RED), measured** with the codec rows, the guard and procedure
  rows and the fixtures (the six implementer files empty): fmt clean;
  clippy clean but for the six empty files' unused `use`; the base capture
  `capture exit 0`, `cards.json` 3,373 bytes, `runs.json` 674,594 bytes
  (the same sizes step 10's author measured); `MR_REQUIRE_TOOLS=1 cargo
  nextest run`: `3766 tests run: 3733 passed, 33 failed, 34 skipped`, the
  failures being the four existing tests of step 1.7 and J1 rows only;
  `fj1_first_card_bytes_unchanged` passes.
- **Steps 2 and 3 (W, C), measured**: after their edits and the corpus
  command, `3766 tests run: 3756 passed, 10 failed, 34 skipped`; the run
  check prints `step-ok` (every W and C row passes, no other test fails;
  the 10 failures are rows homed at P); `cargo fmt --check` clean; `cargo
  test --locked --doc` ok; `fold-j1-identity.py --check` and
  `fold-i-identity.py --check` match. The identity script reproduces fixture
  N's set id `90ecb16b70a1bf19`, digest `f79525197a3787c2` and display
  ids `1160cd94`, `8ab2d409`, measured from `mr create` at `53113fef`.
- **Step 10's rows**: with steps 1 to 10's edit blocks applied and the
  pages generated, the nine `fj1_proc.rs` rows pass (`9 tests run: 9
  passed`).
- **TRACE** (re-measured by the review r1 STOPs fold): after every TRACE
  edit (D, R, E, U, B, M), `trace-quote-check`: `4049 rows with a Quote
  column … 0 new, 194 allowlisted; 0 stale allowlist entries; 0
  unparsed`; step 1.6's script turns the Total 3,054 into 3,248 and the
  row count check prints `194`; §2's item check prints `37 True`; §4.2's
  filter counts W 17, C 3, A 20, S 40, H 23, V 31, X 42, K 8, P 10 rows
  (194), and §4.3's 194 names are exactly TRACE's FJ1 rows.
- **The review r1 STOPs fold's prose snippets** (S-3 item 9's `slots_of`
  arm and `(s_total, base0)` block; A-4 items 12 and 13; K.4's block and
  `needs_consent`): inserted with every block of steps L to P applied
  (K.4's `chain_cards`/`at5_lines` stood in), `cargo build --locked
  --all-targets` exit 0; clippy 0.1.85 `-p mr-codec --all-targets -D
  warnings` exit 0, `-p mr-cli` only the skeleton's dead-code and
  unused-import errors; each snippet is rustfmt's form (found verbatim in
  the formatted file); `grep -n 'a\.no_fingerprints'` prints 5 lines; every
  non-J1 test: `3736 tests run: 3725 passed, 11 failed`, the same 11, and
  item 13's debug assertion fired on none. NR (`fj1_succ_carry_over_makes_successor`'s
  STOP 1 leg) made at `53113fef`: "slot table (the `--slots` rows file): 2
  slots", its shape 1 table `Rows`.
- **The J1-PLAN-OPEN fold** (2026-10-15, on `670373bc` with the fold's
  edits; a scratch worktree under `/scratch/code/shibboleth/`, removed
  after): every edit block applies in order: L 1, the Header script
  `total 20`, D 31, R 43, E 8, U 1; W 31, C 10, A 18, S 1, H 8, V 16, K 4,
  P 15 (after its `touch`), the pages generator `pages exit 0`, then B 43
  and M 2 (placeholder hashes). `cargo build --locked --all-targets` exits
  0 with every block applied and the fold's prose snippets inserted where
  they say (A-4 items 10 and 11 in `create.rs`; V8's in `member.rs`,
  `address.rs`, `current.rs` and `export.rs`, with `cards` and `all`
  stood in by one-line bindings, since V4, V5 and V7.1 are prose); `cargo
  fmt --check` is clean on every new edit block's code and on the snippets
  as printed. A probe on that build: with NT's and an AQ-shaped card's
  evaluators as each other's set peers, `guard::e_hi` gives 46 at the tip
  and 45 at the tip less 180 days for NT's shape 0 (23 and 23 alone) and
  0 for NT's shape 1; `beyond_horizon_verdict` passes epoch 45 and refuses
  46 with "epoch 46 is beyond the heir's default scan: e_hi = 45 at the
  tip less 180 days (horizon 20 years)"; `current::answer` at a 30-year
  lead answers epoch 34 (23 alone); `fj1_common::nt()` and `hsp()` run
  (HSP: one string, no fingerprint, hot entry E/24/0, child letter G).
  Every non-J1 test (`cargo nextest run --locked -E 'not test(/fj1_/)'`)
  on that build: `3736 tests run: 3725 passed, 11 failed`, the same 11
  failures as the same apply of the plan before the fold (golden outputs
  that step 10's re-pin and the prose steps change), none new.
- **The toolkit**: step 12's 15 edits apply to `origin/master` `68a4de1e`
  (`applied 15 edit(s) of step T to 2 file(s)`); every flag of every
  verb's `--help` (the build above) is in its section; `make lint
  MR_BIN=<that build's mr> MK_BIN MS_BIN MD_BIN=/scratch/cache/ci-tools/bin/…`
  `[lint] OK`; `ci/doc-flag-lint.test.sh`: `12 passed, 0 failed`.
- **D1's measurement**: the one-card analogue of AT53's hot-seat record at
  HN (§3.1 D1), now a leg of `fj1_kit_at53_record_where_sheet_gives_no_value`.
- **Citations**: the 31 `grep -cF` lines of step 0 each print `1` at
  `53113fef`.

- **The J1 build addendum** (2026-10-15, owner rulings U1 to U8;
  `design/PLAN_build_fold-j1-addendum.md`; a scratch worktree off
  `53113fef`, removed after): every edit block applies in order: L 1, the
  Header script `total 20`, D 31, R 44, E 8, U 1, the identity script (6
  cards), step 1.6 (3054 → 3248, then `194`); W 31, C 10, A 20 (10 files),
  S 1, H 9, V 16, K 4, P 15, `pages exit 0`, B 43 and M 2 (placeholder
  hashes); `trace-quote-check` 0 new, 194 allowlisted, 0 stale. Build,
  fmt, rustdoc and clippy (`-p mr-codec`) exit 0 with the blocks alone and
  with A-4 item 6's `check_roles` snippets inserted (change (1) as U7
  writes it); every non-J1 test: `3736 tests run: 3725 passed, 11
  failed`, the same 11. Two scratch probes (not kept): U7's text from
  `build_kits` on a card whose hot entry is moved to `chain_hot`, and its
  remedy accepted; U6's <u> read from `mr verify` of a fully keyed
  `upgrade` card: `--seat-check <u>` exit 0, its last character changed
  exit 1. Re-run with the addendum's STOP 1 and 2 folded (owner
  2026-10-15): the same counts and exits, `check_roles` change (4)
  inserted; a probe gave change (4)'s text on an addendum with and without
  a base hot entry, and today's on a first card. Re-run with addendum
  review r1's I-1 and I-2 folded: the same counts and exits; a scratch
  probe through `Failure::from` printed the role legs' `mr:` lines exactly
  as the rows pin them.

**What these checks did NOT cover** (each is a reviewer's or the build's):

- **Prose steps.** The function bodies of steps 4 to 8 (A, S, H, V, X)
  and step 9's K.4 are prose: no compiler saw them, so their edit blocks
  were applied and built on top of `todo!()` bodies only, and no row of
  those steps was run against a GREEN build. Rows homed at A, S, H, V, X
  and K are first run by the implementer.
- **The six implementer-written CLI test files** (`fj1_read`, `fj1_gate`,
  `fj1_add`, `fj1_succ`, `fj1_hot`, `fj1_kits`): their rows are TRACE's
  text plus each step's table; whether a written test checks what its
  row says is the whole-diff review's question.
- **Cross-step FINDs** of later steps that land on code an earlier prose
  step writes: none was found in the sequential apply below, but a prose
  step that rewrites a line a later FIND names breaks that FIND (the
  build then stops at that step, as §6 says).
- **TRACE row texts** were checked for their quotes (`trace-quote-check`)
  and, where a section author measured them, for their outcomes (Q3, Q9,
  Q10 and the O-2 class were found that way); the other rows' outcomes
  are measured only by the build.
- **The toolkit edits** were applied to `origin/master` `68a4de1e` and
  linted with the help texts of the sequential-apply binary; the help of
  the final build may differ only where a prose step adds a flag, which
  no step does.
- **CI's macOS job, the regtest job and CI itself** were not run; the
  `mk` legs (D10) are skipped in CI.
- **Spec coverage**: every Build impact item maps to a step (§2's check,
  `37 True`); that each step builds all of its item is the review's.
- **The J1-PLAN-OPEN answers' rows** (`fj1_set_e_hi_export`,
  `fj1_set_e_hi_owner_guardrails`, `fj1_hot_room_keeps_unconfirmed_child_then_runs`,
  `fj1_hot_at80_seatless_no_free_letter`, and the addendum and successor
  legs of Q3, Q4, Q5, Q8, Q9 and Q10) were not run: `--addendum-to` and
  `--supersedes` are unbuilt. Their expected values come from first cards
  with the same axes (§3.5) and from the architects' probes; K.5 (Q4) and
  H0 (Q7) are prose no compiler saw. The answers add no numbered Build
  impact item (Q14's precedent): §2's table is unchanged.
- **The review r1 STOPs fold's legs** (the rows-table leg of
  `fj1_succ_carry_over_makes_successor`, the STOP 2 legs of
  `fj1_later_card_after_card_without_fingerprints`, the source leg of
  `fj1_hot_at80_seatless_no_free_letter`, the row
  `fj1_hot_at17_new_child_seated_parent`) were not run: they need
  `--supersedes` or `--addendum-to`. Step H item 4b and A-4 item 12's
  capacity lever and `keyed` arm (c, d) are prose whose only check is the
  compile above; no row reaches the lever on a later card.

## 8. The edits of step 1

Applied only by step 1's commands: letter L (8.1), then the Header literal script, then D (8.2), R (8.3), E (8.4) and Q1's option letter (8.5).

### 8.1 Step 1's edit L (the link fields)

The two `Header` fields and `CardLink` (Build impact (1); spec §3 *Shapes*, the grammar). Step 2's edits W1 to W31 expect this text byte for byte.

#### Edit L1: `crates/mr-codec/src/header.rs` (replace)

````rust
    /// The room: slots in [Σ S_k, S_total) reserved for fold J (spec §3
    /// *Shapes*); 0 on a card with no room.
    pub room: u16,
}
````

````rust
    /// The room: slots in [Σ S_k, S_total) reserved for fold J (spec §3
    /// *Shapes*); 0 on a card with no room.
    pub room: u16,
    /// A later card's link fields (spec §3 *Shapes*, the grammar; §5d):
    /// `None` on a first card.
    pub link: Option<CardLink>,
    /// Shape 0's mapping, fields (j) and (k), which an addendum always
    /// writes (spec §3 *Shapes*, §5d): the card seat of shape 0's local
    /// `@0`, `@1`, … in order. `Some` exactly when `link` is an addendum's.
    pub shape0_mapping: Option<Vec<u8>>,
}

/// A later card's link fields (spec §3 *Shapes*, the grammar; §5d), read
/// straight after the horizon field, each written MSB-first.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CardLink {
    /// The successor link: the card digest and the set id of the base card
    /// it replaces (64 bits each).
    Successor {
        /// `pred_digest`.
        pred_digest: [u8; 8],
        /// `pred_set_id`.
        pred_set_id: [u8; 8],
    },
    /// The addendum link: the parent's set id (64 bits), the first chain
    /// slot its shapes use (8 bits, 1 … 255) and the seats it adds (5
    /// bits, 0 … 31).
    Addendum {
        /// `parent_set_id`.
        parent_set_id: [u8; 8],
        /// `σ_base`.
        sigma_base: u8,
        /// `n_new`.
        n_new: u8,
    },
}
````

### 8.2 Step 1's edits from steps 2 and 3 (letter D: the codec skeleton, the codec rows, the identity script)

#### Edit D101: `crates/mr-codec/src/lib.rs` (replace)

````
pub mod card;
pub mod chunked;
````

````
pub mod card;
pub mod chain;
pub mod chain_text;
pub mod chunked;
````

#### Edit D102: `crates/mr-codec/src/error.rs` (replace)

````

    /// The header ends inside a field. Inside the purpose number field the
````

````

    /// Fold J, slice J1, canonical rule 1 (spec §3 *Shapes*, the decode
    /// texts): the successor and addendum flags both set, refused when the
    /// addendum flag (card flag bit 2) is read.
    #[error("malformed: the successor and addendum flags are both set")]
    SuccessorAndAddendum,

    /// Canonical rule 1: the addendum flag without the shape-table flag,
    /// refused when the shape-table flag (bit 3) is read.
    #[error("malformed: an addendum card without the shape table")]
    AddendumWithoutShapeTable,

    /// Canonical rule 1: the successor flag without the path-convention
    /// flag, refused when the path-convention flag (bit 5) is read.
    #[error("malformed: a successor card without the path convention")]
    SuccessorWithoutConvention,

    /// Canonical rule 1: the addendum flag without the path-convention flag,
    /// refused when the path-convention flag (bit 5) is read.
    #[error("malformed: an addendum card without the path convention")]
    AddendumWithoutConvention,

    /// Canonical rule 1 (owner ruling 2026-10-13, J1 Q4): the bundle flag
    /// on an addendum, refused when the bundle flag (bit 4) is read.
    #[error("malformed: an addendum card with a bundle list")]
    AddendumWithBundle,

    /// Canonical rule 2 on an addendum: `σ_base` = 0, refused when the
    /// field is read.
    #[error("malformed: σ_base is 0 on an addendum card")]
    SigmaBaseZero,

    /// Canonical rule 2 on an addendum: S_total < σ_base + Σ S_k, refused
    /// once every S_k is read; `last` is σ_base + Σ S_k − 1.
    #[error("malformed: S_total is {total}, below the addendum's slots {first} … {last}")]
    AddendumSlotsBeyondTotal {
        /// S_total.
        total: u32,
        /// σ_base.
        first: u32,
        /// σ_base + Σ S_k − 1.
        last: u32,
    },

    /// Canonical rule 5 on an addendum: `n_new` > m, refused when m is read
    /// (or worked out under seat = letter).
    #[error("malformed: an addendum card adds {n_new} seats but has {m}")]
    AddendumNewSeats {
        /// `n_new`.
        n_new: u8,
        /// m.
        m: usize,
    },

    /// AT10 (spec §5d *The stub check across a chain*): a run on an
    /// addendum without its parent card, a plate at seat `.0`'s path
    /// failing the stub check (the lowest such seat).
    #[error("{}", crate::chain_text::at10(*.0))]
    AddendumPlateNoStub(u8),

    /// The header ends inside a field. Inside the purpose number field the
````

#### Edit D103: `crates/mr-codec/tests/m9_guard.rs` (replace)

````
        Error::ReservedFlag("bit 7"),
        Error::HeaderTruncated("delta"),
````

````
        Error::ReservedFlag("bit 7"),
        Error::SuccessorAndAddendum,
        Error::AddendumWithoutShapeTable,
        Error::SuccessorWithoutConvention,
        Error::AddendumWithoutConvention,
        Error::AddendumWithBundle,
        Error::SigmaBaseZero,
        Error::AddendumSlotsBeyondTotal {
            total: 18,
            first: 18,
            last: 18,
        },
        Error::AddendumNewSeats { n_new: 5, m: 4 },
        Error::AddendumPlateNoStub(0),
        Error::HeaderTruncated("delta"),
````

#### Edit D104: `crates/mr-cli/tests/m1_cli.rs` (replace)

````
    // `fold_i_identity.json` is `scripts/fold-i-identity.py`'s, not `mr
    // vectors`'s (plan fold I D4): the one file outside the comparison.
    let committed: Vec<_> = list(&committed_corpus())
        .into_iter()
        .filter(|(n, _)| n != "fold_i_identity.json")
````

````
    // `fold_i_identity.json` and `fold_j1_identity.json` are
    // `scripts/fold-i-identity.py`'s and `scripts/fold-j1-identity.py`'s,
    // not `mr vectors`'s (plan fold I D4; the fold J J1 build plan): the two
    // files outside the comparison.
    let committed: Vec<_> = list(&committed_corpus())
        .into_iter()
        .filter(|(n, _)| n != "fold_i_identity.json" && n != "fold_j1_identity.json")
````

#### Edit D105: `crates/mr-codec/tests/all.rs` (replace)

````

mod m10a_common;
````

````

mod fj1_codec;
mod m10a_common;
````

#### Edit D106: `crates/mr-codec/tests/all.rs` (replace)

````
mod fi_final_kits;
#[path = "gs_items.rs"]
````

````
mod fi_final_kits;
#[path = "fj1_chain.rs"]
mod fj1_chain;
#[path = "fj1_wire.rs"]
mod fj1_wire;
#[path = "gs_items.rs"]
````

#### Edit D107: `crates/mr-codec/tests/m4_header.rs` (replace)

````
/// Spec §3 "malformed: reserved flag set on a v1 card", refused "when the
/// flag is read and before any later field".
#[test]
fn m4_hdr_reserved_successor_flag() {
````

````
/// Spec §3 *Shapes* canonical rule 1 as fold J, slice J1 writes it: each
/// refused "when the later of its two flags is read, before any later
/// field".
#[test]
fn m4_hdr_reserved_successor_flag() {
    // The successor flag without the path-convention flag: at bit 5.
````

#### Edit D108: `crates/mr-codec/tests/m4_header.rs` (replace)

````
    assert_eq!(e, Error::ReservedFlag("successor"));
    // Exactly the spec's pinned text (M4 review m-1).
    assert_eq!(e.to_string(), RESERVED_FLAG_REFUSAL);
    // Before any later field: the bits after the flag (card flag bit 1)
    // are ones (they would set the rounds flag without the convention) and
    // the card ends in the card flags.
    let mut b = Bits::new();
    b.push(u64::from(VERSION), VB).push(0, 1).bit(true);
    let s = b.symbols_pad(true);
    assert_eq!(dec(&s), Err(Error::ReservedFlag("successor")));
````

````
    assert_eq!(e, Error::SuccessorWithoutConvention);
    assert_eq!(
        e.to_string(),
        "malformed: a successor card without the path convention"
    );
    // Before any later field: the bits after the successor flag (card flag
    // bit 1) are ones, so the addendum flag is set too, refused at bit 2.
    let mut b = Bits::new();
    b.push(u64::from(VERSION), VB)
        .push(0, 1)
        .bit(true)
        .bit(true);
    let s = b.symbols_pad(true);
    assert_eq!(dec(&s), Err(Error::SuccessorAndAddendum));
    // A card that ends right after the successor flag ends inside the
    // card flags.
````

#### Edit D109: `crates/mr-codec/tests/m4_header.rs` (replace)

````
    assert_eq!(dec(&cut.symbols()), Err(Error::ReservedFlag("successor")));
    // Canonical rule 1 (spec §3 *Shapes*) refuses the addendum flag (card
    // flag bit 2) alike.
````

````
    assert_eq!(dec(&cut.symbols()), Err(Error::HeaderTruncated("flags")));
    // The addendum flag without the shape-table flag: at bit 3.
````

#### Edit D110: `crates/mr-codec/tests/m4_header.rs` (replace)

````
    assert_eq!(e, Error::ReservedFlag("addendum"));
    assert_eq!(e.to_string(), RESERVED_FLAG_REFUSAL);
````

````
    assert_eq!(e, Error::AddendumWithoutShapeTable);
    assert_eq!(
        e.to_string(),
        "malformed: an addendum card without the shape table"
    );
    // With the shape table and without the path convention: at bit 5,
    // canonical rule 1's text before rule 2's.
    let raw = Raw {
        addendum: true,
        shape_table: Some((0, 1)),
        ..Raw::default()
    };
    assert_eq!(raw.decode().unwrap_err(), Error::AddendumWithoutConvention);
````

#### Edit D111: `crates/mr-codec/tests/m4_header.rs` (replace)

````
    for n in [
        "m4_hdr_vec_successor_flag_refused",
        "m4_hdr_vec_floor_flag_refused",
    ] {
        assert_eq!(get(n)["decode"]["refusal"], RESERVED_FLAG_REFUSAL, "{n}");
    }
````

````
    assert_eq!(
        get("m4_hdr_vec_floor_flag_refused")["decode"]["refusal"],
        RESERVED_FLAG_REFUSAL
    );
    assert_eq!(
        get("m4_hdr_vec_successor_flag_refused")["decode"]["refusal"],
        "malformed: a successor card without the path convention"
    );
````

#### Edit D112: `crates/mr-codec/tests/m4_header.rs` (replace)

````
    assert_eq!(flags, ["floor", "successor"]);
````

````
    assert_eq!(flags, ["floor"]);
````

#### Edit D113: `crates/mr-codec/tests/fi1_layout.rs` (replace)

````
    // Spec L10091–10092: rule 1, a successor, addendum or floor flag set.
    let t = two();
    let mut s = t.spec();
    s.successor = true;
    refused(t.decode_spec(&s), Error::ReservedFlag("successor"));
    let mut s = t.spec();
    s.addendum = true;
    refused(t.decode_spec(&s), Error::ReservedFlag("addendum"));
````

````
    // Spec §3 *Shapes* canonical rule 1 as fold J, slice J1 writes it, each
    // refused when the later of its two flags is read.
    let t = two();
    let mut s = t.spec();
    s.successor = true;
    s.addendum = true;
    refused(t.decode_spec(&s), Error::SuccessorAndAddendum);
````

#### Edit D114: `crates/mr-codec/tests/fi1_layout.rs` (replace)

````
    assert_eq!(
        Error::ReservedFlag("addendum").to_string(),
        "malformed: reserved flag set on a v1 card"
    );
````

````
    let mut s = t.spec();
    s.addendum = true;
    s.shape_table = None;
    refused(t.decode_spec(&s), Error::AddendumWithoutShapeTable);
    let mut s = t.spec();
    s.successor = true;
    s.convention = false;
    refused(t.decode_spec(&s), Error::SuccessorWithoutConvention);
    let mut s = t.spec();
    s.addendum = true;
    s.convention = false;
    refused(t.decode_spec(&s), Error::AddendumWithoutConvention);
    let mut s = t.spec();
    s.addendum = true;
    s.bundle = Some(child_bundle(1, 2));
    refused(t.decode_spec(&s), Error::AddendumWithBundle);
    for (e, text) in [
        (
            Error::SuccessorAndAddendum,
            "malformed: the successor and addendum flags are both set",
        ),
        (
            Error::ReservedFlag("floor"),
            "malformed: reserved flag set on a v1 card",
        ),
        (
            Error::AddendumWithoutShapeTable,
            "malformed: an addendum card without the shape table",
        ),
        (
            Error::SuccessorWithoutConvention,
            "malformed: a successor card without the path convention",
        ),
        (
            Error::AddendumWithoutConvention,
            "malformed: an addendum card without the path convention",
        ),
        (
            Error::AddendumWithBundle,
            "malformed: an addendum card with a bundle list",
        ),
    ] {
        assert_eq!(e.to_string(), text);
    }
````

#### Edit D115: `crates/mr-codec/src/chain.rs` (append)

````
//! Fold J, slice J1: a chain of cards (spec §5d *Chains: addendum and
//! successor cards*, *Reading a chain*, the room signal, *Reports*).
//!
//! A chain run gives `mr` its cards in order: the positional card (or
//! `create`'s `--addendum-to` / `--supersedes` card) first, then each
//! `--card` in the order given. Every index below is a position in that
//! slice.

use crate::card::Card;
use crate::chain_text;

/// A chain finding: the not-linked refusal, AT7, AT74 or a chain-wide
/// check (spec §5d). Its `Display` is the text with neither "mr: " nor
/// "warning: " in front.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ChainError {
    /// The not-linked refusal, the named card a later card: `names` is
    /// "card \<pred digest\>" or "set \<parent set id\>".
    NotLinkedNames {
        /// The named card's digest.
        card: String,
        /// What it names.
        names: String,
    },
    /// The not-linked refusal, the named card a first card.
    NotLinkedFirst {
        /// The named card's digest.
        card: String,
    },
    /// AT7: two given successors with one `pred_digest`.
    TwoSuccessors {
        /// The predecessor's digest (`pred_digest`).
        pred: String,
        /// The first successor given.
        first: String,
        /// The second successor given.
        second: String,
    },
    /// AT74, x > y.
    SlotGap {
        /// σ_base, x.
        x: u16,
        /// The addendum's digest.
        card: String,
        /// The chain's next slot, y.
        y: u16,
    },
    /// AT74, x < y.
    SlotOverlap {
        /// σ_base, x.
        x: u16,
        /// The addendum's digest.
        card: String,
        /// The chain's next slot, y.
        y: u16,
        /// The addendum whose range it overlaps.
        other: String,
    },
    /// Chain-wide check 1.
    TooManyShapes(usize),
    /// Chain-wide check 2.
    TooManySeats(usize),
    /// Chain-wide check 3.
    NewSeatsStart {
        /// The addendum's digest.
        card: String,
        /// Its first new seat.
        first: u8,
        /// The chain's next seat.
        next: u8,
    },
    /// Chain-wide check 4.
    HotSeatTwoCards {
        /// The hot seat.
        seat: u8,
        /// The first shape and its card's digest.
        a: (usize, String),
        /// The second shape and its card's digest.
        b: (usize, String),
    },
    /// Chain-wide check 5.
    SameShape {
        /// The first shape and its card's digest.
        a: (usize, String),
        /// The second shape and its card's digest.
        b: (usize, String),
    },
    /// Chain-wide check 6, an entry in one shape and not in the other.
    TlvMissing {
        /// The card seat.
        seat: u8,
        /// "Fingerprints" or "Pubkeys".
        kind: &'static str,
        /// The shape that has the entry and its card's digest.
        with: (usize, String),
        /// The shape that lacks it and its card's digest.
        without: (usize, String),
    },
    /// Chain-wide check 6, two unequal entries.
    TlvDiffers {
        /// The card seat.
        seat: u8,
        /// "Fingerprints" or "Pubkeys".
        kind: &'static str,
        /// The first shape and its card's digest.
        a: (usize, String),
        /// The second shape and its card's digest.
        b: (usize, String),
    },
    /// Chain-wide check 7.
    Repeats {
        /// The addendum's digest.
        card: String,
        /// "seat @\<i\>'s letter", "seat @\<i\>'s round", "the purpose
        /// number", "S_total" or "the horizon".
        what: String,
        /// Its value as printed.
        its: String,
        /// The card that set the value.
        other: String,
        /// That card's value as printed.
        value: String,
    },
}

impl std::fmt::Display for ChainError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let t = match self {
            ChainError::NotLinkedNames { card, names } => chain_text::not_linked_names(card, names),
            ChainError::NotLinkedFirst { card } => chain_text::not_linked_first(card),
            ChainError::TwoSuccessors {
                pred,
                first,
                second,
            } => chain_text::at7(pred, first, second),
            ChainError::SlotGap { x, card, y } => chain_text::at74_gap(*x, card, *y),
            ChainError::SlotOverlap { x, card, y, other } => {
                chain_text::at74_overlap(*x, card, *y, other, true)
            }
            ChainError::TooManyShapes(n) => chain_text::chain_shapes(*n),
            ChainError::TooManySeats(n) => chain_text::chain_seats(*n),
            ChainError::NewSeatsStart { card, first, next } => {
                chain_text::new_seats_start(card, *first, *next, false)
            }
            ChainError::HotSeatTwoCards { seat, a, b } => {
                chain_text::hot_seat_two_cards(*seat, a.0, &a.1, b.0, &b.1)
            }
            ChainError::SameShape { a, b } => chain_text::same_shape(a.0, &a.1, b.0, &b.1),
            ChainError::TlvMissing {
                seat,
                kind,
                with,
                without,
            } => chain_text::tlv_missing(*seat, kind, with.0, &with.1, without.0, &without.1),
            ChainError::TlvDiffers { seat, kind, a, b } => {
                chain_text::tlv_differs(*seat, kind, a.0, &a.1, b.0, &b.1)
            }
            ChainError::Repeats {
                card,
                what,
                its,
                other,
                value,
            } => chain_text::repeats(card, what, its, other, value),
        };
        f.write_str(&t)
    }
}

impl std::error::Error for ChainError {}

impl ChainError {
    /// The text a room successor run prints: AT74's x < y form without its
    /// last clause (spec §5d *The contiguity check*), chain check 3 with the
    /// room-successor ending (J1 Q8); every other finding's own text.
    pub fn room_successor_text(&self) -> String {
        match self {
            ChainError::SlotOverlap { x, card, y, other } => {
                chain_text::at74_overlap(*x, card, *y, other, false)
            }
            ChainError::NewSeatsStart { card, first, next } => {
                chain_text::new_seats_start(card, *first, *next, true)
            }
            e => e.to_string(),
        }
    }
}

/// A chain read from the cards of one run (spec §5d *Reading a chain*).
#[derive(Debug, Clone)]
pub struct Chain {
    /// Each card's link: the index of the card it links to.
    link: Vec<Option<usize>>,
    /// Each card's linked group (the group's lowest index).
    group: Vec<usize>,
    /// Whether each card is a base card (a first card or a successor).
    base: Vec<bool>,
    /// Whether each card is retired.
    retired: Vec<bool>,
    /// The findings, in [`Chain::warnings`]'s order.
    warnings: Vec<ChainError>,
    /// The chain's room for the positional card.
    room: u16,
    /// σ_base of a new addendum of the positional card's live chain.
    next_slot: u16,
    /// The first new seat of a new addendum of it.
    next_seat: u8,
    /// Each card's live base cards, in the order given.
    live_of: Vec<Vec<usize>>,
    /// Each card given twice: the index of its first copy (J1 plan review
    /// r2 s1-3 I-1, owner ruling 2026-10-15 R6).
    dup: Vec<Option<usize>>,
}

impl Chain {
    /// Reads the chain of `cards` (the positional card first). The
    /// not-linked refusal is the only `Err` (every verb but `export`).
    pub fn read(cards: &[Card]) -> Result<Chain, ChainError> {
        let _ = cards;
        todo!("fold J J1 step C")
    }

    /// `export`'s reading: never refuses; linked groups are read as they
    /// are.
    pub fn read_all(cards: &[Card]) -> Chain {
        let _ = cards;
        todo!("fold J J1 step C")
    }

    /// AT7, then AT74 (per base card given, in the order given), then
    /// chain-wide checks 1 to 7 (per live chain, in the order its base card
    /// was given; the first failing pair per check).
    pub fn warnings(&self) -> &[ChainError] {
        &self.warnings
    }

    /// The number of cards given.
    pub fn len(&self) -> usize {
        self.link.len()
    }

    /// Whether no card was given (never, on a read chain).
    pub fn is_empty(&self) -> bool {
        self.link.is_empty()
    }

    /// The linked groups, each ascending, ordered by their lowest index.
    pub fn groups(&self) -> Vec<Vec<usize>> {
        let mut out: Vec<Vec<usize>> = Vec::new();
        for (i, &g) in self.group.iter().enumerate() {
            match out.iter_mut().find(|v| self.group[v[0]] == g) {
                Some(v) => v.push(i),
                None => out.push(vec![i]),
            }
        }
        out
    }

    /// The live base cards given, in the order given (a card given twice
    /// once, at its first copy).
    pub fn live_bases(&self) -> Vec<usize> {
        (0..self.len())
            .filter(|&i| self.base[i] && !self.retired[i] && self.dup[i].is_none())
            .collect()
    }

    /// When card `i` is a card given earlier again (the same digest): the
    /// index of its first copy. That card is read once: it has no link, no
    /// link targets it, its group, retired state and live base cards are
    /// its first copy's, and AT7, AT74, the chain-wide checks and the
    /// layout skip it (J1 plan review r2 s1-3 I-1, owner ruling 2026-10-15
    /// R6).
    pub fn dup_of(&self, i: usize) -> Option<usize> {
        self.dup.get(i).copied().flatten()
    }

    /// Whether card `i` is retired.
    pub fn is_retired(&self, i: usize) -> bool {
        self.retired[i]
    }

    /// The first of [`Chain::live_bases_of`].
    pub fn live_base_of(&self, i: usize) -> Option<usize> {
        self.live_of.get(i).and_then(|v| v.first().copied())
    }

    /// Card `i`'s live base cards, in the order given (several on a forked
    /// chain).
    pub fn live_bases_of(&self, i: usize) -> Vec<usize> {
        self.live_of.get(i).cloned().unwrap_or_default()
    }

    /// The card card `i` links to (its predecessor or parent given, or the
    /// successor whose `pred_set_id` is its `parent_set_id`).
    pub fn link_of(&self, i: usize) -> Option<usize> {
        self.link.get(i).copied().flatten()
    }

    /// Each link as (newer, older), in the order given of the newer card.
    pub fn links(&self) -> Vec<(usize, usize)> {
        self.link
            .iter()
            .enumerate()
            .filter_map(|(i, l)| l.map(|o| (i, o)))
            .collect()
    }

    /// AT1's or AT2's \<r\>.
    pub fn room(&self) -> u16 {
        self.room
    }

    /// σ_base of a new addendum of the positional card's live chain.
    pub fn next_free_slot(&self) -> u16 {
        self.next_slot
    }

    /// The first new seat of a new addendum of it.
    pub fn next_seat(&self) -> u8 {
        self.next_seat
    }
}

/// AT1 or AT2 for the positional card `cards[0]`, `None` when the chain's
/// room is 0 (spec §5d *The room signal*).
pub fn room_line(chain: &Chain, cards: &[Card]) -> Option<String> {
    let _ = (chain, cards);
    todo!("fold J J1 step C")
}

/// The hot seat of `card`: the seat whose letter is the child letter of
/// its bundle list's child entry (spec §5c), if any.
pub fn hot_seat(card: &Card) -> Option<u8> {
    let _ = card;
    todo!("fold J J1 step C")
}

/// How a reader takes a successor (spec §5d *Which kind a reader sees*).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    /// A carry-over successor.
    CarryOver,
    /// A room successor.
    Room,
}

/// One AT8 line as `export` reprints it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Carried {
    /// The successor's shape.
    pub k: usize,
    /// Its display id (8 hex digits).
    pub id: String,
    /// The card that held the chain shape (its digest).
    pub holder: String,
    /// The chain shape's number on that card.
    pub j: usize,
}

/// AT8 and AT9 for a successor (spec §5d *Reports*).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Report {
    /// The kind the reader sees.
    pub kind: Kind,
    /// The report's lines, in the successor's shape order, then the
    /// dropped chain shapes in σ order.
    pub lines: Vec<String>,
    /// The shapes reported carried (AT8), in shape order.
    pub carried: Vec<Carried>,
}

/// The report of successor `cards[succ]` against the cards given, `None`
/// when it is not a successor or the card whose digest is its
/// `pred_digest` is not given.
pub fn report(cards: &[Card], succ: usize) -> Option<Report> {
    let _ = (cards, succ);
    todo!("fold J J1 step C")
}

/// The stubs of every shape of every card given (spec §5d *The stub check
/// across a chain*): a plate passes when it carries any of them.
pub fn chain_stubs(cards: &[Card]) -> Result<crate::plates::CardStubSet, crate::Error> {
    let _ = cards;
    todo!("fold J J1 step C")
}

/// Whether AT10 applies to a run on `cards`: the positional card is an
/// addendum and no card given is the base card whose set id is its
/// `parent_set_id` (spec §5d *The stub check across a chain*).
pub fn at10_applies(cards: &[Card]) -> bool {
    let _ = cards;
    todo!("fold J J1 step C")
}
````

#### Edit D116: `crates/mr-codec/src/chain_text.rs` (append)

````
//! Fold J, slice J1: every text a J1 run prints (spec §5d), as pure
//! functions; no "mr: " and no "warning: " in front.

// ---- steps W and C: the chain's texts (section WC) -------------------------

/// The not-linked refusal, a later card (spec §5d *Not linked*, L20966):
/// `names` is "card \<pred digest\>" or "set \<parent set id\>".
pub fn not_linked_names(card: &str, names: &str) -> String {
    format!(
        "card {card} names {names}, which was not given: give every card of this set with `--card`; if you did, it is not a later card of this set: ask the sender"
    )
}

/// The not-linked refusal, a first card (spec §5d *Not linked*, L20970).
pub fn not_linked_first(card: &str) -> String {
    format!("card {card} names no card given: it is not a later card of this set; ask the sender")
}

/// AT7 (spec §5d *Two successors of one card*, L20997).
pub fn at7(pred: &str, first: &str, second: &str) -> String {
    format!(
        "two successors of card {pred}: {first} and {second}; a set has one live chain: give only the cards of this set's chain, and ask the creator which successor is live"
    )
}

/// AT74, x > y (spec §5d *The contiguity check*, L21037-21040).
pub fn at74_gap(x: u16, card: &str, y: u16) -> String {
    format!(
        "σ_base {x} of card {card} is not the chain's next slot {y}: a card of this set using slots {y} … {} was not given: give every card of this set with `--card`; if you have none more, ask the sender",
        x - 1
    )
}

/// AT74, x < y (spec §5d *The contiguity check*, L21040-21043); without
/// its last clause (`remedy` false) in a room successor run (L21050).
pub fn at74_overlap(x: u16, card: &str, y: u16, other: &str, remedy: bool) -> String {
    let mut t = format!(
        "σ_base {x} of card {card} is not the chain's next slot {y}: its slots overlap card {other}'s: two addenda were each made without the other; keep both cards, since either may hold funds"
    );
    if remedy {
        t.push_str("; a room successor (`--supersedes … --room`) given every card moves both");
    }
    t
}

/// Chain-wide check 1 (spec §5d *Chain-wide checks*, L21067).
pub fn chain_shapes(n: usize) -> String {
    format!("this chain has {n} shapes: a chain holds at most 8")
}

/// Chain-wide check 2 (L21069).
pub fn chain_seats(n: usize) -> String {
    format!("this chain has {n} card seats: a chain holds at most 32")
}

/// Chain-wide check 3 (L21071-21075), with the room-successor ending of
/// J1 Q8 (L21053-21056) when `room_successor`.
pub fn new_seats_start(card: &str, first: u8, next: u8, room_successor: bool) -> String {
    let mut t =
        format!("card {card}'s new seats start at @{first}, but this chain's next seat is @{next}");
    if room_successor {
        t.push_str("; a room successor cannot absorb both: start a new seed set, giving every card of this set as `--sibling`");
    }
    t
}

/// Chain-wide check 4 (L21076-21078).
pub fn hot_seat_two_cards(seat: u8, j: usize, card: &str, k: usize, other: &str) -> String {
    format!(
        "seat @{seat}, the hot seat, is in shape {j} of card {card} and in shape {k} of card {other}: the hot seat is in one shape of a chain"
    )
}

/// Chain-wide check 5 (L21079-21081).
pub fn same_shape(j: usize, card: &str, k: usize, other: &str) -> String {
    format!(
        "shape {j} of card {card} and shape {k} of card {other} are the same shape: a chain holds each shape once"
    )
}

/// Chain-wide check 6, an entry in one shape only (L21082-21086); `kind`
/// is "Fingerprints" or "Pubkeys".
pub fn tlv_missing(seat: u8, kind: &str, j: usize, card: &str, k: usize, other: &str) -> String {
    format!(
        "malformed: seat @{seat}'s {kind} entry is in shape {j} of card {card} but not in shape {k} of card {other}"
    )
}

/// Chain-wide check 6, two unequal entries (L21086-21088).
pub fn tlv_differs(seat: u8, kind: &str, j: usize, card: &str, k: usize, other: &str) -> String {
    format!(
        "malformed: seat @{seat}'s {kind} entry differs between shape {j} of card {card} and shape {k} of card {other}"
    )
}

/// Chain-wide check 7 (L21089-21096): `what` is "seat @\<i\>'s letter",
/// "seat @\<i\>'s round", "the purpose number", "S_total" or "the horizon".
pub fn repeats(card: &str, what: &str, its: &str, other: &str, value: &str) -> String {
    format!("card {card} repeats {what} differently: {its} where card {other} has {value}")
}

/// AT1 (spec §5d *The room signal*, L20928-20930).
pub fn at1(room: u16, set_id: &str) -> String {
    format!(
        "this set may have addenda: {room} slots of room are free; an addendum card, if one exists, names set {set_id}; keep every card of this set together in every kit and give each to `mr` with `--card`"
    )
}

/// AT2 (L20931-20933).
pub fn at2(room: u16, parent_set_id: &str) -> String {
    format!(
        "this set may have more addenda: {room} slots of room are free; an additional addendum card, if one exists, names set {parent_set_id}; keep every card of this set together in every kit and give each to `mr` with `--card`"
    )
}

/// AT8 (spec §5d *Reports*, L21130).
pub fn at8(k: usize, id: &str, card: &str) -> String {
    format!("shape {k} (id {id}): carried over, same addresses as card {card}")
}

/// AT9 (L21131).
pub fn at9(k: usize, id: &str, j: usize, card: &str) -> String {
    format!("shape {k} (id {id}): replaces shape {j} of card {card}: sweep its funds")
}

/// AT9's dropped form (L21132-21133).
pub fn at9_dropped(j: usize, id: &str, card: &str) -> String {
    format!(
        "shape {j} (id {id}) of card {card}: dropped by this card: sweep its funds into a shape of this card"
    )
}

/// AT9's new form (L21134-21135).
pub fn at9_new(k: usize, id: &str) -> String {
    format!("shape {k} (id {id}): new on this card")
}

/// A carry-over shape whose first chain slot no chain shape given has
/// (spec §5d *Which kind a reader sees*, L21160-21162).
pub fn at9_not_given(k: usize, id: &str) -> String {
    format!("shape {k} (id {id}): its chain card was not given")
}

/// AT10 (spec §5d *The stub check across a chain*, L21115-21117).
pub fn at10(seat: u8) -> String {
    format!(
        "seat @{seat}'s plate carries no stub of this addendum's shapes: it was minted for the parent card; give the parent card with `--card`"
    )
}
````

#### Edit D117: `crates/mr-codec/tests/fj1_codec/mod.rs` (append)

````
//! Fold J, slice J1: the codec rows' cards (TRACE section "Fold J, slice
//! J1"; plan `design/PLAN_build_fold-j1.md`).
//!
//! The six fixture cards N, A, A2, S, SA and R come from
//! `tests/vectors/fold_j1_identity.json` (written by
//! `scripts/fold-j1-identity.py` from the spec's text): [`header`] builds
//! each card's [`Header`] from the JSON's fields, its link fields filled
//! from the JSON's own values of the card it names, and [`card`] writes it
//! with the build and decodes it. [`Spec`] is a writer of the card's
//! grammar written here from the spec text (§3 *Shapes*, the grammar with
//! the successor and addendum links), never from `header.rs`: a refusal
//! row builds with it a header the build would not write.

#![allow(dead_code)]

use md_codec::Descriptor;
use mr_codec::card::{self, BitRun, Card};
use mr_codec::chunked;
use mr_codec::eval::EpochAxis;
use mr_codec::header::{CardLink, Header, SeatMap, SeatRound, ShapeHeader, SlotTable};
use mr_codec::layout::PURPOSE_NUMBER;
use mr_codec::{Error, Network};

/// Every fixture card is a testnet card.
pub const T: Network = Network::Testnet;

/// The JSON document.
pub fn json() -> &'static serde_json::Value {
    static J: std::sync::OnceLock<serde_json::Value> = std::sync::OnceLock::new();
    J.get_or_init(|| {
        let path = concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/tests/vectors/fold_j1_identity.json"
        );
        serde_json::from_str(&std::fs::read_to_string(path).expect("fold_j1_identity.json"))
            .expect("json")
    })
}

/// The JSON entry of card `name` ("N", "A", "A2", "S", "SA", "R").
pub fn entry(name: &str) -> &'static serde_json::Value {
    json()["cards"]
        .as_array()
        .expect("cards")
        .iter()
        .find(|c| c["name"] == name)
        .unwrap_or_else(|| panic!("no card {name}"))
}

/// 16 or 8 hex digits as bytes.
pub fn hex_bytes(h: &str) -> Vec<u8> {
    (0..h.len() / 2)
        .map(|i| u8::from_str_radix(&h[2 * i..2 * i + 2], 16).expect("hex"))
        .collect()
}

/// 16 hex digits as 8 bytes.
pub fn id8(h: &str) -> [u8; 8] {
    hex_bytes(h).try_into().expect("8 bytes")
}

/// The JSON's out value `field` of card `name` (`set_id`, `digest`).
pub fn out(name: &str, field: &str) -> String {
    entry(name)["out"][field].as_str().expect("out").to_owned()
}

/// Card `name`'s carried payloads P_k.
pub fn payloads(name: &str) -> Vec<BitRun> {
    entry(name)["shapes"]
        .as_array()
        .expect("shapes")
        .iter()
        .map(|p| {
            BitRun::new(
                &hex_bytes(p["p_hex"].as_str().unwrap()),
                p["p_bits"].as_u64().unwrap() as usize,
            )
            .expect("P")
        })
        .collect()
}

/// Card `name`'s link, its ids the JSON's values of the card it names.
pub fn link(name: &str) -> Option<CardLink> {
    let l = &entry(name)["header"]["link"];
    if l.is_null() {
        return None;
    }
    if let Some(p) = l["successor"].as_str() {
        return Some(CardLink::Successor {
            pred_digest: id8(&out(p, "digest")),
            pred_set_id: id8(&out(p, "set_id")),
        });
    }
    let p = l["addendum"].as_str().expect("a link");
    Some(CardLink::Addendum {
        parent_set_id: id8(&out(p, "set_id")),
        sigma_base: l["sigma_base"].as_u64().unwrap() as u8,
        n_new: l["n_new"].as_u64().unwrap() as u8,
    })
}

fn mapping(s: &serde_json::Value) -> Option<Vec<u8>> {
    s["mapping"]
        .as_array()
        .map(|a| a.iter().map(|x| x.as_u64().unwrap() as u8).collect())
}

/// Each shape's card seats: its mapping, or 0 … n₀ − 1 for shape 0 of a
/// card that is not an addendum (P_0's md1 n: bits 5 … 9 hold n − 1).
pub fn shape_seats(name: &str) -> Vec<Vec<u8>> {
    let shapes = entry(name)["header"]["shapes"].as_array().unwrap();
    payloads(name)
        .iter()
        .zip(shapes)
        .map(|(p, s)| {
            mapping(s).unwrap_or_else(|| {
                let n = (5..10).fold(0u8, |a, i| (a << 1) | u8::from(p.bit(i) == Some(true))) + 1;
                (0..n).collect()
            })
        })
        .collect()
}

/// Card `name`'s rounds.
pub fn rounds(name: &str) -> Option<Vec<SeatRound>> {
    entry(name)["header"]["rounds"].as_array().map(|a| {
        a.iter()
            .map(|r| SeatRound {
                seat: r[0].as_u64().unwrap() as u8,
                round: r[1].as_u64().unwrap() as u32,
            })
            .collect()
    })
}

/// Card `name`'s payloads in P⁺'s form (each shape's own `@j` at its card
/// seat's convention path, at the card's rounds).
pub fn descriptors(name: &str) -> Vec<Descriptor> {
    let r = rounds(name);
    payloads(name)
        .iter()
        .zip(shape_seats(name))
        .map(|(p, seats)| {
            let pp =
                card::rebuild_pplus_seats(p, PURPOSE_NUMBER, &seats, r.as_deref(), T).expect("P+");
            md_codec::decode_payload(pp.bytes(), pp.bit_len()).expect("decodes")
        })
        .collect()
}

fn table(s: &serde_json::Value) -> (u8, u8, SlotTable) {
    (
        s["units"].as_u64().unwrap() as u8,
        s["slots"].as_u64().unwrap() as u8,
        SlotTable::Preset(s["preset"].as_u64().unwrap() as u8),
    )
}

/// Card `name`'s header, built from the JSON's fields (none of the six
/// cards has a delta, an anchor, a horizon, an own-wallet field or a
/// bundle list).
pub fn header(name: &str) -> Header {
    let hj = &entry(name)["header"];
    let shapes = hj["shapes"].as_array().unwrap();
    let (units, slots, table0) = table(&shapes[0]);
    let more: Vec<ShapeHeader> = shapes[1..]
        .iter()
        .map(|s| {
            let (units, slots, table) = table(s);
            let m = mapping(s).expect("k >= 1 maps");
            ShapeHeader {
                axis: EpochAxis::none(),
                units,
                slots,
                table,
                own_wallet: None,
                n: m.len() as u8,
                mapping: m,
            }
        })
        .collect();
    let slot_sum: u32 = shapes
        .iter()
        .map(|s| s["slots"].as_u64().unwrap() as u32)
        .sum();
    let link = link(name);
    let addendum = matches!(link, Some(CardLink::Addendum { .. }));
    Header {
        axis: EpochAxis::none(),
        horizon: None,
        units,
        slots,
        table: table0,
        own_wallet: None,
        seat_map: match hj["seat_map"].as_array() {
            Some(l) => SeatMap::Written(l.iter().map(|x| x.as_u64().unwrap() as u8).collect()),
            None => SeatMap::Identity,
        },
        bundle: None,
        path_convention: hj["convention"].as_bool().unwrap(),
        rounds: rounds(name),
        more_shapes: more,
        room: (hj["s_total"].as_u64().unwrap() as u32 - slot_sum) as u16,
        link,
        shape0_mapping: if addendum { mapping(&shapes[0]) } else { None },
    }
}

/// Card `name`'s strings, written by the build.
pub fn strings(name: &str) -> Vec<String> {
    chunked::encode_card_shapes(&header(name), &descriptors(name), T)
        .unwrap_or_else(|e| panic!("{name}: {e}"))
}

/// Card `name`, written by the build and decoded.
pub fn card(name: &str) -> Card {
    chunked::decode_strings(&strings(name), T).unwrap_or_else(|e| panic!("{name}: {e}"))
}

// ---- the spec's grammar, written from the spec text ------------------------

/// Bits, most significant first.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct W(pub Vec<bool>);

impl W {
    pub fn put(&mut self, v: u64, n: usize) {
        for k in (0..n).rev() {
            self.0.push((v >> k) & 1 == 1);
        }
    }

    /// md1's LP4-ext varint.
    pub fn varint(&mut self, v: u32) {
        let len = 32 - v.leading_zeros() as usize;
        if len <= 14 {
            self.put(len as u64, 4);
            if len > 0 {
                self.put(u64::from(v), len);
            }
        } else {
            let high = len - 14;
            self.put(15, 4);
            self.put(high as u64, 4);
            self.put(u64::from(v & 0x3FFF), 14);
            self.put(u64::from(v >> 14), high);
        }
    }

    pub fn pad_to(&mut self, unit: usize) {
        while self.0.len() % unit != 0 {
            self.0.push(false);
        }
    }
}

/// A lockless shape block (preset `none`, S = 1): fields (a) … (h), then
/// (j) and (k) when `seats` is `Some` (n written as `n_over` when given),
/// then (l) when `total_bits` is `Some`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Block {
    pub units: u8,
    pub slots: u8,
    pub seats: Option<Vec<u8>>,
    pub n_over: Option<u8>,
    pub total_bits: Option<u32>,
}

impl Block {
    fn write(&self, w: &mut W) {
        // (a): delta_blocks, delta_seconds, anchor_height, anchor_time,
        // preset, own-wallet.
        for b in [false, false, false, false, true, false] {
            w.put(u64::from(b), 1);
        }
        w.put(u64::from(self.units), 5); // (f) U as its value
        w.put(u64::from(self.slots - 1), 5); // (g)
        w.put(0, 2); // (h) preset `none`
        if let Some(seats) = &self.seats {
            let n = self.n_over.unwrap_or(seats.len() as u8);
            w.put(u64::from(n - 1), 5); // (j)
            for &s in seats {
                w.put(u64::from(s), 5); // (k)
            }
        }
        if let Some(t) = self.total_bits {
            w.varint(t); // (l)
        }
    }
}

/// A link as the spec's grammar writes it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RawLink {
    /// pred_digest, pred_set_id.
    Successor([u8; 8], [u8; 8]),
    /// parent_set_id, σ_base, n_new.
    Addendum([u8; 8], u8, u8),
}

/// A card header in the spec's grammar (§3 *Shapes*, "The card's grammar").
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Spec {
    pub horizon: Option<u8>,
    pub floor: bool,
    /// The successor and addendum flags, each forced when `Some`;
    /// otherwise each follows `link`.
    pub successor_flag: Option<bool>,
    pub addendum_flag: Option<bool>,
    pub link: Option<RawLink>,
    pub shape_table: Option<(u8, u16)>,
    pub blocks: Vec<Block>,
    /// The written seat map; `None` sets seat = letter.
    pub seat_map: Option<Vec<u8>>,
    /// The bundle list's bits (count included).
    pub bundle: Option<Vec<bool>>,
    pub convention: bool,
    pub rounds: Option<Vec<(u8, u32)>>,
}

impl Spec {
    pub fn card_flags(&self) -> [bool; 8] {
        [
            self.horizon.is_some(),
            self.successor_flag
                .unwrap_or(matches!(self.link, Some(RawLink::Successor(..)))),
            self.addendum_flag
                .unwrap_or(matches!(self.link, Some(RawLink::Addendum(..)))),
            self.shape_table.is_some(),
            self.bundle.is_some(),
            self.convention,
            self.rounds.is_some(),
            self.seat_map.is_none(),
        ]
    }

    pub fn bits(&self) -> W {
        let mut w = W::default();
        w.put(0, 3);
        for b in self.card_flags() {
            w.put(u64::from(b), 1);
        }
        if let Some(y) = self.horizon {
            w.put(u64::from(y), 5);
            w.put(u64::from(self.floor), 1);
        }
        match self.link {
            Some(RawLink::Successor(d, s)) => {
                w.put(u64::from_be_bytes(d), 64);
                w.put(u64::from_be_bytes(s), 64);
            }
            Some(RawLink::Addendum(p, sigma, n_new)) => {
                w.put(u64::from_be_bytes(p), 64);
                w.put(u64::from(sigma), 8);
                w.put(u64::from(n_new), 5);
            }
            None => {}
        }
        if let Some((k, total)) = self.shape_table {
            w.put(u64::from(k - 1), 3);
            w.put(u64::from(total - 1), 8);
        }
        for b in &self.blocks {
            b.write(&mut w);
        }
        if let Some(m) = &self.seat_map {
            w.put((m.len() - 1) as u64, 5);
            for &l in m {
                w.put(u64::from(l), 4);
            }
        }
        if let Some(b) = &self.bundle {
            w.0.extend(b);
        }
        if self.convention {
            w.varint(PURPOSE_NUMBER);
        }
        if let Some(r) = &self.rounds {
            w.put((r.len() - 1) as u64, 5);
            for &(seat, round) in r {
                w.put(u64::from(seat), 5);
                w.varint(round);
            }
        }
        w
    }

    /// The card's strings: header ‖ pad to 5 bits ‖ P_0 ‖ … ‖ P_{K−1} ‖
    /// final pad (one string when it fits 80 symbols, else framed chunks).
    pub fn strings(&self, ps: &[BitRun]) -> Vec<String> {
        let mut w = self.bits();
        w.pad_to(5);
        for p in ps {
            w.0.extend(p.to_bits());
        }
        let mut single = w.clone();
        single.pad_to(5);
        let symbols: Vec<u8> = single
            .0
            .chunks(5)
            .map(|c| c.iter().fold(0u8, |a, &b| (a << 1) | u8::from(b)))
            .collect();
        if symbols.len() <= 80 {
            return vec![mr_codec::codex32::wrap(&symbols).expect("wraps")];
        }
        w.pad_to(8);
        let bytes: Vec<u8> =
            w.0.chunks(8)
                .map(|c| c.iter().fold(0u8, |a, &b| (a << 1) | u8::from(b)))
                .collect();
        chunked::frame(&bytes, None).expect("frames")
    }

    /// Decodes this header over `ps`.
    pub fn decode(&self, ps: &[BitRun]) -> Result<Card, Error> {
        chunked::decode_strings(&self.strings(ps), T)
    }
}

/// Card `name`'s header as the spec's grammar writes it (the build should
/// write exactly this).
pub fn spec(name: &str) -> Spec {
    let hj = &entry(name)["header"];
    let ps = payloads(name);
    let shapes = hj["shapes"].as_array().unwrap();
    let addendum = matches!(link(name), Some(CardLink::Addendum { .. }));
    let blocks = shapes
        .iter()
        .enumerate()
        .map(|(k, s)| Block {
            units: s["units"].as_u64().unwrap() as u8,
            slots: s["slots"].as_u64().unwrap() as u8,
            seats: if k >= 1 || addendum { mapping(s) } else { None },
            n_over: None,
            total_bits: (k + 1 < shapes.len()).then(|| ps[k].bit_len() as u32),
        })
        .collect();
    Spec {
        horizon: None,
        floor: false,
        successor_flag: None,
        addendum_flag: None,
        link: link(name).map(|l| match l {
            CardLink::Successor {
                pred_digest,
                pred_set_id,
            } => RawLink::Successor(pred_digest, pred_set_id),
            CardLink::Addendum {
                parent_set_id,
                sigma_base,
                n_new,
            } => RawLink::Addendum(parent_set_id, sigma_base, n_new),
        }),
        shape_table: Some((shapes.len() as u8, hj["s_total"].as_u64().unwrap() as u16)),
        blocks,
        seat_map: hj["seat_map"]
            .as_array()
            .map(|l| l.iter().map(|x| x.as_u64().unwrap() as u8).collect()),
        bundle: None,
        convention: true,
        rounds: hj["rounds"].as_array().map(|a| {
            a.iter()
                .map(|r| (r[0].as_u64().unwrap() as u8, r[1].as_u64().unwrap() as u32))
                .collect()
        }),
    }
}

/// Asserts `r` is refused with exactly `want` and its text.
#[track_caller]
pub fn refused(r: Result<Card, Error>, want: Error, text: &str) {
    match r {
        Ok(_) => panic!("decoded; want {want:?}"),
        Err(e) => {
            assert_eq!(e, want, "{e}");
            assert_eq!(e.to_string(), text);
        }
    }
}

/// 4 bytes as 8 lower-case hex digits.
pub fn hex4(b: [u8; 4]) -> String {
    format!("{:08x}", u32::from_be_bytes(b))
}

pub mod hand;
pub use hand::wide_check_cases;

/// A raw addendum of `parent` in the spec's grammar (for the refusal rows):
/// σ_base `sigma`, `n_new` seats, the seat map `letters` (`None`: seat =
/// letter), each shape `(template in its own @j, its card seats)` keyless,
/// preset `none`, S_total the parent's; a parent seat's fingerprint the
/// parent's, a new seat's `[0xA0 + s, 0, 0, 1]`. Returns the header and
/// the payloads P_k.
pub fn raw_addendum(
    parent: &Card,
    sigma: u8,
    n_new: u8,
    letters: Option<Vec<u8>>,
    shapes: &[(&str, &[u8])],
) -> (Spec, Vec<BitRun>) {
    let pf: Vec<Option<[u8; 4]>> = parent
        .card_seats()
        .fingerprints
        .iter()
        .map(|f| f.map(|f| f.to_bytes()))
        .collect();
    let mut blocks = Vec::new();
    let mut ps = Vec::new();
    for (k, (t, seats)) in shapes.iter().enumerate() {
        let mut d = mr_codec::corpus_m6::keyless(t);
        d.tlv.fingerprints = Some(
            seats
                .iter()
                .enumerate()
                .map(|(j, &s)| {
                    let f = pf.get(usize::from(s)).copied().flatten();
                    (j as u8, f.unwrap_or([0xA0 + s, 0, 0, 1]))
                })
                .collect(),
        );
        let d = card::with_convention_seat_paths(&d, seats, None, T).expect("seat paths");
        let p = card::carried_bits(&d, true).expect("carried");
        blocks.push(Block {
            units: mr_codec::walk::unit_walk(&d).expect("walk").units.len() as u8,
            slots: 1,
            seats: Some(seats.to_vec()),
            n_over: None,
            total_bits: (k + 1 < shapes.len()).then(|| p.bit_len() as u32),
        });
        ps.push(p);
    }
    let spec = Spec {
        horizon: None,
        floor: false,
        successor_flag: None,
        addendum_flag: None,
        link: Some(RawLink::Addendum(*parent.set_id().as_bytes(), sigma, n_new)),
        shape_table: Some((shapes.len() as u8, parent.header.s_total())),
        blocks,
        seat_map: letters,
        bundle: None,
        convention: true,
        rounds: None,
    };
    (spec, ps)
}

/// A one-entry bundle list's bits: a kind-2 entry of seed `parent`'s
/// BIP-85 child 24/0 with child letter `child`, BIP 84, account 0.
pub fn child_bundle(parent: u8, child: u8) -> Vec<bool> {
    let mut w = W::default();
    w.put(0, 4); // one entry
    w.put(2, 2); // kind 2
    w.put(0, 1); // held = 0
    w.put(u64::from(parent), 4);
    w.put(1, 1); // the child flag
    w.put(1, 1); // 24 words
    w.put(0, 4); // index 0
    w.put(u64::from(child), 4);
    w.put(2, 2); // BIP 84
    w.varint(0);
    w.0
}
````

#### Edit D118: `crates/mr-codec/tests/fj1_codec/hand.rs` (append)

````
//! Fold J, slice J1: hand-built cards for the chain-wide checks (spec §5d
//! *Chain-wide checks*), written by the build. Shared by the codec rows
//! (`fj1_codec`) and the CLI rows (`fj1_common`, by `#[path]`), so it
//! names nothing of either.

use md_codec::Descriptor;
use mr_codec::Network;
use mr_codec::card::{self, Card};
use mr_codec::chunked;
use mr_codec::eval::EpochAxis;
use mr_codec::header::{
    AccountSeed, BundleEntry, CardLink, Child, ChildLength, Header, Purpose, SeatMap, SeatRound,
    ShapeHeader, SlotTable,
};

const T: Network = Network::Testnet;

/// A hand-built card for the chain rows, written by the build: each shape
/// `(template in its own @j, its card seats)`, preset `none`; `letters`
/// the written seat map (one 4-bit letter per card seat, A = 0); each
/// shape's Fingerprints TLV entry of card seat `s` is `fp(s)`, none when
/// `fp(s)` is `None`; `axis` and `horizon` shape 0's and the card's.
pub struct Hand<'a> {
    pub link: Option<CardLink>,
    pub letters: Vec<u8>,
    pub s_total: u16,
    pub shapes: Vec<(&'a str, Vec<u8>)>,
    pub rounds: Option<Vec<SeatRound>>,
    pub axis: EpochAxis,
    pub horizon: Option<u8>,
    pub bundle: Option<Vec<mr_codec::header::BundleEntry>>,
}

impl Hand<'_> {
    /// The card, every seat's fingerprint from `fp`.
    pub fn card(&self, fp: &dyn Fn(u8) -> Option<[u8; 4]>) -> Card {
        let addendum = matches!(self.link, Some(CardLink::Addendum { .. }));
        let ds: Vec<Descriptor> = self
            .shapes
            .iter()
            .map(|(t, seats)| {
                let mut d = mr_codec::corpus_m6::keyless(t);
                let fps: Vec<(u8, [u8; 4])> = seats
                    .iter()
                    .enumerate()
                    .filter_map(|(j, &s)| fp(s).map(|f| (j as u8, f)))
                    .collect();
                if !fps.is_empty() {
                    d.tlv.fingerprints = Some(fps);
                }
                card::with_convention_seat_paths(&d, seats, self.rounds.as_deref(), T)
                    .expect("seat paths")
            })
            .collect();
        let units = |d: &Descriptor| mr_codec::walk::unit_walk(d).expect("walk").units.len() as u8;
        let more = self.shapes[1..]
            .iter()
            .zip(&ds[1..])
            .map(|((_, seats), d)| ShapeHeader {
                axis: EpochAxis::none(),
                units: units(d),
                slots: 1,
                table: SlotTable::Preset(0),
                own_wallet: None,
                n: seats.len() as u8,
                mapping: seats.clone(),
            })
            .collect();
        let h = Header {
            axis: self.axis,
            horizon: self.horizon,
            units: units(&ds[0]),
            slots: 1,
            table: SlotTable::Preset(0),
            own_wallet: None,
            seat_map: SeatMap::Written(self.letters.clone()),
            bundle: self.bundle.clone(),
            path_convention: true,
            rounds: self.rounds.clone(),
            more_shapes: more,
            room: self.s_total - self.shapes.len() as u16,
            link: self.link,
            shape0_mapping: addendum.then(|| self.shapes[0].1.clone()),
        };
        let strings = chunked::encode_card_shapes(&h, &ds, T).expect("writes");
        chunked::decode_strings(&strings, T).expect("decodes")
    }
}

/// An addendum of `parent` (σ_base `sigma`, `n_new` seats) over `shapes`,
/// its seat map `letters`; S_total the parent's; a parent seat's
/// fingerprint the parent's, a new seat's `[0xA0 + s, 0, 0, 1]`.
pub fn addendum_of(
    parent: &Card,
    sigma: u8,
    n_new: u8,
    letters: &[u8],
    shapes: &[(&'static str, &[u8])],
) -> Card {
    let pf: Vec<Option<[u8; 4]>> = parent
        .card_seats()
        .fingerprints
        .iter()
        .map(|f| f.map(|f| f.to_bytes()))
        .collect();
    Hand {
        link: Some(CardLink::Addendum {
            parent_set_id: *parent.set_id().as_bytes(),
            sigma_base: sigma,
            n_new,
        }),
        letters: letters.to_vec(),
        s_total: parent.header.s_total(),
        shapes: shapes.iter().map(|(t, s)| (*t, s.to_vec())).collect(),
        rounds: None,
        axis: EpochAxis::none(),
        horizon: None,
        bundle: None,
    }
    .card(&|s| {
        pf.get(usize::from(s))
            .copied()
            .flatten()
            .or(Some([0xA0 + s, 0, 0, 1]))
    })
}

/// The chain-wide checks' cases over base card `n` (fixture N: seats B, C,
/// F; S_total 18; no hot seat), one per check, each `(the chain's cards,
/// the first finding's exact text)`, the failing card last and named by
/// its digest. Check 4's chain is its own base, a hand-built first card
/// with a hot seat.
pub fn wide_check_cases(n: &Card) -> Vec<(Vec<Card>, String)> {
    let dn = n.digest().to_hex();
    let pf: Vec<Option<[u8; 4]>> = n
        .card_seats()
        .fingerprints
        .iter()
        .map(|f| f.map(|f| f.to_bytes()))
        .collect();
    let fp = |s: u8| pf.get(usize::from(s)).copied().flatten();
    let link = Some(CardLink::Addendum {
        parent_set_id: *n.set_id().as_bytes(),
        sigma_base: 2,
        n_new: 0,
    });
    let one = |letters: Vec<u8>, s_total: u16, rounds: Option<Vec<SeatRound>>| Hand {
        link,
        letters,
        s_total,
        shapes: vec![("wsh(multi(1,@0,@1))", vec![0, 1])],
        rounds,
        axis: EpochAxis::none(),
        horizon: None,
        bundle: None,
    };
    let (b, c, f) = (1u8, 2u8, 5u8);
    let mut out = Vec::new();
    // 1. Nine shapes: N's two and seven on one addendum.
    let seven: [(&'static str, &[u8]); 7] = [
        ("wsh(multi(1,@0,@1))", &[0, 1]),
        ("wsh(multi(1,@0,@1))", &[0, 2]),
        ("wsh(multi(1,@0,@1))", &[1, 2]),
        ("wsh(multi(2,@0,@1))", &[0, 1]),
        ("wsh(multi(2,@0,@1))", &[0, 2]),
        ("wsh(multi(2,@0,@1))", &[1, 2]),
        ("wsh(multi(1,@0,@1,@2))", &[0, 1, 2]),
    ];
    out.push((
        vec![n.clone(), addendum_of(n, 2, 0, &[b, c, f], &seven)],
        "this chain has 9 shapes: a chain holds at most 8".to_owned(),
    ));
    // 2. 33 card seats: N's 3, an addendum adding 29 (@3 … @31) in two
    // shapes, another adding 1 (@31 again).
    let t15 = "wsh(multi(1,@0,@1,@2,@3,@4,@5,@6,@7,@8,@9,@10,@11,@12,@13,@14))";
    let t14 = "wsh(multi(1,@0,@1,@2,@3,@4,@5,@6,@7,@8,@9,@10,@11,@12,@13))";
    let s1: Vec<u8> = (3..18).collect();
    let s2: Vec<u8> = (18..32).collect();
    let mut l32 = vec![b, c, f];
    l32.extend((3..32u8).map(|i| i % 16));
    out.push((
        vec![
            n.clone(),
            addendum_of(n, 2, 29, &l32, &[(t15, &s1), (t14, &s2)]),
            addendum_of(n, 4, 1, &l32, &[("wsh(multi(1,@0,@1))", &[0, 31])]),
        ],
        "this chain has 33 card seats: a chain holds at most 32".to_owned(),
    ));
    // 3. New seats at @5 where the chain's next seat is @3.
    let a = addendum_of(
        n,
        2,
        1,
        &[b, c, f, 3, 4, 6],
        &[("wsh(multi(2,@0,@1))", &[0, 5])],
    );
    let text = format!(
        "card {}'s new seats start at @5, but this chain's next seat is @3",
        a.digest().to_hex()
    );
    out.push((vec![n.clone(), a], text));
    // 4. The hot seat in shapes of two cards: a first card with J1's
    // template on @0 (B) and @1 (C, the hot seat: parent F's child 24/0,
    // child letter C), and an addendum whose shape uses @1.
    let hot = Hand {
        link: None,
        letters: vec![b, c],
        s_total: 17,
        shapes: vec![(
            "wsh(or_d(pk(@0),and_v(v:pkh(@1),older(52560))))",
            vec![0, 1],
        )],
        rounds: None,
        axis: EpochAxis::none(),
        horizon: None,
        bundle: Some(vec![BundleEntry::Account {
            seed: AccountSeed::Letter {
                letter: f,
                child: Some(Child {
                    length: ChildLength::Words24,
                    index: 0,
                    child_letter: c,
                }),
            },
            purpose: Purpose::Bip84,
            account: 0,
        }]),
    }
    .card(&|s| Some([0x10 + s, 2, 3, 4]));
    let a = addendum_of(&hot, 1, 0, &[b, c], &[("wsh(multi(1,@0,@1))", &[0, 1])]);
    let text = format!(
        "seat @1, the hot seat, is in shape 0 of card {} and in shape 0 of card {}: the hot seat is in one shape of a chain",
        hot.digest().to_hex(),
        a.digest().to_hex()
    );
    out.push((vec![hot, a], text));
    // 5. Two equal shapes across cards: N's shape 1 again.
    let a = addendum_of(
        n,
        2,
        0,
        &[b, c],
        &[("wsh(or_d(pk(@0),and_v(v:pk(@1),older(52560))))", &[0, 1])],
    );
    let text = format!(
        "shape 1 of card {dn} and shape 0 of card {} are the same shape: a chain holds each shape once",
        a.digest().to_hex()
    );
    out.push((vec![n.clone(), a], text));
    // 6. A Fingerprints entry in one card's shape and not another's, and
    // one that differs.
    let a = one(vec![b, c], 18, None).card(&|s| (s == 1).then(|| fp(1).expect("C's")));
    let text = format!(
        "malformed: seat @0's Fingerprints entry is in shape 0 of card {dn} but not in shape 0 of card {}",
        a.digest().to_hex()
    );
    out.push((vec![n.clone(), a], text));
    let a = one(vec![b, c], 18, None).card(&|s| if s == 0 { Some([9, 9, 9, 9]) } else { fp(s) });
    let text = format!(
        "malformed: seat @0's Fingerprints entry differs between shape 0 of card {dn} and shape 0 of card {}",
        a.digest().to_hex()
    );
    out.push((vec![n.clone(), a], text));
    // 7. A repeated value that differs: a letter, a round, S_total, the
    // horizon. (The purpose number: version 0 writes and reads 270028
    // only, so no card can repeat it differently; its text is pinned by
    // the row through `chain_text::repeats`.)
    let a = one(vec![b, 3], 18, None).card(&fp);
    let text = format!(
        "card {} repeats seat @1's letter differently: D where card {dn} has C",
        a.digest().to_hex()
    );
    out.push((vec![n.clone(), a], text));
    let a = one(vec![b, c], 18, Some(vec![SeatRound { seat: 1, round: 1 }])).card(&fp);
    let text = format!(
        "card {} repeats seat @1's round differently: 1 where card {dn} has 0",
        a.digest().to_hex()
    );
    out.push((vec![n.clone(), a], text));
    let a = one(vec![b, c], 20, None).card(&fp);
    let text = format!(
        "card {} repeats S_total differently: 20 where card {dn} has 18",
        a.digest().to_hex()
    );
    out.push((vec![n.clone(), a], text));
    let a = Hand {
        axis: EpochAxis {
            delta_height: Some(52_560),
            ..EpochAxis::none()
        },
        horizon: Some(20),
        shapes: vec![(
            "wsh(or_d(pk(@0),and_v(v:pkh(@1),after(1260000))))",
            vec![0, 1],
        )],
        ..one(vec![b, c], 18, None)
    }
    .card(&fp);
    let text = format!(
        "card {} repeats the horizon differently: 20 where card {dn} has none",
        a.digest().to_hex()
    );
    out.push((vec![n.clone(), a], text));
    out
}
````

#### Edit D119: `crates/mr-codec/tests/fj1_wire.rs` (append)

````
//! Fold J, slice J1, the wire (TRACE section "Fold J, slice J1", rows
//! `fj1_hdr_*` and `fj1_id_*`; spec §3 *Shapes*, §5d).

use crate::fj1_codec::{self as f, RawLink};
use mr_codec::Error;
use mr_codec::header::{CardLink, card_flag};
use mr_codec::rows::CardRows;

#[test]
fn fj1_hdr_identity_matches_independent_script() {
    // Spec §3 *Shapes* ("The successor link is 128 bits; the addendum link
    // 77 bits"), §5d: the cards N, A, A2, S, SA and R rebuilt from
    // `scripts/fold-j1-identity.py`'s inputs, written by the build, decoded,
    // and every output compared with the script's.
    let cards = f::json()["cards"].as_array().expect("cards");
    let names: Vec<&str> = cards.iter().map(|c| c["name"].as_str().unwrap()).collect();
    assert_eq!(names, ["N", "A", "A2", "S", "SA", "R"]);
    for name in names {
        let card = f::card(name);
        let out = &f::entry(name)["out"];
        let ps = f::payloads(name);
        let lengths: Vec<usize> = ps[..ps.len() - 1].iter().map(|p| p.bit_len()).collect();
        assert_eq!(
            card.header
                .encode_with_lengths(&CardRows, &lengths)
                .unwrap()
                .to_bit_string(),
            out["header_bits"].as_str().unwrap(),
            "{name}: header bits"
        );
        // The spec's grammar, written in the test, gives the same card.
        assert_eq!(
            f::spec(name).strings(&ps),
            f::strings(name),
            "{name}: the spec writer"
        );
        assert_eq!(card.header.link, f::link(name), "{name}: Header::link");
        assert_eq!(
            card.set_id().to_hex(),
            out["set_id"].as_str().unwrap(),
            "{name}: set id"
        );
        assert_eq!(
            card.digest().to_hex(),
            out["digest"].as_str().unwrap(),
            "{name}: digest"
        );
        let ids = out["display_ids"].as_array().unwrap();
        assert_eq!(card.shape_count(), ids.len(), "{name}");
        for (k, id) in ids.iter().enumerate() {
            let shape = card.shape(k).unwrap();
            assert_eq!(
                f::hex4(shape.display_id()),
                id.as_str().unwrap(),
                "{name}: shape {k}"
            );
            assert_eq!(shape.payload().p, ps[k], "{name}: P_{k}");
            assert_eq!(
                shape.seats(),
                f::shape_seats(name)[k],
                "{name}: shape {k}'s seats"
            );
        }
        for ch in out["chains"].as_array().unwrap() {
            let [k, e, s, want] = [0, 1, 2, 3].map(|i| ch[i].as_u64().unwrap());
            // The cards have no epoch axis, so only epoch 0 is a member;
            // every (e, s) is checked on the chain layout the evaluator
            // carries (S_total, base_k), epoch 0 on the member too.
            let ev = card.shape(k as usize).unwrap().evaluator();
            let (s_total, base) = ev.chain_layout();
            assert_eq!(
                2 * (u64::from(s_total) * e + u64::from(base) + s),
                want,
                "{name}: shape {k} ({e}, {s})"
            );
            if e == 0 {
                let m = ev
                    .member(e, s as usize)
                    .unwrap_or_else(|x| panic!("{name}: ({k}, {e}, {s}): {x}"));
                assert_eq!(
                    u64::from(m.chain),
                    want,
                    "{name}: shape {k} member ({e}, {s})"
                );
            }
        }
    }
}

#[test]
fn fj1_hdr_both_flags_refused() {
    // Spec §3 *Shapes*, decode texts: both flags set, refused when flag
    // bit 2 is read; a card ending at bit 2 gives the same text.
    let mut s = f::spec("N");
    s.successor_flag = Some(true);
    s.addendum_flag = Some(true);
    f::refused(
        s.decode(&f::payloads("N")),
        Error::SuccessorAndAddendum,
        "malformed: the successor and addendum flags are both set",
    );
    let mut w = f::W::default();
    w.put(0, 3);
    for i in 0..=card_flag::ADDENDUM {
        w.put(
            u64::from(i == card_flag::SUCCESSOR || i == card_flag::ADDENDUM),
            1,
        );
    }
    w.pad_to(5);
    let symbols: Vec<u8> =
        w.0.chunks(5)
            .map(|c| c.iter().fold(0u8, |a, &b| (a << 1) | u8::from(b)))
            .collect();
    assert_eq!(
        mr_codec::header::decode(&symbols, &CardRows).unwrap_err(),
        Error::SuccessorAndAddendum
    );
}

#[test]
fn fj1_hdr_sigma_base_zero_refused() {
    let mut s = f::spec("A");
    let Some(RawLink::Addendum(p, _, n)) = s.link else {
        panic!("A is an addendum")
    };
    s.link = Some(RawLink::Addendum(p, 0, n));
    f::refused(
        s.decode(&f::payloads("A")),
        Error::SigmaBaseZero,
        "malformed: σ_base is 0 on an addendum card",
    );
}

#[test]
fn fj1_hdr_addendum_s_total_below_slots_refused() {
    let mut s = f::spec("A");
    let Some(RawLink::Addendum(p, _, n)) = s.link else {
        panic!("A is an addendum")
    };
    s.link = Some(RawLink::Addendum(p, 18, n));
    f::refused(
        s.decode(&f::payloads("A")),
        Error::AddendumSlotsBeyondTotal {
            total: 18,
            first: 18,
            last: 18,
        },
        "malformed: S_total is 18, below the addendum's slots 18 … 18",
    );
    s.link = Some(RawLink::Addendum(p, 17, n));
    let c = s.decode(&f::payloads("A")).expect("σ_base 17 decodes");
    assert!(matches!(
        c.header.link,
        Some(CardLink::Addendum { sigma_base: 17, .. })
    ));
}

#[test]
fn fj1_hdr_addendum_n_new_above_m_refused() {
    let mut s = f::spec("A");
    let Some(RawLink::Addendum(p, sigma, _)) = s.link else {
        panic!("A is an addendum")
    };
    s.link = Some(RawLink::Addendum(p, sigma, 5));
    f::refused(
        s.decode(&f::payloads("A")),
        Error::AddendumNewSeats { n_new: 5, m: 4 },
        "malformed: an addendum card adds 5 seats but has 4",
    );
}

#[test]
fn fj1_hdr_addendum_rule_5_new_seats_only() {
    // A decodes although its shapes use neither @1 nor @2.
    f::card("A");
    let mut s = f::spec("A");
    let Some(RawLink::Addendum(p, sigma, _)) = s.link else {
        panic!("A is an addendum")
    };
    s.link = Some(RawLink::Addendum(p, sigma, 2));
    f::refused(
        s.decode(&f::payloads("A")),
        Error::CardSeatUnused(2),
        "malformed: card seat @2 is used by no shape",
    );
}

#[test]
fn fj1_hdr_grammar_link_fields() {
    // Spec §3 *Shapes*, the grammar: a successor writes pred_digest then
    // pred_set_id after the horizon field and before K; an addendum
    // parent_set_id, σ_base, n_new, and shape 0's fields (j) and (k). The
    // spec writer equals the build's header on S, A and SA, and each
    // decodes back to its header.
    for name in ["S", "A", "SA"] {
        let ps = f::payloads(name);
        let lengths: Vec<usize> = ps[..ps.len() - 1].iter().map(|p| p.bit_len()).collect();
        let want = f::header(name);
        let bits = want
            .encode_with_lengths(&CardRows, &lengths)
            .unwrap()
            .to_bit_string();
        let spec: String = f::spec(name)
            .bits()
            .0
            .iter()
            .map(|&b| if b { '1' } else { '0' })
            .collect();
        assert_eq!(bits, spec, "{name}: the header bits");
        let card = f::card(name);
        assert_eq!(card.header, want.canonical(), "{name}: decodes back");
        assert!(card.header.link.is_some(), "{name}: Header::link");
        // No horizon: the link starts right after the 3 + 8 bits.
        let link = &bits[11..];
        match want.link {
            Some(CardLink::Successor {
                pred_digest,
                pred_set_id,
            }) => {
                let hex = |b: &[u8; 8]| -> String {
                    b.iter().fold(String::new(), |t, x| t + &format!("{x:08b}"))
                };
                assert_eq!(&link[..64], hex(&pred_digest), "{name}: pred_digest");
                assert_eq!(&link[64..128], hex(&pred_set_id), "{name}: pred_set_id");
                // K − 1 then S_total − 1 follow.
                assert_eq!(&link[128..131], format!("{:03b}", card.shape_count() - 1));
            }
            Some(CardLink::Addendum {
                parent_set_id,
                sigma_base,
                n_new,
            }) => {
                let hex = |b: &[u8; 8]| -> String {
                    b.iter().fold(String::new(), |t, x| t + &format!("{x:08b}"))
                };
                assert_eq!(&link[..64], hex(&parent_set_id), "{name}: parent_set_id");
                assert_eq!(&link[64..72], format!("{sigma_base:08b}"));
                assert_eq!(&link[72..77], format!("{n_new:05b}"));
                assert_eq!(card.header.shape0_mapping, Some(vec![0, 3]));
            }
            None => panic!("{name} is a later card"),
        }
    }
}

#[test]
fn fj1_hdr_addendum_without_shape_table_refused() {
    let mut s = f::spec("A");
    s.shape_table = None;
    f::refused(
        s.decode(&f::payloads("A")),
        Error::AddendumWithoutShapeTable,
        "malformed: an addendum card without the shape table",
    );
}

#[test]
fn fj1_hdr_link_without_convention_refused() {
    let mut s = f::spec("S");
    s.convention = false;
    f::refused(
        s.decode(&f::payloads("S")),
        Error::SuccessorWithoutConvention,
        "malformed: a successor card without the path convention",
    );
    let mut s = f::spec("A");
    s.convention = false;
    f::refused(
        s.decode(&f::payloads("A")),
        Error::AddendumWithoutConvention,
        "malformed: an addendum card without the path convention",
    );
}

#[test]
fn fj1_hdr_addendum_bundle_flag_refused() {
    let mut s = f::spec("A");
    s.bundle = Some(f::child_bundle(1, 6));
    f::refused(
        s.decode(&f::payloads("A")),
        Error::AddendumWithBundle,
        "malformed: an addendum card with a bundle list",
    );
}

#[test]
fn fj1_hdr_floor_flag_still_refused() {
    let mut s = f::spec("N");
    s.horizon = Some(20);
    s.floor = true;
    f::refused(
        s.decode(&f::payloads("N")),
        Error::ReservedFlag("floor"),
        "malformed: reserved flag set on a v1 card",
    );
    // The successor and addendum flags are no longer reserved.
    assert!(matches!(
        f::card("S").header.link,
        Some(CardLink::Successor { .. })
    ));
    assert!(matches!(
        f::card("A").header.link,
        Some(CardLink::Addendum { .. })
    ));
}

#[test]
fn fj1_hdr_addendum_shape0_rules_4_and_9() {
    // Rule 4: shape 0 with two equal mapping entries.
    let mut s = f::spec("A");
    s.blocks[0].seats = Some(vec![0, 0]);
    f::refused(
        s.decode(&f::payloads("A")),
        Error::ShapeMappingRepeat { shape: 0, seat: 0 },
        "malformed: shape 0 maps two of its seats to card seat @0",
    );
    // Rule 9: a two-leaf tap tree whose leaves sit on card seats 3, 0 in
    // that branch order (the internal key on seat 1); in the canonical
    // order 0, 3 it decodes.
    let n = f::card("N");
    let tap = "tr(@0,{pk(@1),pk(@2)})";
    let (s, ps) = f::raw_addendum(&n, 2, 1, Some(vec![1, 2, 5, 6]), &[(tap, &[1, 3, 0])]);
    f::refused(
        s.decode(&ps),
        Error::TapBranchOrder { shape: 0 },
        "malformed: shape 0 has a tap-tree branch whose first subtree does not hold the lower card seat",
    );
    let (s, ps) = f::raw_addendum(&n, 2, 1, Some(vec![1, 2, 5, 6]), &[(tap, &[1, 0, 3])]);
    s.decode(&ps).expect("the canonical branch order decodes");
}

#[test]
fn fj1_hdr_addendum_m_from_shapes() {
    // Under seat = letter with identity letters A … D: m = 4 from the
    // shapes, the new seat @3.
    let mut s = f::spec("A");
    s.seat_map = None;
    let c = s.decode(&f::payloads("A")).expect("decodes");
    assert_eq!(c.seat_letters, vec![0, 1, 2, 3]);
    assert!(matches!(
        c.header.link,
        Some(CardLink::Addendum { n_new: 1, .. })
    ));
}

#[test]
fn fj1_hdr_addendum_m_is_highest_mapped_plus_one() {
    // AM: n_new 0, one shape on card seats 0 and 1, seat = letter clear.
    let n = f::card("N");
    let am = [("wsh(multi(1,@0,@1))", &[0u8, 1][..])];
    let (s, ps) = f::raw_addendum(&n, 2, 0, Some(vec![1, 2, 5]), &am);
    f::refused(
        s.decode(&ps),
        Error::CardSeatUnused(2),
        "malformed: card seat @2 is used by no shape",
    );
    let (s, ps) = f::raw_addendum(&n, 2, 0, Some(vec![1, 2]), &am);
    assert_eq!(s.decode(&ps).expect("m 2 decodes").seat_letters.len(), 2);
    assert_eq!(f::card("A").seat_letters.len(), 4);
}

#[test]
fn fj1_id_link_fields_in_set_id_and_digest() {
    let (n, s, a) = (f::card("N"), f::card("S"), f::card("A"));
    assert_ne!(s.set_id(), n.set_id());
    assert_ne!(a.set_id(), n.set_id());
    let ps = f::payloads("S");
    let mut zero = f::spec("S");
    zero.link = Some(RawLink::Successor([0; 8], [0; 8]));
    let z = zero.decode(&ps).expect("decodes");
    assert_ne!(z.set_id(), s.set_id(), "the link fields are in B");
    let Some(RawLink::Successor(mut d, id)) = f::spec("S").link else {
        panic!("S is a successor")
    };
    d[7] ^= 1;
    let mut one = f::spec("S");
    one.link = Some(RawLink::Successor(d, id));
    let o = one.decode(&ps).expect("decodes");
    assert_ne!(o.set_id(), s.set_id());
    assert_ne!(o.digest(), s.digest());
}

#[test]
fn fj1_id_addendum_shape0_display_id() {
    // B_0 = fields a–h ‖ u8(n) ‖ the mapping 0, 3 as two 5-bit card seats ‖
    // u16be(total_bits) ‖ P_0, MSB-first, one zero pad.
    use sha2::Digest;
    let p = &f::payloads("A")[0];
    let mut w = f::W::default();
    for b in [false, false, false, false, true, false] {
        w.put(u64::from(b), 1);
    }
    w.put(1, 5); // U
    w.put(0, 5); // S − 1
    w.put(0, 2); // preset none
    w.put(2, 8); // n
    w.put(0, 5);
    w.put(3, 5);
    w.put(p.bit_len() as u64, 16);
    w.0.extend(p.to_bits());
    w.pad_to(8);
    let bytes: Vec<u8> =
        w.0.chunks(8)
            .map(|c| c.iter().fold(0u8, |a, &b| (a << 1) | u8::from(b)))
            .collect();
    let mut h = sha2::Sha256::new();
    h.update(b"mr1/shape");
    h.update(&bytes);
    let id: [u8; 4] = h.finalize()[..4].try_into().unwrap();
    let a = f::card("A");
    assert_eq!(a.shape(0).unwrap().display_id(), id);
    // N's display ids are unchanged by J1 (measured at the J1 build's base).
    let n = f::card("N");
    assert_eq!(n.shape(0).unwrap().display_hex(), "1160cd94");
    assert_eq!(n.shape(1).unwrap().display_hex(), "8ab2d409");
}
````

#### Edit D120: `crates/mr-codec/tests/fj1_chain.rs` (append)

````
//! Fold J, slice J1, the chain in mr-codec (TRACE section "Fold J, slice
//! J1", rows `fj1_chain_*` of the codec; spec §5d *Reading a chain*).

use crate::fj1_codec as f;
use mr_codec::card::Card;
use mr_codec::chain::{Chain, ChainError};

fn cards(names: &[&str]) -> Vec<Card> {
    names.iter().map(|n| f::card(n)).collect()
}

#[test]
fn fj1_chain_links_and_groups() {
    // [A, N, SA]: A links to N by set id; [A, SA]: A to SA through
    // `pred_set_id`; [SA, A, N]: one group, live base SA, N and A retired.
    for (names, sa, retired) in [
        (&["A", "N", "SA"][..], 2, &[0usize, 1][..]),
        (&["A", "SA"][..], 1, &[0][..]),
        (&["SA", "A", "N"][..], 0, &[1, 2][..]),
    ] {
        let c = Chain::read(&cards(names)).expect("one group");
        assert_eq!(
            c.groups(),
            vec![(0..names.len()).collect::<Vec<_>>()],
            "{names:?}"
        );
        assert_eq!(c.live_bases(), vec![sa], "{names:?}");
        for &i in retired {
            assert!(c.is_retired(i), "{names:?}: {}", names[i]);
        }
        assert!(!c.is_retired(sa));
    }
    // A's link to SA is through SA's `pred_set_id`.
    let c = Chain::read(&cards(&["A", "SA"])).unwrap();
    assert_eq!(c.link_of(0), Some(1));
    // A card given twice is read once (J1 plan review r2 s1-3 I-1, owner
    // ruling 2026-10-15 R6): one group, no finding, the copy unlinked.
    let c = Chain::read(&cards(&["A", "N", "A"])).expect("one group");
    assert_eq!(c.groups(), vec![vec![0, 1, 2]]);
    assert!(c.warnings().is_empty(), "{:?}", c.warnings());
    assert_eq!(c.dup_of(2), Some(0));
    assert_eq!(c.link_of(2), None);
    assert_eq!(c.live_bases(), vec![1]);
    assert_eq!(c.live_base_of(2), Some(1));
    assert!(!c.is_retired(2));
    assert_eq!(c.room(), 15);
    assert_eq!(c.next_free_slot(), 3);
    let c = Chain::read(&cards(&["N", "N"])).expect("one group");
    assert_eq!(c.groups(), vec![vec![0, 1]]);
    assert!(c.warnings().is_empty(), "{:?}", c.warnings());
    assert_eq!(c.live_bases(), vec![0]);
    assert_eq!(c.dup_of(1), Some(0));
    let c = Chain::read(&cards(&["S", "N", "S"])).expect("one group");
    assert_eq!(c.groups(), vec![vec![0, 1, 2]]);
    assert!(c.warnings().is_empty(), "{:?}", c.warnings());
    assert_eq!(c.live_bases(), vec![0]);
    assert!(c.is_retired(1) && !c.is_retired(2));
    assert_eq!(c.dup_of(2), Some(0));
}

#[test]
fn fj1_chain_live_and_retired() {
    let c = Chain::read(&cards(&["N", "S"])).unwrap();
    assert_eq!(c.live_bases(), vec![1]);
    assert!(c.is_retired(0) && !c.is_retired(1));
    let c = Chain::read(&cards(&["N", "A"])).unwrap();
    assert_eq!(c.live_bases(), vec![0]);
    assert!(!c.is_retired(0) && !c.is_retired(1), "A is a live addendum");
    let c = Chain::read(&cards(&["N"])).unwrap();
    assert_eq!(c.live_bases(), vec![0]);
    let c = Chain::read(&cards(&["S", "N", "A"])).unwrap();
    assert_eq!(c.live_bases(), vec![0]);
    assert!(c.is_retired(1) && c.is_retired(2));
    assert_eq!(c.live_base_of(2), Some(0));
}

#[test]
fn fj1_chain_wide_checks_texts() {
    // Spec §5d *Chain-wide checks* 1 to 7, each the exact text, the first
    // failing pair only, on hand-built chains over N.
    let cases = f::wide_check_cases(&f::card("N"));
    assert_eq!(cases.len(), 11);
    for (cards, want) in cases {
        let c = Chain::read(&cards).expect("one linked group");
        assert_eq!(
            c.warnings().first().map(ChainError::to_string).as_deref(),
            Some(want.as_str())
        );
    }
    // The purpose number's form, which no version-0 card reaches.
    assert_eq!(
        mr_codec::chain_text::repeats("aa", "the purpose number", "1", "bb", "270028"),
        "card aa repeats the purpose number differently: 1 where card bb has 270028"
    );
}
````

#### Edit D121: `scripts/fold-j1-identity.py` (append)

````
#!/usr/bin/env python3
"""Fold J slice J1's independent identity vectors (spec "Fold J, slice
J1", Build impact (1); TRACE row `fj1_hdr_identity_matches_independent_script`;
plan `design/PLAN_build_fold-j1.md`).

Writes `crates/mr-codec/tests/vectors/fold_j1_identity.json`: for each of
the six TRACE fixture cards N, A, A2, S, SA and R, its header bits, set
id, card digest, each shape's display id and the chain index of each
(shape, epoch, slot) listed. Every value is computed here, with the Python
standard library only, from the spec's text (`design/SPEC_refugium_mr1.md`
§3 *Shapes*: "The card's grammar" with the successor and addendum links,
"Shape block k" with fields (j) and (k) on an addendum's shape 0,
"Identity"; §5d: member (e, s) of addendum shape k uses chain
`c = 2·(S_total·e + σ)`, σ = σ_base + Σ_{j<k} S_j + s), never from `mr`'s
code. A link field is computed from the card it names (S's `pred_digest`
and `pred_set_id` are N's digest and set id, computed here first).

Inputs, written below (`CARDS`): each card's header field values and each
shape's carried payload P_k as hex with its bit length. P_k is md-codec's
`encode_payload_unadmitted` of the shape's payload (path-less under the
path convention), which fold J does not change: each was measured at
`53113fef` from a first card `mr create` made with the same template in
local seats and the same seeds' Fingerprints TLV entries (the TRACE
fixture seeds `root_fixtures::own_seed(L, i, "")`), so the build's later
cards carry the same P_k.

    python3 scripts/fold-j1-identity.py           # write the JSON
    python3 scripts/fold-j1-identity.py --check   # regenerate and diff it

`--check` exits 1 when the committed file differs from what this script
writes, 0 when it is the same.
"""

from __future__ import annotations

import argparse
import hashlib
import json
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
OUT = ROOT / "crates" / "mr-codec" / "tests" / "vectors" / "fold_j1_identity.json"

# Spec §3 *Purpose number on the card*: the value version 0 writes under
# the path-convention flag.
PURPOSE_NUMBER = 270028

# The measured payloads (see the module doc): P_k bit length and hex.
N0 = (176, "2082001821822182f988d8cd58a6d4480cdec022b94b")  # multi(2,@0,@1,@2): B, C, F
N1 = (188, "20420018260a2669570000335402f091b19ab15b51203370")  # or_d(pk,and_v(v:pk,older)): B, C
A0 = (136, "204200182182142f091b19ab152a3ed0c9")  # multi(2,@0,@1): B, G
A2_0 = (136, "204200182182142f096a24066f2a3ed0c9")  # multi(2,@0,@1): C, G
S0 = (176, "2082001821822182f988d8cd58a6d4480cded07494bc")  # multi(2,@0,@1,@2): B, C, H

# Seed letters as 4-bit values (A = 0).
B, C, F, G, H = 1, 2, 5, 6, 7

# The cards, in an order where every card a link names comes first. Field
# names follow the spec: per shape (f) U = units, (g) S_k = slots, (h)
# preset (an id), (j) n and (k) mapping (k >= 1, and shape 0 of an
# addendum); `s_total` is S_total; `link` is None (a first card),
# {"successor": card name} or {"addendum": parent card name, "sigma_base",
# "n_new"}. `chains` lists the (shape, epoch, slot) whose chain index is
# computed.
CARDS = [
    {
        "name": "N",
        "trace": "fixture N (first card, K = 2, room 16)",
        "network": "testnet",
        "header": {
            "horizon": None,
            "link": None,
            "s_total": 18,
            "seat_map": [B, C, F],
            "convention": True,
            "rounds": None,
            "shapes": [
                {"units": 1, "slots": 1, "preset": 0},
                {"units": 2, "slots": 1, "preset": 0, "n": 2, "mapping": [0, 1]},
            ],
        },
        "payloads": [N0, N1],
        "chains": [(0, 0, 0), (0, 1, 0), (1, 0, 0), (1, 1, 0)],
    },
    {
        "name": "A",
        "trace": "fixture A (addendum of N: sigma_base 2, n_new 1, m 4)",
        "network": "testnet",
        "header": {
            "horizon": None,
            "link": {"addendum": "N", "sigma_base": 2, "n_new": 1},
            "s_total": 18,
            "seat_map": [B, C, F, G],
            "convention": True,
            "rounds": None,
            "shapes": [
                {"units": 1, "slots": 1, "preset": 0, "n": 2, "mapping": [0, 3]},
            ],
        },
        "payloads": [A0],
        "chains": [(0, 0, 0), (0, 1, 0)],
    },
    {
        "name": "A2",
        "trace": "fixture A2 (addendum of N given A: sigma_base 3, n_new 0)",
        "network": "testnet",
        "header": {
            "horizon": None,
            "link": {"addendum": "N", "sigma_base": 3, "n_new": 0},
            "s_total": 18,
            "seat_map": [B, C, F, G],
            "convention": True,
            "rounds": None,
            "shapes": [
                {"units": 1, "slots": 1, "preset": 0, "n": 2, "mapping": [1, 3]},
            ],
        },
        "payloads": [A2_0],
        "chains": [(0, 0, 0), (0, 1, 0)],
    },
    {
        "name": "S",
        "trace": "fixture S (carry-over successor of N: seat @2 letter H, round 1)",
        "network": "testnet",
        "header": {
            "horizon": None,
            "link": {"successor": "N"},
            "s_total": 18,
            "seat_map": [B, C, H],
            "convention": True,
            "rounds": [(2, 1)],
            "shapes": [
                {"units": 1, "slots": 1, "preset": 0},
                {"units": 2, "slots": 1, "preset": 0, "n": 2, "mapping": [0, 1]},
            ],
        },
        "payloads": [S0, N1],
        "chains": [(0, 0, 0), (0, 1, 0), (1, 0, 0), (1, 1, 0)],
    },
    {
        "name": "SA",
        "trace": "fixture SA (S given A: three shapes, A's at sigma 2)",
        "network": "testnet",
        "header": {
            "horizon": None,
            "link": {"successor": "N"},
            "s_total": 18,
            "seat_map": [B, C, H, G],
            "convention": True,
            "rounds": [(2, 1)],
            "shapes": [
                {"units": 1, "slots": 1, "preset": 0},
                {"units": 2, "slots": 1, "preset": 0, "n": 2, "mapping": [0, 1]},
                {"units": 1, "slots": 1, "preset": 0, "n": 2, "mapping": [0, 3]},
            ],
        },
        "payloads": [S0, N1, A0],
        "chains": [(0, 0, 0), (1, 0, 0), (2, 0, 0), (2, 1, 0)],
    },
    {
        "name": "R",
        "trace": "fixture R (room successor of N: every seat round 1, room 16)",
        "network": "testnet",
        "header": {
            "horizon": None,
            "link": {"successor": "N"},
            "s_total": 18,
            "seat_map": [B, C, F],
            "convention": True,
            "rounds": [(0, 1), (1, 1), (2, 1)],
            "shapes": [
                {"units": 1, "slots": 1, "preset": 0},
                {"units": 2, "slots": 1, "preset": 0, "n": 2, "mapping": [0, 1]},
            ],
        },
        "payloads": [N0, N1],
        "chains": [(0, 0, 0), (1, 0, 0)],
    },
]


class Bits:
    """An MSB-first bit list."""

    def __init__(self) -> None:
        self.b: list[int] = []

    def put(self, v: int, n: int) -> "Bits":
        if v < 0 or v >= 1 << n:
            raise ValueError(f"{v} does not fit {n} bits")
        self.b.extend((v >> (n - 1 - i)) & 1 for i in range(n))
        return self

    def put_bytes(self, data: bytes) -> "Bits":
        for byte in data:
            self.put(byte, 8)
        return self

    def varint(self, v: int) -> "Bits":
        """md1's LP4-ext varint (spec §3 "Varint encoding as md1"): a 4-bit
        length L then L bits; L = 15 escapes to the 4-bit high length, the
        extension [L_high:4][low:14][high:L_high]."""
        length = v.bit_length()
        if length <= 14:
            self.put(length, 4)
            if length:
                self.put(v, length)
        else:
            high = length - 14
            self.put(15, 4).put(high, 4).put(v & 0x3FFF, 14).put(v >> 14, high)
        return self

    def extend(self, other: list[int]) -> "Bits":
        self.b.extend(other)
        return self

    def packed(self) -> bytes:
        """Packed into bytes, the last zero-filled."""
        bits = self.b + [0] * (-len(self.b) % 8)
        return bytes(
            sum(bit << (7 - i) for i, bit in enumerate(bits[k : k + 8]))
            for k in range(0, len(bits), 8)
        )


def payload_bits(nbits: int, hexs: str) -> list[int]:
    data = bytes.fromhex(hexs)
    bits = [(data[i // 8] >> (7 - i % 8)) & 1 for i in range(len(data) * 8)]
    if nbits > len(bits) or any(bits[nbits:]):
        raise ValueError("P's hex holds bits past its length")
    return bits[:nbits]


def shape_block_a_to_h(w: Bits, s: dict) -> None:
    """Fields (a) … (h) of a shape block (none of these cards has a delta,
    an anchor or an own-wallet field: the six shape flags are 0 but the
    preset flag)."""
    for f in [False, False, False, False, s.get("preset") is not None, False]:
        w.put(int(f), 1)
    w.put(s["units"], 5)  # (f) U written as its value
    w.put(s["slots"] - 1, 5)  # (g)
    w.put(s["preset"], 2)  # (h) the preset id, 2 bits


def header_bits(h: dict, lengths: list[int], set_id_form: bool, done: dict) -> Bits:
    """The card's header (spec §3 *Shapes*, "The card's grammar", with the
    successor and addendum links read straight after the horizon field);
    in the set id's form the horizon, bundle and seat-letter card flags are
    cleared and the horizon field, m and the seat map omitted. The
    successor and addendum flags and the link fields stay in both forms."""
    shapes = h["shapes"]
    k_count = len(shapes)
    link = h["link"]
    addendum = link is not None and "addendum" in link
    successor = link is not None and "successor" in link
    card = not set_id_form
    w = Bits()
    w.put(0, 3)  # the version: 0
    card_flags = [
        h["horizon"] is not None and card,
        successor,
        addendum,
        True,  # the shape table: every card here has room or K >= 2
        False,  # bundle (none here)
        h["convention"],
        h["rounds"] is not None,
        h["seat_map"] is None and card,
    ]
    for f in card_flags:
        w.put(int(f), 1)
    if h["horizon"] is not None and card:
        w.put(h["horizon"], 5).put(0, 1)  # the horizon and the floor flag
    if successor:
        pred = done[link["successor"]]
        w.put_bytes(bytes.fromhex(pred["digest"]))  # pred_digest, 64 bits
        w.put_bytes(bytes.fromhex(pred["set_id"]))  # pred_set_id, 64 bits
    if addendum:
        parent = done[link["addendum"]]
        w.put_bytes(bytes.fromhex(parent["set_id"]))  # parent_set_id, 64 bits
        w.put(link["sigma_base"], 8)  # σ_base
        w.put(link["n_new"], 5)  # n_new
    w.put(k_count - 1, 3).put(h["s_total"] - 1, 8)
    for k, s in enumerate(shapes):
        shape_block_a_to_h(w, s)
        if k >= 1 or addendum:
            w.put(s["n"] - 1, 5)  # (j)
            for seat in s["mapping"]:  # (k)
                w.put(seat, 5)
        if k < k_count - 1:
            w.varint(lengths[k])  # (l)
    if h["seat_map"] is not None and card:
        w.put(len(h["seat_map"]) - 1, 5)
        for letter in h["seat_map"]:
            w.put(letter, 4)
    if h["convention"]:
        w.varint(PURPOSE_NUMBER)
    if h["rounds"] is not None:
        w.put(len(h["rounds"]) - 1, 5)
        for seat, rnd in h["rounds"]:
            w.put(seat, 5).varint(rnd)
    return w


def sha256(*parts: bytes) -> bytes:
    d = hashlib.sha256()
    for p in parts:
        d.update(p)
    return d.digest()


def card_values(c: dict, done: dict) -> dict:
    h = c["header"]
    ps = [payload_bits(n, x) for n, x in c["payloads"]]
    if len(ps) != len(h["shapes"]):
        raise ValueError(f"{c['name']}: one payload per shape")
    lengths = [len(p) for p in ps]
    hb = header_bits(h, lengths[:-1], False, done)

    # Set id: SHA-256("mr1/set" ‖ B) cut to 64 bits, B the set id's header
    # form, then u16be(total_bits_k) ‖ P_k per shape, byte-padded.
    b = header_bits(h, lengths[:-1], True, done)
    for p in ps:
        b.put(len(p), 16).extend(p)
    set_id = sha256(b"mr1/set", b.packed())[:8]

    # Digest: SHA-256("mr1/card" ‖ u32be(Lh) ‖ H ‖ Σ_k (u32be(total_bits_k)
    # ‖ P_k) ‖ pad), its first 8 bytes.
    d = Bits().extend(hb.b)
    for p in ps:
        d.put(len(p), 32).extend(p)
    digest = sha256(b"mr1/card", len(hb.b).to_bytes(4, "big"), d.packed())[:8]

    # Display id: the first 32 bits of SHA-256("mr1/shape" ‖ B_k), B_k =
    # fields a–h with the own-wallet flag cleared ‖ u8(n_k) ‖ the mapping
    # as n_k 5-bit card seats (shape 0 of a first card or a successor:
    # 0 … n₀ − 1; of an addendum: its written mapping) ‖ u16be(total_bits_k)
    # ‖ P_k, MSB-first, one zero pad.
    addendum = h["link"] is not None and "addendum" in h["link"]
    ids = []
    for k, (s, p) in enumerate(zip(h["shapes"], ps)):
        if k == 0 and not addendum:
            # n₀ is P_0's md1 n: bits 5 … 9 of the payload hold n − 1.
            n0 = int("".join(map(str, p[5:10])), 2) + 1
            mapping = list(range(n0))
        else:
            mapping = s["mapping"]
        bk = Bits()
        shape_block_a_to_h(bk, s)
        bk.put(len(mapping), 8)
        for seat in mapping:
            bk.put(seat, 5)
        bk.put(len(p), 16).extend(p)
        ids.append(sha256(b"mr1/shape", bk.packed())[:4].hex())

    # Chains: c = 2·(S_total·e + σ), σ = σ_base + Σ_{j<k} S_j + s (σ_base
    # 0 on a card that is not an addendum).
    sigma_base = h["link"]["sigma_base"] if addendum else 0
    chains = []
    for k, e, s in c["chains"]:
        base = sigma_base + sum(x["slots"] for x in h["shapes"][:k])
        chains.append([k, e, s, 2 * (h["s_total"] * e + base + s)])

    return {
        "header_bits": "".join(map(str, hb.b)),
        "set_id": set_id.hex(),
        "digest": digest.hex(),
        "display_ids": ids,
        "chains": chains,
    }


def document() -> str:
    cards = []
    done: dict = {}
    for c in CARDS:
        out = card_values(c, done)
        done[c["name"]] = out
        h = dict(c["header"])
        h["rounds"] = [list(r) for r in h["rounds"]] if h["rounds"] is not None else None
        cards.append(
            {
                "name": c["name"],
                "trace": c["trace"],
                "network": c["network"],
                "header": h,
                "shapes": [{"p_bits": n, "p_hex": x} for n, x in c["payloads"]],
                "out": out,
            }
        )
    doc = {
        "note": "Written by scripts/fold-j1-identity.py (stdlib Python, from the "
        "spec's text); checked by the codec row "
        "fj1_hdr_identity_matches_independent_script. Not written by `mr vectors`.",
        "cards": cards,
    }
    return json.dumps(doc, indent=2, ensure_ascii=False) + "\n"


def main() -> int:
    ap = argparse.ArgumentParser(description=__doc__.split("\n\n")[0])
    ap.add_argument(
        "--check",
        action="store_true",
        help="regenerate and compare with the committed file",
    )
    a = ap.parse_args()
    text = document()
    if a.check:
        try:
            have = OUT.read_text(encoding="utf-8")
        except OSError as e:
            print(f"fold-j1-identity: cannot read {OUT}: {e}", file=sys.stderr)
            return 1
        if have != text:
            print(
                f"fold-j1-identity: {OUT.relative_to(ROOT)} differs from what the "
                "script writes",
                file=sys.stderr,
            )
            return 1
        print(f"fold-j1-identity: {OUT.relative_to(ROOT)} matches ({len(CARDS)} cards)")
        return 0
    OUT.write_text(text, encoding="utf-8")
    print(f"fold-j1-identity: wrote {OUT.relative_to(ROOT)} ({len(CARDS)} cards)")
    return 0


if __name__ == "__main__":
    sys.exit(main())
````

#### Edit D122: `design/TRACE_mr_v0_1.md` (replace)

````
| §3 *Shapes* | L10051-10052 | card flags 8 bits: horizon, successor(0), addendum(0), shape-table, bundle, path-convention, rounds, seat=letter | (fold I FI-1 re-quote) seat=letter is card flag bit 7, after rounds; `CARD_FLAG_COUNT` 8, `SHAPE_FLAG_COUNT` 6; shape block 0's 6 flags follow the card fields | A | M4 | m4_hdr_flag_bit11_position | |
````

````
| §3 *Shapes* | L11036-11037 | card flags 8 bits: horizon(0), successor(1), addendum(2), shape-table(3), bundle(4), path-convention(5), rounds(6), seat=letter(7) | (fold I FI-1 re-quote; fold J J1 re-quote) seat=letter is card flag bit 7, after rounds; `CARD_FLAG_COUNT` 8, `SHAPE_FLAG_COUNT` 6; shape block 0's 6 flags follow the card fields | A | M4 | m4_hdr_flag_bit11_position | |
````

#### Edit D123: `design/TRACE_mr_v0_1.md` (replace)

````
| §3 *Shapes* | L10091-10092 | 1 successor, addendum or floor flag set | (fold I FI-1 re-quote) successor (card flag bit 1) and addendum (bit 2) set refused, "malformed: reserved flag set on a v1 card", before later fields (canonical rule 1) | D | M4 | m4_hdr_reserved_successor_flag | |
````

````
| §3 *Shapes* | L11121-11128 | "1 the successor and addendum flags both set" | (fold J J1 re-quote) canonical rule 1 as J1 writes it, each refused when the later of its two flags is read: the successor flag (card flag bit 1) without the path-convention flag, "malformed: a successor card without the path convention" (at bit 5); with the bits after the successor flag ones, the addendum flag set too, "malformed: the successor and addendum flags are both set" (at bit 2); a card ending right after the successor flag, the truncation refusal naming the flags field; the addendum flag (bit 2) without the shape-table flag, "malformed: an addendum card without the shape table" (at bit 3); the addendum flag with the shape table and without the path-convention flag, "malformed: an addendum card without the path convention" (canonical rule 1's text before rule 2's, at bit 5); the corpus vector `m4_hdr_vec_successor_flag_refused` refuses with the successor's text | D | M4 | m4_hdr_reserved_successor_flag | |
````

#### Edit D124: `design/TRACE_mr_v0_1.md` (replace)

````
| §3 *Shapes* | L10051 | successor(0), addendum(0) | (fold I FI-1 re-quote) writers emit the successor, addendum and floor flags 0 | A | M4 | m4_hdr_writer_reserved_zero | |
````

````
| §3 *Shapes* | L11060-11062 | "A card with both flags 0 (a first card) has no link field" | (fold J J1 re-quote) writers emit the successor and addendum flags 0 on a first card (no link) and the floor flag 0 | A | M4 | m4_hdr_writer_reserved_zero | |
````

#### Edit D125: `design/TRACE_mr_v0_1.md` (replace)

````
| §3 *Shapes* | L10051-10052 | path-convention, rounds, seat=letter | (fold I FI-1 re-quote) the rounds flag (card flag bit 6) without the path-convention flag (bit 5) refused at the flag | D | M4 | m4_hdr_rounds_without_convention_refused | |
````

````
| §3 *Shapes* | L11036-11037 | path-convention(5), rounds(6), seat=letter(7) | (fold I FI-1 re-quote; fold J J1 re-quote) the rounds flag (card flag bit 6) without the path-convention flag (bit 5) refused at the flag | D | M4 | m4_hdr_rounds_without_convention_refused | |
````

#### Edit D126: `design/TRACE_mr_v0_1.md` (replace)

````
| §3 *Shapes* | L10091-10092 | 1 successor, addendum or floor flag set | canonical rule 1: each refused, "malformed: reserved flag set on a v1 card" | D | FI-1 | fi_card_canon_1_successor_addendum_floor_refused | |
````

````
| §3 *Shapes* | L11121-11128 | "1 the successor and addendum flags both set" | (fold J J1 re-quote) canonical rule 1: both flags "malformed: the successor and addendum flags are both set"; the floor flag "malformed: reserved flag set on a v1 card"; the addendum flag without the shape-table flag "malformed: an addendum card without the shape table"; the successor or the addendum flag without the path-convention flag "malformed: a successor card without the path convention" / "malformed: an addendum card without the path convention"; the bundle flag with the addendum flag "malformed: an addendum card with a bundle list"; each when the later of its two flags is read | D | FI-1 | fi_card_canon_1_successor_addendum_floor_refused | |
````

#### Edit D127: `scripts/trace-quote-allowlist.txt` (delete)

````
["m4_hdr_flag_bit11_position", "card flags 8 bits: horizon, successor(0), addendum(0), shape-table, bundle, path-convention, rounds, seat=letter"]
````

#### Edit D128: `scripts/trace-quote-allowlist.txt` (delete)

````
["m4_hdr_reserved_successor_flag", "1 successor, addendum or floor flag set"]
````

#### Edit D129: `scripts/trace-quote-allowlist.txt` (delete)

````
["m4_hdr_writer_reserved_zero", "successor(0), addendum(0)"]
````

#### Edit D130: `scripts/trace-quote-allowlist.txt` (delete)

````
["m4_hdr_rounds_without_convention_refused", "path-convention, rounds, seat=letter"]
````

#### Edit D131: `scripts/trace-quote-allowlist.txt` (delete)

````
["fi_card_canon_1_successor_addendum_floor_refused", "1 successor, addendum or floor flag set"]
````

### 8.3 Step 1's edits R (fixtures, test files, TRACE, texts)

**R1, the CLI fixtures** (`fj1_common`; §4.1 lists its names; every name is binding). Compiled and run at `53113fef`: N, NP, X, N1P, HN, HNE, HS, X2 and the hot children are made exactly as TRACE writes them (N's set id `90ecb16b70a1bf19`, digest `f79525197a3787c2`), `plate_of` equals the plate of N's "kit mk1 plate for seat @0" line, `shell_words` splits printed commands; clippy -D warnings clean. Its `hand` module is step 3's `fj1_codec/hand.rs` (edit D118), shared by `#[path]`.

#### Edit R1: `crates/mr-cli/tests/fj1_common/mod.rs` (append)

````rust
//! Fold J slice J1's CLI fixtures: TRACE section "Fold J, slice J1",
//! **Fixtures** (plan `design/PLAN_build_fold-j1.md`, step 1). Every card
//! is made by `mr create` exactly as TRACE writes its command; every seed
//! is `root_fixtures::own_seed(L, i, "")` for its seat i.

#![allow(dead_code)]

use crate::m11_common::{all, err, mr, out};
use crate::m13a_common::{card_strings, record_of, run_with_stdin};
use crate::root_fixtures::{J1_TEMPLATE, J4_SHAPE_1, own_seed, tip_args, write_shapes_file};
use mr_codec::Network;
use mr_codec::header::ChildLength;
use mr_codec::seeds::Seed;
use std::process::Output;

/// The hand-built cards of the chain-wide checks, shared with the codec rows
/// (`crates/mr-codec/tests/fj1_codec/hand.rs`).
#[path = "../../../mr-codec/tests/fj1_codec/hand.rs"]
pub mod hand;

/// Every fixture's network.
pub const NET: Network = Network::Testnet;

/// The seat label of a seed that fills no seat of its fixture (HS's E, a
/// new hot parent): TRACE's `own_seed(L, i, "")` names no seat for it.
pub const NO_SEAT: usize = 31;

/// The stdin of every `create` run: the hot device's label (a run that
/// asks nothing ignores it).
pub const DEVICE: &str = "Alice's phone\n";

/// N's shapes (TRACE `N.shapes`), in card seats.
pub const N_BLOCKS: [&str; 2] = [
    "wsh(multi(2,@0,@1,@2))",
    "wsh(or_d(pk(@0),and_v(v:pk(@1),older(52560))))",
];

/// Seed `l` of seat `seat`: `own_seed(l, seat, "")`.
pub fn seed(l: char, seat: usize) -> Seed {
    own_seed(l, seat, "")
}

/// Seed `l` of seat `seat`'s words, one string.
pub fn words(l: char, seat: usize) -> String {
    seed(l, seat).words_text().to_string()
}

/// Seed `l` of seat `seat`'s first word (`L1` in TRACE).
pub fn word1(l: char, seat: usize) -> String {
    seed(l, seat).word1().to_owned()
}

/// The convention path of `seat` at `round` on testnet:
/// `m/270028'/1'/(32·round + seat)'`.
pub fn path(seat: u8, round: u32) -> String {
    format!("m/270028'/1'/{}'", 32 * round + u32::from(seat))
}

/// `seed`'s `[fingerprint/path]xpub` record at `seat`'s path at `round`
/// (TRACE `fj1_common::record_at`).
pub fn record_at(seed: &Seed, seat: u8, round: u32) -> String {
    record_of(seed, &path(seat, round), NET)
}

/// TRACE's `L<i>r<r>`: seed `l` of seat `i`'s record at seat `i`, round `r`.
pub fn rec(l: char, seat: u8, round: u32) -> String {
    record_at(&seed(l, usize::from(seat)), seat, round)
}

/// `--keys` value `@<seat>=<rec(l, seat, round)>`.
pub fn key(l: char, seat: u8, round: u32) -> String {
    format!("@{seat}={}", rec(l, seat, round))
}

/// A seed's master fingerprint, 8 lower-case hex digits.
pub fn fp(s: &Seed) -> String {
    s.master_fingerprint().to_string()
}

/// A seed's ms1 plate (`ms encode --phrase -` of its words), computed in
/// process with ms-codec.
pub fn ms1(s: &Seed) -> String {
    let e = mr_codec::root::words_entropy(&s.words_text()).expect("a seed's words");
    ms_codec::encode(ms_codec::Tag::ENTR, &ms_codec::Payload::Entr(e.to_vec())).expect("ms1")
}

/// `parent`'s BIP-85 24-word child at `index` (X0 = `child(&seed('B', 0), 0)`,
/// X1 = `child(&seed('B', 0), 1)`, Y0 = `child(&seed('E', NO_SEAT), 0)`).
pub fn child(parent: &Seed, index: u32) -> Seed {
    parent
        .bip85_child(ChildLength::Words24, index)
        .expect("child")
}

/// The xpub of a `[fingerprint/path]xpub` record.
pub fn xpub_of(record: &str) -> String {
    record.split(']').nth(1).expect("a record").to_owned()
}

/// A `--shapes` file of `blocks` (each `template <t>`, then `slots none`
/// unless the block holds its own `slots` line).
pub fn shapes(blocks: &[&str]) -> String {
    let text: Vec<String> = blocks
        .iter()
        .map(|b| {
            let b = if b.starts_with("template ") {
                (*b).to_owned()
            } else {
                format!("template {b}")
            };
            if b.lines().any(|l| l.starts_with("slots ")) {
                b
            } else {
                format!("{b}\nslots none")
            }
        })
        .collect();
    write_shapes_file(&(text.join("\n\n") + "\n"))
}

/// Strings of `v`.
pub fn s(v: &[&str]) -> Vec<String> {
    v.iter().map(|x| (*x).to_owned()).collect()
}

/// Runs `mr` with `args`.
pub fn run(args: &[String]) -> Output {
    mr(args)
}

/// A card a fixture `create` made.
#[derive(Debug, Clone)]
pub struct Made {
    /// The `create` arguments.
    pub args: Vec<String>,
    /// Its stdout.
    pub stdout: String,
    /// Its stderr.
    pub stderr: String,
    /// The card's strings.
    pub strings: Vec<String>,
    /// Its card digest, 16 hex digits.
    pub digest: String,
    /// Its set id, 16 hex digits.
    pub set_id: String,
}

impl Made {
    /// The card as one flag value (`--card`, `--addendum-to`,
    /// `--supersedes`, `--sibling`): its strings joined by one space.
    pub fn value(&self) -> String {
        self.strings.join(" ")
    }

    /// The card decoded.
    pub fn card(&self) -> mr_codec::card::Card {
        mr_codec::chunked::decode_strings(&self.strings, NET).expect("the card decodes")
    }

    /// Stdout's lines.
    pub fn lines(&self) -> Vec<String> {
        self.stdout.lines().map(str::to_owned).collect()
    }

    /// Kit `name`'s block: the lines after "kit \<name\> (" up to the next
    /// line that does not start with two spaces.
    pub fn kit(&self, name: &str) -> Vec<String> {
        let head = format!("kit {name} (");
        let ls = self.lines();
        let at = ls
            .iter()
            .position(|l| l.starts_with(&head))
            .unwrap_or_else(|| panic!("no kit {name} in:\n{}", self.stdout));
        ls[at + 1..]
            .iter()
            .take_while(|l| l.starts_with("  "))
            .cloned()
            .collect()
    }

    /// Kit `name`'s notes: its block's lines after "  notes:", each with
    /// its four-space indent removed.
    pub fn notes(&self, name: &str) -> Vec<String> {
        let k = self.kit(name);
        let at = k
            .iter()
            .position(|l| l == "  notes:")
            .unwrap_or_else(|| panic!("kit {name} has no notes"));
        k[at + 1..]
            .iter()
            .map(|l| l.strip_prefix("    ").unwrap_or(l).to_owned())
            .collect()
    }

    /// The `--seat-check` values kit `name`'s block gives (sheet and
    /// notes), in order, each `<set-id>:@<i>=sc:<x>`.
    pub fn seat_checks(&self, name: &str) -> Vec<String> {
        let mut v = Vec::new();
        for l in self.kit(name) {
            let mut rest = l.as_str();
            while let Some(at) = rest.find("`--seat-check ") {
                let tail = &rest[at + "`--seat-check ".len()..];
                let end = tail.find('`').expect("a closed value");
                let x = tail[..end].to_owned();
                if is_seat_check(&x) && !v.contains(&x) {
                    v.push(x);
                }
                rest = &tail[end..];
            }
        }
        v
    }

    /// Kit `name`'s `--seat-check` values as arguments.
    pub fn seat_check_args(&self, name: &str) -> Vec<String> {
        self.seat_checks(name)
            .into_iter()
            .flat_map(|x| ["--seat-check".to_owned(), x])
            .collect()
    }

    /// The `mk encode …` command of this card's stdout line beginning
    /// `prefix` (e.g. "kit mk1 plate for seat @0:"), between its first
    /// pair of backticks.
    pub fn mk_line(&self, prefix: &str) -> String {
        let l = self
            .lines()
            .into_iter()
            .find(|l| l.starts_with(prefix))
            .unwrap_or_else(|| panic!("no line {prefix:?} in:\n{}", self.stdout));
        let a = l.find('`').expect("a command") + 1;
        let b = a + l[a..].find('`').expect("a closed command");
        l[a..b].to_owned()
    }

    /// The mk1 plate the "kit mk1 plate for seat @\<seat\>:" line's command
    /// prints, as one `--keys` value (its strings joined by a space).
    pub fn plate(&self, seat: u8) -> String {
        plate_of(&self.mk_line(&format!("kit mk1 plate for seat @{seat}:")))
    }
}

/// The plate `mk encode` prints for `cmd` (`mk encode --xpub X
/// [--origin-fingerprint F | --privacy-preserving] --origin-path "P"
/// --policy-id-stub S …`; XPUB filled), computed in process with mk-codec,
/// its strings joined by a space.
pub fn plate_of(cmd: &str) -> String {
    let w: Vec<&str> = cmd.split_whitespace().collect();
    assert_eq!(&w[..2], ["mk", "encode"], "{cmd}");
    let mut xpub = None;
    let mut fpr = None;
    let mut path = None;
    let mut stubs = Vec::new();
    let mut i = 2;
    while i < w.len() {
        match w[i] {
            "--xpub" => xpub = Some(w[i + 1].parse::<bitcoin::bip32::Xpub>().expect("xpub")),
            "--origin-fingerprint" => {
                fpr = Some(w[i + 1].parse::<bitcoin::bip32::Fingerprint>().expect("fp"))
            }
            "--origin-path" => {
                path = Some(
                    w[i + 1]
                        .trim_matches('"')
                        .parse::<bitcoin::bip32::DerivationPath>()
                        .expect("path"),
                )
            }
            "--policy-id-stub" => {
                let h = w[i + 1];
                let b: Vec<u8> = (0..4)
                    .map(|k| u8::from_str_radix(&h[2 * k..2 * k + 2], 16).expect("hex"))
                    .collect();
                stubs.push([b[0], b[1], b[2], b[3]]);
            }
            "--privacy-preserving" => {
                i += 1;
                continue;
            }
            x => panic!("unexpected {x} in {cmd}"),
        }
        i += 2;
    }
    let kc = mk_codec::KeyCard::new(stubs, fpr, path.expect("a path"), xpub.expect("an xpub"));
    mk_codec::encode(&kc).expect("mk1").join(" ")
}

/// Runs `mr create` with `args`, then `--network testnet` unless given,
/// `--no-other-cards-on-these-paths` unless a `--sibling` is given, and the
/// tip, with [`DEVICE`] on stdin: the output, unchecked.
pub fn create_output(args: &[String]) -> Output {
    let mut a = vec!["create".to_owned()];
    a.extend(args.iter().cloned());
    if !args.iter().any(|x| x == "--network") {
        a.extend(s(&["--network", "testnet"]));
    }
    if !args.iter().any(|x| x == "--sibling") {
        a.push("--no-other-cards-on-these-paths".to_owned());
    }
    a.extend(tip_args("testnet"));
    run_with_stdin(&a, DEVICE)
}

/// [`create_output`], asserted to exit 0, read as a [`Made`].
pub fn create(args: &[String]) -> Made {
    let o = create_output(args);
    assert_eq!(o.status.code(), Some(0), "create {args:?}:\n{}", all(&o));
    let strings = card_strings(&o);
    let c = mr_codec::chunked::decode_strings(&strings, NET).expect("the made card decodes");
    Made {
        args: args.to_vec(),
        stdout: out(&o),
        stderr: err(&o),
        strings,
        digest: c.digest().to_hex(),
        set_id: c.set_id().to_hex(),
    }
}

/// `--role` arguments of `roles`.
pub fn roles(rs: &[&str]) -> Vec<String> {
    rs.iter()
        .flat_map(|r| ["--role".to_owned(), (*r).to_owned()])
        .collect()
}

/// N's roles: alice creator:B, bob heir:C, carol cosigner:F.
pub const N_ROLES: [&str; 3] = ["alice=creator:B", "bob=heir:C", "carol=cosigner:F"];
/// A's roles: N's and dan cosigner:G.
pub const A_ROLES: [&str; 4] = [
    "alice=creator:B",
    "bob=heir:C",
    "carol=cosigner:F",
    "dan=cosigner:G",
];

/// N's command's arguments (TRACE fixture N), `extra` appended.
pub fn n_args(extra: &[&str]) -> Vec<String> {
    let mut a = s(&[
        "--shapes",
        &shapes(&N_BLOCKS),
        "--seat-map",
        "B,C,F",
        "--keys",
    ]);
    a.extend([key('B', 0, 0), key('C', 1, 0), key('F', 2, 0)]);
    a.extend(roles(&N_ROLES));
    a.push("--hot-cold-seed".to_owned());
    a.extend(s(extra));
    a
}

/// Fixture N (first card; K = 2, S_total 18, room 16).
pub fn n() -> Made {
    create(&n_args(&[]))
}

/// Fixture NP: N's command with `--no-fingerprints` and
/// `--accept-typed-letter @0 @1 @2`.
pub fn np() -> Made {
    create(&n_args(&[
        "--no-fingerprints",
        "--accept-typed-letter",
        "@0",
        "--accept-typed-letter",
        "@1",
        "--accept-typed-letter",
        "@2",
    ]))
}

/// Fixture X (another set's first card): N's command with seeds K, L, M.
pub fn x() -> Made {
    let mut a = s(&[
        "--shapes",
        &shapes(&N_BLOCKS),
        "--seat-map",
        "K,L,M",
        "--keys",
    ]);
    a.extend([key('K', 0, 0), key('L', 1, 0), key('M', 2, 0)]);
    a.extend(roles(&[
        "alice=creator:K",
        "bob=heir:L",
        "carol=cosigner:M",
    ]));
    a.push("--hot-cold-seed".to_owned());
    create(&a)
}

/// A's command's arguments on `parent` (TRACE fixture A), `extra` appended.
pub fn a_args(parent: &Made, extra: &[&str]) -> Vec<String> {
    let mut a = s(&[
        "--addendum-to",
        &parent.value(),
        "--no-other-addenda",
        "--shapes",
        &shapes(&["wsh(multi(2,@0,@3))"]),
        "--word1",
        &format!("@3={}", word1('G', 3)),
        "--keys",
    ]);
    a.extend([key('B', 0, 0), key('G', 3, 0)]);
    a.extend(roles(&A_ROLES));
    a.extend(s(extra));
    a
}

/// Fixture A (addendum of N: σ_base 2, n_new 1, m 4).
pub fn a(n: &Made) -> Made {
    create(&a_args(n, &[]))
}

/// Fixture AP: A's command with `--addendum-to NP`.
pub fn ap(np: &Made) -> Made {
    create(&a_args(np, &[]))
}

/// A2's command's arguments: `--addendum-to <parent> --card <a>`.
pub fn a2_args(parent: &Made, a: &Made, extra: &[&str]) -> Vec<String> {
    let mut v = s(&[
        "--addendum-to",
        &parent.value(),
        "--card",
        &a.value(),
        "--shapes",
        &shapes(&["wsh(multi(2,@1,@3))"]),
        "--keys",
    ]);
    v.extend([key('C', 1, 0), key('G', 3, 0)]);
    v.extend(roles(&A_ROLES));
    v.extend(s(extra));
    v
}

/// Fixture A2 (σ_base 3, n_new 0).
pub fn a2(n: &Made, a: &Made) -> Made {
    create(&a2_args(n, a, &[]))
}

/// Fixture A2P: A2's command with `--addendum-to NP --card AP`.
pub fn a2p(np: &Made, ap: &Made) -> Made {
    create(&a2_args(np, ap, &[]))
}

/// Fixture AX (made without A; overlaps A).
pub fn ax(n: &Made) -> Made {
    let mut v = s(&[
        "--addendum-to",
        &n.value(),
        "--no-other-addenda",
        "--shapes",
        &shapes(&["wsh(multi(2,@1,@2))"]),
        "--keys",
    ]);
    v.extend([key('C', 1, 0), key('F', 2, 0)]);
    v.extend(roles(&N_ROLES));
    create(&v)
}

/// S's command's arguments on `n` with the chain flags `chain` (TRACE: S
/// takes `--no-other-addenda`; SA `--card A`), `extra` appended.
pub fn s_args(n: &Made, chain: &[String], role_b: &str, extra: &[&str]) -> Vec<String> {
    let mut v = s(&["--supersedes", &n.value()]);
    v.extend(chain.iter().cloned());
    v.extend(s(&[
        "--replace",
        "@2",
        "--word1",
        &format!("@2={}", word1('H', 2)),
        "--keys",
    ]));
    v.extend([key('B', 0, 0), key('C', 1, 0), key('H', 2, 1)]);
    v.extend(roles(&["alice=creator:B", role_b, "carol=cosigner:H"]));
    v.push("--hot-cold-seed".to_owned());
    v.extend(s(extra));
    v
}

/// Fixture S (carry-over successor of N; seat @2 letter H, round 1).
pub fn s_(n: &Made) -> Made {
    create(&s_args(n, &s(&["--no-other-addenda"]), "bob=heir:C", &[]))
}

/// Fixture SE: S with `--role erin=heir:C` in place of `--role bob=heir:C`;
/// asserts its strings equal `s`'s.
pub fn se(n: &Made, s_card: &Made) -> Made {
    let m = create(&s_args(n, &s(&["--no-other-addenda"]), "erin=heir:C", &[]));
    assert_eq!(m.strings, s_card.strings, "SE's strings equal S's");
    m
}

/// Fixture SA: S with `--card A`, `@3=G3r0` and `--role dan=cosigner:G`.
pub fn sa(n: &Made, a: &Made) -> Made {
    let mut v = s(&["--supersedes", &n.value(), "--card", &a.value()]);
    v.extend(s(&[
        "--replace",
        "@2",
        "--word1",
        &format!("@2={}", word1('H', 2)),
        "--keys",
    ]));
    v.extend([
        key('B', 0, 0),
        key('C', 1, 0),
        key('H', 2, 1),
        key('G', 3, 0),
    ]);
    v.extend(roles(&[
        "alice=creator:B",
        "bob=heir:C",
        "carol=cosigner:H",
        "dan=cosigner:G",
    ]));
    v.push("--hot-cold-seed".to_owned());
    create(&v)
}

/// R's command's arguments (room successor of `n`), `extra` appended.
pub fn r_args(n: &Made, extra: &[&str]) -> Vec<String> {
    let mut v = s(&[
        "--supersedes",
        &n.value(),
        "--no-other-addenda",
        "--room",
        "16",
        "--shapes",
        &shapes(&N_BLOCKS),
        "--keys",
    ]);
    v.extend([key('B', 0, 1), key('C', 1, 1), key('F', 2, 1)]);
    v.extend(roles(&N_ROLES));
    v.push("--hot-cold-seed".to_owned());
    v.extend(s(extra));
    v
}

/// Fixture R (room successor of N; every seat round 1).
pub fn r(n: &Made) -> Made {
    create(&r_args(n, &[]))
}

/// Fixture N1P (one seat, no Fingerprints TLV).
pub fn n1p() -> Made {
    let mut v = s(&[
        "--shapes",
        &shapes(&["wsh(pk(@0))"]),
        "--seat-map",
        "B",
        "--keys",
    ]);
    v.push(key('B', 0, 0));
    v.extend(roles(&["alice=creator:B"]));
    v.extend(s(&["--no-fingerprints", "--accept-typed-letter", "@0"]));
    create(&v)
}

/// Fixture S1P (carry-over successor of N1P; seat @0 letter H, round 1).
pub fn s1p(n1p: &Made) -> Made {
    let mut v = s(&[
        "--supersedes",
        &n1p.value(),
        "--no-other-addenda",
        "--replace",
        "@0",
        "--word1",
        &format!("@0={}", word1('H', 0)),
        "--keys",
    ]);
    v.push(key('H', 0, 1));
    v.extend(roles(&["alice=creator:H"]));
    create(&v)
}

/// HN's shapes: journey J4's two blocks.
pub fn hn_shapes() -> String {
    shapes(&[J1_TEMPLATE, J4_SHAPE_1])
}

/// HN's command's arguments (hot seat @2, child 24/0 of B), the roles
/// `rs`, `extra` appended.
pub fn hn_args(rs: &[&str], extra: &[&str]) -> Vec<String> {
    let mut v = s(&[
        "--shapes",
        &hn_shapes(),
        "--seat-map",
        "B,D,hot",
        "--hot-child",
        "B:24",
        "--hot",
        "@2",
        "--first-hot-child",
        "B",
        "--seeds",
        &words('B', 0),
        "--keys",
    ]);
    v.extend([key('B', 0, 0), key('D', 1, 0)]);
    v.extend(roles(rs));
    v.extend(s(extra));
    v
}

/// HN's roles.
pub const HN_ROLES: [&str; 2] = ["alice=creator:B,D", "bob=heir:D"];
/// HNE's roles: HN's, erin cosigner:D,hot, eve cosigner:hot.
pub const HNE_ROLES: [&str; 4] = [
    "alice=creator:B,D",
    "bob=heir:D",
    "erin=cosigner:D,hot",
    "eve=cosigner:hot",
];

/// Fixture HN.
pub fn hn() -> Made {
    create(&hn_args(&HN_ROLES, &[]))
}

/// Fixture HNE; asserts its strings equal `hn`'s.
pub fn hne(hn: &Made) -> Made {
    let m = create(&hn_args(&HNE_ROLES, &[]));
    assert_eq!(m.strings, hn.strings, "HNE's strings equal HN's");
    m
}

/// Fixture HS: HN with the hot parent E, which fills no seat.
pub fn hs() -> Made {
    let mut v = s(&[
        "--shapes",
        &hn_shapes(),
        "--seat-map",
        "B,D,hot",
        "--hot-child",
        "E:24",
        "--hot",
        "@2",
        "--first-hot-child",
        "E",
        "--seeds",
        &words('E', NO_SEAT),
        "--keys",
    ]);
    v.extend([key('B', 0, 0), key('D', 1, 0)]);
    v.extend(roles(&["alice=creator:B,D,E", "bob=heir:D"]));
    create(&v)
}

/// HN1's command's arguments (`fj1_hot_at80_flags_run`'s `--seeds` run)
/// on `hn`, the roles `rs`.
pub fn hn1_args(hn: &Made, rs: &[&str], extra: &[&str]) -> Vec<String> {
    let mut v = s(&[
        "--supersedes",
        &hn.value(),
        "--no-other-addenda",
        "--replace",
        "@2",
        "--keys",
    ]);
    v.extend([key('B', 0, 0), key('D', 1, 0)]);
    v.extend(s(&["--hot-child", "B:24", "--seeds", &words('B', 0)]));
    v.extend(roles(rs));
    v.extend(s(extra));
    v
}

/// Fixture HN1.
pub fn hn1(hn: &Made) -> Made {
    create(&hn1_args(hn, &HN_ROLES, &[]))
}

/// Fixture HN1E; asserts its strings equal `hn1`'s.
pub fn hn1e(hn: &Made, hn1: &Made) -> Made {
    let m = create(&hn1_args(hn, &HNE_ROLES, &[]));
    assert_eq!(m.strings, hn1.strings, "HN1E's strings equal HN1's");
    m
}

/// Fixture AH (addendum of HN; HN is two strings).
pub fn ah(hn: &Made) -> Made {
    assert_eq!(hn.strings.len(), 2, "HN reads as 2 strings");
    let mut v = s(&[
        "--addendum-to",
        &hn.value(),
        "--no-other-addenda",
        "--shapes",
        &shapes(&["wsh(multi(2,@0,@3))"]),
        "--word1",
        &format!("@3={}", word1('G', 3)),
        "--keys",
    ]);
    v.extend([key('B', 0, 0), key('G', 3, 0)]);
    v.extend(roles(&[
        "alice=creator:B,D",
        "bob=heir:D",
        "dan=cosigner:G",
    ]));
    create(&v)
}

/// The hot children: X0 and X1 (B's 24/0 and 24/1), Y0 (E's 24/0); each
/// asserted to differ from the seeds B, C, D, E, F, G, H, J and K at their
/// TRACE seats (a collision fails the fixture).
pub fn hot_children() -> (Seed, Seed, Seed) {
    let b = seed('B', 0);
    let x0 = child(&b, 0);
    let x1 = child(&b, 1);
    let y0 = child(&seed('E', NO_SEAT), 0);
    let others = [
        seed('B', 0),
        seed('C', 1),
        seed('D', 1),
        seed('E', NO_SEAT),
        seed('F', 2),
        seed('G', 3),
        seed('H', 2),
        seed('J', 2),
        seed('K', 0),
    ];
    for c in [&x0, &x1, &y0] {
        for o in &others {
            assert!(!c.same_seed(o), "a hot child collides with a fixture seed");
        }
    }
    // A new seed a row gives HN (A at @0, K at @1) must be fresh on HN,
    // which names X0's letter; HS's new parent J must be fresh on HS,
    // which names Y0's letter (J1 plan review r1 s4-6 I-2).
    for l in ['A', 'K'] {
        assert_ne!(
            x0.letter(),
            l as u8 - b'A',
            "X0's letter is a new seed's on HN"
        );
    }
    assert_ne!(y0.letter(), b'J' - b'A', "Y0's letter is HS's new parent's");
    (x0, x1, y0)
}

/// A filled seat-check value `<16 hex>:@<i>=sc:<32 hex in groups of 4>`
/// (a note's placeholder form, such as `<set-id>:@I=sc:X`, is not one).
pub fn is_seat_check(x: &str) -> bool {
    let Some((id, rest)) = x.split_once(":@") else {
        return false;
    };
    let Some((seat, sc)) = rest.split_once("=sc:") else {
        return false;
    };
    id.len() == 16
        && id.bytes().all(|b| b.is_ascii_hexdigit())
        && !seat.is_empty()
        && seat.bytes().all(|b| b.is_ascii_digit())
        && sc.len() == 39
        && sc.bytes().all(|b| b.is_ascii_hexdigit() || b == b'-')
}

/// `cmd` split into arguments by POSIX shell quoting: whitespace
/// separates words; a double-quoted run is one word part (`\"` and `\\`
/// inside it read as `"` and `\`); a single-quoted run is one word part,
/// verbatim. A printed command is split with this before it is run.
pub fn shell_words(cmd: &str) -> Vec<String> {
    let mut words = Vec::new();
    let mut w = String::new();
    let mut started = false;
    let mut it = cmd.chars().peekable();
    while let Some(c) = it.next() {
        match c {
            '"' => {
                started = true;
                while let Some(d) = it.next() {
                    match d {
                        '"' => break,
                        '\\' if matches!(it.peek(), Some('"') | Some('\\')) => {
                            w.push(it.next().expect("escaped"));
                        }
                        d => w.push(d),
                    }
                }
            }
            '\'' => {
                started = true;
                for d in it.by_ref() {
                    if d == '\'' {
                        break;
                    }
                    w.push(d);
                }
            }
            c if c.is_whitespace() => {
                if started {
                    words.push(std::mem::take(&mut w));
                    started = false;
                }
            }
            c => {
                started = true;
                w.push(c);
            }
        }
    }
    if started {
        words.push(w);
    }
    words
}

/// The first backticked command of the stdout line of `made` that begins
/// with `prefix`, split by [`shell_words`].
pub fn printed_command(made: &Made, prefix: &str) -> Vec<String> {
    shell_words(&made.mk_line(prefix))
}

/// A hot child's `--hot-key` records: at its four account paths
/// (m/86'/1'/0', m/84'/1'/0', m/49'/1'/0', m/44'/1'/0', in that order),
/// then at `seat_path`, as `jf7_rr.rs`'s `hot_keys` builds them.
pub fn hot_key_records(child: &Seed, seat_path: &str) -> Vec<String> {
    [
        "m/86'/1'/0'",
        "m/84'/1'/0'",
        "m/49'/1'/0'",
        "m/44'/1'/0'",
        seat_path,
    ]
    .iter()
    .map(|p| record_of(child, p, NET))
    .collect()
}

/// Fixture X2 (`fj1_hot_at85_compromised_forms` (ii)): another set's
/// first card holding child B/24/3 of B, made with `--sibling HN`;
/// asserts its child entry is B/24/3.
pub fn x2(hn: &Made) -> Made {
    let mut v = s(&["--shapes", &hn_shapes(), "--seat-map", "K,L,hot", "--keys"]);
    v.extend([key('K', 0, 0), key('L', 1, 0)]);
    v.extend(s(&[
        "--hot",
        "@2",
        "--hot-child",
        "B:24",
        "--seeds",
        &words('B', 0),
        "--retire-child",
        "B/24/2",
        "--sibling",
        &hn.value(),
    ]));
    v.extend(roles(&["alice=creator:K,L,B"]));
    let m = create(&v);
    holds(&m.stdout, "child 24/3 of seed B");
    m
}

/// The full text of `o` (stdout then stderr).
pub fn text(o: &Output) -> String {
    all(o)
}

/// Asserts `o` exited `want`.
pub fn exit(o: &Output, want: i32) {
    assert_eq!(o.status.code(), Some(want), "exit, in:\n{}", all(o));
}

/// The lines of `t`.
pub fn lines(t: &str) -> Vec<String> {
    t.lines().map(str::to_owned).collect()
}

/// Asserts some line of `t` is exactly `line`.
pub fn has_line(t: &str, line: &str) {
    assert!(t.lines().any(|l| l == line), "no line {line:?} in:\n{t}");
}

/// Asserts `t` contains `part`.
pub fn holds(t: &str, part: &str) {
    assert!(t.contains(part), "no {part:?} in:\n{t}");
}

/// Asserts `t` does not contain `part`.
pub fn lacks(t: &str, part: &str) {
    assert!(!t.contains(part), "{part:?} found in:\n{t}");
}

/// Asserts a clap argument-conflict usage error (exit 2).
pub fn clap_conflict(o: &Output) {
    exit(o, 2);
    holds(&err(o), "cannot be used with");
}
````

**R2, R3: the CLI test list** (`tests/all.rs`, alphabetical, as rustfmt keeps it).

#### Edit R2: `crates/mr-cli/tests/all.rs` (replace)

````
mod m11_common;
````

````
mod fj1_common;
mod m11_common;
````

#### Edit R3: `crates/mr-cli/tests/all.rs` (insert-after)

````
#[path = "fi_final.rs"]
mod fi_final;
````

````
#[path = "fj1_add.rs"]
mod fj1_add;
#[path = "fj1_gate.rs"]
mod fj1_gate;
#[path = "fj1_guard.rs"]
mod fj1_guard;
#[path = "fj1_hot.rs"]
mod fj1_hot;
#[path = "fj1_kits.rs"]
mod fj1_kits;
#[path = "fj1_proc.rs"]
mod fj1_proc;
#[path = "fj1_read.rs"]
mod fj1_read;
#[path = "fj1_succ.rs"]
mod fj1_succ;
````

#### Edit R4: `crates/mr-cli/tests/fj1_read.rs` (append)

````rust
//! Fold J slice J1's rows: the reading verbs on a chain (`decode`, `verify`, `member`, `address`, `current`, `export`, `child --check`). One `#[test]` per TRACE row of
//! section "Fold J, slice J1" that the plan `design/PLAN_build_fold-j1.md`
//! §4.3 puts in this file, named as the row, written as its §4.1 says.

use crate::fj1_common::*;
````

#### Edit R5: `crates/mr-cli/tests/fj1_gate.rs` (append)

````rust
//! Fold J slice J1's rows: the `--kits-updated` gate. One `#[test]` per TRACE row of
//! section "Fold J, slice J1" that the plan `design/PLAN_build_fold-j1.md`
//! §4.3 puts in this file, named as the row, written as its §4.1 says.

use crate::fj1_common::*;
````

#### Edit R6: `crates/mr-cli/tests/fj1_add.rs` (append)

````rust
//! Fold J slice J1's rows: `create --addendum-to`. One `#[test]` per TRACE row of
//! section "Fold J, slice J1" that the plan `design/PLAN_build_fold-j1.md`
//! §4.3 puts in this file, named as the row, written as its §4.1 says.

use crate::fj1_common::*;
````

#### Edit R7: `crates/mr-cli/tests/fj1_succ.rs` (append)

````rust
//! Fold J slice J1's rows: `create --supersedes`. One `#[test]` per TRACE row of
//! section "Fold J, slice J1" that the plan `design/PLAN_build_fold-j1.md`
//! §4.3 puts in this file, named as the row, written as its §4.1 says.

use crate::fj1_common::*;
````

#### Edit R8: `crates/mr-cli/tests/fj1_hot.rs` (append)

````rust
//! Fold J slice J1's rows: the hot seat on a successor. One `#[test]` per TRACE row of
//! section "Fold J, slice J1" that the plan `design/PLAN_build_fold-j1.md`
//! §4.3 puts in this file, named as the row, written as its §4.1 says.

use crate::fj1_common::*;
````

#### Edit R9: `crates/mr-cli/tests/fj1_kits.rs` (append)

````rust
//! Fold J slice J1's rows: kit notes and kit sheets. One `#[test]` per TRACE row of
//! section "Fold J, slice J1" that the plan `design/PLAN_build_fold-j1.md`
//! §4.3 puts in this file, named as the row, written as its §4.1 says.

use crate::fj1_common::*;
````

#### Edit R10: `crates/mr-cli/tests/fj1_common/mod.rs` (append)

(Q3 = A: fixture NT; Q15: fixtures AQ and AE and the helper `with_shapes`.)

````rust

/// N's blocks with block 0 given an epoch axis (`epochs`, `delta-blocks
/// 52560`, `anchor-height 1000000`): a first card's `--horizon` needs an
/// epoch axis (`create.rs:2261-2265`), which N's blocks lack (J1 plan Q3).
pub const NT_BLOCKS: [&str; 2] = [
    "template wsh(multi(2,@0,@1,@2))\nslots none\nepochs\ndelta-blocks 52560\nanchor-height 1000000",
    "wsh(or_d(pk(@0),and_v(v:pk(@1),older(52560))))",
];

/// NT's command's arguments: N's with `NT_BLOCKS`, `--horizon 20` and
/// `--bundle-account B:84:0`, `extra` appended.
pub fn nt_args(extra: &[&str]) -> Vec<String> {
    let mut a = s(&[
        "--shapes",
        &shapes(&NT_BLOCKS),
        "--seat-map",
        "B,C,F",
        "--keys",
    ]);
    a.extend([key('B', 0, 0), key('C', 1, 0), key('F', 2, 0)]);
    a.extend(roles(&N_ROLES));
    a.extend(s(&[
        "--hot-cold-seed",
        "--horizon",
        "20",
        "--bundle-account",
        "B:84:0",
    ]));
    a.extend(s(extra));
    a
}

/// Fixture NT (N with an epoch axis, horizon 20 and one bundle account;
/// J1 plan Q3 and Q15).
pub fn nt() -> Made {
    create(&nt_args(&[]))
}

/// A's block with an epoch axis of Δ = 26,280 blocks, half NT's (J1 plan
/// Q15, case 1: fixture AQ).
pub const AQ_BLOCK: &str = "wsh(multi(2,@0,@3))\nepochs\ndelta-blocks 26280\nanchor-height 1000000";

/// A's block with an epoch axis of Δ = 52,560 blocks (J1 plan Q15, case 2:
/// fixture AE).
pub const AE_BLOCK: &str = "wsh(multi(2,@0,@3))\nepochs\ndelta-blocks 52560\nanchor-height 1000000";

/// `args` with the value after `--shapes` replaced by a `--shapes` file of
/// `blocks`.
pub fn with_shapes(args: Vec<String>, blocks: &[&str]) -> Vec<String> {
    let at = args
        .iter()
        .position(|x| x == "--shapes")
        .expect("a --shapes flag")
        + 1;
    let mut a = args;
    a[at] = shapes(blocks);
    a
}

/// Fixture AQ (J1 plan Q15, case 1): A's command with `--addendum-to NT`
/// and its block `AQ_BLOCK`.
pub fn aq(nt: &Made) -> Made {
    create(&with_shapes(a_args(nt, &[]), &[AQ_BLOCK]))
}

/// Fixture AE (J1 plan Q15, case 2): A's command on N with its block
/// `AE_BLOCK`.
pub fn ae(n: &Made) -> Made {
    create(&with_shapes(a_args(n, &[]), &[AE_BLOCK]))
}
````

#### Edit R11: `crates/mr-cli/tests/fj1_common/mod.rs` (append)

````rust

/// Fixture HSP: HS's command with `--no-fingerprints` and
/// `--accept-typed-letter @0 @1` (no Fingerprints TLV, the hot parent E
/// fills no seat; row `fj1_hot_room_keeps_unconfirmed_child_then_runs`, J1 plan
/// Q8 = A). One string.
pub fn hsp() -> Made {
    let mut v = s(&[
        "--shapes",
        &hn_shapes(),
        "--seat-map",
        "B,D,hot",
        "--hot-child",
        "E:24",
        "--hot",
        "@2",
        "--first-hot-child",
        "E",
        "--seeds",
        &words('E', NO_SEAT),
        "--keys",
    ]);
    v.extend([key('B', 0, 0), key('D', 1, 0)]);
    v.extend(roles(&["alice=creator:B,D,E", "bob=heir:D"]));
    v.extend(s(&[
        "--no-fingerprints",
        "--accept-typed-letter",
        "@0",
        "--accept-typed-letter",
        "@1",
    ]));
    create(&v)
}
````

**R21 to R25** (FOLLOWUPS `mr-fold-j1-build` r4 I-2: the three exact TRACE replacements of review r4's **Fix (TRACE only)**; D7: `--supersedes` leaves the removed-flags test and its row).

#### Edit R21: `design/TRACE_mr_v0_1.md` (replace)

````
passes `--no-other-cards-on-these-paths` and the tip, and N's, X's, S's,
SA's and R's also `--hot-cold-seed` (shape 1's `pk(@0)` spends alone
````

````
passes `--no-other-cards-on-these-paths` and the tip, and every `create`
whose shapes include N's two blocks (N, X, S, SA, R, R4, SC, SC2, S′, SE,
the two successors of `fj1_succ_rounds_computed` and the room successors
of `fj1_succ_contiguity_by_kind`) also `--hot-cold-seed` (shape 1's `pk(@0)` spends alone
````

#### Edit R22: `design/TRACE_mr_v0_1.md` (replace)

````
N0 (N's command with `--no-fingerprints`): A's command on N0, with and without `--no-fingerprints`: exit 0, A carries no Fingerprints TLV; S's command on N0: exit 0, no Fingerprints TLV, and its carried shape 1's display id equals N0's shape 1's; R's command on N0: exit 0, the Fingerprints TLV written; R's with `--no-fingerprints`: none | A | FJ1 | fj1_later_card_after_card_without_fingerprints | |
````

````
NP (N's command with `--no-fingerprints` and the three `--accept-typed-letter`, as the fixture defines it): A's command on N0, with and without `--no-fingerprints`: exit 0, A carries no Fingerprints TLV; S's command on N0: exit 0, no Fingerprints TLV, and its carried shape 1's display id equals N0's shape 1's; R's command on N0: exit 0, the Fingerprints TLV written; R's with `--no-fingerprints`: none; (plan review r1 STOP 2) A's two runs on NP print the same stdout, stderr and strings, and so do S's command on NP and S's with `--no-fingerprints` added (exit 0); each of these runs holds the line "the heir needs the passphrase of every seed that has one, and nothing on this card checks a passphrase: it carries no fingerprints" and no line beginning "this card declares fingerprints" | A | FJ1 | fj1_later_card_after_card_without_fingerprints | |
````

#### Edit R23: `design/TRACE_mr_v0_1.md` (replace)

````
run as it says: exit 0 (an addendum of S) | P | FJ1 | fj1_add_parent_retired_then_runs | |
````

````
run as it says (`--addendum-to S --card N`, A's other flags with `--role carol=cosigner:H` in place of `--role carol=cosigner:F`, since F is on no seat of an addendum of S): exit 0 (an addendum of S) | P | FJ1 | fj1_add_parent_retired_then_runs | |
````

#### Edit R24: `crates/mr-cli/tests/m13a_create_core.rs` (delete)

````
        &["--supersedes", "abcd"],
````

#### Edit R25: `design/TRACE_mr_v0_1.md` (replace)

````
`--range`, `--supersedes`, `--accept-stub*`, `--hot-on-lower`, `--no-retired-child`) | F | M13a | m13a_create_removed_flags_rejected |  |
````

````
`--range`, `--accept-stub*`; `--supersedes`, removed until fold J, slice J1 defined it (§5d), `--hot-on-lower`, `--no-retired-child`) | F | M13a | m13a_create_removed_flags_rejected |  |
````

**R31 to R36** (FOLLOWUPS `mr-fold-j1-build` r4 I-3, r4 I-4 and O-2: their exact TRACE replacements, as steps 7 and 8 give them).

#### Edit R31: `design/TRACE_mr_v0_1.md` (replace)

(RED, TRACE; r4 I-3)

````
| `mr verify N --network testnet --card X`: exit 1, stderr exactly "mr: card <dX> names no card given: it is not a later card of this set; ask the sender" | P | FJ1 | fj1_chain_not_linked_first_card | |
````

````
| `mr verify X --network testnet --card N`: exit 1, stderr exactly "mr: card <dX> names no card given: it is not a later card of this set; ask the sender" (X, the positional card, is the first card linked to no other card given); `mr verify N --network testnet --card X`: the same text with <dN> | P | FJ1 | fj1_chain_not_linked_first_card | |
````

---

#### Edit R32: `design/TRACE_mr_v0_1.md` (insert-after)

(RED, TRACE; r4 I-4)

````
  as `<X0 ms1>` is (review r3 I-1, I-4, N-1).
````

````
- **Z-plate** is `mk encode --xpub <B0r0's xpub> --origin-fingerprint
  <B's fp> --origin-path "m/270028'/1'/0'" --policy-id-stub <Z>`, <Z> the
  template id of `wsh(pk(@0))`. The fixture asserts that <Z> differs from
  <N0>, <N1>, <A0>, <HN0> and <HNs1> (review r4 I-4).
````

#### Edit R33: `design/TRACE_mr_v0_1.md` (replace)

(RED, TRACE; r4 I-4)

````
a plate of another set (X's @0 plate) is still refused as today | P | FJ1 | fj1_stub_plate_passes_across_chain | |
````

````
Z-plate in B-plate's place: exit 1, §2's stub-check failure for `verify` (N is given, so not AT10) | P | FJ1 | fj1_stub_plate_passes_across_chain | |
````

#### Edit R34: `design/TRACE_mr_v0_1.md` (replace)

(RED, TRACE; r4 I-4)

````
a plate carrying only X's stubs is set aside | A | FJ1 | fj1_stub_surplus_only_without_any_cards_stub | |
````

````
Z-plate given too (after B-plate): set aside, since it carries no stub of any card given and B-plate at the same origin path passes; the run exits 0 | A | FJ1 | fj1_stub_surplus_only_without_any_cards_stub | |
````

#### Edit R35: `design/TRACE_mr_v0_1.md` (replace)

(RED, TRACE; O-2)

````
--keys B-plate C-plate F-plate G-plate` + tip (a key for every card seat of A, review r3 I-2): exit 1, stderr is exactly two lines: AT2 (15 slots, set <idN>), then "mr: " and AT3 with <d> = <dA> (review r3 I-3); the same from `member` (no `--for-spend`) | P | FJ1 | fj1_gate_missing_refused | |
````

````
--keys B-plate C-plate F-plate G-plate --seat-check <idA>:@0=sc:<a0> --seat-check <idA>:@3=sc:<a3>` + tip, <a0> and <a3> A's @0 and @3 values as A's kit sheets print them (N's @1 and @2 plates fill seats no shape of A uses, which nothing requires there, *Its unused parent seats need no key*): exit 1, stderr is exactly two lines: AT2 (15 slots, set <idN>), then "mr: " and AT3 with <d> = <dA> (review r3 I-3); the same from `member` (no `--for-spend`) | P | FJ1 | fj1_gate_missing_refused | |
````

#### Edit R36: `design/TRACE_mr_v0_1.md` (replace)

(RED, TRACE; O-2)

````
--keys B-plate C-plate F-plate --kits-updated <dA>` + tip (a first card given a wrong value; review r3 I-2): exit 1, AT3 with <dN>; with `--kits-updated <dN>`: exit 0 | P | FJ1 | fj1_gate_wrong_value_refused | |
````

````
--keys B-plate C-plate F-plate --seat-check <idN>:@0=sc:<n0> --seat-check <idN>:@1=sc:<n1> --seat-check <idN>:@2=sc:<n2> --kits-updated <dA>` + tip, <n0>, <n1> and <n2> N's values as N's kit notes print them (a first card given a wrong value): exit 1, AT3 with <dN>; with `--kits-updated <dN>`: exit 0 | P | FJ1 | fj1_gate_wrong_value_refused | |
````

(O-2's first run of `fj1_gate_wrong_value_refused` is "the same with
`--kits-updated <dN>`", which reads R35's command, so it needs no text
of its own; its N runs' second run, "with `--kits-updated <dN>`", reads
R36's.)

**R37 to R40, R45 to R57** (the J1-PLAN-OPEN answers' TRACE edits, §3.2 to §3.5; each FIND occurs once in TRACE as step R's earlier edits leave it).

#### Edit R37: `design/TRACE_mr_v0_1.md` (replace)

(RED, TRACE; Q3 = A, fixture NT, owner ruling 3)

````
| §5d | L19875 | "`create --addendum-to` writes the parent's horizon (none when the parent has none) and the parent's S_total" | (codec read of A's header) A's horizon field equals N's and its S_total is 18; N made with `--horizon 20`, then A's command: A's horizon 20; A's command with `--horizon 20`, and with `--room 4`: exit 2, clap's conflict text | A | FJ1 | fj1_add_horizon_and_s_total | |
````

````
| §5d | L19875 | "`create --addendum-to` writes the parent's horizon (none when the parent has none) and the parent's S_total" | (codec read of A's header) A's horizon field equals N's and its S_total is 18; NT (`fj1_common::nt()`: N's command with block 0 given `epochs`, `delta-blocks 52560` and `anchor-height 1000000`, `--horizon 20` and `--bundle-account B:84:0`; N's blocks have no epoch axis, which `--horizon` needs on a first card), then A's command with `--addendum-to NT` in place of `--addendum-to N`, A's block unchanged (no epoch axis: an addendum's horizon is its set's, owner ruling 2026-10-15, J1 plan Q3): exit 0, that addendum's horizon 20, and `mr decode` of its strings with `--network testnet`: exit 0, stdout holds "horizon: 20 years"; A's command with `--horizon 20`, and with `--room 4`: exit 2, clap's conflict text | A | FJ1 | fj1_add_horizon_and_s_total | |
````

#### Edit R38: `design/TRACE_mr_v0_1.md` (replace)

(RED, TRACE; Q3 = A, fixture NT; Q16 = A1 and B3: the horizon legs)

````
| §5d | L19892 | "A room successor takes the predecessor's bundle list" | N made with `--horizon 20` and `--bundle-account B:84:0`; its room successor (R's command): horizon 20 and the same bundle entry; with `--horizon 25`: 25 | A | FJ1 | fj1_succ_room_takes_fields | |
````

````
| §5d | L19892 | "A room successor takes the predecessor's bundle list" | NT (`fj1_common::nt()`, above); its room successor (R's command with `--supersedes NT` and `--shapes` a file of NT's blocks): horizon 20 and the same bundle entry, and (J1 plan Q16 = A1: its guardrails read the horizon it takes) stdout holds "horizon: 20 years: the heir's default scan covers epochs 0 … 23 ("; with `--horizon 25`: 25, and stdout holds "horizon: 25 years: the heir's default scan covers epochs 0 … 29 ("; (J1 plan Q16 = A1, a carry-over) S's command with `--supersedes NT` (`fj1_common::s_(&nt)`): exit 0, its horizon 20, and stdout holds "horizon: 20 years: the heir's default scan covers epochs 0 … 23 ("; (J1 plan Q16 = B3, owner ruling 2026-10-15: a successor keeps its horizon whatever its own shapes' epoch axis) RT, R's command with `--supersedes NT` as written (`--shapes` N's blocks, no epoch axis, no `--horizon`): exit 0, its horizon 20, stdout holds "horizon: 20 years: the heir's default scan covers epochs 0 … 0 (" and exactly one line that begins "horizon: ", and `mr decode` of its strings with `--network testnet`: exit 0, stdout holds "horizon: 20 years"; the same with `--horizon 25`: exit 0, its horizon 25, and stdout holds "horizon: 25 years: the heir's default scan covers epochs 0 … 0 ("; RT's carry-over successor, `--supersedes RT --card NT --no-other-addenda --replace @2 --word1 @2=H1 --keys @0=B0r1 @1=C1r1 @2=H2r2 --role alice=creator:B --role bob=heir:C --role carol=cosigner:H --hot-cold-seed`: exit 0, its horizon 20, stdout holds "horizon: 20 years: the heir's default scan covers epochs 0 … 0 (", and `mr decode` of its strings with `--network testnet`: exit 0, stdout holds "horizon: 20 years"; (a first card keeps §3's refusal) N's command with `--horizon 20`: exit 1, a stderr line exactly "mr: `--horizon`: this card has no epoch axis, so no e_hi to move (§3)" | A | FJ1 | fj1_succ_room_takes_fields | |
````

#### Edit R39: `design/TRACE_mr_v0_1.md` (replace)

(RED, TRACE; Q9 = A, O-2's pattern)

````
| §5d | L20294 | "take addresses from the successor" | `mr address N --network testnet --card S --epoch 0 --slot 0 --index 0 --keys B-plate C-plate F-plate` + tip: exit 1, "mr: card <dN> is retired: successor <dS> replaces it; take addresses from the successor (`--kits-updated <dS>`)"; the same from `member` without `--for-spend`; then, as the text says, `mr address S --network testnet --card N --kits-updated <dS> --epoch 0 --slot 0 --index 0 --keys B-plate C-plate H-plate` + tip: exit 0, an address line (mk1 plates: `address` takes no record as a key, review r3 I-1) | P | FJ1 | fj1_read_retired_handout_refused_then_runs | |
````

````
| §5d | L20294 | "take addresses from the successor" | `mr address N --network testnet --card S --epoch 0 --slot 0 --index 0 --keys B-plate C-plate F-plate` + tip: exit 1, "mr: card <dN> is retired: successor <dS> replaces it; take addresses from the successor (`--kits-updated <dS>`)"; the same from `member` without `--for-spend`; then, as the text says, `mr address S --network testnet --card N --kits-updated <dS> --epoch 0 --slot 0 --index 0 --keys B-plate C-plate H-plate --seat-check <idS>:@0=sc:<s0> --seat-check <idS>:@1=sc:<s1> --seat-check <idS>:@2=sc:<s2>` + tip, <s0> … <s2> S's @0 … @2 values as S's kit sheets print them (a hand-out refuses an untied plate, §5c): exit 0, an address line (mk1 plates: `address` takes no record as a key, review r3 I-1) | P | FJ1 | fj1_read_retired_handout_refused_then_runs | |
````

#### Edit R40: `design/TRACE_mr_v0_1.md` (replace)

(RED, TRACE; Q9 = A, O-2's pattern)

````
| §5d | L20583 | "a value without `<set-id>` names the positional card" | (review r1 I-5) `mr verify S --network testnet --card N --seeds "<B words>" --keys C-plate H-plate F-plate` (Alice's kit: C's and F's plates of N, H's of S) given, each in its own run: (i) S's value for @1 without its set id, `--seat-check @1=sc:<x>`: checked against S, exit 0, no usage error; (ii) her N kit's value `--seat-check <idN>:@1=sc:<y>`: checked against N, exit 0, and with one hex digit changed: exit 1, today's refusal naming it; (iii) a value naming X's set id: exit 0, stderr holds "`--seat-check` value <p> names no card given here, so it checks nothing"; the same three from `mr address S --card N … --kits-updated <dS>` and `mr member S --card N … --for-spend`: the same outcomes | A | FJ1 | fj1_verify_seat_check_in_chain_run | |
````

````
| §5d | L20583 | "a value without `<set-id>` names the positional card" | (review r1 I-5) `mr verify S --network testnet --card N --seeds "<B words>" --keys C-plate H-plate F-plate` (Alice's kit: C's and F's plates of N, H's of S) given, each in its own run: (i) S's value for @1 without its set id, `--seat-check @1=sc:<x>`: checked against S, exit 0, no usage error; (ii) her N kit's value `--seat-check <idN>:@1=sc:<y>`: checked against N, exit 0, and with one hex digit changed: exit 1, today's refusal naming it; (iii) a value naming X's set id: exit 0, stderr holds "`--seat-check` value <p> names no card given here, so it checks nothing"; the same three from `mr member S --card N … --for-spend`: the same outcomes; and from `mr address S --card N … --kits-updated <dS>` with S's values added for the plates nothing else ties (a hand-out refuses an untied plate, §5c; <s1>, <s2> S's @1, @2 values as its kit sheets print them): in (i) `--seat-check <idS>:@2=sc:<s2>`, in (ii) and (iii) `--seat-check <idS>:@1=sc:<s1> --seat-check <idS>:@2=sc:<s2>`: the same outcomes | A | FJ1 | fj1_verify_seat_check_in_chain_run | |
````

#### Edit R45: `design/TRACE_mr_v0_1.md` (replace)

(RED, TRACE; Q10 = A)

````
| §5d | L19814 | "member (e, s) of addendum shape k uses chain `c = 2·(S_total·e + σ)`" | A's shape 0: member (0, 0) at chain 4, (1, 0) at chain 40 (S_total 18, σ 2); N's shape 1 (1, 0) at chain 38, unchanged by A; the receive address 0 of each, derived with miniscript from the template at `/<c;c+1>/*`, equals `mr address`'s | A | FJ1 | fj1_add_member_chain_formula | |
````

````
| §5d | L19814 | "member (e, s) of addendum shape k uses chain `c = 2·(S_total·e + σ)`" | A's shape 0: member (0, 0) at chain 4, the formula at (1, 0) gives chain 40 (S_total 18, σ 2: `Evaluator::chain_layout()` is (18, 2), 2·(18·1 + 2) = 40); N's shape 1: the formula at (1, 0) gives 38, unchanged by A (A's and N's shapes have no epoch axis, so epoch 1 is not a member and `mr address --epoch 1` refuses; the (1, 0) values are checked on `chain_layout`, as `fj1_hdr_identity_matches_independent_script` checks them); the receive address 0 of member (0, 0) of each, derived with miniscript from the template at `/<c;c+1>/*`, equals `mr address`'s | A | FJ1 | fj1_add_member_chain_formula | |
````

#### Edit R46: `design/TRACE_mr_v0_1.md` (replace)

(RED, TRACE; Q13 = A)

````
| §5d | L20814 | "You are a co-signer. When a new card of this set reaches you" | `mr procedure for-a-co-signer`: exit 0, stdout "For a co-signer", an empty line, then the page's three paragraphs exactly as §5d gives them | O | FJ1 | fj1_proc_page_cosigner | |
````

````
| §5d | L20814 | "You are a co-signer. When a new card of this set reaches you" | `mr procedure for-a-co-signer`: exit 0, stdout "For a co-signer", an empty line, then the page's three paragraphs exactly as §5d gives them, with `--seeds THEIR_SEEDS` printed `--seeds "THEIR_SEEDS"` (§7 *Input and output*: a printed `--seeds` placeholder is double-quoted; J1 plan Q13) | O | FJ1 | fj1_proc_page_cosigner | |
````

#### Edit R47: `design/TRACE_mr_v0_1.md` (replace)

(RED, TRACE; Q14 = A)

````
| §5d | L20226 | "a room successor keeps the same child, and a retired child goes on no card" | HN's room successor with `--hot-child B:24 --seeds "<B words>" --retire-child B/24/0`: exit 1, "mr: seat @2's hot child B/24/0 is retired by `--retire-child B/24/0`: a room successor keeps the same child, and a retired child goes on no card: add `--replace @2` for a new child"; run with `--replace @2` added: exit 0, a new child B/24/1 | P | FJ1 | fj1_hot_at85_then_runs | |
````

````
| §5d | L20226 | "a room successor keeps the same child, and a retired child goes on no card" | HN's room successor with `--hot-child B:24 --seeds "<B words>" --retire-child B/24/0`: exit 1, "mr: seat @2's hot child B/24/0 is retired by `--retire-child B/24/0`: a room successor keeps the same child, and a retired child goes on no card: add `--replace @2` for a new child, and give every card of another set that holds a child of B as `--sibling`: the new child must sit above that set's children too"; run with `--replace @2` added: exit 0, a new child B/24/1 | P | FJ1 | fj1_hot_at85_then_runs | |
````

#### Edit R48: `design/TRACE_mr_v0_1.md` (replace)

(RED, TRACE; Q14 = A)

````
| §5d | L20229 | "is at or below child <P>/<len'>/<i>, retired by <input>" | HN's room successor with `--hot-child B:24 --seeds "<B words>" --retire-child B/24/3`: exit 1, exactly "mr: seat @2's hot child B/24/0 is at or below child B/24/3, retired by `--retire-child B/24/3`: if this hot device was ever lost or stolen, this is the thief's key, and a room successor keeps the same child: add `--replace @2` for a new child"; with `--retire-child B/12/3` in its place: the same text with B/12/3 for B/24/3 (either length); with `--retire-child B/24/5 --retire-child B/12/3 --retire-child B/24/3`: the text names B/12/3 (the lowest index, the first given of two at it); the first run with `--replace @2` added: exit 0 | P | FJ1 | fj1_hot_at85_child_below_a_retired_child | |
````

````
| §5d | L20229 | "is at or below child <P>/<len'>/<i>, retired by <input>" | HN's room successor with `--hot-child B:24 --seeds "<B words>" --retire-child B/24/3`: exit 1, exactly "mr: seat @2's hot child B/24/0 is at or below child B/24/3, retired by `--retire-child B/24/3`: if this hot device was ever lost or stolen, this is the thief's key, and a room successor keeps the same child: add `--replace @2` for a new child, and give every card of another set that holds a child of B as `--sibling`: the new child must sit above that set's children too"; with `--retire-child B/12/3` in its place: the same text with B/12/3 for B/24/3 (either length); with `--retire-child B/24/5 --retire-child B/12/3 --retire-child B/24/3`: the text names B/12/3 (the lowest index, the first given of two at it); the first run with `--replace @2` added: exit 0 | P | FJ1 | fj1_hot_at85_child_below_a_retired_child | |
````

#### Edit R49: `design/TRACE_mr_v0_1.md` (replace)

(RED, TRACE; Q14 = A)

````
| §5d | L20200 | "`--compromised` may name the `--supersedes` card or a `--card`, which need not also be given as `--sibling`" | (review r1 I-10) (i) HN's room successor, `--supersedes HN --no-other-addenda --room 16 --shapes HN.shapes --keys @0=B0r1 @1=D1r1 --hot-child B:24 --seeds "<B words>"` (roles as HN), with `--compromised <idHN>` and no `--sibling HN`: exit 1, exactly "mr: seat @2's hot child B/24/0 is retired by set <idHN>, given with `--compromised`: a room successor keeps the same child, and a retired child goes on no card: add `--replace @2` for a new child"; run as it says (`--replace @2` added): exit 0, a new child B/24/1. (ii) X2, another set's first card holding child B/24/3: X's command with seat map K,L,hot, `HN.shapes`, `--keys @0=K0r0 @1=L1r0 --hot @2 --hot-child B:24 --seeds "<B words>" --retire-child B/24/2`, `--sibling HN` in place of `--no-other-cards-on-these-paths`, and B in its creator's role (the fixture asserts its child entry is B/24/3); (i)'s run with `--sibling X2 --compromised <idX2>` in place of `--compromised <idHN>` and `--no-other-cards-on-these-paths`: exit 1, exactly "mr: seat @2's hot child B/24/0 is at or below child B/24/3, retired by set <idX2>, given with `--compromised`: if this hot device was ever lost or stolen, this is the thief's key, and a room successor keeps the same child: add `--replace @2` for a new child"; with `--compromised <idX2>` and no `--sibling X2`: exit 1, §5c's refusal of a `--compromised` card not given as `--sibling` | P | FJ1 | fj1_hot_at85_compromised_forms | |
````

````
| §5d | L20200 | "`--compromised` may name the `--supersedes` card or a `--card`, which need not also be given as `--sibling`" | (review r1 I-10) (i) HN's room successor, `--supersedes HN --no-other-addenda --room 16 --shapes HN.shapes --keys @0=B0r1 @1=D1r1 --hot-child B:24 --seeds "<B words>"` (roles as HN), with `--compromised <idHN>` and no `--sibling HN`: exit 1, exactly "mr: seat @2's hot child B/24/0 is retired by set <idHN>, given with `--compromised`: a room successor keeps the same child, and a retired child goes on no card: add `--replace @2` for a new child, and give every card of another set that holds a child of B as `--sibling`: the new child must sit above that set's children too"; run as it says (`--replace @2` added): exit 0, a new child B/24/1. (ii) X2, another set's first card holding child B/24/3: X's command with seat map K,L,hot, `HN.shapes`, `--keys @0=K0r0 @1=L1r0 --hot @2 --hot-child B:24 --seeds "<B words>" --retire-child B/24/2`, `--sibling HN` in place of `--no-other-cards-on-these-paths`, and B in its creator's role (the fixture asserts its child entry is B/24/3); (i)'s run with `--sibling X2 --compromised <idX2>` in place of `--compromised <idHN>` and `--no-other-cards-on-these-paths`: exit 1, exactly "mr: seat @2's hot child B/24/0 is at or below child B/24/3, retired by set <idX2>, given with `--compromised`: if this hot device was ever lost or stolen, this is the thief's key, and a room successor keeps the same child: add `--replace @2` for a new child"; with `--compromised <idX2>` and no `--sibling X2`: exit 1, §5c's refusal of a `--compromised` card not given as `--sibling` | P | FJ1 | fj1_hot_at85_compromised_forms | |
````

#### Edit R50: `design/TRACE_mr_v0_1.md` (replace)

(RED, TRACE; Q14 = A)

````
| §5d | L20200 | "`--compromised` may name the `--supersedes` card or a `--card`, which need not also be given as `--sibling`" | (review r1 I-10) (i) HN's room successor, `--supersedes HN --no-other-addenda --room 16 --shapes HN.shapes --keys @0=B0r1 @1=D1r1 --hot-child B:24 --seeds "<B words>"` (roles as HN), with `--compromised <idHN>` and no `--sibling HN`: exit 1, exactly "mr: seat @2's hot child B/24/0 is retired by set <idHN>, given with `--compromised`: a room successor keeps the same child, and a retired child goes on no card: add `--replace @2` for a new child, and give every card of another set that holds a child of B as `--sibling`: the new child must sit above that set's children too"; run as it says (`--replace @2` added): exit 0, a new child B/24/1. (ii) X2, another set's first card holding child B/24/3: X's command with seat map K,L,hot, `HN.shapes`, `--keys @0=K0r0 @1=L1r0 --hot @2 --hot-child B:24 --seeds "<B words>" --retire-child B/24/2`, `--sibling HN` in place of `--no-other-cards-on-these-paths`, and B in its creator's role (the fixture asserts its child entry is B/24/3); (i)'s run with `--sibling X2 --compromised <idX2>` in place of `--compromised <idHN>` and `--no-other-cards-on-these-paths`: exit 1, exactly "mr: seat @2's hot child B/24/0 is at or below child B/24/3, retired by set <idX2>, given with `--compromised`: if this hot device was ever lost or stolen, this is the thief's key, and a room successor keeps the same child: add `--replace @2` for a new child"; with `--compromised <idX2>` and no `--sibling X2`: exit 1, §5c's refusal of a `--compromised` card not given as `--sibling` | P | FJ1 | fj1_hot_at85_compromised_forms | |
````

````
| §5d | L20200 | "`--compromised` may name the `--supersedes` card or a `--card`, which need not also be given as `--sibling`" | (review r1 I-10) (i) HN's room successor, `--supersedes HN --no-other-addenda --room 16 --shapes HN.shapes --keys @0=B0r1 @1=D1r1 --hot-child B:24 --seeds "<B words>"` (roles as HN), with `--compromised <idHN>` and no `--sibling HN`: exit 1, exactly "mr: seat @2's hot child B/24/0 is retired by set <idHN>, given with `--compromised`: a room successor keeps the same child, and a retired child goes on no card: add `--replace @2` for a new child, and give every card of another set that holds a child of B as `--sibling`: the new child must sit above that set's children too"; run as it says (`--replace @2` added): exit 0, a new child B/24/1. (ii) X2, another set's first card holding child B/24/3: X's command with seat map K,L,hot, `HN.shapes`, `--keys @0=K0r0 @1=L1r0 --hot @2 --hot-child B:24 --seeds "<B words>" --retire-child B/24/2`, `--sibling HN` in place of `--no-other-cards-on-these-paths`, and B in its creator's role (the fixture asserts its child entry is B/24/3); (i)'s run with `--sibling X2 --compromised <idX2>` in place of `--compromised <idHN>` and `--no-other-cards-on-these-paths`: exit 1, exactly "mr: seat @2's hot child B/24/0 is at or below child B/24/3, retired by set <idX2>, given with `--compromised`: if this hot device was ever lost or stolen, this is the thief's key, and a room successor keeps the same child: add `--replace @2` for a new child, and give every card of another set that holds a child of B as `--sibling`: the new child must sit above that set's children too"; run as it says (`--replace @2` added, `--sibling X2` and `--compromised <idX2>` kept), stdin the device name: exit 0, and the decoded card's hot entry is B/24/4 (above X2's B/24/3; its letter G is free); with `--compromised <idX2>` and no `--sibling X2`: exit 1, §5c's refusal of a `--compromised` card not given as `--sibling` | P | FJ1 | fj1_hot_at85_compromised_forms | |
````

#### Edit R51: `design/TRACE_mr_v0_1.md` (replace)

(RED, TRACE; Q14 = A, with AT84)

````
| §5d | L20189 | "this successor keeps seat @<h>'s hot child and its key" | HN's carry-over `--replace @1 --word1 @1=K1 @1=K1r1 --hot-child B:24` (also `@2=` the hot device's record): exit 1, "mr: `--hot-child`: this successor keeps seat @2's hot child and its key, as it keeps every seat not in `--replace`: add `--replace @2` for a new child (always, when the hot device was lost or stolen); or drop `--hot-child`; or `--room` for a room successor, which derives the same child at a new round"; each remedy run: exit 0 | P | FJ1 | fj1_hot_at84_then_each_remedy | |
````

````
| §5d | L20189 | "this successor keeps seat @<h>'s hot child and its key" | HN's carry-over `--replace @1 --word1 @1=K1 @1=K1r1 --hot-child B:24` (also `@2=` the hot device's record): exit 1, "mr: `--hot-child`: this successor keeps seat @2's hot child and its key, as it keeps every seat not in `--replace`: add `--replace @2` for a new child, with no `--keys` value at @2 (always, when the hot device was lost or stolen), giving every card of another set that holds a child of B as `--sibling`: the new child must sit above that set's children too; or drop `--hot-child`; or `--room 16 --shapes <file>` for a room successor (<file> every shape you keep, in card seats, keys at the new round's paths), which derives the same child at a new round"; each remedy run as printed (the first with `--replace @2` added and `@2=` dropped; the third with <file> HN's shapes file and every seat's key at round 1's path, @2's being X0's record at m/270028'/1'/34'): exit 0 | P | FJ1 | fj1_hot_at84_then_each_remedy | |
````

#### Edit R52: `design/TRACE_mr_v0_1.md` (insert-after)

(RED, TRACE; Q6 = C: a new row)

````
| P | FJ1 | fj1_hot_no_free_letter_for_new_parent | |
````

````
| §5d | L21419 | "with AT17's first sentence alone" | (J1 plan Q6 = C, owner ruling 2026-10-15; FOLLOWUPS `mr-fold-j1-spec-r1-deferred-minors` M-2) the 16-letter chain over HS of `fj1_hot_no_free_letter_for_new_parent`; its successor command without `--hot-child K:24` (`--supersedes HS --card <A1> --card <A2> --card <A3> --replace @2 --keys @0=B0r0 @1=D1r0`, roles as that row's): exit 1, stderr exactly "mr: no letter is free for the hot seat's new child: a set has 16 letters (A to P), and the cards of this set's chain have used A, B, C, D, E, F, G, H, I, J, K, L, M, N, O and P, retired seats included; a used letter stays used while its plates are kept." (no AT80 text); (plan review r1 STOP 3) the same command with `--hot-child E:24 --seeds "<E words>"` added (a source given): exit 1, stderr exactly the same one line (no "no free hot child" text) | P | FJ1 | fj1_hot_at80_seatless_no_free_letter | |
````

#### Edit R53: `design/TRACE_mr_v0_1.md` (insert-after)

(RED, TRACE; Q8 = A, owner ruling 2: a new row that runs the printed remedy)

````
| P | FJ1 | fj1_hot_at85_compromised_forms | |
````

````
| §5d | L20804 | "with §5c's `--hot-on` checks run" | (J1 plan Q8 = A; owner ruling 2026-10-15: the refusal's remedy runs as printed) HSP (`fj1_common::hsp()`: HS's command with `--no-fingerprints --accept-typed-letter @0 --accept-typed-letter @1`; no Fingerprints TLV, and E, the hot parent, fills no seat), its room successor keeping the child: `--supersedes <HSP> --no-other-addenda --room 16 --shapes <HN.shapes> --keys @0=B0r1 @1=D1r1 --hot-child E:24 --seeds "<E words>"`, roles `alice=creator:B,D,E` and `bob=heir:D`, + tip: exit 1, no stderr line begins "is set " (no own-card question), and a stderr line is exactly "mr: seat @2's hot child E/24/0 cannot be confirmed as seed E's: set <idHSP>, the card this successor replaces, has no fingerprint or key at seat @2 or at a seat of letter E that seed E or the child matches, so a room successor cannot keep that child: add `--replace @2` for a new child, and give every card of another set that holds a child of E as `--sibling`: the new child must sit above that set's children too"; run as it says (no card of another set holds a child of E, so `--replace @2` is the whole change), stdin the device name: exit 0, and the decoded card's hot entry is E/24/1; (J1 plan Q17 = C) the same successor with the kept child's record in place of `--seeds "<E words>"`: `--hot-record E/24/0=<Y0 word 1> --hot-key` the five records of `fj1_common::hot_key_records(&Y0, "m/270028'/1'/34'")` `--hot-parent-passphrase no`, the same roles, + tip: exit 1, no stderr line begins "is set " or "mr: `--hot-key` has no record at", and a stderr line is exactly "mr: seat @2's hot child E/24/0 cannot be confirmed from its record: set <idHSP>, the card this successor replaces, has no fingerprint or key at seat @2, so a room successor cannot keep that child from `--hot-record`: add `--replace @2` for a new child, drop `--hot-record`, `--hot-key`, `--hot-parent-passphrase` and `--hot-parent-fp`, give seed E in `--seeds`, and give every card of another set that holds a child of E as `--sibling`: the new child must sit above that set's children too"; run as it says (`--replace @2` added, the three record flags given dropped, `--seeds "<E words>"` given: the Q8 remedy run above), stdin the device name: exit 0, and the decoded card's hot entry is E/24/1 | P | FJ1 | fj1_hot_room_keeps_unconfirmed_child_then_runs | |
````

#### Edit R54: `design/TRACE_mr_v0_1.md` (replace)

(RED, TRACE; Q5 = B, exit 1: a leg)

````
the new card named by its digest | P | FJ1 | fj1_add_chain_checks_on_new_card | |
````

````
the new card named by its digest; (J1 plan Q5) A's command with `@1=C1r0` added to `--keys` (seat @1 is in no shape of A): exit 1, stderr exactly "mr: `--keys @1`: seat @1 is in no shape of this addendum, so it takes no key there: drop `@1=` from `--keys`, or use seat @1 in a shape of the `--shapes` file"; run as it says (A's command as written): exit 0 | P | FJ1 | fj1_add_chain_checks_on_new_card | |
````

#### Edit R55: `design/TRACE_mr_v0_1.md` (replace)

(RED, TRACE; Q8 = A: HS confirms, a leg)

````
and on stderr the kept-hot-child warning (`fj1_hot_room_keeps_child_warning`) | P | FJ1 | fj1_hot_at81_then_room_keeps_child | |
````

````
and on stderr the kept-hot-child warning (`fj1_hot_room_keeps_child_warning`); (J1 plan Q8) HS's room successor, `--supersedes HS --no-other-addenda --room 16 --shapes HN.shapes --keys @0=B0r1 @1=D1r1 --hot-child E:24 --seeds "<E words>"` (roles `alice=creator:B,D,E`, `bob=heir:D`): exit 0, "seat @2 (hot): child 24/0 of E (letter Y0) kept, round 1: a new key from the same child", entry E/24/0 (the kept card confirmed by HS's Fingerprints entry at its hot seat) | P | FJ1 | fj1_hot_at81_then_room_keeps_child | |
````

#### Edit R56: `design/TRACE_mr_v0_1.md` (insert-after)

(RED, TRACE; Q15, owner ruling 4: a new row, the heir's scan)

````
| O | FJ1 | fj1_export_watch_runs_without_gate | |
````

````
| §7 | L31631 | "the largest e_k over every shape of every card of the set among the cards given" | (owner ruling 2026-10-15, J1 plan Q15: one set-wide e_hi for a set with addenda; the heir's default scan) Fixtures NT (`fj1_common::nt()`), AQ (`fj1_common::aq(&nt)`: A's command with `--addendum-to NT` and its block given `epochs`, `delta-blocks 26280` and `anchor-height 1000000`), AE (`fj1_common::ae(&n)`: A's command with its block given `epochs`, `delta-blocks 52560` and `anchor-height 1000000`) and A on NT (`fj1_common::create(&fj1_common::a_args(&nt, &[]))`); <dAE>, <dA> those addenda's digests. Case 1, a main card of Δ = 1 year and an addendum of Δ = 6 months: `mr export NT --network testnet --seeds "<B words>" "<C words>" "<F words>"` + tip: exit 0, stdout holds "epochs 0 … 23 (the default scan: e_hi at this tip and horizon)"; `mr export NT --network testnet --card AQ --seeds "<B words>" "<C words>" "<F words>" "<G words>"` + tip: exit 0, stdout holds "epochs 0 … 46 (the default scan: e_hi at this tip and horizon)" twice (NT's line and AQ's) and no "epochs 0 … 23 ". Case 2, an addendum with an epoch axis on a main card without one: `mr export N --network testnet --card AE --seeds "<B words>" "<C words>" "<F words>" "<G words>"` + tip: exit 0, stdout holds "epochs 0 … 0 (this card has no epoch axis)" (N's) and "epochs 0 … 12 (the default scan: e_hi at this tip and horizon)" (AE's, its own e_hi). Case 3, a plain-shape addendum on a horizon card: `mr export NT --network testnet --card <A on NT> --seeds "<B words>" "<C words>" "<F words>" "<G words>"` + tip: exit 0, stdout holds "epochs 0 … 23 (the default scan: e_hi at this tip and horizon)" (NT's, unchanged) and "epochs 0 … 0 (this card has no epoch axis)" (A's) | A | FJ1 | fj1_set_e_hi_export | |
````

#### Edit R57: `design/TRACE_mr_v0_1.md` (insert-after)

(RED, TRACE; Q15, owner ruling 4: a new row, the owner's guardrails)

````
| A | FJ1 | fj1_set_e_hi_export | |
````

````
| §6 | L24970 | "On a set with addenda, e_hi here is §7's" | (owner ruling 2026-10-15, J1 plan Q15: one set-wide e_hi for a set with addenda; the owner's guardrails) Fixtures NT (`fj1_common::nt()`), AQ (`fj1_common::aq(&nt)`: A's command with `--addendum-to NT` and its block given `epochs`, `delta-blocks 26280` and `anchor-height 1000000`), AE (`fj1_common::ae(&n)`: A's command with its block given `epochs`, `delta-blocks 52560` and `anchor-height 1000000`) and A on NT (`fj1_common::create(&fj1_common::a_args(&nt, &[]))`); <dAE>, <dA> those addenda's digests. Case 1: `mr address NT --network testnet --epoch 24 --slot 0 --index 0 --seeds "<B words>" "<C words>" "<F words>"` + tip: exit 1, a stderr line exactly "mr: epoch 24 is beyond the heir's default scan: e_hi = 23 at the tip less 180 days (horizon 20 years)"; the same with `--card AQ`: exit 0, an address line, and no stderr line holds "beyond the heir's default scan"; with `--card AQ` and `--epoch 45`: exit 0; with `--card AQ` and `--epoch 46`: exit 1, a stderr line exactly "mr: epoch 46 is beyond the heir's default scan: e_hi = 45 at the tip less 180 days (horizon 20 years)"; `mr current NT --network testnet --lead 30y` + tip: exit 0, stdout holds "shape 0: slot 0: epoch 23" and "shape 0: lead 20.6 years: the most the heir's default scan covers"; the same with `--card AQ`: exit 0, stdout holds "shape 0: slot 0: epoch 34" and no "the most the heir's default scan covers"; AQ's `create` stdout holds "horizon: 20 years: the heir's default scan covers epochs 0 … 46". Case 2: `mr address AE --network testnet --card N --kits-updated <dAE> --epoch 12 --slot 0 --index 0 --seeds "<B words>" "<G words>"` + tip: exit 0; the same with `--epoch 13`: exit 1, a stderr line exactly "mr: epoch 13 is beyond the heir's default scan: e_hi = 12 at the tip less 180 days (horizon 10 years)"; `mr address N --network testnet --card AE --epoch 1 --slot 0 --index 0 --seeds "<B words>" "<C words>" "<F words>"` + tip: exit 1, a stderr line exactly "mr: epoch 1 does not exist: this card has no epoch axis, so only epoch 0 exists (spec §5)". Case 3: `mr address NT --network testnet --card <A on NT> --epoch 24 --slot 0 --index 0 --seeds "<B words>" "<C words>" "<F words>"` + tip: exit 1, a stderr line exactly "mr: epoch 24 is beyond the heir's default scan: e_hi = 23 at the tip less 180 days (horizon 20 years)"; `mr address <A on NT> --network testnet --card NT --kits-updated <dA> --epoch 1 --slot 0 --index 0 --seeds "<B words>" "<G words>"` + tip: exit 1, a stderr line exactly "mr: epoch 1 does not exist: this card has no epoch axis, so only epoch 0 exists (spec §5)" | P | FJ1 | fj1_set_e_hi_owner_guardrails | |
````

#### Edit R58: `design/TRACE_mr_v0_1.md` (insert-after)

(RED, TRACE; plan review r1 STOP 3 and O2: a new row, the hot parent at a seat and the last fresh letter the run's own)

````
| P | FJ1 | fj1_hot_at80_seatless_no_free_letter | |
````

````
| §5d | L21466 | "whatever seed is the hot parent and whatever source the run gives" | (plan review r1 STOP 3 and O2) HN with three addenda naming the twelve letters HN does not name but P (A, C, E, F, G, H, I, K, L, M, N and O, at seats @3 … @14); its successor `--supersedes HN --card <A1> --card <A2> --card <A3> --replace @1 --replace @2 --word1 @1=<P's word 1> --keys @0=B0r0 @1=P1r1`, roles as `fj1_hot_at80_parent_kept`'s: exit 1, stderr exactly "mr: no letter is free for the hot seat's new child: a set has 16 letters (A to P), and the cards of this set's chain have used A, B, C, D, E, F, G, H, I, J, K, L, M, N and O, retired seats included; a used letter stays used while its plates are kept." (no AT80 text: the hot parent B fills seat @0, and P, the last fresh letter, is this run's); the same command with `--hot-child B:24 --seeds "<B words>"` added: the same stderr exactly | P | FJ1 | fj1_hot_at17_new_child_seated_parent | |
````

**R41 to R44: the texts of steps 4 to 10**, appended to `chain_text.rs` after step 3's (edit D116 creates the file). Compiled together with the skeleton at `53113fef` (§7). Duplicates were removed: `at10` is step 3's; `at15_hot_parent`, `at17_first` (with `NoLetterFor::HotParent`), `no_key_hot_chain`, `no_key_entry` and `KeySource::HotChild` are step 4's, which step 6 calls.

#### Edit R41: `crates/mr-codec/src/chain_text.rs` (append)

(steps 4 and 5)

````rust

// ---- Section A+S: `create --addendum-to` and `create --supersedes` ----
// Spec line numbers are at `53113fef` (`design/SPEC_refugium_mr1.md`).
// Every function returns the text as printed, without "mr: " or
// "warning: " (the CLI adds them).

use crate::header::letter_char;

/// A card's strings as one flag's value (spec §5d L20325-20328): bare for
/// a one-string card, else every string in one double-quoted value,
/// separated by spaces.
pub fn card_value(strings: &[String]) -> String {
    match strings {
        [one] => one.clone(),
        _ => format!("\"{}\"", strings.join(" ")),
    }
}

/// `<chain cards>` (spec §5d L21329-21332): `--card <strings>` for each
/// card the `create` run was given (its `--addendum-to` or `--supersedes`
/// card, then each `--card`, in that order), one space between them.
pub fn chain_cards(cards: &[Vec<String>]) -> String {
    cards
        .iter()
        .map(|c| format!("--card {}", card_value(c)))
        .collect::<Vec<_>>()
        .join(" ")
}

/// `--shape <k> ` as printed: only on a card with two or more shapes (spec
/// §5d L20324-20325), with its trailing space.
fn shape_flag(shape: Option<usize>) -> String {
    shape.map_or_else(String::new, |k| format!("--shape {k} "))
}

/// AT4 (spec §5d L21303-21327): per shape of a new addendum or successor,
/// in place of an address. `shape` is `Some(k)` on a card with two or more
/// shapes; `hot_path` is the hot seat's path on the new card, filled,
/// when shape \<k\> uses the hot seat (`None` drops `"HOT_RECORD"`, its
/// clause and the hot child's ms1 plate clause).
pub fn at4(
    card_strings: &[String],
    net: &str,
    shape: Option<usize>,
    d: &str,
    hot_path: Option<&str>,
    chain_cards_given: &[Vec<String>],
) -> String {
    let (record, hot_ms1, hot_clause) = match hot_path {
        Some(p) => (
            "\"HOT_RECORD\" ",
            ", the hot child's own ms1 plate among them where this kit holds it",
            format!(
                "HOT_RECORD the `[fingerprint/path]xpub` record the hot device exports at {p}, "
            ),
        ),
        None => ("", "", String::new()),
    };
    format!(
        "no address is printed for this card yet. Once every holder has told you that `mr verify --digest {d}` passed at their kit (mailing the card is not enough), take addresses with `mr address {} --network {net} {}--epoch E --slot S --index I --seeds \"KIT_SEEDS\" --keys KIT_PLATES {record}KIT_SEAT_CHECKS --kits-updated {d} --height H --time T {}`, E and S from `mr current`, I the next unused index, KIT_SEEDS this kit's seeds (words or ms1 plates, one quoted value each{hot_ms1}), KIT_PLATES this kit's mk1 plates, {hot_clause}and KIT_SEAT_CHECKS the `--seat-check` arguments this kit's notes give, each with its flag, leaving `--keys` out when this kit holds no plate and no record, where H and T are the tip's block height and median time past when you run it (`blocks` and `mediantime` in your node's `bitcoin-cli getblockchaininfo`)",
        card_strings.join(" "),
        shape_flag(shape),
        chain_cards(chain_cards_given),
    )
}

/// AT5 (spec §5d L21335-21362): the registration command for shape \<k\>
/// (always named in the lead) and seat @\<i\> (letter \<L\>). `shape_flag_k`
/// is `Some(k)` on a card with two or more shapes; `hot` when shape \<k\>
/// uses the hot seat (its two clauses).
#[allow(clippy::too_many_arguments)]
pub fn at5(
    k: usize,
    seat: u8,
    letter: u8,
    card_strings: &[String],
    net: &str,
    shape_flag_k: Option<usize>,
    hot: bool,
    chain_cards_given: &[Vec<String>],
) -> String {
    let hot_ms1 = if hot {
        ", the hot child's own ms1 plate among them where this kit holds it"
    } else {
        ""
    };
    let hot_parent = if hot {
        "; where that seed is the hot child's parent, give for the hot seat the hot child's own ms1 plate in KIT_SEEDS (a kit that lists `hot` holds it) or the hot seat's mk1 plate in `--keys`, copied or minted the same way from the record the hot device exports at the hot seat's path"
    } else {
        ""
    };
    format!(
        "to sign for shape {k} with the signer holding seat @{seat} (letter {}), register its policy: `mr member {} --network {net} {}--epoch 0 --slot 0 --for-spend --as policy --height H --time T --seeds \"KIT_SEEDS\" --keys KIT_PLATES KIT_SEAT_CHECKS {}`, KIT_SEEDS this kit's seeds (words or ms1 plates, one quoted value each{hot_ms1}), KIT_PLATES this kit's mk1 plates (one quoted value each) and KIT_SEAT_CHECKS the `--seat-check` arguments this kit's notes give, each with its flag, leaving `--seeds \"KIT_SEEDS\"` out when no seed is given and `--keys` out when no mk1 plate is given; a seed with a passphrase cannot be given here (`mr member` takes no passphrase yet): leave it out of KIT_SEEDS and, for each seat of shape {k} with its letter, give that seat's mk1 plate in `--keys`, a copy from a kit of this set that holds one or, where none does, the plate `mk encode` mints from the `[fingerprint/path]xpub` record its signer exports at that seat's path: give that record in `--keys` in the plate's place, and `mr member` refuses it, exit 1, and prints that `mk encode` command (one record per run); run it, and give the plate it prints in the record's place{hot_parent}; for another member, ask the creator for its `--epoch` and `--slot`. Registering to sign needs no `--kits-updated`",
        letter_char(letter),
        card_strings.join(" "),
        shape_flag(shape_flag_k),
        chain_cards(chain_cards_given),
    )
}

/// The order of an addition (spec §5d L21567-21577): three lines, \<set id\>
/// and \<d\> the new addendum's.
pub fn order_of_an_addition(set_id: &str, d: &str) -> [String; 3] {
    [
        "1. Engrave this addendum and mint its new seats' plates (an ms1 plate for each new seed, mk1 plates as the kit sheets above list).".to_owned(),
        format!("2. Put this addendum and its plates in every kit. At each kit, run `mr verify --digest {d}` and `mr verify` with that kit's seeds and plates and `--card` for every other card of this set, add the kit's lines for set {set_id} (its set id, card digest and `--seat-check {set_id}:@<i>=…` lines, as the kit sheets above give them), and write the date in your journal."),
        format!("3. Only then take addresses from this addendum, with `--kits-updated {d}`. The parent's funds are not touched."),
    ]
}

/// The order of a successor (spec §5d L21578-21599): five lines, \<set id\>
/// and \<d\> the new successor's, \<old set id\> its predecessor's.
pub fn order_of_a_successor(set_id: &str, d: &str, old_set_id: &str) -> [String; 5] {
    [
        "1. Engrave this successor. Mint plates only for its changed seats, and the plates a kit new to this set needs, as the kit sheets above list.".to_owned(),
        format!("2. Put this successor and its new plates in every kit. At each kit, run `mr verify --digest {d}` and `mr verify` with that kit's seeds and plates and `--card` for every other card of this set, make the kit's lines for set {set_id} its current ones (its set id, card digest and `--seat-check {set_id}:@<i>=…` lines, as the kit sheets above give them), and write the date in your journal."),
        format!("3. Only then take addresses from this successor, with `--kits-updated {d}`, and sweep every funded member of each shape this card reports as swept or dropped into the shape of this card that replaces it (or, for a dropped shape, a shape of this card), taking the destinations from `mr address` on this card. Carried shapes are not swept."),
        format!("4. Keep set {old_set_id}'s card, its addenda and their plates (a replaced seed's plates included) in every kit, labelled as below, until `mr export` with every card of this set finds nothing in their swept or dropped shapes: a carried shape's funds are this card's, and the old card finds them too."),
        format!("5. Until step 2 holds, a migration (§7a) of a swept shape stays inside set {old_set_id}, never moving into this card."),
    ]
}

/// AT14 (spec §5d L21600-21602): the label for the old cards and plates.
pub fn at14(old_set_id: &str, d: &str) -> String {
    format!(
        "old set {old_set_id}, replaced by {d}: take no address from it; keep until `mr export` with the whole chain finds nothing in its swept or dropped shapes"
    )
}

/// The `create` flag a chain run names: `--addendum-to` or `--supersedes`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ChainFlag {
    /// `--addendum-to`.
    AddendumTo,
    /// `--supersedes`.
    Supersedes,
}

impl ChainFlag {
    /// The flag as printed, without backticks.
    pub fn flag(self) -> &'static str {
        match self {
            ChainFlag::AddendumTo => "--addendum-to",
            ChainFlag::Supersedes => "--supersedes",
        }
    }
}

/// AT6's `create` form for a retired card (spec §5d L21015-21021): \<d\>
/// the retired card's digest, \<d'\> the live base card's.
pub fn at6_create_retired(flag: ChainFlag, d: &str, d_live: &str) -> String {
    format!(
        "card {d} is retired: successor {d_live} replaces it; give `{}` the live card {d_live}, and {d} with `--card`",
        flag.flag()
    )
}

/// AT6's `create` form for an addendum (spec §5d L21022-21027).
pub fn at6_create_addendum(flag: ChainFlag, d: &str, parent_set_id: &str) -> String {
    match flag {
        ChainFlag::Supersedes => format!(
            "card {d} is an addendum of set {parent_set_id}: a successor replaces the base card; give `--supersedes` that set's live card, and this card with `--card`"
        ),
        ChainFlag::AddendumTo => format!(
            "card {d} is an addendum of set {parent_set_id}: an addendum names the base card; give `--addendum-to` that set's live card, and this card with `--card`"
        ),
    }
}

/// Step 4's first text (spec §5d L21868-21871), usage: no addendum given
/// with `--card` and no `--no-other-addenda`.
pub fn addenda_answer_needed(flag: ChainFlag, d: &str) -> String {
    format!(
        "`{}` needs every addendum of card {d} with `--card`, or `--no-other-addenda` when it has none",
        flag.flag()
    )
}

/// Step 4's second text (spec §5d L21873-21875), usage.
pub fn no_other_addenda_with_addendum(d_addendum: &str, d: &str) -> String {
    format!(
        "`--no-other-addenda`: card {d_addendum} given with `--card` is an addendum of card {d}: drop `--no-other-addenda`"
    )
}

/// AT16's list form (spec §5d L21404-21409): every fresh letter,
/// ascending, each with its BIP-39 English word range.
pub fn at16_list(fresh: &[u8]) -> String {
    let items: Vec<String> = fresh
        .iter()
        .map(|&l| {
            let (first, last) = crate::seeds::block_bounds(l);
            format!("{} = words {first} … {last}", letter_char(l))
        })
        .collect();
    format!(
        "free letters: {}. Choose word 1 from a free letter's words, and dice or pills for the rest",
        items.join("; ")
    )
}

/// AT16's one-letter form (spec §5d L21409-21411). J1 prints no one-letter
/// form (AT15 is followed by the list form); J2 does.
pub fn at16_one(letter: u8) -> String {
    let (first, last) = crate::seeds::block_bounds(letter);
    let l = letter_char(letter);
    format!(
        "fresh letter {l}: choose word 1 from {l}'s words ({first} … {last}), and dice or pills for the rest"
    )
}

/// AT15's first form (spec §5d L21393-21396), followed by AT16's list
/// form: a seat's letter that a card given to the run names.
pub fn at15_seat(letter: u8, seat: u8, d: &str, fresh: &[u8]) -> String {
    format!(
        "seed letter {} at seat @{seat} is already used by card {d} given to this run: a letter is never reused within a chain while its plates are kept. Make a new seed at a free letter. {}",
        letter_char(letter),
        at16_list(fresh)
    )
}

/// AT15's second form (spec §5d L21397-21402): `--replace @<h>`, the hot
/// parent fills no seat, and `--hot-child` names a used letter other
/// than \<P\>.
pub fn at15_hot_parent(letter: u8, d: &str, fresh: &[u8]) -> String {
    format!(
        "seed letter {}, the hot child's new parent's, is already used by card {d} given to this run: a letter is never reused within a chain while its plates are kept. Make a new seed at a free letter. {}",
        letter_char(letter),
        at16_list(fresh)
    )
}

/// What AT17's first sentence is for (spec §5d L21419-21424).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NoLetterFor {
    /// "seat @\<i\>".
    Seat(u8),
    /// "the hot seat's new parent seed".
    HotParent,
    /// "the hot seat's new child" (J1 plan Q6 = C, owner ruling 2026-10-15,
    /// and plan review r1 STOP 3: `--replace @\<h\>` and no letter is fresh,
    /// so no child of any parent can take a letter).
    HotChild,
}

/// AT17's first sentence alone (spec §5d L21415-21425): no letter is
/// fresh. `used` ascending.
pub fn at17_first(what: NoLetterFor, used: &[u8]) -> String {
    let what = match what {
        NoLetterFor::Seat(i) => format!("seat @{i}"),
        NoLetterFor::HotParent => "the hot seat's new parent seed".to_owned(),
        NoLetterFor::HotChild => "the hot seat's new child".to_owned(),
    };
    let letters: Vec<char> = used.iter().map(|&l| letter_char(l)).collect();
    format!(
        "no letter is free for {what}: a set has 16 letters (A to P), and the cards of this set's chain have used {}, retired seats included; a used letter stays used while its plates are kept.",
        crate::seeds::and_list(&letters)
    )
}

/// AT18's first sentence, slots (spec §5d L21924-21925).
pub fn at18_slots(need: u16, left: u16) -> String {
    format!("no room for this addendum: its shapes need {need} slots and this set has {left} left.")
}

/// AT18's first sentence, 8 shapes (spec §5d L21925-21926).
pub const AT18_EIGHT_SHAPES: &str =
    "no room for this addendum: this set's chain has 8 shapes, the most one chain holds.";

/// AT30 (spec §5d L21928-21930).
pub const AT30: &str = "the card this one follows carries fingerprints: later cards keep them (`mr child` checks nothing without them); drop `--no-fingerprints`";

/// The Pubkeys mismatch (spec §5d L21943-21948): \<d\> the first card given
/// that carries the entry, \<path\> the seat's path on the new card.
pub fn pubkeys_mismatch(seat: u8, d: &str, letter: u8, path: &str) -> String {
    format!(
        "seat @{seat}: this key is not the xpub card {d} carries for seat @{seat}: give that seat no `--keys` (`mr` takes the card's), or its key from seed {}'s signer at {path}",
        letter_char(letter)
    )
}

/// AT76 (spec §5d L21553-21558): `letter` `None` for a `--replace` seat
/// whose letter nothing in the run names.
pub fn at76(seat: u8, letter: Option<u8>, path: &str) -> String {
    match letter {
        Some(l) => format!(
            "seat @{seat} (letter {}): export its key at {path}",
            letter_char(l)
        ),
        None => format!("seat @{seat}: export its key at {path}"),
    }
}

/// AT77, a privacy replacement (spec §5d L20674-20675).
pub fn at77_privacy(seat: u8, letter: u8, round: u32) -> String {
    format!(
        "seat @{seat}: letter {} kept, round {round}: a new key from the same seed (privacy replacement)",
        letter_char(letter)
    )
}

/// AT77, a seed replacement (spec §5d L20675-20676).
pub fn at77_seed(seat: u8, new_letter: u8, old_letter: u8, round: u32) -> String {
    format!(
        "seat @{seat}: letter {} replaces {}, round {round}: a new seed (seed replacement)",
        letter_char(new_letter),
        letter_char(old_letter)
    )
}

/// AT88 (spec §5d L20655-20659).
pub fn at88(seat: u8) -> String {
    format!(
        "`--replace @{seat}`: name the seed seat @{seat} takes: for a new seed, `--word1 @{seat}=WORD1` with its first word, or the seed in `--seeds`; for the same seed at a new round (a privacy change only, never after a loss, theft or departure), `--word1 @{seat}=WORD1` with that seed's own first word"
    )
}

/// AT89, a lower seat no shape uses (spec §5d L20613-20616).
pub fn at89_lower_seat(seat: u8) -> String {
    format!(
        "seat @{seat} is in no shape of this successor: a successor never renumbers seats, so it can drop only seats above every seat it keeps; put seat @{seat} in a shape, or start a new seed set to remove it"
    )
}

/// AT89's dropped-seat line (spec §5d L20616-20617), stdout.
pub fn at89_dropped(seat: u8, letter: u8) -> String {
    format!(
        "seat @{seat} (letter {}): dropped by this card",
        letter_char(letter)
    )
}

/// AT89, a kept seat's key of another seed (spec §5d L20621-20624); \<fp\>
/// and \<fp'\> 8 hex digits.
pub fn at89_kept_fingerprint(seat: u8, fp: &str, letter: u8, fp_seat: &str) -> String {
    let l = letter_char(letter);
    format!(
        "seat @{seat}: this key's fingerprint {fp} is not seed {l}'s ({fp_seat}), which seat @{seat} keeps: export it from seed {l}'s signer, or give `--replace @{seat}`"
    )
}

/// A predecessor without the path convention and no `--room` (spec §5d
/// L20544-20546), exit 1.
pub fn no_path_convention(d: &str) -> String {
    format!(
        "card {d} has no path convention: its successor is a full move, every seat at a new round; give `--room 16 --shapes <file>` in place of every shape or field flag given but `--horizon` (<file> every shape you keep, in card seats, keys at the new round's paths; 16 keeps the default room)"
    )
}

/// A shape or field flag on a carry-over successor (spec §5d
/// L20594-20597), usage: `flag` `Some("--slots")` prints "`--slots`",
/// `None` prints "a positional template" unquoted (L20577-20578).
pub fn carry_over_flag(flag: Option<&str>) -> String {
    let f = flag.map_or_else(|| "a positional template".to_owned(), |f| format!("`{f}`"));
    format!(
        "{f}: a carry-over successor takes its shapes and fields from the cards it absorbs; drop it and every other shape or field flag given, or give `--room 16 --shapes <file>` in place of every one of them but `--horizon` for a room successor (a full move; <file> every shape you keep, in card seats, keys at the new round's paths; a room successor takes `--horizon`)"
    )
}

/// A positional template or `--template-preset` on a room successor (spec
/// §5d L20578-20580), usage; `flag` as [`carry_over_flag`]'s.
pub fn room_template(flag: Option<&str>) -> String {
    let f = flag.map_or_else(|| "a positional template".to_owned(), |f| format!("`{f}`"));
    format!("{f}: a room successor takes every shape from `--shapes <file>`, in card seats")
}

/// A room successor without `--shapes` (spec §5d L20586-20589), usage;
/// "\<file\>" printed as is (no file was given).
pub const ROOM_WITHOUT_SHAPES: &str = "`--room` on `--supersedes` makes a room successor, which takes every shape from `--shapes <file>`: give <file> with every shape of this set's chain you keep, in card seats";

/// The `--room` line (spec §5d L20603-20606), first line of a room
/// successor's no-key or path refusal, before AT76; stderr.
pub const ROOM_LINE: &str = "`--room` on `--supersedes` makes a room successor (a full move): every seat gets a new round and every funded member is swept; drop `--room` and `--shapes` to replace only the `--replace` seats";

/// J1 Q6's refusal (spec §5d L20569-20571), usage; `@<i>` and `<file>`
/// printed as is.
pub const NO_REPLACE: &str = "`--supersedes` without `--room` replaces seats: give `--replace @<i>` for each seat to replace, or `--room 16 --shapes <file>` for a room successor (a full move; <file> every shape you keep, in card seats, keys at the new round's paths)";

/// A `--replace` seat no card given has (spec §5d L20669-20670), usage.
pub fn replace_no_seat(seat: u32) -> String {
    format!("`--replace @{seat}`: seat @{seat} is on no card of this chain")
}

/// A `--replace` seat given twice (spec §5d L20671-20672), usage.
pub fn replace_twice(seat: u32) -> String {
    format!("`--replace @{seat}` is given twice")
}

/// One entry of the chain-run no-key list (spec §5d L20707-20713): "@\<i\>
/// at \<path\>", a carry-over successor's kept hot seat with " (the hot
/// device's record there)".
pub fn no_key_entry(seat: u8, path: &str, kept_hot: bool) -> String {
    if kept_hot {
        format!("@{seat} at {path} (the hot device's record there)")
    } else {
        format!("@{seat} at {path}")
    }
}

/// The chain-run no-key refusal with no `--keys` (spec §5d L20706-20713):
/// `entries` from [`no_key_entry`], ascending by seat.
pub fn no_keys_chain(entries: &[String], seeds_given: bool) -> String {
    let seeds = if seeds_given {
        "; `--seeds` checks the keys' letters but supplies no key (§5c)"
    } else {
        ""
    };
    format!(
        "create needs a key for every seat: --keys @<i>=<mk1 plate or [fingerprint/path]xpub record> …, in card seats, each the xpub its seat's signer exports at the seat's path: {}{seeds}; `mr` never generates a seed",
        entries.join(", ")
    )
}

/// The chain-run no-key refusal for one seat (spec §5d L20714-20716).
pub fn no_key_seat_chain(seat: u8, path: &str) -> String {
    format!(
        "seat @{seat} has no key: give it as `--keys @{seat}=KEY`, KEY its mk1 plate or the `[fingerprint/path]xpub` record its signer exports at {path}; `mr` never generates a seed"
    )
}

/// The chain-run no-key refusal for a carry-over successor's kept hot seat
/// (spec §5d L20716-20720).
pub fn no_key_hot_chain(seat: u8, path: &str, parent: u8, len: u8, j: u32) -> String {
    let p = letter_char(parent);
    format!(
        "seat @{seat} (hot) has no key: give it as `--keys @{seat}=KEY`, KEY the `[fingerprint/path]xpub` record the hot device exports at {path}, or a device set up again from seed {p}'s same child ({p}/{len}/{j}): a kit holds no mk1 plate for the hot seat"
    )
}

/// The new-kit part's copy line (spec §5d L21782-21786): the chain cards
/// given to the run, in the run's order, `(digest, set id)` each.
pub fn new_kit_copies(cards: &[(String, String)]) -> String {
    match cards {
        [(d, id)] => format!("if this kit is new to this set: a copy of card {d} (set {id})"),
        _ => format!(
            "if this kit is new to this set: copies of cards {}",
            cards
                .iter()
                .map(|(d, id)| format!("{d} (set {id})"))
                .collect::<Vec<_>>()
                .join(", ")
        ),
    }
}

/// One chain key as the new-kit part names it: seat, letter, round.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct ChainKeyName {
    /// The card seat.
    pub seat: u8,
    /// Its round on the card that has it.
    pub round: u32,
    /// Its letter on that card.
    pub letter: u8,
}

fn chain_key_name(k: &ChainKeyName) -> String {
    format!(
        "seat @{} (letter {}, round {})",
        k.seat,
        letter_char(k.letter),
        k.round
    )
}

/// The new-kit part's mk1 line (spec §5d L21787-21788): ascending by seat,
/// then by round.
pub fn new_kit_mk1(keys: &[ChainKeyName]) -> String {
    if keys.is_empty() {
        "if this kit is new to this set: mk1 plates: none".to_owned()
    } else {
        format!(
            "if this kit is new to this set: mk1 plates: {}",
            keys.iter()
                .map(chain_key_name)
                .collect::<Vec<_>>()
                .join(", ")
        )
    }
}

/// The new-kit part's third line (spec §5d L21788-21795): each label as
/// the main list labels it ("seed B", "hot child 24/1 of seed B").
pub fn new_kit_ms1(labels: &[String]) -> String {
    format!(
        "if this kit is new to this set: ms1 plates: {}",
        labels.join(", ")
    )
}

/// "kit \<name\>" or "kits \<name\>, \<name\>: one plate each" (spec §5d
/// L21829-21831, as today's "kit mk1 plate" lines name them).
pub fn kits_named(names: &[String]) -> String {
    match names {
        [one] => format!("kit {one}"),
        _ => format!("kits {}: one plate each", names.join(", ")),
    }
}

/// A chain-key line the run can fill (spec §5d L21808-21813): `cmd` is the
/// whole `mk encode …` command in backticks, as `kitrun::mk_encode_cmd`
/// prints it.
pub fn chain_key_filled(k: &ChainKeyName, cmd: &str, kits: &[String]) -> String {
    format!(
        "if new to this set, mk1 plate for {}: {cmd} ({})",
        chain_key_name(k),
        kits_named(kits)
    )
}

/// Where a copy-or-mint chain key's record comes from (spec §5d
/// L21826-21828).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum KeySource {
    /// "seed \<L\>'s signer".
    Seed(u8),
    /// "hot child \<P\>/\<len\>/\<j\>'s signer (the hot device, or that child
    /// loaded on a signer from seed \<P\>)".
    HotChild {
        /// \<P\>.
        parent: u8,
        /// \<len\>, 12 or 24.
        len: u8,
        /// \<j\>.
        index: u32,
    },
}

fn source_text(s: KeySource) -> String {
    match s {
        KeySource::Seed(l) => format!("seed {}'s signer", letter_char(l)),
        KeySource::HotChild { parent, len, index } => {
            let p = letter_char(parent);
            format!(
                "hot child {p}/{len}/{index}'s signer (the hot device, or that child loaded on a signer from seed {p})"
            )
        }
    }
}

/// A chain-key line the run cannot fill (spec §5d L21813-21818): \<d\> the
/// first chain card given whose shape uses the key, `origin` "--origin-
/// fingerprint \<fp\>" or "--privacy-preserving", `stubs` the
/// `--policy-id-stub <stub>` flags, `path` printed as `plates::show_path`
/// prints it.
pub fn chain_key_copy_or_mint(
    k: &ChainKeyName,
    d: &str,
    origin: &str,
    path: &str,
    stubs: &str,
    source: KeySource,
    kits: &[String],
) -> String {
    format!(
        "if new to this set, mk1 plate for {}: copy seat @{}'s mk1 plate of card {d} from a kit of this set that holds one, or mint it: `mk encode --xpub XPUB {origin} --origin-path \"{path}\" {stubs}`, XPUB the xpub of the `[fingerprint/path]xpub` record {} exports at {path} ({})",
        chain_key_name(k),
        k.seat,
        source_text(source),
        kits_named(kits)
    )
}

/// A `--keys` value at an addendum's unused parent seat (J1 plan Q5).
pub fn addendum_key_unused(i: u8) -> String {
    format!(
        "`--keys @{i}`: seat @{i} is in no shape of this addendum, so it takes no key there: drop `@{i}=` from `--keys`, or use seat @{i} in a shape of the `--shapes` file"
    )
}
````

#### Edit R42: `crates/mr-codec/src/chain_text.rs` (append)

(step 6)

````rust

// ---- Section H: the hot seat on a successor (spec §5d *The hot seat on a
// successor*, *The hot texts*, *The successor command* part 5 and *Source
// lines*, *Keys on a chain run*, *Fresh letters*). Every text is printed
// filled; `<fp>`, `FP`, `KEY`, `WORD1` and `LETTER` stay as printed
// placeholders. No "mr: " and no "warning: " prefix here.

/// The successor command's hot clause (spec §5d *The successor command*,
/// part 5, L21480-21490): H-K, H-S, H-N or H-R.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HotClause {
    /// H-K: `@<h>` in \<R\> and the parent kept.
    Kept,
    /// H-S: `@<h>` in \<R\> and the parent replaced, filling `@<p>`.
    SeatReplaced,
    /// H-N: `@<h>` in \<R\> and the parent replaced, filling no seat.
    NewParent,
    /// H-R: a room successor with `@<h>` not in \<R\> whose shapes use it.
    Room,
}

/// What a hot clause's flags and source line read (spec §5d *The successor
/// command*, part 5 and *Source lines*, L21480-21542). J2's and J3's
/// composed commands reuse it (J3's AT47 sets `retire_index`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HotClauseIn {
    /// The clause.
    pub clause: HotClause,
    /// `<P>`, the predecessor's hot parent letter.
    pub parent: char,
    /// `<P'>` as printed (H-S, H-N): a letter, or `LETTER` in AT80's
    /// seatless form (L20859-20861); ignored by H-K and H-R.
    pub new_parent: String,
    /// `<len>`, 12 or 24: the run's `--hot-child` length, else the
    /// predecessor's child length (L20865-20867).
    pub len: u32,
    /// Whether `<P>` fills a seat of the card: the `--hot-parent-fp <fp>`
    /// ending of H-K and H-R (L21519-21520, L21536-21537).
    pub parent_fills_seat: bool,
    /// `<path>`, the hot seat's path at the successor's computed round,
    /// `m/Pr'/coin'/(32·r + h)'`, printed filled (L21540-21541).
    pub path: String,
    /// J3's AT47: `Some("I")` adds `--retire-child <P>/<len>/I` to H-K's
    /// flags (L21481). J1 always passes `None`.
    pub retire_index: Option<String>,
}

/// The clause's hot flags, without backticks (spec §5d L21480-21487): H-K
/// and H-R "`--hot-child <P>:<len>`" (H-K with J3's "` --retire-child
/// \<P\>/\<len\>/I`"), H-S and H-N "`--hot-child \<P'\>:\<len\> --first-hot-child
/// \<P'\>`". `--replace @\<h\>` is not part of them (part 5 prints it before
/// H-K's, H-S's and H-N's flags).
pub fn hot_flags(c: &HotClauseIn) -> String {
    match c.clause {
        HotClause::Kept => match &c.retire_index {
            None => format!("--hot-child {}:{}", c.parent, c.len),
            Some(i) => format!(
                "--hot-child {}:{} --retire-child {}/{}/{i}",
                c.parent, c.len, c.parent, c.len
            ),
        },
        HotClause::Room => format!("--hot-child {}:{}", c.parent, c.len),
        HotClause::SeatReplaced | HotClause::NewParent => format!(
            "--hot-child {}:{} --first-hot-child {}",
            c.new_parent, c.len, c.new_parent
        ),
    }
}

/// The clause's source line (spec §5d *Source lines*, L21514-21537).
pub fn source_line(c: &HotClauseIn) -> String {
    let p = c.parent;
    let path = &c.path;
    let fp = if c.parent_fills_seat {
        format!(", and `--hot-parent-fp <fp>`, seed {p}'s master fingerprint")
    } else {
        String::new()
    };
    match c.clause {
        HotClause::Kept => format!(
            "with seed {p} in `--seeds`, or with the new child's `--hot-record`, `--hot-key` (its records at the four account paths and at the new round's hot-seat path {path}) and `--hot-parent-passphrase yes|no`{fp}; give every card of another set that holds a child of {p} as `--sibling`: the new child must sit above that set's children too"
        ),
        HotClause::SeatReplaced => {
            let q = &c.new_parent;
            format!(
                "with seed {q} in `--seeds`, or with the new child's `--hot-record`, `--hot-key` (its records at the four account paths and at the new round's hot-seat path {path}), `--hot-parent-passphrase yes|no` and `--hot-parent-fp FP`, FP seed {q}'s master fingerprint"
            )
        }
        HotClause::NewParent => {
            let q = &c.new_parent;
            format!(
                "with seed {q} in `--seeds`, listed in your creator role, or with the new child's `--hot-record`, `--hot-key` (its records at the four account paths and at the new round's hot-seat path {path}) and `--hot-parent-passphrase yes|no`"
            )
        }
        HotClause::Room => format!(
            "with seed {p} in `--seeds`, or with that child's `--hot-record`, `--hot-key` (its records at the four account paths and at the new round's hot-seat path {path}) and `--hot-parent-passphrase yes|no`{fp}"
        ),
    }
}

/// AT80, the parent kept (spec §5d L20845-20848): `@<h>` in `--replace`
/// with no `--hot-child` or no source, `<P>` filling `@<p>`, kept.
pub fn at80_parent_kept(h: u8, c: &HotClauseIn) -> String {
    format!(
        "`--replace @{h}`: seat @{h} is the hot seat, and the successor takes the next hot child of seed {}: give `{}`, {}",
        c.parent,
        hot_flags(c),
        source_line(c)
    )
}

/// AT80, the parent replaced (spec §5d L20848-20852): `<P>` at `@<p>`
/// seed-replaced by `<P'>` in this run (`c` is H-S's).
pub fn at80_parent_replaced(h: u8, p_seat: u8, c: &HotClauseIn) -> String {
    format!(
        "`--replace @{h}`: seat @{h} is the hot seat, and its parent {} (seat @{p_seat}) is replaced on this card by {}, so the successor takes a first hot child of {}: give `{}`, {}",
        c.parent,
        c.new_parent,
        c.new_parent,
        hot_flags(c),
        source_line(c)
    )
}

/// AT80, seatless (spec §5d L20852-20861): the hot parent fills no seat
/// and `--hot-child` is absent or names `<P>`. `hk` is H-K's input (no
/// `--hot-parent-fp` ending: `<P>` fills no seat), `hn` H-N's with
/// `new_parent` "LETTER"; `free_list` is AT16's list form, printed on its
/// own line after the text (the caller passes it filled). When no letter
/// is fresh the caller refuses with AT17's first sentence for the hot
/// seat's new child instead (J1 plan Q6 = C).
pub fn at80_seatless(h: u8, hk: &HotClauseIn, hn: &HotClauseIn, free_list: &str) -> String {
    let p = hk.parent;
    format!(
        "`--replace @{h}`: seat @{h} is the hot seat, and its parent {p} fills no seat of this card. If only the hot device was taken, give `{}`, {}. If seed {p} may have been taken, never take another child of it: make a new parent seed at a free letter (below), list it in your creator role, and give `{}`, LETTER its letter, {}\n{free_list}",
        hot_flags(hk),
        source_line(hk),
        hot_flags(hn),
        source_line(hn)
    )
}

/// AT80, seatless with a fresh `<P'>` (spec §5d L20861-20865):
/// `--hot-child` names a fresh letter `<P'>` and the run has no source
/// (`c` is H-N's).
pub fn at80_seatless_fresh(h: u8, c: &HotClauseIn) -> String {
    format!(
        "`--replace @{h}`: seat @{h} is the hot seat, and its parent {}, which fills no seat of this card, is replaced by {}, so the successor takes a first hot child of {}: give `{}`, {}",
        c.parent,
        c.new_parent,
        c.new_parent,
        hot_flags(c),
        source_line(c)
    )
}

/// AT81 (spec §5d L20871-20876): a room successor keeping `@<h>`, whose
/// shapes use it, with no `--hot-child` (`c` is H-R's; `j` the entry's
/// index).
pub fn at81(h: u8, j: u32, c: &HotClauseIn) -> String {
    format!(
        "seat @{h} is the hot seat: a room successor gives it a new round of the same child, {}/{}/{j}: give `{}`, {}; to give the hot seat a new child instead, add `--replace @{h}`",
        c.parent,
        c.len,
        hot_flags(c),
        source_line(c)
    )
}

/// AT82's \<reason\> (spec §5d L20880-20886).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum At82Reason {
    /// `--replace @<h>`, `@<p>` kept: "a child of \<P\>, its parent, which
    /// seat @\<p\> keeps".
    ParentKept {
        /// `<P>`.
        parent: char,
        /// `@<p>`.
        p_seat: u8,
    },
    /// `--replace @<h>`, `@<p>` seed-replaced: "a child of \<P'\>, which
    /// replaces its parent \<P\> at seat @\<p\>".
    ParentReplaced {
        /// `<P'>`.
        new_parent: char,
        /// `<P>`.
        parent: char,
        /// `@<p>`.
        p_seat: u8,
    },
    /// A room successor: "the same child \<P\>/\<len'\>/\<j\>, as the card it
    /// supersedes names it".
    SameChild {
        /// `<P>`.
        parent: char,
        /// The entry's length.
        len: u32,
        /// `<j>`.
        index: u32,
    },
}

/// AT82 (spec §5d L20877-20886): "`--hot-child <X>:<len>`: seat @\<h\>'s hot
/// child on this card is \<reason\>: give `--hot-child <Y>:<len'>`", \<X\> and
/// \<len\> as given, \<Y\> the letter \<reason\> names, \<len'\> the given length
/// in the first two forms and the entry's in the third.
pub fn at82(x: char, given_len: u32, h: u8, reason: &At82Reason) -> String {
    let (text, y, len2) = match reason {
        At82Reason::ParentKept { parent, p_seat } => (
            format!("a child of {parent}, its parent, which seat @{p_seat} keeps"),
            *parent,
            given_len,
        ),
        At82Reason::ParentReplaced {
            new_parent,
            parent,
            p_seat,
        } => (
            format!(
                "a child of {new_parent}, which replaces its parent {parent} at seat @{p_seat}"
            ),
            *new_parent,
            given_len,
        ),
        At82Reason::SameChild { parent, len, index } => (
            format!("the same child {parent}/{len}/{index}, as the card it supersedes names it"),
            *parent,
            *len,
        ),
    };
    format!(
        "`--hot-child {x}:{given_len}`: seat @{h}'s hot child on this card is {text}: give `--hot-child {y}:{len2}`"
    )
}

/// AT83 (spec §5d L20887-20892): `--replace @<p>` gives `@<p>` a new seed
/// while `@<h>` is not in `--replace` (`c` is H-S's, `new_parent` the new
/// seed's letter).
pub fn at83(p_seat: u8, h: u8, c: &HotClauseIn) -> String {
    format!(
        "`--replace @{p_seat}` gives seat @{p_seat} a new seed, and seed {} at @{p_seat} is the hot seat's parent: seat @{h}'s child is a child of {} too, and a successor never keeps it. Add `--replace @{h}` and `{}`, {} the new seed's letter, {}",
        c.parent,
        c.parent,
        hot_flags(c),
        c.new_parent,
        source_line(c)
    )
}

/// AT84 (spec §5d L20893-20898; J1 plan Q14): a carry-over successor
/// keeping `@<h>`, given `--hot-child`; `p` the hot entry's parent letter.
pub fn at84(h: u8, p: char) -> String {
    format!(
        "`--hot-child`: this successor keeps seat @{h}'s hot child and its key, as it keeps every seat not in `--replace`: add `--replace @{h}` for a new child, with no `--keys` value at @{h} (always, when the hot device was lost or stolen), giving every card of another set that holds a child of {p} as `--sibling`: the new child must sit above that set's children too; or drop `--hot-child`; or `--room 16 --shapes <file>` for a room successor (<file> every shape you keep, in card seats, keys at the new round's paths), which derives the same child at a new round"
    )
}

/// AT85's \<input\> (spec §5d L20908-20909).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum At85Input {
    /// "`--retire-child <P>/<len'>/<i>`" (the value as the child it names).
    RetireChild(String),
    /// "set \<id\>, given with `--compromised`".
    Compromised(String),
}

impl At85Input {
    /// The input as AT85 prints it.
    pub fn text(&self) -> String {
        match self {
            At85Input::RetireChild(c) => format!("`--retire-child {c}`"),
            At85Input::Compromised(id) => format!("set {id}, given with `--compromised`"),
        }
    }
}

/// AT85, the predecessor's own child retired (spec §5d L20901-20908; J1
/// plan Q14): `p` is `<P>`, `child` "\<P\>/\<len\>/\<j\>".
pub fn at85_own(h: u8, p: char, child: &str, input: &At85Input) -> String {
    format!(
        "seat @{h}'s hot child {child} is retired by {}: a room successor keeps the same child, and a retired child goes on no card: add `--replace @{h}` for a new child, and give every card of another set that holds a child of {p} as `--sibling`: the new child must sit above that set's children too",
        input.text()
    )
}

/// AT85, another retired child at or above `<j>` (spec §5d L20908-20915;
/// J1 plan Q14): `p` is `<P>`, `child` "\<P\>/\<len\>/\<j\>", `retired`
/// "\<P\>/\<len'\>/\<i\>".
pub fn at85_below(h: u8, p: char, child: &str, retired: &str, input: &At85Input) -> String {
    format!(
        "seat @{h}'s hot child {child} is at or below child {retired}, retired by {}: if this hot device was ever lost or stolen, this is the thief's key, and a room successor keeps the same child: add `--replace @{h}` for a new child, and give every card of another set that holds a child of {p} as `--sibling`: the new child must sit above that set's children too",
        input.text()
    )
}

/// A room successor's kept hot child that the card it replaces cannot
/// confirm (J1 plan Q8 = A; owner ruling 2026-10-15: its remedy runs as
/// printed): `h` the hot seat, `p` `<P>`, `child` "\<P\>/\<len\>/\<j\>", `id`
/// the predecessor's set id.
pub fn kept_child_unconfirmed(h: u8, p: char, child: &str, id: &str) -> String {
    format!(
        "seat @{h}'s hot child {child} cannot be confirmed as seed {p}'s: set {id}, the card this successor replaces, has no fingerprint or key at seat @{h} or at a seat of letter {p} that seed {p} or the child matches, so a room successor cannot keep that child: add `--replace @{h}` for a new child, and give every card of another set that holds a child of {p} as `--sibling`: the new child must sit above that set's children too"
    )
}

/// The `--hot-record` form of [`kept_child_unconfirmed`] (J1 plan Q17 = C;
/// owner ruling 2026-10-15: the remedy runs as printed): the card a room
/// successor replaces has no real fingerprint and no key at its hot seat,
/// so no record can confirm its child: `h` the hot seat, `p` `<P>`,
/// `child` "\<P\>/\<len\>/\<j\>", `id` the predecessor's set id.
pub fn kept_child_record_unconfirmed(h: u8, p: char, child: &str, id: &str) -> String {
    format!(
        "seat @{h}'s hot child {child} cannot be confirmed from its record: set {id}, the card this successor replaces, has no fingerprint or key at seat @{h}, so a room successor cannot keep that child from `--hot-record`: add `--replace @{h}` for a new child, drop `--hot-record`, `--hot-key`, `--hot-parent-passphrase` and `--hot-parent-fp`, give seed {p} in `--seeds`, and give every card of another set that holds a child of {p} as `--sibling`: the new child must sit above that set's children too"
    )
}

/// The kept-hot-child warning (spec §5d L20807-20817), without "warning: ":
/// `child` "\<P\>/\<len\>/\<j\>", `r` the computed round, `d` the predecessor's
/// digest, `id` its set id.
pub fn kept_hot_child_warning(h: u8, child: &str, r: u32, d: &str, id: &str) -> String {
    format!(
        "seat @{h} keeps hot child {child} at round {r}, as card {d} names it: if the hot device, or a device or backup synced with it, was ever lost or stolen, this is the thief's key: rerun with `--retire-child {child}` (or `--compromised {id}`), which then names the way to a new child"
    )
}

/// AT77's hot form, a new child of the same parent (spec §5d L20830-20832):
/// `new` "\<len\>/\<k\>", `old` "\<len'\>/\<j\>", letters one capital each.
pub fn at77_hot_same_parent(
    h: u8,
    new: &str,
    p: char,
    x_new: char,
    old: &str,
    x_old: char,
    r: u32,
) -> String {
    format!(
        "seat @{h} (hot): child {new} of {p} (letter {x_new}) replaces child {old} of {p} (letter {x_old}), round {r}: a new child of the same parent"
    )
}

/// AT77's hot form, the parent replaced (spec §5d L20832-20836): ends "a
/// child of seat @\<p\>'s new seed", or, `p_seat` `None` (a parent that
/// fills no seat), "a child of the new parent seed".
#[allow(clippy::too_many_arguments)]
pub fn at77_hot_new_parent(
    h: u8,
    new: &str,
    p_new: char,
    x_new: char,
    old: &str,
    p: char,
    x_old: char,
    r: u32,
    p_seat: Option<u8>,
) -> String {
    let tail = match p_seat {
        Some(s) => format!("a child of seat @{s}'s new seed"),
        None => "a child of the new parent seed".to_owned(),
    };
    format!(
        "seat @{h} (hot): child {new} of {p_new} (letter {x_new}) replaces child {old} of {p} (letter {x_old}), round {r}: {tail}"
    )
}

/// AT77's hot form, kept by a room successor (spec §5d L20836-20838):
/// `child` "\<len\>/\<j\>".
pub fn at77_hot_kept(h: u8, child: &str, p: char, x: char, r: u32) -> String {
    format!(
        "seat @{h} (hot): child {child} of {p} (letter {x}) kept, round {r}: a new key from the same child"
    )
}
````

#### Edit R43: `crates/mr-codec/src/chain_text.rs` (append)

(steps 7 and 8)

````rust

// ---- Section V and X texts (spec §5d at plan/fold-j1; line numbers are
// the spec's on branch plan/fold-j1). Every `<x>` is a parameter; digests
// and set ids are passed as their 16 lower-case hex digits; a `<list>` is
// passed already joined by `crate::seeds::and_list`.

/// AT3 (spec §5d *The `--kits-updated` gate*, L21280-21289), `<d>` the
/// positional card's digest. Refusal, exit 1 (the CLI adds "mr: ").
pub fn at3_gate(d: &str) -> String {
    format!(
        "every kit must hold the card with digest {d} before an address is taken from it: an heir whose kit lacks it never finds these funds. Give `--kits-updated {d}` only after every holder has told you that `mr verify --digest {d}` passed at their kit; mailing the card is not enough. To register this card on a signer to sign, run `mr member` with `--for-spend --as policy` instead: it needs no `--kits-updated`. To watch this card's funds, import the descriptors `mr export` prints, given every card of this set with `--card`: your node hands out no address from them, so that needs no `--kits-updated`"
    )
}

/// `--kits-updated`'s value refusal (spec §5d, L21291-21293): a usage
/// error, exit 2, as the value parser's reason.
pub const KITS_UPDATED_USAGE: &str = "`--kits-updated` takes the card's digest: 16 hex digits";

/// AT6, the hand-out form (spec §5d *Hand-out on a retired card*,
/// L21013-21015): `<d>` the positional (retired) card's digest, `<d'>` the
/// live base card's.
pub fn at6_handout(d: &str, live: &str) -> String {
    format!(
        "card {d} is retired: successor {live} replaces it; take addresses from the successor (`--kits-updated {live}`)"
    )
}

/// `current`'s later-card line (spec §5d, L21380-21383), on stderr after
/// AT1 or AT2, `<d>` the card's digest.
pub fn current_later_card(d: &str) -> String {
    format!(
        "this card is a later card: `mr address` and `mr member` take addresses from it only with `--kits-updated {d}`, once every holder has told you that `mr verify --digest {d}` passed at their kit"
    )
}

/// `decode`'s link line of a successor (spec §5d *`decode` of a later
/// card*, L20987-20990).
pub fn decode_link_successor(pred_digest: &str, pred_set_id: &str) -> String {
    format!("successor of card {pred_digest} (set {pred_set_id})")
}

/// `decode`'s link line of an addendum (spec §5d, L20990-20992):
/// `new_seats` the new seats' numbers (empty: "none").
pub fn decode_link_addendum(
    parent_set_id: &str,
    sigma_base: u16,
    sigma_last: u16,
    new_seats: &[u8],
) -> String {
    let list = if new_seats.is_empty() {
        "none".to_owned()
    } else {
        let v: Vec<String> = new_seats.iter().map(|i| format!("@{i}")).collect();
        crate::seeds::and_list(&v)
    };
    format!(
        "addendum of set {parent_set_id}: chain slots {sigma_base} … {sigma_last}, new seats {list}"
    )
}

/// "in shape \<k\>" or "in shapes \<list\>" (spec §5d AT11 and AT12: "("in
/// shape \<k\>" when one does, as AT11's forms read)"); `shapes` ascending,
/// never empty.
fn in_shapes(shapes: &[usize]) -> String {
    match shapes {
        [one] => format!("in shape {one}"),
        _ => format!("in shapes {}", crate::seeds::and_list(shapes)),
    }
}

/// AT11 (spec §5d *Verify's seat-and-shape lines*, L21181-21189):
/// `shapes` the positional card's shapes that use seat @\<i\>, ascending;
/// empty on an addendum's unused parent seat ("sits in no shape of this
/// card").
pub fn at11(i: u8, letter: char, shapes: &[usize]) -> String {
    if shapes.is_empty() {
        format!("seat @{i} (letter {letter}): sits in no shape of this card")
    } else {
        let tail = in_shapes(shapes);
        format!("seat @{i} (letter {letter}): sits {tail}")
    }
}

/// AT12's link line of a successor (spec §5d, L21194-21195): `newer` the
/// successor's digest, `older` the card it names.
pub fn at12_link_successor(newer: &str, older: &str) -> String {
    format!("card {newer} is the successor of card {older}: it belongs to your set")
}

/// AT12's link line of an addendum (spec §5d, L21195-21199): `older` the
/// card it names (through a successor's `pred_set_id`: that successor's
/// `pred_digest`).
pub fn at12_link_addendum(newer: &str, older: &str) -> String {
    format!("card {newer} is an addendum of card {older}: it belongs to your set")
}

/// AT12's "still live" seat line (spec §5d, L21210-21215): `shapes` the
/// live card's shapes that use the seat, ascending, never empty.
pub fn at12_still_live(i: u8, letter: char, live: &str, shapes: &[usize]) -> String {
    format!(
        "seat @{i} (letter {letter}): still live on card {live}, {}",
        in_shapes(shapes)
    )
}

/// AT12's "replaced" seat line (spec §5d, L21216-21221): `live` the live
/// base card's digest, `old` the retired card's, `letter` the seat's letter
/// on the retired card.
pub fn at12_replaced(i: u8, letter: char, live: &str, old: &str) -> String {
    format!(
        "seat @{i} (letter {letter}): replaced on card {live}; your seed still spends card {old}'s funds until they are swept: keep it"
    )
}

/// AT13 (spec §5d *`export` on a chain*, L21257-21260), on stdout once.
pub const AT13: &str = "if a scan below finds nothing in a shape: the shape may have been moved to a newer card that still uses your seed. Do not destroy any seed or plate because a balance is zero; ask the card's creator or check the journal";

/// AT75 (spec §5d, L21262-21266), on stdout right after AT13.
pub const AT75: &str = "the descriptors below are imported inactive (\"active\": false): your node watches them and hands out no address from them. Take addresses only with `mr address`, which on an addendum or a successor needs `--kits-updated` and that card's digest";

/// `export`'s live line (spec §5d, L21248-21249).
pub fn export_live(d: &str, set_id: &str) -> String {
    format!("live card: {d} (set {set_id})")
}

/// `export`'s retired line (spec §5d, L21249-21250; forked chain, J1 Q7,
/// L21008-21010): `replaced_by` every live base card that descends from it
/// by successor links (its chain's live base card on a chain that is not
/// forked), in the order given, joined by `and_list`.
pub fn export_retired(d: &str, set_id: &str, replaced_by: &[String]) -> String {
    format!(
        "retired card: {d} (set {set_id}), replaced by {}",
        crate::seeds::and_list(replaced_by)
    )
}

/// `export`'s carried-shape line (spec §5d, L21252-21254): shape `k`
/// (display id `id`) of successor `d` is shape `j` of chain card `older`.
pub fn export_carried(k: usize, id: &str, d: &str, j: usize, older: &str) -> String {
    format!(
        "carried shape: shape {k} (id {id}) of card {d} is shape {j} of card {older}: the same addresses, scanned on both cards"
    )
}

/// The per-seat report's line for an addendum's unused parent seat (spec
/// §5d *Its unused parent seats need no key*, L20458-20460).
pub fn unused_parent_seat(i: u8) -> String {
    format!(
        "seat @{i}: in no shape of this card, which needs no key there; check this seat's seed or plate with a card that uses it"
    )
}

/// The warning for a `--seat-check` value naming an addendum's unused
/// parent seat (spec §5d, L20472-20476), `<p>` the value's position as in
/// the warning for a value naming no card given.
pub fn seat_check_unused_seat(p: usize, i: u8) -> String {
    format!(
        "`--seat-check` value {p} names seat @{i}, which no shape of this card uses, so it checks nothing"
    )
}
````

#### Edit R44: `crates/mr-codec/src/chain_text.rs` (append)

(steps 9 and 10)

````rust

use crate::Network;

/// **AT53** (spec §5d *Kit notes and pages*, L21616-21638 on branch
/// `plan/fold-j1`; the AT53 gloss as decided by the J1 plan, FOLLOWUPS
/// `mr-fold-j1-r6-at53-hot-record`): one kit note. `helper`: a helper's
/// kit, which holds no seed, without `--seeds THEIR_SEEDS` and its
/// "THEIR_SEEDS your seeds, …," clause (spec L21644-21646). THEIR_SEEDS is
/// printed double-quoted, `--seeds "THEIR_SEEDS"`: spec §7 *Input and
/// output* (L26104-26111, E53 M-k: "this spec's command texts that show a
/// bare `--seeds` placeholder for seed words are printed so"), as AT4's and
/// AT5's `--seeds "KIT_SEEDS"` are; the row
/// `jf3_mk_printed_seed_placeholders_are_quoted` pins it in `create`. The line
/// form "seat @\<i\> (letter \<L\>): origin path" is printed as it stands
/// (it names a kit-sheet line, as `error::rehearsal_ref_loose_no_fp`'s
/// "(this kit's 'seat @\<i\> (letter \<L\>): origin path' line)" does).
pub fn at53(network: Network, helper: bool) -> String {
    let (seeds_flag, seeds_gloss) = if helper {
        ("", "")
    } else {
        (
            " --seeds \"THEIR_SEEDS\"",
            "THEIR_SEEDS your seeds, each its words or its ms1 plate in one quoted value: those this kit holds and any new seed of yours, or hot child's ms1 plate, that came with the new card, ",
        )
    };
    format!(
        "When a newer card for this set reaches you: 1. Run `mr verify NEW_CARD --card MR1_CARD --network {network}{seeds_flag} --keys THEIR_KIT_MK1_PLATES THEIR_KIT_SEAT_CHECKS`, with every card in this kit as `--card` (one `--card MR1_CARD` each, MR1_CARD one quoted value each, a chunked card's strings together), {seeds_gloss}THEIR_KIT_MK1_PLATES this kit's mk1 plates and those that came with the new card (one quoted value each), and, where the kit sheet that came with the new card gives this kit no `--seat-check` value, the `[fingerprint/path]xpub` record of each of your seats that a shape of the new card uses, at that seat's path on the new card (the \"seat @<i> (letter <L>): origin path\" line of that kit sheet): your signer's for a seat your seed fills, and the hot device's for the hot seat (one quoted value each), leaving `--keys` out when there is none, and THEIR_KIT_SEAT_CHECKS the `--seat-check` arguments this kit's notes give and those the kit sheet that came with the new card gives, each with its flag: it must say the new card belongs to your set, and whether your seat is still live on it. 2. Put it in this kit, and keep this card too: late deposits can still arrive on it. 3. Tell the sender it is in your kit"
    )
}

/// **AT54** (spec §5d *Kit notes and pages*, L21638-21642).
pub const AT54: &str = "If a shape shows no funds: it may have been moved to a newer card that still uses your seed. Do not destroy any seed or plate because a balance is zero; ask the card's creator or check the journal";

/// An addendum's kit check line (spec §5d *Kit notes and pages*,
/// L21659-21677; Build impact (35)): today's §5c check line naming the
/// parent and every other card of the set in the kit. `record`: the
/// `"THEIR_DEVICE_RECORD" ` and `, THEIR_DEVICE_RECORD your signer's
/// record` parts, printed where today's rule prints them
/// (`kits::kit_gives_values` false).
pub fn addendum_check_line(network: Network, record: bool) -> String {
    let (rec_arg, rec_gloss) = if record {
        (
            "\"THEIR_DEVICE_RECORD\" ",
            ", THEIR_DEVICE_RECORD your signer's record",
        )
    } else {
        ("", "")
    };
    format!(
        "your check: `mr verify MR1_CARD --card CHAIN_CARD --network {network} --seeds \"THEIR_OWN_SEED\" --keys THEIR_KIT_MK1_PLATES {rec_arg}THEIR_KIT_SEAT_CHECKS`, with every other card of this set in this kit as `--card` (one `--card CHAIN_CARD` each), MR1_CARD being this card's strings, CHAIN_CARD another card's strings (one quoted value each; a chunked card's strings together), THEIR_OWN_SEED your seed's words or its ms1 plate, THEIR_KIT_MK1_PLATES this kit's mk1 plates (one quoted value each){rec_gloss} and THEIR_KIT_SEAT_CHECKS the `--seat-check` arguments this kit's notes give, each with its flag"
    )
}

/// **AT19**, `--room`'s help on `create` and `upgrade`, both forms of help
/// (spec §7 `create`, L26435-26448), its `\"` read as `"`.
pub const ROOM_HELP: &str = "The slots kept for later shapes (create's default 16, upgrade's 0). Above 0, every kit keeps every later card of this set, and `mr` prints \"this set may have addenda\" wherever the card is read. At 0 no addendum can be made: any later shape or seat needs a full move (a room successor; never a new first card from these seeds at round 0, which repeats this set's keys). Keep the default unless you have a reason to change it, such as: on `create`, 0 when no later shape or person will ever be added to this set (no \"may have addenda\" line, no later cards to keep); more than 16 when you expect later shapes to need more (a shape takes up to 32 slots, a card at most 256 in all, its own shapes' slots included, and a chain at most 8 shapes); on `upgrade`, more than 0 when you may add a shape or person later (refused unless the md1 card uses the Refugium path convention)";

/// `create`'s slot-table line (spec §5a, L13327-13330), in place of the
/// line before fold J.
pub const SLOT_TABLE_LINE: &str = "the slot table can never change for this set: a new slot needs a new shape, on an addendum card while the set has room, or a room successor or a new set on new origin paths (new mk1 plates and a new card, §4, §5d)";

/// One line of `mr procedure`'s list (spec §5d *Kit notes and pages*,
/// L21679-21681): "\<name\>: \<title\>".
pub fn procedure_list_line(name: &str, title: &str) -> String {
    format!("{name}: {title}")
}

/// `mr procedure`'s unknown-name refusal, usage, exit 2 (spec §5d,
/// L21689-21691).
pub fn unknown_procedure(name: &str) -> String {
    format!("no procedure page is named \"{name}\": run `mr procedure` for the list")
}

/// The re-mint note's keys clause on a later card (J1 plan Q4), after
/// "set id S"; `sheet` is `kits::remint_sheet_keys(..)`'s clause or "".
pub fn remint_later_keys(sheet: &str) -> String {
    format!(
        "the card does not record its inputs, so keep with this kit the cards it was made from (below), the key of every cold seat its shapes use (`--keys`: its mk1 plate where one was minted, else its key record; a seed never supplies a cold seat's key, and the hot seat's comes from the hot child; a seat whose declared fingerprint came from its seed, §2, by its mk1 plate minted with that fingerprint, else by its record with that seed given in `--seeds` from the kit that holds it, never stored with this one{sheet}) and these: "
    )
}

/// The re-mint note's item for the seats whose letter a later card's run
/// read (J1 plan Q4): `seats` ascending, non-empty.
pub fn remint_letter_seats(seats: &[u8]) -> String {
    let at: Vec<String> = seats.iter().map(|i| format!("@{i}")).collect();
    let (what, them) = if seats.len() == 1 {
        (format!("the letter of seat {}", at[0]), "its seed")
    } else {
        (
            format!("the letters of seats {}", crate::seeds::and_list(&at)),
            "each seat's seed",
        )
    };
    format!("{what} (`--word1 @<i>=` with word 1 of {them}, or that seed in `--seeds`)")
}
````

### 8.4 Step 1's edits from steps 9 and 10 (letter E)

#### Edit E111: `design/TRACE_mr_v0_1.md` (replace)

````text
| §5d | L20224 | "carry it as their own line (AT1 or AT2, as the card is)" | N's kits: each kit's notes hold AT1 (16 slots, <idN>), AT53 with <net> testnet, and AT54, in that order; A's kits: AT2 | O | FJ1 | fj1_kit_room_line_at53_at54 | |
````

````text
| §5d | L20224 | "carry it as their own line (AT1 or AT2, as the card is)" | N's kits: Alice's and Carol's notes each hold AT1 (16 slots, <idN>), AT53 with <net> testnet, and AT54, in that order; Bob's (heir:C, sealed by default) hold AT1 and AT54, in that order, and no AT53; A's kits: AT2; (J1 plan Q4) Alice's A notes hold a line containing "`--addendum-to` with card <dN>, whose strings this kit keeps", "`--no-other-addenda`" and "the letter of seat @3 (`--word1 @<i>=` with word 1 of its seed, or that seed in `--seeds`)", and no note contains "`--seat-map", "`--horizon" or "no `--horizon`"; no note begins "seat @1 (" or "seat @2 (" but the two lines "seat @1 (letter C): origin path m/270028'/1'/1'" and "seat @2 (letter F): origin path m/270028'/1'/2'" (A's unused parent seats get no re-mint key-source line); Alice's S notes hold a line containing "`--supersedes` with card <dN>, whose strings this kit keeps", "`--replace @2`" and "the letter of seat @2 (", and no note contains "`--seat-map", "`--preset", "`--delta-blocks" or "a card of slot 0 alone"; Alice's R notes hold a line containing "`--room 16`" and "no `--horizon` (the horizon of card <dN>)"; A's command run twice gives the same strings | O | FJ1 | fj1_kit_room_line_at53_at54 | |
````

#### Edit E112: `design/TRACE_mr_v0_1.md` (insert-after)

````text
| O | FJ1 | fj1_kit_at53_record_where_sheet_gives_no_value | |
````

````text
| §5d | L21646 | "its THEIR_KIT_SEAT_CHECKS takes the values the new card's kit sheet gives beside this kit's" | (run what you print; the X-2 ratify O-4, FOLLOWUPS `mr-fold-j1-build` X2R O-4) AXP: AX's command with `--addendum-to NP` in place of `--addendum-to N` (no Fingerprints TLV, as NP has none; its shape uses seat @2, letter F, and seat @1, letter C). Carol's AT53 run at her NP kit when AXP reaches her, filled in (NEW_CARD AXP; MR1_CARD NP, her kit's one card; THEIR_SEEDS F's words; THEIR_KIT_MK1_PLATES B's @0 and C's @1 plates of NP, from her NP kit, and no record, since AXP's kit sheet gives her kit a `--seat-check` value; THEIR_KIT_SEAT_CHECKS the values her NP notes give and the value AXP's kit sheet gives her kit, each with its flag): `mr verify <AXP's strings> --card <NP's strings> --network testnet --seeds "<F words>" --keys <B's @0 and C's @1 plates of NP> <her NP values> <her AXP value>`: exit 0, stderr holds no "is not confirmed"; the same with her AXP value left out: exit 1, stderr holds "seat @2 is not confirmed" (F fills AXP's @2 by letter and nothing on AXP confirms it: her NP values are checked at NP alone, *`--seat-check` in a chain run*) | O | FJ1 | fj1_kit_at53_sheet_values_confirm_without_fingerprints | |
````

#### Edit E101: `crates/mr-cli/tests/m15_offline.rs` (replace)

````rust
use std::process::Output;

/// A fixed signet tip (height, median time past) near the node's at writing.
const TIP: (u32, u32) = (324_700, 1_790_985_704);

/// The partition: (word, its index in the English list, seed letter).
const PARTITION: [(&str, u16, u8); 7] = [
    ("bacon", 138, b'B'),
    ("flag", 705, b'F'),
    ("gas", 768, b'G'),
````

````rust
use std::process::Output;

/// A fixed signet tip (height, median time past) near the node's at writing.
pub(crate) const TIP: (u32, u32) = (324_700, 1_790_985_704);

/// The partition: (word, its index in the English list, seed letter).
pub(crate) const PARTITION: [(&str, u16, u8); 7] = [
    ("bacon", 138, b'B'),
    ("flag", 705, b'F'),
    ("gas", 768, b'G'),
````

#### Edit E102: `crates/mr-cli/tests/m15_offline.rs` (replace)

````rust

/// The 24-word phrase of one word repeated: its entropy is the word's 11-bit
/// index 24 times, cut to 256 bits (the last 8 bits are the checksum).
fn seed(word: &str) -> Seed {
    let (_, index, _) = *PARTITION.iter().find(|p| p.0 == word).expect("word");
    let mut bits: Vec<bool> = Vec::with_capacity(264);
    for _ in 0..24 {
````

````rust

/// The 24-word phrase of one word repeated: its entropy is the word's 11-bit
/// index 24 times, cut to 256 bits (the last 8 bits are the checksum).
pub(crate) fn seed(word: &str) -> Seed {
    let (_, index, _) = *PARTITION.iter().find(|p| p.0 == word).expect("word");
    let mut bits: Vec<bool> = Vec::with_capacity(264);
    for _ in 0..24 {
````

#### Edit E103: `crates/mr-cli/tests/m15_offline.rs` (replace)

````rust

/// Seat j's device record `[fp/Pr'/1'/j']tpub` (`h` for hardened, as
/// `run.sh` writes it from `hwi getxpub`), from `word`'s seed.
fn record(word: &str, j: u8) -> (Fingerprint, Xpub, String) {
    let s = seed(word);
    let x = s.xpub_at(&path(j), Network::Signet).expect("xpub");
    let fp = s.master_fingerprint();
````

````rust

/// Seat j's device record `[fp/Pr'/1'/j']tpub` (`h` for hardened, as
/// `run.sh` writes it from `hwi getxpub`), from `word`'s seed.
pub(crate) fn record(word: &str, j: u8) -> (Fingerprint, Xpub, String) {
    let s = seed(word);
    let x = s.xpub_at(&path(j), Network::Signet).expect("xpub");
    let fp = s.master_fingerprint();
````

#### Edit E104: `crates/mr-cli/tests/fj1_guard.rs` (append)

````rust
//! Fold J, slice J1: the guard rows (spec "Fold J, slice J1", Build impact
//! (18); TRACE `fj1_first_card_bytes_unchanged` and
//! `fj1_first_card_outputs_gain_only_j1_lines`), against the base outputs
//! `fj1_capture_base` wrote at the J1 build's RED commit
//! (`tests/fj1_base/`; plan `design/PLAN_build_fold-j1.md`, step 1).
//!
//! The guard cards: the eight cards of `m15_offline_presets_and_q13` (the
//! M15 `GOLDEN` rows' cards, made as that test makes them, keys given inline)
//! and fold I's journeys J1, J3 and J4 (root mode, testnet). Each card's
//! runs: `create`, `decode`, `verify --seeds`, `member --for-spend --as
//! policy --seeds` and `address --index 0 --seeds` at its `GOLDEN` member,
//! `current --lead 2y` and `export --seeds`.

use crate::m11_common::{err, mr, out, scratch};
use crate::m13a_common::{card_strings, run_with_stdin};
use crate::m15_offline as m15;
use crate::root_fixtures::{self as rf, Journey};
use mr_codec::Network;
use std::collections::BTreeMap;

/// The device name every guard `create` reads when it asks for one.
const DEV: &str = "Alice's phone\n";

/// `create`'s slot-table line before fold J (spec §5a).
const OLD_SLOT_LINE: &str = "the slot table can never change for this set: a new slot needs a new set on new origin paths (new mk1 plates and a new card, §4, §5)";

/// `create`'s slot-table line from fold J, slice J1 (spec §5a), copied from
/// the spec.
const NEW_SLOT_LINE: &str = "the slot table can never change for this set: a new slot needs a new shape, on an addendum card while the set has room, or a room successor or a new set on new origin paths (new mk1 plates and a new card, §4, §5d)";

/// One guard card.
struct GuardCard {
    name: String,
    network: &'static str,
    tip: Vec<String>,
    create: Vec<String>,
    stdin: String,
    seeds: Vec<String>,
    member: (u32, u32),
    hand: Vec<String>,
}

/// One run's exit code, stdout and stderr, each normalised by [`norm`].
#[derive(Debug, Clone, PartialEq, Eq)]
struct Run {
    code: i32,
    stdout: String,
    stderr: String,
}

impl Run {
    /// The base record of run `name`: an `export` run's stdout (hundreds
    /// of kilobytes of descriptors) as the SHA-256 of [`canon`] of its
    /// lines and their count, every other stream as its text.
    fn json(&self, name: &str) -> serde_json::Value {
        if name.ends_with("/export") {
            let lines: Vec<String> = self.stdout.lines().map(was).collect();
            serde_json::json!({
                "code": self.code,
                "stdout_sha256": sha(&canon(&lines)),
                "stdout_lines": lines.len(),
                "stderr": self.stderr,
            })
        } else {
            serde_json::json!({"code": self.code, "stdout": self.stdout, "stderr": self.stderr})
        }
    }
}

/// Lines joined by "\n" (no final "\n").
fn canon<S: AsRef<str>>(lines: &[S]) -> String {
    lines
        .iter()
        .map(AsRef::as_ref)
        .collect::<Vec<_>>()
        .join("\n")
}

/// SHA-256, hex.
fn sha(text: &str) -> String {
    use bitcoin::hashes::{Hash, sha256};
    sha256::Hash::hash(text.as_bytes()).to_string()
}

/// A base line as J1 prints it: the slot-table line J1 rewords (spec §5a)
/// in its J1 form.
fn was(line: &str) -> String {
    line.replace(OLD_SLOT_LINE, NEW_SLOT_LINE)
}

fn strs(v: &[&str]) -> Vec<String> {
    v.iter().map(|s| (*s).to_owned()).collect()
}

/// A path this machine's build chose, written as a placeholder.
fn norm(s: &str) -> String {
    s.replace(env!("CARGO_TARGET_TMPDIR"), "<TMP>")
        .replace(env!("CARGO_MANIFEST_DIR"), "<DIR>")
}

/// An M15 card as `m15_offline_presets_and_q13` makes it (signet, its tip),
/// its keys given inline.
fn m15_card(
    name: &str,
    words: &[&str],
    template: &[&str],
    roles: &[&str],
    extra: &[String],
    member: (u32, u32),
    hand: &[&str],
) -> GuardCard {
    let tip = vec![
        "--height".to_owned(),
        m15::TIP.0.to_string(),
        "--time".to_owned(),
        m15::TIP.1.to_string(),
    ];
    let letters: Vec<String> = words
        .iter()
        .map(|w| char::from(m15::PARTITION.iter().find(|p| p.0 == *w).expect("word").2).to_string())
        .collect();
    let mut a = vec!["create".to_owned(), "--network".into(), "signet".into()];
    a.extend(strs(template));
    a.push("--keys".into());
    a.extend(
        words
            .iter()
            .enumerate()
            .map(|(j, w)| m15::record(w, j as u8).2),
    );
    a.push("--no-other-cards-on-these-paths".into());
    for r in roles {
        a.extend(strs(&["--role", r]));
    }
    a.extend(strs(&["--seat-map", &letters.join(",")]));
    a.extend(extra.iter().cloned());
    a.extend(tip.iter().cloned());
    let mut seeds: Vec<String> = Vec::new();
    for w in words {
        let phrase = m15::seed(w).words_text().to_string();
        if !seeds.contains(&phrase) {
            seeds.push(phrase);
        }
    }
    GuardCard {
        name: name.into(),
        network: "signet",
        tip,
        create: a,
        stdin: DEV.into(),
        seeds,
        member,
        hand: strs(hand),
    }
}

/// A fold I journey in root mode on testnet: its keys from the roots'
/// children, every seat's seed (a root's child, else the owner's own seed,
/// as [`Journey::keys_for`] picks it; the hot seat none).
fn journey_card(name: &str, mut j: Journey) -> GuardCard {
    j.keys_from_children(Network::Testnet, "");
    let mut seeds = Vec::new();
    for (i, l) in j.seat_map.split(',').enumerate() {
        if l == "hot" {
            continue;
        }
        let letter = l.chars().next().expect("a letter");
        let seed = match j.roots.iter().find(|r| r.letters.contains(letter)) {
            Some(r) => rf::child_seed(r, letter, Network::Testnet, "", ""),
            None => rf::own_seed(letter, i, ""),
        };
        seeds.push(seed.words_text().to_string());
    }
    GuardCard {
        name: name.into(),
        network: "testnet",
        tip: rf::tip_args("testnet"),
        create: j.create_args("testnet", true),
        stdin: format!("{}{DEV}", j.stdin(&[""])),
        seeds,
        member: (0, 0),
        hand: Vec::new(),
    }
}

/// The eleven guard cards, in this order.
fn guard_cards() -> Vec<GuardCard> {
    let classic = strs(&["--preset", "classic"]);
    let pruned = scratch("fj1-guard-pruned.txt", "keep off\n");
    let addwait = scratch("fj1-guard-addwait.txt", "add-wait:3 keep\n");
    let heir_tmpl = format!(
        "wsh(or_d(pk(@0),and_v(v:pkh(@1),after({}))))",
        m15::TIP.0 + 20
    );
    let bz = ["bacon", "zebra"];
    let oh = ["--template-preset", "owner-heir"];
    let p35_roles = [
        "owner=creator:B,F,G",
        "cosigner4=cosigner:M",
        "cosigner5=cosigner:N",
        "heir1=heir:O",
        "heir2=heir:P",
    ];
    vec![
        m15_card("oh", &bz, &oh, &m15::OWNER_HEIR, &classic, (0, 0), &[]),
        m15_card(
            "tr",
            &bz,
            &["--template-preset", "owner-heir-tr"],
            &m15::OWNER_HEIR,
            &classic,
            (0, 0),
            &[],
        ),
        m15_card(
            "p23",
            &["bacon", "flag", "gas", "zebra"],
            &["--template-preset", "2of3-heir"],
            &["owner=creator:B,F,G", "heir=heir:P"],
            &classic,
            (0, 0),
            &[],
        ),
        m15_card(
            "p35",
            &["bacon", "flag", "gas", "slice", "summer", "they", "zebra"],
            &["--template-preset", "3of5-2heirs"],
            &p35_roles,
            &strs(&["--preset", "classic", "--reorder-slot"]),
            (0, 0),
            &[],
        ),
        m15_card(
            "pruned",
            &bz,
            &oh,
            &m15::OWNER_HEIR,
            &["--slots".to_owned(), pruned],
            (0, 1),
            &[],
        ),
        m15_card(
            "addwait",
            &bz,
            &oh,
            &m15::OWNER_HEIR,
            &["--slots".to_owned(), addwait, "--lockup-slot".to_owned()],
            (0, 1),
            &["--lockup-slot"],
        ),
        m15_card(
            "twoseat",
            &["bacon", "bacon", "gas", "zebra"],
            &["--template-preset", "2of3-heir"],
            &["owner=creator:B,G", "heir=heir:P"],
            &strs(&["--preset", "classic", "--same-seed"]),
            (0, 1),
            &[],
        ),
        m15_card(
            "heir",
            &bz,
            &[heir_tmpl.as_str()],
            &m15::OWNER_HEIR,
            &strs(&[
                "--preset",
                "none",
                "--delta-blocks",
                "16384",
                "--small-delta",
            ]),
            (0, 0),
            &["--accept-deadline"],
        ),
        journey_card("j1", rf::j1()),
        journey_card("j3", rf::j3()),
        journey_card("j4", rf::j4()),
    ]
}

fn run(args: &[String], stdin: Option<&str>) -> Run {
    let o = match stdin {
        Some(s) => run_with_stdin(args, s),
        None => mr(args),
    };
    Run {
        code: o.status.code().expect("an exit code"),
        stdout: norm(&out(&o)),
        stderr: norm(&err(&o)),
    }
}

/// Card `c`'s `create` run and the card's strings.
fn create_run(c: &GuardCard) -> (Run, Vec<String>) {
    let o = run_with_stdin(&c.create, &c.stdin);
    let strings = card_strings(&o);
    (
        Run {
            code: o.status.code().expect("an exit code"),
            stdout: norm(&out(&o)),
            stderr: norm(&err(&o)),
        },
        strings,
    )
}

/// Every run of card `c`, `("<card>/<verb>", run)`, `create` first.
fn card_runs(c: &GuardCard) -> Vec<(String, Run)> {
    let (create, strings) = create_run(c);
    let mut v = vec![(format!("{}/create", c.name), create)];
    let base = |verb: &str| {
        let mut a = vec![verb.to_owned()];
        a.extend(strings.iter().cloned());
        a.extend(["--network".to_owned(), c.network.to_owned()]);
        a
    };
    let (e, s) = (c.member.0.to_string(), c.member.1.to_string());
    let mut seeds = vec!["--seeds".to_owned()];
    seeds.extend(c.seeds.iter().cloned());
    let decode = base("decode");
    let mut verify = base("verify");
    verify.extend(seeds.iter().cloned());
    let mut member = base("member");
    member.extend(strs(&[
        "--epoch",
        &e,
        "--slot",
        &s,
        "--for-spend",
        "--as",
        "policy",
    ]));
    member.extend(seeds.iter().cloned());
    member.extend(c.hand.iter().cloned());
    member.extend(c.tip.iter().cloned());
    let mut address = base("address");
    address.extend(strs(&["--epoch", &e, "--slot", &s, "--index", "0"]));
    address.extend(seeds.iter().cloned());
    address.extend(c.hand.iter().cloned());
    address.extend(c.tip.iter().cloned());
    let mut current = base("current");
    current.extend(strs(&["--lead", "2y"]));
    current.extend(c.tip.iter().cloned());
    let mut export = base("export");
    export.extend(seeds.iter().cloned());
    export.extend(c.tip.iter().cloned());
    for (verb, a) in [
        ("decode", decode),
        ("verify", verify),
        ("member", member),
        ("address", address),
        ("current", current),
        ("export", export),
    ] {
        v.push((format!("{}/{verb}", c.name), run(&a, None)));
    }
    v
}

/// Every guard card's runs, the cards run in parallel.
fn all_runs() -> BTreeMap<String, Run> {
    let cards = guard_cards();
    std::thread::scope(|sc| {
        let hs: Vec<_> = cards.iter().map(|c| sc.spawn(|| card_runs(c))).collect();
        hs.into_iter()
            .flat_map(|h| h.join().expect("a guard card's runs"))
            .collect()
    })
}

/// Card `strings`' identity: strings, set id, digest, display ids.
fn identity(strings: &[String], network: &str) -> serde_json::Value {
    let net: Network = network.parse().expect("network");
    let c = mr_codec::chunked::decode_strings(strings, net).expect("the card decodes");
    let ids: Vec<String> = (0..c.shape_count())
        .map(|k| c.shape(k).expect("shape").display_hex())
        .collect();
    serde_json::json!({
        "strings": strings,
        "set_id": c.set_id().to_hex(),
        "digest": c.digest().to_hex(),
        "display_ids": ids,
    })
}

/// SHA-256 (hex) of the committed `fold_i_identity.json`.
fn fold_i_vectors_hash() -> String {
    use bitcoin::hashes::{Hash, sha256};
    let text = std::fs::read(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../mr-codec/tests/vectors/fold_i_identity.json"
    ))
    .expect("fold_i_identity.json");
    sha256::Hash::hash(&text).to_string()
}

fn base_dir() -> std::path::PathBuf {
    std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fj1_base")
}

fn read_json(name: &str) -> serde_json::Value {
    let t = std::fs::read_to_string(base_dir().join(name))
        .unwrap_or_else(|e| panic!("tests/fj1_base/{name}: {e} (step 1 captures it)"));
    serde_json::from_str(&t).expect("json")
}

/// Whether `line` is a line fold J, slice J1 adds to a first card's
/// output (Build impact (18)): AT1 or AT2, AT11, AT13, AT53 or AT54, after
/// any indent and any `shape <k>: ` prefix.
fn j1_line(line: &str) -> bool {
    let t = line.trim_start();
    let t = match t.strip_prefix("shape ") {
        Some(r) => match r.split_once(": ") {
            Some((k, rest)) if k.bytes().all(|b| b.is_ascii_digit()) => rest,
            _ => t,
        },
        None => t,
    };
    const STARTS: [&str; 5] = [
        "this set may have addenda: ",
        "this set may have more addenda: ",
        "if a scan below finds nothing in a shape: ",
        "When a newer card for this set reaches you: ",
        "If a shape shows no funds: ",
    ];
    if STARTS.iter().any(|s| t.starts_with(s)) {
        return true;
    }
    // AT11: "seat @<i> (letter <L>): sits in shape <k>", "… sits in shapes
    // <list>", "… sits in no shape of this card".
    let Some(rest) = t.strip_prefix("seat @") else {
        return false;
    };
    let Some((i, rest)) = rest.split_once(" (letter ") else {
        return false;
    };
    let Some((l, rest)) = rest.split_once("): sits in ") else {
        return false;
    };
    i.bytes().all(|b| b.is_ascii_digit())
        && l.len() == 1
        && l.bytes().all(|b| (b'A'..=b'P').contains(&b))
        && (rest.starts_with("shape ")
            || rest.starts_with("shapes ")
            || rest == "no shape of this card")
}

/// Captures the base outputs: run once, at step 1 of the J1 plan, with
/// `FJ1_CAPTURE=1`, before any GREEN step (the RED commit changes no
/// output).
#[test]
#[ignore = "capture only: step 1 of design/PLAN_build_fold-j1.md, FJ1_CAPTURE=1"]
fn fj1_capture_base() {
    assert_eq!(
        std::env::var("FJ1_CAPTURE").as_deref(),
        Ok("1"),
        "set FJ1_CAPTURE=1 to capture"
    );
    let runs = all_runs();
    let mut cards = serde_json::Map::new();
    for c in guard_cards() {
        let (_, strings) = create_run(&c);
        cards.insert(c.name.clone(), identity(&strings, c.network));
    }
    cards.insert(
        "fold_i_identity_sha256".into(),
        serde_json::Value::String(fold_i_vectors_hash()),
    );
    std::fs::create_dir_all(base_dir()).expect("tests/fj1_base");
    std::fs::write(
        base_dir().join("runs.json"),
        serde_json::to_string_pretty(&serde_json::Value::Object(
            runs.iter().map(|(k, r)| (k.clone(), r.json(k))).collect(),
        ))
        .expect("json")
            + "\n",
    )
    .expect("runs.json");
    std::fs::write(
        base_dir().join("cards.json"),
        serde_json::to_string_pretty(&cards).expect("json") + "\n",
    )
    .expect("cards.json");
}

#[test]
fn fj1_first_card_bytes_unchanged() {
    // Spec §3 *Shapes* (fold J, slice J1): a first card's bytes, set id,
    // digest and display ids are those it had before fold J. Each guard
    // card made at HEAD equals the base literals; fold I's identity vectors
    // are the committed file the codec row
    // `fi_card_identity_matches_independent_script` rebuilds with the
    // build, unchanged since the base.
    let base = read_json("cards.json");
    let cards = guard_cards();
    let got: Vec<(String, serde_json::Value)> = std::thread::scope(|sc| {
        let hs: Vec<_> = cards
            .iter()
            .map(|c| {
                sc.spawn(|| {
                    let (r, strings) = create_run(c);
                    assert_eq!(r.code, 0, "{}: create:\n{}", c.name, r.stderr);
                    (c.name.clone(), identity(&strings, c.network))
                })
            })
            .collect();
        hs.into_iter().map(|h| h.join().expect("a card")).collect()
    });
    assert_eq!(got.len(), 11, "the eleven guard cards");
    for (name, v) in got {
        assert_eq!(v, base[&name], "{name}: bytes, set id, digest, display ids");
    }
    assert_eq!(
        serde_json::Value::String(fold_i_vectors_hash()),
        base["fold_i_identity_sha256"],
        "fold_i_identity.json unchanged since the base"
    );
}

#[test]
fn fj1_first_card_outputs_gain_only_j1_lines() {
    // Build impact (18): every guard run's stdout and stderr equal the
    // base's but for the lines J1 adds (AT1 or AT2, AT11, AT13, AT53, AT54)
    // and the slot-table line §5a rewords; the exit code is the base's.
    let base = read_json("runs.json");
    let base = base.as_object().expect("runs.json");
    let head = all_runs();
    assert_eq!(
        head.keys().collect::<Vec<_>>(),
        base.keys().collect::<Vec<_>>(),
        "the same runs"
    );
    for (name, h) in &head {
        let b = &base[name];
        assert_eq!(
            i64::from(h.code),
            b["code"].as_i64().expect("code"),
            "{name}: exit code"
        );
        for (what, hs) in [("stdout", &h.stdout), ("stderr", &h.stderr)] {
            let kept: Vec<&str> = hs.lines().filter(|l| !j1_line(l)).collect();
            match b[what].as_str() {
                Some(bs) => {
                    let was: Vec<String> = bs.lines().map(was).collect();
                    assert_eq!(
                        kept,
                        was.iter().map(String::as_str).collect::<Vec<_>>(),
                        "{name}: {what} differs from the base by more than J1's lines"
                    );
                }
                None => {
                    assert_eq!(
                        kept.len() as u64,
                        b["stdout_lines"].as_u64().expect("stdout_lines"),
                        "{name}: {what}: line count without J1's lines"
                    );
                    assert_eq!(
                        sha(&canon(&kept)),
                        b["stdout_sha256"].as_str().expect("stdout_sha256"),
                        "{name}: {what} differs from the base by more than J1's lines"
                    );
                }
            }
        }
    }
    // Not vacuous: the J1 lines are there (a card with room 16).
    for (run, start) in [
        (
            "oh/decode",
            "this set may have addenda: 16 slots of room are free",
        ),
        ("oh/create", NEW_SLOT_LINE),
        (
            "oh/create",
            "    When a newer card for this set reaches you: ",
        ),
        ("oh/export", "if a scan below finds nothing in a shape: "),
        ("oh/verify", "seat @0 (letter B): sits in shape 0"),
    ] {
        let r = &head[run];
        assert!(
            r.stdout.lines().any(|l| l.starts_with(start)),
            "{run}: no line starting {start:?} in:\n{}",
            r.stdout
        );
    }
    assert!(
        head["oh/current"]
            .stderr
            .starts_with("this set may have addenda: 16 slots of room are free"),
        "oh/current: AT1 first on stderr:\n{}",
        head["oh/current"].stderr
    );
}
````

#### Edit E105: `crates/mr-cli/tests/fj1_proc.rs` (append)

````rust
//! Fold J, slice J1: `mr procedure`, `mr --help`'s fold J pages, `--room`'s
//! help and `create`'s slot-table line (spec §5d *Kit notes and pages*, §5a,
//! §7 `create`, §7 `mr procedure`; TRACE section "Fold J, slice J1"; plan
//! `design/PLAN_build_fold-j1.md`, step P). Every expected text is copied
//! from the spec, never taken from `mr_codec`.

use crate::m11_common::{code, err, mr, out};
use crate::root_fixtures::{own_seed, record, tip_args, write_shapes_file};
use mr_codec::Network;

/// `mr procedure`'s 17 lines (spec §5d: "If a seat's key is in doubt", the
/// thirteen §5c sections in their order, then the three fold J pages; each
/// name the title in lower case, every run of other characters one "-").
const LIST: [&str; 17] = [
    "if-a-seat-s-key-is-in-doubt: If a seat's key is in doubt",
    "the-offline-computer: The offline computer",
    "choosing-a-root-passphrase: Choosing a root passphrase",
    "the-first-sitting: The first sitting",
    "when-create-refuses-a-root: When create refuses a root",
    "when-a-day-0-check-fails: When a day-0 check fails",
    "where-each-item-is-stored: Where each item is stored",
    "restoring-from-the-root-plate: Restoring from the root plate",
    "re-minting-a-lost-card: Re-minting a lost card",
    "recovery-without-mr: Recovery without mr",
    "rehearsing-the-root: Rehearsing the root",
    "rehearsing-a-seed-s-passphrase: Rehearsing a seed's passphrase",
    "a-forgotten-passphrase: A forgotten passphrase",
    "an-heir-spending: An heir spending",
    "for-a-co-signer: For a co-signer",
    "for-an-heir: For an heir",
    "the-journal: The journal",
];

/// AT19, `--room`'s help (spec §7 `create`), its `\"` read as `"`.
const AT19: &str = "The slots kept for later shapes (create's default 16, upgrade's 0). Above 0, every kit keeps every later card of this set, and `mr` prints \"this set may have addenda\" wherever the card is read. At 0 no addendum can be made: any later shape or seat needs a full move (a room successor; never a new first card from these seeds at round 0, which repeats this set's keys). Keep the default unless you have a reason to change it, such as: on `create`, 0 when no later shape or person will ever be added to this set (no \"may have addenda\" line, no later cards to keep); more than 16 when you expect later shapes to need more (a shape takes up to 32 slots, a card at most 256 in all, its own shapes' slots included, and a chain at most 8 shapes); on `upgrade`, more than 0 when you may add a shape or person later (refused unless the md1 card uses the Refugium path convention)";

/// §5a's slot-table line from fold J, slice J1.
const SLOT_LINE: &str = "the slot table can never change for this set: a new slot needs a new shape, on an addendum card while the set has room, or a room successor or a new set on new origin paths (new mk1 plates and a new card, §4, §5d)";

/// §5a's slot-table line before fold J.
const OLD_SLOT_LINE: &str = "the slot table can never change for this set: a new slot needs a new set on new origin paths (new mk1 plates and a new card, §4, §5)";

/// Page `title`'s paragraphs as spec §5d gives them: the bullet "- **\<title\>**
/// (…), body:" and its quoted paragraphs, each kept on the spec's own lines,
/// its indent and outer quote marks removed and every `\"` read as `"`;
/// `--seeds THEIR_SEEDS` printed `--seeds "THEIR_SEEDS"` (spec §7 *Input and
/// output*).
fn spec_page(title: &str) -> Vec<String> {
    let spec = std::fs::read_to_string(
        std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../design/SPEC_refugium_mr1.md"),
    )
    .expect("spec");
    let lines: Vec<&str> = spec.lines().collect();
    let s = lines
        .iter()
        .position(|l| l.starts_with("### 5d. "))
        .expect("§5d");
    let e = lines
        .iter()
        .position(|l| l.starts_with("### 5e. "))
        .expect("§5e");
    let head = format!("- **{title}** (");
    let at = (s..e)
        .find(|&i| lines[i].starts_with(&head) && lines[i].ends_with("body:"))
        .unwrap_or_else(|| panic!("no page {title:?} in §5d"));
    let mut paras = Vec::new();
    let mut cur: Option<Vec<String>> = None;
    for l in &lines[at + 1..e] {
        let t = l.trim();
        match cur.as_mut() {
            None if t.starts_with('"') => cur = Some(vec![t[1..].to_owned()]),
            None => break,
            Some(c) => c.push(t.to_owned()),
        }
        let c = cur.as_mut().expect("a paragraph");
        let last = c.last().expect("a line").clone();
        if last.ends_with('"') && !last.ends_with("\\\"") {
            *c.last_mut().expect("a line") = last[..last.len() - 1].to_owned();
            let p = c
                .iter()
                .map(|x| x.replace("\\\"", "\""))
                .collect::<Vec<_>>()
                .join("\n")
                .replace("--seeds THEIR_SEEDS", "--seeds \"THEIR_SEEDS\"");
            paras.push(p);
            cur = None;
        }
    }
    assert!(cur.is_none(), "{title}: a paragraph left open");
    paras
}

/// `mr procedure <name>`'s stdout (exit 0).
fn page(name: &str) -> String {
    let o = mr(&["procedure", name]);
    code(&o, 0);
    out(&o).replace("\r\n", "\n")
}

/// Checks page `name` against §5d's `title` and its `n` paragraphs.
fn page_is_spec(name: &str, title: &str, n: usize) {
    let paras = spec_page(title);
    assert_eq!(paras.len(), n, "{title}: paragraphs in §5d");
    assert_eq!(
        page(name),
        format!("{title}\n\n{}\n", paras.join("\n\n")),
        "`mr procedure {name}`"
    );
}

/// `mr --help`'s stdout.
fn help() -> String {
    let o = mr(&["--help"]);
    code(&o, 0);
    out(&o).replace("\r\n", "\n")
}

#[test]
fn fj1_proc_list() {
    // Spec §5d: `mr procedure` prints the list of pages, one line each,
    // "<name>: <title>", in this order.
    let o = mr(&["procedure"]);
    code(&o, 0);
    assert_eq!(out(&o), format!("{}\n", LIST.join("\n")));
    assert_eq!(out(&o).lines().count(), 17);
    assert!(err(&o).is_empty(), "{}", err(&o));
}

#[test]
fn fj1_proc_page_cosigner() {
    // Spec §5d *For a co-signer*: the title, an empty line, then the page's
    // three paragraphs exactly as §5d gives them.
    page_is_spec("for-a-co-signer", "For a co-signer", 3);
}

#[test]
fn fj1_proc_page_heir() {
    page_is_spec("for-an-heir", "For an heir", 2);
}

#[test]
fn fj1_proc_the_journal_page_word_for_word() {
    page_is_spec("the-journal", "The journal", 4);
}

#[test]
fn fj1_proc_unknown_name_usage() {
    // Spec §5d: an unknown name is a usage error, exit 2; a second name is
    // clap's own error, exit 2.
    let o = mr(&["procedure", "nothing"]);
    code(&o, 2);
    assert_eq!(
        err(&o),
        "mr: no procedure page is named \"nothing\": run `mr procedure` for the list\n"
    );
    assert!(out(&o).is_empty());
    let o = mr(&["procedure", "a", "b"]);
    code(&o, 2);
    assert!(
        err(&o).starts_with("error: unexpected argument"),
        "{}",
        err(&o)
    );
}

#[test]
fn fj1_proc_help_appends_pages() {
    // Spec §5d: `mr --help` prints every page `mr procedure` lists, in the
    // same order, after its list of verbs, and ends with the three fold J
    // pages.
    let help = help();
    let verbs = help.find("Commands:").expect("the verbs");
    let mut from = verbs;
    for line in LIST {
        let name = line.split(": ").next().expect("a name");
        let p = page(name);
        let p = p.trim_end();
        let at = help[from..]
            .find(p)
            .unwrap_or_else(|| panic!("`mr procedure {name}` is not in `mr --help` after {from}"));
        assert!(
            help[..from + at].ends_with("\n\n"),
            "{name}: an empty line before it"
        );
        from += at + p.len();
    }
    let tail: Vec<String> = ["for-a-co-signer", "for-an-heir", "the-journal"]
        .iter()
        .map(|n| page(n).trim_end().to_owned())
        .collect();
    assert!(
        help.trim_end().ends_with(&tail.join("\n\n")),
        "the three fold J pages end the help"
    );
}

#[test]
fn fj1_procedure_verb() {
    // Spec §7 `mr procedure`: the verb exists and `mr --help` lists it.
    let help = help();
    let verbs = &help[help.find("Commands:").expect("the verbs")..];
    let listed = verbs
        .lines()
        .skip(1)
        .take_while(|l| l.starts_with("  "))
        .any(|l| l.trim_start().starts_with("procedure "));
    assert!(listed, "`procedure` in the list of verbs:\n{help}");
}

#[test]
fn fj1_room_help_text() {
    // Spec §7 `create` (AT19): `--room`'s help in both forms of help of
    // `create` and `upgrade` is AT19 exactly, and neither says "fold J".
    let squeeze = |s: &str| s.split_whitespace().collect::<Vec<_>>().join(" ");
    for verb in ["create", "upgrade"] {
        for flag in ["--help", "-h"] {
            let o = mr(&[verb, flag]);
            code(&o, 0);
            let text = squeeze(&out(&o));
            assert_eq!(
                text.matches(AT19).count(),
                1,
                "{verb} {flag}: AT19 once in:\n{}",
                out(&o)
            );
            assert!(!out(&o).contains("fold J"), "{verb} {flag}");
        }
    }
}

#[test]
fn fj1_create_slot_table_line() {
    // Spec §5a: N's run prints the new slot-table line, not the line before
    // fold J. N is TRACE's fixture N (its command here, so this row needs no
    // later card).
    let t = Network::Testnet;
    let shapes = write_shapes_file(
        "template wsh(multi(2,@0,@1,@2))\nslots none\n\ntemplate wsh(or_d(pk(@0),and_v(v:pk(@1),older(52560))))\nslots none\n",
    );
    let key = |l: char, i: usize| format!("@{i}={}", record(&own_seed(l, i, ""), i, t));
    let mut a: Vec<String> = [
        "create",
        "--network",
        "testnet",
        "--shapes",
        &shapes,
        "--seat-map",
        "B,C,F",
        "--keys",
        &key('B', 0),
        &key('C', 1),
        &key('F', 2),
        "--role",
        "alice=creator:B",
        "--role",
        "bob=heir:C",
        "--role",
        "carol=cosigner:F",
        "--no-other-cards-on-these-paths",
        "--hot-cold-seed",
    ]
    .iter()
    .map(|s| (*s).to_owned())
    .collect();
    a.extend(tip_args("testnet"));
    let o = mr(&a);
    code(&o, 0);
    let text = out(&o);
    // One line per shape's table (K = 2), each ending with it.
    assert_eq!(
        text.lines().filter(|l| l.ends_with(SLOT_LINE)).count(),
        2,
        "{text}"
    );
    assert!(!text.lines().any(|l| l.ends_with(OLD_SLOT_LINE)), "{text}");
}
````

#### Edit E106: `scripts/fold-j1-repin-check.py` (append)

````python
#!/usr/bin/env python3
"""Check the J1 build's golden re-pins (spec "Fold J, slice J1", Build
impact (18); plan `design/PLAN_build_fold-j1.md`): every change to a
golden output file since BASE adds only lines fold J slice J1 adds to a
first card's output, or swaps §5a's slot-table line for its J1 form.

    python3 scripts/fold-j1-repin-check.py BASE

BASE is the J1 build's RED commit. The golden output files are every file
under `crates/mr-cli/tests/snapshots/` (insta `.snap` files and the
`gs__`, `pe__` and `m13a_fold_r5__` text snapshots). For each changed
file, each removed line must be the slot-table line before fold J, with
its J1 form added in its place, and each added line must be that J1 form
or a J1 line: after its indent and any `shape <k>: ` prefix, AT1 or AT2
("this set may have addenda: " / "this set may have more addenda: "),
AT13 ("if a scan below finds nothing in a shape: "), AT53 ("When a newer
card for this set reaches you: "), AT54 ("If a shape shows no funds: ") or
AT11 ("seat @<i> (letter <L>): sits in shape …", "… sits in shapes …",
"… sits in no shape of this card"). A new or deleted golden file fails.
It prints one line per changed file and the count of each kind, then
"repin-check: OK" (exit 0), or each offending line and "repin-check: FAIL"
(exit 1); exit 2 on a git error. stdlib only.

What it does not cover: a re-pin inside a `.rs` test file (an inline
literal or a count); it lists every changed `.rs` file under
`crates/*/tests/` (the `fj1_*` files and helper dirs left out) for the
reviewer instead.
"""

from __future__ import annotations

import re
import subprocess
import sys

OLD_SLOT = (
    "the slot table can never change for this set: a new slot needs a new set "
    "on new origin paths (new mk1 plates and a new card, §4, §5)"
)
NEW_SLOT = (
    "the slot table can never change for this set: a new slot needs a new shape, "
    "on an addendum card while the set has room, or a room successor or a new set "
    "on new origin paths (new mk1 plates and a new card, §4, §5d)"
)
STARTS = (
    "this set may have addenda: ",
    "this set may have more addenda: ",
    "if a scan below finds nothing in a shape: ",
    "When a newer card for this set reaches you: ",
    "If a shape shows no funds: ",
)
AT11 = re.compile(r"^seat @\d+ \(letter [A-P]\): sits in (shape \d+|shapes .+|no shape of this card)$")
SNAP = "crates/mr-cli/tests/snapshots/"


def bare(line: str) -> str:
    t = line.lstrip()
    m = re.match(r"shape \d+: ", t)
    return t[m.end():] if m else t


def kind(line: str) -> str | None:
    t = bare(line)
    if t == NEW_SLOT:
        return "slot"
    if t.startswith(STARTS[0]) or t.startswith(STARTS[1]):
        return "AT1/AT2"
    if t.startswith(STARTS[2]):
        return "AT13"
    if t.startswith(STARTS[3]):
        return "AT53"
    if t.startswith(STARTS[4]):
        return "AT54"
    if AT11.match(t):
        return "AT11"
    return None


def git(*args: str) -> str:
    r = subprocess.run(["git", *args], capture_output=True, text=True)
    if r.returncode != 0:
        sys.stderr.write(r.stderr)
        sys.exit(2)
    return r.stdout


def main(argv: list[str]) -> int:
    if len(argv) != 2:
        sys.stderr.write("usage: fold-j1-repin-check.py BASE\n")
        return 2
    base = argv[1]
    bad = 0
    status = git("diff", "--no-color", "--name-status", base, "--", SNAP)
    for line in status.splitlines():
        st, path = line.split("\t", 1)
        if st != "M":
            print(f"{path}: {st} (a golden file added or deleted)")
            bad += 1
    diff = git(
        "diff", "--no-color", "--no-ext-diff", "--src-prefix=a/", "--dst-prefix=b/", "-U0", base, "--", SNAP
    )
    per: dict[str, dict[str, int]] = {}
    path = None
    removed: list[str] = []
    for line in diff.splitlines():
        if line.startswith("+++ b/"):
            path = line[6:]
            per.setdefault(path, {})
            continue
        if line.startswith(("--- ", "diff ", "index ", "@@")):
            continue
        if line.startswith("-"):
            if bare(line[1:]) != OLD_SLOT:
                print(f"{path}: removed: {line[1:]}")
                bad += 1
            else:
                removed.append(path)
            continue
        if line.startswith("+"):
            k = kind(line[1:])
            if k is None:
                print(f"{path}: added: {line[1:]}")
                bad += 1
            else:
                per[path][k] = per[path].get(k, 0) + 1
    for p in removed:
        if per.get(p, {}).get("slot", 0) == 0:
            print(f"{p}: the slot-table line removed without its J1 form")
            bad += 1
    for p, counts in sorted(per.items()):
        print(f"{p}: " + ", ".join(f"{k} +{n}" for k, n in sorted(counts.items())))
    rs = [
        f
        for f in git("diff", "--name-only", base, "--", "crates/mr-cli/tests", "crates/mr-codec/tests").splitlines()
        if f.endswith(".rs") and "/fj1_" not in f
    ]
    for f in rs:
        print(f"review (not checked here): {f}")
    print("repin-check: " + ("FAIL" if bad else "OK"))
    return 1 if bad else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv))
````

### 8.5 Q1's row (one letter per option; step 1 applies the answered one)

Each adds the row `fj1_add_hot_parent_seat_unused` (Kind O, file
`fj1_add.rs`, home X) right after `fj1_add_at4_chunked_card_runs`.
Option A is letter **U**, B **Y**, C **Z**. Option C also needs a spec
text change (§3.2 Q1), which the plan fold recording the answer writes.

#### Edit U1: `design/TRACE_mr_v0_1.md` (insert-after)

````text
| O | FJ1 | fj1_add_at4_chunked_card_runs | |
````

````text
| §5d | L20445 | "such a seat is in every verb neither required nor confirmed nor tied" | (J1 plan Q1 = A: an addendum's parent hot seat is an unused parent seat like any other; FOLLOWUPS `mr-fold-j1-addendum-hot-parent-seat`) at AH, HN given, Alice's kit (creator:B,D): `mr verify <AH's strings> --card <HN's strings> --network testnet --seeds "<B words>" "<D words>" --keys <G's @3 plate of AH> <Alice's AH values>`: exit 0; stdout holds "seat @1 (letter D): sits in no shape of this card" and "seat @2: in no shape of this card, which needs no key there; check this seat's seed or plate with a card that uses it", and no line beginning "seat @2 (letter"; the same with "<X0 ms1>" added to `--seeds`: exit 0, stdout holds "seat @2 (letter <X0>): sits in no shape of this card" and "seat @2: confirmed by the Fingerprints TLV"; AH's AT4 contains no "HOT_RECORD" | O | FJ1 | fj1_add_hot_parent_seat_unused | |
````

#### Edit Y1: `design/TRACE_mr_v0_1.md` (insert-after)

````text
| O | FJ1 | fj1_add_at4_chunked_card_runs | |
````

````text
| §5d | L20445 | "such a seat is in every verb neither required nor confirmed nor tied" | (J1 plan Q1 = B: the hot parent fills an addendum's parent hot seat through the given live base card's hot entry; FOLLOWUPS `mr-fold-j1-addendum-hot-parent-seat`) at AH, HN given, Alice's kit (creator:B,D): `mr verify <AH's strings> --card <HN's strings> --network testnet --seeds "<B words>" "<D words>" --keys <G's @3 plate of AH> <Alice's AH values>`: exit 0; stdout holds "seat @1 (letter D): sits in no shape of this card", "seat @2 (letter <X0>): sits in no shape of this card" and "seat @2: confirmed by the Fingerprints TLV"; the same without `--card <HN's strings>`: exit 0, and no line beginning "seat @2 (letter" (no hot entry on the cards given); AH's AT4 contains no "HOT_RECORD" | O | FJ1 | fj1_add_hot_parent_seat_unused | |
````

#### Edit Z1: `design/TRACE_mr_v0_1.md` (insert-after)

````text
| O | FJ1 | fj1_add_at4_chunked_card_runs | |
````

````text
| §5d | L20445 | "such a seat is in every verb neither required nor confirmed nor tied" | (J1 plan Q1 = C: an addendum's parent hot seat is left out of its seating; FOLLOWUPS `mr-fold-j1-addendum-hot-parent-seat`; the spec text this needs is the plan fold's) at AH, HN given, Alice's kit (creator:B,D): `mr verify <AH's strings> --card <HN's strings> --network testnet --seeds "<B words>" "<D words>" --keys <G's @3 plate of AH> <Alice's AH values>`: exit 0, and no stdout line contains "seat @2"; the same with "<X0rec>" added to `--keys`: exit 0, and stderr holds "no seat of this card"; AH's AT4 contains no "HOT_RECORD" | O | FJ1 | fj1_add_hot_parent_seat_unused | |
````
