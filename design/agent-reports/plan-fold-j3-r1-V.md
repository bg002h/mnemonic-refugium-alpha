r1-V: 0C/0I/3M/1N

# J3 build plan review r1, slice V (Step 4, plan 3926-5605; §8.4, 16044-17206)

Plan `design/PLAN_build_fold-j3.md` at `ad0b5ec8`. Reviewer: Opus, high.

## Progress
- Done: read Step 4 and §8.4 whole, §3.2, §7; spec §5f *Invocation* to step 8
  and triage items 1 to 3; `chain.rs` (`read_all`, `live_base_of`,
  `is_retired`, `layout`, `hot_seat`, AT7's order); `common.rs`
  (`read_chain_cards`, `chain_checks`); the lead's `lost.rs` `Item::parse`
  and `seat_number` (plan 14415-14556).
- Replayed steps 0 to 4 from this file (`replay-plan.py`) in
  `/scratch/code/shibboleth/scratch-j3-r1-V` (now removed). Step 4 printed
  what the plan says it should: `applied 11 edit(s) of step V to 9 file(s)`, build/fmt/clippy/rustdoc/doctest 0,
  `4198 tests run: 4054 passed, 144 failed, 36 skipped`, the quote line
  as given, `step-ok`. (`unexpected: 0` in my replay came only from my own
  untracked `target-replay.log`. It is not a plan defect.)
- V1's 27 texts checked by script against §5f, every literal piece: all
  are in the spec word for word. The only misses were the spec's `\"` escapes.
- 9 extra mutations run (with a sanity mutation, which was killed) and 8 CLI
  probes run on the built V.
- Nothing left.

## Create-input table (every command or form step V prints or runs)

| Printed by | Command / form | Flags vs clap at V | Run by a row? |
|---|---|---|---|
| step 4 run block | `mkdir`/`touch`, `plan-edits.py --step V`, gate, checker, `git add/commit` | n/a | replay: all as expected |
| NO_CARD | `mr lost-or-stolen MR1_CARD … ITEM …` + `--card` | positional + `--card` (ChainArgs) | yes, `fj3_refuse_remedies_run` (template filled, `--held @0` added: exit 0) |
| held_value | `--held @0,@2`, `--held none`; "items before it" | `num_args 1..`, Append | `--held none`/`@0,@1`: `fj3_out_at37`; items-before: remedies row; `@0,@2` probe exit 0 |
| HELD_NONE_ALONE | "give it alone" | none | text only |
| not_an_item, NO_ITEM | the ITEM forms | positional / `--destroyed` (num_args 1) | text only (forms are run elsewhere in the row set) |
| AT35 | `--destroyed ms1@<i>` / `signer@<i>` | `--destroyed` | yes (remedies row) |
| both_forms | "name it once" | none | text only |
| AT33 | `--held @<i>,@<j>` / `--held none` | `--held` | yes (`fj3_refuse_at33` last leg) |
| AT34 | `--root-letters B,C,D` (example) | `parse_root_letters` | the form is run (`B,D` on RN: exit 0) |
| retired_seat / retired_hot | live card positional, this one `--card` | `--card` | yes (`fj3_retired_seat_warning`, `fj3_retired_hot_warning`) |
| addendum_alone | base + every card `--card` | `--card` | yes (`fj3_addendum_needs_base`, home S) |
| no_such_seat | each listed seat | — | yes (remedies row) |
| AT79 | `signer@<i>` | — | yes |
| hot_seat_item, at86_hot_child | `hot` | — | yes |
| at86_cold_seat | `@<i>`, `ms1@<i>`, `signer@<i>` | — | yes |
| at86_no_seat | seat forms or `hot` | — | text only (fails closed; plan notes the no-hot-seat case) |
| AT87 | every card with `--card` | `--card` | yes (`fj3_refuse_at87_every_card`) |
| AT36 | "give every card with `--card`" | `--card` | not run at V (generic) |

Clap shape checked against V2 and the spec: `--card <mr1>` one per flag;
`--destroyed <ITEM>` `num_args = 1`, Append; `--root-letters <L,…>` uses
create's parser and value name; `--sibling <mr1>` uses
`CardString{mr1_only, md1:false}`; `--held <seats>...` `num_args 1..`,
Append; `--height`/`--time` are required by type; there is no `--accept-tip`;
the global `--network` applies. Nothing is clap-`required` but the tip;
there is no `conflicts_with`. `card_prefix`/`VARIADIC` are untouched (as decided).

## Case tables (rule -> decided output; every cell decided)

**Step 2** (spec 23215-23243; code `step2`). Each line below is checked in this order:
- bad `--held` value (first in order given; `mr1…` either case) -> `held_value`.
  V-D3 decides: `NONE`, `@0,`, `@B`, `0,2`, a space, and empty all refuse.
  Probe: `--held=` -> "`--held `: …".
- `none` plus any other value (a second `none` too) -> HELD_NONE_ALONE. A
  `none,@0` in one value -> held_value (it is no list).
- no positional `mr1` (either case) -> NO_CARD, even when `--card` is given.
- first non-item: plain first, then `--destroyed` (V-D4) -> not_an_item (as
  typed). `mk1@B` -> not an item.
- first `--destroyed @<i>` / `@<L>` -> AT35 (letter printed as a capital).
- first plain item that is also destroyed (each list deduplicated, letters
  normalised) -> both_forms (`Item::text`).
- no item -> NO_ITEM.

**Steps 3-5**: positional, `--card`s, then siblings ("sibling k: " always);
then `--held` absent -> AT33 (addendum hot seat by V-D6); then `root`
without `--root-letters` -> AT34. Each is in the spec's order, and the
first three are pinned by `fj3_refuse_steps_order`.

**Step 6**: the not-linked refusal, then the chain warnings, then card 0's
warnings (V-D10), then the retired lines. These print only when card 0 is
retired and has a live base. Then come seat ITEMs (`@`/`ms1@`/`signer@` by
seat), plain then destroyed, each once. No line is printed where card 0 or
the live chain lacks the seat (V-D7). `hot` prints a line when both hot
entries exist and differ in parent, length or index. Then the `--held`
seats, ascending. The live chain is `live_base_of(0)` (AT7's <d1>, as
`layout`); a seat's letter comes from the live base, else from a live
addendum.

**Step 7** (item-major, V-D5): first the addendum bullet, when the base is
not given. It catches every item but `mk1`, `card`, `journal` and new-seat
seat ITEMs; a past-range seat ITEM gets this refusal too. Then, per item:
- `hot` with no hot seat -> AT79.
- a seat ITEM past m -> no_such_seat; at @h -> hot_seat_item.
- a letter: a cold seat's letter (lowest) -> cold form; the hot child's
  letter -> hot-child form; the hot parent filling no seat passes; anything
  else -> no_seat.
- `mk1` past m -> no_such_seat (Q2 B); `mk1@h` passes (V-D8).

Then the lowest `--held` seat past m -> no_such_seat("@i"). Then the lowest
root letter that is in no seat of any card given -> AT87 (siblings are
excluded, as spec 23153 requires).

**Triage 1-3**: tip line, then AT36 when room > 0, then AT37 (a BTreeSet,
so ascending and each once; `none` -> AT37_NONE). Then the 13 stubs in
§5f's order.

Q2 (B) and Q7 (C+, V's part: the flag, the step-3 read, `Run::siblings`)
are carried out completely. Q1 needs no code at V (at33/positional_hot
already take the live base).

## Advice lens (each printed remedy followed literally)
- Retired seat/hot lines (seed theft and lost device): rerunning with the
  live card positional gives the line no more, and the run exits 0 (rows
  run this). For `--held @<h>` on a retired HN, the seat line and the `hot`
  line both point to the same rerun (probe), so they agree.
- `signer@<h>` on a retired card with a hot seat: see M-2.
- `held_value`: following "give the card's strings and the items before it"
  gives exit 0 (row).
- An uppercase card works positionally (probe: exit 0). Uppercase after
  `--held` gives "`--held mr1…`" (probe), as the spec says.
- AT87's "give every card … retired cards included" passes when the letter
  is on a `--card` (row). When the letter is a seatless hot parent, the
  rerun does not help; that is the spec's text (frozen), and the tool fails
  closed.

## Findings

No Critical, no Important.

- **M-1** [author] Rows cannot fail for several inputs and orders the code
  reads (lessons (a), (b)). Each mutation below survived every `fj3_` row
  at V (only the rows homed later differed, and they fail anyway; the
  sanity mutation was killed):
  - `is_mr1` made case-sensitive. No row gives an uppercase card.
  - `retired_hot` comparing only `index`. The HN->HN1 fixtures differ only
    in index.
  - `live_letter` without its live-addendum branch. No fixture reaches it.
  - `held_value` naming the last bad value (`rposition`).
  - the `--held` out-of-range check naming the highest seat.
  - AT87 naming the highest missing letter.

  Also unpinned, though I did not mutate them: the first of several bad
  plain values, AT35's first, both-forms' first, step 3's
  sibling-after-`--card` order, and the `hot` line's place among other
  retired lines. The code is right as transcribed, and every failure mode
  fails closed or is a warning. Fix (row legs):
  - N's strings uppercased with `ms1@2 --held @0` -> exit 0.
  - `ms1@2 --held 0,2 @B` -> `held_value("0,2")`.
  - `ms1@2 --held @0,@7,@9` -> "`@7`: …".
  - RN `root --root-letters K,L --held @0` -> AT87 with K.
  - `stolen wrong --held @0` -> "`stolen` is not an item".
- **M-2** [pre-existing spec, built faithfully] On a retired card with a hot
  seat, a seat ITEM naming @h prints the retired-seat line and then step 7's
  hot_seat_item refusal. Probe: HN+HN1, `signer@2 --held @0` gives the
  warning, then exit 1. The warning's rerun leads to the same refusal. This
  fails closed, and the refusal names `hot`. Unusual conditions: a retired
  positional card with a hot seat, plus a seat ITEM at @h. Like V-D7's
  reasoning, no line for a seat step 7 refuses would be cleaner. Spec
  wording; for the wording review.
- **M-3** [author] Plan 5537-5549 *Not covered* plus prose: V-D10's
  card-0 warnings have no row (the plan says so). The mutation that drops
  them survives (measured). It needs a coin-type or §4 warning fixture.
- **N-1** [author] Plan 5354: "Expected: `unexpected: 1`" has no
  stop-or-continue instruction attached, and the commit runs whatever the
  grep prints. Add "any other value: stop and ask (§6)".

## Deferred minors in this slice
- r1 M-1 (spec text, not changed by this PR): it stays Minor. Probe: N
  `ms1@1 --held @0 @2` reads `@2` as a held seat, and AT37 prints "you hold
  seats @0 and @2", so the reading is visible. J3-OPEN Q5 B decided this.
- r1 M-3, M-4, M-7, M-13, N-3, N-4; r2 M-5 (V part), M-7; r3 M-4, M-5
  (`--held` half): each disposition is as stated and backed by its row. None
  is now C or I.

## Design concern (ungraded)
- A retired addendum given positionally takes its *live* base card's hot
  entry (`live_base_of`, e.g. HN1 for AH+HN+HN1), as §5f's literal "its live
  base card's" says. So with AH positional, `hot` means HN1's child even when
  the stolen phone held the retired HN's child. The retired-hot warning can
  never fire for an addendum positional (`fj3_retired_hot_no_line` pins
  this). The owner may want "its own base card's" for a retired addendum.

## Outside the slice (Critical only)
None.
