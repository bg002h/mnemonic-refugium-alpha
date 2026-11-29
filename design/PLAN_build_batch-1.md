# Build addendum: batch 1

**What this is.** The plan for building spec "Batch 1" (spec §4 status
block, entry **Batch 1**; this plan's own PR carries the spec change).
`design/IMPLEMENTATION_PLAN_mr_v0_1.md` is frozen at M15; by Brian's ruling
of 2026-10-11 every later build gets its own addendum, authored and
reviewed on Opus, which the implementer (Sonnet, high effort) follows with
no independent judgement. The spec, `design/SPEC_refugium_mr1.md`, is
normative: where this plan and the spec disagree, this plan is wrong, and
the implementer stops and asks.

**Status.** Draft for an Opus review, with the spec change in the same PR.
The build starts only after this PR has passed its review at 0 Critical /
0 Important, Brian has answered its "Decisions for Brian", and it has
merged, **and after** the PR 76 readings build
(`design/PLAN_build_fold-i-readings.md`, PR 79) has merged
(Brian's batch rule, 2026-10-11). So every citation below is by file and function, and step 0
re-resolves all of them against master before anything is edited. The
create-speed build is no longer a precondition: Brian deferred it on
2026-10-12 and ruled that batch 1 goes ahead without it; if it lands
first, step 0's re-resolution against master covers it.

**How to read it.** §1 scope, base and inputs; §2 the five items, every
text and every output; §3 the decisions this plan made; §4 the steps, each
command with its expected output; §5 every file change as an edit block;
§6 "Stop and ask"; §7 gate coverage; §8 the addendum for review r1 I-1
(its own rule, steps, edits, stop-and-ask and gate, run after §4); §9 the addendum for review r2 K-2 (the same layout, run after §8). The implementer runs §4 top to bottom
and never edits a file by hand: every change is an edit block of §5,
applied by `scripts/plan-edits.py` (added by PR 79; its grammar is in its
docstring).

## 1. Scope, base and inputs

- **Items** (spec "Batch 1"; FOLLOWUPS `mr-batch-1`, one `owed-to-build`
  line each):
  - **(1)** the shape summary line of `mr address` (spec §7 `address`,
    **Shape summary**), replacing the weaker-shape warning for good
    (`mr-address-weaker-shape-warning-undefined`, closed in this PR);
  - **(2)** FOLLOWUPS `mr-final-sweep-shape0-notices`: `create`'s taproot
    key-path notice and `--horizon` line on every shape (no spec text);
  - **(3)** the toolkit manual lint refuses any root-shaped text in the
    `mr` chapter (FOLLOWUPS `mr-published-roots-manual-lint`; toolkit only);
  - **(4)** the no-role row of "When create refuses a root": the spec, mr-codec
    `root_procedures.in` (`mr --help`) and
    `design/PROCEDURES_refugium_root_mode.md` changed **in this plan's PR**
    (so `fi_help_prints_the_thirteen_procedures_word_for_word`, which reads
    the spec, stays green on master); the build owes only the toolkit
    manual's copy;
  - **(5)** FOLLOWUPS `mr-address-compromised-shape-seats` (owner,
    2026-10-11: in this batch): `address --compromised` on a later shape
    decides the hot seat and the row-paths letters in the run's shape
    (spec §7 `address`).
- **Base:** `origin/master` after this PR and the readings build have
  both merged. Step 0 checks the readings build by two TRACE markers that
  only its merge writes. **Merge order
  of this PR:** after the readings build (its step 0 refuses a moved spec
  or `crates/`, and its edit B9 rewrites the `mr-fold-i-root-mode` Status
  line this PR closes: on the rebase, keep this PR's closed form and add
  B9's "(GREEN …)" clause about `mr-fold-i-readings`).
- **Branch:** `build/batch-1`. **Worktree:**
  `/scratch/code/shibboleth/mr-batch-1-build` (never under `/tmp`;
  `target/` stays in it).
- **Toolkit branch:** `build/mr-batch-1-manual` in bg002h/mnemonic-toolkit,
  worktree `/scratch/code/shibboleth/mt-mr-batch-1-manual`, from that repo's
  `origin/master` (`4d703bb4` when this plan was written; the readings
  build's toolkit PR lands on it first).
- **New files:** `crates/mr-codec/tests/b1_summary.rs`,
  `crates/mr-cli/tests/b1_items.rs` (each listed in its crate's
  `tests/all.rs`, which `every_test_file_is_listed` checks); toolkit
  `docs/manual/tests/root-shaped.sh`, `root-shaped-test.sh`,
  `bip39-english.txt`.
- **Not in scope:** no wire or card-format change, no dependency change (no
  `cargo vendor`), no flag change (the manual's flag tables are
  unchanged), no insta snapshot, no `.github/` or CI change (the lint's new
  step lives in `lint.sh`, which CI already runs; no Makefile change), no
  spec text change, no SPEC_ERRATA entry (the build follows the spec's
  text; nothing is read differently).
- **Toolchain (papercut, `/scratch/code/papercuts.md` 2026-10-01,
  2026-10-08):** on 13764k `/usr/bin/cargo` (Arch) precedes rustup and
  ignores `rust-toolchain.toml` (1.85.0). Every cargo command runs in a
  shell that first ran

  ```sh
  export PATH=$HOME/.rustup/toolchains/1.85.0-x86_64-unknown-linux-gnu/bin:$HOME/.cargo/bin:$PATH
  ```

  and `cargo clippy --version` must print `clippy 0.1.85 (4d91de4e48
  2025-02-17)`; any other version: stop and ask.

## 2. The items

### Item (1): the shape summary line

**What prints.** On a card with two or more shapes (K ≥ 2), every
`mr address` run that prints an address prints exactly one more stdout
line, immediately before the `address (…): <address>` line:

```text
shape <k> (id <x>) spending paths at (<e>, <s>): <path>; <path>; …
```

`shape <k> (id <x>)` is `CardShape::label()` of the run's shape (`--shape`,
default 0), `(<e>, <s>)` the run's `--epoch` and `--slot`. The line holds
the label, so `Report::prefix_out_from` (which prefixes `shape <k>: ` to
every stdout line without the label) leaves it alone. Not printed: on a
one-shape card (with or without `--shape 0`), on any refused run (every
refusal returns before it), and never on stderr.

**The paths.** `Evaluator::member_count(e, s, Rate::Slow, tip)` of the
shape's evaluator, its top-level `Count::Or` nodes flattened in script
order (as `handout::row_paths_line` does), each top-level `Count::Const(false)`
(an unspendable `tr()` internal key) dropped; "nobody" when none is left.
`Rate` only sets each lock's `wait`, which the line never prints.

**A path in words** (`summary_words`, recursive):

| Count | Words |
|---|---|
| `Key(j)` | the letter of the shape's own seat `@j`, i.e. `card.seat_letters[shape.seats()[j]]`; a `j` past the letters given prints `@j` (`seat_letter`'s fallback) |
| `Multi { k, keys }` | `<k> of <L>, <L>, …` |
| `Thresh { k, subs }`, every sub a `Key` | `<k> of <L>, <L>, …` |
| `Thresh { k, subs }`, otherwise | `<k> of (<sub>, <sub>, …)`, empty subs left out |
| `And(subs)` | its non-lock subs' words joined `" and "`, then a space, then its lock subs' words joined `" and "` (either part may be empty; empty words left out) |
| `Or(subs)` inside a path | `(<sub> or <sub>)`, empty subs left out; empty if all are |
| `Const(true)` | empty |
| `Const(false)` inside a path | `nobody` |
| `Hash` | `a hash preimage` |
| `Lock`, origin `LockOrigin::Open` | empty |
| `Lock`, `LockKind::Height` | `after height <fmt_int(value)>` |
| `Lock`, `LockKind::Time` | `after time <fmt_int(value)> (<format_date(value)>)` |
| `Lock`, `LockKind::Blocks` | `<count_noun(value, "block")> after each deposit confirms` |
| `Lock`, `LockKind::Seconds` | `<count_noun(value·512, "second")> after each deposit confirms` |

Then per top-level path: if it holds no `Key`, `Multi`, `Hash` or
`Const(false)` anywhere, its words get `anyone` first (`anyone` alone when
the words are empty); if it holds no `Lock` whose origin is not `Open`, it
gets ` now` last. `value` is `PathLock::value` (after the clamp: the
member's script). Numbers use `tip::fmt_int` (thousands separators);
`count_noun` gives `1 block` / `1 second` in the singular.

**Expected output, measured** (step 1's fixtures; the `(id …)` hex values
are what the fixtures mint at this plan's base and are not asserted
literally: each test builds the label from the decoded card):

The five-shape card (testnet, keys from FX2's children, seat map
`B,C,E,D,F,H,G`, `--hot-cold-seed`; blocks `preset owner-heir`,
`preset 2of3-heir`, `preset 3of5-2heirs`, `template wsh(multi(2,@0,@1,@2))`,
`preset 3of5-2heirs-tr`, each `slots none`), `address --shape k --epoch 0
--slot 0 --index 0`:

| k | the create preset | summary line (stdout, just before the address line) |
|---|---|---|
| 0 | owner + heir | `shape 0 (id …) spending paths at (0, 0): B now; C after height 1,260,000` |
| 1 | 2-of-3 + heir | `shape 1 (id …) spending paths at (0, 0): 2 of B, C, E now; D after height 1,260,000` |
| 2 | 3-of-5 + heir 1 `older(65535)` + heir 2 `after(1260000)` | `shape 2 (id …) spending paths at (0, 0): 3 of B, C, E, D, F now; H 65,535 blocks after each deposit confirms; G after height 1,260,000` |
| 3 | lockless `wsh(multi(2,@0,@1,@2))` | `shape 3 (id …) spending paths at (0, 0): 2 of B, C, E now` |
| 4 | the third preset, `-tr` | the k = 2 line with `shape 4 (id …)` (the Liana key gives no path; the nested tap tree is flattened) |

At `--epoch 1` (the preset's Δ = 65,536 blocks): shape 1 `… 2 of B, C, E
now; D after height 1,325,536`; shape 2 `… 3 of B, C, E, D, F now; H
65,535 blocks after each deposit confirms; G after height 1,325,536`
(`older()` does not move with the epoch). Without `--shape`: shape 0's
line. Journey J3's card (`root_fixtures::j3`, seat map `B,C,E,D,F,H,G`):
shape 0 `2 of B, C, E now; D 52,560 blocks after each deposit confirms`,
shape 1 `3 of B, C, E, F, H now; G 52,560 blocks after each deposit
confirms`, shape 2 `2 of F, H now; D 52,560 blocks after each deposit
confirms` (shape 2's own `@0, @1, @2` are card seats 4, 5, 3: the mapping is
what this row tests).

**Edge cases, all decided** (each in `b1_summary_paths_edges` or
`_forms`): an `or` inside a path `A and (after height 1,260,000 or 52,560
blocks after each deposit confirms)`; a `thresh` with a lock among its
parts `2 of (A, B, after height 1,260,000)` (no ` now`: it holds a lock); a
hash `A and a hash preimage now`; no key `anyone after height 1,260,000`;
`Const(true)` alone `anyone now`; an `open` lock `A now`; a `0` inside a
path `A and nobody now`; a lone unspendable key `nobody`; a lock written
before the key `A after height 1,260,000`; two locks `A after height
1,260,000 and 144 blocks after each deposit confirms`; two keys `A and B
now`; time lock `A after time 1,700,000,000 (2023-11-14)`; `1 block`,
`512 seconds`. Two seats with one letter (`--same-seed`) print the letter
twice; a card seat with no letter (never: `seat_letters` covers every seat)
would print `?` (`letter_char(u8::MAX)`).

### Item (2): `create`'s notice and horizon line on every shape

`create::run_numbered`, in the report:

- **The taproot key-path notice** (`describe::TR_KEY_PATH_NOTICE`, a
  warning: stderr, `warning: ` first). Shape 0's condition is unchanged
  (`describe::internal_key_spendable(&t.descriptor) &&
  policy::row_tunes_lock(&ev)`); on a K = 1 card its text is unchanged; on
  a K ≥ 2 card it reads `shape 0: <notice>`. In the later shapes' loop, a
  shape whose `x.template.descriptor` has a spendable internal key and
  whose evaluator `mev` has a row that adds or tunes a lock warns
  `shape <k>: <notice>`, right after that shape's policy warnings and
  before its `scan_lines`. So the stderr lines are, e.g.:

  ```text
  warning: shape 0: the internal key can spend every member of this set at once, whatever the locks; this row constrains only the script paths
  warning: shape 1: the internal key can spend every member of this set at once, whatever the locks; this row constrains only the script paths
  ```

- **The horizon line** (stdout). Shape 0's is unchanged. In each later
  shape's block, right after its `anchor_lines` and before its table lines,
  when `--horizon <y>` was given **and that shape has an epoch axis**
  (`b.axis.has_axis()`), the same line computed on that shape:
  `horizon: <y> years: the heir's default scan covers epochs 0 … <e_hi> (<n>
  descriptors, <time>)`. A later shape with no epoch axis gets none (its
  `scan_lines` already say "epoch 0 only"). Measured: shape 0
  `wsh(or_d(pk(@0),and_v(v:pkh(@1),after(1260000))))` with `delta-blocks
  52560` → `horizon: 12 years: the heir's default scan covers epochs 0 … 9
  (20 descriptors, about 64 s)`; shape 1
  `wsh(or_d(pk(@0),and_v(v:pkh(@2),after(1260000))))` with `delta-blocks
  65536` → `horizon: 12 years: the heir's default scan covers epochs 0 … 8
  (18 descriptors, about 63 s)`, which is exactly what a one-shape card of
  that template and delta prints (measured on master's binary).

### Item (3): the toolkit lint (bg002h/mnemonic-toolkit only)

The root forms the spec defines (§5c *Root mode*; §7 `mr root`, `mr
child`, `create --root -`), and the rule `tests/root-shaped.sh` applies to
each:

| Form (spec) | Exact shape | Rule |
|---|---|---|
| a root's 24 words (letter A; `mr root` prints them, `mr child` and `create --root -` read them) | 24 BIP-39 English words, each whole or as its unique four-letter prefix (`seeds::match_word`) | **W**: a run of 22 or more consecutive BIP-39 English words or four-letter prefixes of them |
| pills (`--from pills`) | exactly 22 BIP-39 English words, each whole or as its unique four-letter prefix | **W** (the same rule) |
| coins (`--from coins`) | exactly 237 of `H`, `T`, `1`, `0`, whitespace ignored | **C**: 237 or more of `H`, `T`, `1`, `0`, spaces, tabs, CRs and line ends skipped |
| dice (`--from dice`) | 92 or more of `1` … `6`, whitespace ignored | **D**: 92 or more of `1` … `6`, whitespace skipped as for C |
| a root's ms1 string (`mr child`, `create --root -` read it; `create` prints it) | a 32-byte ms1 string, 75 characters with `ms1` (measured with `ms encode --hex`) | **M**: `ms1` and 72 or more bech32 data characters, either case, after deleting spaces, tabs and `-` within the line |

A word is a maximal run of ASCII letters, lower-cased, compared with
`tests/bip39-english.txt` (the BIP-39 English list; SHA-256
`2f5eed53a4727b4bf8880d8f3f199efc90e58503646d9ff8eff3a2ed3b24dbda`, checked
against bitcoin/bips `bip-0039/english.txt` on 2026-10-11, and checked by
the scanner on every run); a word counts in a run when it is in the list
or, being exactly four letters, is the first four letters of a list word
(`mr` reads a root's words and pill draws through `seeds::match_word`,
which accepts a word's unique four-letter prefix, so `aban abil …` is a
root as typed); any non-letter separates words and only a word that does
not count ends a run. Measured headroom on the chapter at
`4d703bb4`: longest word run 8 (of 22), coin run 8 (of 237), dice run 5
(of 92), longest `ms1…` run 19 characters (of 75). The self-test generates
every root-shaped input (repeated or alternating draws, never a real root;
nothing root-shaped is committed) and tests each rule at its threshold and
one below, a run of 22 four-letter prefixes, plus a page of the chapter's
placeholders: 17 cases. `lint.sh`
runs the self-test first, then scans `45-mr.md`, as its step 7.

### Item (4): the no-role row (the toolkit manual's copy)

This PR adds the row to the spec's table, to `root_procedures.in` and to
the procedures doc. The build adds the same row to the toolkit chapter's
copy of the table (it copies `mr --help` word for word), right after the
co-signer row:

```text
| The mask refusal, no-role ("is in no role, and root N's mask lists L") | 3, then 5, 6 |
```

### Item (5): `address --compromised` on a later shape

`address::run`'s `--compromised` branch, on master: `hot_seat` is the
**card** seat of the hot child's letter, but `member_paths` of shape k
names keys by the shape's **own** `@j`; and the retired refusal's
`handout::row_paths_line` gets `card.seat_letters`, indexed by the
shape's own `@j`. On shape 0 (and on a one-shape card) the two numberings
agree; on a later shape they need not. The fix: the hot seat is mapped to
the shape's own `@j` (`shape.seats().iter().position(..)`; none when the
hot seat is not in the shape: then that shape gets its own text, below),
and `row_paths_line` gets `shape_letters(&card, &shape)`, the helper item
(1) also uses. The compromised and retired texts are unchanged; a card
with no hot seat at all keeps the compromised text.

**The no-hot-path text** (new; ruled, owner, 2026-10-11, verbatim: "agree,
use accurate text for no-hot-seat shapes"), stderr after `mr: `, exit 1,
no address, at every row of a shape the hot seat is not in, on a card that
has a hot seat (mr-codec `handout::no_hot_path_address(k)`):

```text
shape <k> has no hot path: this card's hot key spends no member of it, but this card is compromised (a lost hot child on one of its cold seats, §7a, would be the thief's key there); take the destination from a new set or another card (§7a)
```

It claims only what is true whatever `address` knows: the card's hot key
is not in the shape; a lost hot child may still fill one of its cold
seats (§7a: possible only where `create` could not check it, and `mr`
keeps no state), so the text never says the thief cannot spend there; it
names no command and no card.

Measured on master (`0cd11ab7`'s code), `address --shape 1 --epoch 0
--slot 1 --index 0 --compromised`, stderr, on three two-shape cards with
J4's hot child (`--hot-child B:24 --hot @2`, seeds B and D of FX1), shape 0
`slots none`, shape 1 the one-row table given (slot 0 is the compromised
text on every card, before and after):

| Card | Shape 1 (card seats) and its row 1 | Master prints at slot 1 | The build prints |
|---|---|---|---|
| L | `wsh(or_d(pk(@1),or_i(and_v(v:pkh(@0),older(52560)),pk(@2))))`, `keep keep off`; seat map `B,D,hot` | retired, `path 1: B alone; path 2: D 328 days after each deposit confirms` (letters of card seats 0, 1: wrong) | retired, `path 1: D alone; path 2: B 328 days after each deposit confirms` |
| H | `wsh(or_d(pk(@2),and_v(v:pkh(@0),older(52560))))`, `off keep` (`--lockup-slot --reorder-slot`); `B,D,hot` | the compromised text (the hot seat, card @2, is shape 1's own @0, never found: wrong) | retired, `path 1: B 328 days after each deposit confirms` |
| N | shape 0 `J4_SHAPE_1` (hot @2 there); shape 1 `wsh(or_d(pk(@3),or_i(and_v(v:pkh(@0),older(52560)),pk(@1))))`, `keep keep off`; `B,D,hot,C` | retired, `path 1: B alone; path 2: D 328 days …` (card @2 read as shape 1's own @2 = card @1, D) | the no-hot-path text with `shape 1`, at slots 0 and 1 (master: the compromised text at slot 0) |

The retired form is `mr: <RETIRED_ADDRESS>` then `this row leaves these
paths: <paths>; funds here pass to whoever can satisfy one of them`; the
compromised form is `mr: <COMPROMISED_ADDRESS>`; exit 1 every one.

## 3. Decisions this plan made (implementation only)

1. **RED holds a stub.** `handout::shape_summary_paths` exists at RED,
   returning `String::new()`, so the codec rows compile and fail on their
   assertions; GREEN replaces the stub. The two CLI rows that check an
   absence (`…_one_shape_none`, `…_not_on_refusal`) pass at RED by design.
2. **One CLI test file and one codec test file**, `b1_items.rs` and
   `b1_summary.rs`, each listed in its `tests/all.rs`.
3. **TRACE phase "B1"**: a new section before "## Counts per phase", 14
   rows (P 3, O 9, W 2), and a new Counts row before the Total, added by the
   step 1 script (the Total's values on master are whatever the two earlier
   builds left; the script adds the deltas and checks the column sums).
4. **The summary's `letters`** are built in `address::run` from
   `shape.seats()` and `card.seat_letters`, not passed as
   `card.seat_letters`: the counting tree names a later shape's keys by its
   own `@j` (see FOLLOWUPS `mr-address-compromised-shape-seats` for the
   existing branch that does not, left for batch 2).
5. **Toolkit edits are applied with `--root`** of the toolkit worktree; the
   word list is fetched, not pasted, and its hash checked.
6. **The `lint.sh` step numbering** becomes `1/7` … `7/7`.
7. **`address.rs` gets one helper, `shape_letters`** (edit G8), used by the
   summary (G2) and the retired refusal (G7).

### Rulings (owner, 2026-10-11)

The PR's eleven proposed defaults were accepted; the seventh was changed:
(1) the summary's form `shape <k> (id <x>) spending paths at (<e>, <s>):
…` with the §2 renderings; (2) stdout, just before the address line,
never on a refusal; (3) every run on a card with two or more shapes, with
or without `--shape`, never on a one-shape card; (4) every path in script
order, an unspendable `tr()` key left out; (5) seat letters (the card
records no roles); (6) the member's own lock values; (7) item (2)'s
`shape <k>: ` prefix on every qualifying shape and the horizon line only
on a later shape with an epoch axis; (8) the lint thresholds (22 / 237 /
92 / 75) and the pinned BIP-39 list; (9) item (4)'s row and its `mr
--help` copy in the spec PR; (10) the spec PR merged after the PR 76
readings build; (11) `mr-address-compromised-shape-seats` built in this
batch (item (5)), not in batch 2; (12) on its open question: a shape the
hot seat is not in refuses with its own accurate text ("agree, use
accurate text for no-hot-seat shapes"), §2 item (5).

## 4. Steps

Every command runs in the build worktree unless it says otherwise, in a
POSIX shell (bash or zsh; not fish, where `$?` is `$status`) with the
toolchain `PATH` of §1. Capture each gate run once to a file under
`target/gate/` and grep that file; never run a suite twice for its counts.
"Stop and ask" means: stop, write what you saw in the status file, and ask
Brian; do not choose. The row filter used below is

```sh
ROWS='test(/(^|::)(b1_summary_paths_forms|b1_summary_paths_edges|b1_address_shape_summary_presets|b1_address_shape_summary_card_seats|b1_address_shape_summary_member_values|b1_address_shape_summary_default_shape|b1_address_shape_summary_one_shape_none|b1_address_shape_summary_not_on_refusal|b1_create_tr_notice_each_shape|b1_create_tr_notice_later_shape_only|b1_create_horizon_line_each_shape|b1_address_compromised_later_shape_letters|b1_address_compromised_later_shape_hot_seat|b1_address_compromised_shape_without_hot_seat)$/)'
```

### Step 0: worktree, base, re-check before build

```sh
cd /scratch/code/shibboleth/mnemonic-refugium && git fetch origin
git worktree add -b build/batch-1 ../mr-batch-1-build origin/master
cd ../mr-batch-1-build
export PATH=$HOME/.rustup/toolchains/1.85.0-x86_64-unknown-linux-gnu/bin:$HOME/.cargo/bin:$PATH
cargo clippy --version
mkdir -p target/gate
test -f design/PLAN_build_batch-1.md && test -f scripts/plan-edits.py && test -f design/PLAN_build_fold-i-readings.md && echo inputs-present
grep -c 'The mask refusal, no-role ("is in no role, and root N' design/SPEC_refugium_mr1.md crates/mr-codec/src/root_procedures.in
grep -c '^\*\*Spec PR 76 build\*\*' design/TRACE_mr_v0_1.md
grep -c 'fi_create_root_t6_no_role_form' design/TRACE_mr_v0_1.md
```

Expected: `clippy 0.1.85 (4d91de4e48 2025-02-17)`; `inputs-present`; each
of the two files `:1` (this plan's spec PR has merged); then `1` and `1`
(**the readings build has merged**: its count paragraph, edit B10 of
`design/PLAN_build_fold-i-readings.md`, and its TRACE row
`fi_create_root_t6_no_role_form` are written only by that build, so both
counts are `0` until it merges). A `0` from either TRACE count: stop and
ask (an earlier build has not merged).

**Re-check before build.** Every citation of this plan is by file and
function; re-resolve each against this base, and check that every edit
block still applies:

```sh
grep -n 'pub fn row_paths_line' crates/mr-codec/src/handout.rs
grep -n 'pub fn member_count' crates/mr-codec/src/paths.rs
grep -n 'pub enum Count' crates/mr-codec/src/paths.rs
grep -n 'pub fn label' crates/mr-codec/src/card.rs
grep -n 'pub fn printed_shape' crates/mr-cli/src/common.rs
grep -n 'pub fn prefix_out_from' crates/mr-cli/src/common.rs
grep -n '^pub fn run' crates/mr-cli/src/address.rs
grep -n '^fn run_numbered' crates/mr-cli/src/create.rs
grep -n 'pub fn row_tunes_lock' crates/mr-cli/src/create/policy.rs
grep -n 'pub fn internal_key_spendable' crates/mr-codec/src/describe.rs
grep -n 'pub fn e_hi' crates/mr-codec/src/guard.rs
grep -n 'pub fn fmt_int\|pub fn format_date\b\|pub fn count_noun' crates/mr-codec/src/tip.rs
grep -n 'pub fn j3()\|pub fn child_seed\|pub fn write_shapes_file\|pub fn tip_args' crates/mr-cli/tests/root_fixtures/mod.rs
grep -n 'pub fn card_strings\|pub fn run_with_stdin\|pub fn preset' crates/mr-cli/tests/m13a_common/mod.rs
grep -n '^## Counts per phase' design/TRACE_mr_v0_1.md
grep -c '^| \*\*Total\*\* |' design/TRACE_mr_v0_1.md
cargo nextest run --locked > target/gate/base.log 2>&1; echo "base exit $?"
grep -E '^ +Summary' target/gate/base.log
touch crates/mr-codec/tests/b1_summary.rs crates/mr-cli/tests/b1_items.rs
python3 scripts/plan-edits.py design/PLAN_build_batch-1.md --step R --check
python3 scripts/plan-edits.py design/PLAN_build_batch-1.md --step G --check
python3 scripts/plan-edits.py design/PLAN_build_batch-1.md --step B --subst RED=00000000 --subst GREEN=00000000 --check
python3 scripts/trace-quote-check.py
```

Run the lines in this order: the baseline runs **before** the `touch`,
while neither new test file exists (each crate's
`every_test_file_is_listed` reads `tests/` at run time and fails on a file
not yet listed in `tests/all.rs`, which step 1 does).

Expected: every `grep -n` prints exactly one line (the `fmt_int` line
prints three, one per function; the `root_fixtures` line four; the
`m13a_common` line three); the Total count `1`; the baseline exits 0
(`base exit 0`); write down its `N tests run: N passed, S skipped` as
**N0** and **S0**; `plan-edits: all 6 edit(s)
of step R apply (--check: nothing written)`; for step G the lines `G2 …
OK (insert-after)`, `G3 … OK (replace)`, `G4 … OK (insert-after)`, `G5 …
OK (insert-before)`, `G6 … OK (replace)`, `G7 … OK (replace)`, `G8 … OK
(append)`, `G9 … OK (insert-after)` and `G1
crates/mr-codec/src/handout.rs: FAIL: its find block occurs 0 times, not
once` (G1 replaces R1's stub, which step 1 adds; exit 1 here is
expected), then `plan-edits: 1 of 9 edit(s) of step G cannot apply;
nothing written`; `… all 5 edit(s) of step B apply …`; the quote check exits 0
with `0 new` and `0 stale allowlist entries`. Any other
`FAIL`, a missing function, a baseline exit other than 0, or another
count: stop and ask (the cited code
moved; this plan must be re-checked before it is applied). The two
`touch`ed files stay (step 1 fills them).

### Step 1: RED (tests, TRACE)

```sh
python3 scripts/plan-edits.py design/PLAN_build_batch-1.md --step R
python3 - <<'PY'
import pathlib
p = pathlib.Path("design/TRACE_mr_v0_1.md"); s = p.read_text(); lines = s.split("\n")
tot = [i for i, l in enumerate(lines) if l.startswith("| **Total** |")]
assert len(tot) == 1, tot
c = lines[tot[0]].split("|")
num = lambda x: int(x.strip().strip("*"))
rows, cols = num(c[3]), [num(c[k]) for k in range(4, 11)]   # D P W O F V A
assert rows == sum(cols), (rows, cols)
old = lines[tot[0]]
new_rows, new_cols = rows + 14, cols[:]
new_cols[1] += 3; new_cols[2] += 2; new_cols[3] += 9          # P +3, W +2, O +9
c[3] = f" **{new_rows}** "
for k, v in zip(range(4, 11), new_cols): c[k] = f" {v} "
lines[tot[0]] = "|".join(c)
b1 = "| **B1** | batch 1 build: the shape summary on `address`, the taproot notice and horizon line on every shape of `create`, `address --compromised` on a later shape (items (1), (2), (5)) | **14** | 0 | 3 | 2 | 9 | 0 | 0 | 0 | — | 0 |"
lines.insert(tot[0], b1)
last = [i for i, l in enumerate(lines) if l.startswith("**Spec PR 76 build**")]
assert len(last) == 1, "no single count paragraph of the readings build: stop and ask"
last = last[0]
para = (f"**Batch 1 build** (items (1), (2) and (5); plan `design/PLAN_build_batch-1.md`; RED `<B1-RED>`, GREEN `<B1-GREEN>`) adds 14 rows (P +3, W +2, O +9; 2 library, 12 CLI) in a new phase row B1: the Total {rows:,} to **{new_rows:,}** (P {cols[1]:,} to {new_cols[1]:,}, W {cols[2]:,} to {new_cols[2]:,}, O {cols[3]:,} to {new_cols[3]:,}). It retires no row. The columns sum to the Total: {new_rows:,} = D {new_cols[0]:,} + P {new_cols[1]:,} + W {new_cols[2]:,} + O {new_cols[3]:,} + F {new_cols[4]:,} + V {new_cols[5]:,} + A {new_cols[6]:,}.")
lines.insert(last + 1, para)
assert new_rows == sum(new_cols)
p.write_text("\n".join(lines))
print("old:", old); print("new:", lines[tot[0] + 1]); print("para:", para)
PY
cargo fmt --check
python3 scripts/trace-quote-check.py
grep -c '| B1 | b1_' design/TRACE_mr_v0_1.md
cargo nextest run --locked --no-fail-fast -E "$ROWS" > target/gate/red-rows.log 2>&1; echo "exit $?"
grep -E 'Starting|Summary|^ +(PASS|FAIL) ' target/gate/red-rows.log | sort -u
grep -nE '^warning' target/gate/red-rows.log
```

Expected: `plan-edits: applied 6 edit(s) of step R to 6 file(s)`; the
script prints the old and new Total lines and the paragraph (new Total =
old + 14, P + 3, W + 2, O + 9), which it puts right after the readings build's
count paragraph (the line starting `**Spec PR 76 build**`, as that build
put its own after fold I's); `cargo fmt --check` silent; the quote check exits
0 with `0 new`, `0 stale allowlist entries` and 14 more rows quoting spec
text than at step 0; `14`; nextest `exit 100`, `Starting 14 tests`,
`14 tests run: 2 passed, 12 failed`, the two PASS rows
`b1_address_shape_summary_one_shape_none` and
`b1_address_shape_summary_not_on_refusal`, the twelve others FAIL; no
`warning` line. The reasons, in the log: the two `b1_summary_*` rows
`left: ""`; the four other `b1_address_*` rows `want one summary line in:`;
`b1_create_tr_notice_each_shape` with one unprefixed `warning: the internal
key can spend …` line; `…_later_shape_only` with none; the horizon row
`left: 1` / `right: 2` in `assertion` (one horizon line, not two); the
`b1_address_compromised_later_shape_*` rows at their slot-1 assertion and
`b1_address_compromised_shape_without_hot_seat` at its slot-0 one, each
with `left:` master's text of §2's table (item (5)). Any other
count or reason: stop and ask.

```sh
git add crates/mr-codec/src/handout.rs crates/mr-codec/tests/all.rs crates/mr-codec/tests/b1_summary.rs crates/mr-cli/tests/all.rs crates/mr-cli/tests/b1_items.rs design/TRACE_mr_v0_1.md
git status --short
git commit -F target/gate/red-msg.txt
```

`git status --short` lists exactly those six paths (two `A`, four `M`) and
nothing else. `target/gate/red-msg.txt` reads (the count lines pasted from
`red-rows.log`; the trailers the session's own, from its system reminder):

```text
RED: batch 1, items (1), (2) and (5) (spec "Batch 1")

Plan design/PLAN_build_batch-1.md, edits R1-R6 and the step 1 TRACE
script. Rows: b1_summary_paths_{forms,edges} (mr-codec, against a stub
handout::shape_summary_paths), b1_address_shape_summary_{presets,
card_seats,member_values,default_shape,one_shape_none,not_on_refusal},
b1_create_tr_notice_{each_shape,later_shape_only},
b1_create_horizon_line_each_shape, b1_address_compromised_{later_shape_letters,
later_shape_hot_seat,shape_without_hot_seat}. TRACE: section "Batch 1
build" (B1, 14 rows: P 3, O 9, W 2), Counts row B1 and the Total.

<Starting line>
<Summary line>
trace-quote-check: <its one line>
```

### Step 2: GREEN (code)

```sh
python3 scripts/plan-edits.py design/PLAN_build_batch-1.md --step G
cargo fmt --check
cargo nextest run --locked -E "$ROWS" > target/gate/green-rows.log 2>&1; echo "exit $?"
grep -E 'Starting|Summary' target/gate/green-rows.log
```

Expected: `plan-edits: applied 9 edit(s) of step G to 3 file(s)`; fmt
silent; `exit 0`, `Starting 14 tests`, `14 tests run: 14 passed`. Then:

```sh
git add crates/mr-codec/src/handout.rs crates/mr-cli/src/address.rs crates/mr-cli/src/create.rs
git status --short
git commit -F target/gate/green-msg.txt
```

Exactly those three files staged. Message:

```text
GREEN: batch 1, items (1), (2) and (5) (spec "Batch 1")

Plan design/PLAN_build_batch-1.md, edits G1-G9.
(1) handout::shape_summary_line and shape_summary_paths (the summary's
words, spec §7 `address` *Shape summary*); address::run prints the line
just before the address line on a K >= 2 card, the shape's own @j
mapped to card-seat letters.
(2) create::run_numbered: the taproot key-path notice once per
qualifying shape, "shape <k>: " first on a K >= 2 card; the --horizon
line in each later shape's block that has an epoch axis.
(5) address::run --compromised: the hot seat in the shape's own @j, the
row-paths letters by card seat (address::shape_letters), and a shape
without the hot seat refused with handout::no_hot_path_address.

<Starting line>
<Summary line>
```

### Step 3: bookkeeping and the phase-close gate

```sh
RED=$(git rev-parse --short=8 HEAD~1); GREEN=$(git rev-parse --short=8 HEAD)
git log --oneline -2
python3 scripts/plan-edits.py design/PLAN_build_batch-1.md --step B --subst RED=$RED --subst GREEN=$GREEN
sed -i "s/<B1-RED>/$RED/; s/<B1-GREEN>/$GREEN/" design/TRACE_mr_v0_1.md
grep -c "RED \`$RED\`, GREEN \`$GREEN\`" design/TRACE_mr_v0_1.md
```

`git log --oneline -2` shows the GREEN commit, then the RED one. Expected:
`plan-edits: applied 5 edit(s) of step B to 1 file(s)`; the `grep -c`
prints `1`.

The phase-close gate (the repo `CLAUDE.md` "Process gates"), each run once,
captured:

```sh
cargo nextest run --locked > target/gate/nextest.log 2>&1; echo "nextest exit $?"
cargo test --locked --doc > target/gate/doc.log 2>&1; echo "doc exit $?"
cargo fmt --check > target/gate/fmt.log 2>&1; echo "fmt exit $?"
cargo clippy --locked --all-targets -- -D warnings > target/gate/clippy.log 2>&1; echo "clippy exit $?"
bash ci/repro/vendor-freshness.sh > target/gate/vendor.log 2>&1; echo "vendor exit $?"
python3 scripts/trace-quote-check.py > target/gate/trace.log 2>&1; echo "trace exit $?"
python3 scripts/test_trace_quote_check.py > target/gate/trace-tests.log 2>&1; echo "trace-tests exit $?"
cargo nextest run --locked -E "$ROWS" > target/gate/rows.log 2>&1; echo "rows exit $?"
bash scripts/regtest-spend/run.sh /nix/store/h014588m81wq2q1pw5s81b8hv610ziy3-bitcoind-31.1/bin > target/gate/regtest.log 2>&1; echo "regtest exit $?"
grep -E '^ +Summary' target/gate/nextest.log target/gate/rows.log target/gate/regtest.log
grep -E '^test result' target/gate/doc.log
tail -1 target/gate/vendor.log; cat target/gate/trace.log; tail -1 target/gate/trace-tests.log
grep -c '| B1 | b1_' design/TRACE_mr_v0_1.md
```

| Run | Expected |
|---|---|
| nextest | exit 0, `N0+14 tests run: N0+14 passed, S0 skipped` |
| doc | exit 0, every `test result: ok` |
| fmt, clippy | exit 0 |
| vendor-freshness | exit 0, `vendor-freshness: OK -- vendor/ satisfies Cargo.lock and both git sources are grounded.` |
| trace quote check | exit 0, step 1's line |
| its tests | exit 0, `OK` |
| the rows by exact name | exit 0, `14 tests run: 14 passed`; TRACE holds 14 B1 rows (`14`), a match |
| regtest (Core rows) | exit 0, every row passed, first line `== Bitcoin Core daemon version v31.1.0` |

The regtest step needs Core v26 or later; `/usr/local/bin/bitcoind` on
13764k is Core 25 (papercut 2026-10-07): use the nix path above; if it is
gone, do not claim the step, say so in the PR, and stop and ask. Any other
count or exit: stop and ask.

```sh
git add design/FOLLOWUPS.md design/TRACE_mr_v0_1.md
git status --short
git commit -F target/gate/close-msg.txt
git push -u origin build/batch-1
```

Exactly those two files staged. Message (lines pasted from the logs):

```text
batch 1: bookkeeping and phase-close gate (spec "Batch 1")

Plan design/PLAN_build_batch-1.md, edits B1-B5: FOLLOWUPS mr-batch-1
(1), (2) and (5) resolved by GREEN <GREEN> (RED <RED>);
mr-final-sweep-shape0-notices and mr-address-compromised-shape-seats
resolved <GREEN>; TRACE count paragraph.

Phase-close gate (toolchain 1.85.0, clippy 0.1.85):
nextest: <Summary line>
doc: <test result lines>
fmt: clean; clippy -D warnings: clean
vendor-freshness: <its last line>
trace-quote-check: <its line>; its tests: OK
rows by exact name: <Summary line> (TRACE: 14 B1 rows)
regtest (Core v31.1.0): <Summary line>
```

### Step 4: the toolkit PR (items (1) to (4) in the manual, item (3)'s lint)

```sh
git -C /scratch/code/shibboleth/mnemonic-toolkit fetch origin
git -C /scratch/code/shibboleth/mnemonic-toolkit worktree add -b build/mr-batch-1-manual ../mt-mr-batch-1-manual origin/master
cd /scratch/code/shibboleth/mt-mr-batch-1-manual
P=/scratch/code/shibboleth/mr-batch-1-build
curl -fsSL https://raw.githubusercontent.com/bitcoin/bips/master/bip-0039/english.txt -o docs/manual/tests/bip39-english.txt
sha256sum docs/manual/tests/bip39-english.txt
wc -l < docs/manual/tests/bip39-english.txt
touch docs/manual/tests/root-shaped.sh docs/manual/tests/root-shaped-test.sh
python3 $P/scripts/plan-edits.py $P/design/PLAN_build_batch-1.md --step T --root .
chmod +x docs/manual/tests/root-shaped.sh docs/manual/tests/root-shaped-test.sh
bash docs/manual/tests/root-shaped-test.sh
bash docs/manual/tests/root-shaped.sh docs/manual/src/40-cli-reference/45-mr.md; echo "chapter exit $?"
cd docs/manual
markdownlint-cli2 src/40-cli-reference/45-mr.md
cspell --no-progress src/40-cli-reference/45-mr.md
lychee --offline --no-progress src/40-cli-reference/45-mr.md
cd ../..
git add docs/manual/src/40-cli-reference/45-mr.md docs/manual/tests/lint.sh docs/manual/tests/root-shaped.sh docs/manual/tests/root-shaped-test.sh docs/manual/tests/bip39-english.txt design/FOLLOWUPS.md
git status --short
git commit -F $P/target/gate/manual-msg.txt
git push -u origin build/mr-batch-1-manual
```

Expected: `2f5eed53a4727b4bf8880d8f3f199efc90e58503646d9ff8eff3a2ed3b24dbda`
and `2048` (if `curl` fails, make the file offline from the bip39 crate in
the cargo registry, then check the same two values:
`grep -oE '"[a-z]+"' ~/.cargo/registry/src/index.crates.io-*/bip39-2.2.2/src/language/english.rs | tr -d '"' > docs/manual/tests/bip39-english.txt`;
any other hash: stop and ask); `plan-edits: applied 14 edit(s) of step T
to 5 file(s)`; `[root-shaped-test] OK: 17 cases`; `chapter exit 0`; the
three linters exit 0. `git status --short` lists the six paths (three `A`,
three `M`). If the toolkit's `origin/master` has moved and an edit FAILs:
stop and ask. The rest of `make -C docs/manual lint` (flag coverage,
glossary, index) is unaffected (no flag, term or index marker changes);
its CI runs it with the new step 7. Message
(`$P/target/gate/manual-msg.txt`):

```text
manual: mr chapter and lint, refugium batch 1

In lockstep with bg002h/mnemonic-refugium build/batch-1 (GREEN <GREEN>):
`mr address`'s shape summary line (item (1)); `create`'s per-shape
taproot notice and horizon line (item (2)); the no-role row of "When
create refuses a root" (item (4)). Item (3): lint.sh step 7 refuses any
root-shaped text in 45-mr.md (tests/root-shaped.sh, its self-test
tests/root-shaped-test.sh, the BIP-39 English list pinned by SHA-256);
FOLLOWUPS mr-published-roots-manual-lint resolved.
```

### Step 5: the PRs and the review

1. Open a DRAFT PR from `build/batch-1` into `master`, titled "build:
   batch 1 (address shape summary, shape-0 sweep notices, compromised
   later shape)", assigned to
   bg002h (`gh pr create --draft --assignee bg002h …`). Body: **Before**
   (`address` on a K ≥ 2 card named no paths; `create` gave the taproot
   notice and the horizon line for shape 0 only; `address --compromised`
   on a later shape could name wrong seeds or the wrong refusal),
   **After** (the summary line; the notice and line per shape; item (5)), **How** (RED, GREEN and close
   commits by hash, the step 3 gate table with its measured lines, the
   toolkit PR's link once open), ending with the PR attribution lines of
   the session's system reminder.
2. Open the toolkit DRAFT PR from `build/mr-batch-1-manual`, titled
   "manual: mr chapter and lint, refugium batch 1", assigned to bg002h,
   body Before / After / How with the mr PR's link, ending with the PR
   attribution lines. Then, in the refugium worktree, record it:

   ```sh
   TKPR=<the toolkit PR number>; TKSHA=$(git -C /scratch/code/shibboleth/mt-mr-batch-1-manual rev-parse --short=8 HEAD)
   python3 scripts/plan-edits.py design/PLAN_build_batch-1.md --step C --subst TKPR=$TKPR --subst TKSHA=$TKSHA
   python3 scripts/trace-quote-check.py
   git add design/FOLLOWUPS.md && git commit -m "batch 1: FOLLOWUPS (3), (4) built in toolkit PR $TKPR" && git push
   ```

   Expected: `plan-edits: applied 4 edit(s) of step C to 1 file(s)`. Add
   the toolkit PR's link to the mr PR's body.
3. The whole-diff review: an independent Opus reviewer (the coordinator's
   `reviewer` agent, Opus, high effort; never Sonnet) on both PR heads,
   with this brief, verbatim:

   > One question: do `build/batch-1` (bg002h/mnemonic-refugium) and
   > `build/mr-batch-1-manual` (bg002h/mnemonic-toolkit) build spec
   > "Batch 1" items (1) to (5) exactly, with no other behaviour change?
   > Settled, not to be re-derived: the spec text (normative); the plan
   > `design/PLAN_build_batch-1.md` and its §3 decisions; the gate results
   > in the close commit's message (machine-run: nextest, doc, fmt, clippy
   > 0.1.85, vendor freshness, the TRACE quote check, the rows by name,
   > Core regtest) and the toolkit commit's (the scanner's self-test, the
   > chapter scan, markdownlint, cspell, lychee). Spend your budget on:
   > whether each test can fail on a wrong build (a false PASS); whether
   > the summary or the `--compromised` row-paths line can name a wrong
   > seed or a wrong lock value on any card, or pick the wrong refusal
   > (the advice lens of RULES.md: a holder reads it to decide which shape
   > to hand out); whether the lint can pass a root-shaped text a reader
   > could copy, and what its "NOT covered" note leaves; TRACE
   > bookkeeping; the manual texts against the build's. No fresh audit of
   > unrelated code. Output: Critical / Important / Minor / Nit, each with
   > file:line and a one-line fix; write it to
   > `design/agent-reports/whole-diff-mr-batch-1.md` as your final action
   > and return only the counts and the path.

4. Persist the report verbatim in its own commit (`agent-reports:
   whole-diff review of the batch 1 build (C/I/M/N)`), push. Any Critical
   or Important goes to Brian loudly (bold, ⚠, first line). One whose fix
   the report gives exactly is folded in a second commit, with the step 3
   gate re-run and pasted in its message; one that needs a choice: stop and
   ask. Re-review after every fold (`…-r2.md`), and say how many of its
   C/I/M/N came from the previous fold's commit and which model and effort
   wrote it. Stop at 0 Critical / 0 Important. Minors and Nits are not
   fixed: each goes to `design/FOLLOWUPS.md` as `deferred-minor`, in its
   own commit.
5. Then offer both PRs to Brian. Never add a commit after offering them,
   never mark them ready, merge them, push a tag or delete a branch without
   his typed go-ahead naming it. After the merge, the README "Install /
   update" reinstall line updates the installed `mr`.

## 5. The edits

Each block is applied by `scripts/plan-edits.py` (steps R, G, B, C on the
refugium worktree; step T with `--root` of the toolkit worktree). A block's
text is its lines, each ended by a newline.

### 5.1 RED: tests, TRACE (step R)

#### Edit R1: `crates/mr-codec/src/handout.rs` (insert-after)

Anchor (exactly once):

````rust
    Ok(format!(
        "this row leaves these paths: {}; funds here pass to whoever can satisfy one of them",
        parts.join("; ")
    ))
}
````

Insert right after the anchor:

````rust

/// Spec §7 `address` (batch 1): RED stub of the shape summary's paths
/// (plan `design/PLAN_build_batch-1.md`, step 1); GREEN replaces it.
pub fn shape_summary_paths(_count: crate::paths::Count, _letters: &[u8]) -> String {
    String::new()
}
````


#### Edit R2: `crates/mr-codec/tests/all.rs` (insert-before)

Anchor (exactly once):

````rust
#[path = "fi1_layout.rs"]
````

Insert right before the anchor:

````rust
#[path = "b1_summary.rs"]
mod b1_summary;
````


#### Edit R3: `crates/mr-codec/tests/b1_summary.rs` (append)

Append (to the file `touch`ed in step 0 or 4, empty):

````rust
//! Batch 1, item (1) (spec §7 `address`; plan
//! `design/PLAN_build_batch-1.md`): the words of the shape summary line,
//! `handout::shape_summary_paths`, on counting trees built by hand.
//! Letters `A`, `B`, … are seats 0, 1, … (`letters[j] = j`).

use mr_codec::handout::shape_summary_paths;
use mr_codec::paths::{Count, LockKind, LockOrigin, PathLock};

const LETTERS: [u8; 8] = [0, 1, 2, 3, 4, 5, 6, 7];

fn key(i: u8) -> Count {
    Count::Key(i)
}

fn lock_of(kind: LockKind, value: i64, origin: LockOrigin) -> Count {
    Count::Lock {
        wait: 0,
        lock: PathLock {
            node: 0,
            kind,
            value,
            unclamped: value,
            clamped: false,
            origin,
        },
    }
}

fn lock(kind: LockKind, value: i64) -> Count {
    lock_of(kind, value, LockOrigin::Template)
}

fn and(v: Vec<Count>) -> Count {
    Count::And(v)
}

fn or(v: Vec<Count>) -> Count {
    Count::Or(v)
}

#[track_caller]
fn is(c: Count, want: &str) {
    assert_eq!(shape_summary_paths(c, &LETTERS), want);
}

#[test]
fn b1_summary_paths_forms() {
    use LockKind::{Blocks, Height, Seconds, Time};
    // owner-heir
    is(
        or(vec![key(0), and(vec![key(1), lock(Height, 1_260_000)])]),
        "A now; B after height 1,260,000",
    );
    // 2of3-heir: a thresh of keys alone reads as a multi
    is(
        or(vec![
            Count::Thresh {
                k: 2,
                subs: vec![key(0), key(1), key(2)],
            },
            and(vec![key(3), lock(Height, 1_260_000)]),
        ]),
        "2 of A, B, C now; D after height 1,260,000",
    );
    // a multi alone (a lockless shape)
    is(
        Count::Multi {
            k: 2,
            keys: vec![0, 1, 2],
        },
        "2 of A, B, C now",
    );
    // 3of5-2heirs-tr: the unspendable key left out, nested tap tree flattened
    is(
        or(vec![
            Count::Const(false),
            or(vec![
                Count::Thresh {
                    k: 3,
                    subs: vec![key(0), key(1), key(2), key(3), key(4)],
                },
                or(vec![
                    and(vec![key(5), lock(Blocks, 65_535)]),
                    and(vec![key(6), lock(Height, 1_260_000)]),
                ]),
            ]),
        ]),
        "3 of A, B, C, D, E now; F 65,535 blocks after each deposit confirms; G after height 1,260,000",
    );
    // each lock kind
    is(
        and(vec![key(0), lock(Time, 1_700_000_000)]),
        "A after time 1,700,000,000 (2023-11-14)",
    );
    is(
        and(vec![key(0), lock(Blocks, 1)]),
        "A 1 block after each deposit confirms",
    );
    is(
        and(vec![key(0), lock(Seconds, 1)]),
        "A 512 seconds after each deposit confirms",
    );
    // locks after the other parts, several joined by " and "
    is(
        and(vec![lock(Height, 1_260_000), key(0)]),
        "A after height 1,260,000",
    );
    is(
        and(vec![key(0), lock(Height, 1_260_000), lock(Blocks, 144)]),
        "A after height 1,260,000 and 144 blocks after each deposit confirms",
    );
    is(and(vec![key(0), key(1)]), "A and B now");
}

#[test]
fn b1_summary_paths_edges() {
    use LockKind::{Blocks, Height};
    // an `or` inside a path
    is(
        and(vec![
            key(0),
            or(vec![lock(Height, 1_260_000), lock(Blocks, 52_560)]),
        ]),
        "A and (after height 1,260,000 or 52,560 blocks after each deposit confirms)",
    );
    // a thresh with a lock among its parts: no " now"
    is(
        Count::Thresh {
            k: 2,
            subs: vec![key(0), key(1), lock(Height, 1_260_000)],
        },
        "2 of (A, B, after height 1,260,000)",
    );
    // a hash
    is(and(vec![key(0), Count::Hash]), "A and a hash preimage now");
    // no key: "anyone"
    is(lock(Height, 1_260_000), "anyone after height 1,260,000");
    is(Count::Const(true), "anyone now");
    // a lock `open` set is left out
    is(
        and(vec![key(0), lock_of(Height, 1, LockOrigin::Open)]),
        "A now",
    );
    // a `0` inside a path; a card whose only path is an unspendable key
    is(and(vec![key(0), Count::Const(false)]), "A and nobody now");
    is(Count::Const(false), "nobody");
    // a seat past the letters given keeps its `@j`
    assert_eq!(shape_summary_paths(key(7), &[0, 1]), "@7 now");
}
````


#### Edit R4: `crates/mr-cli/tests/all.rs` (insert-before)

Anchor (exactly once):

````rust
#[path = "b3n_nits.rs"]
````

Insert right before the anchor:

````rust
#[path = "b1_items.rs"]
mod b1_items;
````


#### Edit R5: `crates/mr-cli/tests/b1_items.rs` (append)

Append (to the file `touch`ed in step 0 or 4, empty):

````rust
//! Batch 1 (spec "Batch 1"; plan `design/PLAN_build_batch-1.md`): item
//! (1), the shape summary line `address` prints on a card with two or more
//! shapes; item (2), `create`'s taproot key-path notice and horizon line
//! for every shape of such a card (FOLLOWUPS
//! `mr-final-sweep-shape0-notices`); item (5), `address --compromised` on a
//! later shape (FOLLOWUPS `mr-address-compromised-shape-seats`).
//!
//! The cards are made by plain `create --shapes` on testnet with every
//! seat's key from fixture root FX2's child of its letter (as
//! `fi4_shapes.rs` makes journey J3); each display id is the one
//! `mr_codec` decodes from the printed card.

use std::process::Output;
use std::sync::OnceLock;

use mr_codec::Network;

use crate::m11_common::{code, err, lacks, mr, out};
use crate::m13a_common::{Cr, card_strings, run_with_stdin};
use crate::root_fixtures::{self, FX1, FX2, Journey};

const NET: &str = "testnet";
const N: Network = Network::Testnet;
/// The tr notice (`describe::TR_KEY_PATH_NOTICE`).
const NOTICE: &str = "the internal key can spend every member of this set at once, whatever the locks; this row constrains only the script paths";
/// The seat map of every card here (J3's): seats @0 … @6.
const SEAT_MAP: &str = "B,C,E,D,F,H,G";

fn s(v: &[&str]) -> Vec<String> {
    v.iter().map(|x| (*x).to_owned()).collect()
}

/// `create --shapes` of `text` over the first `seats` letters of
/// [`SEAT_MAP`], keys from FX2's children, with `extra`.
fn create(text: &str, seats: usize, extra: &[&str]) -> Output {
    let map: Vec<&str> = SEAT_MAP.split(',').take(seats).collect();
    let mut letters = map.clone();
    letters.sort_unstable();
    let mut j = Journey {
        template: String::new(),
        shapes_file: Some(text.to_owned()),
        roots: vec![&FX2],
        roles: vec![format!("alice=creator:{}", letters.join(","))],
        seat_map: map.join(","),
        keys: Vec::new(),
        extra_args: s(extra),
    };
    j.keys_from_children(N, "");
    run_with_stdin(&j.create_args(NET, false), "")
}

fn mint(text: &str, seats: usize, extra: &[&str]) -> Vec<String> {
    let o = create(text, seats, extra);
    code(&o, 0);
    card_strings(&o)
}

/// The five-shape card of the three create presets, a lockless shape and
/// the taproot form of the third preset (`--hot-cold-seed`: owner-heir's
/// @0 spends alone and sits in the other shapes' quorums).
fn presets_card() -> &'static [String] {
    static C: OnceLock<Vec<String>> = OnceLock::new();
    C.get_or_init(|| {
        mint(
            "preset owner-heir\nslots none\n\npreset 2of3-heir\nslots none\n\npreset 3of5-2heirs\nslots none\n\ntemplate wsh(multi(2,@0,@1,@2))\nslots none\n\npreset 3of5-2heirs-tr\nslots none\n",
            7,
            &["--hot-cold-seed"],
        )
    })
}

/// Journey J3's three-shape card (`root_fixtures::j3`).
fn j3_card() -> &'static [String] {
    static C: OnceLock<Vec<String>> = OnceLock::new();
    C.get_or_init(|| {
        let mut j = root_fixtures::j3();
        j.keys_from_children(N, "");
        let o = run_with_stdin(&j.create_args(NET, false), "");
        code(&o, 0);
        card_strings(&o)
    })
}

/// Shape k's label, "shape k (id x)", from the decoded card.
fn label(card: &[String], k: usize) -> String {
    let c = mr_codec::chunked::decode_strings(card, N).expect("the card decodes");
    c.shape(k).expect("shape").label()
}

/// `address [--shape k] <card> --epoch e --slot 0 --index 0`, the tip, the
/// seeds of every seat (FX2's children, card-seat order), and `extra`.
fn address(card: &[String], shape: Option<usize>, epoch: u64, extra: &[&str]) -> Output {
    let mut a = vec!["address".to_owned()];
    if let Some(k) = shape {
        a.extend(["--shape".to_owned(), k.to_string()]);
    }
    a.extend(card.iter().cloned());
    a.extend(s(&[
        "--epoch",
        &epoch.to_string(),
        "--slot",
        "0",
        "--index",
        "0",
    ]));
    a.extend(["--network".to_owned(), NET.to_owned()]);
    a.extend(root_fixtures::tip_args(NET));
    let seeds: Vec<String> = SEAT_MAP
        .split(',')
        .map(|l| {
            let c = l.chars().next().expect("a letter");
            root_fixtures::child_seed(&FX2, c, N, "", "")
                .words_text()
                .to_string()
        })
        .collect();
    a.extend(["--seeds".to_owned(), seeds.join(",")]);
    a.extend(s(extra));
    mr(&a)
}

/// Asserts that `o` exited 0, that exactly one stdout line holds
/// " spending paths at (", that it is `want` and that the next stdout line
/// is the address line; and that no stderr line holds "spending paths".
#[track_caller]
fn summary_is(o: &Output, want: &str) {
    code(o, 0);
    let text = out(o);
    let ls: Vec<&str> = text.lines().collect();
    let at: Vec<usize> = (0..ls.len())
        .filter(|i| ls[*i].contains(" spending paths at ("))
        .collect();
    assert_eq!(at.len(), 1, "want one summary line in:\n{text}");
    assert_eq!(ls[at[0]], want, "in:\n{text}");
    assert!(
        ls.get(at[0] + 1)
            .is_some_and(|l| l.starts_with("address (")),
        "the address line does not follow the summary in:\n{text}"
    );
    assert!(!err(o).contains("spending paths"), "{}", err(o));
}

// ---- item (1): the shape summary ------------------------------------------

#[test]
fn b1_address_shape_summary_presets() {
    let card = presets_card();
    let want = [
        "B now; C after height 1,260,000",
        "2 of B, C, E now; D after height 1,260,000",
        "3 of B, C, E, D, F now; H 65,535 blocks after each deposit confirms; G after height 1,260,000",
        "2 of B, C, E now",
        "3 of B, C, E, D, F now; H 65,535 blocks after each deposit confirms; G after height 1,260,000",
    ];
    for (k, w) in want.iter().enumerate() {
        let o = address(card, Some(k), 0, &[]);
        summary_is(
            &o,
            &format!("{} spending paths at (0, 0): {w}", label(card, k)),
        );
    }
}

#[test]
fn b1_address_shape_summary_card_seats() {
    let card = j3_card();
    let want = [
        "2 of B, C, E now; D 52,560 blocks after each deposit confirms",
        "3 of B, C, E, F, H now; G 52,560 blocks after each deposit confirms",
        "2 of F, H now; D 52,560 blocks after each deposit confirms",
    ];
    for (k, w) in want.iter().enumerate() {
        let o = address(card, Some(k), 0, &[]);
        summary_is(
            &o,
            &format!("{} spending paths at (0, 0): {w}", label(card, k)),
        );
    }
}

#[test]
fn b1_address_shape_summary_member_values() {
    let card = presets_card();
    let o = address(card, Some(1), 1, &[]);
    summary_is(
        &o,
        &format!(
            "{} spending paths at (1, 0): 2 of B, C, E now; D after height 1,325,536",
            label(card, 1)
        ),
    );
    let o = address(card, Some(2), 1, &[]);
    summary_is(
        &o,
        &format!(
            "{} spending paths at (1, 0): 3 of B, C, E, D, F now; H 65,535 blocks after each deposit confirms; G after height 1,325,536",
            label(card, 2)
        ),
    );
}

#[test]
fn b1_address_shape_summary_default_shape() {
    let card = presets_card();
    let o = address(card, None, 0, &[]);
    summary_is(
        &o,
        &format!(
            "{} spending paths at (0, 0): B now; C after height 1,260,000",
            label(card, 0)
        ),
    );
}

#[test]
fn b1_address_shape_summary_one_shape_none() {
    let c = Cr::preset("owner-heir");
    let o = c.run();
    code(&o, 0);
    let card = card_strings(&o);
    let specs: Vec<_> = c.owners.iter().collect();
    let run = |shape: Option<&str>| {
        let mut a = vec!["address".to_owned()];
        if let Some(k) = shape {
            a.extend(["--shape".to_owned(), k.to_owned()]);
        }
        a.extend(card.iter().cloned());
        a.extend(s(&[
            "--epoch",
            "0",
            "--slot",
            "0",
            "--index",
            "0",
            "--network",
            NET,
        ]));
        a.extend(crate::m11_common::tip_args());
        a.extend(["--seeds".to_owned(), crate::m11_common::seeds_arg(&specs)]);
        mr(&a)
    };
    let bare = run(None);
    let zero = run(Some("0"));
    for o in [&bare, &zero] {
        code(o, 0);
        lacks(o, "spending paths");
        assert_eq!(out(o).lines().count(), 7, "{}", out(o));
    }
    assert_eq!(out(&bare), out(&zero));
}

#[test]
fn b1_address_shape_summary_not_on_refusal() {
    let card = presets_card();
    let o = address(card, Some(1), 0, &["--compromised"]);
    code(&o, 1);
    lacks(&o, "spending paths");
}

// ---- item (2): create's notice and horizon line on every shape -----------

/// A one-line rows file (`--shapes`' `slots FILE`).
fn rows_file(text: &str) -> String {
    root_fixtures::write_shapes_file(text)
}

/// The stderr lines that hold the tr notice.
fn notices(o: &Output) -> Vec<String> {
    err(o)
        .lines()
        .filter(|l| l.contains(NOTICE))
        .map(str::to_owned)
        .collect()
}

#[test]
fn b1_create_tr_notice_each_shape() {
    let f = rows_file("keep scale:-1\n");
    let text = format!(
        "template tr(@0,{{pk(@1),and_v(v:pk(@2),older(52560))}})\nslots {f}\n\ntemplate tr(@3,{{pk(@1),and_v(v:pk(@2),older(52560))}})\nslots {f}\n"
    );
    let o = create(&text, 4, &[]);
    code(&o, 0);
    assert_eq!(
        notices(&o),
        vec![
            format!("warning: shape 0: {NOTICE}"),
            format!("warning: shape 1: {NOTICE}"),
        ],
        "{}",
        err(&o)
    );
}

#[test]
fn b1_create_tr_notice_later_shape_only() {
    let f = rows_file("keep scale:-1\n");
    let text = format!(
        "template wsh(or_d(pk(@0),and_v(v:pkh(@1),after(1260000))))\ndelta-blocks 52560\nslots none\n\ntemplate tr(@2,{{pk(@0),and_v(v:pk(@1),older(52560))}})\nslots {f}\n"
    );
    let o = create(&text, 3, &[]);
    code(&o, 0);
    assert_eq!(
        notices(&o),
        vec![format!("warning: shape 1: {NOTICE}")],
        "{}",
        err(&o)
    );
}

#[test]
fn b1_create_horizon_line_each_shape() {
    let text = "template wsh(or_d(pk(@0),and_v(v:pkh(@1),after(1260000))))\ndelta-blocks 52560\nslots none\n\ntemplate wsh(or_d(pk(@0),and_v(v:pkh(@2),after(1260000))))\ndelta-blocks 65536\nslots none\n\ntemplate wsh(multi(2,@1,@2))\nslots none\n";
    let o = create(text, 3, &["--horizon", "12"]);
    code(&o, 0);
    let text = out(&o);
    let ls: Vec<&str> = text.lines().collect();
    let at = |p: &str| {
        ls.iter()
            .position(|l| l.starts_with(p))
            .unwrap_or_else(|| panic!("no line {p:?} in:\n{text}"))
    };
    let (b0, b1, b2, end) = (
        at("shape 0 (id "),
        at("shape 1 (id "),
        at("shape 2 (id "),
        at("card length: "),
    );
    let horizon: Vec<usize> = (0..ls.len())
        .filter(|i| ls[*i].starts_with("horizon: "))
        .collect();
    assert_eq!(horizon.len(), 2, "{text}");
    assert!(b0 < horizon[0] && horizon[0] < b1, "{text}");
    assert!(b1 < horizon[1] && horizon[1] < b2, "{text}");
    assert!(horizon.iter().all(|i| *i < b2 || *i > end), "{text}");
    // Each line is the one a one-shape card of that template and delta
    // prints (`m13a_create_flag_horizon`'s form).
    assert_eq!(
        ls[horizon[0]],
        "horizon: 12 years: the heir's default scan covers epochs 0 … 9 (20 descriptors, about 64 s)",
        "{text}"
    );
    assert_eq!(
        ls[horizon[1]],
        "horizon: 12 years: the heir's default scan covers epochs 0 … 8 (18 descriptors, about 63 s)",
        "{text}"
    );
}

// ---- item (5): `--compromised` on a later shape ---------------------------

/// FX1's child `letter` on testnet, as words (J4's seats B and D).
fn fx1(letter: char) -> String {
    root_fixtures::child_seed(&FX1, letter, N, "", "")
        .words_text()
        .to_string()
}

/// A two-shape card with J4's hot child (`--hot-child B:24 --hot @2`):
/// shape 0 `shape0` (`slots none`), shape 1 `shape1` with the one-row rows
/// file `rows`, `--seat-map seat_map` (`hot` at @2), every listed letter
/// the creator's, keys from FX1's children (C, in no FX1 mask, the
/// owner's own seed), seeds B and D, and `extra`.
fn hot_card(shape0: &str, shape1: &str, rows: &str, seat_map: &str, extra: &[&str]) -> Vec<String> {
    let f = rows_file(rows);
    let mut letters: Vec<&str> = seat_map.split(',').filter(|l| *l != "hot").collect();
    letters.sort_unstable();
    let mut j = Journey {
        template: shape0.to_owned(),
        shapes_file: Some(format!(
            "template {shape0}\nslots none\n\ntemplate {shape1}\nslots {f}\n"
        )),
        roots: vec![&FX1],
        roles: vec![format!("alice=creator:{}", letters.join(","))],
        seat_map: seat_map.to_owned(),
        keys: Vec::new(),
        extra_args: s(&[
            "--hot-child",
            "B:24",
            "--hot",
            "@2",
            "--first-hot-child",
            "B",
        ]),
    };
    j.extra_args.extend(s(extra));
    j.keys_from_children(N, "");
    let mut a = j.create_args(NET, false);
    a.extend(["--seeds".to_owned(), format!("{},{}", fx1('B'), fx1('D'))]);
    let o = run_with_stdin(&a, "Alice's phone\n");
    code(&o, 0);
    card_strings(&o)
}

/// `address --shape 1 <card> --epoch 0 --slot <slot> --index 0
/// --compromised`, the tip, seeds B and D: its stderr.
fn compromised(card: &[String], slot: usize) -> String {
    let mut a = s(&["address", "--shape", "1"]);
    a.extend(card.iter().cloned());
    a.extend(s(&[
        "--epoch",
        "0",
        "--slot",
        &slot.to_string(),
        "--index",
        "0",
    ]));
    a.extend(s(&["--network", NET, "--compromised"]));
    a.extend(root_fixtures::tip_args(NET));
    a.extend(["--seeds".to_owned(), format!("{},{}", fx1('B'), fx1('D'))]);
    let o = mr(&a);
    code(&o, 1);
    err(&o)
}

/// The retired refusal with its row-paths line `paths`, as `mr` prints it.
fn retired(paths: &str) -> String {
    format!(
        "mr: {}\nthis row leaves these paths: {paths}; funds here pass to whoever can satisfy one of them\n",
        mr_codec::handout::RETIRED_ADDRESS
    )
}

fn compromised_text() -> String {
    format!("mr: {}\n", mr_codec::handout::COMPROMISED_ADDRESS)
}

#[test]
fn b1_address_compromised_later_shape_letters() {
    // Shape 1's own @0, @1, @2 are card seats @1 (D), @0 (B), @2 (hot); its
    // row 1 switches the hot path off.
    let card = hot_card(
        root_fixtures::J1_TEMPLATE,
        "wsh(or_d(pk(@1),or_i(and_v(v:pkh(@0),older(52560)),pk(@2))))",
        "keep keep off\n",
        "B,D,hot",
        &[],
    );
    assert_eq!(compromised(&card, 0), compromised_text());
    assert_eq!(
        compromised(&card, 1),
        retired("path 1: D alone; path 2: B 328 days after each deposit confirms")
    );
}

#[test]
fn b1_address_compromised_later_shape_hot_seat() {
    // Shape 1's own @0 is the hot seat (card @2), @1 is card @0 (B); row 1
    // switches the hot path off and leaves B's waiting path.
    let card = hot_card(
        root_fixtures::J1_TEMPLATE,
        "wsh(or_d(pk(@2),and_v(v:pkh(@0),older(52560))))",
        "off keep\n",
        "B,D,hot",
        &["--lockup-slot", "--reorder-slot"],
    );
    assert_eq!(compromised(&card, 0), compromised_text());
    assert_eq!(
        compromised(&card, 1),
        retired("path 1: B 328 days after each deposit confirms")
    );
}

/// Spec §7 `address` (batch 1, item (5); ruled, owner, 2026-10-11): the
/// refusal at a shape the hot seat is not in.
const NO_HOT_PATH_1: &str = "mr: shape 1 has no hot path: this card's hot key spends no member of it, but this card is compromised (a lost hot child on one of its cold seats, §7a, would be the thief's key there); take the destination from a new set or another card (§7a)\n";

#[test]
fn b1_address_compromised_shape_without_hot_seat() {
    // The hot seat (@2) is in shape 0 only; shape 1 has no hot path, so
    // none of its rows switches it off: its own text at every row, neither
    // the compromised nor the retired one.
    let card = hot_card(
        root_fixtures::J4_SHAPE_1,
        "wsh(or_d(pk(@3),or_i(and_v(v:pkh(@0),older(52560)),pk(@1))))",
        "keep keep off\n",
        "B,D,hot,C",
        &[],
    );
    assert_eq!(compromised(&card, 0), NO_HOT_PATH_1);
    assert_eq!(compromised(&card, 1), NO_HOT_PATH_1);
}
````


#### Edit R6: `design/TRACE_mr_v0_1.md` (insert-before)

Anchor (exactly once):

````markdown
## Counts per phase
````

Insert right before the anchor:

````markdown
### Batch 1 build: the shape summary, the taproot notice and horizon line on every shape (items (1), (2))

Spec §7 `address` (*Shape summary*, `--compromised`), §5a *Taproot key
path* and §7 `create` (*Horizon*) on a card with two or more shapes, as
spec "Batch 1" gives them (items (1), (2), (5)), built by `design/PLAN_build_batch-1.md`. Rows in
`crates/mr-codec/tests/b1_summary.rs` (library, the summary's words on
hand-built counting trees) and `crates/mr-cli/tests/b1_items.rs` (CLI: a
five-shape card of the three create presets, a lockless shape and the
`-tr` form of the third, and journey J3's card; testnet, keys from FX2's
children, seat map B,C,E,D,F,H,G; for item (5), two-shape cards with J4's
hot child, keys from FX1's children).

14 rows: P 3, W 2, O 9.

| Spec § | Line | Quote | Behaviour | Kind | Phase | Test | Gate |
|---|---|---|---|---|---|---|---|
| §7 `address` | L25455 | "an `and` form is its parts other than locks joined by" | (library) `shape_summary_paths`: owner-heir "A now; B after height 1,260,000"; a `thresh` of keys reads as a multi "2 of A, B, C now; D after height 1,260,000"; a multi "2 of A, B, C now"; 3of5-2heirs-tr, the unspendable key left out and the nested tap tree flattened; "A after time 1,700,000,000 (2023-11-14)", "A 1 block after each deposit confirms", "A 512 seconds after each deposit confirms"; a lock before its key "A after height 1,260,000"; two locks joined by " and "; "A and B now" | O | B1 | b1_summary_paths_forms | |
| §7 `address` | L25463 | "A path with no key, hash or `0` begins" | (library) an `or` inside a path "A and (after height 1,260,000 or 52,560 blocks after each deposit confirms)"; a `thresh` with a lock "2 of (A, B, after height 1,260,000)", no "now"; "A and a hash preimage now"; "anyone after height 1,260,000", "anyone now"; an `open` lock left out "A now"; "A and nobody now"; a lone unspendable key "nobody"; a seat past the letters "@7 now" | O | B1 | b1_summary_paths_edges | |
| §7 `address` | L25439 | "every run that prints an address prints one line on stdout immediately before its address line" | the five-shape card, `address --shape k` at (0, 0), k = 0 … 4: exactly one summary line, the address line next, "shape <k> (id <x_k>) spending paths at (0, 0): " then "B now; C after height 1,260,000", "2 of B, C, E now; D after height 1,260,000", "3 of B, C, E, D, F now; H 65,535 blocks after each deposit confirms; G after height 1,260,000", "2 of B, C, E now", the k = 2 paths again; no stderr line holds "spending paths" | O | B1 | b1_address_shape_summary_presets | |
| §7 `address` | L25452 | "a later shape's own `@j` is written as the card seat it maps to" | J3: shape 0 "2 of B, C, E now; D 52,560 blocks after each deposit confirms", shape 1 "3 of B, C, E, F, H now; G 52,560 blocks …", shape 2 (own @0, @1, @2 = card @4, @5, @3) "2 of F, H now; D 52,560 blocks …" | O | B1 | b1_address_shape_summary_card_seats | |
| §7 `address` | L25444 | "script (each lock valued at epoch e, the row's operations applied)" | the five-shape card at (1, 0): shape 1 "… D after height 1,325,536"; shape 2 "… H 65,535 blocks after each deposit confirms; G after height 1,325,536" | O | B1 | b1_address_shape_summary_member_values | |
| §7 `address` | L25441-25442 | "the run's shape (`--shape`, default 0)" | the five-shape card, no `--shape`: shape 0's line | O | B1 | b1_address_shape_summary_default_shape | |
| §7 `address` | L25445 | "A one-shape card prints none" | the owner-heir preset card (K = 1), with and without `--shape 0`: exit 0, no "spending paths" line, 7 stdout lines, the two stdouts equal | O | B1 | b1_address_shape_summary_one_shape_none | |
| §7 `address` | L25446 | "and a refused run prints none" | the five-shape card, `--shape 1 --compromised`: exit 1, no "spending paths" anywhere | O | B1 | b1_address_shape_summary_not_on_refusal | |
| §5a *Taproot key path* | L12828 | "key is spendable and a row adds or tunes a lock" | K = 2, both shapes `tr()` with a spendable internal key and a `keep scale:-1` row: the notice lines on stderr are exactly "warning: shape 0: <notice>", "warning: shape 1: <notice>" | W | B1 | b1_create_tr_notice_each_shape | |
| §5a *Taproot key path* | L12828 | "key is spendable and a row adds or tunes a lock" | K = 2, shape 0 a `wsh()`, shape 1 a `tr()` with a spendable key and a tuning row: exactly "warning: shape 1: <notice>" | W | B1 | b1_create_tr_notice_later_shape_only | |
| §7 `create` | L22629 | "and prints the heir's default scan at it" | K = 3, `--horizon 12`: "horizon: 12 years: the heir's default scan covers epochs 0 … 9 (20 descriptors, about 64 s)" in shape 0's block, "… epochs 0 … 8 (18 descriptors, about 63 s)" in shape 1's (Δ 65,536), none in lockless shape 2's | O | B1 | b1_create_horizon_line_each_shape | |
| §7 `address` | L25490 | "names each key by the seat map's letter of the card seat it maps to" | card L (§2 item (5)): `address --shape 1 --compromised` at slot 0 the compromised text; at slot 1 (hot path `off`) the retired text and "this row leaves these paths: path 1: D alone; path 2: B 328 days after each deposit confirms; funds here pass to whoever can satisfy one of them"; exit 1 | P | B1 | b1_address_compromised_later_shape_letters | |
| §7 `address` | L25489 | "both texts are decided in the run's shape" | card H: the hot seat is shape 1's own @0; slot 0 the compromised text; slot 1 the retired text with "path 1: B 328 days after each deposit confirms"; exit 1 | P | B1 | b1_address_compromised_later_shape_hot_seat | |
| §7 `address` | L25491-25492 | "a shape the hot seat is not in has no hot path" | card N: the hot seat in shape 0 only; `--shape 1` at slots 0 and 1 "mr: shape 1 has no hot path: this card's hot key spends no member of it, but this card is compromised (a lost hot child on one of its cold seats, §7a, would be the thief's key there); take the destination from a new set or another card (§7a)", exit 1 (ruled, owner, 2026-10-11) | P | B1 | b1_address_compromised_shape_without_hot_seat | |

````


### 5.2 GREEN: code (step G)

#### Edit G1: `crates/mr-codec/src/handout.rs` (replace)

Find (exactly once):

````rust
/// Spec §7 `address` (batch 1): RED stub of the shape summary's paths
/// (plan `design/PLAN_build_batch-1.md`, step 1); GREEN replaces it.
pub fn shape_summary_paths(_count: crate::paths::Count, _letters: &[u8]) -> String {
    String::new()
}
````

Replace with:

````rust
/// Spec §7 `address` (batch 1): the shape summary line, printed on a card
/// with two or more shapes just before the address line: "shape <k> (id
/// <x>) spending paths at (<e>, <s>): <path>; <path>; …". `label` is the
/// shape's label (`CardShape::label`); `letters[j]` is the letter of the
/// shape's own seat `@j` (its card seat's letter), since the counting tree
/// names a shape's keys by its own `@j`. It describes member (e, s) alone
/// and compares no shapes.
pub fn shape_summary_line(
    label: &str,
    ev: &Evaluator,
    e: u64,
    s: usize,
    letters: &[u8],
    tip: Tip,
) -> Result<String, Error> {
    let count = ev.member_count(e, s, Rate::Slow, tip)?;
    Ok(format!(
        "{label} spending paths at ({e}, {s}): {}",
        shape_summary_paths(count, letters)
    ))
}

/// The paths of [`shape_summary_line`]: the counting tree's alternatives
/// (its top-level `or` forms and tap tree flattened, in script order, as
/// [`row_paths_line`] takes them), an unspendable internal key (a top-level
/// `Const(false)`) left out, joined by "; "; "nobody" when none is left.
pub fn shape_summary_paths(count: crate::paths::Count, letters: &[u8]) -> String {
    use crate::paths::Count;
    let mut alts = Vec::new();
    let mut flat = vec![count];
    while let Some(c) = flat.pop() {
        match c {
            Count::Or(subs) => flat.extend(subs.into_iter().rev()),
            other => alts.push(other),
        }
    }
    let parts: Vec<String> = alts
        .iter()
        .filter(|c| !matches!(c, Count::Const(false)))
        .map(|c| summary_path(c, letters))
        .collect();
    if parts.is_empty() {
        "nobody".to_owned()
    } else {
        parts.join("; ")
    }
}

/// One path of the summary: its words, after "anyone" when it holds no
/// key, hash or `0`, then " now" when it holds no lock but `open`'s.
fn summary_path(c: &crate::paths::Count, letters: &[u8]) -> String {
    let w = summary_words(c, letters);
    let mut out = if summary_has_signer(c) {
        w
    } else if w.is_empty() {
        "anyone".to_owned()
    } else {
        format!("anyone {w}")
    };
    if !summary_has_lock(c) {
        out.push_str(" now");
    }
    out
}

/// Whether `c` holds a lock that `open` did not set.
fn summary_has_lock(c: &crate::paths::Count) -> bool {
    use crate::paths::Count;
    match c {
        Count::Lock { lock, .. } => lock.origin != LockOrigin::Open,
        Count::And(v) | Count::Or(v) | Count::Thresh { subs: v, .. } => {
            v.iter().any(summary_has_lock)
        }
        Count::Key(_) | Count::Multi { .. } | Count::Const(_) | Count::Hash => false,
    }
}

/// Whether `c` holds a key, a hash or a `0` (something other than locks
/// and `1`s).
fn summary_has_signer(c: &crate::paths::Count) -> bool {
    use crate::paths::Count;
    match c {
        Count::Key(_) | Count::Multi { .. } | Count::Hash | Count::Const(false) => true,
        Count::And(v) | Count::Or(v) | Count::Thresh { subs: v, .. } => {
            v.iter().any(summary_has_signer)
        }
        Count::Const(true) | Count::Lock { .. } => false,
    }
}

/// A part of a summary path in words (spec §7 `address`, batch 1).
fn summary_words(c: &crate::paths::Count, letters: &[u8]) -> String {
    use crate::paths::Count;
    let words = |v: &[Count]| -> Vec<String> {
        v.iter()
            .map(|x| summary_words(x, letters))
            .filter(|t| !t.is_empty())
            .collect()
    };
    match c {
        Count::Key(k) => seat_letter(letters, *k),
        Count::Multi { k, keys } => format!(
            "{k} of {}",
            keys.iter()
                .map(|x| seat_letter(letters, *x))
                .collect::<Vec<_>>()
                .join(", ")
        ),
        Count::Thresh { k, subs } if subs.iter().all(|x| matches!(x, Count::Key(_))) => {
            format!("{k} of {}", words(subs).join(", "))
        }
        Count::Thresh { k, subs } => format!("{k} of ({})", words(subs).join(", ")),
        Count::Const(true) => String::new(),
        Count::Const(false) => "nobody".to_owned(),
        Count::Hash => "a hash preimage".to_owned(),
        Count::Lock { lock, .. } if lock.origin == LockOrigin::Open => String::new(),
        Count::Lock { lock, .. } => summary_lock(lock),
        Count::And(subs) => {
            let (locks, rest): (Vec<&Count>, Vec<&Count>) =
                subs.iter().partition(|x| matches!(x, Count::Lock { .. }));
            let part = |v: Vec<&Count>| -> Vec<String> {
                v.into_iter()
                    .map(|x| summary_words(x, letters))
                    .filter(|t| !t.is_empty())
                    .collect()
            };
            let (rest, locks) = (part(rest), part(locks));
            match (rest.is_empty(), locks.is_empty()) {
                (_, true) => rest.join(" and "),
                (true, false) => locks.join(" and "),
                (false, false) => format!("{} {}", rest.join(" and "), locks.join(" and ")),
            }
        }
        Count::Or(subs) => {
            let w = words(subs);
            if w.is_empty() {
                String::new()
            } else {
                format!("({})", w.join(" or "))
            }
        }
    }
}

/// A lock of a summary path: its value in the member's script, in prose
/// (thousands separators).
fn summary_lock(l: &crate::paths::PathLock) -> String {
    match l.kind {
        LockKind::Height => format!("after height {}", tip::fmt_int(i128::from(l.value))),
        LockKind::Time => format!(
            "after time {} ({})",
            tip::fmt_int(i128::from(l.value)),
            tip::format_date(l.value)
        ),
        LockKind::Blocks => format!(
            "{} after each deposit confirms",
            tip::count_noun(i128::from(l.value), "block")
        ),
        LockKind::Seconds => format!(
            "{} after each deposit confirms",
            tip::count_noun(i128::from(l.value) * 512, "second")
        ),
    }
}
````


#### Edit G2: `crates/mr-cli/src/address.rs` (insert-after)

Anchor (exactly once):

````rust
    let addr = render::render_member(&filled, &m, network)?.address(a.change, a.index)?;
````

Insert right after the anchor:

````rust
    // Spec §7 `address` (batch 1, item (1)): on a card with two or more
    // shapes, the shape summary of member (e, s), just before the address
    // line.
    if printed_shape.is_some() {
        r.line(handout::shape_summary_line(
            &shape.label(),
            ev,
            e,
            s,
            &shape_letters(&card, &shape),
            tip,
        )?);
    }
````


#### Edit G3: `crates/mr-cli/src/create.rs` (replace)

Find (exactly once):

````rust
    if describe::internal_key_spendable(&t.descriptor) && policy::row_tunes_lock(&ev) {
        r.warn(describe::TR_KEY_PATH_NOTICE);
    }
````

Replace with:

````rust
    if describe::internal_key_spendable(&t.descriptor) && policy::row_tunes_lock(&ev) {
        // Batch 1, item (2): on a card with two or more shapes the notice names
        // its shape, so each shape's prints once.
        if more.is_empty() {
            r.warn(describe::TR_KEY_PATH_NOTICE);
        } else {
            r.warn(format!("shape 0: {}", describe::TR_KEY_PATH_NOTICE));
        }
    }
````


#### Edit G4: `crates/mr-cli/src/create.rs` (insert-after)

Anchor (exactly once):

````rust
        r.lines(describe::anchor_lines(mev));
````

Insert right after the anchor:

````rust
        // Batch 1, item (2): the horizon line of each later shape with an epoch
        // axis, in its block, as shape 0's.
        if let Some(y) = horizon.filter(|_| b.axis.has_axis()) {
            let hi = guard::e_hi(mev, tip, u32::from(y));
            let cost = guard::scan_cost(hi + 1, mev.slot_count() as u64);
            r.line(format!(
                "horizon: {y} years: the heir's default scan covers epochs 0 … {} ({} descriptors, {})",
                fmt_int(i128::from(hi)),
                fmt_int(i128::from(cost.descriptors)),
                policy::scan_time(cost.descriptors)
            ));
        }
````


#### Edit G5: `crates/mr-cli/src/create.rs` (insert-before)

Anchor (exactly once):

````rust
        r.lines(policy::scan_lines(mev, tip, horizon_years));
````

Insert right before the anchor:

````rust
        // Batch 1, item (2): the taproot key-path notice of a later shape.
        if describe::internal_key_spendable(&x.template.descriptor) && policy::row_tunes_lock(mev) {
            r.warn(format!("shape {}: {}", x.k, describe::TR_KEY_PATH_NOTICE));
        }
````


#### Edit G6: `crates/mr-cli/src/address.rs` (replace)

Find (exactly once):

````rust
        let hot_seat = sc.hot.and_then(|h| {
            card.seat_letters
                .iter()
                .position(|l| *l == h.child_letter)
                .map(|i| i as u8)
        });
````

Replace with:

````rust
        // Batch 1, item (5): the hot seat as the run's shape numbers it (its
        // own `@j`, which the paths below use). A shape the hot seat is not
        // in has no hot path, and its own text (ruled, owner, 2026-10-11).
        let hot_card = sc
            .hot
            .and_then(|h| card.seat_letters.iter().position(|l| *l == h.child_letter));
        let hot_seat = hot_card.and_then(|c| {
            shape
                .seats()
                .iter()
                .position(|x| usize::from(*x) == c)
                .map(|j| j as u8)
        });
        if hot_card.is_some() && hot_seat.is_none() {
            return Err(Failure::fail(handout::no_hot_path_address(shape.index())));
        }
````

#### Edit G7: `crates/mr-cli/src/address.rs` (replace)

Find (exactly once):

````rust
            let paths = handout::row_paths_line(ev, e, s, &card.seat_letters, tip)?;
````

Replace with:

````rust
            let paths = handout::row_paths_line(ev, e, s, &shape_letters(&card, &shape), tip)?;
````

#### Edit G8: `crates/mr-cli/src/address.rs` (append)

Append:

````rust

/// The letter of each of `shape`'s own seats `@j`: its card seat's letter in
/// the seat map (`u8::MAX`, printed `?`, for a seat past the map, which an
/// admitted card never has). The counting tree and the paths name a shape's
/// keys by its own `@j` (spec §3 *Shapes*; batch 1, items (1) and (5)).
fn shape_letters(card: &mr_codec::card::Card, shape: &mr_codec::card::CardShape<'_>) -> Vec<u8> {
    shape
        .seats()
        .iter()
        .map(|c| {
            card.seat_letters
                .get(usize::from(*c))
                .copied()
                .unwrap_or(u8::MAX)
        })
        .collect()
}
````

#### Edit G9: `crates/mr-codec/src/handout.rs` (insert-after)

Anchor (exactly once):

````rust
pub const RETIRED_ADDRESS: &str = "this card is retired: its xpubs are the thief's, and §7a's recipe moves every fund off it; take the destination from a new set or another card (§7a)";
````

Insert right after the anchor:

````rust

/// Spec §7 `address` (batch 1, item (5); ruled, owner, 2026-10-11):
/// `--compromised` at shape `k`, which the hot seat is not in and so has no
/// hot path; neither the compromised nor the retired text.
pub fn no_hot_path_address(k: usize) -> String {
    format!(
        "shape {k} has no hot path: this card's hot key spends no member of it, but this card is compromised (a lost hot child on one of its cold seats, §7a, would be the thief's key there); take the destination from a new set or another card (§7a)"
    )
}
````

### 5.3 Bookkeeping (step B, after GREEN; step C, after the toolkit PR exists)

#### Edit B1: `design/FOLLOWUPS.md` (replace)

Find (exactly once):

````markdown
  - **(1)** the shape summary line of `address` on a K ≥ 2 card (mr-codec `handout::shape_summary_line`, `shape_summary_paths`; mr-cli `address::run`), its rows `b1_summary_paths_forms`, `b1_summary_paths_edges` and the six `b1_address_shape_summary_*` rows; the manual's `mr address` section in lockstep: `owed-to-build`.
````

Replace with:

````markdown
  - **(1)** the shape summary line of `address` on a K ≥ 2 card (mr-codec `handout::shape_summary_line`, `shape_summary_paths`; mr-cli `address::run`), its rows `b1_summary_paths_forms`, `b1_summary_paths_edges` and the six `b1_address_shape_summary_*` rows; the manual's `mr address` section in lockstep: `resolved <GREEN>` (RED `<RED>`; the manual half with (3)'s toolkit PR).
````


#### Edit B2: `design/FOLLOWUPS.md` (replace)

Find (exactly once):

````markdown
  - **(2)** FOLLOWUPS `mr-final-sweep-shape0-notices` (mr-cli `create::run_numbered`), rows `b1_create_tr_notice_each_shape`, `b1_create_tr_notice_later_shape_only`, `b1_create_horizon_line_each_shape`; the manual's `create` *Shapes* section in lockstep: `owed-to-build`.
````

Replace with:

````markdown
  - **(2)** FOLLOWUPS `mr-final-sweep-shape0-notices` (mr-cli `create::run_numbered`), rows `b1_create_tr_notice_each_shape`, `b1_create_tr_notice_later_shape_only`, `b1_create_horizon_line_each_shape`; the manual's `create` *Shapes* section in lockstep: `resolved <GREEN>` (RED `<RED>`; the manual half with (3)'s toolkit PR).
````


#### Edit B3: `design/FOLLOWUPS.md` (replace)

Find (exactly once):

````markdown
- **Status:** `owed-to-build` (FOLLOWUPS `mr-batch-1` (2): the notice once per qualifying shape, "shape <k>: " first on a K ≥ 2 card, and the horizon line in each later shape's block that has an epoch axis)
````

Replace with:

````markdown
- **Status:** `resolved <GREEN>` (RED `<RED>`; FOLLOWUPS `mr-batch-1` (2): the notice once per qualifying shape, "shape <k>: " first on a K ≥ 2 card, and the horizon line in each later shape's block that has an epoch axis; plan `design/PLAN_build_batch-1.md`)
````


#### Edit B4: `design/FOLLOWUPS.md` (replace)

Find (exactly once):

````markdown
  - **(5)** FOLLOWUPS `mr-address-compromised-shape-seats` (owner, 2026-10-11: in this batch): mr-cli `address::run`'s `--compromised` branch decides the hot seat and the row-paths letters in the run's shape (`address::shape_letters`), rows `b1_address_compromised_later_shape_letters`, `b1_address_compromised_later_shape_hot_seat`, `b1_address_compromised_shape_without_hot_seat`: `owed-to-build`.
````

Replace with:

````markdown
  - **(5)** FOLLOWUPS `mr-address-compromised-shape-seats` (owner, 2026-10-11: in this batch): mr-cli `address::run`'s `--compromised` branch decides the hot seat and the row-paths letters in the run's shape (`address::shape_letters`), rows `b1_address_compromised_later_shape_letters`, `b1_address_compromised_later_shape_hot_seat`, `b1_address_compromised_shape_without_hot_seat`: `resolved <GREEN>` (RED `<RED>`).
````

#### Edit B5: `design/FOLLOWUPS.md` (replace)

Find (exactly once):

````markdown
- **Status:** `owed-to-build` (FOLLOWUPS `mr-batch-1` (5); measured on master with the plan's rows: the three cards of the plan's §2 item (5) table print the wrong letters or the wrong refusal at slot 1)
````

Replace with:

````markdown
- **Status:** `resolved <GREEN>` (RED `<RED>`; FOLLOWUPS `mr-batch-1` (5): `address::run`'s `--compromised` branch in the run's shape, `address::shape_letters`; plan `design/PLAN_build_batch-1.md`)
````

#### Edit C1: `design/FOLLOWUPS.md` (replace)

Find (exactly once):

````markdown
  - **(3)** the toolkit lint's root-shaped step and its self-test (FOLLOWUPS `mr-published-roots-manual-lint`; toolkit only): `owed-to-build`.
````

Replace with:

````markdown
  - **(3)** the toolkit lint's root-shaped step and its self-test (FOLLOWUPS `mr-published-roots-manual-lint`; toolkit only): built in bg002h/mnemonic-toolkit PR <TKPR> (`<TKSHA>`), `resolved` when it merges.
````


#### Edit C2: `design/FOLLOWUPS.md` (replace)

Find (exactly once):

````markdown
  - **(4)** the no-role row of "When create refuses a root": spec, `root_procedures.in` (`mr --help`) and `design/PROCEDURES_refugium_root_mode.md` changed in the spec PR; the toolkit manual's copy of the table in lockstep: `owed-to-build`.
````

Replace with:

````markdown
  - **(4)** the no-role row of "When create refuses a root": spec, `root_procedures.in` (`mr --help`) and `design/PROCEDURES_refugium_root_mode.md` changed in the spec PR; the toolkit manual's copy of the table in lockstep: the toolkit copy built in bg002h/mnemonic-toolkit PR <TKPR> (`<TKSHA>`), `resolved` when it merges.
````


#### Edit C3: `design/FOLLOWUPS.md` (replace)

Find (exactly once):

````markdown
- **Status:** `owed-to-build` (FOLLOWUPS `mr-batch-1` (3); closes here and in the toolkit entry together)
````

Replace with:

````markdown
- **Status:** `owed-to-build` (FOLLOWUPS `mr-batch-1` (3); built in bg002h/mnemonic-toolkit PR <TKPR> (`<TKSHA>`), `resolved` here and in the toolkit entry when it merges)
````


#### Edit C4: `design/FOLLOWUPS.md` (replace)

Find (exactly once):

````markdown
- **Why deferred:** spec text first; the build follows (after the PR 76 readings build and the create-speed build).
- **Status:** `open`
````

Replace with:

````markdown
- **Why deferred:** spec text first; the build follows (after the PR 76 readings build and the create-speed build).
- **Status:** `open` (built: (1), (2) and (5) in this repo; (3), (4) and the manual halves in bg002h/mnemonic-toolkit PR <TKPR>, closed when it merges)
````


### 5.4 Toolkit (bg002h/mnemonic-toolkit, `origin/master` `4d703bb4` when written; step T, `--root` the toolkit worktree)

#### Edit T1: `docs/manual/src/40-cli-reference/45-mr.md` (insert-after)

Anchor (exactly once):

````markdown
card of two or more shapes every other stdout line begins `shape k:` unless it carries the
label, and the `mr current` command a refusal prints carries `--shape k`.
````

Insert right after the anchor:

````markdown

On such a card every run that prints an address prints, just before the address line, the
shape summary of the member, for example ``shape 2 (id 3f2a9c01) spending paths at (0, 0): 3
of B, C, E, D, F now; H 65,535 blocks after each deposit confirms; G after height
1,260,000``: each spending path's keys by seat letter (``2 of B, C, E`` for a threshold,
``A and B`` for both), then its locks with this member's own values (``after height <h>``,
``after time <t> (<date>)``, ``<n> blocks after each deposit confirms``, ``<n> seconds after
each deposit confirms``), and ``now`` for a path with no lock. It describes that member alone
and compares no shapes; a one-shape card and a refused run print none.
````


#### Edit T2: `docs/manual/src/40-cli-reference/45-mr.md` (insert-after)

Anchor (exactly once):

````markdown
appears in shapes 0 and 1``); cold seats are in any number. Shapes need the path convention.
````

Insert right after the anchor:

````markdown

On a card of several shapes, `--horizon`'s ``horizon: <y> years: the heir's default scan covers
…`` line is in the block of every shape that has an epoch axis, and a `tr()` shape whose
internal key is spendable and whose table adds or tunes a lock gets its own taproot notice,
``warning: shape <k>: the internal key can spend every member of this set at once, whatever
the locks; this row constrains only the script paths`` (on a one-shape card the notice reads
without the shape prefix).
````


#### Edit T3: `docs/manual/src/40-cli-reference/45-mr.md` (insert-after)

Anchor (exactly once):

````markdown
| The mask refusal ("is co-signer …'s, and root N's mask lists L") | 3, then 5, 6 |
````

Insert right after the anchor:

````markdown
| The mask refusal, no-role ("is in no role, and root N's mask lists L") | 3, then 5, 6 |
````


#### Edit T4: `docs/manual/tests/lint.sh` (insert-after)

Anchor (exactly once):

````bash
#   6. index bidirectional (\index{X} markers ↔ 69-index-table.md entries)
````

Insert right after the anchor:

````bash
#   7. root-shaped (no root-shaped text in 45-mr.md: tests/root-shaped.sh, after
#      its self-test tests/root-shaped-test.sh)
````


#### Edit T5: `docs/manual/tests/lint.sh` (replace)

Find (exactly once):

````bash
step "1/6 markdownlint"
````

Replace with:

````bash
step "1/7 markdownlint"
````


#### Edit T6: `docs/manual/tests/lint.sh` (replace)

Find (exactly once):

````bash
step "2/6 cspell"
````

Replace with:

````bash
step "2/7 cspell"
````


#### Edit T7: `docs/manual/tests/lint.sh` (replace)

Find (exactly once):

````bash
step "3/6 lychee"
````

Replace with:

````bash
step "3/7 lychee"
````


#### Edit T8: `docs/manual/tests/lint.sh` (replace)

Find (exactly once):

````bash
step "4/6 flag-coverage"
````

Replace with:

````bash
step "4/7 flag-coverage"
````


#### Edit T9: `docs/manual/tests/lint.sh` (replace)

Find (exactly once):

````bash
step "5/6 glossary-coverage"
````

Replace with:

````bash
step "5/7 glossary-coverage"
````


#### Edit T10: `docs/manual/tests/lint.sh` (replace)

Find (exactly once):

````bash
step "6/6 index bidirectional"
````

Replace with:

````bash
step "6/7 index bidirectional"
````


#### Edit T11: `docs/manual/tests/lint.sh` (insert-before)

Anchor (exactly once):

````bash
if [ "$fail" -ne 0 ]; then
````

Insert right before the anchor:

````bash
# 7. root-shaped text
#
# Refugium spec §5c *Root mode*, "Published roots" (batch 1, item (3)): the
# `mr` chapter shows no root at all, so any root-shaped text in it fails: a
# run of 22 or more BIP-39 English words (or their four-letter prefixes), 237
# or more coin flips, 92 or more dice rolls, or an ms1 string of a 32-byte
# secret. The rules, and what they
# do not cover, are in tests/root-shaped.sh; its self-test runs first, so a
# scanner that cannot fail fails here.
step "7/7 root-shaped"
MR_CHAPTER="$SRC_DIR/40-cli-reference/45-mr.md"
if ! bash "$TESTS_DIR/root-shaped-test.sh"; then
  err "tests/root-shaped-test.sh failed: the root-shaped scanner is broken"
elif [ ! -f "$MR_CHAPTER" ]; then
  err "$MR_CHAPTER missing: the root-shaped check has nothing to scan"
else
  bash "$TESTS_DIR/root-shaped.sh" "$MR_CHAPTER" \
    || err "root-shaped text in $(basename "$MR_CHAPTER"): the chapter shows no root; use a placeholder (ROOT, PASS, MR1_CARD)"
fi

````


#### Edit T12: `docs/manual/tests/root-shaped.sh` (append)

Append (to the file `touch`ed in step 4, empty):

````bash
#!/usr/bin/env bash
# tests/root-shaped.sh FILE...
#
# Refuses ROOT-SHAPED text in each FILE (refugium spec §5c *Root mode* and
# §7 `mr root` / `mr child`: every form in which a root, or the draws that
# make one, can be typed or printed). Exit 1, one `[root-shaped] FAIL:` line
# per finding; exit 0 when no FILE holds any. The forms, and the rule for each:
#
#   W  a run of 22 or more consecutive BIP-39 English words: a root's 24
#      words (`mr root` prints them; `mr child` and `create --root -` read
#      them) and the 22 pill draws of `mr root --from pills`. A word is a
#      maximal run of ASCII letters, compared lower-cased with
#      tests/bip39-english.txt; it counts when it is in the list or, being
#      exactly four letters, is the first four letters of a list word (`mr`
#      reads a word's unique four-letter prefix as the word, so
#      `aban abil ...` is a root as typed); any other character (space,
#      newline, punctuation, digit, markdown) separates words and never ends
#      a run; only a word that does not count ends it.
#   C  237 or more coin flips: characters H, T, 1, 0 (`mr root --from
#      coins` reads exactly 237, H/T or 1/0, whitespace ignored). Spaces,
#      tabs, carriage returns and line ends inside the run are skipped;
#      any other character ends it.
#   D  92 or more dice rolls: digits 1 to 6 (`mr root --from dice` reads at
#      least 92, whitespace ignored), whitespace skipped as for C.
#   M  a root's ms1 string: `ms1` followed by 72 or more bech32 data
#      characters (`qpzry9x8gf2tvdw0s3jn54khce6mua7l`), either case, after
#      deleting spaces, tabs and `-` within the line (a 32-byte ms1 string
#      is 75 characters, `ms1` included; `mr child` and `create --root -`
#      read it, `create` prints it).
#
# NOT covered: a form split by a character other than those skipped (a
# coin run inside a markdown table cell, `|` between flips; a word run is
# never split this way); an ms1 string broken across lines; a root given
# as hex entropy (no `mr` verb reads one); a root's words in a language
# other than English (`mr` reads English only).
set -euo pipefail
here=$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)
LIST="$here/bip39-english.txt"
WANT_SHA=2f5eed53a4727b4bf8880d8f3f199efc90e58503646d9ff8eff3a2ed3b24dbda
got=$(sha256sum "$LIST" | cut -d' ' -f1)
if [ "$got" != "$WANT_SHA" ]; then
  printf '[root-shaped] FAIL: %s is not the BIP-39 English list (sha256 %s)\n' "$LIST" "$got" >&2
  exit 1
fi
fail=0
for f in "$@"; do
  out=$(awk -v listfile="$LIST" -v name="$f" '
    BEGIN {
      while ((getline w < listfile) > 0) { ok[w] = 1; pfx[substr(w, 1, 4)] = 1 }
      wr = 0; cr = 0; dr = 0; wrep = 0; crep = 0; drep = 0
    }
    {
      line = $0
      # W: words
      n = split(tolower(line), t, /[^a-z]+/)
      for (i = 1; i <= n; i++) {
        if (t[i] == "") continue
        if ((t[i] in ok) || (length(t[i]) == 4 && (t[i] in pfx))) {
          if (wr == 0) { ws = NR; wrep = 0 }
          wr++
          if (wr >= 22 && !wrep) { printf "%s:%d: W: a run of 22 or more BIP-39 English words (a root'\''s 24 words or 22 pill draws)\n", name, ws; wrep = 1 }
        } else wr = 0
      }
      # C and D: characters
      L = length(line)
      for (i = 1; i <= L; i++) {
        c = substr(line, i, 1)
        if (c == " " || c == "\t" || c == "\r") continue
        if (index("HT10", c)) {
          if (cr == 0) { cs = NR; crep = 0 }
          cr++
          if (cr >= 237 && !crep) { printf "%s:%d: C: 237 or more coin flips (H, T, 1, 0)\n", name, cs; crep = 1 }
        } else cr = 0
        if (index("123456", c)) {
          if (dr == 0) { ds = NR; drep = 0 }
          dr++
          if (dr >= 92 && !drep) { printf "%s:%d: D: 92 or more dice rolls (1 to 6)\n", name, ds; drep = 1 }
        } else dr = 0
      }
      # M: ms1 strings
      m = tolower(line); gsub(/[ \t-]/, "", m)
      if (m ~ /ms1[qpzry9x8gf2tvdw0s3jn54khce6mua7l][qpzry9x8gf2tvdw0s3jn54khce6mua7l]*/) {
        while (match(m, /ms1[qpzry9x8gf2tvdw0s3jn54khce6mua7l]+/)) {
          if (RLENGTH >= 75) { printf "%s:%d: M: an ms1 string of a 32-byte secret (a root'\''s ms1 string)\n", name, NR; break }
          m = substr(m, RSTART + RLENGTH)
        }
      }
    }
  ' "$f")
  if [ -n "$out" ]; then
    while IFS= read -r l; do printf '[root-shaped] FAIL: %s\n' "$l" >&2; done <<<"$out"
    fail=1
  fi
done
exit "$fail"
````


#### Edit T13: `docs/manual/tests/root-shaped-test.sh` (append)

Append (to the file `touch`ed in step 4, empty):

````bash
#!/usr/bin/env bash
# tests/root-shaped-test.sh — the self-test of tests/root-shaped.sh.
#
# Every root-shaped input below is GENERATED here (repeated or alternating
# draws, never a real root, and never written to the repo); each rule is
# tested at its threshold and one below it, and a page of the placeholders
# the `mr` chapter uses must pass. Exit 0 when every case behaves, else 1.
set -euo pipefail
here=$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)
SCAN="$here/root-shaped.sh"
dir=$(mktemp -d)
trap 'rm -rf "$dir"' EXIT
bad=0
n=0
rep() { local s=$1 n=$2 out='' i; for ((i = 0; i < n; i++)); do out+="$s"; done; printf '%s' "$out"; }
# expect NAME WANT(pass|W|C|D|M) TEXT
expect() {
  n=$((n + 1))
  local name=$1 want=$2 f="$dir/$1.md" rc=0 msg
  printf '%s\n' "$3" >"$f"
  msg=$(bash "$SCAN" "$f" 2>&1) || rc=$?
  if [ "$want" = pass ]; then
    [ "$rc" = 0 ] || { printf '[root-shaped-test] %s: want pass, got exit %s: %s\n' "$name" "$rc" "$msg" >&2; bad=1; }
  else
    [ "$rc" = 1 ] && grep -q -- ": $want: " <<<"$msg" \
      || { printf '[root-shaped-test] %s: want a %s refusal, got exit %s: %s\n' "$name" "$want" "$rc" "$msg" >&2; bad=1; }
  fi
}
# Placeholders: what the chapter writes where a root would go.
expect placeholders pass 'Type ROOT, an empty line, then PASS twice: `mr child --network testnet MR1_CARD`.
seed letters: A: abandon … avocado; B: avoid … cable
the root as `ms1…` or <24 words>; flips `HTHT…` (237 of them); rolls `1 6 2 …`
`ms10entrsqq9…` is the start of an ms1 string, never a whole one'
# W: 21 words pass, 22 fail; a numbered 24-word phrase over several lines fails;
# 22 four-letter prefixes (`abil`, which `mr` reads as `ability`) fail.
expect words-21 pass "$(rep 'abandon ' 21)"
expect words-22 W "$(rep 'abandon ' 22)"
expect words-24-numbered W "$(for i in $(seq 1 24); do printf '%d. ability\n' "$i"; done)"
expect words-upper W "$(rep 'Abandon ' 22)"
expect words-22-prefixes W "$(rep 'abil ' 22)"
# C: 236 flips pass, 237 fail; grouped over lines; mixed H/T with 1/0.
expect coins-236 pass "$(rep H 236)"
expect coins-237 C "$(rep H 237)"
expect coins-grouped C "$(for i in $(seq 1 47); do printf 'HTHTH '; [ $((i % 8)) = 0 ] && printf '\n'; done; printf 'HT')"
expect coins-mixed C "$(rep 'H1T0' 59)H"
# D: 91 rolls pass, 92 fail; grouped.
expect dice-91 pass "$(rep 3 91)"
expect dice-92 D "$(rep 3 92)"
expect dice-grouped D "$(rep '12345 6 ' 16)1234"
# M: ms1 + 71 characters passes, + 72 fails; grouped by 5 with spaces; upper case.
expect ms1-74 pass "ms1$(rep q 71)"
expect ms1-75 M "ms1$(rep q 72)"
expect ms1-grouped M "ms10e $(rep 'qqqqq ' 14)qq"
expect ms1-upper M "MS1$(rep Q 72)"
if [ "$bad" = 0 ]; then printf '[root-shaped-test] OK: %d cases\n' "$n"; fi
exit "$bad"
````


#### Edit T14: `design/FOLLOWUPS.md` (replace)

Find (exactly once):

````markdown
- **What:** the chapter prints no root at all: `mr` refuses the spec's own vectors (published roots are refused on every network) and the fixture roots must not appear in the manual, so every root-bearing example is a placeholder (`MR1_CARD`, `ROOT`, `PASS`) or a text with `<n>`. A scan of the chapter at the FI-12 commit found no 24-word run and no 237-character H/T string. The lint's refusal of an `mr root` example input or a letter-A 24-word phrase whose tail is not in `PUBLISHED_TEST_TAILS` is not built: it needs mr-codec's tails and the BIP-39 list, which `lint.sh` does not have.
- **Why deferred:** the check wants `mr` itself (a `mr`-side scan of the manual, or a tails file the lint reads); owed with the refugium side's decision on where the list lives.
- **Status:** `open`
````

Replace with:

````markdown
- **What:** (refugium spec "Batch 1", item (3); ruled, owner, 2026-10-11, option 1, replacing the tails reading) the chapter shows no root at all, and `lint.sh` step 7 refuses any root-shaped text in it: a run of 22 or more BIP-39 English words, each whole or as its unique four-letter prefix (a root's 24 words, or 22 pill draws), 237 or more coin flips (`H`, `T`, `1`, `0`), 92 or more dice rolls (`1` to `6`), whitespace inside a run of flips or rolls skipped, or an ms1 string of a 32-byte secret (`ms1` and 72 or more bech32 characters). There is no `PUBLISHED_TEST_TAILS` allow-list and no tails file shared with the refugium repo. The rules and what they do not cover are in `docs/manual/tests/root-shaped.sh`; its self-test `root-shaped-test.sh` (17 cases, every root-shaped input generated, none committed) runs first; the BIP-39 English list `docs/manual/tests/bip39-english.txt` is pinned by SHA-256.
- **Why deferred:** n/a: built.
- **Status:** `resolved` (this repo's batch 1 manual PR; the refugium entry closes with it)
````


## 6. Stop and ask

Stop, write what you saw in the status file, and ask Brian (never choose)
when:

- step 0 finds a cited function missing or moved into another file, an
  edit that does not apply, a quote check that is not clean, a red
  baseline, or the readings build not merged;
- a RED or GREEN count, or a failure reason, differs from §4's;
- `cargo fmt --check` reports a diff after an edit step (the blocks are
  formatted at this plan's base; a reformat means the code around them
  moved);
- a summary line prints on a one-shape card, on stderr, or more than once
  in a run; or the J3 row's letters differ from §2's (the `@j` mapping);
- the toolkit chapter's anchors moved, the word list's hash differs, or
  the chapter fails the scan (a root-shaped text already there is a finding
  for Brian, never something to rewrite silently);
- any change seems needed outside §5's blocks.

## 7. Gate coverage

Run by the plan's author on 2026-10-11 (re-run after item (5), the
rulings and the ruled no-hot-path text were added) at base `69014623` with this PR's spec, FOLLOWUPS,
`root_procedures.in` and procedures-doc changes applied, toolchain 1.85.0
(`clippy 0.1.85 (4d91de4e48 2025-02-17)`), with `scripts/plan-edits.py`
taken from PR 79's head (`plan/fold-i-readings`), in a scratch worktree
off `/tmp` (`/scratch/code/shibboleth/mr-spec-batch-1-gate`):

- **Every edit block applied by the script, as §4 runs them:** step 0's
  checks (R 6 apply; G: G2 to G9 apply, G1 fails as expected before R; B
  5 apply); step R `applied 6 edit(s) of step R to 6 file(s)`; the step 1
  TRACE script, run verbatim from this file, with a one-line stand-in for
  the readings build's `**Spec PR 76 build**` paragraph (removed after):
  Total 3,028 → 3,042 (P 1,245 → 1,248, W 135 → 137, O 623 → 632), the
  paragraph placed right after the stand-in; step G `applied 9 edit(s) of
  step G to 3 file(s)`; step B (`applied 5 edit(s)`) and the `sed`; step C
  (`applied 4 edit(s)`).
- **Compiled and run:** RED `14 tests run: 2 passed, 12 failed` (the two
  absence rows pass; the reasons as §4 says; item (5)'s rows fail with
  master's texts of §2's table, the no-hot-seat row at slot 0 with the
  compromised text where the no-hot-path text is due); a first draft of
  G6 failed `cargo fmt --check` and was reformatted; GREEN `14 tests run: 14
  passed`; the whole suite after B/C `3724 tests run: 3724 passed, 32
  skipped` (master's suite plus the 14 new rows); `cargo test --doc` ok;
  `cargo fmt --check` clean after R and after G; `cargo clippy --locked
  --all-targets -- -D warnings` clean; vendor freshness OK.
- **Measured, not computed by hand:** every expected summary line of §2
  (the five-shape card, the epoch-1 values, J3's mapping), both horizon
  lines (each equal to a one-shape card's line for the same template and
  delta on master's binary), and item (5)'s table (master's column by
  running the rows on master's code; the build's by running them on G).
- **TRACE quote check:** clean on this PR's spec (`3649 … 0 new, 192
  allowlisted; 0 stale`); with the 14 B1 rows of R6 added, `3663 rows …
  3043 quote spec text … 0 new`: every B1 quote is in the spec as this PR
  writes it. This PR strands no TRACE row, so it adds no allowlist entry.
- **Item (4):** `fi_help_prints_the_thirteen_procedures_word_for_word`
  fails with the spec row alone and passes with `root_procedures.in`'s
  row; with both, the 22 tests of `fi10_pointer` pass.
- **Toolkit (on an extract of its `origin/master` `4d703bb4`):** step T
  `applied 14 edit(s) of step T to 5 file(s)`; the scanner's self-test `OK:
  16 cases` (17 since review r1's fold, below), under `gawk` and `gawk --posix`; the chapter scan exit 0;
  markdownlint, cspell and lychee on the chapter exit 0 (a first draft of
  T2 failed MD038 and was fixed); `bash -n tests/lint.sh` clean; the whole
  `lint.sh` with the new step: step 7 passes, and its other failures (12
  `FAIL` lines: lychee, stale `mk` markers against the newer local `mk`)
  are the same set as on the unmodified extract. Each scanner threshold
  was mutated by one (and the whitespace skip removed): the self-test
  failed every time. The word list's SHA-256 equals bitcoin/bips
  `bip-0039/english.txt`'s (fetched 2026-10-11) and the bip39 2.2.2
  crate's list.

**Re-run after review r1's fold** (2026-10-11, at this PR's fold of
I1 to I3, in a throwaway worktree off `/tmp`, with the same stand-ins;
§4's `sh` blocks extracted
from this file and run in order, leaving out only the worktree, commit,
push and regtest lines):

- **Step 0 in the new order:** the baseline ran before the `touch`, while
  neither new test file existed: `base exit 0`, `3710 tests run: 3710
  passed, 32 skipped`. The readings-build markers printed `0` and `0`
  on master `69014623` and on this PR.
  After PR 79's own R, G and B edits were applied to master, they printed
  `1` and `1`. With the stand-ins they printed `1` and `1`.
- **RED, GREEN, close:** RED `14 tests run: 2 passed, 12 failed`; GREEN
  `14 tests run: 14 passed`; after step B, `3724 tests run: 3724 passed,
  32 skipped`. doc, fmt, clippy `-D warnings`, vendor freshness and both
  quote-check scripts exit 0.
- **Toolkit at `0636f149`:** step T `applied 14 edit(s) of step T to 5
  file(s)`; `[root-shaped-test] OK: 17 cases` under `gawk` and `gawk
  --posix`; the chapter scan exit 0, with the longest word run (four-letter
  prefixes counted) 8 of 22. With the old W test, the self-test fails
  `words-22-prefixes`. `make -C docs/manual lint` (MD, MK and MS from
  `/scratch/cache/ci-tools/bin`, MR_BIN unset) exits 0 with step `7/7
  root-shaped`.

**Not covered by this gate:** the Core regtest rows (unchanged code paths;
the build runs them); the readings build's effect on any
anchor (step 0 re-checks every block against the real base); the real
`gh` PR steps; the reviewer's brief (prose); and the plan's prose against
its blocks beyond the runs above.

## 8. Addendum: review r1 I-1 (the summary never states a stronger condition than the script)

**What this is.** The build plan for the code fold of whole-diff review r1
of this build, Important I-1 (`design/agent-reports/whole-diff-mr-batch-1-r1.md`
on `build/batch-1`), as ruled by the owner on 2026-10-12 ("Yes" to the
rule and the route of `design/agent-reports/batch-1-I1-design-advice.md`,
same branch). The spec text came first, in the spec PR "spec: batch 1
summary line never overstates (r1 I-1)", which also adds this section:
spec §7 `address` *Shape summary*, "Each path is simplified first", and
the §4 status entry "Batch 1 build review r1 I-1" with its two Build
impact items (FOLLOWUPS `mr-batch-1-i1`). The fold runs on `build/batch-1`
(PR 86), in its worktree `/scratch/code/shibboleth/mr-batch-1-build`,
**after that spec PR has merged into master**, by one implementer (Sonnet,
high effort) with no independent judgement: every file change is an edit
block of §8.5, applied by `scripts/plan-edits.py`; never edit a file by
hand. §1's toolchain, §4's shell rules (POSIX shell, capture each gate run
once under `target/gate/`) and §6's stop-and-ask rules hold here too.
Where the advice and r1's fix wording differ, the advice is followed (its
four points of disagreement); review r1 M-1 (the "nobody" rendering) is
**not** in scope and stays deferred.

### 8.1 The rule (spec §7 `address`)

After the paths are taken apart (unchanged: top-level `Count::Or` nodes
flattened in script order), each path goes through one pure pass,
`handout::summary_simplify(Count) -> Count`, before the top-level
`Count::Const(false)` filter and before `summary_path`:

| Node (after its parts are simplified, innermost first) | Becomes |
|---|---|
| `Lock`, origin `LockOrigin::Open` | `Const(true)` |
| `And(subs)` | `subs` without `Const(true)` parts; none left: `Const(true)`; one left: that part; else `And(rest)` |
| `Or(subs)` | `Const(true)` when any part is `Const(true)`; else `Or(subs)` (no part is dropped; a `0` stays) |
| `Thresh { k, subs }`, m parts `Const(true)` | m ≥ k: `Const(true)`; else the other parts: one left: that part; else `Thresh { k: k − m, subs: rest }` |
| `Key`, `Multi`, `Const(_)`, `Hash`, any other `Lock` | itself |

A path that is `Const(false)` after the pass is left out by the existing
filter (so a path such as `and(<open>, 0)` gives no path, as the
unspendable key does). `summary_words`, `summary_path`,
`summary_has_lock`, `summary_has_signer`, `row_paths_line` and
`count_words` are unchanged. §2's table still holds; its rows `Const(true)`
and `Lock`, origin `LockOrigin::Open` are now reached only as a whole path,
after `summary_simplify`, and its `Thresh` and `Or` rows apply to the
simplified parts (so a `thresh` left with keys alone reads `<k> of <L>,
<L>, …`, without parentheses). Miniscript keeps 1 ≤ k ≤ n, so a `thresh`
left with one part has k − m = 1: no new error case.

### 8.2 Expected output, measured

The codec rows (one test, `b1_summary_open_part_simplified` in
`crates/mr-codec/tests/b1_summary.rs`, letters A, B, C for seats 0, 1, 2;
`<open>` = `lock_of(Blocks, 1, LockOrigin::Open)`, `<open h>` =
`lock_of(Height, 1, LockOrigin::Open)`). "Before" is what `build/batch-1`
prints (measured at RED); rows 9 to 11 are regression guards that pass
before and after. Rows 1 to 11 are the advice's §5 table; rows 12 and 13
are added by this plan (§8.3).

| # | Count | After (asserted) | Before |
|---|---|---|---|
| 1 | `and[key(0), or[key(1), <open>]]` | `A now` | `A and (B) now` |
| 2 | `Thresh{2, [key(0), key(1), or[Const(false), <open>]]}` | `1 of A, B now` | `2 of (A, B, (nobody)) now` |
| 3 | `Thresh{3, [key(0), key(1), key(2), <open>]}` | `2 of A, B, C now` | `3 of (A, B, C) now` |
| 4 | `Thresh{2, [key(0), Const(true), Const(true)]}` | `anyone now` | `2 of (A) now` |
| 5 | `Thresh{2, [key(0), <open>]}` | `A now` | `2 of (A) now` |
| 6 | `Thresh{2, [key(0), <open>, lock(Height, 1_260_000)]}` | `1 of (A, after height 1,260,000)` | `2 of (A, after height 1,260,000)` |
| 7 | `and[key(0), or[lock(Height, 1_260_000), <open h>]]` | `A now` | `A and (after height 1,260,000)` |
| 8 | `and[key(2), or[key(0), Thresh{2, [key(1), <open>, Const(true)]}]]` | `C now` | `C and (A or 2 of (B)) now` |
| 9 | `or[key(0), <open>]` | `A now; anyone now` | same |
| 10 | `and[key(0), or[key(1), Const(false)]]` | `A and (B or nobody) now` | same |
| 11 | `and[or[key(0), key(1)], <open>]` | `(A or B) now` | same |
| 12 | `or[key(0), and[<open>, Const(false)]]` | `A now` | `A now; nobody now` |
| 13 | `Thresh{2, [<open>, lock(Height, 1_260_000)]}` | `anyone after height 1,260,000` | `anyone 2 of (after height 1,260,000)` |

The CLI rows (`crates/mr-cli/tests/b1_items.rs`), each on a two-shape
card made by the existing `hot_card(J4_SHAPE_1, <shape 1>, <rows>,
"B,D,hot", &["--hot-cold-seed"])` (shape 1's own @0, @1 are card seats @0
(B) and @1 (D)), read by `address --shape 1 … --epoch 0 --slot <s>
--index 0` (the new helper `summary_at`, seeds B and D; `--open-slot` at
slot 1). The labels are built from the decoded card; measured, they are
`shape 1 (id 3162b1a6)` and `shape 1 (id 67f86344)`:

| Row | Shape 1, its slot 1 row | At (0, 0) | At (0, 1), before | At (0, 1), after |
|---|---|---|---|---|
| `b1_address_shape_summary_open_or` | `wsh(and_v(v:pk(@0),or_d(pk(@1),older(52560))))`, `keep open` | `B and (D or 52,560 blocks after each deposit confirms)` | `B and (D) now` | `B now` |
| `b1_address_shape_summary_open_thresh` | `wsh(thresh(2,pk(@0),s:pk(@1),sln:older(52560)))`, `open` | `2 of (B, D, (nobody or 52,560 blocks after each deposit confirms))` | `2 of (B, D, (nobody)) now` | `1 of B, D now` |

The "before" column reproduces r1's probes (r1 printed `B and (C) now` on
its own card, whose second seat was lettered C; this card letters it D).

### 8.3 Decisions this addendum made (implementation only)

1. **One codec test, every row checked.** `b1_summary_open_part_simplified`
   collects every row whose output differs and fails once, listing them
   by number, so RED shows each failing row (the advice asks RED to show
   rows 1 to 8 failing; one `assert_eq!` per row would stop at row 1).
2. **Rows 12 and 13** are added to the advice's eleven: row 12 pins that
   the pass runs before the `Const(false)` filter (the advice's call
   site), row 13 that a `thresh` left with one lock is that lock (it reads
   `anyone …` and has no ` now`).
3. **Both CLI rows also assert slot 0**, where nothing is open, so the
   line there is pinned unchanged.
4. **The CLI fixture** is `hot_card` with `J4_SHAPE_1` as shape 0 (the
   hot seat @2 must be in shape 0's template) and `--hot-cold-seed` (shape
   1 puts seat @0 in a two-key path while shape 0 lets it spend alone;
   without the flag `create` refuses). Measured to reproduce r1's
   defect before the fold (§8.2).
5. **TRACE:** the three rows join phase B1 (14 to 17 rows, O 9 to 12); no
   new phase row. The count paragraph is written at bookkeeping (step H,
   with the commit hashes), the counts at RED.
6. **SPEC_ERRATA:** one entry, "Batch 1 build: review r1 I-1", appended at
   bookkeeping (the advice's route).
7. **The toolkit manual** gets one replaced paragraph (edit K1, `--root`
   the toolkit worktree), and FOLLOWUPS `mr-batch-1-i1` (2) is resolved by
   its commit (step L).

### 8.4 Steps

The row filters used below:

```sh
ROWS_I1='test(/(^|::)(b1_summary_open_part_simplified|b1_address_shape_summary_open_or|b1_address_shape_summary_open_thresh)$/)'
ROWS_B1='test(/(^|::)(b1_summary_paths_forms|b1_summary_paths_edges|b1_summary_open_part_simplified|b1_address_shape_summary_presets|b1_address_shape_summary_card_seats|b1_address_shape_summary_member_values|b1_address_shape_summary_default_shape|b1_address_shape_summary_one_shape_none|b1_address_shape_summary_not_on_refusal|b1_address_shape_summary_open_or|b1_address_shape_summary_open_thresh|b1_create_tr_notice_each_shape|b1_create_tr_notice_later_shape_only|b1_create_horizon_line_each_shape|b1_address_compromised_later_shape_letters|b1_address_compromised_later_shape_hot_seat|b1_address_compromised_shape_without_hot_seat)$/)'
```

#### Step I0: base, re-check before the fold

```sh
cd /scratch/code/shibboleth/mr-batch-1-build
export PATH=$HOME/.rustup/toolchains/1.85.0-x86_64-unknown-linux-gnu/bin:$HOME/.cargo/bin:$PATH
cargo clippy --version
git status --short
git fetch origin
git rev-parse HEAD origin/build/batch-1
git merge --no-edit origin/master
grep -c 'path is simplified first\*\*' design/SPEC_refugium_mr1.md
grep -c '^### `mr-batch-1-i1` ' design/FOLLOWUPS.md
grep -c '^## 8\. Addendum: review r1 I-1' design/PLAN_build_batch-1.md
grep -c 'fn summary_simplify' crates/mr-codec/src/handout.rs
mkdir -p target/gate
cargo nextest run --locked > target/gate/i1-base.log 2>&1; echo "base exit $?"
grep -E '^ +Summary' target/gate/i1-base.log
python3 scripts/plan-edits.py design/PLAN_build_batch-1.md --step E --check
python3 scripts/plan-edits.py design/PLAN_build_batch-1.md --step F --check
python3 scripts/plan-edits.py design/PLAN_build_batch-1.md --step H --subst RED=00000000 --subst GREEN=00000000 --check
python3 scripts/plan-edits.py design/PLAN_build_batch-1.md --step L --subst TKPR=106 --subst TKSHA=00000000 --check
python3 scripts/plan-edits.py design/PLAN_build_batch-1.md --step K --root /scratch/code/shibboleth/mt-mr-batch-1-manual --check
python3 scripts/trace-quote-check.py
```

Expected: `clippy 0.1.85 (4d91de4e48 2025-02-17)`; `git status --short`
prints nothing (any line: stop and ask); the two hashes of `rev-parse`
are equal (the worktree holds every pushed commit of the branch; else:
stop and ask); the merge succeeds with no conflict (any conflict: `git
merge --abort`, stop and ask); then `1`, `1`, `1`, `0` (the spec PR has
merged and the code has no `summary_simplify` yet); `base exit 0` and
`3732 tests run: 3732 passed, 31 skipped` (the batch 1 close gate's count;
another count: stop and ask); `plan-edits: all 6 edit(s) of step E apply
(--check: nothing written)`; `… all 4 edit(s) of step F apply …`; `… all
3 edit(s) of step H apply …`; `… all 1 edit(s) of step L apply …`; `…
all 1 edit(s) of step K apply …`; the quote check exits 0 with `0 new`
and `0 stale allowlist entries`. Any `FAIL`, a missing marker or another
count: stop and ask.

#### Step I1: RED (tests, TRACE)

```sh
python3 scripts/plan-edits.py design/PLAN_build_batch-1.md --step E
cargo fmt --check
python3 scripts/trace-quote-check.py
grep -c '| B1 | b1_' design/TRACE_mr_v0_1.md
cargo nextest run --locked --no-fail-fast -E "$ROWS_I1" > target/gate/i1-red.log 2>&1; echo "exit $?"
grep -E 'Starting|Summary|^ +(PASS|FAIL) ' target/gate/i1-red.log | sort -u
grep -E '^ *row [0-9]+: |^ *left: |^ *right: ' target/gate/i1-red.log
grep -nE '^warning' target/gate/i1-red.log
```

Expected: `plan-edits: applied 6 edit(s) of step E to 3 file(s)`; `cargo
fmt --check` silent; the quote check exits 0 with `0 new`, `0 stale
allowlist entries` and 3 more rows quoting spec text than at step I0;
`17`; `exit 100`, `Starting 3 tests`, `3 tests run: 0 passed, 3 failed`,
the three rows FAIL; then exactly these lines (in any order):

```text
row 1: got "A and (B) now", want "A now"
row 2: got "2 of (A, B, (nobody)) now", want "1 of A, B now"
row 3: got "3 of (A, B, C) now", want "2 of A, B, C now"
row 4: got "2 of (A) now", want "anyone now"
row 5: got "2 of (A) now", want "A now"
row 6: got "2 of (A, after height 1,260,000)", want "1 of (A, after height 1,260,000)"
row 7: got "A and (after height 1,260,000)", want "A now"
row 8: got "C and (A or 2 of (B)) now", want "C now"
row 12: got "A now; nobody now", want "A now"
row 13: got "anyone 2 of (after height 1,260,000)", want "anyone after height 1,260,000"
left: "shape 1 (id 3162b1a6) spending paths at (0, 1): B and (D) now"
right: "shape 1 (id 3162b1a6) spending paths at (0, 1): B now"
left: "shape 1 (id 67f86344) spending paths at (0, 1): 2 of (B, D, (nobody)) now"
right: "shape 1 (id 67f86344) spending paths at (0, 1): 1 of B, D now"
```

(each CLI row fails at its slot-1 assertion: its slot-0 assertion
passes); no `warning` line. Any other count, row or text: stop and ask.

```sh
git add crates/mr-codec/tests/b1_summary.rs crates/mr-cli/tests/b1_items.rs design/TRACE_mr_v0_1.md
git status --short
git commit -F target/gate/i1-red-msg.txt
```

`git status --short` lists exactly those three paths, each `M`, and
nothing else. `target/gate/i1-red-msg.txt` reads (the count lines pasted
from `i1-red.log`; the trailers the session's own, from its system
reminder):

```text
RED: batch 1 review r1 I-1, the summary never overstates (spec §7 `address`)

Plan design/PLAN_build_batch-1.md §8, edits E1-E6. Rows:
b1_summary_open_part_simplified (mr-codec; 13 rows, 1-8, 12, 13 fail),
b1_address_shape_summary_open_or, b1_address_shape_summary_open_thresh
(mr-cli; each fails at slot 1). TRACE: B1 14 to 17 rows (O 9 to 12),
the Total 3,048 to 3,051.

<Starting line>
<Summary line>
trace-quote-check: <its one line>
```

#### Step I2: GREEN (code)

```sh
python3 scripts/plan-edits.py design/PLAN_build_batch-1.md --step F
cargo fmt --check
cargo nextest run --locked -E "$ROWS_B1" > target/gate/i1-green.log 2>&1; echo "exit $?"
grep -E 'Starting|Summary' target/gate/i1-green.log
```

Expected: `plan-edits: applied 4 edit(s) of step F to 1 file(s)`; fmt
silent; `exit 0`, `Starting 17 tests`, `17 tests run: 17 passed` (the
three new rows and the fourteen earlier B1 rows, unchanged). Any other
result: stop and ask. Then:

```sh
git add crates/mr-codec/src/handout.rs
git status --short
git commit -F target/gate/i1-green-msg.txt
```

Exactly that file staged. Message:

```text
GREEN: batch 1 review r1 I-1, the summary never overstates (spec §7 `address`)

Plan design/PLAN_build_batch-1.md §8, edits F1-F4: handout::summary_simplify
(each path simplified before it is put into words: a part that needs
nothing satisfies its `or`, counts toward its `thresh` and drops out of
its `and`; a one-part `and` or `thresh` is that part; a `0` is left as it
is), applied by shape_summary_paths to each path before a `0` path is left
out.

<Starting line>
<Summary line>
```

#### Step I3: bookkeeping and the phase-close gate

```sh
RED=$(git rev-parse --short=8 HEAD~1); GREEN=$(git rev-parse --short=8 HEAD)
git log --oneline -2
python3 scripts/plan-edits.py design/PLAN_build_batch-1.md --step H --subst RED=$RED --subst GREEN=$GREEN
cargo nextest run --locked > target/gate/i1-nextest.log 2>&1; echo "nextest exit $?"
cargo test --locked --doc > target/gate/i1-doc.log 2>&1; echo "doc exit $?"
cargo fmt --check > target/gate/i1-fmt.log 2>&1; echo "fmt exit $?"
cargo clippy --locked --all-targets -- -D warnings > target/gate/i1-clippy.log 2>&1; echo "clippy exit $?"
bash ci/repro/vendor-freshness.sh > target/gate/i1-vendor.log 2>&1; echo "vendor exit $?"
python3 scripts/trace-quote-check.py > target/gate/i1-trace.log 2>&1; echo "trace exit $?"
python3 scripts/test_trace_quote_check.py > target/gate/i1-trace-tests.log 2>&1; echo "trace-tests exit $?"
cargo nextest run --locked -E "$ROWS_B1" > target/gate/i1-rows.log 2>&1; echo "rows exit $?"
bash scripts/regtest-spend/run.sh /nix/store/h014588m81wq2q1pw5s81b8hv610ziy3-bitcoind-31.1/bin > target/gate/i1-regtest.log 2>&1; echo "regtest exit $?"
grep -E '^ +Summary' target/gate/i1-nextest.log target/gate/i1-rows.log target/gate/i1-regtest.log
grep -E '^test result' target/gate/i1-doc.log
tail -1 target/gate/i1-vendor.log; cat target/gate/i1-trace.log; tail -1 target/gate/i1-trace-tests.log
grep -c '| B1 | b1_' design/TRACE_mr_v0_1.md
```

`git log --oneline -2` shows the GREEN commit, then the RED one.
Expected: `plan-edits: applied 3 edit(s) of step H to 3 file(s)`, then:

| Run | Expected |
|---|---|
| nextest | exit 0, `3735 tests run: 3735 passed, 31 skipped` (step I0's 3,732 plus 3) |
| doc | exit 0, every `test result: ok` |
| fmt, clippy | exit 0 |
| vendor-freshness | exit 0, `vendor-freshness: OK -- vendor/ satisfies Cargo.lock and both git sources are grounded.` |
| trace quote check | exit 0, step I1's line |
| its tests | exit 0, `OK` |
| the rows by exact name | exit 0, `17 tests run: 17 passed`; TRACE holds 17 B1 rows (`17`), a match |
| regtest (Core rows) | exit 0, every row passed (§4 step 3's note on the Core path holds) |

Any other count or exit: stop and ask.

```sh
git add design/FOLLOWUPS.md design/TRACE_mr_v0_1.md design/SPEC_ERRATA_mr_v0_1.md
git status --short
git commit -F target/gate/i1-close-msg.txt
git push origin build/batch-1
```

Exactly those three files staged. Message (lines pasted from the logs):

```text
batch 1 review r1 I-1: bookkeeping and phase-close gate

Plan design/PLAN_build_batch-1.md §8, edits H1-H3: FOLLOWUPS mr-batch-1-i1
(1) resolved by GREEN <GREEN> (RED <RED>); TRACE count paragraph;
SPEC_ERRATA "Batch 1 build: review r1 I-1".

Phase-close gate (toolchain 1.85.0, clippy 0.1.85):
nextest: <Summary line>
doc: <test result lines>
fmt: clean; clippy -D warnings: clean
vendor-freshness: <its last line>
trace-quote-check: <its line>; its tests: OK
rows by exact name: <Summary line> (TRACE: 17 B1 rows)
regtest (Core v31.1.0): <Summary line>
```

#### Step I4: the toolkit manual (item (2)), then its FOLLOWUPS line

```sh
cd /scratch/code/shibboleth/mt-mr-batch-1-manual
git status --short
git fetch origin
git rev-parse HEAD origin/build/mr-batch-1-manual
P=/scratch/code/shibboleth/mr-batch-1-build
python3 $P/scripts/plan-edits.py $P/design/PLAN_build_batch-1.md --step K --root .
bash docs/manual/tests/root-shaped.sh docs/manual/src/40-cli-reference/45-mr.md; echo "chapter exit $?"
cd docs/manual
markdownlint-cli2 src/40-cli-reference/45-mr.md
cspell --no-progress src/40-cli-reference/45-mr.md
lychee --offline --no-progress src/40-cli-reference/45-mr.md
cd ../..
git add docs/manual/src/40-cli-reference/45-mr.md
git status --short
git commit -F $P/target/gate/i1-manual-msg.txt
git push origin build/mr-batch-1-manual
```

Expected: `git status --short` prints nothing; the two hashes are equal
(else: stop and ask); `plan-edits: applied 1 edit(s) of step K to 1
file(s)`; `chapter exit 0`; the three linters exit 0; then exactly the one
path staged, `M`. Message (`$P/target/gate/i1-manual-msg.txt`):

```text
manual: mr address summary never overstates (refugium batch 1 review r1 I-1)

In lockstep with bg002h/mnemonic-refugium build/batch-1 (GREEN <GREEN>):
the shape summary simplifies each path before it is put into words, so a
part that needs nothing (a `1`, a lock that `open` set) counts as met.
```

Then, back in the refugium worktree:

```sh
cd /scratch/code/shibboleth/mr-batch-1-build
TKSHA=$(git -C /scratch/code/shibboleth/mt-mr-batch-1-manual rev-parse --short=8 HEAD)
python3 scripts/plan-edits.py design/PLAN_build_batch-1.md --step L --subst TKPR=106 --subst TKSHA=$TKSHA
python3 scripts/trace-quote-check.py
git add design/FOLLOWUPS.md && git commit -F target/gate/i1-followups-msg.txt && git push origin build/batch-1
```

Expected: `plan-edits: applied 1 edit(s) of step L to 1 file(s)`; the
quote check as at step I3. Message: `batch 1 review r1 I-1: FOLLOWUPS (2)
built in toolkit PR 106 (<TKSHA>)`, a blank line, then the session's
trailers.

#### Step I5: hand back

Report to the coordinator the four commit hashes (RED, GREEN, close,
FOLLOWUPS), the toolkit commit, and step I3's gate table with its
measured lines. Do not request a review, mark either PR ready, merge, or
edit either PR's body: review r2 of the whole diff is the coordinator's
next step (the advice's route, step 3).

### 8.5 The edits

#### Edit E1: `crates/mr-codec/tests/b1_summary.rs` (append)

````rust

/// Spec §7 `address` (batch 1 build review r1 I-1): each path is simplified
/// before it is put into words, so a part that needs nothing (a `1`, a lock
/// that `open` set) satisfies its `or`, counts toward its `thresh` and drops
/// out of its `and`. Every row is checked; the failure lists each row that
/// differs, by number.
#[test]
fn b1_summary_open_part_simplified() {
    use LockKind::{Blocks, Height};
    let open = || lock_of(Blocks, 1, LockOrigin::Open);
    let open_h = || lock_of(Height, 1, LockOrigin::Open);
    let rows: Vec<(Count, &str)> = vec![
        // 1: an `or` with an open part is met
        (and(vec![key(0), or(vec![key(1), open()])]), "A now"),
        // 2: the `sln:` idiom: the open part counts toward the thresh
        (
            Count::Thresh {
                k: 2,
                subs: vec![key(0), key(1), or(vec![Count::Const(false), open()])],
            },
            "1 of A, B now",
        ),
        // 3: k − m over keys alone reads without parentheses
        (
            Count::Thresh {
                k: 3,
                subs: vec![key(0), key(1), key(2), open()],
            },
            "2 of A, B, C now",
        ),
        // 4: m >= k: the thresh needs nothing
        (
            Count::Thresh {
                k: 2,
                subs: vec![key(0), Count::Const(true), Count::Const(true)],
            },
            "anyone now",
        ),
        // 5: a thresh left with one part is that part
        (
            Count::Thresh {
                k: 2,
                subs: vec![key(0), open()],
            },
            "A now",
        ),
        // 6: k − m over a key and a lock keeps its parentheses, no " now"
        (
            Count::Thresh {
                k: 2,
                subs: vec![key(0), open(), lock(Height, 1_260_000)],
            },
            "1 of (A, after height 1,260,000)",
        ),
        // 7: an `or` whose other part is a real lock is met
        (
            and(vec![key(0), or(vec![lock(Height, 1_260_000), open_h()])]),
            "A now",
        ),
        // 8: nested: the inner thresh needs nothing, so the `or` does
        (
            and(vec![
                key(2),
                or(vec![
                    key(0),
                    Count::Thresh {
                        k: 2,
                        subs: vec![key(1), open(), Count::Const(true)],
                    },
                ]),
            ]),
            "C now",
        ),
        // 9: the paths are taken apart before simplifying
        (or(vec![key(0), open()]), "A now; anyone now"),
        // 10: a `0` is left as it is
        (
            and(vec![key(0), or(vec![key(1), Count::Const(false)])]),
            "A and (B or nobody) now",
        ),
        // 11: no re-flattening into paths
        (and(vec![or(vec![key(0), key(1)]), open()]), "(A or B) now"),
        // 12: a path that is a `0` once simplified gives no path
        (
            or(vec![key(0), and(vec![open(), Count::Const(false)])]),
            "A now",
        ),
        // 13: a thresh left with one lock is that lock: "anyone", no " now"
        (
            Count::Thresh {
                k: 2,
                subs: vec![open(), lock(Height, 1_260_000)],
            },
            "anyone after height 1,260,000",
        ),
    ];
    let bad: Vec<String> = rows
        .into_iter()
        .enumerate()
        .filter_map(|(i, (c, want))| {
            let got = shape_summary_paths(c, &LETTERS);
            (got != want).then(|| format!("row {}: got {got:?}, want {want:?}", i + 1))
        })
        .collect();
    assert!(bad.is_empty(), "rows that differ:\n{}", bad.join("\n"));
}
````

#### Edit E2: `crates/mr-cli/tests/b1_items.rs` (append)

````rust

// ---- review r1 I-1: a part that needs nothing (spec §7 `address`) ---------

/// `address --shape 1 <card> --epoch 0 --slot <slot> --index 0`, the tip,
/// seeds B and D, and `extra`.
fn summary_at(card: &[String], slot: usize, extra: &[&str]) -> Output {
    let mut a = s(&["address", "--shape", "1"]);
    a.extend(card.iter().cloned());
    a.extend(s(&[
        "--epoch",
        "0",
        "--slot",
        &slot.to_string(),
        "--index",
        "0",
    ]));
    a.extend(s(&["--network", NET]));
    a.extend(root_fixtures::tip_args(NET));
    a.extend(["--seeds".to_owned(), format!("{},{}", fx1('B'), fx1('D'))]);
    a.extend(s(extra));
    mr(&a)
}

#[test]
fn b1_address_shape_summary_open_or() {
    // Shape 1's @0, @1 are card seats @0 (B), @1 (D); its row 1 opens the
    // lock, so at slot 1 B alone spends one block after a deposit confirms.
    let card = hot_card(
        root_fixtures::J4_SHAPE_1,
        "wsh(and_v(v:pk(@0),or_d(pk(@1),older(52560))))",
        "keep open\n",
        "B,D,hot",
        &["--hot-cold-seed"],
    );
    let l = label(&card, 1);
    summary_is(
        &summary_at(&card, 0, &[]),
        &format!(
            "{l} spending paths at (0, 0): B and (D or 52,560 blocks after each deposit confirms)"
        ),
    );
    summary_is(
        &summary_at(&card, 1, &["--open-slot"]),
        &format!("{l} spending paths at (0, 1): B now"),
    );
}

#[test]
fn b1_address_shape_summary_open_thresh() {
    // The decaying-multisig idiom: row 1 opens the `sln:` lock, so at slot
    // 1 B or D alone spends; at slot 0 the line is as before.
    let card = hot_card(
        root_fixtures::J4_SHAPE_1,
        "wsh(thresh(2,pk(@0),s:pk(@1),sln:older(52560)))",
        "open\n",
        "B,D,hot",
        &["--hot-cold-seed"],
    );
    let l = label(&card, 1);
    summary_is(
        &summary_at(&card, 0, &[]),
        &format!(
            "{l} spending paths at (0, 0): 2 of (B, D, (nobody or 52,560 blocks after each deposit confirms))"
        ),
    );
    summary_is(
        &summary_at(&card, 1, &["--open-slot"]),
        &format!("{l} spending paths at (0, 1): 1 of B, D now"),
    );
}
````

#### Edit E3: `design/TRACE_mr_v0_1.md` (insert-after)

Anchor (exactly once: the last B1 row):

````markdown
| §7 `address` | L25491-25492 | "a shape the hot seat is not in has no hot path" | card N: the hot seat in shape 0 only; `--shape 1` at slots 0 and 1 "mr: shape 1 has no hot path: this card's hot key spends no member of it, but this card is compromised (a lost hot child on one of its cold seats, §7a, would be the thief's key there); take the destination from a new set or another card (§7a)", exit 1 (ruled, owner, 2026-10-11) | P | B1 | b1_address_compromised_shape_without_hot_seat | |
````

Insert right after the anchor:

````markdown
| §7 `address` | L25488-25489 | "an `and` form or a `thresh` left with one part is that part" | (library) `shape_summary_paths`, each path simplified before its words (review r1 I-1), 13 hand-built trees, every one checked and each mismatch listed by number: an `or` with an open part met, "A now"; the `sln:` idiom "1 of A, B now"; k − m over keys "2 of A, B, C now"; m ≥ k "anyone now"; a one-part `thresh` "A now"; over a key and a lock "1 of (A, after height 1,260,000)"; an `or` of a real lock and an open one "A now"; nested "C now"; a top-level `or` with an open part "A now; anyone now"; a `0` kept "A and (B or nobody) now"; no re-flattening "(A or B) now"; a path that is a `0` once simplified left out "A now"; a `thresh` left with one lock "anyone after height 1,260,000" | O | B1 | b1_summary_open_part_simplified | |
| §7 `address` | L25479-25480 | "so that the line never states a stronger condition than the script" | two-shape card with J4's hot child, seat map B,D,hot, shape 1 `wsh(and_v(v:pk(@0),or_d(pk(@1),older(52560))))` with slot 1 row `keep open`: `address --shape 1` at (0, 0) "… B and (D or 52,560 blocks after each deposit confirms)"; at (0, 1) with `--open-slot` "… B now" (before the fold "B and (D) now") | O | B1 | b1_address_shape_summary_open_or | |
| §7 `address` | L25499-25500 | "a `thresh` of keys alone once simplified, so written without parentheses" | the same card form, shape 1 `wsh(thresh(2,pk(@0),s:pk(@1),sln:older(52560)))` with slot 1 row `open`: at (0, 0) "… 2 of (B, D, (nobody or 52,560 blocks after each deposit confirms))", unchanged; at (0, 1) with `--open-slot` "… 1 of B, D now" (before the fold "2 of (B, D, (nobody)) now") | O | B1 | b1_address_shape_summary_open_thresh | |
````

#### Edit E4: `design/TRACE_mr_v0_1.md` (replace)

Find (exactly once):

````markdown
14 rows: P 3, W 2, O 9.
````

Replace with:

````markdown
17 rows: P 3, W 2, O 12 (three O rows from the review r1 I-1 fold, plan §8).
````

#### Edit E5: `design/TRACE_mr_v0_1.md` (replace)

Find (exactly once):

````markdown
| **B1** | batch 1 build: the shape summary on `address`, the taproot notice and horizon line on every shape of `create`, `address --compromised` on a later shape (items (1), (2), (5)) | **14** | 0 | 3 | 2 | 9 | 0 | 0 | 0 | — | 0 |
````

Replace with:

````markdown
| **B1** | batch 1 build: the shape summary on `address`, the taproot notice and horizon line on every shape of `create`, `address --compromised` on a later shape (items (1), (2), (5)) | **17** | 0 | 3 | 2 | 12 | 0 | 0 | 0 | — | 0 |
````

#### Edit E6: `design/TRACE_mr_v0_1.md` (replace)

Find (exactly once):

````markdown
| **Total** |  | **3048** | 112 | 1248 | 136 | 639 | 226 | 225 | 462 | — | 14 |
````

Replace with:

````markdown
| **Total** |  | **3051** | 112 | 1248 | 136 | 642 | 226 | 225 | 462 | — | 14 |
````

#### Edit F1: `crates/mr-codec/src/handout.rs` (replace)

Find (exactly once):

````rust
/// The paths of [`shape_summary_line`]: the counting tree's alternatives
/// (its top-level `or` forms and tap tree flattened, in script order, as
/// [`row_paths_line`] takes them), an unspendable internal key (a top-level
/// `Const(false)`) left out, joined by "; "; "nobody" when none is left.
````

Replace with:

````rust
/// The paths of [`shape_summary_line`]: the counting tree's alternatives
/// (its top-level `or` forms and tap tree flattened, in script order, as
/// [`row_paths_line`] takes them), each then simplified
/// ([`summary_simplify`], batch 1 build review r1 I-1), a path that is a
/// `Const(false)` (an unspendable internal key) left out, joined by "; ";
/// "nobody" when none is left.
````

#### Edit F2: `crates/mr-codec/src/handout.rs` (replace)

Find (exactly once):

````rust
    let parts: Vec<String> = alts
        .iter()
        .filter(|c| !matches!(c, Count::Const(false)))
        .map(|c| summary_path(c, letters))
        .collect();
````

Replace with:

````rust
    let parts: Vec<String> = alts
        .into_iter()
        .map(summary_simplify)
        .filter(|c| !matches!(c, Count::Const(false)))
        .map(|c| summary_path(&c, letters))
        .collect();
````

#### Edit F3: `crates/mr-codec/src/handout.rs` (insert-before)

Anchor (exactly once):

````rust
/// One path of the summary: its words, after "anyone" when it holds no
````

Insert right before the anchor:

````rust
/// Spec §7 `address` (batch 1 build review r1 I-1): one path of the
/// summary simplified, from its innermost parts out, so that its words never
/// state a stronger condition than the script. A part that needs nothing (a
/// `1`, a lock that `open` set, an `and` whose parts all need nothing, an
/// `or` one of whose parts needs nothing, a `thresh(k, …)` with k or more
/// parts that need nothing) becomes `Const(true)`; an `and` drops its
/// `Const(true)` parts; a `thresh(k, …)` with m of them, m < k, drops them
/// and becomes a `thresh(k − m, …)` of the rest; an `and` or a `thresh` left
/// with one part is that part; a `0` is left as it is. Afterwards the path
/// is `Const(true)`, or it holds no `Const(true)` and no lock that `open`
/// set. Miniscript keeps 1 ≤ k ≤ n, so a `thresh` left with one part has
/// k − m = 1.
fn summary_simplify(c: crate::paths::Count) -> crate::paths::Count {
    use crate::paths::Count;
    match c {
        Count::Lock { lock, .. } if lock.origin == LockOrigin::Open => Count::Const(true),
        Count::And(subs) => {
            let mut rest: Vec<Count> = subs
                .into_iter()
                .map(summary_simplify)
                .filter(|x| !matches!(x, Count::Const(true)))
                .collect();
            match rest.len() {
                0 => Count::Const(true),
                1 => rest.remove(0),
                _ => Count::And(rest),
            }
        }
        Count::Or(subs) => {
            let subs: Vec<Count> = subs.into_iter().map(summary_simplify).collect();
            if subs.iter().any(|x| matches!(x, Count::Const(true))) {
                Count::Const(true)
            } else {
                Count::Or(subs)
            }
        }
        Count::Thresh { k, subs } => {
            let subs: Vec<Count> = subs.into_iter().map(summary_simplify).collect();
            let m = subs
                .iter()
                .filter(|x| matches!(x, Count::Const(true)))
                .count();
            if m >= k {
                return Count::Const(true);
            }
            let mut rest: Vec<Count> = subs
                .into_iter()
                .filter(|x| !matches!(x, Count::Const(true)))
                .collect();
            if rest.len() == 1 {
                rest.remove(0)
            } else {
                Count::Thresh {
                    k: k - m,
                    subs: rest,
                }
            }
        }
        other => other,
    }
}

````

#### Edit F4: `crates/mr-codec/src/handout.rs` (replace)

Find (exactly once):

````rust
/// A part of a summary path in words (spec §7 `address`, batch 1).
````

Replace with:

````rust
/// A part of a summary path in words (spec §7 `address`, batch 1). After
/// [`summary_simplify`], a `Const(true)` or a lock that `open` set is
/// reached only as a whole path.
````

#### Edit H1: `design/FOLLOWUPS.md` (replace)

Find (exactly once):

````markdown
  - **(1)** mr-codec `handout::summary_simplify`, applied by `shape_summary_paths` to each path before a path that is a `0` is left out, with the rows `b1_summary_open_part_simplified` (mr-codec), `b1_address_shape_summary_open_or` and `b1_address_shape_summary_open_thresh` (mr-cli): `owed-to-build`.
````

Replace with:

````markdown
  - **(1)** mr-codec `handout::summary_simplify`, applied by `shape_summary_paths` to each path before a path that is a `0` is left out, with the rows `b1_summary_open_part_simplified` (mr-codec), `b1_address_shape_summary_open_or` and `b1_address_shape_summary_open_thresh` (mr-cli): `resolved <GREEN>` (RED `<RED>`; was `owed-to-build`).
````

#### Edit H2: `design/TRACE_mr_v0_1.md` (insert-after)

Anchor (exactly once: the batch 1 build's count paragraph):

````markdown
**Batch 1 build** (items (1), (2) and (5); plan `design/PLAN_build_batch-1.md`; RED `a86f6468`, GREEN `1e2d3bfe`) adds 14 rows (P +3, W +2, O +9; 2 library, 12 CLI) in a new phase row B1: the Total 3,034 to **3,048** (P 1,245 to 1,248, W 134 to 136, O 630 to 639). It retires no row. The columns sum to the Total: 3,048 = D 112 + P 1,248 + W 136 + O 639 + F 226 + V 225 + A 462.
````

Insert right after the anchor:

````markdown
**Batch 1 build, review r1 I-1 fold** (spec §7 `address`, "Each path is simplified first"; plan `design/PLAN_build_batch-1.md` §8; RED `<RED>`, GREEN `<GREEN>`) adds 3 rows (O +3; 1 library, 2 CLI) to phase row B1 (14 to 17): the Total 3,048 to **3,051** (O 639 to 642). It retires no row. The columns sum to the Total: 3,051 = D 112 + P 1,248 + W 136 + O 642 + F 226 + V 225 + A 462.
````

#### Edit H3: `design/SPEC_ERRATA_mr_v0_1.md` (append)

````markdown

### Batch 1 build: review r1 I-1 (the summary never overstates)

Whole-diff review r1 of the batch 1 build
(`design/agent-reports/whole-diff-mr-batch-1-r1.md`, I-1) found that the
shape summary dropped a part that needs nothing (a `1`, a lock that
`open` set) inside an `or` or a `thresh`, so it stated a stronger
condition than the script: "B and (D) now" where B alone spends one
block after a deposit confirms, and "2 of (B, D, (nobody)) now" where B
or D alone does. The spec's ruling (§7 `address`, "Each path is
simplified first"; §4 status entry "Batch 1 build review r1 I-1"; the
design advice `design/agent-reports/batch-1-I1-design-advice.md`) is
built by plan `design/PLAN_build_batch-1.md` §8: RED `<RED>`, GREEN
`<GREEN>`; mr-codec `handout::summary_simplify`, applied by
`shape_summary_paths` to each path before a path that is a `0` is left
out; rows `b1_summary_open_part_simplified`,
`b1_address_shape_summary_open_or` and
`b1_address_shape_summary_open_thresh` (TRACE B1, 14 to 17 rows). The
spec gives every text; the build adds none. A `0` is left as it is:
review r1 M-1 (the rendering of "nobody") stays deferred, and no earlier
B1 row changes.
````

#### Edit L1: `design/FOLLOWUPS.md` (replace)

Find (exactly once):

````markdown
  - **(2)** the toolkit manual's `mr address` summary paragraph in lockstep (bg002h/mnemonic-toolkit, the batch 1 manual PR): `owed-to-build`.
- **Why deferred:** spec text first; the code fold on `build/batch-1` follows (plan §8), then the build's review r2.
- **Owning phase:** the batch 1 build, its review r1 fold (plan §8).
- **Status:** `open`
````

Replace with:

````markdown
  - **(2)** the toolkit manual's `mr address` summary paragraph in lockstep (bg002h/mnemonic-toolkit, the batch 1 manual PR): `resolved` (toolkit PR <TKPR>, commit `<TKSHA>`; was `owed-to-build`).
- **Why deferred:** spec text first; the code fold on `build/batch-1` follows (plan §8), then the build's review r2.
- **Owning phase:** the batch 1 build, its review r1 fold (plan §8).
- **Status:** `resolved` (items (1) and (2) built; the build's review r2 follows)
````

#### Edit K1: `docs/manual/src/40-cli-reference/45-mr.md` (replace)

Toolkit, `--root` the toolkit worktree (`build/mr-batch-1-manual`, at
`8692e898` when written). Find (exactly once):

````markdown
each deposit confirms``), and ``now`` for a path with no lock. It describes that member alone
and compares no shapes; a one-shape card and a refused run print none.
````

Replace with:

````markdown
each deposit confirms``), and ``now`` for a path with no lock. A part that needs nothing (a
``1``, or a lock that `open` set) counts as met before the path is put into words, so the line
never names more than the script needs: ``B now`` where the script needs B and either D or the
opened lock, and ``1 of B, D now`` where it needs 2 of B, D and the opened lock. It describes
that member alone and compares no shapes; a one-shape card and a refused run print none.
````

### 8.6 Stop and ask

As §6, and also when:

- step I0's merge of `origin/master` conflicts, or its markers or base
  count differ;
- a RED row passes, or a RED line differs from §8.4's list (an id, a
  letter, a row number);
- any earlier B1 row fails after step F (the pass must leave every
  existing pinned line byte-identical);
- the toolkit branch has moved past `8692e898` and edit K1 does not apply;
- any change seems needed outside §8.5's blocks, M-1 included.

### 8.7 Gate coverage

Run by this section's author on 2026-10-12 in a scratch worktree off
`/tmp` (`/scratch/code/shibboleth/mr-spec-batch-1-i1-gate`, removed
after): `origin/build/batch-1` (`c749b94d`) with this section's spec PR
branch merged in (as step I0 does), toolchain 1.85.0 (`clippy 0.1.85
(4d91de4e48 2025-02-17)`); the toolkit edit on a scratch worktree of
`build/mr-batch-1-manual` at `8692e898`:

- **Every edit block applied by the script, as §8.4 runs them** (the
  `sh` blocks of steps I0 to I4 run in order, leaving out the
  worktree-state, fetch, commit and push lines, with `--subst` stand-ins
  `aaaaaaaa` / `bbbbbbbb` / `cccccccc` for the hashes): step I0's markers
  `1`, `1`, `1`, `0`; the five `--check` runs as §8.4 says; step E
  `applied 6 edit(s) of step E to 3 file(s)`; F `applied 4 edit(s) … to 1
  file(s)`; H `applied 3 edit(s) … to 3 file(s)`; L `applied 1 edit(s)`;
  K (on the toolkit scratch worktree) `applied 1 edit(s)`.
- **Compiled and run:** base `3732 tests run: 3732 passed, 31 skipped`;
  RED `3 tests run: 0 passed, 3 failed`, its fourteen lines exactly as
  §8.4 lists them (each CLI row failing at slot 1, its slot-0 assertion
  passing); `cargo fmt --check` clean after E and after F; GREEN
  `17 tests run: 17 passed`; after H: nextest `3735 tests run: 3735
  passed, 31 skipped`, `cargo test --doc` ok, clippy `-D warnings`
  clean, vendor freshness OK, the quote check and its tests exit 0, the
  rows by name `17 tests run: 17 passed` (TRACE `17`), Core regtest
  (v31.1, the nix path) `31 tests run: 31 passed`.
- **TRACE quote check:** `3670 rows … 3049 quote spec text … 0 new` at
  step I0 (this spec PR strands no row of master's or of `build/batch-1`'s
  TRACE, so it adds no allowlist entry); `3673 rows … 3052 quote spec
  text … 0 new, 189 allowlisted; 0 stale` after E, H and L.
- **Toolkit:** after K1 the chapter scan exits 0; markdownlint
  (`0 error(s)`), cspell (`0` issues) and lychee `--offline` exit 0 on
  `45-mr.md`.
- **Measured, not computed by hand:** every "Before" and "After" of §8.2
  (the RED and GREEN runs above; the advice's "Today" column for rows 1
  to 11 is reproduced exactly); both CLI rows' labels.
- **Not covered by this gate:** the real merge of master into
  `build/batch-1` after this PR merges (step I0 re-checks every block
  against it); the real commits, pushes and the toolkit PR; one later
  edit of the spec text, after the gate's merge (code spans around the
  hand-made examples of §7 `address`), checked separately by the quote check
  and the 288 tests that read the spec (`fi2_scan`, `fh_items`,
  `fi10_pointer`, `jf6_items`, `jf8_items`), all passing; and the prose
  of §8 against its blocks beyond the runs above.


## 9. Addendum: review r2 K-2 (lists in braces: the summary has one reading)

**What this is.** The build plan for the code fold of whole-diff review
r2 of this build, Known item K-2 (`design/agent-reports/whole-diff-mr-batch-1-r2.md`
on `build/batch-1`; first filed as review r1 M-3 of spec PR 88), raised
to Important by the owner on 2026-10-12 ("Raise k2"), with Known item
K-4 (the manual's "2 of B, D and the opened lock"). The owner ruled on
2026-10-12: the `--compromised` row-paths line follows the same rule
("yes"), and **set braces** ("I accept: B: switch to set braces"), which
replaces spec PR 89's first rule (a "<k> of" part in parentheses) and
its "keep it" ruling. Two coverage rows ride along (owner, 2026-10-12):
spec PR 88 review r1 M-1 (r2 K-1; row 14 of
`b1_summary_open_part_simplified`) and spec PR 89 review r1 M-1 (an
`and` within an `and` on the row-paths line). The spec text came first,
in spec PR 89 "spec: batch 1 summary groups are never ambiguous (r2
K-2)", which also adds this section: spec §7 `address` *Shape summary*,
*A path in words* and *Lists and groups*, the row-paths line's "Its
words", and the §4 status entry "Batch 1 build review r2 K-2" with its
two Build impact items (FOLLOWUPS `mr-batch-1-k2`). The fold runs on
`build/batch-1` (PR 86), in its worktree
`/scratch/code/shibboleth/mr-batch-1-build`, **after spec PR 89 has
merged into master**, by one implementer (Sonnet, high effort) with no
independent judgement: every file change is an edit block of §9.5,
applied by `scripts/plan-edits.py`; never edit a file by hand. §1's
toolchain, §4's shell rules (POSIX shell, capture each gate run once
under `target/gate/`) and §6's stop-and-ask rules hold here too. Review
r2 M-1 itself (the literal `1` in the row-paths line, FOLLOWUPS
`mr-count-words-literal-one`) is **not** fixed: that line is still not
simplified, and it now prints "2 of {B, D, (nobody)}" there (measured,
§9.7).

### 9.1 The rule (spec §7 `address`, *Lists and groups*)

Every "<k> of" list (`Count::Multi`, every `Count::Thresh`, a whole path
included) is written by one new function, `handout::list_words(k,
members) -> String`: `"<k> of {" + members.join(", ") + "}"`. Every part
of an `and` form, of an `or` form and of a list (its members) goes through
`handout::summary_part` (the summary) or `handout::count_part` (the
row-paths line), which take where the part stands, a new private `enum
Within { And, Or, List }`, and wrap the part in parentheses only when
`handout::grouped(c, within)` is true (owner's answers of 2026-10-12: a
compound member is in parentheses, a nested list is not):

| Part | `Within::And` | `Within::Or` | `Within::List` (a member) |
|---|---|---|---|
| `Or(_)` | `(<words>)` | `<words>` | `(<words>)` |
| `And(_)` (with locks or not) | `<words>` | `(<words>)` | `(<words>)` |
| any other (`Key`, `Multi`, `Thresh`, `Hash`, `Const`, `Lock`) | `<words>` | `<words>` | `<words>` |

An `and` form is its parts other than locks joined by " and ", then,
after one space, its locks joined by " and " (`handout::and_words`); an
`or` form is its parts joined by " or ", with no parentheses of its own.
A part whose words are empty is left out, as before. Both
`summary_words` and `count_words` are rewritten on these lines;
`count_words` keeps its own lock words (`lock_words`), and
`row_paths_line` keeps " alone" after a one-key path and does not
simplify. `summary_simplify`, `summary_path`, `summary_has_lock`,
`summary_has_signer` and `shape_summary_paths` are unchanged. The
`row_paths_line` doc comment's example becomes "2 of {B, C, H}" (spec PR
89 review r1 N-1).

Which pinned lines change: every line that holds a list (seven earlier
test functions: `b1_summary_paths_forms`, `b1_summary_paths_edges`,
`b1_summary_open_part_simplified`, `b1_address_shape_summary_presets`,
`b1_address_shape_summary_card_seats`,
`b1_address_shape_summary_member_values`,
`b1_address_shape_summary_open_thresh`), and the one whole-path `or`,
"(A or B) now" to "A or B now". No other test changes: measured, the
whole suite with the new code and only the edits of §9.5 passes.

### 9.2 Expected output, measured

"Before" is what `build/batch-1` (`fada29c5`) prints, measured by the
RED run of §9.7; "After" is asserted and measured by its GREEN run.

The earlier rows that change (the test that pins each, its row or
string):

| Test, place | Before (measured) | After (asserted) |
|---|---|---|
| `b1_summary_paths_forms`, 2of3-heir | `2 of A, B, C now; D after height 1,260,000` | `2 of {A, B, C} now; D after height 1,260,000` |
| same, a multi alone | `2 of A, B, C now` | `2 of {A, B, C} now` |
| same, 3of5-2heirs-tr | `3 of A, B, C, D, E now; F …; G …` | `3 of {A, B, C, D, E} now; F …; G …` |
| `b1_summary_paths_edges`, a thresh with a lock | `2 of (A, B, after height 1,260,000)` | `2 of {A, B, after height 1,260,000}` |
| `b1_summary_open_part_simplified`, row 2 | `1 of A, B now` | `1 of {A, B} now` |
| same, row 3 | `2 of A, B, C now` | `2 of {A, B, C} now` |
| same, row 6 | `1 of (A, after height 1,260,000)` | `1 of {A, after height 1,260,000}` |
| same, row 11 | `(A or B) now` | `A or B now` |
| same, new row 14 `and[key(0), or[key(1), and[<open>, <open h>]]]` | `A now` (passes before and after) | `A now` |
| `b1_address_shape_summary_presets`, k = 1, 2, 3, 4 | `2 of B, C, E now; …`, `3 of B, C, E, D, F now; …`, `2 of B, C, E now` | `2 of {B, C, E} now; …`, `3 of {B, C, E, D, F} now; …`, `2 of {B, C, E} now` |
| `b1_address_shape_summary_card_seats` | `2 of B, C, E now; …`, `3 of B, C, E, F, H now; …`, `2 of F, H now; …` | `2 of {B, C, E} now; …`, `3 of {B, C, E, F, H} now; …`, `2 of {F, H} now; …` |
| `b1_address_shape_summary_member_values` | `2 of B, C, E now; …`, `3 of B, C, E, D, F now; …` | `2 of {B, C, E} now; …`, `3 of {B, C, E, D, F} now; …` |
| `b1_address_shape_summary_open_thresh`, (0, 0) | `2 of (B, D, (nobody or 52,560 blocks after each deposit confirms))` | `2 of {B, D, (nobody or 52,560 blocks after each deposit confirms)}` |
| same, (0, 1) | `1 of B, D now` | `1 of {B, D} now` |

(A test that stops at its first failing assertion shows only that
line at RED; §9.4 lists the lines RED shows.)

The new codec rows (`b1_summary_lists_braced` in
`crates/mr-codec/tests/b1_summary.rs`, letters A, B, C, D for seats 0 to
3; `multi(k, &[..])` is a `Count::Multi`):

| # | Count | Before (measured) | After (asserted) |
|---|---|---|---|
| 1 | `and[multi(1, [0, 1]), key(2)]` | `1 of A, B and C now` | `1 of {A, B} and C now` |
| 2 | `and[key(3), or[multi(2, [0, 1]), key(2)]]` | `D and (2 of A, B or C) now` | `D and (2 of {A, B} or C) now` |
| 3 | `Thresh{2, [multi(1, [0, 1]), key(2), key(3)]}` | `2 of (1 of A, B, C, D) now` | `2 of {1 of {A, B}, C, D} now` |
| 4 | `and[multi(1, [0, 1]), lock(Height, 1_260_000)]` | `1 of A, B after height 1,260,000` | `1 of {A, B} after height 1,260,000` |
| 5 | `Thresh{2, [Thresh{1, [key(0), key(1)]}, key(2)]}` | `2 of (1 of A, B, C) now` | `2 of {1 of {A, B}, C} now` |
| 6 | `and[Thresh{1, [key(0), lock(Height, 1_260_000)]}, key(1)]` | `1 of (A, after height 1,260,000) and B` | `1 of {A, after height 1,260,000} and B` |
| 7 | `and[key(2), or[and[key(0), key(1)], key(3)]]` | `C and (A and B or D) now` | `C and ((A and B) or D) now` |
| 8 | `and[key(2), or[and[key(0), lock(Blocks, 4_320)], key(1)]]` | `C and (A 4,320 blocks after each deposit confirms or B)` | `C and ((A 4,320 blocks after each deposit confirms) or B)` |
| 9 | `and[key(0), or[and[lock(Height, 1_260_000), lock(Blocks, 144)], key(1)]]` | `A and (after height 1,260,000 and 144 blocks after each deposit confirms or B)` | `A and ((after height 1,260,000 and 144 blocks after each deposit confirms) or B)` |
| 10 | `Thresh{2, [key(0), and[key(1), key(2)], key(3)]}` | `2 of (A, B and C, D) now` | `2 of {A, (B and C), D} now` |
| 11 | `and[key(0), and[key(1), key(2)]]` | `A and B and C now` | same |
| 12 | `multi(2, [0, 1, 2])` | `2 of A, B, C now` | `2 of {A, B, C} now` |
| 13 | `and[key(0), or[key(1), or[key(2), key(3)]]]` | `A and (B or (C or D)) now` | `A and (B or C or D) now` |
| 14 | `Thresh{2, [key(0), key(1), or[key(2), key(3)]]}` | `2 of (A, B, (C or D)) now` | `2 of {A, B, (C or D)} now` |
| 15 | `Thresh{2, [key(0), or[and[key(1), key(2)], key(3)]]}` | `2 of (A, (B and C or D)) now` | `2 of {A, ((B and C) or D)} now` |
| 16 | `Thresh{2, [key(0), multi(1, [1, 2])]}` | `2 of (A, 1 of B, C) now` | `2 of {A, 1 of {B, C}} now` |
| 17 | `Thresh{2, [key(0), key(1), and[key(2), lock(Blocks, 144)]]}` | `2 of (A, B, C 144 blocks after each deposit confirms)` | `2 of {A, B, (C 144 blocks after each deposit confirms)}` |

The new summary CLI row (`b1_address_shape_summary_braces` in
`crates/mr-cli/tests/b1_items.rs`), on a plain four-shape card made by
the existing `mint` (seat map B, C, E, D: shapes' @0 to @3; no rows),
read by the existing `address(&card, Some(k), 0, &[])` at (0, 0). Shape
0 is `wsh(multi(2,@0,@1,@2,@3))`; the labels, measured, are `shape 1 (id
224e9c42)`, `shape 2 (id e7212cf4)` and `shape 3 (id 848af7da)`:

| Shape | Template | Before (measured) | After (asserted) |
|---|---|---|---|
| 1 | `wsh(and_v(v:multi(1,@0,@1),pk(@2)))` | `1 of B, C and E now` | `1 of {B, C} and E now` |
| 2 | `wsh(and_v(v:pk(@3),or_d(multi(2,@0,@1),pk(@2))))` | `D and (2 of B, C or E) now` | `D and (2 of {B, C} or E) now` |
| 3 | `wsh(and_v(v:pk(@3),andor(pk(@0),older(4320),pk(@1))))` | `D and (B 4,320 blocks after each deposit confirms or C)` | `D and ((B 4,320 blocks after each deposit confirms) or C)` |

The new row-paths CLI row (`b1_address_compromised_row_paths_braces`,
same file), eight two-shape cards made by the existing
`hot_card(J1_TEMPLATE, <shape 1>, <rows>, <seat map>,
&["--hot-cold-seed", "--lockup-slot", "--reorder-slot"])`, each read by
the existing `compromised(&card, 1)` (slot 1, whose row switches the hot
path `off`). The columns give the text after "this row leaves these
paths: " and before "; funds here pass …":

| Shape 1, its rows, seat map | Before (measured) | After (asserted) |
|---|---|---|
| `wsh(or_d(pk(@2),and_v(v:multi(1,@0,@1),pk(@3))))`, `off keep`, B,D,hot,E | `path 1: 1 of B, D E` | `path 1: 1 of {B, D} and E` |
| `wsh(or_d(pk(@2),and_v(v:multi(2,@0,@1),older(52560))))`, `off keep`, B,D,hot | `path 1: 2 of B, D 328 days after each deposit confirms` | `path 1: 2 of {B, D} 328 days after each deposit confirms` |
| `wsh(or_d(pk(@2),and_v(v:pk(@0),or_d(multi(1,@1,@3),older(52560)))))`, `off keep keep`, B,D,hot,E | `path 1: B (1 of D, E or 328 days after each deposit confirms)` | `path 1: B and (1 of {D, E} or 328 days after each deposit confirms)` |
| `wsh(or_d(pk(@2),thresh(2,multi(1,@0,@1),s:pk(@3),sln:older(52560))))`, `off keep`, B,D,hot,E | `path 1: 2 of (1 of B, D, E, (nobody or 328 days after each deposit confirms))` | `path 1: 2 of {1 of {B, D}, E, (nobody or 328 days after each deposit confirms)}` |
| `wsh(or_d(pk(@2),and_v(v:pk(@3),andor(pk(@0),older(52560),pk(@1)))))`, `off keep keep`, B,D,hot,E | `path 1: E (B 328 days after each deposit confirms or D)` | `path 1: E and ((B 328 days after each deposit confirms) or D)` |
| `wsh(or_d(pk(@2),and_v(v:pk(@0),pk(@1))))`, `off keep`, B,D,hot | `path 1: B D` | `path 1: B and D` |
| `wsh(or_d(pk(@2),and_v(v:pk(@0),and_v(v:pk(@1),pk(@3)))))`, `off keep`, B,D,hot,E | `path 1: B D E` | `path 1: B and D and E` |
| `wsh(or_d(pk(@2),thresh(2,pk(@0),a:and_b(pk(@1),s:pk(@3)),a:pk(@4))))`, `off keep`, B,D,hot,E,F | `path 1: 2 of (B, D E, F)` | `path 1: 2 of {B, (D and E), F}` |

Review r2 M-1's card (`wsh(or_d(pk(@2),thresh(2,pk(@0),s:pk(@1),sln:1)))`,
`off keep`, B,D,hot, `--hot-cold-seed`) prints `path 1: 2 of (B, D,
(nobody))` before and `path 1: 2 of {B, D, (nobody)}` after: still the
literal-`1` defect M-1 tracks, so it is not pinned.

### 9.3 Decisions this addendum made (implementation only)

1. **One codec test per table, every row checked**, as §8.3 (1): the
   failure lists each row that differs, by number.
2. **The CLI tests compare their lines as one list first** (one
   `assert_eq!`), so RED shows every line; then each output is checked
   whole (`summary_is`, or the stderr against the existing `retired(..)`).
3. **Guards:** codec rows 11 (an `and` within an `and`) and row 14 of
   `b1_summary_open_part_simplified` pass before and after; row 7 of the
   row-paths table (`B and D and E`) fails before (`B D E`) and, measured,
   fails under the mutation spec PR 89 review r1 used (`count_words`'s
   `and` parts as `Within::Or`: `B and (D and E)`); row 14 fails
   under the mutation of spec PR 88 review r1 M-1 (`summary_simplify`'s
   `0 => Count::Const(true)` as `0 => Count::And(rest)`: `A and (B) now`).
   The compound-member rule is pinned by codec rows 10, 14, 15 and 17,
   the row-paths row's fourth line and `b1_address_shape_summary_open_thresh`
   at (0, 0); measured, they fail under the mutation that drops it
   (`grouped` without its `Within::List` arms), and row 16 pins that a
   nested list gets no extra parentheses.
4. **The earlier rows are rewritten by edit blocks P1 to P15**, each
   replacing one asserted string (with enough context to occur once);
   the strings inside `format!` double their braces (`{{` and `}}`).
5. **TRACE:** the three new rows join phase B1 (17 to 20 rows, O 12 to
   15); the rows of the six changed tests whose descriptions quote a
   list are rewritten (P18 to P23), `b1_address_shape_summary_open_thresh`
   with a new quote ("a `thresh` of keys alone once simplified"), since
   spec PR 89 removed the old one ("…, so written without parentheses").
   `b1_address_shape_summary_member_values`'s description quotes no list
   and is unchanged. The count paragraph is written at bookkeeping (step
   J3, with the commit hashes), the counts at RED.
6. **SPEC_ERRATA:** one entry, "Batch 1 build: review r2 K-2", appended
   at bookkeeping.
7. **The toolkit manual** gets one replaced paragraph (edit V1, `--root`
   the toolkit worktree): lists in braces, a member with its own `and` or
   `or` in parentheses, parentheses also where `and` and `or` mix, and K-4's "two of the three: B, D and the opened lock".
   The manual does not show the row-paths line. FOLLOWUPS
   `mr-batch-1-k2` (2) is resolved by its commit (step J4, edit W1).
8. **rustdoc** (controller ruling, 2026-10-13): CI's `cargo doc` job
   already fails on `fada29c5` with seven errors. Step J0a fixes them in
   their own commit before RED (edits D1 and D2, comment-only). Edits Q2
   and Q3 write each placeholder string in backticks (`"<k> of"`), and
   step J3 runs CI's exact `cargo doc` command.

### 9.4 Steps

The row filters used below:

```sh
ROWS_K2='test(/(^|::)(b1_summary_paths_forms|b1_summary_paths_edges|b1_summary_open_part_simplified|b1_summary_lists_braced|b1_address_shape_summary_presets|b1_address_shape_summary_card_seats|b1_address_shape_summary_member_values|b1_address_shape_summary_open_thresh|b1_address_shape_summary_braces|b1_address_compromised_row_paths_braces)$/)'
ROWS_B1='test(/(^|::)(b1_summary_paths_forms|b1_summary_paths_edges|b1_summary_open_part_simplified|b1_summary_lists_braced|b1_address_shape_summary_presets|b1_address_shape_summary_card_seats|b1_address_shape_summary_member_values|b1_address_shape_summary_default_shape|b1_address_shape_summary_one_shape_none|b1_address_shape_summary_not_on_refusal|b1_address_shape_summary_open_or|b1_address_shape_summary_open_thresh|b1_address_shape_summary_braces|b1_create_tr_notice_each_shape|b1_create_tr_notice_later_shape_only|b1_create_horizon_line_each_shape|b1_address_compromised_later_shape_letters|b1_address_compromised_later_shape_hot_seat|b1_address_compromised_shape_without_hot_seat|b1_address_compromised_row_paths_braces)$/)'
```

#### Step J0: base, re-check before the fold

```sh
cd /scratch/code/shibboleth/mr-batch-1-build
export PATH=$HOME/.rustup/toolchains/1.85.0-x86_64-unknown-linux-gnu/bin:$HOME/.cargo/bin:$PATH
cargo clippy --version
git status --short
git fetch origin
git rev-parse HEAD origin/build/batch-1
git merge --no-edit origin/master
grep -c 'set braces, ruled, owner, 2026-10-12' design/SPEC_refugium_mr1.md
grep -c '^### `mr-batch-1-k2` ' design/FOLLOWUPS.md
grep -c '^## 9\. Addendum: review r2 K-2' design/PLAN_build_batch-1.md
grep -c 'fn list_words' crates/mr-codec/src/handout.rs
mkdir -p target/gate
cargo nextest run --locked > target/gate/k2-base.log 2>&1; echo "base exit $?"
grep -E '^ +Summary' target/gate/k2-base.log
python3 scripts/plan-edits.py design/PLAN_build_batch-1.md --step D --check
python3 scripts/plan-edits.py design/PLAN_build_batch-1.md --step P --check
python3 scripts/plan-edits.py design/PLAN_build_batch-1.md --step Q --check
python3 scripts/plan-edits.py design/PLAN_build_batch-1.md --step U --subst RED=00000000 --subst GREEN=00000000 --check
python3 scripts/plan-edits.py design/PLAN_build_batch-1.md --step W --subst TKPR=106 --subst TKSHA=00000000 --check
python3 scripts/plan-edits.py design/PLAN_build_batch-1.md --step V --root /scratch/code/shibboleth/mt-mr-batch-1-manual --check
python3 scripts/trace-quote-check.py; echo "trace exit $?"
```

Expected: `clippy 0.1.85 (4d91de4e48 2025-02-17)`; `git status --short`
prints nothing (any line: stop and ask); the two hashes of `rev-parse`
are equal (else: stop and ask); the merge succeeds with no conflict (any
conflict: `git merge --abort`, stop and ask); then `1`, `1`, `1`, `0`
(spec PR 89 has merged and the code has no `list_words` yet); `base
exit 0` and `3735 tests run: 3735 passed, 31 skipped` (the §8 close
gate's count; another count: stop and ask); `plan-edits: all 2
edit(s) of step D apply (--check: nothing written)`; `… all 27 edit(s)
of step P apply …`; `… all 4 edit(s)
of step Q apply …`; `… all 3 edit(s) of step U apply …`; `… all 1
edit(s) of step W apply …`; `… all 1 edit(s) of step V apply …`. The
quote check is **expected to fail here**, with `trace exit 1` and
exactly one new miss, the row `b1_address_shape_summary_open_thresh`
(its quote left the spec in spec PR 89; edit P23 rewrites it):

```text
NEW: TRACE L6060 b1_address_shape_summary_open_thresh: not in the spec: "a thresh of keys alone once simplified, so written without parentheses"
3673 rows with a Quote column: 3052 quote spec text, 621 cite none; 188 rows with a quote the spec does not hold (190 pieces: 1 new, 189 allowlisted); 0 stale allowlist entries; 0 unparsed
```
 Any other `FAIL`, a missing marker, another
count, or another quote miss: stop and ask.

#### Step J0a: the base's rustdoc errors (CI's `cargo doc` job)

`build/batch-1` at `fada29c5` already fails CI's `cargo doc` job (run
38331236635): seven errors in `crates/mr-codec/src/handout.rs`, six in
`shape_summary_line`'s doc (its placeholders `<k>`, `<x>`, `<e>`, `<s>`
and `<path>` read as unclosed HTML tags) and one in
`shape_summary_paths`'s (a public item's link to the private
`summary_simplify`). Edits D1 and D2 fix them, comment-only, as commit
`3e9e2be7` did: the placeholder string goes in backticks, and the private
item is named in backticks without a link. This commit lands on PR 86
before RED.

```sh
python3 scripts/plan-edits.py design/PLAN_build_batch-1.md --step D
cargo fmt --check
RUSTDOCFLAGS="-D warnings" cargo doc --locked --workspace --no-deps --document-private-items --all-features > target/gate/k2-rustdoc-base.log 2>&1; echo "rustdoc exit $?"
grep -cE '^(warning|error)' target/gate/k2-rustdoc-base.log
git add crates/mr-codec/src/handout.rs
git status --short
git commit -F target/gate/k2-rustdoc-msg.txt
```

Expected: `plan-edits: applied 2 edit(s) of step D to 1 file(s)`; `cargo
fmt --check` silent; `rustdoc exit 0`; `0`; `git status --short` lists
exactly `M  crates/mr-codec/src/handout.rs`. Any other result: stop and
ask. `target/gate/k2-rustdoc-msg.txt` reads (then the session's own
trailers, from its system reminder):

```text
rustdoc: backtick the shape summary's placeholders, unlink a private item (CI cargo doc)

Comment-only. Plan design/PLAN_build_batch-1.md §9 step J0a, edits D1-D2:
rustdoc read "shape <k> (id <x>) spending paths at (<e>, <s>): <path>"
in shape_summary_line's doc as unclosed HTML tags, and
shape_summary_paths' public doc linked the private summary_simplify.

RUSTDOCFLAGS="-D warnings" cargo doc --locked --workspace --no-deps --document-private-items --all-features: exit 0
```

#### Step J1: RED (tests, TRACE)

```sh
python3 scripts/plan-edits.py design/PLAN_build_batch-1.md --step P
cargo fmt --check
python3 scripts/trace-quote-check.py
grep -c '| B1 | b1_' design/TRACE_mr_v0_1.md
cargo nextest run --locked --no-fail-fast -E "$ROWS_K2" > target/gate/k2-red.log 2>&1; echo "exit $?"
grep -E 'Starting|Summary|^ +(PASS|FAIL) ' target/gate/k2-red.log | sort -u
grep -E '^ *row [0-9]+: |^ *left: |^ *right: ' target/gate/k2-red.log
grep -nE '^warning' target/gate/k2-red.log
```

Expected: `plan-edits: applied 27 edit(s) of step P to 3 file(s)`;
`cargo fmt --check` silent; the quote check exits 0 with `0 new`, `0
stale allowlist entries` and 3 more rows quoting spec text than master
alone (`3676 rows … 3055 quote spec text`); `20`; `exit 100`, `Starting
10 tests`, `10 tests run: 0 passed, 10 failed`, the ten rows FAIL; then
exactly these lines (in any order; Rust prints `left:` and `right:`
after leading spaces, which the `grep` allows):

```text
left: "2 of (A, B, after height 1,260,000)"
right: "2 of {A, B, after height 1,260,000}"
left: "2 of A, B, C now; D after height 1,260,000"
right: "2 of {A, B, C} now; D after height 1,260,000"
row 1: got "1 of A, B and C now", want "1 of {A, B} and C now"
row 2: got "D and (2 of A, B or C) now", want "D and (2 of {A, B} or C) now"
row 3: got "2 of (1 of A, B, C, D) now", want "2 of {1 of {A, B}, C, D} now"
row 4: got "1 of A, B after height 1,260,000", want "1 of {A, B} after height 1,260,000"
row 5: got "2 of (1 of A, B, C) now", want "2 of {1 of {A, B}, C} now"
row 6: got "1 of (A, after height 1,260,000) and B", want "1 of {A, after height 1,260,000} and B"
row 7: got "C and (A and B or D) now", want "C and ((A and B) or D) now"
row 8: got "C and (A 4,320 blocks after each deposit confirms or B)", want "C and ((A 4,320 blocks after each deposit confirms) or B)"
row 9: got "A and (after height 1,260,000 and 144 blocks after each deposit confirms or B)", want "A and ((after height 1,260,000 and 144 blocks after each deposit confirms) or B)"
row 10: got "2 of (A, B and C, D) now", want "2 of {A, (B and C), D} now"
row 12: got "2 of A, B, C now", want "2 of {A, B, C} now"
row 13: got "A and (B or (C or D)) now", want "A and (B or C or D) now"
row 14: got "2 of (A, B, (C or D)) now", want "2 of {A, B, (C or D)} now"
row 15: got "2 of (A, (B and C or D)) now", want "2 of {A, ((B and C) or D)} now"
row 16: got "2 of (A, 1 of B, C) now", want "2 of {A, 1 of {B, C}} now"
row 17: got "2 of (A, B, C 144 blocks after each deposit confirms)", want "2 of {A, B, (C 144 blocks after each deposit confirms)}"
row 2: got "1 of A, B now", want "1 of {A, B} now"
row 3: got "2 of A, B, C now", want "2 of {A, B, C} now"
row 6: got "1 of (A, after height 1,260,000)", want "1 of {A, after height 1,260,000}"
row 11: got "(A or B) now", want "A or B now"
left: "shape 0 (id 37b62ed4) spending paths at (0, 0): 2 of B, C, E now; D 52,560 blocks after each deposit confirms"
right: "shape 0 (id 37b62ed4) spending paths at (0, 0): 2 of {B, C, E} now; D 52,560 blocks after each deposit confirms"
left: "shape 1 (id b64e8c61) spending paths at (1, 0): 2 of B, C, E now; D after height 1,325,536"
right: "shape 1 (id b64e8c61) spending paths at (1, 0): 2 of {B, C, E} now; D after height 1,325,536"
left: "shape 1 (id b64e8c61) spending paths at (0, 0): 2 of B, C, E now; D after height 1,260,000"
right: "shape 1 (id b64e8c61) spending paths at (0, 0): 2 of {B, C, E} now; D after height 1,260,000"
left: "shape 1 (id 67f86344) spending paths at (0, 0): 2 of (B, D, (nobody or 52,560 blocks after each deposit confirms))"
right: "shape 1 (id 67f86344) spending paths at (0, 0): 2 of {B, D, (nobody or 52,560 blocks after each deposit confirms)}"
left: ["shape 1 (id 224e9c42) spending paths at (0, 0): 1 of B, C and E now", "shape 2 (id e7212cf4) spending paths at (0, 0): D and (2 of B, C or E) now", "shape 3 (id 848af7da) spending paths at (0, 0): D and (B 4,320 blocks after each deposit confirms or C)"]
right: ["shape 1 (id 224e9c42) spending paths at (0, 0): 1 of {B, C} and E now", "shape 2 (id e7212cf4) spending paths at (0, 0): D and (2 of {B, C} or E) now", "shape 3 (id 848af7da) spending paths at (0, 0): D and ((B 4,320 blocks after each deposit confirms) or C)"]
left: ["this row leaves these paths: path 1: 1 of B, D E; funds here pass to whoever can satisfy one of them", "this row leaves these paths: path 1: 2 of B, D 328 days after each deposit confirms; funds here pass to whoever can satisfy one of them", "this row leaves these paths: path 1: B (1 of D, E or 328 days after each deposit confirms); funds here pass to whoever can satisfy one of them", "this row leaves these paths: path 1: 2 of (1 of B, D, E, (nobody or 328 days after each deposit confirms)); funds here pass to whoever can satisfy one of them", "this row leaves these paths: path 1: E (B 328 days after each deposit confirms or D); funds here pass to whoever can satisfy one of them", "this row leaves these paths: path 1: B D; funds here pass to whoever can satisfy one of them", "this row leaves these paths: path 1: B D E; funds here pass to whoever can satisfy one of them", "this row leaves these paths: path 1: 2 of (B, D E, F); funds here pass to whoever can satisfy one of them"]
right: ["this row leaves these paths: path 1: 1 of {B, D} and E; funds here pass to whoever can satisfy one of them", "this row leaves these paths: path 1: 2 of {B, D} 328 days after each deposit confirms; funds here pass to whoever can satisfy one of them", "this row leaves these paths: path 1: B and (1 of {D, E} or 328 days after each deposit confirms); funds here pass to whoever can satisfy one of them", "this row leaves these paths: path 1: 2 of {1 of {B, D}, E, (nobody or 328 days after each deposit confirms)}; funds here pass to whoever can satisfy one of them", "this row leaves these paths: path 1: E and ((B 328 days after each deposit confirms) or D); funds here pass to whoever can satisfy one of them", "this row leaves these paths: path 1: B and D; funds here pass to whoever can satisfy one of them", "this row leaves these paths: path 1: B and D and E; funds here pass to whoever can satisfy one of them", "this row leaves these paths: path 1: 2 of {B, (D and E), F}; funds here pass to whoever can satisfy one of them"]
```

and no `warning` line. Any other count, row or text: stop and ask.

```sh
git add crates/mr-codec/tests/b1_summary.rs crates/mr-cli/tests/b1_items.rs design/TRACE_mr_v0_1.md
git status --short
git commit -F target/gate/k2-red-msg.txt
```

`git status --short` lists exactly those three paths, each `M`, and
nothing else. `target/gate/k2-red-msg.txt` reads (the count lines pasted
from `k2-red.log`; then the session's own trailers, from its system
reminder):

```text
RED: batch 1 review r2 K-2, lists in braces (spec §7 `address`)

Plan design/PLAN_build_batch-1.md §9, edits P1-P27. New rows:
b1_summary_lists_braced (mr-codec; 17 rows, 1-10 and 12-17 fail),
b1_address_shape_summary_braces (mr-cli; three shapes, one list),
b1_address_compromised_row_paths_braces (mr-cli; eight cards, one list);
row 14 of b1_summary_open_part_simplified; seven earlier B1 tests'
outputs rewritten. TRACE: B1 17 to 20 rows (O 12 to 15), the Total
3,051 to 3,054.

<Starting line>
<Summary line>
trace-quote-check: <its one line>
```

#### Step J2: GREEN (code)

```sh
python3 scripts/plan-edits.py design/PLAN_build_batch-1.md --step Q
cargo fmt --check
cargo nextest run --locked -E "$ROWS_B1" > target/gate/k2-green.log 2>&1; echo "exit $?"
grep -E 'Starting|Summary' target/gate/k2-green.log
```

Expected: `plan-edits: applied 4 edit(s) of step Q to 1 file(s)`;
fmt silent; `exit 0`, `Starting 20 tests`, `20 tests run: 20 passed`.
Any other result: stop and ask. Then:

```sh
git add crates/mr-codec/src/handout.rs
git status --short
git commit -F target/gate/k2-green-msg.txt
```

Exactly that file staged. Message (then the session's own trailers):

```text
GREEN: batch 1 review r2 K-2, lists in braces (spec §7 `address`)

Plan design/PLAN_build_batch-1.md §9, edits Q1-Q4: handout::list_words
(every "<k> of" list in braces, its members joined by ", "),
and_words, Within and grouped (parentheses where an `and` and an `or`
mix and around an `and` or `or` member), summary_part and count_part;
summary_words and count_words
rewritten on them (the row-paths `and` now joined by " and ").

<Starting line>
<Summary line>
```

#### Step J3: bookkeeping and the phase-close gate

```sh
RED=$(git rev-parse --short=8 HEAD~1); GREEN=$(git rev-parse --short=8 HEAD)
git log --oneline -2
python3 scripts/plan-edits.py design/PLAN_build_batch-1.md --step U --subst RED=$RED --subst GREEN=$GREEN
cargo nextest run --locked > target/gate/k2-nextest.log 2>&1; echo "nextest exit $?"
cargo test --locked --doc > target/gate/k2-doc.log 2>&1; echo "doc exit $?"
cargo fmt --check > target/gate/k2-fmt.log 2>&1; echo "fmt exit $?"
cargo clippy --locked --all-targets -- -D warnings > target/gate/k2-clippy.log 2>&1; echo "clippy exit $?"
RUSTDOCFLAGS="-D warnings" cargo doc --locked --workspace --no-deps --document-private-items --all-features > target/gate/k2-rustdoc.log 2>&1; echo "rustdoc exit $?"
bash ci/repro/vendor-freshness.sh > target/gate/k2-vendor.log 2>&1; echo "vendor exit $?"
python3 scripts/trace-quote-check.py > target/gate/k2-trace.log 2>&1; echo "trace exit $?"
python3 scripts/test_trace_quote_check.py > target/gate/k2-trace-tests.log 2>&1; echo "trace-tests exit $?"
cargo nextest run --locked -E "$ROWS_B1" > target/gate/k2-rows.log 2>&1; echo "rows exit $?"
bash scripts/regtest-spend/run.sh /nix/store/h014588m81wq2q1pw5s81b8hv610ziy3-bitcoind-31.1/bin > target/gate/k2-regtest.log 2>&1; echo "regtest exit $?"
grep -E '^ +Summary' target/gate/k2-nextest.log target/gate/k2-rows.log target/gate/k2-regtest.log
grep -E '^test result' target/gate/k2-doc.log
tail -1 target/gate/k2-vendor.log; cat target/gate/k2-trace.log; tail -1 target/gate/k2-trace-tests.log
grep -cE '^(warning|error)' target/gate/k2-rustdoc.log
grep -c '| B1 | b1_' design/TRACE_mr_v0_1.md
```

`git log --oneline -2` shows the GREEN commit, then the RED one.
Expected: `plan-edits: applied 3 edit(s) of step U to 3 file(s)`, then:

| Run | Expected |
|---|---|
| nextest | exit 0, `3738 tests run: 3738 passed, 31 skipped` (step J0's 3,735 plus 3) |
| doc | exit 0, every `test result: ok` |
| fmt, clippy | exit 0 |
| rustdoc (CI's `cargo doc` job) | exit 0, and `0` `warning`/`error` lines |
| vendor-freshness | exit 0, `vendor-freshness: OK -- vendor/ satisfies Cargo.lock and both git sources are grounded.` |
| trace quote check | exit 0, step J1's line |
| its tests | exit 0, `OK` |
| the rows by exact name | exit 0, `20 tests run: 20 passed`; TRACE holds 20 B1 rows (`20`), a match |
| regtest (Core rows) | exit 0, every row passed (§4 step 3's note on the Core path holds) |

Any other count or exit: stop and ask.

```sh
git add design/FOLLOWUPS.md design/TRACE_mr_v0_1.md design/SPEC_ERRATA_mr_v0_1.md
git status --short
git commit -F target/gate/k2-close-msg.txt
git push origin build/batch-1
```

Exactly those three files staged. Message (lines pasted from the logs;
then the session's own trailers):

```text
batch 1 review r2 K-2: bookkeeping and phase-close gate

Plan design/PLAN_build_batch-1.md §9, edits U1-U3: FOLLOWUPS mr-batch-1-k2
(1) resolved by GREEN <GREEN> (RED <RED>); TRACE count paragraph;
SPEC_ERRATA "Batch 1 build: review r2 K-2".

Phase-close gate (toolchain 1.85.0, clippy 0.1.85):
nextest: <Summary line>
doc: <test result lines>
fmt: clean; clippy -D warnings: clean
rustdoc (RUSTDOCFLAGS="-D warnings", CI's cargo doc command): exit 0
vendor-freshness: <its last line>
trace-quote-check: <its line>; its tests: OK
rows by exact name: <Summary line> (TRACE: 20 B1 rows)
regtest (Core v31.1.0): <Summary line>
```

#### Step J4: the toolkit manual (item (2)), then its FOLLOWUPS line

```sh
cd /scratch/code/shibboleth/mt-mr-batch-1-manual
git status --short
git fetch origin
git rev-parse HEAD origin/build/mr-batch-1-manual
P=/scratch/code/shibboleth/mr-batch-1-build
python3 $P/scripts/plan-edits.py $P/design/PLAN_build_batch-1.md --step V --root .
bash docs/manual/tests/root-shaped.sh docs/manual/src/40-cli-reference/45-mr.md; echo "chapter exit $?"
cd docs/manual
markdownlint-cli2 src/40-cli-reference/45-mr.md
cspell --no-progress src/40-cli-reference/45-mr.md
lychee --offline --no-progress src/40-cli-reference/45-mr.md
cd ../..
git add docs/manual/src/40-cli-reference/45-mr.md
git status --short
git commit -F $P/target/gate/k2-manual-msg.txt
git push origin build/mr-batch-1-manual
```

Expected: `git status --short` prints nothing; the two hashes are equal
(else: stop and ask); `plan-edits: applied 1 edit(s) of step V to 1
file(s)`; `chapter exit 0`; the three linters exit 0; then exactly the
one path staged, `M`. Message (`$P/target/gate/k2-manual-msg.txt`; then
the session's own trailers):

```text
manual: mr address summary lists in braces (refugium batch 1 review r2 K-2)

In lockstep with bg002h/mnemonic-refugium build/batch-1 (GREEN <GREEN>):
every threshold list is written in braces with its members joined by
commas alone, a member with its own `and` or `or` is in parentheses,
parentheses also mark where `and` and `or` mix, and review
r2 K-4's "2 of B, D and the opened lock" reads "two of the three: B, D
and the opened lock".
```

Then, back in the refugium worktree:

```sh
cd /scratch/code/shibboleth/mr-batch-1-build
TKSHA=$(git -C /scratch/code/shibboleth/mt-mr-batch-1-manual rev-parse --short=8 HEAD)
python3 scripts/plan-edits.py design/PLAN_build_batch-1.md --step W --subst TKPR=106 --subst TKSHA=$TKSHA
python3 scripts/trace-quote-check.py
git add design/FOLLOWUPS.md && git commit -F target/gate/k2-followups-msg.txt && git push origin build/batch-1
```

Expected: `plan-edits: applied 1 edit(s) of step W to 1 file(s)`; the
quote check as at step J3. Message: `batch 1 review r2 K-2: FOLLOWUPS
(2) built in toolkit PR 106 (<TKSHA>)`, a blank line, then the session's
trailers.

#### Step J5: hand back

Report to the coordinator the five commit hashes (step J0a's rustdoc
fix, RED, GREEN, close, FOLLOWUPS), the toolkit commit, and step J3's gate table with its
measured lines. Do not request a review, mark either PR ready, merge, or
edit either PR's body: review r3 of the whole diff is the coordinator's
next step.

### 9.5 The edits

#### Edit D1: `crates/mr-codec/src/handout.rs` (replace)

Find (exactly once):

````rust
/// Spec §7 `address` (batch 1): the shape summary line, printed on a card
/// with two or more shapes just before the address line: "shape <k> (id
/// <x>) spending paths at (<e>, <s>): <path>; <path>; …". `label` is the
/// shape's label (`CardShape::label`); `letters[j]` is the letter of the
/// shape's own seat `@j` (its card seat's letter), since the counting tree
/// names a shape's keys by its own `@j`. It describes member (e, s) alone
/// and compares no shapes.
````

Replace with:

````rust
/// Spec §7 `address` (batch 1): the shape summary line, printed on a card
/// with two or more shapes just before the address line:
/// `"shape <k> (id <x>) spending paths at (<e>, <s>): <path>; <path>; …"`.
/// `label` is the shape's label (`CardShape::label`); `letters[j]` is the
/// letter of the shape's own seat `@j` (its card seat's letter), since the
/// counting tree names a shape's keys by its own `@j`. It describes member
/// (e, s) alone and compares no shapes.
````

#### Edit D2: `crates/mr-codec/src/handout.rs` (replace)

Find (exactly once):

````rust
/// ([`summary_simplify`], batch 1 build review r1 I-1), a path that is a
````

Replace with:

````rust
/// (`summary_simplify`, batch 1 build review r1 I-1), a path that is a
````

#### Edit P1: `crates/mr-codec/tests/b1_summary.rs` (replace)

Find (exactly once):

````rust
        "2 of A, B, C now; D after height 1,260,000",
````

Replace with:

````rust
        "2 of {A, B, C} now; D after height 1,260,000",
````

#### Edit P2: `crates/mr-codec/tests/b1_summary.rs` (replace)

Find (exactly once):

````rust
        "2 of A, B, C now",
    );
    // 3of5-2heirs-tr: the unspendable key left out, nested tap tree flattened
````

Replace with:

````rust
        "2 of {A, B, C} now",
    );
    // 3of5-2heirs-tr: the unspendable key left out, nested tap tree flattened
````

#### Edit P3: `crates/mr-codec/tests/b1_summary.rs` (replace)

Find (exactly once):

````rust
        "3 of A, B, C, D, E now; F 65,535 blocks after each deposit confirms; G after height 1,260,000",
````

Replace with:

````rust
        "3 of {A, B, C, D, E} now; F 65,535 blocks after each deposit confirms; G after height 1,260,000",
````

#### Edit P4: `crates/mr-codec/tests/b1_summary.rs` (replace)

Find (exactly once):

````rust
        "2 of (A, B, after height 1,260,000)",
````

Replace with:

````rust
        "2 of {A, B, after height 1,260,000}",
````

#### Edit P5: `crates/mr-codec/tests/b1_summary.rs` (replace)

Find (exactly once):

````rust
            "1 of A, B now",
````

Replace with:

````rust
            "1 of {A, B} now",
````

#### Edit P6: `crates/mr-codec/tests/b1_summary.rs` (replace)

Find (exactly once):

````rust
        // 3: k − m over keys alone reads without parentheses
        (
            Count::Thresh {
                k: 3,
                subs: vec![key(0), key(1), key(2), open()],
            },
            "2 of A, B, C now",
````

Replace with:

````rust
        // 3: k − m over keys alone
        (
            Count::Thresh {
                k: 3,
                subs: vec![key(0), key(1), key(2), open()],
            },
            "2 of {A, B, C} now",
````

#### Edit P7: `crates/mr-codec/tests/b1_summary.rs` (replace)

Find (exactly once):

````rust
        // 6: k − m over a key and a lock keeps its parentheses, no " now"
        (
            Count::Thresh {
                k: 2,
                subs: vec![key(0), open(), lock(Height, 1_260_000)],
            },
            "1 of (A, after height 1,260,000)",
````

Replace with:

````rust
        // 6: k − m over a key and a lock, in braces, no " now"
        (
            Count::Thresh {
                k: 2,
                subs: vec![key(0), open(), lock(Height, 1_260_000)],
            },
            "1 of {A, after height 1,260,000}",
````

#### Edit P8: `crates/mr-codec/tests/b1_summary.rs` (replace)

Find (exactly once):

````rust
        (and(vec![or(vec![key(0), key(1)]), open()]), "(A or B) now"),
````

Replace with:

````rust
        (and(vec![or(vec![key(0), key(1)]), open()]), "A or B now"),
````

#### Edit P9: `crates/mr-codec/tests/b1_summary.rs` (replace)

Find (exactly once):

````rust
                subs: vec![open(), lock(Height, 1_260_000)],
            },
            "anyone after height 1,260,000",
        ),
    ];
````

Replace with:

````rust
                subs: vec![open(), lock(Height, 1_260_000)],
            },
            "anyone after height 1,260,000",
        ),
        // 14: an `and` whose parts all need nothing needs nothing (spec PR 88
        // review r1 M-1)
        (
            and(vec![key(0), or(vec![key(1), and(vec![open(), open_h()])])]),
            "A now",
        ),
    ];
````

#### Edit P10: `crates/mr-cli/tests/b1_items.rs` (replace)

Find (exactly once):

````rust
        "B now; C after height 1,260,000",
        "2 of B, C, E now; D after height 1,260,000",
        "3 of B, C, E, D, F now; H 65,535 blocks after each deposit confirms; G after height 1,260,000",
        "2 of B, C, E now",
        "3 of B, C, E, D, F now; H 65,535 blocks after each deposit confirms; G after height 1,260,000",
````

Replace with:

````rust
        "B now; C after height 1,260,000",
        "2 of {B, C, E} now; D after height 1,260,000",
        "3 of {B, C, E, D, F} now; H 65,535 blocks after each deposit confirms; G after height 1,260,000",
        "2 of {B, C, E} now",
        "3 of {B, C, E, D, F} now; H 65,535 blocks after each deposit confirms; G after height 1,260,000",
````

#### Edit P11: `crates/mr-cli/tests/b1_items.rs` (replace)

Find (exactly once):

````rust
        "2 of B, C, E now; D 52,560 blocks after each deposit confirms",
        "3 of B, C, E, F, H now; G 52,560 blocks after each deposit confirms",
        "2 of F, H now; D 52,560 blocks after each deposit confirms",
````

Replace with:

````rust
        "2 of {B, C, E} now; D 52,560 blocks after each deposit confirms",
        "3 of {B, C, E, F, H} now; G 52,560 blocks after each deposit confirms",
        "2 of {F, H} now; D 52,560 blocks after each deposit confirms",
````

#### Edit P12: `crates/mr-cli/tests/b1_items.rs` (replace)

Find (exactly once):

````rust
            "{} spending paths at (1, 0): 2 of B, C, E now; D after height 1,325,536",
````

Replace with:

````rust
            "{} spending paths at (1, 0): 2 of {{B, C, E}} now; D after height 1,325,536",
````

#### Edit P13: `crates/mr-cli/tests/b1_items.rs` (replace)

Find (exactly once):

````rust
            "{} spending paths at (1, 0): 3 of B, C, E, D, F now; H 65,535 blocks after each deposit confirms; G after height 1,325,536",
````

Replace with:

````rust
            "{} spending paths at (1, 0): 3 of {{B, C, E, D, F}} now; H 65,535 blocks after each deposit confirms; G after height 1,325,536",
````

#### Edit P14: `crates/mr-cli/tests/b1_items.rs` (replace)

Find (exactly once):

````rust
            "{l} spending paths at (0, 0): 2 of (B, D, (nobody or 52,560 blocks after each deposit confirms))"
````

Replace with:

````rust
            "{l} spending paths at (0, 0): 2 of {{B, D, (nobody or 52,560 blocks after each deposit confirms)}}"
````

#### Edit P15: `crates/mr-cli/tests/b1_items.rs` (replace)

Find (exactly once):

````rust
        &format!("{l} spending paths at (0, 1): 1 of B, D now"),
````

Replace with:

````rust
        &format!("{l} spending paths at (0, 1): 1 of {{B, D}} now"),
````

#### Edit P16: `crates/mr-codec/tests/b1_summary.rs` (append)

````rust

/// Spec §7 `address` (batch 1 build review r2 K-2; owner ruling 2026-10-12,
/// set braces): every "<k> of" list is written "<k> of {…}", its members
/// joined by ", " alone, a member that is an `and` or an `or` in
/// parentheses, and otherwise parentheses stand only where an `and` and an
/// `or` mix. Every row is checked; the failure lists each row that differs,
/// by number.
#[test]
fn b1_summary_lists_braced() {
    use LockKind::{Blocks, Height};
    let multi = |k: usize, keys: &[u8]| Count::Multi {
        k,
        keys: keys.to_vec(),
    };
    let rows: Vec<(Count, &str)> = vec![
        // 1: a multi within an `and` (r2 K-2, the first probe)
        (
            and(vec![multi(1, &[0, 1]), key(2)]),
            "1 of {A, B} and C now",
        ),
        // 2: a multi within an `or` (r2 K-2, the second probe)
        (
            and(vec![key(3), or(vec![multi(2, &[0, 1]), key(2)])]),
            "D and (2 of {A, B} or C) now",
        ),
        // 3: a multi within a `thresh`
        (
            Count::Thresh {
                k: 2,
                subs: vec![multi(1, &[0, 1]), key(2), key(3)],
            },
            "2 of {1 of {A, B}, C, D} now",
        ),
        // 4: a multi within an `and` with a lock: the lock follows the braces
        (
            and(vec![multi(1, &[0, 1]), lock(Height, 1_260_000)]),
            "1 of {A, B} after height 1,260,000",
        ),
        // 5: a thresh of keys alone within a `thresh`
        (
            Count::Thresh {
                k: 2,
                subs: vec![
                    Count::Thresh {
                        k: 1,
                        subs: vec![key(0), key(1)],
                    },
                    key(2),
                ],
            },
            "2 of {1 of {A, B}, C} now",
        ),
        // 6: a thresh with a lock among its members, within an `and`
        (
            and(vec![
                Count::Thresh {
                    k: 1,
                    subs: vec![key(0), lock(Height, 1_260_000)],
                },
                key(1),
            ]),
            "1 of {A, after height 1,260,000} and B",
        ),
        // 7: an `and` within an `or` (the andor form): they mix
        (
            and(vec![key(2), or(vec![and(vec![key(0), key(1)]), key(3)])]),
            "C and ((A and B) or D) now",
        ),
        // 8: an `and` with a lock within an `or`: the lock binds its part
        (
            and(vec![
                key(2),
                or(vec![and(vec![key(0), lock(Blocks, 4_320)]), key(1)]),
            ]),
            "C and ((A 4,320 blocks after each deposit confirms) or B)",
        ),
        // 9: an `and` of locks alone within an `or`
        (
            and(vec![
                key(0),
                or(vec![
                    and(vec![lock(Height, 1_260_000), lock(Blocks, 144)]),
                    key(1),
                ]),
            ]),
            "A and ((after height 1,260,000 and 144 blocks after each deposit confirms) or B)",
        ),
        // 10: an `and` as a member is in parentheses
        (
            Count::Thresh {
                k: 2,
                subs: vec![key(0), and(vec![key(1), key(2)]), key(3)],
            },
            "2 of {A, (B and C), D} now",
        ),
        // 11: an `and` within an `and` is not parenthesized
        (
            and(vec![key(0), and(vec![key(1), key(2)])]),
            "A and B and C now",
        ),
        // 12: a whole-path multi is in braces too
        (multi(2, &[0, 1, 2]), "2 of {A, B, C} now"),
        // 13: an `or` within an `or` is not parenthesized
        (
            and(vec![key(0), or(vec![key(1), or(vec![key(2), key(3)])])]),
            "A and (B or C or D) now",
        ),
        // 14: an `or` as a member is in parentheses
        (
            Count::Thresh {
                k: 2,
                subs: vec![key(0), key(1), or(vec![key(2), key(3)])],
            },
            "2 of {A, B, (C or D)} now",
        ),
        // 15: an `and` within an `or` as a member
        (
            Count::Thresh {
                k: 2,
                subs: vec![key(0), or(vec![and(vec![key(1), key(2)]), key(3)])],
            },
            "2 of {A, ((B and C) or D)} now",
        ),
        // 16: a list as a member is braced already: no parentheses
        (
            Count::Thresh {
                k: 2,
                subs: vec![key(0), multi(1, &[1, 2])],
            },
            "2 of {A, 1 of {B, C}} now",
        ),
        // 17: an `and` with a lock as a member is an `and`: in parentheses
        (
            Count::Thresh {
                k: 2,
                subs: vec![key(0), key(1), and(vec![key(2), lock(Blocks, 144)])],
            },
            "2 of {A, B, (C 144 blocks after each deposit confirms)}",
        ),
    ];
    let bad: Vec<String> = rows
        .into_iter()
        .enumerate()
        .filter_map(|(i, (c, want))| {
            let got = shape_summary_paths(c, &LETTERS);
            (got != want).then(|| format!("row {}: got {got:?}, want {want:?}", i + 1))
        })
        .collect();
    assert!(bad.is_empty(), "rows that differ:\n{}", bad.join("\n"));
}
````

#### Edit P17: `crates/mr-cli/tests/b1_items.rs` (append)

````rust

// ---- review r2 K-2: lists in braces (spec §7 `address`) -------------------

#[test]
fn b1_address_shape_summary_braces() {
    // A plain four-shape card, no rows: shape 0 a multi of every seat, then
    // review r2 K-2's two probes and an `andor` within an `and`. The three
    // lines are compared as one list first, so a failure shows all three.
    let card = mint(
        "template wsh(multi(2,@0,@1,@2,@3))\nslots none\n\ntemplate wsh(and_v(v:multi(1,@0,@1),pk(@2)))\nslots none\n\ntemplate wsh(and_v(v:pk(@3),or_d(multi(2,@0,@1),pk(@2))))\nslots none\n\ntemplate wsh(and_v(v:pk(@3),andor(pk(@0),older(4320),pk(@1))))\nslots none\n",
        4,
        &[],
    );
    let want: Vec<String> = [
        "1 of {B, C} and E now",
        "D and (2 of {B, C} or E) now",
        "D and ((B 4,320 blocks after each deposit confirms) or C)",
    ]
    .iter()
    .enumerate()
    .map(|(i, w)| format!("{} spending paths at (0, 0): {w}", label(&card, i + 1)))
    .collect();
    let outs: Vec<Output> = (1..=3).map(|k| address(&card, Some(k), 0, &[])).collect();
    let got: Vec<String> = outs
        .iter()
        .map(|o| {
            out(o)
                .lines()
                .find(|l| l.contains(" spending paths at ("))
                .unwrap_or("")
                .to_owned()
        })
        .collect();
    assert_eq!(got, want);
    for (o, w) in outs.iter().zip(&want) {
        summary_is(o, w);
    }
}

#[test]
fn b1_address_compromised_row_paths_braces() {
    // The row-paths line of `--compromised` at a row that switches the hot
    // path off follows the summary's rule (owner, 2026-10-12, set braces):
    // a list in braces, an `and` joined by " and ", parentheses where an
    // `and` and an `or` mix and around an `and` or `or` member, an `and`
    // within an `and` without them. The
    // eight lines are compared as one list, so a failure shows all eight.
    let cases: [(&str, &str, &str, &str); 8] = [
        (
            "wsh(or_d(pk(@2),and_v(v:multi(1,@0,@1),pk(@3))))",
            "off keep\n",
            "B,D,hot,E",
            "path 1: 1 of {B, D} and E",
        ),
        (
            "wsh(or_d(pk(@2),and_v(v:multi(2,@0,@1),older(52560))))",
            "off keep\n",
            "B,D,hot",
            "path 1: 2 of {B, D} 328 days after each deposit confirms",
        ),
        (
            "wsh(or_d(pk(@2),and_v(v:pk(@0),or_d(multi(1,@1,@3),older(52560)))))",
            "off keep keep\n",
            "B,D,hot,E",
            "path 1: B and (1 of {D, E} or 328 days after each deposit confirms)",
        ),
        (
            "wsh(or_d(pk(@2),thresh(2,multi(1,@0,@1),s:pk(@3),sln:older(52560))))",
            "off keep\n",
            "B,D,hot,E",
            "path 1: 2 of {1 of {B, D}, E, (nobody or 328 days after each deposit confirms)}",
        ),
        (
            "wsh(or_d(pk(@2),and_v(v:pk(@3),andor(pk(@0),older(52560),pk(@1)))))",
            "off keep keep\n",
            "B,D,hot,E",
            "path 1: E and ((B 328 days after each deposit confirms) or D)",
        ),
        (
            "wsh(or_d(pk(@2),and_v(v:pk(@0),pk(@1))))",
            "off keep\n",
            "B,D,hot",
            "path 1: B and D",
        ),
        (
            "wsh(or_d(pk(@2),and_v(v:pk(@0),and_v(v:pk(@1),pk(@3)))))",
            "off keep\n",
            "B,D,hot,E",
            "path 1: B and D and E",
        ),
        (
            "wsh(or_d(pk(@2),thresh(2,pk(@0),a:and_b(pk(@1),s:pk(@3)),a:pk(@4))))",
            "off keep\n",
            "B,D,hot,E,F",
            "path 1: 2 of {B, (D and E), F}",
        ),
    ];
    let errs: Vec<String> = cases
        .iter()
        .map(|(shape1, rows, seat_map, _)| {
            let card = hot_card(
                root_fixtures::J1_TEMPLATE,
                shape1,
                rows,
                seat_map,
                &["--hot-cold-seed", "--lockup-slot", "--reorder-slot"],
            );
            compromised(&card, 1)
        })
        .collect();
    let got: Vec<&str> = errs
        .iter()
        .map(|e| {
            e.lines()
                .find(|l| l.starts_with("this row leaves these paths: "))
                .unwrap_or("")
        })
        .collect();
    let want: Vec<String> = cases
        .iter()
        .map(|c| {
            format!(
                "this row leaves these paths: {}; funds here pass to whoever can satisfy one of them",
                c.3
            )
        })
        .collect();
    assert_eq!(got, want);
    for (e, c) in errs.iter().zip(&cases) {
        assert_eq!(*e, retired(c.3));
    }
}
````

#### Edit P18: `design/TRACE_mr_v0_1.md` (replace)

Find (exactly once):

````markdown
| §7 `address` | L25455 | "an `and` form is its parts other than locks joined by" | (library) `shape_summary_paths`: owner-heir "A now; B after height 1,260,000"; a `thresh` of keys reads as a multi "2 of A, B, C now; D after height 1,260,000"; a multi "2 of A, B, C now"; 3of5-2heirs-tr, the unspendable key left out and the nested tap tree flattened; "A after time 1,700,000,000 (2023-11-14)", "A 1 block after each deposit confirms", "A 512 seconds after each deposit confirms"; a lock before its key "A after height 1,260,000"; two locks joined by " and "; "A and B now" | O | B1 | b1_summary_paths_forms | |
````

Replace with:

````markdown
| §7 `address` | L25575-25576 | "an `and` form is its parts other than locks joined by" | (library) `shape_summary_paths`: owner-heir "A now; B after height 1,260,000"; a `thresh` of keys reads as a multi "2 of {A, B, C} now; D after height 1,260,000"; a multi "2 of {A, B, C} now"; 3of5-2heirs-tr, the unspendable key left out and the nested tap tree flattened "3 of {A, B, C, D, E} now; …"; "A after time 1,700,000,000 (2023-11-14)", "A 1 block after each deposit confirms", "A 512 seconds after each deposit confirms"; a lock before its key "A after height 1,260,000"; two locks joined by " and "; "A and B now" | O | B1 | b1_summary_paths_forms | |
````

#### Edit P19: `design/TRACE_mr_v0_1.md` (replace)

Find (exactly once):

````markdown
| §7 `address` | L25463 | "A path with no key, hash or `0` begins" | (library) an `or` inside a path "A and (after height 1,260,000 or 52,560 blocks after each deposit confirms)"; a `thresh` with a lock "2 of (A, B, after height 1,260,000)", no "now"; "A and a hash preimage now"; "anyone after height 1,260,000", "anyone now"; an `open` lock left out "A now"; "A and nobody now"; a lone unspendable key "nobody"; a seat past the letters "@7 now" | O | B1 | b1_summary_paths_edges | |
````

Replace with:

````markdown
| §7 `address` | L25583 | "A path with no key, hash or `0` begins" | (library) an `or` inside a path "A and (after height 1,260,000 or 52,560 blocks after each deposit confirms)"; a `thresh` with a lock "2 of {A, B, after height 1,260,000}", no "now"; "A and a hash preimage now"; "anyone after height 1,260,000", "anyone now"; an `open` lock left out "A now"; "A and nobody now"; a lone unspendable key "nobody"; a seat past the letters "@7 now" | O | B1 | b1_summary_paths_edges | |
````

#### Edit P20: `design/TRACE_mr_v0_1.md` (replace)

Find (exactly once):

````markdown
| §7 `address` | L25439 | "every run that prints an address prints one line on stdout immediately before its address line" | the five-shape card, `address --shape k` at (0, 0), k = 0 … 4: exactly one summary line, the address line next, "shape <k> (id <x_k>) spending paths at (0, 0): " then "B now; C after height 1,260,000", "2 of B, C, E now; D after height 1,260,000", "3 of B, C, E, D, F now; H 65,535 blocks after each deposit confirms; G after height 1,260,000", "2 of B, C, E now", the k = 2 paths again; no stderr line holds "spending paths" | O | B1 | b1_address_shape_summary_presets | |
````

Replace with:

````markdown
| §7 `address` | L25530-25531 | "every run that prints an address prints one line on stdout immediately before its address line" | the five-shape card, `address --shape k` at (0, 0), k = 0 … 4: exactly one summary line, the address line next, "shape <k> (id <x_k>) spending paths at (0, 0): " then "B now; C after height 1,260,000", "2 of {B, C, E} now; D after height 1,260,000", "3 of {B, C, E, D, F} now; H 65,535 blocks after each deposit confirms; G after height 1,260,000", "2 of {B, C, E} now", the k = 2 paths again; no stderr line holds "spending paths" | O | B1 | b1_address_shape_summary_presets | |
````

#### Edit P21: `design/TRACE_mr_v0_1.md` (replace)

Find (exactly once):

````markdown
| §7 `address` | L25452 | "a later shape's own `@j` is written as the card seat it maps to" | J3: shape 0 "2 of B, C, E now; D 52,560 blocks after each deposit confirms", shape 1 "3 of B, C, E, F, H now; G 52,560 blocks …", shape 2 (own @0, @1, @2 = card @4, @5, @3) "2 of F, H now; D 52,560 blocks …" | O | B1 | b1_address_shape_summary_card_seats | |
````

Replace with:

````markdown
| §7 `address` | L25573 | "a later shape's own `@j` is written as the card seat it maps to" | J3: shape 0 "2 of {B, C, E} now; D 52,560 blocks after each deposit confirms", shape 1 "3 of {B, C, E, F, H} now; G 52,560 blocks …", shape 2 (own @0, @1, @2 = card @4, @5, @3) "2 of {F, H} now; D 52,560 blocks …" | O | B1 | b1_address_shape_summary_card_seats | |
````

#### Edit P22: `design/TRACE_mr_v0_1.md` (replace)

Find (exactly once):

````markdown
| §7 `address` | L25488-25489 | "an `and` form or a `thresh` left with one part is that part" | (library) `shape_summary_paths`, each path simplified before its words (review r1 I-1), 13 hand-built trees, every one checked and each mismatch listed by number: an `or` with an open part met, "A now"; the `sln:` idiom "1 of A, B now"; k − m over keys "2 of A, B, C now"; m ≥ k "anyone now"; a one-part `thresh` "A now"; over a key and a lock "1 of (A, after height 1,260,000)"; an `or` of a real lock and an open one "A now"; nested "C now"; a top-level `or` with an open part "A now; anyone now"; a `0` kept "A and (B or nobody) now"; no re-flattening "(A or B) now"; a path that is a `0` once simplified left out "A now"; a `thresh` left with one lock "anyone after height 1,260,000" | O | B1 | b1_summary_open_part_simplified | |
````

Replace with:

````markdown
| §7 `address` | L25552-25553 | "an `and` form or a `thresh` left with one part is that part" | (library) `shape_summary_paths`, each path simplified before its words (review r1 I-1), 14 hand-built trees, every one checked and each mismatch listed by number: an `or` with an open part met, "A now"; the `sln:` idiom "1 of {A, B} now"; k − m over keys "2 of {A, B, C} now"; m ≥ k "anyone now"; a one-part `thresh` "A now"; over a key and a lock "1 of {A, after height 1,260,000}"; an `or` of a real lock and an open one "A now"; nested "C now"; a top-level `or` with an open part "A now; anyone now"; a `0` kept "A and (B or nobody) now"; no re-flattening "A or B now"; a path that is a `0` once simplified left out "A now"; a `thresh` left with one lock "anyone after height 1,260,000"; an `and` whose parts all need nothing "A now" (spec PR 88 review r1 M-1) | O | B1 | b1_summary_open_part_simplified | |
````

#### Edit P23: `design/TRACE_mr_v0_1.md` (replace)

Find (exactly once):

````markdown
| §7 `address` | L25499-25500 | "a `thresh` of keys alone once simplified, so written without parentheses" | the same card form, shape 1 `wsh(thresh(2,pk(@0),s:pk(@1),sln:older(52560)))` with slot 1 row `open`: at (0, 0) "… 2 of (B, D, (nobody or 52,560 blocks after each deposit confirms))", unchanged; at (0, 1) with `--open-slot` "… 1 of B, D now" (before the fold "2 of (B, D, (nobody)) now") | O | B1 | b1_address_shape_summary_open_thresh | |
````

Replace with:

````markdown
| §7 `address` | L25563-25564 | "a `thresh` of keys alone once simplified" | the same card form, shape 1 `wsh(thresh(2,pk(@0),s:pk(@1),sln:older(52560)))` with slot 1 row `open`: at (0, 0) "… 2 of {B, D, (nobody or 52,560 blocks after each deposit confirms)}"; at (0, 1) with `--open-slot` "… 1 of {B, D} now" (before the r1 I-1 fold "2 of (B, D, (nobody)) now") | O | B1 | b1_address_shape_summary_open_thresh | |
````

#### Edit P24: `design/TRACE_mr_v0_1.md` (insert-after)

Anchor (exactly once):

````markdown
| §7 `address` | L25563-25564 | "a `thresh` of keys alone once simplified" | the same card form, shape 1 `wsh(thresh(2,pk(@0),s:pk(@1),sln:older(52560)))` with slot 1 row `open`: at (0, 0) "… 2 of {B, D, (nobody or 52,560 blocks after each deposit confirms)}"; at (0, 1) with `--open-slot` "… 1 of {B, D} now" (before the r1 I-1 fold "2 of (B, D, (nobody)) now") | O | B1 | b1_address_shape_summary_open_thresh | |
````

Insert right after the anchor:

````markdown
| §7 `address` | L25590 | "Parentheses stand where an `and` form and an `or` form mix" | (library) `shape_summary_paths`, lists in braces (review r2 K-2, set braces), 17 hand-built trees, every one checked and each mismatch listed by number: a multi within an `and` "1 of {A, B} and C now"; within an `or` "D and (2 of {A, B} or C) now"; within a `thresh` "2 of {1 of {A, B}, C, D} now"; with a lock "1 of {A, B} after height 1,260,000"; a thresh of keys within a `thresh` "2 of {1 of {A, B}, C} now"; a thresh with a lock within an `and` "1 of {A, after height 1,260,000} and B"; an `and` within an `or` "C and ((A and B) or D) now"; with a lock "C and ((A 4,320 blocks after each deposit confirms) or B)"; of locks alone "A and ((after height 1,260,000 and 144 blocks after each deposit confirms) or B)"; an `and` as a member in parentheses "2 of {A, (B and C), D} now"; an `and` within an `and` "A and B and C now"; a whole-path multi "2 of {A, B, C} now"; an `or` within an `or` "A and (B or C or D) now"; an `or` as a member in parentheses "2 of {A, B, (C or D)} now"; an `and` within an `or` as a member "2 of {A, ((B and C) or D)} now"; a list as a member, braced already, "2 of {A, 1 of {B, C}} now"; an `and` with a lock as a member "2 of {A, B, (C 144 blocks after each deposit confirms)}" | O | B1 | b1_summary_lists_braced | |
| §7 `address` | L25597-25598 | "So every line has one reading, the script's" | plain four-shape card, seat map B,C,E,D, no rows, shape 0 `wsh(multi(2,@0,@1,@2,@3))`; `address --shape k` at (0, 0): shape 1 `wsh(and_v(v:multi(1,@0,@1),pk(@2)))` "… 1 of {B, C} and E now" (before "1 of B, C and E now"); shape 2 `wsh(and_v(v:pk(@3),or_d(multi(2,@0,@1),pk(@2))))` "… D and (2 of {B, C} or E) now" (before "D and (2 of B, C or E) now"); shape 3 `wsh(and_v(v:pk(@3),andor(pk(@0),older(4320),pk(@1))))` "… D and ((B 4,320 blocks after each deposit confirms) or C)" (before "D and (B 4,320 blocks after each deposit confirms or C)") | O | B1 | b1_address_shape_summary_braces | |
| §7 `address` | L25639-25640 | "parentheses only where the two mix" | eight two-shape cards with J4's hot child, shape 0 J1's template, flags `--hot-cold-seed --lockup-slot --reorder-slot`; `address --shape 1 --slot 1 --compromised` (row 1 switches the hot path `off`), the row-paths line: `wsh(or_d(pk(@2),and_v(v:multi(1,@0,@1),pk(@3))))` "path 1: 1 of {B, D} and E" (before "1 of B, D E"); `…and_v(v:multi(2,@0,@1),older(52560))` "path 1: 2 of {B, D} 328 days after each deposit confirms"; `…and_v(v:pk(@0),or_d(multi(1,@1,@3),older(52560)))` "path 1: B and (1 of {D, E} or 328 days after each deposit confirms)"; `…thresh(2,multi(1,@0,@1),s:pk(@3),sln:older(52560))` "path 1: 2 of {1 of {B, D}, E, (nobody or 328 days after each deposit confirms)}"; `…and_v(v:pk(@3),andor(pk(@0),older(52560),pk(@1)))` "path 1: E and ((B 328 days after each deposit confirms) or D)"; `…and_v(v:pk(@0),pk(@1))` "path 1: B and D" (before "B D"); `…and_v(v:pk(@0),and_v(v:pk(@1),pk(@3)))` "path 1: B and D and E" (before "B D E"; spec PR 89 review r1 M-1); `…thresh(2,pk(@0),a:and_b(pk(@1),s:pk(@3)),a:pk(@4))` (seat map B,D,hot,E,F) "path 1: 2 of {B, (D and E), F}" (before "2 of (B, D E, F)"; spec PR 89 review r2 M-1); each whole stderr the retired text | O | B1 | b1_address_compromised_row_paths_braces | |
````

#### Edit P25: `design/TRACE_mr_v0_1.md` (replace)

Find (exactly once):

````markdown
17 rows: P 3, W 2, O 12 (three O rows from the review r1 I-1 fold, plan §8).
````

Replace with:

````markdown
20 rows: P 3, W 2, O 15 (three O rows from the review r1 I-1 fold, plan §8; three from the review r2 K-2 fold, plan §9).
````

#### Edit P26: `design/TRACE_mr_v0_1.md` (replace)

Find (exactly once):

````markdown
| **B1** | batch 1 build: the shape summary on `address`, the taproot notice and horizon line on every shape of `create`, `address --compromised` on a later shape (items (1), (2), (5)) | **17** | 0 | 3 | 2 | 12 | 0 | 0 | 0 | — | 0 |
````

Replace with:

````markdown
| **B1** | batch 1 build: the shape summary on `address`, the taproot notice and horizon line on every shape of `create`, `address --compromised` on a later shape (items (1), (2), (5)) | **20** | 0 | 3 | 2 | 15 | 0 | 0 | 0 | — | 0 |
````

#### Edit P27: `design/TRACE_mr_v0_1.md` (replace)

Find (exactly once):

````markdown
| **Total** |  | **3051** | 112 | 1248 | 136 | 642 | 226 | 225 | 462 | — | 14 |
````

Replace with:

````markdown
| **Total** |  | **3054** | 112 | 1248 | 136 | 645 | 226 | 225 | 462 | — | 14 |
````

#### Edit Q1: `crates/mr-codec/src/handout.rs` (replace)

Find (exactly once):

````rust
/// One alternative of the counting tree in words: keys by letter, a
/// `multi` as "k of A, B, C", locks after them.
fn count_words(c: &crate::paths::Count, letters: &[u8], tip: Tip) -> String {
    use crate::paths::Count;
    let join = |v: &[Count], sep: &str| {
        v.iter()
            .map(|x| count_words(x, letters, tip))
            .filter(|t| !t.is_empty())
            .collect::<Vec<_>>()
            .join(sep)
    };
    match c {
        Count::Key(k) => seat_letter(letters, *k),
        Count::Multi { k, keys } => format!(
            "{k} of {}",
            keys.iter()
                .map(|x| seat_letter(letters, *x))
                .collect::<Vec<_>>()
                .join(", ")
        ),
        Count::Const(true) => String::new(),
        Count::Const(false) => "nobody".into(),
        Count::Hash => "a hash preimage".into(),
        Count::Lock { lock, .. } => lock_words(lock, tip),
        Count::And(subs) => join(subs, " "),
        Count::Or(subs) => format!("({})", join(subs, " or ")),
        Count::Thresh { k, subs } => format!("{k} of ({})", join(subs, ", ")),
    }
}
````

Replace with:

````rust
/// One alternative of the counting tree in words (spec §7 `address`, the
/// row-paths line's "Its words"; batch 1 build review r2 K-2, set braces):
/// keys by letter; a `multi` or a `thresh` as "k of {A, B, C}"
/// ([`list_words`]); an `and` as its parts other than locks joined by
/// " and ", then its locks ([`and_words`]); an `or` as its parts joined by
/// " or "; each part of an `and`, an `or` or a list through
/// [`count_part`]; locks after them in this line's own words.
fn count_words(c: &crate::paths::Count, letters: &[u8], tip: Tip) -> String {
    use crate::paths::Count;
    let parts = |v: &[&Count], within: Within| -> Vec<String> {
        v.iter()
            .map(|x| count_part(x, letters, tip, within))
            .filter(|t| !t.is_empty())
            .collect()
    };
    match c {
        Count::Key(k) => seat_letter(letters, *k),
        Count::Multi { k, keys } => {
            let keys: Vec<String> = keys.iter().map(|x| seat_letter(letters, *x)).collect();
            list_words(*k, &keys)
        }
        Count::Const(true) => String::new(),
        Count::Const(false) => "nobody".into(),
        Count::Hash => "a hash preimage".into(),
        Count::Lock { lock, .. } => lock_words(lock, tip),
        Count::And(subs) => {
            let (locks, rest): (Vec<&Count>, Vec<&Count>) =
                subs.iter().partition(|x| matches!(x, Count::Lock { .. }));
            and_words(&parts(&rest, Within::And), &parts(&locks, Within::And))
        }
        Count::Or(subs) => parts(&subs.iter().collect::<Vec<_>>(), Within::Or).join(" or "),
        Count::Thresh { k, subs } => {
            list_words(*k, &parts(&subs.iter().collect::<Vec<_>>(), Within::List))
        }
    }
}
````

#### Edit Q2: `crates/mr-codec/src/handout.rs` (replace)

Find (exactly once):

````rust
/// A part of a summary path in words (spec §7 `address`, batch 1). After
/// [`summary_simplify`], a `Const(true)` or a lock that `open` set is
/// reached only as a whole path.
fn summary_words(c: &crate::paths::Count, letters: &[u8]) -> String {
    use crate::paths::Count;
    let words = |v: &[Count]| -> Vec<String> {
        v.iter()
            .map(|x| summary_words(x, letters))
            .filter(|t| !t.is_empty())
            .collect()
    };
    match c {
        Count::Key(k) => seat_letter(letters, *k),
        Count::Multi { k, keys } => format!(
            "{k} of {}",
            keys.iter()
                .map(|x| seat_letter(letters, *x))
                .collect::<Vec<_>>()
                .join(", ")
        ),
        Count::Thresh { k, subs } if subs.iter().all(|x| matches!(x, Count::Key(_))) => {
            format!("{k} of {}", words(subs).join(", "))
        }
        Count::Thresh { k, subs } => format!("{k} of ({})", words(subs).join(", ")),
        Count::Const(true) => String::new(),
        Count::Const(false) => "nobody".to_owned(),
        Count::Hash => "a hash preimage".to_owned(),
        Count::Lock { lock, .. } if lock.origin == LockOrigin::Open => String::new(),
        Count::Lock { lock, .. } => summary_lock(lock),
        Count::And(subs) => {
            let (locks, rest): (Vec<&Count>, Vec<&Count>) =
                subs.iter().partition(|x| matches!(x, Count::Lock { .. }));
            let part = |v: Vec<&Count>| -> Vec<String> {
                v.into_iter()
                    .map(|x| summary_words(x, letters))
                    .filter(|t| !t.is_empty())
                    .collect()
            };
            let (rest, locks) = (part(rest), part(locks));
            match (rest.is_empty(), locks.is_empty()) {
                (_, true) => rest.join(" and "),
                (true, false) => locks.join(" and "),
                (false, false) => format!("{} {}", rest.join(" and "), locks.join(" and ")),
            }
        }
        Count::Or(subs) => {
            let w = words(subs);
            if w.is_empty() {
                String::new()
            } else {
                format!("({})", w.join(" or "))
            }
        }
    }
}
````

Replace with:

````rust
/// A part of a summary path in words (spec §7 `address`, batch 1). After
/// [`summary_simplify`], a `Const(true)` or a lock that `open` set is
/// reached only as a whole path. A `"<k> of"` list is in braces
/// ([`list_words`]); each part of an `and`, an `or` or a list goes through
/// [`summary_part`] (batch 1 build review r2 K-2, set braces).
fn summary_words(c: &crate::paths::Count, letters: &[u8]) -> String {
    use crate::paths::Count;
    let parts = |v: &[&Count], within: Within| -> Vec<String> {
        v.iter()
            .map(|x| summary_part(x, letters, within))
            .filter(|t| !t.is_empty())
            .collect()
    };
    match c {
        Count::Key(k) => seat_letter(letters, *k),
        Count::Multi { k, keys } => {
            let keys: Vec<String> = keys.iter().map(|x| seat_letter(letters, *x)).collect();
            list_words(*k, &keys)
        }
        Count::Thresh { k, subs } => {
            list_words(*k, &parts(&subs.iter().collect::<Vec<_>>(), Within::List))
        }
        Count::Const(true) => String::new(),
        Count::Const(false) => "nobody".to_owned(),
        Count::Hash => "a hash preimage".to_owned(),
        Count::Lock { lock, .. } if lock.origin == LockOrigin::Open => String::new(),
        Count::Lock { lock, .. } => summary_lock(lock),
        Count::And(subs) => {
            let (locks, rest): (Vec<&Count>, Vec<&Count>) =
                subs.iter().partition(|x| matches!(x, Count::Lock { .. }));
            and_words(&parts(&rest, Within::And), &parts(&locks, Within::And))
        }
        Count::Or(subs) => parts(&subs.iter().collect::<Vec<_>>(), Within::Or).join(" or "),
    }
}
````

#### Edit Q3: `crates/mr-codec/src/handout.rs` (insert-before)

Anchor (exactly once):

````rust
/// A lock of a summary path: its value in the member's script, in prose
````

Insert right before the anchor:

````rust
/// Where a part of a path stands (spec §7 `address`, *Lists and groups*):
/// within an `and` form, within an `or` form, or as a member of a
/// `"<k> of"` list.
#[derive(Clone, Copy)]
enum Within {
    And,
    Or,
    List,
}

/// Whether a part is written in parentheses where it stands (spec §7
/// `address`, *Lists and groups*; owner rulings 2026-10-12, set braces): an
/// `or` within an `and`, an `and` (one with locks included) within an `or`,
/// and an `and` or an `or` as a list's member. A `"<k> of"` list is in
/// braces instead, and an `and` within an `and` or an `or` within an `or` reads one
/// way, so neither is; nor is a key, a hash, a `0`, a `1` or a lock.
fn grouped(c: &crate::paths::Count, within: Within) -> bool {
    use crate::paths::Count;
    match c {
        Count::Or(_) => matches!(within, Within::And | Within::List),
        Count::And(_) => matches!(within, Within::Or | Within::List),
        _ => false,
    }
}

/// A part of a summary path in words where it stands: in parentheses when
/// [`grouped`] says so. Words that are empty are left as they are.
fn summary_part(c: &crate::paths::Count, letters: &[u8], within: Within) -> String {
    let w = summary_words(c, letters);
    if grouped(c, within) && !w.is_empty() {
        format!("({w})")
    } else {
        w
    }
}

/// A part of a row-paths path ([`count_words`]) in words where it stands,
/// by the same rule as [`summary_part`].
fn count_part(c: &crate::paths::Count, letters: &[u8], tip: Tip, within: Within) -> String {
    let w = count_words(c, letters, tip);
    if grouped(c, within) && !w.is_empty() {
        format!("({w})")
    } else {
        w
    }
}

/// A `"<k> of"` list in words (spec §7 `address`, *Lists and groups*): its
/// members in braces, joined by ", " alone, `"<k> of {<m>, <m>, …}"`.
fn list_words(k: usize, members: &[String]) -> String {
    format!("{k} of {{{}}}", members.join(", "))
}

/// An `and` form in words: its parts other than locks joined by " and ",
/// then, after a space, its locks joined by " and " (spec §7 `address`,
/// *A path in words*).
fn and_words(rest: &[String], locks: &[String]) -> String {
    match (rest.is_empty(), locks.is_empty()) {
        (_, true) => rest.join(" and "),
        (true, false) => locks.join(" and "),
        (false, false) => format!("{} {}", rest.join(" and "), locks.join(" and ")),
    }
}

````

#### Edit Q4: `crates/mr-codec/src/handout.rs` (replace)

Find (exactly once):

````rust
/// leaves these paths: \<path 1: A alone; path 2: 2 of B, C, H after
````

Replace with:

````rust
/// leaves these paths: \<path 1: A alone; path 2: 2 of {B, C, H} after
````

#### Edit U1: `design/FOLLOWUPS.md` (replace)

Find (exactly once):

````markdown
  - **(1)** mr-codec `handout.rs`: every "<k> of" list in braces (`list_words`); each part of an `and`, an `or` or a list through `summary_part` and `count_part` (parentheses where the two mix and around an `and` or `or` member, `grouped`); `count_words`'s `and` joined as the summary's (`and_words`); with the rows `b1_summary_lists_braced` (mr-codec), `b1_address_shape_summary_braces` and `b1_address_compromised_row_paths_braces` (mr-cli), row 14 of `b1_summary_open_part_simplified`, and seven existing B1 rows' outputs rewritten: `owed-to-build`.
````

Replace with:

````markdown
  - **(1)** mr-codec `handout.rs`: every "<k> of" list in braces (`list_words`); each part of an `and`, an `or` or a list through `summary_part` and `count_part` (parentheses where the two mix and around an `and` or `or` member, `grouped`); `count_words`'s `and` joined as the summary's (`and_words`); with the rows `b1_summary_lists_braced` (mr-codec), `b1_address_shape_summary_braces` and `b1_address_compromised_row_paths_braces` (mr-cli), row 14 of `b1_summary_open_part_simplified`, and seven existing B1 rows' outputs rewritten: `resolved <GREEN>` (RED `<RED>`; was `owed-to-build`).
````

#### Edit U2: `design/TRACE_mr_v0_1.md` (insert-after)

Anchor (exactly once):

````markdown
**Batch 1 build, review r1 I-1 fold** (spec §7 `address`, "Each path is simplified first"; plan `design/PLAN_build_batch-1.md` §8; RED `3744f231`, GREEN `b025acbf`) adds 3 rows (O +3; 1 library, 2 CLI) to phase row B1 (14 to 17): the Total 3,048 to **3,051** (O 639 to 642). It retires no row. The columns sum to the Total: 3,051 = D 112 + P 1,248 + W 136 + O 642 + F 226 + V 225 + A 462.
````

Insert right after the anchor:

````markdown
**Batch 1 build, review r2 K-2 fold** (spec §7 `address`, *Lists and groups*, set braces; plan `design/PLAN_build_batch-1.md` §9; RED `<RED>`, GREEN `<GREEN>`) adds 3 rows (O +3; 1 library, 2 CLI) to phase row B1 (17 to 20): the Total 3,051 to **3,054** (O 642 to 645). It retires no row; it rewrites the outputs of six B1 rows (and the quote of `b1_address_shape_summary_open_thresh`, which spec PR 89 stranded). The columns sum to the Total: 3,054 = D 112 + P 1,248 + W 136 + O 645 + F 226 + V 225 + A 462.
````

#### Edit U3: `design/SPEC_ERRATA_mr_v0_1.md` (append)

````markdown

### Batch 1 build: review r2 K-2 (lists in braces; the summary has one reading)

Whole-diff review r2 of the batch 1 build
(`design/agent-reports/whole-diff-mr-batch-1-r2.md`, Known item K-2,
first filed as review r1 M-3 of spec PR 88; raised to Important by the
owner, 2026-10-12) measured that the shape summary wrote a "<k> of"
within an `and` or an `or` without a boundary, so a line read two ways,
one of them weaker than the script: "1 of B, C and E now" (read "1 of
B, C, E", B alone) where E and one of B, C are needed. The owner ruled
set braces (2026-10-12), in place of spec PR 89's first parentheses
rule: every list is "<k> of {…}", its members joined by ", " alone, and
parentheses stand where an `and` and an `or` mix and around an `and` or
`or` member; the
`--compromised` row-paths line follows the same rule, its `and` now
joined by " and " ("1 of B, D E" and "B D" before). The spec's ruling
(§7 `address`, *Lists and groups* and the row-paths line's "Its words";
§4 status entry "Batch 1 build review r2 K-2"; spec PR 89) is built by
plan `design/PLAN_build_batch-1.md` §9: RED `<RED>`, GREEN `<GREEN>`;
mr-codec `handout.rs` `list_words`, `and_words`, `grouped`,
`summary_part`, `count_part`, with `summary_words` and `count_words`
rewritten; rows `b1_summary_lists_braced`,
`b1_address_shape_summary_braces` and
`b1_address_compromised_row_paths_braces` (TRACE B1, 17 to 20 rows),
row 14 of `b1_summary_open_part_simplified` (spec PR 88 review r1 M-1),
and the rewritten outputs of six earlier B1 rows. The spec gives every
text; the build adds none. Review r2 M-1's literal `1` stays open: the
row-paths line now reads "2 of {B, D, (nobody)}" there.
````

#### Edit V1: `docs/manual/src/40-cli-reference/45-mr.md` (replace)

Find (exactly once):

````markdown
On such a card every run that prints an address prints, just before the address line, the
shape summary of the member, for example ``shape 2 (id 3f2a9c01) spending paths at (0, 0): 3
of B, C, E, D, F now; H 65,535 blocks after each deposit confirms; G after height
1,260,000``: each spending path's keys by seat letter (``2 of B, C, E`` for a threshold,
``A and B`` for both), then its locks with this member's own values (``after height <h>``,
``after time <t> (<date>)``, ``<n> blocks after each deposit confirms``, ``<n> seconds after
each deposit confirms``), and ``now`` for a path with no lock. A part that needs nothing (a
``1``, or a lock that `open` set) counts as met before the path is put into words, so the line
never names more than the script needs: ``B now`` where the script needs B and either D or the
opened lock, and ``1 of B, D now`` where it needs 2 of B, D and the opened lock. It describes
that member alone and compares no shapes; a one-shape card and a refused run print none.
````

Replace with:

````markdown
On such a card every run that prints an address prints, just before the address line, the
shape summary of the member, for example ``shape 2 (id 3f2a9c01) spending paths at (0, 0): 3
of {B, C, E, D, F} now; H 65,535 blocks after each deposit confirms; G after height
1,260,000``: each spending path's keys by seat letter (``2 of {B, C, E}`` for a threshold, its
members in braces, ``A and B`` for both, ``A or B`` for either), then its locks with this
member's own values (``after height <h>``, ``after time <t> (<date>)``, ``<n> blocks after each
deposit confirms``, ``<n> seconds after each deposit confirms``), and ``now`` for a path with no
lock. Inside braces only commas separate the members, and a member with its own ``and`` or
``or`` is in parentheses (``2 of {A, (B and C), D}``), so ``and`` and ``or`` always join
conditions; parentheses also mark where the two mix: ``1 of {B, C} and E now`` needs E and one
of B, C, and ``D and (2 of {B, C} or E) now`` needs D and also one of these: both B and C, or
E. A part that needs nothing (a ``1``, or a lock that `open` set) counts as met before the
path is put into words, so the line never names more than the script needs: ``B now`` where the
script needs B and either D or the opened lock, and ``1 of {B, D} now`` where it needs two of
the three: B, D and the opened lock. It describes that member alone and compares no shapes; a
one-shape card and a refused run print none.
````

#### Edit W1: `design/FOLLOWUPS.md` (replace)

Find (exactly once):

````markdown
  - **(2)** the toolkit manual's `mr address` summary paragraph in lockstep, with review r2 K-4's wording (bg002h/mnemonic-toolkit, the batch 1 manual PR): `owed-to-build`.
- **Why deferred:** spec text first; the code fold on `build/batch-1` follows (plan §9), then the build's review r3.
- **Owning phase:** the batch 1 build, its review r2 K-2 fold (plan §9).
- **Status:** `open`
````

Replace with:

````markdown
  - **(2)** the toolkit manual's `mr address` summary paragraph in lockstep, with review r2 K-4's wording (bg002h/mnemonic-toolkit, the batch 1 manual PR): `resolved` (toolkit PR <TKPR>, commit `<TKSHA>`; was `owed-to-build`).
- **Why deferred:** spec text first; the code fold on `build/batch-1` follows (plan §9), then the build's review r3.
- **Owning phase:** the batch 1 build, its review r2 K-2 fold (plan §9).
- **Status:** `resolved` (items (1) and (2) built; the build's review r3 follows)
````

### 9.6 Stop and ask

As §6, and also when:

- step J0's merge of `origin/master` conflicts, or its markers, base
  count or quote-check miss differ from §9.4;
- step J0a's `cargo doc` does not exit 0, or prints any `warning` or
  `error` line;
- a RED row passes, or a RED line differs from §9.4's list (an id, a
  letter, a row number);
- any B1 row other than the ten of `$ROWS_K2` fails after step P, or any
  B1 row fails after step Q;
- the toolkit branch has moved past `0e458541` and edit V1 does not
  apply;
- any change seems needed outside §9.5's blocks, review r2 M-1 (the
  literal `1` in the row-paths line) included.

### 9.7 Gate coverage

Run by this section's author on 2026-10-12, after the owner's set-braces
ruling and answers, in a scratch worktree off `/tmp`
(`/scratch/code/shibboleth/mr-spec-batch-1-k2-gate`, removed after):
`build/batch-1` (`fada29c5`) with this section's spec PR branch merged in
(as step J0 does), toolchain 1.85.0 (`clippy 0.1.85 (4d91de4e48
2025-02-17)`); the toolkit edit on a scratch worktree of
`build/mr-batch-1-manual` at `0e458541`
(`/scratch/code/shibboleth/mt-k2-manual-gate`, removed after):

- **Every edit block applied by the script, as §9.4 runs them** (the
  `sh` blocks of steps J0 to J4 run in order, leaving out the
  worktree-state, fetch, commit message and push lines, with stand-in
  commits for RED and GREEN and `--subst TKSHA=cccccccc`): the merge of
  the spec branch auto-merges `design/FOLLOWUPS.md` with no conflict;
  step J0's markers `1`, `1`, `1`, `0`; the five `--check` runs as §9.4
  says (P 27, Q 4, U 3, W 1, V 1); the quote check's one expected miss,
  exactly as §9.4 prints it; step P `applied 27 edit(s) of step P to 3
  file(s)`; Q `applied 4 edit(s) … to 1 file(s)`; U `applied 3 edit(s) …
  to 3 file(s)`; W `applied 1 edit(s)`; V (on the toolkit scratch
  worktree) `applied 1 edit(s)`.
- **Compiled and run:** base `3735 tests run: 3735 passed, 31 skipped`;
  RED `exit 100`, `10 tests run: 0 passed, 10 failed`, its 36 lines
  exactly as §9.4 lists them (checked by `diff` against the list, leading
  spaces stripped); `cargo fmt --check` clean after P and after Q; GREEN
  `20 tests run: 20 passed`; after U: nextest `3738 tests run: 3738
  passed, 31 skipped`, `cargo test --doc` ok, clippy `-D warnings` clean,
  vendor freshness OK, the quote check, its tests and
  `scripts/test_plan_edits.py` exit 0, the rows by name `20 tests run: 20
  passed` (TRACE `20`), Core regtest (v31.1, the nix path) `31 tests run:
  31 passed, 0 skipped`.
- **Mutants (§9.3 (3)), on the GREEN code, each restored after:**
  `count_words`'s `and` parts as `Within::Or`: the row-paths row fails,
  its seventh line `path 1: B and (D and E)`; `summary_simplify`'s `0 =>
  Count::Const(true)` as `0 => Count::And(rest)`:
  `b1_summary_open_part_simplified` fails with `row 14: got "A and (B)
  now", want "A now"`; `grouped` without its `Within::List` arms (the
  compound-member parentheses dropped): `b1_summary_lists_braced` (rows
  10, 14, 15, 17), `b1_address_shape_summary_open_thresh` (`2 of {B, D,
  nobody or 52,560 …}`) and the row-paths row (`2 of {1 of {B, D}, E,
  nobody or 328 days …}`) fail. All pass on the real code.
- **TRACE quote check:** on this branch alone `3656 rows … 3035 quote
  spec text … 0 new, 189 allowlisted; 0 stale` (spec PR 89 strands no
  row of master's TRACE, so it adds no allowlist entry); merged into
  `build/batch-1`, `1 new` at step J0 (the one row above); after P, U and
  W `3676 rows … 3055 quote spec text … 0 new, 189 allowlisted; 0 stale`.
- **Toolkit:** after V1 the chapter scan exits 0; markdownlint
  (`0 error(s)`), cspell (`0` issues) and lychee `--offline` exit 0 on
  `45-mr.md`. The toolkit's full `tests/lint.sh` (flag coverage with the
  `md`, `mk`, `ms` binaries) is not run: V1 changes prose only, no flag.
- **Measured, not computed by hand:** every "Before" and "After" of §9.2
  (the RED and GREEN runs above); the three CLI labels; review r2 M-1's
  row-paths line after GREEN, `path 1: 2 of {B, D, (nobody)}` (a probe
  test, not kept).
- **Re-run on 2026-10-13, after review r2 M-1's fold and the rustdoc ruling.**
  The scratch worktree was `/scratch/code/shibboleth/mr-spec-batch-1-k2-docgate`
  (removed after), on the same base, with the `sh` blocks of steps J0 to J3
  and step W run in order, using stand-in commits.
  - Step J0's six `--check` runs: D 2, P 27, Q 4, U 3, W 1, V 1.
  - CI's `cargo doc` on the merge before step D exits 101 with seven
    errors: six unclosed HTML tags in `shape_summary_line`'s doc, and the
    private link in `shape_summary_paths`'s doc. After D it exits 0, with
    no `warning` or `error` line.
  - RED's 36 lines are exactly as §9.4 lists them, with eight row-paths
    entries.
  - After U: nextest `3738 tests run: 3738 passed, 31 skipped`; the rows
    by name `20 tests run: 20 passed`.
  - The doc tests, fmt, clippy `-D warnings`, `cargo doc`, vendor
    freshness, the quote check and its tests, and `test_plan_edits.py` all
    exit 0. Core regtest: `31 tests run: 31 passed, 0 skipped`.
  - Review r2 M-1's mutant (`count_words`'s `Thresh` parts as
    `Within::And`) fails the row-paths row, and only on its eighth line:
    `path 1: 2 of {B, D and E, F}`.
- **Not covered by this gate:** the real merge of master into
  `build/batch-1` after spec PR 89 merges (step J0 re-checks every block
  against it); the real commits, pushes and the toolkit PR; and the prose
  of §9 against its blocks beyond the runs above.

