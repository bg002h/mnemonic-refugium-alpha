# J1 build plan: architect answers to J1-PLAN-OPEN Q1 to Q14 (Fable)

Worktree `/scratch/code/shibboleth/mr-plan-fold-j1`, head `e66ab6f1`
(plan `design/PLAN_build_fold-j1.md`, spec, TRACE and FOLLOWUPS as there;
code `crates/mr-codec`, `crates/mr-cli` at that head; `target/debug/mr`
reports `mr 0.1.0-dev (e66ab6f1)`). Nothing was edited or committed; the
one probe program written for the machine checks was deleted
(`git status` clean).

Conventions below. "Plan Lnnnn" is a line of the plan at this head. New
plan-edit blocks follow `scripts/plan-edits.py`'s grammar (heading
`#### Edit <ID>: \`<path>\` (<op>)`, four-backtick fences); every TRACE
FIND string below was checked to occur exactly once in TRACE (`grep -cF`
= 1 for each). New R edits take the free ids R10, R11, R37 to R40 and R45
to R54 (existing R ids: R1 to R9, R21 to R25, R31 to R36, R41 to R44); step
1.3's expected line "applied 24 edit(s) of step R" (plan L1056) becomes
"applied 40 edit(s) of step R". Four new rows are added (Q4, Q5, Q6, Q8);
the count consequences are collected at the end (§ "Row counts").

---

### Q1 — an addendum's parent hot seat

**Decision:** recommend **A** (the hot seat is an unused parent seat like
any other); the owner's call. Option B is viable and its text is below.
Option C is not offered: it contradicts the frozen spec's "gives it,
whether or not an input fills it" and needs a spec change.

**Why.** (1) Chain-wide check 4 guarantees no addendum shape uses the hot
seat, so the key there reaches no address, policy or seat check of the
addendum: the X-2 ruling ("needs no key") already covers it and A adds no
mechanism. (2) Under A the addendum's per-seat report is the same whether
or not the base card is given; under B the same addendum reads
differently with and without `--card <base>`, because B makes an
addendum's seating read another card's bundle entry (new code in step X's
`SeatingCard`), for a purely cosmetic gain (a kit holding the hot parent
sees "confirmed" at a seat that needs nothing). (3) Under A a kit that
holds the hot child's own ms1 plate can still confirm the seat, exactly as
on the base card (§5c: a `hot` kit fills the hot seat with the child's
ms1). (4) AT4's `"HOT_RECORD"` clause never prints on an addendum under
any option (no addendum shape uses the hot seat), so AT4 is not at stake.

**In plain words for the owner.** A: "on an addendum, the hot seat is just
a parent seat no shape uses; nobody needs to prove anything about it to
use the addendum; the hot parent's seed words do not fill it there." B:
"when you also give the base card, the hot parent's words fill the
addendum's hot seat and confirm it, as they do on the base card; without
the base card, as A." Neither option changes what any addendum shape
spends; the difference is one report line and one code path.

**Exact text (option A).**

Plan L266, replace the marker line:

```text
<!-- J1-PLAN-OPEN Q1 ANSWERED: A -->
```

Plan L332-L334, replace "The build's RED commit waits for the answer only
for this one row (step 1 adds it when Brian has answered; until then step
1 stops at its check `q1-answered`, §5)." with:

```text
Step 0's count of answered questions (14, §5 step 0) gates the build; step
1.3 applies this row's edit as letter `U` (§8.5), the option A row.
```

(The plan names a step-1 check `q1-answered` that does not exist; step 0's
`grep -c 'J1-PLAN-OPEN Q[0-9]* ANSWERED'` is the real gate.)

Plan L1054-L1055, replace "`$Q1` is the letter of Brian's answer to Q1
(§3.2): `U` for option A, `Y` for B, `Z` for C." with:

```text
`$Q1` is `U` (Q1 = A, §3.2; `Y` and `Z` are kept in §8.5 as the record of
the options not taken).
```

FOLLOWUPS, entry `mr-fold-j1-addendum-hot-parent-seat` (L3293 on): insert
before its `- **Owning phase:**` line, and replace its `- **Status:**
\`open\`` line:

```text
- **Disposition:** owner ruling 2026-10-14 (J1 build plan `design/PLAN_build_fold-j1.md` §3.2 Q1 = A): an addendum's parent hot seat is an unused parent seat like any other (§5d *Its unused parent seats*, *Its unused parent seats need no key* apply to it unchanged): nothing requires a key there; a seed fills it only by its letter (the hot child's own ms1 plate), confirmed by the fingerprint the base card declares for it when that card is given; the hot parent's words do not fill it on an addendum (no bundle entry there); a plate or record fills it by path as on any card; AT4's `"HOT_RECORD"` clause never prints on an addendum (no addendum shape uses the hot seat, chain-wide check 4). Row `fj1_add_hot_parent_seat_unused` (plan §8.5 edit U1) on fixture AH with HN given.
- **Status:** `resolved` (owner ruling 2026-10-14, J1 plan Q1 = A; the row is the J1 build's)
```

(The Status wording deliberately does not match step 0's grep
`^- \*\*Status:\*\* \`resolved\` (branch \`plan/fold-j1\``, whose expected
count stays `1`.)

**Exact text (option B, if the owner prefers it).** Marker `<!--
J1-PLAN-OPEN Q1 ANSWERED: B -->`; `$Q1` is `Y`; the FOLLOWUPS disposition
reads "the hot parent fills an addendum's parent hot seat through the
given live base card's hot entry (the chain's bundle list is the live base
card's, §5d *An addendum's bundle list and hot flags*); without that card,
as an unused parent seat"; and step X gains, under X1 (plan L4961):

```text
X1.4 (Q1 = B). `SeatingCard` gains `pub hot_entry: Option<(u8, u8,
ChildLength, u32)>` (the hot seat, the parent letter, the child's length
and index) set, when the positional card is an addendum, from the first
card given in run order that is a live base card of its chain and carries
a hot entry (`Chain::live_bases_of`); `None` otherwise. Seating fills the
hot seat from a given seed of the parent's letter through that entry
exactly as `seating.rs` fills a base card's hot seat from its own entry
(the same function, the entry passed in), and confirms it by the
fingerprint the base card declares for it (*Its unused parent seats*).
With `hot_entry` `None`, as option A.
```

**Machine checks run.** `grep -n "q1-answered"` on the plan: one hit
(L334), no step defines it. `grep -c 'J1-PLAN-OPEN Q[0-9]* ANSWERED'`:
step 0 expects 14. FOLLOWUPS entry read at L3293-L3302. Spec passages read:
§5d L20404-L20470 (the two bullets), L20506-L20516 (no bundle list on an
addendum), L21061-L21097 (check 4), L21300-L21335 (AT4's clause rule). Not
run: the row itself (step X is unbuilt).

**Confidence:** high (that A is the literal reading and adds no
mechanism); the choice is the owner's.

---

### Q2 — the plan's granularity

**Decision:** **A**, as written.

**Why.** B (15,000 lines of Rust written without a compiler loop) is
unreviewable in one round and would re-earn the build gate at every fold;
C triples the rounds for no coverage the rows do not already give. The
rows pin every observable behaviour; a step where A leaves a decision to
the implementer is a plan fold, not a reason for B (the answers below to
Q4 to Q8 are exactly such folds).

**Exact text.** Plan L338: `<!-- J1-PLAN-OPEN Q2 ANSWERED: A -->`. Plan
L32-L33, replace "(§3 decision D2; open question Q2 asks Brian to confirm
that granularity)" with "(§3 decision D2, confirmed by Q2 = A)".

**Machine checks run.** None needed (a process choice).

**Confidence:** high.

---

### Q3 — "N made with `--horizon 20`" is refused today

**Decision:** **A**, with the fixture named **NE**, not NH: the plan's
K-C2 (L5734) and row `fj1_kit_helper_at53_runs` (L5635) already use NH for
"N's command plus `--role hal=helper`". NE = N's command with block 0
given an epoch axis, plus `--horizon 20` and `--bundle-account B:84:0`
(one fixture serves both rows).

**Why.** Both rows test real spec rules (an addendum repeats the parent's
horizon; a room successor takes the predecessor's horizon and bundle list,
`--horizon` replacing it) that B would leave untested. The author's
measurement holds: `--horizon` needs an epoch axis (`create.rs:2261-2265`
at this head, text "`--horizon`: this card has no epoch axis, so no e_hi
to move (§3)"); N's blocks have none. Giving block 0 `epochs`,
`delta-blocks 52560`, `anchor-height 1000000` (the `--shapes` grammar,
`crates/mr-cli/src/create/shapes.rs:13-14, 143-146`) makes `--horizon 20`
and `--bundle-account B:84:0` succeed (measured below). The room successor
R of NE gets its shapes from NE's blocks, so its `--horizon 25` is accepted
too (S-3 step 4: a room successor's `--horizon` replaces the predecessor's).

**Exact text.**

Plan L405 marker: `<!-- J1-PLAN-OPEN Q3 ANSWERED: A (fixture NE) -->`.

New edit, placed in §8.3 right after edit R9 (plan L11919-L11930):

````text
#### Edit R10: `crates/mr-cli/tests/fj1_common/mod.rs` (append)

````rust

/// N's blocks with block 0 given an epoch axis (`epochs`, `delta-blocks
/// 52560`, `anchor-height 1000000`): `--horizon` needs an epoch axis
/// (`create.rs:2261-2265`), which N's blocks lack (J1 plan Q3 = A).
pub const NE_BLOCKS: [&str; 2] = [
    "template wsh(multi(2,@0,@1,@2))\nslots none\nepochs\ndelta-blocks 52560\nanchor-height 1000000",
    "wsh(or_d(pk(@0),and_v(v:pk(@1),older(52560))))",
];

/// NE's command's arguments: N's with `NE_BLOCKS`, `--horizon 20` and
/// `--bundle-account B:84:0`, `extra` appended.
pub fn ne_args(extra: &[&str]) -> Vec<String> {
    let mut a = s(&["--shapes", &shapes(&NE_BLOCKS), "--seat-map", "B,C,F", "--keys"]);
    a.extend([key('B', 0, 0), key('C', 1, 0), key('F', 2, 0)]);
    a.extend(roles(&N_ROLES));
    a.extend(s(&["--hot-cold-seed", "--horizon", "20", "--bundle-account", "B:84:0"]));
    a.extend(s(extra));
    a
}

/// Fixture NE (N with an epoch axis, horizon 20 and one bundle account;
/// rows `fj1_add_horizon_and_s_total`, `fj1_succ_room_takes_fields`).
pub fn ne() -> Made {
    create(&ne_args(&[]))
}
````
````

(`shapes()` keeps a block that starts with `template ` and holds its own
`slots ` line as written, plan L11005-L11024, so block 0's five lines go
in verbatim.)

New TRACE edits (§8.3, after R36):

````text
#### Edit R37: `design/TRACE_mr_v0_1.md` (replace)

(RED, TRACE; Q3 = A)

````
N made with `--horizon 20`, then A's command: A's horizon 20
````

````
NE (`fj1_common::ne()`: N's command with block 0 given `epochs`, `delta-blocks 52560` and `anchor-height 1000000`, `--horizon 20` and `--bundle-account B:84:0`; N's blocks have no epoch axis, which `--horizon` needs), then A's command with `--addendum-to NE` in place of `--addendum-to N`: that addendum's horizon 20
````

#### Edit R38: `design/TRACE_mr_v0_1.md` (replace)

(RED, TRACE; Q3 = A)

````
N made with `--horizon 20` and `--bundle-account B:84:0`; its room successor (R's command): horizon 20 and the same bundle entry; with `--horizon 25`: 25
````

````
NE (`fj1_common::ne()`, above); its room successor (R's command with `--supersedes NE` and `--shapes` a file of NE's blocks): horizon 20 and the same bundle entry; with `--horizon 25`: 25
````
````

Plan L3580, replace the row-table line with:

```text
| fj1_add_horizon_and_s_total | fj1_add.rs | Q3 = A: the horizon half on NE (`fj1_common::ne()`) and `fj1_common::a_args(&ne, &[])`; the codec read of A's header and the two conflict runs as written | NE |
```

Plan L3620, replace with:

```text
| fj1_succ_room_takes_fields | fj1_succ.rs | Q3 = A: NE and `fj1_common::r_args(&ne, &[])` with `--shapes` `shapes(&NE_BLOCKS)` in place of `shapes(&N_BLOCKS)` (the implementer adds `pub fn r_args_on(n: &Made, blocks: &[&str], extra: &[&str])` to `fj1_common`, `r_args` calling it with `N_BLOCKS`); `--horizon 25` appended for the last run | NE |
```

**Machine checks run** (probe program against `target/debug/mr` at
`e66ab6f1`, seeds and records derived as `root_fixtures::own_seed` /
`record` derive them, tip `--height 1000000 --time 1900000000`, network
testnet): N's command plus `--horizon 20` → exit 1, stderr exactly "mr:
`--horizon`: this card has no epoch axis, so no e_hi to move (§3)"; NE's
command (block 0 with the three axis lines, `--horizon 20
--bundle-account B:84:0`, `--hot-cold-seed`) → exit 0, the re-mint note
printing "`--horizon 20`" and "the bundle (1 entry: `--bundle-account`)";
plain N → exit 0, set id `90ecb16b70a1bf19`, digest `f79525197a3787c2`
(matches the plan's measured values). `grep -n "NH" plan`: K-C2 and
L5635 use NH for the helper fixture (the clash). Both TRACE FIND strings
occur once.

**Confidence:** high.

---

### Q4 — a later card's kit-note re-mint line

**Decision:** **A**, made exact: the note on a chain run names the chain
flags and the new seats' letters, drops the `--seat-map` item (a clap
conflict on a chain run), prints `--room` as given, and reads the horizon
clause in a later-card form.

**Why.** Today's note (`kits.rs::remint_note`, L3664-L3885;
`create::remint_inputs`, `create.rs:4325-4445`) is built from
`CreateArgs` only. On a chain run it would print `--seat-map B,C,F,G`
(`seat_map` is `Some(letters joined)` when `--seat-map` is absent,
`create.rs:4404-4411`; `--seat-map` is a conflict of `--addendum-to` and
`--supersedes`, edit A1), omit `--room 16` on a room successor
(`a.room.filter(not default)`), say "(no `--horizon`: 10 years, the
default)" for an addendum whose parent has horizon 20, and name none of
`--addendum-to`/`--supersedes`/`--card`/`--replace`/`--no-other-addenda`.
A holder following it re-mints a first card, or meets a usage error, and
"the same inputs give the same card" is false of it. B hides the inputs
the holder does need (which seat letters, which cards); C leaves a wrong
instruction in every kit of every later card. The note is prose, so A
costs one struct field group and four edits of `remint_note`.

**Exact text.**

Plan L408 marker: `<!-- J1-PLAN-OPEN Q4 ANSWERED: A -->`.

Step K, a new item after **K.4** (plan: insert before `**K.5 order of
work**`):

````text
**K.6 The re-mint note on a chain run** (Q4 = A; prose; `kits.rs`
`remint_note` L3664-L3885, `create.rs` `remint_inputs` L4325-L4445 and its
call L3404-L3411).

`RemintInputs` (`kits.rs` L800) gains three fields, `Default` as today:

```rust
    /// On a chain run (`create --addendum-to` or `--supersedes`), the
    /// chain flags the note names, each item as the note prints it, in
    /// this order: the `--addendum-to` or `--supersedes` card, each
    /// `--card`, `--no-other-addenda`, each `--replace` (J1 plan Q4);
    /// empty on a first card or `upgrade`.
    pub chain: Vec<String>,
    /// On a chain run, (card seat, letter) of every seat whose letter the
    /// run read from `--word1 @<i>=` or a seed: an addendum's new seats, a
    /// carry-over successor's `--replace` seats, a room successor's added
    /// seats; never the hot seat when the run derives its child.
    pub chain_letters: Vec<(u8, u8)>,
    /// A chain run: the horizon clause takes its later-card form.
    pub later: bool,
```

`remint_inputs` gains the parameter `chain: Option<&chainrun::ChainRun>`
(the call at L3404 passes `chain.as_ref()`) and, with `Some(ch)`, sets:
`later: true`; `seat_map: None`; `room: a.room` (not filtered: a room
successor's `--room 16` is an input); `chain`: first
"`--addendum-to CARD`, CARD the card with digest <d0> (in this kit)" or
"`--supersedes CARD`, CARD the card with digest <d0> (in this kit)" (`d0` =
`ch.cards[0].card.digest().to_hex()`), then for each `ch.cards[k]`, k ≥ 1,
"`--card CARD`, CARD the card with digest <dk> (in this kit)", then
"`--no-other-addenda`" when `a.no_other_addenda`, then for each `--replace`
value as given, in order, "`--replace @<i>`"; `chain_letters`: for each
card seat `i` in `0..m`, ascending, with `ch.kept_letters[i].is_none()` or
`i` in `--replace`, and not the hot seat when the run derives it (section
H's `Dropped` is not derived; `NewChild` and `SameChild` are), the pair
`(i, letters.letters[i])`. With `None`, every field as today (first cards
and `upgrade` are unchanged: rows `fj1_first_card_outputs_gain_only_j1_lines`).

`remint_note` changes, in this order:
1. Right after the `if shapes { have.push(…) }` block (L3679-L3681):
   `have.extend(inputs.chain.iter().cloned());`.
2. Replace the block `if let Some(m) = &inputs.seat_map { … }` (L3761-L3763)
   with it, followed by:
   ```rust
    // A later card's letters (J1 plan Q4): `--seat-map` is not taken on a
    // chain run; each new or replaced seat's letter is given by `--word1`.
    for (i, l) in &inputs.chain_letters {
        let (first, last) = crate::seeds::block_bounds(*l);
        have.push(format!(
            "`--word1 @{i}=WORD1`, WORD1 the seed's word 1 where the seed is given, else any BIP-39 English word of letter {}'s block (words {first} … {last})",
            letter_char(*l)
        ));
    }
   ```
3. `remint_horizon(horizon: Option<u32>)` (L897) becomes
   `remint_horizon(horizon: Option<u32>, later: bool)`: `Some(n)` as today;
   `None` and `later` → "(no `--horizon`: an addendum or a carry-over
   successor repeats the card it names; a room successor keeps it unless
   given `--horizon N`)"; `None` and not `later` as today.
   `remint_create_keys` (L930) gains `later: bool` and passes it; its two
   callers (L3877, and `remint_upgrade_keys` is unchanged) pass
   `inputs.later`.
4. Nothing else: the roles, consent flags, tip, release, hot items and
   the sibling item print as today (a chain run's `--sibling` cards are
   the sibling answer, spec §5d *What "…" stands for*).

Row `fj1_kit_remint_note_later_card` (`fj1_kits.rs`, home K, Kind O):
alice's kit notes of A: the re-mint note contains "`--addendum-to CARD`,
CARD the card with digest <dN> (in this kit)", "`--no-other-addenda`",
"`--word1 @3=WORD1`, WORD1 the seed's word 1 where the seed is given, else
any BIP-39 English word of letter G's block (words <first> … <last>)" with
<first> and <last> from `mr_codec::seeds::block_bounds(6)`, "(no
`--horizon`: an addendum or a carry-over successor repeats the card it
names; a room successor keeps it unless given `--horizon N`)", and no
"`--seat-map`" and no "10 years, the default"; alice's notes of S:
"`--supersedes CARD`, CARD the card with digest <dN> (in this kit)",
"`--replace @2`", "`--word1 @2=WORD1`" and no "`--seat-map`"; alice's notes
of R: "`--room 16`", "`--supersedes CARD`, CARD the card with digest <dN>
(in this kit)" and no "`--word1`" (a room successor of N adds no seat);
N's notes: unchanged from HEAD (pinned by
`fj1_first_card_outputs_gain_only_j1_lines`).
````

New TRACE edit:

````text
#### Edit R54: `design/TRACE_mr_v0_1.md` (insert-after)

````text
| O | FJ1 | fj1_kit_helper_at53_runs | |
````

````text
| §7 | L27660 | "the same inputs give the same card" | (J1 plan Q4 = A) the re-mint note of a later card names the chain run's inputs: alice's kit notes of A hold "`--addendum-to CARD`, CARD the card with digest <dN> (in this kit)", "`--no-other-addenda`", "`--word1 @3=WORD1`, WORD1 the seed's word 1 where the seed is given, else any BIP-39 English word of letter G's block (words <first> … <last>)" (<first>, <last> letter G's block bounds), "(no `--horizon`: an addendum or a carry-over successor repeats the card it names; a room successor keeps it unless given `--horizon N`)", and no "`--seat-map`" and no "10 years, the default"; alice's notes of S hold "`--supersedes CARD`, CARD the card with digest <dN> (in this kit)", "`--replace @2`" and "`--word1 @2=WORD1`"; alice's notes of R hold "`--room 16`" and no "`--word1`"; N's notes unchanged from HEAD | O | FJ1 | fj1_kit_remint_note_later_card | |
````
````

§4.3: insert `| \`fj1_kit_remint_note_later_card\` | \`fj1_kits.rs\` | K |`
after plan L837. Step K's row table (plan L5633 on): add the row's line as
K.6 states it.

**Machine checks run.** `remint_note`, `RemintInputs`, `remint_horizon`,
`remint_create_keys` read at the lines cited; `remint_inputs`'s `seat_map`
and `room` expressions read at `create.rs:4404-4411, 4441`; the probe's
NE run printed the note's items in this order: shapes file, roles, heir
modes, seat map, bundle, tip, consents, sibling (the quoted strings
above are copied from that output). Spec §7 kit notes L27640-L27700 and
*Re-mint lines on a shapes or root-mode card* L27898-L27925 read: the spec
says nothing about a chain run's note. `block_bounds` exists
(`chain_text::at16_list` uses it, plan L12259). The quote "the same
inputs give the same card" occurs in the spec (grep -c = 1).

**Confidence:** medium-high (the design is small and literal; the exact
item wording is new printed text and goes to
`mr-fold-j1-wordings-fable-review` like every J1 help line).

---

### Q5 — a `--keys` value at an addendum's unused parent seat

**Decision:** **B** (refuse, usage, exit 2), against the author's A.

**Why.** The spec's own words decide it: `create --addendum-to` "takes
keys only for the seats its shapes use" (§5d L20401, and *Keys on a chain
run* L20701). A key the run does not take is an input it does not take,
like `--replace` of a seat no card has (`replace_no_seat`, usage) or
`--no-other-addenda` with an addendum given (usage). B is one text and
one row; A needs the path and fingerprint checks of a kept seat
(S-3 step 3, AT89's wording, written for successors) run on an entry that
is otherwise `None`, and silently accepts an input the holder may have
meant for another seat. B fails closed with a one-line remedy.

**Exact text.**

Plan L411 marker: `<!-- J1-PLAN-OPEN Q5 ANSWERED: B -->`.

Plan A-2 step 8 (L3120 region, the sentence "A parent seat in no block
("an unused parent seat") takes no key: STOP **Q5** decides a key given
there; nothing requires one."): replace with

```text
A parent seat in no block ("an unused parent seat") takes no key, and a
key given for one is refused (Q5 = B): right after the keys are read, for
the lowest `--keys @<i>=` with `i < next_seat` and `i` in no block's
mapping → `Failure::usage(chain_text::key_at_unused_seat(i))`, exit 2
(before the path and fingerprint checks of step 10; a `--keys @<i>=` with
`i ≥ m` meets today's refusal). The new usage site goes into
`m12_fold_usage_error_closed_list` (D13).
```

Add to edit R41's function list (plan L3569 and the block): 

```rust
/// A key for an addendum's parent seat no shape uses (spec §5d L20401:
/// `create --addendum-to` "takes keys only for the seats its shapes use";
/// J1 plan Q5 = B). Usage, exit 2.
pub fn key_at_unused_seat(i: u8) -> String {
    format!(
        "`--keys @{i}=`: seat @{i} is in no shape of this addendum, which takes keys only for the seats its shapes use (§5d): drop it"
    )
}
```

New TRACE edit:

````text
#### Edit R51: `design/TRACE_mr_v0_1.md` (insert-after)

````text
| A | FJ1 | fj1_add_horizon_and_s_total | |
````

````text
| §5d | L20401 | "takes keys only for the seats its shapes use" | (J1 plan Q5 = B) A's command with `@1=C1r0` added to `--keys` (seed C's record at seat 1, round 0, the parent's declared key there): exit 2, stderr exactly "mr: `--keys @1=`: seat @1 is in no shape of this addendum, which takes keys only for the seats its shapes use (§5d): drop it"; the same with `@2=F2r0` in its place: the text with @2; A's command as written (keys @0 and @3): exit 0 | P | FJ1 | fj1_add_key_at_unused_parent_seat | |
````
````

§4.3: insert `| \`fj1_add_key_at_unused_parent_seat\` | \`fj1_add.rs\` | A |`
after plan L749; step A's row table (plan L3578 on): `| fj1_add_key_at_unused_parent_seat | fj1_add.rs | exit 2, stderr exactly the one \`mr:\` line; keys \`fj1_common::key('C', 1, 0)\`, \`key('F', 2, 0)\` | A |`.

**Machine checks run.** Spec L20400-L20403 and L20700-L20703 read (the
"only" is the spec's). `Failure::usage` rows print "exit 2, stderr exactly
the one `mr:` line" (plan L3581, `fj1_add_addenda_answer_then_runs`). The
quote occurs in the spec (grep -c = 1). Not run: unbuilt flags.

**Confidence:** medium (B is the literal reading; the owner may prefer
the tolerant A).

---

### Q6 — AT80's seatless form when no letter is fresh

**Decision:** **B**: on that line, AT17's first sentence with <what> "the
hot seat's new parent seed", in place of the empty AT16 list.

**Why.** The H-K half of AT80 stays true (the device alone may have been
taken); the second line then says why no new parent can be made, in the
sentence the spec already fixes for exactly this <what> (*When no letter
is fresh*, L21419-L21424). A prints a malformed list ("free letters: .
Choose …"); C drops the true H-K remedy. A row is cheap: the 16-letter
chain of `fj1_hot_no_free_letter_for_new_parent` reaches the case when its
successor command drops `--hot-child K:24`.

**Exact text.**

Plan L417 marker: `<!-- J1-PLAN-OPEN Q6 ANSWERED: B -->`.

Plan step H item 5, third bullet (L3933-L3935), replace "`at80_seatless(h,
&hk, &hn, i.free_list)` (H-K with `parent_fills_seat: false`; H-N with
`new_parent: "LETTER"`); see Q6 for an empty free list;" with:

```text
`at80_seatless(h, &hk, &hn, last)` (H-K with `parent_fills_seat: false`;
H-N with `new_parent: "LETTER"`), `last` = `i.free_list` when at least one
letter is fresh, else `at17_first(NoLetterFor::HotParent, &used)` (`used`
= the letters of `i.named`, ascending) (Q6 = B: AT17's first sentence in
place of an empty AT16 list);
```

`SuccessorHotIn::free_list`'s doc (plan L3882-L3883): append "; empty
when no letter is fresh (the caller prints AT17's sentence then, Q6)".
Step A's AT16 function: `at16_list(&[])` is never printed; the chain run
passes `""` when `fresh` is empty.

`at80_seatless`'s doc in edit R43 (plan L12761-L12764): replace
"`free_list` is AT16's list form, printed on its own line after the text
(the caller passes it filled)" with "`free_list` is AT16's list form, or,
when no letter is fresh, AT17's first sentence for the hot seat's new
parent seed (J1 plan Q6 = B), printed on its own line after the text (the
caller passes it filled)".

New TRACE edit:

````text
#### Edit R52: `design/TRACE_mr_v0_1.md` (insert-after)

````text
| P | FJ1 | fj1_hot_no_free_letter_for_new_parent | |
````

````text
| §5d | L21419 | "the hot seat's new parent seed" | (J1 plan Q6 = B; FOLLOWUPS `mr-fold-j1-spec-r1-deferred-minors` M-2) the 16-letter chain over HS of `fj1_hot_no_free_letter_for_new_parent`; its successor command without `--hot-child K:24` (`--supersedes HS --card <A1> --card <A2> --card <A3> --replace @2 --keys @0=B0r0 @1=D1r0`, roles as that row's): exit 1; stderr's first line is AT80's seatless form as `fj1_hot_at80_seatless_then_runs` pins it (<P> E), its second line exactly "no letter is free for the hot seat's new parent seed: a set has 16 letters (A to P), and the cards of this set's chain have used A, B, C, D, E, F, G, H, I, J, K, L, M, N, O and P, retired seats included; a used letter stays used while its plates are kept.", and no line begins "free letters:" | P | FJ1 | fj1_hot_at80_seatless_no_free_letter | |
````
````

§4.3: insert `| \`fj1_hot_at80_seatless_no_free_letter\` | \`fj1_hot.rs\` | H |`
after plan L826 (`fj1_hot_at85_compromised_forms`). Step H's row table
(plan L4061 on): `| fj1_hot_at80_seatless_no_free_letter | fj1_hot.rs |
The chain and successor of fj1_hot_no_free_letter_for_new_parent without
\`--hot-child K:24\`; the list of used letters is every letter (HS names B,
D, E and G, Y0's letter; the addenda the other twelve) | \`hs()\`, A's addenda
helper |`.

Plan L4198-L4201 (H's re-graded minors, r1 M-2): append "Decided B (Q6);
row `fj1_hot_at80_seatless_no_free_letter`." FOLLOWUPS
`mr-fold-j1-spec-r1-deferred-minors` M-2 line (L3182): append " Decided by
the J1 build plan (§3.2 Q6 = B): AT17's first sentence on that line; row
`fj1_hot_at80_seatless_no_free_letter`."

**Machine checks run.** `at80_seatless`'s format string ends
`"\n{free_list}"` (plan L12765-L12776); `at17_first` builds the list with
`crate::seeds::and_list` (plan L12315-L12327); the spec's list rule
(L21419-L21424) gives "…, O and P". Y0's letter is G: measured (the probe's
HS printed "child 24/0 of seed E, letter G", seed E = `own_seed('E', 31)`).
The quote occurs in the spec (grep -c = 3).

**Confidence:** high.

---

### Q7 — a hot parent filling two seats (`--same-seed`)

**Decision:** **C**: `<P>` is replaced when any seat it fills is
seed-replaced; `@<p>` (AT82, AT83, H-S) is the lowest seed-replaced seat
of `<P>`, else the lowest seat `<P>` fills.

**Why.** AT83's reason is literal: a successor never keeps or re-derives
a child of a seed this run replaces at any seat. A would keep the child
when a higher seat of `<P>` is seed-replaced; B would keep it while one
copy of `<P>` is replaced. C errs toward a new parent the owner may not
have meant, which is a refusal the owner can read (AT83 names the seat),
never a kept child of a replaced seed. The plan never says how `p_seat`
is computed (only `SuccessorHotIn`'s doc, L3851-L3853), so this answer
also supplies that.

**Exact text.**

Plan L430 marker: `<!-- J1-PLAN-OPEN Q7 ANSWERED: C -->`.

Plan step H, insert before **H2** (L3805) a new item:

```text
**H0. `p_seat` and `p_new`** (Q7 = C; FOLLOWUPS r1 M-16). `p_seats` = every
card seat of the predecessor whose letter is `<P>` (the hot entry's
parent letter; `card.seat_letters`), ascending; usually one, two or more
only on a card made with `--same-seed`. `p_seat` = `None` when `p_seats`
is empty (the parent fills no seat). Else, when any seat of `p_seats` is
in `--replace` with a letter other than `<P>` (a seed replacement;
`--word1 @<i>=` or a seed of another letter names it; a privacy
replacement keeps `<P>` and does not count): `p_seat` = the lowest such
seat and `p_new` = its new letter; else `p_seat` = `p_seats[0]` and
`p_new` = `None`. So AT83 fires when any seat of `<P>` is seed-replaced
while `@<h>` is kept, naming that seat; AT80 (parent replaced), AT82
(`ParentReplaced`) and H-S name the lowest seed-replaced seat and its
letter, which `--hot-child` must then name; a second seed-replaced seat of
`<P>` with another new letter is an ordinary new seed (AT77's seed form).
No row: no fixture has a hot parent at two seats (a Minor, deferred:
FOLLOWUPS `mr-fold-j1-spec-r1-deferred-minors` M-16).
```

`SuccessorHotIn::p_seat` doc (L3851-L3853): replace "(see Q7 when it fills
two)" with "(H0: the lowest seed-replaced seat of `<P>`, else the lowest
seat `<P>` fills)". Plan L4202-L4204 (r1 M-16): replace "Minor (no wrong
result once Q7 is ruled; …). Q7." with "Minor; decided C by Q7 (H0), no
row (no fixture has a hot parent at two seats)." FOLLOWUPS
`mr-fold-j1-spec-r1-deferred-minors` M-16 line (L3196): append " Decided
by the J1 build plan (§3.2 Q7 = C, step H's H0): replaced when any seat
`<P>` fills is seed-replaced, `@<p>` the lowest seed-replaced one; no row."

**Machine checks run.** `grep -n "p_seat"` over the plan: no computation
site (L3853 doc, L3912-L3945 consumers only). Spec L20732 ("`@<p>` is the
seat `<P>` fills on the predecessor, when it fills one") and AT83
L20880-L20884 read.

**Confidence:** medium-high.

---

### Q8 — a room successor keeping its child when `--hot-on`'s confirmation fails

**Decision:** **B**: the `--supersedes` card's own entry counts as
confirmed (no own-card question, no `HotOnCannotConfirm`); a child the
seed derives with another letter is still refused (`HotOnParentMismatch`,
`Disproved`).

**Why.** Measured (below): the author's premise is half wrong. On HS,
which carries the Fingerprints TLV, `history::confirm(E, HS)` is
`Confirmed` through the hot seat's own declared fingerprint
(`history.rs:484-489`, the child's master fingerprint), so the author's
proposed row (HS's room successor) passes under A and B alike and
discriminates nothing. The `Unconfirmed` path is reached on a
predecessor without the TLV and without a Pubkeys entry at the hot seat
(a `--no-fingerprints` hot card with a seatless parent): there today's
`--hot-on` first asks the own-card question on stdin (`hotrun.rs:508-523`)
and then refuses either way: "yes" → "cannot confirm the hot child of set
<id>: pass its `--sibling-keys`", "no" → "seed E's hot-child history is
missing: …". Under A a room successor keeping its child on such a
predecessor is a dead end with a remedy (`--sibling-keys`) that binds to
a `--sibling` the run does not have; a printed remedy that cannot run is
Important however rare. Under B the chain link (the `--supersedes` card
named by digest) is the confirmation, which is what the spec means by
"as `--hot-on <predecessor set id>` would".

**Exact text.**

Plan L443 marker: `<!-- J1-PLAN-OPEN Q8 ANSWERED: B -->`.

Plan **H2** (L3805-L3812), append:

```text
Q8 = B: the kept card is confirmed by the chain link. In
`history::hot_on_plan` (`history.rs:1236`), the loop `for id in
&history.hot_on {` (L1246; `id: &String` there) gets as its first
statement `let kept = history.successor_keeps.as_deref() ==
Some(id.as_str());` (edit H2's own `let kept` binds after the loop, where
`id: &str` comes from `chosen`, L1377; both stay), and the `Parent::Seed`
match at L1341-L1347 gains, before its two `Unconfirmed` arms,
`Standing::Unconfirmed if kept => {}` (a `Disproved` child still refuses
with `HotOnParentMismatch`); and `hotrun::own_card_questions`
(`hotrun.rs:505`) and the record variant (`hotrun.rs:833`) skip the card
whose `set_id` equals `hist.successor_keeps` (`continue`, right after the
`compromised` test): the predecessor is never asked about. Edit H2a below
is the codec half.
```

Add after edit H3 (plan L4142-L4159):

````text
#### Edit H2a: `crates/mr-codec/src/history.rs` (replace)

````rust
                    Standing::Unconfirmed if card.hot_seat_undecided() => {
                        return Err(Error::HotOnCannotConfirmUnbound(id.clone()));
                    }
````

````rust
                    // A room successor keeping its predecessor's child: the
                    // chain link confirms the entry (spec §5d; J1 plan Q8).
                    Standing::Unconfirmed if kept => {}
                    Standing::Unconfirmed if card.hot_seat_undecided() => {
                        return Err(Error::HotOnCannotConfirmUnbound(id.clone()));
                    }
````
````

(`kept` is the in-loop binding the H2 text above adds as the loop's first
statement; H2's own `let kept` is after the loop and is not in scope here.)

New fixture and row:

````text
#### Edit R11: `crates/mr-cli/tests/fj1_common/mod.rs` (append)

````rust

/// Fixture HSP: HS's command with `--no-fingerprints` and
/// `--accept-typed-letter @0 @1` (no Fingerprints TLV, the hot parent E
/// fills no seat; row `fj1_hot_room_keeps_child_no_fingerprints`, J1 plan
/// Q8 = B). One string.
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
    v.extend(s(&["--no-fingerprints", "--accept-typed-letter", "@0", "--accept-typed-letter", "@1"]));
    create(&v)
}
````

#### Edit R53: `design/TRACE_mr_v0_1.md` (insert-after)

````text
| P | FJ1 | fj1_hot_at85_compromised_forms | |
````

````text
| §5d | L20842 | "a new key from the same child" | (J1 plan Q8 = B) HSP (`fj1_common::hsp()`: HS's command with `--no-fingerprints --accept-typed-letter @0 --accept-typed-letter @1`; no Fingerprints TLV, E fills no seat), its room successor keeping the child: `--supersedes <HSP> --no-other-addenda --room 16 --shapes <HN.shapes> --keys @0=B0r1 @1=D1r1 --hot-child E:24 --seeds "<E words>"`, roles as HS's, stdin the device name only: exit 0, stderr holds no line beginning "is set " (no own-card question) and no "cannot confirm the hot child", stdout holds "seat @2 (hot): child 24/0 of E (letter G) kept, round 1: a new key from the same child", and the decoded card's hot entry is E/24/0; the same with `--hot-child E:24 --seeds "<B words>"` (seed B, not E): exit 1, today's refusal of a `--hot-child` whose seed is not given (§5c) | P | FJ1 | fj1_hot_room_keeps_child_no_fingerprints | |
````
````

§4.3: insert `| \`fj1_hot_room_keeps_child_no_fingerprints\` | \`fj1_hot.rs\` | H |`
after plan L826. Step H's row table: `| fj1_hot_room_keeps_child_no_fingerprints | fj1_hot.rs | HSP = \`fj1_common::hsp()\` (measured today: exit 0, one string); the successor's roles \`alice=creator:B,D,E\`, \`bob=heir:D\`; the entry read from \`header.bundle\` as \`fj1_hot_at85_then_runs\` reads it | \`hsp()\` |`.

Plan §3.2 Q8's text (L445-L460): the sentence "no row reaches it: HN and
HS carry the TLV; HS's `<P>` E fills no seat, so a room successor of HS
keeping its child hits it" is wrong and should read "no row reaches it:
HN and HS carry the Fingerprints TLV, whose hot-seat entry confirms the
child (`history::confirm`, L484-L489); only a predecessor without the TLV
and without a Pubkeys entry at the hot seat reaches it (fixture HSP)".

**Machine checks run** (probe, `target/debug/mr` at `e66ab6f1`):
(1) a one-shape hot card (HS's seat map and seeds, J4's shape alone, with
the TLV), then a second card with `--hot-child E:24 --seeds <E words>
--hot-on <id> --sibling <card> --round @2=1`: exit 0, "set … shares child
24/0 with set …" — `confirm(E, card)` is `Confirmed` with the parent at no
seat (without `--round @2=1` the run stopped earlier at the seat-collision
refusal, which proves nothing about `confirm`). (2) The same card made
with `--no-fingerprints --accept-typed-letter @0 --accept-typed-letter
@1`: the `--hot-on` run asks "is set <id> your own card, with child 24/0
of this seed E? …[yes/no]:" on stdin; "yes" → exit 1 "mr: cannot confirm
the hot child of set <id>: pass its `--sibling-keys`"; "no" → exit 1 "mr:
seed E's hot-child history is missing: …". (3) HS's two-shape command with
`--no-fingerprints --accept-typed-letter @0 --accept-typed-letter @1`
(the HSP fixture): exit 0, one string. (4) `history.rs:447-495`,
`:1236-1360`, `hotrun.rs:505-530, 830-850` read; the "letter G" of E's
child 24/0 measured in (1)-(3). Not run: the successor itself (unbuilt).
(The two-shape sibling card failed the hot-seat test rule 1 as a
`--sibling`, a pre-existing fold I limit unrelated to Q8; the one-shape
card was used for (1) and (2).)

**Confidence:** high.

---

### Q9 — two more O-2-class row-text defects

**Decision:** **A**: O-2's fix pattern, as RED-step TRACE edits; the
`member … --for-spend` legs unchanged.

**Why.** A hand-out refuses an untied plate (spec §5c; `seat.rs:924` at
this head, "nothing on this card ties this key to this wallet …"), so both
rows pin exit 0 where the frozen spec refuses. Giving S's `--seat-check`
values (as its kit sheets print them) ties the plates and keeps what each
leg tests ((i) the value without a set id, (ii) another card's value,
(iii) a value naming no card given). B changes what (ii) and (iii) check;
C stops the build.

**Exact text.**

Plan L464 marker: `<!-- J1-PLAN-OPEN Q9 ANSWERED: A -->`.

````text
#### Edit R39: `design/TRACE_mr_v0_1.md` (replace)

(RED, TRACE; Q9 = A, O-2's pattern)

````
--kits-updated <dS> --epoch 0 --slot 0 --index 0 --keys B-plate C-plate H-plate` + tip: exit 0, an address line
````

````
--kits-updated <dS> --epoch 0 --slot 0 --index 0 --keys B-plate C-plate H-plate --seat-check <idS>:@0=sc:<s0> --seat-check <idS>:@1=sc:<s1> --seat-check <idS>:@2=sc:<s2>` + tip, <s0> … <s2> S's @0 … @2 values as S's kit sheets print them (a hand-out refuses an untied plate, §5c): exit 0, an address line
````

#### Edit R40: `design/TRACE_mr_v0_1.md` (replace)

(RED, TRACE; Q9 = A, O-2's pattern)

````
the same three from `mr address S --card N … --kits-updated <dS>` and `mr member S --card N … --for-spend`: the same outcomes
````

````
the same three from `mr member S --card N … --for-spend`: the same outcomes; and from `mr address S --card N … --kits-updated <dS>` with S's values added for the plates nothing else ties (a hand-out refuses an untied plate, §5c; <s1>, <s2> S's @1, @2 values as its kit sheets print them): in (i) `--seat-check <idS>:@2=sc:<s2>`, in (ii) and (iii) `--seat-check <idS>:@1=sc:<s1> --seat-check <idS>:@2=sc:<s2>`: the same outcomes
````
````

Plan L4553 (V row table): replace "**STOP Q9** (its second run, as written,
is refused for an untied seat); with option A: S's three kit-sheet values
added" with "Q9 = A: S's three kit-sheet values added to the second run
(edit R39); values = `sheet_values(S's create stdout)[(idS, i)]`". Plan
L5366 (X row table): replace "its address legs: **STOP Q9**" with "its
address legs with S's values (edit R40): (i) @2's, (ii) and (iii) @1's and
@2's".

**Machine checks run.** `seat.rs:924` untied text read; both FIND strings
occur once in TRACE; R35's value notation (`--seat-check <idA>:@0=sc:<a0>`)
matched. Not run: chain runs (unbuilt).

**Confidence:** high.

---

### Q10 — `fj1_add_member_chain_formula` pins addresses at epoch 1

**Decision:** **A**: check the formula at (1, 0) on the chain layout only;
compare addresses at (0, 0) only.

**Why.** A's and N's shapes have no epoch axis, so epoch 1 is not a member
(measured: `mr address N --epoch 1 …` → exit 1 "mr: epoch 1 does not
exist: this card has no epoch axis, so only epoch 0 exists (spec §5)";
`Evaluator::member` refuses the same). The row's chain values (4, 40, 38)
are right by the formula; only the (1, 0) address leg is unrunnable. B
re-bakes every fixture.

**Exact text.**

Plan L370 marker: `<!-- J1-PLAN-OPEN Q10 ANSWERED: A -->`.

````text
#### Edit R45: `design/TRACE_mr_v0_1.md` (replace)

(RED, TRACE; Q10 = A)

````
(1, 0) at chain 40 (S_total 18, σ 2); N's shape 1 (1, 0) at chain 38, unchanged by A; the receive address 0 of each
````

````
the formula at (1, 0) gives chain 40 (S_total 18, σ 2: `Evaluator::chain_layout()` is (18, 2), 2·(18·1 + 2) = 40); N's shape 1: the formula at (1, 0) gives 38, unchanged by A (A's and N's shapes have no epoch axis, so epoch 1 is not a member and `mr address --epoch 1` refuses; the (1, 0) values are checked on `chain_layout`, as `fj1_hdr_identity_matches_independent_script` checks them); the receive address 0 of member (0, 0) of each
````
````

Plan L5371 (X row table), replace from "the (1, 0) chain indexes from
`card.shape(k)?.evaluator().member(1, 0)?.chain` (N's shapes have no epoch
axis, so `mr address --epoch 1` refuses; the row's chain values are the
evaluator's)" with "the (0, 0) chain index from
`card.shape(k)?.evaluator().member(0, 0)?.chain` (4 for A's shape 0); the
(1, 0) values from `chain_layout()`: `(s, b) = ev.chain_layout()`,
`2 * (u64::from(s) * 1 + u64::from(b))` = 40 for A's shape 0 and 38 for
N's shape 1 (`Evaluator::member(1, 0)` refuses: no epoch axis)".

**Machine checks run.** `mr address <N> --network testnet --epoch 1 --slot
0 --index 0 --seeds <B> <C> <F> + tip` → exit 1 with the text above;
`--epoch 0` → exit 0 (an address line). `eval.rs:782` `chain_layout`,
`error.rs:2987` text read. FIND occurs once.

**Confidence:** high.

---

### Q11 — chain-wide check 2's "card seats"

**Decision:** **A** (built): the live base card's m + Σ n_new of its live
addenda.

**Why.** Max m never exceeds 32, so under B the check cannot fire and
TRACE's "33 card seats" case is unbuildable; A equals the highest seat + 1
on every chain `mr` makes, counts overlapping addenda's seats twice (so it
fires before check 3 on two addenda each adding the top seats, a fail
closed), and is what edit C8 builds (plan L2846-L2849) and
`wide_check_cases` case 2 tests. The spec is frozen; the definition is a
gap it leaves, recorded for the next spec round below.

**Exact text.**

Plan L385 marker: `<!-- J1-PLAN-OPEN Q11 ANSWERED: A -->`.

Plan L2846 (the C8 comment "// 2. The live base card's seats and every
seat its addenda add."), replace with "// 2. "Card seats" of a chain (J1
plan Q11 = A): the live base card's m plus Σ n_new of its live addenda,
overlapping addenda counted twice (the check fails closed before check
3)."

FOLLOWUPS: a new entry, after `mr-fold-j1-addendum-hot-parent-seat`:

```text
### `mr-fold-j1-plan-decided-gaps` — fold J J1 build plan: spec gaps the plan decided, owed to the next J1 spec round or J2

- **Surfaced:** 2026-10-14, the J1 build plan's open questions (`design/PLAN_build_fold-j1.md` §3.2; architect reports `design/agent-reports/plan-fold-j1-architect-*.md`).
- **Where:** `design/SPEC_refugium_mr1.md` §5d *Chain-wide checks*, *The hot seat on a successor*, *Keys on a chain run*, *The hot texts* (AT80); §7 kit notes.
- **What:** one line per gap, each decided by the plan and built so; the next spec round that touches the passage writes the decision in:
  - Q5 (B): a `--keys` value for an addendum's parent seat no shape uses is a usage error ("takes keys only for the seats its shapes use").
  - Q6 (B): AT80's seatless form prints AT17's first sentence (<what> "the hot seat's new parent seed") in place of an empty AT16 list.
  - Q7 (C): a hot parent filling two seats (`--same-seed`) is replaced when any of its seats is seed-replaced; `@<p>` is the lowest seed-replaced seat, else the lowest seat it fills.
  - Q8 (B): a room successor keeping its child counts the `--supersedes` card's entry as confirmed (no own-card question, no "cannot confirm the hot child"); a disproved child is still refused.
  - Q11 (A): a chain's "card seats" (check 2) are the live base card's m plus Σ n_new of its live addenda.
  - Q12: check 7's purpose-number form is unreachable on version 0 (one purpose number decodes); the check stays for a later version, the text pinned through `chain_text::repeats`.
  - Q4 (A): a later card's kit-note re-mint item names the chain flags and the new seats' `--word1` letters, and drops `--seat-map`; the horizon clause takes a later-card form.
- **Why deferred:** the J1 spec is frozen (owner 2026-10-13, the r6 rule); these are gaps, not defects, and the plan's decisions bind the build.
- **Owning phase:** the next J1 spec round, or J2's spec PR.
- **Status:** `deferred-minor`
- **Tier:** `v0.1-nice-to-have`
```

**Machine checks run.** Plan L2835-L2849 (the built count) and L9796-L9813
(case 2: N's 3 seats + 29 + 1 = 33) read; spec L21067-L21069 read ("at
most 32 card seats", undefined).

**Confidence:** high.

---

### Q12 — check 7's purpose-number case

**Decision:** as stated: the row pins the form through
`chain_text::repeats`, the check stays in the code.

**Why.** Version 0 decodes only purpose number 270028 (plan §"Process
gates": the purpose number is 270028, Q35 closed), so no decodable card
repeats it differently; the text must still exist for a later version and
the spec lists the form.

**Exact text.** Plan L395 marker: `<!-- J1-PLAN-OPEN Q12 ANSWERED: as
stated -->`. Plan L2159, replace "(Stop Q12)" with "(Q12: version 0 decodes
one purpose number, so the form is pinned on `chain_text::repeats` alone;
the check stays)". FOLLOWUPS: the Q12 line of `mr-fold-j1-plan-decided-gaps`
(Q11 above).

**Machine checks run.** Plan L8999-L9001 (`repeats`), L2159 read.

**Confidence:** high.

---

### Q13 — the co-signer page's `--seeds THEIR_SEEDS`

**Decision:** **A**: the page prints `--seeds "THEIR_SEEDS"`, as the kit
note does.

**Why.** §7 *Input and output* (L26104-L26111): "this spec's command texts
that show a bare `--seeds` placeholder for seed words are printed so"
(double-quoted). The page is a printed command text; the kit note's AT53
already follows the rule (K-D1, the GREEN row
`jf3_mk_printed_seed_placeholders_are_quoted` refuses the bare form). One
printed form for one command; the generator (P10) and the test's
`spec_page` (E105) already apply the one replacement. Only TRACE's "exactly
as §5d gives them" disagrees, and it is the row text, not the spec rule.

**Exact text.**

Plan L498 marker: `<!-- J1-PLAN-OPEN Q13 ANSWERED: A -->`.

````text
#### Edit R46: `design/TRACE_mr_v0_1.md` (replace)

(RED, TRACE; Q13 = A)

````
then the page's three paragraphs exactly as §5d gives them
````

````
then the page's three paragraphs as §5d gives them, with `--seeds THEIR_SEEDS` printed `--seeds "THEIR_SEEDS"` (§7 *Input and output*: a printed `--seeds` placeholder for seed words is double-quoted, as the kit note's AT53 prints it)
````
````

The toolkit chapter's page copy (step T) prints the quoted form too (plan
L6558-L6560 already says so).

**Machine checks run.** Spec L26104-L26111 read; plan P10 (L6623) and
E105's `spec_page` apply `.replace("--seeds THEIR_SEEDS", '--seeds
"THEIR_SEEDS"')`; FIND occurs once.

**Confidence:** high.

---

### Q14 — AT85's remedy omits the `--sibling` sentence (Important)

**Decision:** **A**: spec text change (both AT85 forms end with H-K's
sentence), in this PR's spec commit as D1's precedent; three TRACE rows and
the two `chain_text` functions take the ending.

**Why.** A holder who follows AT85 literally on a parent whose newest
child is on another set's card, not given, gets that child's index again:
the same hot key in two sets, with nothing refusing it (the child search
reads only the cards given). It does not fail closed, so it is Important by
the likelihood test however rare. H-K's sentence is the spec's own remedy
for exactly this, already printed by AT80's and the successor command's
H-K forms; adding it to AT85 makes the kept-hot-child warning's "which then
names the way to a new child" true. The change strands no TRACE quote
(checked below).

**Exact text.**

Plan L546 marker: `<!-- J1-PLAN-OPEN Q14 ANSWERED: A -->`.

Spec (`design/SPEC_refugium_mr1.md`), two replacements, each occurring
once:

```text
FIND (L20907-L20908):
goes on no card: add `--replace
  @<h>` for a new child". Otherwise:
WITH:
goes on no card: add `--replace
  @<h>` for a new child, and give every card of another set that holds a
  child of <P> as `--sibling`: the new child must sit above that set's
  children too". Otherwise:

FIND (L20912-L20913):
and a room successor keeps the same child: add `--replace @<h>` for a
  new child". <input> is
WITH:
and a room successor keeps the same child: add `--replace @<h>` for a
  new child, and give every card of another set that holds a child of
  <P> as `--sibling`: the new child must sit above that set's children
  too". <input> is
```

Plan edit R43's two functions (L12912-L12927) become (the parent letter is
a new parameter):

```rust
/// AT85, the predecessor's own child retired (spec §5d L20901-L20908):
/// `p` is `<P>`, `child` "<P>/<len>/<j>".
pub fn at85_own(h: u8, p: char, child: &str, input: &At85Input) -> String {
    format!(
        "seat @{h}'s hot child {child} is retired by {}: a room successor keeps the same child, and a retired child goes on no card: add `--replace @{h}` for a new child, and give every card of another set that holds a child of {p} as `--sibling`: the new child must sit above that set's children too",
        input.text()
    )
}

/// AT85, another retired child at or above `<j>` (spec §5d L20908-L20915):
/// `p` is `<P>`, `child` "<P>/<len>/<j>", `retired` "<P>/<len'>/<i>".
pub fn at85_below(h: u8, p: char, child: &str, retired: &str, input: &At85Input) -> String {
    format!(
        "seat @{h}'s hot child {child} is at or below child {retired}, retired by {}: if this hot device was ever lost or stolen, this is the thief's key, and a room successor keeps the same child: add `--replace @{h}` for a new child, and give every card of another set that holds a child of {p} as `--sibling`: the new child must sit above that set's children too",
        input.text()
    )
}
```

Plan L3948-L3949 (step H item 7's calls): `at85_own(h, letter_char(P),
&entry.text(), &input)`, else `at85_below(h, letter_char(P), &entry.text(),
&retired.text(), &input)`.

TRACE, four replacements (the three rows; the third row twice):

````text
#### Edit R47: `design/TRACE_mr_v0_1.md` (replace)

(RED, TRACE; Q14 = A)

````
goes on no card: add `--replace @2` for a new child"; run with `--replace @2` added: exit 0, a new child B/24/1
````

````
goes on no card: add `--replace @2` for a new child, and give every card of another set that holds a child of B as `--sibling`: the new child must sit above that set's children too"; run with `--replace @2` added: exit 0, a new child B/24/1
````

#### Edit R48: `design/TRACE_mr_v0_1.md` (replace)

(RED, TRACE; Q14 = A)

````
and a room successor keeps the same child: add `--replace @2` for a new child"; with `--retire-child B/12/3`
````

````
and a room successor keeps the same child: add `--replace @2` for a new child, and give every card of another set that holds a child of B as `--sibling`: the new child must sit above that set's children too"; with `--retire-child B/12/3`
````

#### Edit R49: `design/TRACE_mr_v0_1.md` (replace)

(RED, TRACE; Q14 = A)

````
goes on no card: add `--replace @2` for a new child"; run as it says
````

````
goes on no card: add `--replace @2` for a new child, and give every card of another set that holds a child of B as `--sibling`: the new child must sit above that set's children too"; run as it says
````

#### Edit R50: `design/TRACE_mr_v0_1.md` (replace)

(RED, TRACE; Q14 = A)

````
keeps the same child: add `--replace @2` for a new child"; with `--compromised <idX2>` and no `--sibling X2`
````

````
keeps the same child: add `--replace @2` for a new child, and give every card of another set that holds a child of B as `--sibling`: the new child must sit above that set's children too"; with `--compromised <idX2>` and no `--sibling X2`
````
````

Plan §3.3 (L533), the r2 M-7 row's last cell: "**Important by the
likelihood test** (…): fixed by Q14 = A (this PR's spec commit; AT85's two
forms end with H-K's sentence; rows `fj1_hot_at85_*`)". Plan §3.4
(L572-L573): replace "Step 6 builds AT85 as written until this is
answered; option A changes only `chain_text::at85_own`, `at85_below` and
three rows." with "Q14 = A: step 6 builds AT85 with the new ending
(`chain_text::at85_own`, `at85_below`, each taking `<P>`; rows
`fj1_hot_at85_then_runs`, `fj1_hot_at85_child_below_a_retired_child`,
`fj1_hot_at85_compromised_forms`)." Plan L4208-L4213 (H's re-graded r2
M-7): replace with "r2 M-7: re-graded Important (§3.3) and fixed by Q14 = A
(the spec commit of this PR)." FOLLOWUPS `mr-fold-j1-spec-r2-deferred-minors`
M-7 line (L3218): append " Re-graded **Important** by the J1 build plan
(§3.3, §3.4 Q14 = A; the likelihood test: it does not fail closed) and fixed
in the plan PR's spec commit: AT85's two forms end with H-K's sentence."
Its Status line: "`deferred-minor` (M-5 closed by the r2 I-1 fold; M-7
re-graded Important and fixed by the J1 plan PR)".

**Machine checks run.** Both spec FIND strings occur exactly once
(Python `str.count` = 1 each); a scratch copy of the spec with both
replacements applied passes `python3 scripts/trace-quote-check.py --spec
<copy>`: "4042 rows with a Quote column … 197 rows with a quote the spec
does not hold (199 pieces: 0 new, 199 allowlisted); 0 stale allowlist
entries; 0 unparsed" — the change strands no row (the three AT85 rows
quote "a room successor keeps the same child, and a retired child goes on
no card" and "is at or below child <P>/<len'>/<i>, retired by <input>",
both still present). The four TRACE FIND strings occur once each. Step 0's
`grep -c 'the hot device'"'"'s for the hot'` is untouched (expected 3).

**Confidence:** high.

---

## Row counts (consequence of the four new rows)

New rows: `fj1_add_key_at_unused_parent_seat` (P, A), `fj1_hot_at80_seatless_no_free_letter` (P, H), `fj1_hot_room_keeps_child_no_fingerprints` (P, H), `fj1_kit_remint_note_later_card` (O, K). FJ1 rows 189 → **193**; the TRACE section's own rows 187 → 191; kinds P 62 → 65, O 73 → 74; Total 3,054 → **3,247**; §4.2 filter counts A 20 → 21, H 20 → 22, K 8 → 9.

Exact plan sites: L1094 `add = [11, 62, 5, 73, 12, 2, 24]  # … of the 189 FJ1 rows` → `add = [11, 65, 5, 74, 12, 2, 24]  # … of the 193 FJ1 rows`; L1100 the FJ1 row: `**189** | 11 | 62 | 5 | 73 |` → `**193** | 11 | 65 | 5 | 74 |`; L1106 "adds 189 rows" → "adds 193 rows", "the 187 rows of section" → "the 191 rows of section", and the parenthesis "the row `fj1_kit_at53_sheet_values_confirm_without_fingerprints` (…) and Q1's row (…)" gains "and the four rows of the plan's Q4, Q5, Q6 and Q8"; L1119 "`189` (the FJ1 rows: the 187, the X2R O-4 row and Q1's)" → "`193` (the FJ1 rows: the 191, the X2R O-4 row and Q1's)"; L1144, L1176, L6921, L6928, L6961: 189 → 193; L8058 "3,243" → "3,247" and "`189`" → "`193`"; L8060 "A 20, S 40, H 20, …, K 8, P 10 rows (189)" → "A 21, S 40, H 22, …, K 9, P 10 rows (193)"; L1057 "applied 24 edit(s) of step R" → "applied 40 edit(s) of step R". TRACE's new rows are inserted by the R edits above (R51 to R54); the quote strings "takes keys only for the seats its shapes use", "the hot seat's new parent seed", "a new key from the same child", "the same inputs give the same card" each occur in the spec (grep -c 1, 3, 1, 1).

## Criticals tripped over outside Q1-Q14

None. Two defects inside the questions' own text are fixed above: the
plan's Q1 section names a step-1 check `q1-answered` that no step defines
(step 0's ANSWERED count is the gate), and Q8's premise about HS is wrong
(HS confirms through its hot-seat fingerprint; the author's proposed row
would not discriminate A from B).

## Summary table

| Q | decision | confidence |
|---|---|---|
| Q1 | A recommended (hot seat = an unused parent seat like any other); B's text supplied; C not viable | high (owner's call) |
| Q2 | A (as written) | high |
| Q3 | A, fixture named NE (NH is taken by K-C2) | high |
| Q4 | A, made exact: chain flags + `--word1` letters, no `--seat-map`, `--room` as given, later-card horizon clause; one row | medium-high |
| Q5 | B (usage refusal, one text, one row), against the author's A | medium |
| Q6 | B (AT17's first sentence in place of the empty list); one row on the existing 16-letter chain | high |
| Q7 | C; `p_seat` computation defined (H0); no row (Minor stays deferred) | medium-high |
| Q8 | B; premise corrected by measurement; fixture HSP and a discriminating row | high |
| Q9 | A (O-2's pattern, two TRACE edits) | high |
| Q10 | A (formula at (1, 0) on `chain_layout`; addresses at (0, 0)) | high |
| Q11 | A (built); definition recorded in FOLLOWUPS for the next spec round | high |
| Q12 | as stated (pinned through `repeats`; the check stays) | high |
| Q13 | A (quoted, as the kit note) | high |
| Q14 | A (spec change, both AT85 forms; `at85_*` take `<P>`; four TRACE edits; quote check 0 new) | high |
