**⚠ architect w14s2-s2-stops-3: 6 answered; 1 prior ruling changed (S17's help text and no-flag warning point at a line no kit holds; the line now prints in the creator's kit notes and both texts say "the creator's kit notes")**

# Architect rulings on the W14S2 S2 spec STOPs S18-S23 (round 3, closing)

Inputs: `w14s2-s2-spec-fold2.md`, §16 and API §3.9 at 7b4f028d, rounds 1-2 (`architect-w14s2-s2-stops.md`,
`-stops-2.md`), walk `coordinator/handoffs/w14s2-gui-walk.md`. `mr` = `target/debug/mr` (fold 2: built at
afac5572, crates unchanged to head), run through §16's fixtures with a scratch expander.

## What I checked (run, not read)

- `create V TIP INPUTS` (282 stdout lines): the choose line is line 20 only; kits start at line 70 (alice,
  creator), 133 (bob, heir), 192 (carol, heir). `upgrade MD1_VL TIP INPUTS --funded-address ADDR_VL --index 0`:
  line 20 only; kits at 80/140/197. Confirms S18.
- Every kit's notes have `run_lines` output (`kits.rs:L4672-4740`): the network line and "member (0, 0), the
  first receivable at this run's tip: …" (alice L78, bob L141). `run_lines` is set by `app/create.rs:L3769`,
  the code path both `create` and `upgrade` use. Each kit's "who holds each key" table lists person, role, @i.
- `create` without `--role` refuses ("create needs a --role per participant …", rc 1), and a role set with no
  creator also refuses ("no role is the creator …", rc 1). So every card `create`/`upgrade` makes has one
  creator's kit.
- The walk: the person who receives and makes change is the owner (W84 "She moves to new epoch"; W97/W98/W100
  "the wallet shows only the new epoch's receive addresses … change goes to the new epoch … the holder may
  reject it"). In the walk an heir spends or sweeps, and never hands out a receive address. An heir has no
  use for `mr current`.
- Seat-number precedent: `--keys @02=…` and `--keys @300=…` → "mr: `--keys` value 1: `@i` takes a seat
  number", rc 2 (`app/keys.rs:L56-67`: `u8`, "0" or no leading zero). `--keys @9=…` → rc 1 ("the template
  has no placeholder `@9`"). `--slot 02` is read as 2 (rc 1 "slot 2 does not exist"). `slot_range`
  (`error.rs:L4846-4852`): 1 → "its only slot is 0", n → "slots are 0 … <n−1>".
- `mr current --help`: usage "mr current [OPTIONS] --height <H> --time <T> --lead <L> <mr1>..."; options in
  this order: `--network`, `--shape`, `--height`, `--time`, `--accept-tip`, `--lead`, `--slot`, `--min-lead`,
  `--beyond-horizon`, `--card`, `-h`. `CurrentArgs` (`mr-cli/src/current.rs:L84-110`) ends with
  `beyond_horizon`, then the flattened `chain`.
- `current`'s warnings today (`current.rs:L340-480`): `BEYOND_HORIZON` is pushed when the epoch is chosen, and
  then `older_lines` pushes one "if this is an heir's path …" per path (L478, L543). The CLI prints the card's
  warnings and the floored-lead warning before any slot (`mr-cli/src/current.rs:L151-205`).
- Seats: the kit notes, `seats_of` (`kits/refuges.rs:L110`) and the alone table use card seats. `current`
  prints paths through `shape.in_card_seats`. `paths::CardSeatMap::set_to_local` (`paths.rs:L191-193`) maps
  card seats to a shape's local `@j` and leaves out the seats that shape does not use.

## S18 (Important): the line prints in the creator's kit notes, and the two texts name that kit

**Choice.** `create` and `upgrade` print the choose line a second time, in the creator's kit notes. The
help text and the warning say "the creator's kit notes" instead of "your kit notes". Heirs' kits do not
change.
- **Place:** in the notes of the kit whose person holds the `creator` role (one per run, as measured). The
  line goes right after `run_lines`' output (after its last "member (E, 0), the first receivable …" line,
  or after its network/re-mint lines when no shape has a receivable epoch), before the first seat-check
  line. It is indented as notes lines are (4 spaces).
- **Text:** the head's line verbatim, ` --heir-seats` words included. On V and VL:
  "    choose your receiving epoch with `mr current MR1_CARD --network signet --height HEIGHT --time TIME --lead LEAD --heir-seats @2 --heir-seats @3`, HEIGHT and TIME the chain tip's and LEAD your lead".
  It prints exactly when the head prints it (`ev.axis().has_axis()`, `policy.rs:L242`).
- **Several shapes:** one line for each line the head prints, in the head's order, each with its
  ` --shape k`, prefixed as `KitCard::tagged` prefixes the member lines ("shape <k>: ").
- **Help text:** "One heir's seats, `@i` joined by commas (repeat the flag for each heir), or `none`, as the `mr current` line in the creator's kit notes gives them: they mark the heir paths whose after() date moves the answer to a later epoch".
- **Warning (item 5):** "…; give `--heir-seats` as the `mr current` line in the creator's kit notes gives it, and `mr current` answers past the boundary".
- **Why.** The walk gives receiving and change to the owner, so only the creator runs `mr current`. Heirs
  sweep, so a line in their kits would be output nobody uses. The no-flag warning reaches holders who follow
  `address`/`member`/`export`'s pointer, and those holders are the receiver. "The creator's kit notes" is
  true for every set, because `create` refuses without a creator. It also tells an heir or helper who reads
  the help where the values are. The alternative, a line in every kit, keeps "your" but adds one line to
  every heir's kit (more pinned output to change). The other alternative, pointing at the "who holds each
  key" table, makes the holder compose the flags by hand. A wrong composition gives a wrong epoch, and
  copying the line costs fewer steps.
- **Rows:** `create V TIP INPUTS` and `upgrade MD1_VL TIP INPUTS --funded-address ADDR_VL --index 0` each
  stdout-has the indented line above. The build's test asserts that the line sits in "kit alice
  (creator):"'s notes and in no other kit (the gate checks presence only). Every folded text that holds "in
  your kit notes" becomes "in the creator's kit notes" (help, warning, rows L567/L586, E68). The gate's
  printed-command check already covers the command, because it is the same command.
- **Edge ruled:** kits printed by today's `mr` (pre-build, signet, pre-v1) lack the line. No fallback text:
  `create` is deterministic, and the re-mint prints it.

## S19: value grammar

**Choice.** A value is exactly `none`, or one or more `@<n>` joined by single commas. No spaces, no empty
parts, and `none` in lower case only. `<n>` is a seat number as `--keys @i=` reads it: a `u8`, written `0`
or with no leading zero. Each value is read as a set. Every other form is malformed, refused by the parser
with exit 2 and the item-6 text ("error: invalid value for '--heir-seats <@i,…|none>' at position <n> (not
echoed): one heir's seats as `@i` joined by commas (as `@2,@4`), or `none`").
- `@02`: exit 2. `@300`: exit 2 (beyond `u8`, as `--keys @300=` is today). `@9` on V: exit 1 (no seat, S20).
- `@2,@2`: accepted, as {2}. `@3,@2`: accepted, as {2, 3}.
- `none,@2`: exit 2 (`none` is a whole value only; the exit-1 text is about other `--heir-seats` values).
- empty value, `@2,`, `,@2`, `@`, `2`, `@2, @3`, `NONE`: exit 2.
- **Why.** The `--keys` binding is mr's existing reading of `@i` (measured: `@02`/`@300` rc 2, `@9` rc 1),
  so this reuses one rule. A set makes order and repeats harmless, because the predicate is "some value's
  set satisfies alone" and repeats change no answer. The printed line never repeats or reorders.
- **Edge ruled:** a value repeated across flags (`--heir-seats @2 --heir-seats @2`) is accepted, for the
  same reason.

## S20: refusal order, which seat, one-seat text

**Choice.** The checks run in this order, and the first refusal ends the run:
1. The parser's malformed-value refusal (exit 2), per value, before anything else, as clap does today.
2. Everything `current` does today up to the set evaluator (`read_chain_cards`, chain checks, `--shape`,
   tip check), unchanged.
3. `none` beside another value (exit 1, item 6's text).
4. The no-seat refusal (exit 1). It names the least seat that any value names and the card lacks. n is the
   seat count of the positional card. The text is "mr: --heir-seats @<i>: the card has no seat @<i> (its
   seats are @0 … @<n−1>)", and for n = 1 "mr: --heir-seats @<i>: the card has no seat @<i> (its only seat
   is @0)".
5. Then the EPOCHLESS line, the floored-lead warning and the `Query` loop, as today.

So `--heir-seats none --heir-seats @9` gives "mr: --heir-seats none: give it alone, with no other
--heir-seats value", exit 1. **Why:** the argv-only rule goes first, and "least" is order-free (one
sentence, no argv-order rule). The n = 1 text mirrors `slot_range`'s "its only slot is 0". Checking before
the loop keeps a refusal from following a slot's printed answer.
- **Edge ruled:** a seat the card has but the answered shape does not use is no refusal (see Seats below).

## S21: both endings

**Choice.** When e+1 is past slot 0's last valid epoch, the ending is ", and slot 0 has no later epoch",
whether or not e+1 is also beyond e_hi. **Why:** epoch e+1 does not exist, so "(`mr current
--beyond-horizon` answers it)" would be a false printed claim. Since e_hi never exceeds the last valid
epoch, the second ending applies only when e+1 is a real epoch past e_hi. Unrowed, as both endings are.

## S22: the no-flag warning's place

**Choice.** Within one slot's `Answer.warnings`: `BEYOND_HORIZON` (when it applies) first, then the no-flag
boundary warning, then the `older()` "if this is an heir's path …" warnings in path order. On stderr the
card's warnings and the floored-lead warning stay before every slot's, as today. Without `--slot`, each
answered slot (0, then the marked rows) carries its own warning. **Why:** this mirrors S13's line order:
the epoch choice, then the boundary, then the per-path notes. Today's warnings keep their relative order.
Row: `current CARD_V AT_B --lead 30d` stderr-has the warning. Order is the build's test (the gate does not
check order).
- **Edge ruled:** with `--heir-seats`, the `older()` warnings keep "if this is an heir's path" unchanged.
  No change was asked for, and changing them would be new holder text.

## S23: help place and usage line

**Choice.** `--heir-seats <@i,…|none>` goes in `mr current --help` right after `--beyond-horizon` and
before `--card` (the field goes after `beyond_horizon` in `CurrentArgs`). The help text is S18's. The usage
line is unchanged ("mr current [OPTIONS] --height <H> --time <T> --lead <L> <mr1>..."), because the flag is
optional and clap folds it into `[OPTIONS]`. **Why:** it shapes the answer, as `--beyond-horizon` does. It
is the last of `current`'s own flags, before the shared chain flag. This is the smallest diff.

## Seats (edge beyond the STOPs, needed to make S17-S20 transcribable)

`--heir-seats` values are card seats, the `@i` that the kit notes, `mr decode` and the choose line print.
Before building `Query`, `mr current` maps each set through the answered shape's `CardSeatMap::set_to_local`,
so `Query::heir_seats` holds the evaluator's local seats. That is the same thing on a one-shape card and on
any shape whose map is the identity. A card seat the shape does not use drops out. API §3.9's "`u8` seat
numbers, as `kits/refuges.rs` holds seats" becomes "`u8` seat numbers local to the evaluator's shape
(`mr current` maps `--heir-seats`' card seats with `CardSeatMap::set_to_local`)". `answer` takes the field
as given. A seat no path holds makes no path an heir path, and `answer` adds no refusal for it.

## Readings

1. S6's ending replaces ", so `mr current` answers epoch <e+1> or later from then on": **accepted**
   (`-stops-2.md:L141-143`).
2. S17's value: the least A_j(e) − O_i over the answered member's pairs (item 4's other conditions, S12's
   pair), j any height-`after()` path, <e> the answered epoch: **accepted** (`-stops-2.md:L66-67`).
3. "the card" in the no-seat refusal: the positional card, not a `--card` chain card: **accepted** (S20
   uses that n).
4. Value refusals in `mr current` before `Query`, and `answer` takes the field as given: **accepted**, with
   S20's exact place and the Seats rule for out-of-shape seats.

## Prior rulings changed

1. **S17's help text and warning:** "in your kit notes" becomes "in the creator's kit notes", and the line
   gains its creator-kit copy (S18). Reason: the ruled text was false at today's output (measured), which
   is a printed claim that fails as printed.

## Needs walk

None new. The rw roleless-card item from round 2 stays open, owned by stage S3.

## Fold needed

Yes, by transcription:
- §16 item 6 (help text, grammar, order, one-seat text, help place, Seats).
- Item 5 (warning text and place; rows L567/L586).
- Item 4 (S21).
- The new creator-kit line and its two rows.
- API §3.9 (`Query` seat numbering).
- E68, and the STOP list removed.
- Build impact: the creator kit line changes every `create`/`upgrade` test that pins a creator's kit
  notes; the build lists them. The manual gets the flag's grammar and refusals.

Counts: ruled 6 (S18-S23) / needs walk 0 / readings accepted 4 of 4 / edges ruled beyond the STOPs 6
(pre-build kits, repeated values across flags, out-of-shape seats, card-seat numbering and mapping, the
`older()` hedge with the flag, multi-slot warning per slot); prior rulings changed 1; Important 1 (S18,
answered).
