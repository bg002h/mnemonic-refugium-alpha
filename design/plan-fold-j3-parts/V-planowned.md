# Section V: plan-owned edits (TRACE, FOLLOWUPS)

For the lead's plan-owned commit. One function, `part_v`, in
`planowned.py`'s form (`rep`, `rep_in_entry`; each anchor occurs once at
`2abac883`). It adds 13 TRACE rows to section "Fold J, slice J3" (every
new row of section V: also in `V-red.md` and in `V-green.md`'s *Rows
homed here*, all homed V), fixes TRACE's header (r1 N-3) and fixture
list (r1 M-7), FOLLOWUPS `mr-fold-j3-open-questions`' title and **What**
(r1 N-4), and adds one disposition line to each of the three deferred-
minor entries this section was given. Machine-checked by this section's
author on a scratch copy of `2abac883` (*Check*, below). The row-text fix
of `fj3_refuse_not_linked` is E300 in `V-red.md`, not here.

```python
def part_v():
    # ---- TRACE header (r1 N-3): the J3-OPEN questions are ruled.
    rep(TRACE,
        "into build phases and keeps each row's name). Rows that depend on an\n"
        "open question carry \"J3-OPEN Qn\" in their Gate column and are written to\n"
        "the recommended option.\n",
        "into build phases and keeps each row's name). Rows that depended on an\n"
        "open question carry \"J3-OPEN Qn\" in their Gate column; every such\n"
        "question is ruled (FOLLOWUPS `mr-fold-j3-open-questions`, `resolved\n"
        "15f806e5`, and `mr-fold-j3-r1-open-questions`, `resolved 7e33a219`),\n"
        "and each row is written to its ruling.\n")
    # ---- TRACE fixtures (r1 M-7): S1P and HN1 are J1's fixtures the rows use.
    rep(TRACE,
        "and T below; J1's fixtures N, A, AX, AY, S, S′, X, N0, N1P, HN, HS, U and AH",
        "and T below; J1's fixtures N, A, AX, AY, S, S′, X, N0, N1P, S1P, HN, HN1, HS, U and AH")
    # ---- TRACE rows (section V): after `fj3_flag_root_letters_values`.
    rep(TRACE,
        "| fj3_flag_root_letters_values | |\n",
        "| fj3_flag_root_letters_values | |\n"
        "| §5f | L23026 | \"`--height` and `--time` are required (clap's missing-argument text, usage, exit 2)\" | (plan step V, lesson (a): the second required flag) `mr lost-or-stolen <N's strings> ms1@2 --held @0 --network testnet --height H`: exit 2, clap's missing-argument text naming `--time` (\"error: the following required arguments were not provided:\", then \"  --time <T>\") and not `--height`; nothing on stdout | F | FJ3 | fj3_flag_time_required | |\n"
        "| §5f | L23163 | \"a `--held` or `--destroyed` with no value\" | (plan step V, lesson (a): step 1's two flags) N, `ms1@2` with the tip and `--held` last, no value after it: exit 2, \"error: a value is required for '--held <seats>...' but none was supplied\"; N, `ms1@2 --held @0` with the tip and `--destroyed` last: exit 2, \"error: a value is required for '--destroyed <ITEM>' but none was supplied\"; nothing on stdout | F | FJ3 | fj3_flag_held_destroyed_need_value | |\n"
        "| §5f | L23016 | \"`--card` gives each other card of the chain, one card per value\" | (r1 M-13, plan decision: J1's `ChainArgs`, one value per flag) N, `ms1@2 --held @0 --card <A's strings> <AX's strings>`: exit 1, stderr holds \"mr: card 1: string \" and \"is a single-string card, not a chunk\" (AX's string is read as the positional card's); nothing on stdout; with `--card <A's strings> --card <AX's strings>`: exit 0 | F | FJ3 | fj3_flag_card_one_value | |\n")
    # ---- after `fj3_refuse_at87`.
    rep(TRACE,
        "| fj3_refuse_at87 | |\n",
        "| fj3_refuse_at87 | |\n"
        "| §5f | L23249 | \"a `--root-letters` letter that no card seat of any card given has\" | (plan step V, lesson (a): every card given) N with `--card <A's strings>`, `ms1@2 --held @0 --root-letters G`: exit 0, no \"mr: \" on stderr (G is A's seat @3); N alone, the same: exit 1, \"mr: `--root-letters`: letter G fills no seat of the cards given (their letters: B, C and F); copy the letters again from every line \\\"root … made letters …\\\" …\" | P | FJ3 | fj3_refuse_at87_every_card | |\n"
        "| §5f | L23165 | \"The positional values and `--held`'s (usage, exit 2; J3-OPEN Q5)\" | (plan step V, lesson (b): step 2's order) each exit 2, nothing on stdout: `mr lost-or-stolen ms1@2 --held 0,2` (no card): the `--held` value refusal with `0,2`; `ms1@2 --held none @0` (no card): \"mr: `--held none` names no seat: give it alone, or only the seats you hold\"; N, `ms1@2 --held none 0,2`: the value refusal with `0,2`; N, `ms1@2 --held @B`: the value refusal with `@B`; `stolen --held @0` (no card): \"mr: give the card's strings: …\"; N, `stolen --destroyed @1 --held @0`: the not-an-item refusal with `stolen`; N, `--destroyed wrong1 wrong2 --held @0`: the not-an-item refusal with `wrong2` (plain values before `--destroyed` values, plan decision V-D4); N, `@1 --destroyed @1 --held @0`: AT35 with `@1` (before the both-forms refusal); N, `ms1@2 --held NONE` and `ms1@2 --held @0,`: the value refusal with `NONE` and `@0,` (plan decision V-D3) | P | FJ3 | fj3_refuse_step2_order | |\n"
        "| §5f | L23160 | \"each step refuses before the next runs\" | (plan step V, lesson (b): the steps' order) `mr1qqqq ms1@2 --held 0,2`: exit 2, the `--held` value refusal (step 2 before step 3); `mr1qqqq ms1@2`: exit 1, the card's refusal (\"mr: the string has 4 symbols after mr1\"), no \"say which seats\" (step 3 before step 4); RN, `root`: exit 2, AT33, no \"needs `--root-letters`\" (step 4 before step 5); RN with `--card <X's strings>`, `root --held @0`: exit 2, AT34, no \"names no card given\" (step 5 before step 6); N with `--card <X's strings>`, `ms1@5 --held @0`: exit 1, the not-linked refusal, no \"has no seat @5\" (step 6 before step 7); N with `--card <A's strings> --card <AX's strings>`, `ms1@5 --held @0`: exit 1, AT74's warning, then \"mr: `ms1@5`: card <dN> has no seat @5; its seats are @0, @1 and @2\", in this order; N with `--card <S's strings> --card <A's strings> --card <AX's strings>`, `ms1@2 ms1@5 --held @0`: exit 1, AT74's warning, the retired-card warning for `ms1@2` (F, now H, <dS>), then the seat refusal for `ms1@5`, in this order | P | FJ3 | fj3_refuse_steps_order | |\n"
        "| §5f | L23212 | \"in the order the items were given, plain items first, then `--destroyed` items, then `--held`, then `--root-letters`\" | (plan step V, lesson (b); r1 M-3: item-major, plan decision V-D5) each exit 1, nothing on stdout: N, `--destroyed ms1@5 hot --held @0`: AT79 (plain first); N, `ms1@5 hot --held @0`: \"mr: `ms1@5`: card <dN> has no seat @5; its seats are @0, @1 and @2\"; N, `hot ms1@5 --held @0`: AT79; N, `--destroyed ms1@5 --held @0,@7`: the seat refusal for `ms1@5`; N, `ms1@2 --held @7 --root-letters K`: \"mr: `@7`: card <dN> has no seat @7; …\"; AH alone, `hot --held @9`: the addendum refusal with `hot` (first, before the `--held` seat); AH alone, `mk1@0 --held @9`: \"mr: `@9`: card <dAH> has no seat @9; its seats are @0, @1, @2 and @3\"; AH alone, `ms1@3 signer@0 --held @0`: the addendum refusal with `signer@0`; AH alone, `--destroyed signer@0 hot --held @0`: the addendum refusal with `hot`; AH alone, `signer@0 --held @0 --root-letters K`: the addendum refusal with `signer@0`; AH alone, `ms1@3 --held @0 --root-letters K`: AT87 with K, \"(their letters: B, D, G and J)\" | P | FJ3 | fj3_refuse_step7_order | |\n"
        "| §5f | L23183 | \"seat @<i> lives on while any plate or signer of it survives\" | (r2 M-5, run what you print) N, `ms1@2 --held @0` without the card: the backticked command of \"give the card's strings\", MR1_CARD filled with N's strings, ITEM with `ms1@2`, each \"…\" left out, `--held @0` added: exit 0; N, `--held @0 ms1@2`: the `--held` text, then `ms1@2 --held @0` (the items before it): exit 0; N, `--destroyed @1 --held @0`: AT35's two named carriers, `ms1@1` and `signer@1`, each run with `--destroyed`: exit 0; N, `@B --held @0`: AT86's `@0`, `ms1@0`, `signer@0`, each run: exit 0; HN, `ms1@<X0> --held @0` and `signer@2 --held @0`: each refusal's last backticked text is `hot`, and `hot --held @0`: exit 0; N, `hot --held @0`: AT79's last backticked text is `signer@<i>`, and `signer@0 --held @0`: exit 0; N, `ms1@5 --held @0`: \"its seats are @0, @1 and @2\", and `ms1@<i> --held @0` for each: exit 0 | P | FJ3 | fj3_refuse_remedies_run | |\n"
        "| §5f | L23032 | \"one letter A … P in either case (printed as a capital)\" | (plan step V, lesson (a)) N, `@k --held @0`: exit 1, AT86's first form with `@K` and K; N, `--destroyed @b --held @0`: exit 2, AT35's letter form with B (\"mr: `--destroyed @B`: … seed B lives on while any plate or signer of it survives\"); HS, `signer@e --held @0`: exit 0 | P | FJ3 | fj3_item_letter_either_case | |\n"
        "| §5f | L23065 | \"When the positional card is an addendum, which carries no bundle list (§5d), its hot seat and hot entry are its live base card's, when that card is given\" | (plan step V, decision V-D6: AT33 on an addendum) AH with `--card <HN's strings>`, `mk1@0` (no `--held`): exit 2, \"mr: say which seats' seeds you hold now, as a plate or on a signer of yours: `--held @<i>,@<j>` (this card's seats: @0 letter B, @1 letter D, @2 hot (its device, its own ms1 plate, or its parent seed) and @3 letter G), or `--held none`\"; AH alone, the same: the list \"@0 letter B, @1 letter D, @2 letter <X0> and @3 letter G\" | P | FJ3 | fj3_refuse_at33_addendum | |\n")
    # ---- after `fj3_out_at37`.
    rep(TRACE,
        "| fj3_out_at37 | |\n",
        "| fj3_out_at37 | |\n"
        "| §5f | L23076 | \"a seat given twice counts once\" | (plan step V, lesson (a); r2 N-1) N, `ms1@2 --held @1,@0,@1`: exit 0, \"you hold seats @0 and @1\" (ascending, once); HN, `ms1@0 --held @2 @0`: exit 0, \"you hold seats @0 and @2\" (the hot seat may be named) | O | FJ3 | fj3_out_at37_ascending_once | |\n"
        "| §5f | L23138 | \"the lines in step 7's order (plain items in the order given, then `--destroyed` items, then `--held` seats ascending), an item given twice once, and no line for a seat the live chain does not have\" | (review r3 M-5's `--held` half; lesson (c)) N positional with `--card <S's strings>` (S replaces @2 with H), `ms1@2 --held @0,@2`: exit 0; stderr holds, in this order, \"warning: card <dN> is retired: `ms1@2` names its seat @2's seed, F; the live chain's seat @2 is now H: if what you name is H's, run this again with the live card <dS> as the card and this one with `--card`\" and the same line with `--held @2` for `ms1@2`, and no other line holding \"is retired\" (@0 is B on both); the same cards, `--destroyed signer@2 ms1@2 ms1@2 --held @2`: the `ms1@2` line (once), the `signer@2` line, then the `--held @2` line, in this order, three lines holding \"is retired\"; (run what you print) S positional with `--card <N's strings>`, `ms1@2 --held @0,@2`: exit 0, no \"is retired\"; (the agreeing leg) N with `--card <R's strings>`, the same: exit 0, no \"is retired\"; (a dropped seat) N with `--card <RD's strings>` (RD: R's command over N's block 1 alone, no F key, no carol role, as `fj1_succ_room_dropped_top_seat`), the same: exit 0, no \"is retired\"; (r3 M-4, plan decision V-D7) N with `--card <A's strings> --card <SA's strings>`, `ms1@3 --held @0`: exit 1, \"mr: `ms1@3`: card <dN> has no seat @3; its seats are @0, @1 and @2\", no \"is retired\" | W | FJ3 | fj3_retired_seat_warning | |\n"
        "| §5f | L23150 | \"no line when the positional card has no hot seat: step 7 refuses `hot` there, AT79\" | (review r3 M-4's `hot` half; lesson (c)) N with `--card <S's strings>`, `hot --held @0`: exit 1, AT79, no stderr line holds \"is retired\"; AH positional with `--card <HN's strings> --card <HN1's strings>` (AH retired: its hot entry is its live base card HN1's, so the two hot children agree), `hot --held @0`: exit 0, no stderr line holds \"is retired\" | W | FJ3 | fj3_retired_hot_no_line | |\n")
    # ---- FOLLOWUPS (r1 N-4): the open-questions entry's title and What.
    rep(FU,
        "### `mr-fold-j3-open-questions` — fold J slice J3 spec: J3-OPEN Q1 to Q3, for the owner\n",
        "### `mr-fold-j3-open-questions` — fold J slice J3 spec: J3-OPEN Q1 to Q6, for the owner (ruled)\n")
    rep_in_entry(
        "mr-fold-j3-open-questions",
        "rec. C, the old-deposit clause).\n",
        "rec. C, the old-deposit clause). Q4 to Q6 were raised in the J3 "
        "review rounds; every question's ruling is under **Disposition** "
        "(the \"rec.\" above are the author's recommendations, not the "
        "rulings).\n")
    # ---- FOLLOWUPS: the deferred minors section V was given.
    rep_in_entry(
        "mr-fold-j3-spec-r1-deferred-minors",
        "- **Why deferred:**",
        "- **J3 plan, step V:** M-3 decided within the spec (step 7 reads "
        "each item in the order given, plain then `--destroyed`, the "
        "addendum bullet first over every item; plan decision V-D5; row "
        "`fj3_refuse_step7_order`); M-4 decided within the spec (§5f step 2 "
        "marks \"give the card's strings\" usage: exit 2, row "
        "`fj3_refuse_no_card`; §7's exit-2 list stays as frozen, a "
        "documentation Minor for the wording review); M-7 fixed (TRACE's "
        "fixture list names S1P and HN1, plan-owned edit); M-13 decided "
        "(`--card` is J1's `ChainArgs`, one card per flag; row "
        "`fj3_flag_card_one_value`); N-3 fixed (TRACE's header, plan-owned "
        "edit); N-4 fixed (`mr-fold-j3-open-questions`' title and **What**, "
        "plan-owned edit); M-1 left Minor (spec text only: an `@<i>` after "
        "`--held` is a held seat, as the same paragraph's `--held @0 @2` "
        "says, and AT37 prints the held list; rows `fj3_held_values`, "
        "`fj3_held_repeated_merges`).\n"
        "- **Why deferred:**")
    rep_in_entry(
        "mr-fold-j3-spec-r2-deferred-minors",
        "- **Why deferred:**",
        "- **J3 plan, step V:** M-5's parts for step V decided with row "
        "`fj3_refuse_remedies_run` (AT35's named carriers, step 2's \"give "
        "the card's strings and the items before it\" and its command, "
        "AT86's cold-seat and hot-child forms, the hot-seat refusal's "
        "`hot`, AT79's `signer@<i>`, the seat refusal's list); M-7 decided "
        "within the spec (a `--held` seat's <item> is `@<i>`, as TRACE's "
        "\"the same form for `@7`\"; plan decision V-D9; row "
        "`fj3_refuse_seat_out_of_range`).\n"
        "- **Why deferred:**")
    rep_in_entry(
        "mr-fold-j3-spec-r3-deferred-minors",
        "- **Why deferred:**",
        "- **J3 plan, step V:** M-4 decided within the spec (no warning "
        "line for a seat the positional card lacks, step 7's seat refusal "
        "answering it; no `hot` line when the positional card has no hot "
        "seat, AT79 answering it; plan decision V-D7; rows "
        "`fj3_retired_seat_warning`, `fj3_retired_hot_no_line`); M-5's "
        "`--held` warning half decided with row `fj3_retired_seat_warning` "
        "(the `--held @2` line).\n"
        "- **Why deferred:**")
```

## Check (run by this section's author)

See `V-green.md` *Machine checks*, item "plan-owned": `part_v` applied to
a scratch copy of `2abac883` (alone, then E300), then
`python3 scripts/trace-quote-check.py` (its output there) and
`grep -c '| FJ3 | fj3_' design/TRACE_mr_v0_1.md` before and after.
