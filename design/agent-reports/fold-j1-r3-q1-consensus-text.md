# Fold J1 r3, J1-OPEN-R3 Q1: consensus text (AT10's seat and trigger)

Worktree `mr-fold-j1`, branch `spec/fold-j1`, head `8801dd07`. Read-only
except this file; nothing committed. Inputs:
`fold-j1-r3-q1-architect-opus.md` and `fold-j1-r3-q1-architect-fable.md`
(both at `f58f4ff1`; `8801dd07` differs only by those two reports, so
their line numbers hold). Agreed and not reopened: option A.

## 1. AT10 clause (SPEC L20560-20565, replaced whole)

Replace L20560-20565 (from "  plates must still seat). A run on an
addendum given a plate whose" to "…Every other rule of §2's stub check
stands.") with:

```
  plates must still seat). A run on an addendum without its parent card
  among the cards given (the base card whose set id is the addendum's
  `parent_set_id`: no `--card`, or `--card` with only other cards of the
  chain, such as the parent's successor) is refused, exit 1 (**AT10**),
  when a plate at a seat's path fails the stub check: "seat @<i>'s plate
  carries no stub of this addendum's shapes: it was minted for the
  parent card; give the parent card with `--card`", <i> the lowest card
  seat of the addendum whose plate fails the stub check, in one line
  however many seats' plates fail and whatever order the plates are
  given in (the remedy is the same `--card` for every seat; a plate the
  surplus-plate test sets aside, because another plate at the same
  origin path passes, does not count; a plate at no seat's path is §4's
  set-aside, "no seat of this card", and never meets AT10). With the
  parent card given, a plate that fails the stub check meets §2's stub
  check, not AT10. New seats' plates are minted with the stubs of the
  shapes that use them. Every other rule of §2's stub check stands.
```

## 2. Build impact (3) (SPEC L9678-9680, replaced whole)

```
> (3) mr-codec, the stub check across a chain (§2's stub check and
> surplus-plate test over every card given) and AT10, which fires only
> without the addendum's parent card among the cards given and names
> the lowest card seat whose plate fails the stub check, in one line,
> whatever the order of `--keys`; rows `fj1_stub_*`;
```

FOLLOWUPS L3116 (the `owed-to-build` line for item (3)) needs no change.

## 3. TRACE rows

Replace TRACE L6232 (`fj1_stub_at10_then_runs`, marker removed) with the
first line below, and insert the second line directly after it:

```
| §5d | L20389 | "seat @<i>'s plate carries no stub of this addendum's shapes: it was minted for the parent card" | `mr verify A --network testnet --keys <N's @0, @1 and @2 plates> <G's @3 plate>` (a key for every card seat of A, review r3 I-2): exit 1, stderr holds exactly one line beginning "mr: ", and it is exactly "mr: seat @0's plate carries no stub of this addendum's shapes: it was minted for the parent card; give the parent card with `--card`" (AT10 names the lowest card seat whose plate fails, @0, though @1's and @2's plates fail too); the same run with `--keys <G's @3 plate> <N's @2 plate> <N's @1 plate> <N's @0 plate>` (the plates in reverse order, so a build that names the first or the last failing plate given fails one of the two runs): exit 1, the same one line, still "seat @0"; run again as it says (`--card N`, the first run's `--keys`): exit 0 | P | FJ1 | fj1_stub_at10_then_runs | |
| §5d | L20562 | "without its parent card among the cards given" | (a `--card` that is not the parent) R5: a room successor of N, `mr create --network testnet --supersedes N --no-other-addenda --room 16 --shapes R5.shapes --keys @0=B0r1 @1=C1r1 @2=F2r1` (roles as N; `--no-other-cards-on-these-paths` and the tip, as every fixture `create`), R5.shapes block 0 `template wsh(multi(2,@0,@1))` and block 1 `template wsh(multi(2,@1,@2))`, each `slots none`; the fixture asserts that neither (0, 0) stub `create` prints for R5's shapes is <N0>, <N1> or <A0>. `mr verify A --network testnet --card R5 --keys <N's @2 plate> <N's @1 plate> <N's @0 plate> <G's @3 plate>` (A links to R5 through R5's `pred_set_id`; N not given): exit 1, stderr holds exactly one line beginning "mr: ", and it is exactly "mr: seat @0's plate carries no stub of this addendum's shapes: it was minted for the parent card; give the parent card with `--card`" (AT10, not the build's §2 stub-mismatch text "verify fails: the mk1 plates are not bound to this card"); run again as it says, adding `--card N` (`--card R5 --card N`, the same `--keys`): exit 0; `mr verify A --network testnet --card S` with the same `--keys`: exit 0, no AT10 and no stub refusal (S's shapes repeat N's template-id stubs, so N's plates pass the stub check across a chain) | P | FJ1 | fj1_stub_at10_card_not_parent | |
```

The second row's line column is the new clause's line after both SPEC
edits (L20562; the checker ignores line numbers). Its fixture R5 is
defined inline, as R2's and R4's are.

## 4. Differences resolved (one line each)

1. Failing condition: Fable's "whose plate fails the stub check" over
   Opus's "carries no stub of the addendum's shapes": with the decided
   trigger a non-parent `--card` may be given, and a plate carrying only
   that card's stub passes (L20556-20557), so only "fails the stub
   check" counts the right plates.
2. "card seat of the addendum" (Opus's "card seat", Fable's "of the
   addendum") combined: "card seat" is the TRACE's and §5d's term, and
   "of the addendum" fixes whose seats.
3. One-line wording: Fable's "in one line however many seats' plates
   fail" over Opus's "one line however many seats' plates do" (the verb
   stated, not elided).
4. Tense: Opus's "are given in" over Fable's "were given in" (rules are
   in the present tense in §5d).
5. Surplus wording: Fable's "because another plate at its path passes"
   kept in substance, but in §2's exact words "at the same origin path"
   (SPEC L10520-10522: "set aside before seating, when another plate at
   the same origin path carries the card's stub"); "passes" is right in
   the chain form, where passing means carrying any stub of any shape of
   any card given (L20556-20559). "does not count" (Opus) replaces "makes
   its seat no such seat" (Fable): same meaning, shorter.
6. No-seat-path plates: Fable's "§4's set-aside … never meets AT10" over
   Opus's "is not counted", with §4's printed words added: SPEC
   L12270-12272 sets aside "a key whose origin path equals no slot's"
   and prints "plate at <path>: no seat of this card" (code:
   `seating.rs:2416-2424`).
7. Attribution: Fable's suggested "(…; J1-OPEN-R3 Q1: the seat named)"
   and Build impact "(J1-OPEN-R3 Q1)" dropped: any "J1-OPEN" string
   fails the `grep -c J1-OPEN` gate. Opus's "(§5d)" dropped as redundant
   (item (3) is §5d's).
8. TRACE orders: Fable's two runs (ascending, then reverse) over Opus's
   single reverse run: the reverse run alone passes a build that names
   the last failing plate given; the pair fails first-given, last-given
   and highest-seat builds.
9. TRACE stderr pin: Fable's "exactly one line beginning "mr: "" plus
   the exact text, over Opus's "holds … and neither seat @1's nor
   seat @2's": stronger, and safe, since `verify` prints AT1/AT2 on
   stdout (SPEC L20386), not stderr (Opus's reason for "holds" applies
   to `member`/`address`, not this row).
10. Rerun keys: Fable's "the first run's `--keys`" (two runs exist, so
    "the same `--keys`" would be ambiguous).

## 5. Fable's must-decide: the trigger

**Decision.** AT10 fires when the run's positional card is an addendum,
its parent card (the base card whose set id is its `parent_set_id`) is
not among the cards given, and a plate at a seat's path fails the stub
check across a chain. It fires whether or not other `--card` values are
given. With the parent given, a failing plate meets §2's stub check, not
AT10.

So `verify A --card S` with N's plates (S the successor A links to):
- **When S's shapes carry a stub the plate carries** (the fixtures' S:
  "S's, SA's, R's and HN1's shapes print N's, A's and HN's stubs again",
  TRACE fixture text, since a stub is the template id, SPEC §2), the
  plates pass by L20556-20557 ("passes a plate when it carries any stub
  of any shape of any card given"): no refusal, exit 0. The existing
  text decides this case already.
- **When no card given carries the plate's stubs** (fixture R5, a room
  successor with new templates), the old text was ambiguous: "without
  that card" holds (N is not given) but "(no `--card`)" does not, which
  read literally sends the plate to §2's verify text ("verify fails: the
  mk1 plates are not bound to this card: …: re-mint that plate before
  engraving", `error.rs:1875`), advice to re-mint a correct plate whose
  card's shapes may still hold funds (L20559). AT10's remedy, `--card N`
  added, is the one that works: the plates then pass by N's stubs. So
  AT10 fires, exit 1, text unchanged.

**Spec grounding.**
- *Links*, SPEC L20403-20406: "an addendum links to the given base card
  whose set id is its `parent_set_id`, or, when that card is not given,
  to a given successor whose `pred_set_id` is its `parent_set_id`". So
  without N, the only cards A can be linked to are N's successor and its
  group; any other `--card` meets the not-linked refusal first
  (L20411-20416). The non-parent case is therefore exactly "the
  parent's successor (and its group) given, N not".
- *The stub check across a chain*, L20554-20559: passing is over every
  card given, so a non-parent card can pass a plate; that part needs no
  change.
- §2's stub-mismatch text: "not bound to this card" is the build's
  wording (`error.rs:1853`, `:1875`), not spec text; the spec's §2
  (L10380-10399) gives the refusal/failure/warning policy and the
  "looks like another card's plate" form. Grep: `grep -n "not bound"
  design/SPEC_refugium_mr1.md` returns nothing.

**Words that decide it.** "without that card (no `--card`)" becomes
"without its parent card among the cards given (the base card whose set
id is the addendum's `parent_set_id`: no `--card`, or `--card` with only
other cards of the chain, such as the parent's successor)", and the
clause adds "With the parent card given, a plate that fails the stub
check meets §2's stub check, not AT10." (§1 above.) This also replaces
"a plate whose stubs are all another card's", a fact `mr` cannot know,
by "a plate at a seat's path fails the stub check".

**Consistency.** SPEC L20760-20763 (the kit note's command: "without
which a parent seat's plate meets AT10") agrees. L9590, L26882 and
L27394 name AT10 without restating its trigger.

**Re-grade of a deferred minor in the touched text.** FOLLOWUPS L3179,
`mr-fold-j1-spec-r1-deferred-minors` (review r1) M-13: "AT10 fires when the stubs 'are all another
card's', which `mr` cannot know; `export`'s AT10 policy unstated." The
first half is closed by this text (the trigger is now "fails the stub
check"). The second half (`export` and `member --for-spend`, which never
block on the chain, vs AT10's "refused, exit 1") stays open and stays
Minor: this text does not change it. Not decided here.

## 6. Scratch gate

Scratch copy `/scratch/code/shibboleth/scratch-at10/` (design/ and
scripts/ copied from `8801dd07`; edits applied by
`edit/apply.py`, which asserts each old text occurs exactly once).

Baseline (unedited copy):
```
$ python3 -I scripts/trace-quote-check.py
3855 rows with a Quote column: 3234 quote spec text, 621 cite none; 192 rows with a quote the spec does not hold (194 pieces: 0 new, 194 allowlisted); 0 stale allowlist entries; 0 unparsed
$ grep -c J1-OPEN design/TRACE_mr_v0_1.md design/SPEC_refugium_mr1.md
design/TRACE_mr_v0_1.md:1
design/SPEC_refugium_mr1.md:0
```

With the texts above applied:
```
$ python3 -I scripts/trace-quote-check.py
3856 rows with a Quote column: 3235 quote spec text, 621 cite none; 192 rows with a quote the spec does not hold (194 pieces: 0 new, 194 allowlisted); 0 stale allowlist entries; 0 unparsed
exit 0
$ grep -c J1-OPEN design/TRACE_mr_v0_1.md design/SPEC_refugium_mr1.md
design/SPEC_refugium_mr1.md:0
design/TRACE_mr_v0_1.md:0
$ diff <worktree>/scripts/trace-quote-allowlist.txt scripts/trace-quote-allowlist.txt
(no output: allowlist unchanged)
```

0 new misses, 0 stale entries, J1-OPEN count 0, no allowlist entry
added. The one new row quotes the new clause and is found.

Not machine-checked (no build exists for AT10): the R5 fixture's
`create` command and the exit 0 of `verify A --card S` and of the
`--card R5 --card N` rerun follow from the spec text cited above, not
from a run.
