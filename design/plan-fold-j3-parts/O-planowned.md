# Section O: plan-owned edits (TRACE, FOLLOWUPS)

For the lead's plan-owned commit. One function, `part_o`, in
`planowned.py`'s form (`rep`, `rep_in_entry`; each anchor occurs once at
`c54b294f`, where parts q, M, L and V are applied). It adds TRACE's
fixtures NB, BO, NAB, NT and NR (section O's rows' fixtures,
`fj3_common`'s `o_nb` … `o_nr`), section O's 13 new rows (each also in
`O-red.md` and in `O-green.md`'s *Rows homed here*, all homed O, author O,
file `fj3_los.rs`, Kind O), and one disposition line to each deferred-minor
entry this section was given. The row-text fix of
`fj3_compute_same_seed_across_cards` is E400 in `O-red.md`, not here.
Machine-checked by this section's author on a scratch copy of `c54b294f`
(*Check*, below).

The lead adds to `rows.md` (file `fj3_los.rs`, home O, author O):
`fj3_verdict_letters_tie`, `fj3_verdict_opening_forms`,
`fj3_verdict_sweep_order_ties`, `fj3_verdict_at40_forms`,
`fj3_out_list_joins`, `fj3_out_two_compromised_seats`,
`fj3_out_privacy_forms`, `fj3_out_at45_two_cards`, `fj3_out_at46_clauses`,
`fj3_out_at42_root_rerun`, `fj3_out_at42_item_kinds`, `fj3_out_o_order`,
`fj3_out_plain_and_destroyed_words`.

```python
def part_o():
    # ---- TRACE fixtures: section O's five (before RV's bullet).
    rep(TRACE,
        "- RV (review r4 I-1; J3 plan must-decide\n",
        "- NB, BO, NAB, NT and NR (the J3 plan's step O rows; `fj3_common`'s\n"
        "  `o_nb`, `o_bo`, `o_nab`, `o_nt`, `o_nr`): NA's command (its seat map,\n"
        "  keys and roles) over other blocks. NB: NA's first block alone (C's\n"
        "  path opens at height H + 1000). BO: one block, `template\n"
        "  wsh(or_d(pk(@0),and_v(v:pk(@1),and_v(v:after(1001000),older(52560)))))`,\n"
        "  `slots none`, `delta-blocks 52560` (C's path: height H + 1000 and 52560\n"
        "  blocks). NAB: BO's block (shape 0), then NA's second block (shape 1).\n"
        "  NT: one block, `template\n"
        "  wsh(or_d(pk(@0),and_v(v:pkh(@1),after(1950000000))))`, `slots none`,\n"
        "  `delta-seconds 31536000`, with `--accept-set-end` (C's path opens at\n"
        "  time 1,950,000,000, ≈ 2031-10-17). NR: one block, `template\n"
        "  wsh(or_d(pk(@0),and_v(v:pk(@1),older(4194979))))`, `slots none`, with\n"
        "  `--role carol=cosigner:C` in place of `--role bob=heir:C` (C's path: a\n"
        "  relative time lock of 675 units of 512 s, 4 days).\n"
        "- RV (review r4 I-1; J3 plan must-decide\n")
    # ---- TRACE rows (section O): the verdict's, after `fj3_verdict_root`.
    rep(TRACE,
        "| fj3_verdict_root | |\n",
        "| fj3_verdict_root | |\n"
        "| §5f | L23447 | \"the smallest minimal signing set within `T_c` of that path (ties: the lowest seat numbers), joined as a list\" | (plan step O, lesson (a): <letters>' tie and <what>'s \" or \" join of three) N, `signer@2 signer@1 signer@0 --held none`: \"EMERGENCY. Whoever holds the signer holding F or the signer holding C or the signer holding B can spend shape 0 now without anyone else: B and C together meet its threshold. Sweep shape 0 first.\", the next line \"Whoever holds the signer holding F or the signer holding C or the signer holding B can also spend shape 1 now: B alone meets its threshold.\" | O | FJ3 | fj3_verdict_letters_tie | |\n"
        "| §5f | L23370 | \"on the time axis, at time <t> (≈ <date>)\" | (plan step O, lesson (a): every opening and until form; plan decision O-D4) each `signer@1 --held @0`: NB, \"Not an emergency today. Whoever holds the signer holding C cannot spend any shape alone until height 1,001,000 (shape 0).\"; BO, the same with \"until height 1,001,000, and 52560 blocks after each deposit (shape 0).\"; NT, the same with \"until time 1,950,000,000 (≈ 2031-10-17) (shape 0).\"; NAB, the line after \"EMERGENCY. Whoever holds the signer holding C can spend every deposit to shape 1 older than 52560 blocks now without anyone else: C alone meets its threshold. Sweep shape 1 first.\" is \"Shape 0 opens to them at height 1,001,000, and 52560 blocks after each deposit.\"; NR, \"EMERGENCY. Whoever holds the signer holding C can spend every deposit to shape 0 older than 4 days now without anyone else: C alone meets its threshold. Sweep shape 0 first.\" | O | FJ3 | fj3_verdict_opening_forms | |\n"
        "| §5f | L23397 | \"then the card's order, then the shape number\" | (plan step O, lesson (b): the sweep order's tie across cards) HN1 positional with `--card <HN's strings>`, `signer@0 --held @1`: in this order, \"EMERGENCY. Whoever holds the signer holding B can spend shape 0 of card <dHN1> now without anyone else: B alone meets its threshold. Sweep shape 0 of card <dHN1> first.\", then \"Whoever holds the signer holding B can also spend shape 1 of card <dHN1> now: B alone meets its threshold.\", the same for shape 0 of card <dHN>, and for shape 1 of card <dHN>; \"sweep order: shape 0 of card <dHN1>, shape 1 of card <dHN1>, shape 0 of card <dHN> and shape 1 of card <dHN>\" | O | FJ3 | fj3_verdict_sweep_order_ties | |\n"
        "| §5f | L23515 | \"when the live chain's hot seat is a compromised seat because its parent seed is compromised, or `hot` is named plain\" | (plan step O, lesson (a): a letter item, and both triggers at once; plan decision O-D3) HS, `signer@E --held @0`: \"your hot wallet's seed is a child of E: sweep it first; it needs no other key\"; HN, `hot signer@0 --held @1`: exactly one line starts \"your hot wallet's seed\", and it is \"your hot wallet's seed is a child of B: sweep it first; it needs no other key\"; HN, `signer@0 --held @1`: that line right after \"Whoever holds the signer holding B can also spend shape 1 now: B alone meets its threshold.\", and \"sweep order: shape 0 and shape 1\" right after it (first among the actions) | O | FJ3 | fj3_verdict_at40_forms | |\n")
    # ---- TRACE rows (section O): the plain-item lines', after
    # `fj3_out_at49_at50_at51`.
    rep(TRACE,
        "| fj3_out_at49_at50_at51 | |\n",
        "| fj3_out_at49_at50_at51 | |\n"
        "| §5f | L23414 | \"in AT38 and AT39, and as a list\" | (plan step O, lesson (a): the list join of three) N, `signer@2 signer@1 signer@0 --held none`: \"Treat as stolen (recommended): take no address from shapes <idN0> and <idN1>, label every copy of every card of this set (below), sweep in the order above, then make a successor replacing seats @0, @1 and @2\"; \"journal: DATE: the signer holding F, the signer holding C and the signer holding B reported missing or taken; treated as stolen (or: not treated as stolen, because REASON); seats @0, @1 and @2 compromised; shapes <idN0> and <idN1> stopped\"; \"Was anything else stored with the signer holding F, the signer holding C and the signer holding B? Name it too: …\" (AT51 whole) | O | FJ3 | fj3_out_list_joins | |\n"
        "| §5f | L23565 | \"one line per compromised seat, ascending\" | (plan step O; r2 N-1: two seats, \"@0 and @2\"; lesson (a): AT45's <ids> per seat) N, `signer@2 ms1@0 --held @1`: AT41 \"… take no address from shapes <idN0> and <idN1>, … then make a successor replacing seats @0 and @2\"; then, in this order and adjacent, \"COMPROMISED SEAT @0 (letter B) <date>: take no address from shapes <idN0> and <idN1>\", \"COMPROMISED SEAT @2 (letter F) <date>: take no address from shapes <idN0>\" and \"journal: DATE: the signer holding F and the ms1 plate of B reported missing or taken; treated as stolen (or: not treated as stolen, because REASON); seats @0 and @2 compromised; shapes <idN0> and <idN1> stopped\" | O | FJ3 | fj3_out_two_compromised_seats | |\n"
        "| §5f | L23562 | \"every seat for a `card` of a card carrying the Pubkeys TLV\" | (plan step O, lesson (a): the Pubkeys card, and three items' <exposed>; plan decision O-D7) UK, `card --held @0`: \"This is privacy only: whoever holds a card copy sees the templates and every seat's xpub, so every address and balance; no key that spends is exposed. Optionally make a successor with new rounds for seats @0, @1 and @2: see `mr procedure a-card-copy-or-an-mk1-plate-copy-is-lost-or-stolen`\"; N, `card mk1@2 journal --held @0`, in this order: \"This is privacy only: whoever holds a card copy, an mk1 plate of seat @2 and the journal sees the templates, seat @2's xpub, and with a card every address and balance of the shapes that use it and your kits and funds as you wrote them; no key that spends is exposed. Optionally make a successor with new rounds for seats @2: see `mr procedure a-card-copy-or-an-mk1-plate-copy-is-lost-or-stolen`\", then AT42's \"nothing moves; write it in the journal\" line for a card copy, an mk1 plate of seat @2 and the journal | O | FJ3 | fj3_out_privacy_forms | |\n"
        "| §5f | L23569 | \"the shapes on every card given that use a seat in that card's `T_c` filled by the same seed\" | (plan step O, lesson (a): <ids> across two cards, each once; plan decisions O-D2, O-D8) S positional with `--card <N's strings>`, `ms1@0 --held @1` (S's shape 1 has N's shape 1's id, S's shape 0 not N's shape 0's): \"COMPROMISED SEAT @0 (letter B) <date>: take no address from shapes <idS0>, <idS1> and <idN0>\", and AT41 with the same <ids>; HN1 positional with `--card <HN's strings>`, `signer@0 --held @1` (HN1's shape 0 has HN's shape 0's id): \"COMPROMISED SEAT @0 (letter B) <date>: take no address from shapes <idHN1_0>, <idHN1_1> and <idHN1>\" and \"COMPROMISED SEAT @2 (letter <X1>) <date>: take no address from shapes <idHN1_1> and <idHN1>\" (<idHN1_k> HN1's shape k's id) | O | FJ3 | fj3_out_at45_two_cards | |\n"
        "| §5f | L23576 | \"is left out when <list> is empty, review r1 I-3\" | (plan step O, lesson (a): each clause rule; plan decision O-D5) N, `ms1@2 --held @0`: \"journal: DATE: the ms1 plate of F reported missing or taken; treated as stolen (or: not treated as stolen, because REASON); seats @2 compromised; shapes <idN0> stopped\"; N positional with `--card <S's strings>`, the same: \"journal: DATE: the ms1 plate of F reported missing or taken; treated as stolen (or: not treated as stolen, because REASON); shapes <idN0> stopped\" and AT41's empty-<list> form \"Treat as stolen (recommended): take no address from shapes <idN0> and sweep in the order above; no seat of the live chain uses the ms1 plate of F, so no successor is needed\"; N, `card --held @0`: \"journal: DATE: a card copy reported missing or taken; treated as stolen (or: not treated as stolen, because REASON)\" | O | FJ3 | fj3_out_at46_clauses | |\n"
        "| §5f | L23548 | \"keep the root plate as lost only if you saw it destroyed: then run again with `--destroyed root`, and act now\" | (plan step O; r1 M-5, run what you print) RN, `root --root-letters B,D --held @0`: AT42's `root` line's one backticked text is `--destroyed root`; that run with it appended: exit 2, \"mr: `root` is named both plain and with `--destroyed`: name it once, plain unless you know it was destroyed\", nothing on stdout; with it in place of `root`: exit 0, and no line starts \"EMERGENCY\", \"Not an emergency\", \"Treat as stolen\", \"If you are certain\" or \"COMPROMISED SEAT\" | O | FJ3 | fj3_out_at42_root_rerun | |\n"
        "| §5f | L23534 | \"AT42, one line per plain item, in the order given\" | (plan step O, lesson (a): the `@<i>` and letter forms; run what you print) N, `@1 journal mk1@1 --held @0`, in this order: \"If you are certain no one has seed C: engrave a new ms1 plate of C from a signer that shows its words, or make a successor when convenient\", \"If you are certain no one has the journal: nothing moves; write it in the journal\", \"If you are certain no one has an mk1 plate of seat @1: nothing moves; write it in the journal\", and no line starts \"This is privacy only\"; HS, `ms1@E signer@E --held @0`, in this order: \"If you are certain no one has the ms1 plate of E: engrave a new ms1 plate of E from a signer that shows its words, or make a successor when convenient\", then the `signer@<i>` form with E; its `mr procedure restoring-from-the-root-plate` run: exit 0 | O | FJ3 | fj3_out_at42_item_kinds | |\n"
        "| §5f | L23410 | \"each line on stdout, in this order, each when its condition holds\" | (plan step O, lesson (b): the order of step O's lines) HN, `signer@0 --held @1`: the first lines starting \"EMERGENCY.\", \"Whoever holds the signer holding B can also spend\", \"your hot wallet's seed\", \"sweep order:\", \"Treat as stolen\", \"If you are certain\", \"COMPROMISED SEAT @0\", \"COMPROMISED SEAT @2\", \"journal: DATE: the signer holding B reported missing or taken\", AT49 and \"Was anything else stored with\" stand in this order, and the last line is AT51 (\"Was anything else stored with the signer holding B? Name it too: …\") | O | FJ3 | fj3_out_o_order | |\n"
        "| §5f | L23430 | \"The verdict, leading (walk J-E1), when a plain item is given\" | (plan step O, lesson (a): plain against `--destroyed` items; plan decisions O-D9, O-D10) N, `--destroyed ms1@0 --held @0`: no line starts \"EMERGENCY\", \"Not an emergency\", \"Treat as stolen\", \"This is privacy only\", \"If you are certain\", \"COMPROMISED SEAT\", \"Everything stored\" or \"sweep order:\", no line holds \"reported missing or taken\", and the last line is \"Was anything else stored with the ms1 plate of B? Name it too: …\"; N, `ms1@2 --destroyed ms1@0 --held @0`: \"Not an emergency today. Whoever holds the ms1 plate of F cannot spend any shape alone.\", AT46's plain line \"journal: DATE: the ms1 plate of F reported missing or taken; treated as stolen (or: not treated as stolen, because REASON); seats @2 compromised; shapes <idN0> stopped\", and the last line \"Was anything else stored with the ms1 plate of F and the ms1 plate of B? Name it too: …\"; N, `ms1@2 --destroyed ms1@0 --destroyed signer@0 --held @1` (@0 gone, @2 compromised): AT41 \"… then make a successor replacing seats @2\" and AT46 \"… seats @2 compromised; shapes <idN0> stopped\" | O | FJ3 | fj3_out_plain_and_destroyed_words | |\n")
    # ---- FOLLOWUPS: the deferred minors section O was given.
    rep_in_entry(
        "mr-fold-j3-spec-r1-deferred-minors",
        "- **Why deferred:**",
        "- **J3 plan, step O:** M-5 left Minor and pinned (AT42's `root` line "
        "is built as written; followed literally, \"run again with "
        "`--destroyed root`\" appended is the both-forms refusal, exit 2, "
        "naming the fix, and in place of `root` it runs; row "
        "`fj3_out_at42_root_rerun`; the wording, \"in place of `root`\", is "
        "the wording review's); M-14 left Minor (AT45's per-shape label is "
        "built as written; §7a step (0)'s card-wide label is step K's; both "
        "safe; owning phase the wording review); N-5 left Minor (AT46's "
        "destroyed form is step G's, built as written; the wording review, "
        "WORDING_REVIEW J3-WI4); the ungraded design concern (AT50's \"assumed "
        "safe\" on a `root` run) is the owner's: the plan builds AT50 as "
        "written (step G) and decides nothing for it.\n"
        "- **Why deferred:**")
    rep_in_entry(
        "mr-fold-j3-spec-r2-deferred-minors",
        "- **Why deferred:**",
        "- **J3 plan, step O:** N-1 decided within the spec (§5d's join: "
        "\"@0 and @2\"; AT41's and AT46's <list> and AT45's two lines, row "
        "`fj3_out_two_compromised_seats`).\n"
        "- **Why deferred:**")
    rep_in_entry(
        "mr-fold-j3-at46-as-counted",
        "- **Why deferred:**",
        "- **J3 plan, step O:** nothing to do in the build: the line is "
        "AT46's destroyed form (step G), built as written; the \"(as "
        "counted)\" wording stays with the wording review.\n"
        "- **Why deferred:**")
```

## Check (run by this section's author)

See `O-green.md` *Machine checks*, item "plan-owned".
