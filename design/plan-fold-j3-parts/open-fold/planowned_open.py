#!/usr/bin/env python3
"""J3-PLAN-OPEN answers' fold: the plan-owned spec, TRACE, FOLLOWUPS and
WORDING_REVIEW edits (the fold's first commit).

Usage: python3 planowned_open.py <repo root>   (the plan branch's worktree)
Each edit replaces one text that must occur exactly once.
"""
import pathlib
import sys

R = pathlib.Path(sys.argv[1])
SPEC, TRACE, FU, WR = (R / "design" / n for n in
                       ("SPEC_refugium_mr1.md", "TRACE_mr_v0_1.md", "FOLLOWUPS.md", "WORDING_REVIEW.md"))


def rep(p, old, new, cnt=1):
    s = p.read_text()
    if s.count(old) != cnt:
        sys.exit(f"{p.name}: {s.count(old)} occurrences of {old[:110]!r}")
    p.write_text(s.replace(old, new))


# ======================= SPEC =======================
# Q1
rep(SPEC, """  card is given (else step 7 refuses every item that needs that card;
  J3-OPEN Q6). A seat is **named** when a
""", """  card is given (else step 7 refuses every item that needs that card;
  J3-OPEN Q6). An addendum given with `--card` takes its live base
  card's hot seat and hot entry the same way, when that card is given,
  and none otherwise (plan-owned erratum, J3-PLAN-OPEN Q1, option A):
  `create` refuses every addendum shape on the hot seat (§3 *Shapes*;
  §5d *An addendum's bundle list and hot flags*, chain-wide rule 8 and
  check 4), so no shape of an addendum uses it and nothing the verb
  prints depends on it. A seat is **named** when a
""")
# Q2
rep(SPEC, """   - a seat ITEM or a `--held` seat naming no card seat of it: "`<item>`:
""", """   - a seat ITEM, an `mk1@<i>` item (plain or with `--destroyed`;
     plan-owned erratum, J3-PLAN-OPEN Q2, option B) or a `--held` seat
     naming no card seat of it: "`<item>`:
""")
# Q3
rep(SPEC, """> numbering" says; the `script:` line, the `member @<j> = card @<i>`
> lines, the descriptor and the policy are unchanged (review r4 I-2;""", """> numbering" says; the `member @<j> = card @<i>` lines, the descriptor
> and the policy are unchanged, and (14)'s mapping covers `member`'s
> `script:` line too (plan-owned erratum, J3-PLAN-OPEN Q3, option B)
> (review r4 I-2;""")
rep(SPEC, """> table and cost lines of an addendum's shape 0; `member`'s `script:`
> line is unchanged, as (13) says; rows""", """> table and cost lines of an addendum's shape 0; and `member`'s
> `script:` line (plan-owned erratum, J3-PLAN-OPEN Q3, option B); rows""")
# Q9: Build impact (10)
rep(SPEC, """> (10) mr-codec `handout::destination_rule`: its (b) and (c) lines as §5f
> gives them; row `fj3_destination_rule_lines`;""", """> (10) mr-codec `handout::destination_rule`: its (b) and (c) lines as §5f
> gives them (plan-owned erratum, J3-PLAN-OPEN Q9, option B+: its header,
> (a) and (b) as §5f quotes them); row `fj3_destination_rule_lines`;""")
# Q7: Build impact (1)
rep(SPEC, """> missing-argument text, answers a run whose every value follows
> `--held`), `--root-letters`,
> `--height`, `--time`, the global `--network`; no `--accept-tip`); rows""", """> missing-argument text, answers a run whose every value follows
> `--held`), `--root-letters`, `--sibling` (plan-owned erratum,
> J3-PLAN-OPEN Q7, option C+),
> `--height`, `--time`, the global `--network`; no `--accept-tip`); rows""")
# Q7: Invocation
rep(SPEC, """  mr lost-or-stolen <mr1 strings and ITEMs>… [--card <mr1> …]
                    [--destroyed ITEM …] [--root-letters <L>,<L>…]
                    [--held <seats>…|none] --height H --time T
""", """  mr lost-or-stolen <mr1 strings and ITEMs>… [--card <mr1> …]
                    [--sibling <mr1> …] [--destroyed ITEM …]
                    [--root-letters <L>,<L>…]
                    [--held <seats>…|none] --height H --time T
""")
rep(SPEC, """  still marks seats root-made (for AT50 and AT47's part 1b).
""", """  still marks seats root-made (for AT50 and AT47's part 1b).
- **`--sibling <mr1>`** (plan-owned erratum, J3-PLAN-OPEN Q7, option
  C+): an `mr1` card of another set of yours on these origin paths, one
  card per value as `--card` gives one (a chunked card's strings in that
  one value); it may be repeated. The verb reads it only for the letters
  it names (AT47's *Letters*): it is not a card of this chain, is not
  analysed, is not in <chain flags>, and no check of steps 6 and 7 reads
  it; a card of this chain given as `--sibling` changes nothing. Give it
  the cards the command's "…" will take as `--sibling` (§5d *What "…"
  stands for*), so that `create` finds every letter fresh (§5d *Fresh
  letters* counts a `--sibling` card's letters); an md1 card names no
  letter and goes to `create` only.
""")
rep(SPEC, """   a missing `--height` or `--time`, a `--held` or `--destroyed` with no
   value, an invalid `--root-letters` value.
2. The positional values and `--held`'s (usage, exit 2; J3-OPEN Q5):""", """   a missing `--height` or `--time`, a `--held` or `--destroyed` with no
   value, an invalid `--root-letters` value, a `--sibling` value that is
   no `mr1` string (the card-argument text; J3-PLAN-OPEN Q7).
2. The positional values and `--held`'s (usage, exit 2; J3-OPEN Q5):""")
rep(SPEC, """3. Read every card: the positional card, then each `--card`; each
   refused as today when it does not decode, naming its value position
   (exit 1).""", """3. Read every card: the positional card, then each `--card`, then each
   `--sibling` value (J3-PLAN-OPEN Q7); each refused as today when it
   does not decode, naming its value position (exit 1), a `--sibling`
   value with "sibling <k>: " in place of "card <n>: ", <k> its place
   among the `--sibling` values from 1.""")
rep(SPEC, """  ascending, takes the lowest letter that no card given to this run
  names (in a seat map or a bundle-list entry) and that no earlier seat""", """  ascending, takes the lowest letter that no card given to this run,
  `--sibling` cards included (J3-PLAN-OPEN Q7), names (in a seat map or
  a bundle-list entry) and that no earlier seat""")
rep(SPEC, """  fewer letters are free than the step needs, AT17 (§5d, with §5e's way
  out) replaces everything AT47 prints after "next:", with "for <what>\"""", """  fewer letters are free than the step needs, AT17 (§5d, with §5e's way
  out; the letters it lists as in use count the `--sibling` cards' too)
  replaces everything AT47 prints after "next:", with "for <what>\"""")
rep(SPEC, """  2. on a live base card without the path convention: "this card has no
     path convention: its successor is a full move, every seat at a new
     round";
  3. per seat `@<i>` of <R> but `@<h>`, ascending: "seat @<i>: \"""", """  2. on a live base card without the path convention: "this card has no
     path convention: its successor is a full move, every seat at a new
     round";
  2a. when line 3 or 4 prints and this run was given no `--sibling`
     (plan-owned erratum, J3-PLAN-OPEN Q7, option C+; before the first
     new seed's line, so that it is read before any seed is made): "these
     letters leave out only what the cards given to this run name: if you
     have another card on these origin paths (one the command below takes
     as `--sibling`), run this again with each such card as `--sibling`
     before you make any seed";
  3. per seat `@<i>` of <R> but `@<h>`, ascending: "seat @<i>: \"""")
rep(SPEC, """- `mr lost-or-stolen <mr1>… [ITEM …] [--card <mr1> …] [--destroyed ITEM
  …] [--root-letters <L>,<L>…] [--held <seats>…|none] --height H --time
  T` (fold J, slice J3; owner, walk J-A2, J-E8) — triage""", """- `mr lost-or-stolen <mr1>… [ITEM …] [--card <mr1> …] [--sibling <mr1>
  …] [--destroyed ITEM …] [--root-letters <L>,<L>…] [--held <seats>…|none]
  --height H --time T` (fold J, slice J3; owner, walk J-A2, J-E8;
  `--sibling`: J3-PLAN-OPEN Q7) — triage""")
# Q6
rep(SPEC, """    - the seat gone, or named plain: no line (AT43, AT41 cover it);
""", """    - the seat gone, its seed with no carrier left (*Carriers*; the hot
      seat whose parent has none: AT47's H-N or H-S line replaces the
      parent), or named plain: no line (AT43, AT41 cover it; plan-owned
      erratum, J3-PLAN-OPEN Q6, option A);
""")
# Q8
rep(SPEC, """the fewest such seats that, with <U>, sign a path whose opening is now,
in card seats, in the form `member --for-spend`'s shortfall text uses:
one set's letters
joined as a list, several alternatives joined by " or " (§7 `member`).""", """the fewest such seats that, with <U>, sign a path whose opening is now,
in card seats: each set's letters joined as a list (§5d's join: "B and
C", "B, C and F"), and, when several sets of that fewest size sign such
a path, the sets in ascending order of their card seats (compared seat
by seat, lowest first) joined by " or " (plan-owned erratum,
J3-PLAN-OPEN Q8, option A).""")
# Q9
rep(SPEC, """successor's command (AT47). `member --compromised --for-spend` prints
the destination rule's (b) and (c) lines (`handout::destination_rule`)
as: "  (b) a member of this card's successor (`mr lost-or-stolen` with
`hot` prints its command), once it is in every kit, in a shape that
replaces a swept one or a shape it carries over, where such a path is
open (take it with `mr address` on the successor)" and "  (c) when""", """successor's command (AT47). `member --compromised --for-spend` prints
the destination rule's header, (a), (b) and (c) lines
(`handout::destination_rule`; plan-owned erratum, J3-PLAN-OPEN Q9,
option B+: the header, (a) and (b) hold for a stolen seed as for a lost
hot device) as: "destination (§7a): never a member of a compromised
card; always a place where a path of your own cold keys is open from
the moment the funds arrive and no key of the lost device or of a
compromised seed can spend, in this order:", "  (a) a member of
another card already in every kit on which no compromised seed (a
stolen one, or a child that was ever on the lost device, or on any
device or cloud backup synced with it) fills any seat, and such a path
is open (take it with `mr address` on that card, every receive
guardrail on)", "  (b) a member of this card's successor (`mr
lost-or-stolen`, given every item that is lost or stolen, prints its
command), once it is in every kit, in a shape that replaces a swept one
or a shape it carries over, where such a path is open (take it with `mr
address` on the successor)" and "  (c) when""")
print("spec: ok")

# ======================= TRACE =======================
def trow(name):
    """The one TRACE line holding row `name`."""
    s = TRACE.read_text()
    ls = [l for l in s.split("\n") if l.endswith(f"| FJ3 | {name} | |")]
    if len(ls) != 1:
        sys.exit(f"TRACE: {len(ls)} rows {name}")
    return ls[0]


def trep(name, old, new, cnt=1):
    line = trow(name)
    if line.count(old) != cnt:
        sys.exit(f"TRACE {name}: {line.count(old)} of {old[:90]!r}")
    rep(TRACE, line, line.replace(old, new))


def tafter(name, new_rows):
    line = trow(name)
    rep(TRACE, line + "\n", line + "\n" + "".join(r + "\n" for r in new_rows))


HINT = "these letters leave out only what the cards given to this run name: if you have another card on these origin paths (one the command below takes as `--sibling`), run this again with each such card as `--sibling` before you make any seed"
L2A = 'line 2a ("these letters leave out only what the cards given to this run name: …")'
# Q2
trep("fj3_refuse_seat_out_of_range", "N, `ms1@2 --held @0,@7`: exit 1, the same form for `@7`",
     "N, `ms1@2 --held @0,@7`: exit 1, the same form for `@7`; N, `mk1@7 --held @0` and N, `--destroyed mk1@7 --held @0` (J3-PLAN-OPEN Q2, B): exit 1, \"mr: `mk1@7`: card <dN> has no seat @7; its seats are @0, @1 and @2\", nothing on stdout")
# Q3
trep("fj3_member_renumbered_member_lines", "(13)'s `script:` line unchanged)", "and the `script:` line in card seats, J3-PLAN-OPEN Q3, B)")
trep("fj3_member_renumbered_member_lines", '"shape 1: script: wsh(and_v(v:pkh(@2),after(1051560)))"', '"shape 1: script: wsh(and_v(v:pkh(@1),after(1051560)))"')
# Q6
trep("fj3_hot_gone_three_conditions", "(E has no carrier left: J3 plan candidate question G-Q1, option A)",
     "(E has no carrier left: §5f AT50's second form, J3-PLAN-OPEN Q6, A)")
# Q9
trep("fj3_destination_rule_lines", "\"a member of this card's successor (`mr lost-or-stolen` with `hot` prints its command)\"",
     "\"a member of this card's successor (`mr lost-or-stolen`, given every item that is lost or stolen, prints its command)\"")
trep("fj3_destination_rule_lines", "its destination rule's (b) and (c) lines are §5f's, its other lines unchanged",
     "its destination rule's header, (a), (b) and (c) lines are §5f's (J3-PLAN-OPEN Q9, B+), its other lines unchanged")
# Q7: the verb's flag list
trep("fj3_flag_verb_listed", "lists `--card`, `--destroyed`, `--root-letters`, `--held`,",
     "lists `--card`, `--destroyed`, `--root-letters`, `--sibling <mr1>` (J3-PLAN-OPEN Q7), `--held`,")
# Q7: line 2a in AT47's exact blocks
trep("fj3_at47_text_carry_over", 'the lines "next:", "seat @2: fresh letter A:', f'the lines "next:", {L2A}, "seat @2: fresh letter A:')
trep("fj3_at47_hs_text", 'HN, `signer@0 --held @1`: "seat @0: fresh letter A: …"', 'HN, `signer@0 --held @1`: line 2a, "seat @0: fresh letter A: …"')
trep("fj3_at47_hn_text", 'HS, `signer@E --held @0,@1`: "next:", "the hot seat', 'HS, `signer@E --held @0,@1`: "next:", line 2a, "the hot seat')
trep("fj3_at47_root_line", 'RN, `root --root-letters B,D --held @0`: "seat @0: fresh letter C:', 'RN, `root --root-letters B,D --held @0`: line 2a, "seat @0: fresh letter C:')
trep("fj3_at47_part1b_without_root", '<R> = @0, the letter is A ("seat @0: fresh letter A: …")', '<R> = @0, the letter is A (line 2a, then "seat @0: fresh letter A: …")')
trep("fj3_at47_room_successor", 'U, `ms1@0 --held @1`: line 2; AT76', 'U, `ms1@0 --held @1`: line 2, then line 2a, then line 3; AT76')
trep("fj3_at47_r_sources", 'after "next:" exactly "seat @0: fresh letter A:', 'after "next:" exactly line 2a, "seat @0: fresh letter A:')
trep("fj3_at47_r_sources", '(both): exactly the @0 line', '(both): exactly line 2a, the @0 line')
trep("fj3_at47_fate_triggers", 'the first line after "next:" is "the hot seat\'s new parent seed', 'the first two lines after "next:" are line 2a and "the hot seat\'s new parent seed')
trep("fj3_at47_fate_triggers", 'after "next:" exactly H-K\'s hot line', 'after "next:" exactly (no line 2a: no line 3 or 4) H-K\'s hot line')
trep("fj3_at47_root_line_conditions", 'condition (ii) fails): after "next:" exactly "seat @0:', 'condition (ii) fails): after "next:" exactly line 2a, "seat @0:')
trep("fj3_at47_root_line_conditions", 'condition (iii) fails): exactly "seat @0:', 'condition (iii) fails): exactly line 2a, "seat @0:')
trep("fj3_at47_chain_flags", 'after "next:" exactly "seat @1: fresh letter A: …"', 'after "next:" exactly line 2a, "seat @1: fresh letter A: …"')
# Q7: the new rows
tafter("fj3_flag_card_one_value", [
    "| §5f | L23214 | \"a `--sibling` value that is no `mr1` string\" | (plan, J3-PLAN-OPEN Q7, C+: steps 1 and 3 for `--sibling`) N, `ms1@2 --held @0 --sibling foo`: exit 2, stderr holds \"a card argument is not an mr1 string\"; N, `ms1@2 --held @0 --sibling mr1xyz`: exit 1, a stderr line beginning \"mr: sibling 1: \", nothing on stdout | F | FJ3 | fj3_flag_sibling_values | |",
])
tafter("fj3_at47_root_line_hot_parent", [
    "| §5f | L23681 | \"`--sibling` cards included\" | (plan, J3-PLAN-OPEN Q7, C+: AT47's letters fresh of the `--sibling` cards) N, `ms1@2 --held @0 --sibling \"<SB's strings>\"`: exit 0; stdout has the lines \"seat @2: fresh letter D: choose word 1 from D's words (copy … divide), and dice or pills for the rest\" and \"seat @2 (letter D): export its key at m/270028'/1'/34'\", and no line 2a; (run what you print) its command with KEY = D2r1, WORD1 = D1 and \"…\" = `--keys @0=B0r0 @1=C1r0 --role alice=creator:B --role bob=heir:C --role carol=cosigner:D --hot-cold-seed --sibling \"<SB's strings>\" --height H --time T`: exit 0, \"seat @2: letter D replaces F, round 1: a new seed (seed replacement)\"; N, `ms1@2 --held @0` (no `--sibling`): \"seat @2: fresh letter A: …\", and its command with KEY = A2r1, WORD1 = A1, `carol=cosigner:A` and the same \"…\": exit 1, stderr holds \"mr: seed letter A at seat @2 is already used by card <dSB> given to this run: \", no \"card digest:\" | P | FJ3 | fj3_at47_sibling_letter | |",
    f"| §5f | L23700 | \"{HINT}\" | (plan, J3-PLAN-OPEN Q7, C+: AT47's line 2a and its condition) N, `ms1@2 --held @0`: AT47's first line after \"next:\" is line 2a, and the line after it starts \"seat @2: \"; N, `ms1@2 --held @0 --sibling \"<N's strings>\"` (a chain card as `--sibling` changes nothing): \"seat @2: fresh letter A: …\", no line 2a; HN, `hot --held none` (no line 3 or 4): \"next:\", no line 2a | O | FJ3 | fj3_at47_sibling_hint | |",
])
# Q8
tafter("fj3_at48_r_empty_destroyed_rerun", [
    "| §5f | L23841 | \"each set's letters joined as a list\" | (plan, J3-PLAN-OPEN Q8, A: <letters> with several sets of the fewest size; a codec row, plan decision D8) `mr_codec::lost_text::h_letters` of the sets {1, 2} and {1, 3} with the seat letters B, C, D, F (1, 2, 3, 5) is \"C and D or C and F\"; of {0, 1, 2} and {0, 1, 3} is \"B, C and D or B, C and F\" | O | FJ3 | fj3_at48_letters_alternatives | |",
])
# Q7: fixture SB
rep(TRACE, """  `--seeds "<seed B's words>" "<seed C's words>" "<seed F's
  words>"`.

**Rows J3 changes**""", """  `--seeds "<seed B's words>" "<seed C's words>" "<seed F's
  words>"`.
- SB (J3-PLAN-OPEN Q7, C+; rows `fj3_at47_sibling_letter`,
  `fj3_at47_sibling_hint`): a first card of another set on N's origin
  paths, `mr create --network testnet --shapes <J1's template>
  --seat-map A,K --keys @0=A0r0 @1=K1r0 --role alice=creator:A,K
  --sibling "<N's strings>"` with the tip; `<dSB>` its digest.

**Rows J3 changes**""")
print("trace: ok")

# ======================= FOLLOWUPS =======================
rep(FU, """  - **Freeze (r4):** the J3 spec is frozen after review r4;""", """  - **J3-PLAN-OPEN Q2** (option B; plan-owned erratum, §5f step 7): mr-cli `lost-or-stolen` step 7 refuses an `mk1@<i>` item, plain or with `--destroyed`, that names no card seat of the positional card, with the seat refusal's text; row `fj3_refuse_seat_out_of_range` (its `mk1@7` legs): `owed-to-build`.
  - **J3-PLAN-OPEN Q3** (option B; plan-owned erratum, Build impact (13) and (14)): mr-cli `member`'s `script:` line in card seats on a shape k ≥ 1 (`CardShape::in_card_seats`, as its other member lines); row `fj3_member_renumbered_member_lines` (leg 1, "pkh(@1)"): `owed-to-build`.
  - **J3-PLAN-OPEN Q7** (option C+; plan-owned errata, §5f *Invocation*, *`--sibling`*, steps 1 and 3, AT47's *Letters* and line 2a, §7's entry): mr-cli `lost-or-stolen --sibling <mr1>` (repeatable, one card per value, read at step 3 with "sibling <k>: "), AT47's letters fresh of the `--sibling` cards, and AT47's line 2a (before the first new seed's line, when line 3 or 4 prints and no `--sibling` is given); rows `fj3_flag_sibling_values`, `fj3_at47_sibling_letter`, `fj3_at47_sibling_hint`, and each AT47 row whose block pins line 2a: `owed-to-build`.
  - **J3-PLAN-OPEN Q7, the manual** (toolkit `docs/manual/src/40-cli-reference/45-mr.md`, with item (11)): `mr lost-or-stolen`'s `--sibling <mr1>` row and paragraph, steps 1 and 3, AT47's letters and line 2a: `owed-to-build`.
  - **J3-PLAN-OPEN Q9** (option B+; plan-owned erratum, §5f *The hot-device recipe per shape*, Build impact (10)): mr-codec `handout::destination_rule`'s header, (a) and (b) worded for a stolen seed as for a lost hot device ("no key of the lost device or of a compromised seed can spend"; "no compromised seed (a stolen one, or a child that was ever on the lost device, …) fills any seat"; "(`mr lost-or-stolen`, given every item that is lost or stolen, prints its command)"), with the golden re-pins `m11_golden_member` and `m11_golden_pinned_constants` and `m14_regtest_hot_lost_step4`'s (b) literal; row `fj3_destination_rule_lines` (header, (a) and (b) legs): `owed-to-build`.
  - **Freeze (r4):** the J3 spec is frozen after review r4;""")
rep(FU, """- **J3 plan, step S:** A2 built as written and asked: candidate question S-Q1""", """- **J3-PLAN-OPEN answers (2026-10-18, the answers' fold; `design/PLAN_build_fold-j3.md` §3.2):** A2 decided J3-PLAN-OPEN Q7, option C+ (`mr lost-or-stolen --sibling`, AT47's letters fresh of the `--sibling` cards, line 2a's hint before the first new seed's line); its build lines are `mr-fold-j3-build`'s two J3-PLAN-OPEN Q7 lines (closed by GREEN S, and by the toolkit PR for the manual).
- **J3 plan, step S:** A2 built as written and asked: candidate question S-Q1""")
rep(FU, """- **J3 plan, step K:** the I-4 note re-graded Important with r4 M-3 (the advice lens on (b)'s new parenthetical: after a seed theft on a card with a hot seat,""", """- **J3-PLAN-OPEN answers (2026-10-18, the answers' fold):** the I-4 note decided J3-PLAN-OPEN Q9, option B+ (the destination rule's header, (a) and (b) worded for a stolen seed too; plan-owned erratum in §5f *The hot-device recipe per shape*); its build line is `mr-fold-j3-build`'s J3-PLAN-OPEN Q9 line (closed by GREEN K).
- **J3 plan, step K:** the I-4 note re-graded Important with r4 M-3 (the advice lens on (b)'s new parenthetical: after a seed theft on a card with a hot seat,""")
rep(FU, """- **J3 plan, step K:** M-3 re-graded Important (r3's I-4 note, above;""", """- **J3-PLAN-OPEN answers (2026-10-18, the answers' fold):** M-3 decided J3-PLAN-OPEN Q9, option B+ (with r3's I-4 note); its build line is `mr-fold-j3-build`'s J3-PLAN-OPEN Q9 line (closed by GREEN K).
- **J3 plan, step K:** M-3 re-graded Important (r3's I-4 note, above;""")
s = FU.read_text()
i = s.index("### `mr-fold-j3-audit-unreached-readers`")
j = s.index("\n- **What:**", i)
k = s.index("\n", j + 1)
line = s[j + 1:k]
FU.write_text(s[:k] + " The first is unreachable while AT15 and chain-wide check 4 hold (J3-PLAN-OPEN Q5, option A: deferred as built)." + s[k:])
# a record of the nine questions and their answers
rep(FU, """### `mr-fold-j3-audit-unreached-readers`""", """### `mr-fold-j3-plan-open-questions` — fold J J3 plan: J3-PLAN-OPEN Q1 to Q9, answered

- **Surfaced:** 2026-10-18, the J3 build plan (`design/PLAN_build_fold-j3.md` §3.2; the author's report `design/agent-reports/plan-fold-j3-author.md`): nine points the sections found the spec silent on or wrong, each built for its recommendation.
- **Where:** the architects' reports `design/agent-reports/plan-fold-j3-open-opus.md` (Q1 to Q9) and `design/agent-reports/plan-fold-j3-open-fable.md` (Q1, Q7, Q9); the answers' fold `design/agent-reports/plan-fold-j3-open-fold.md`.
- **What:** answered (owner ruling "Opus/Fable decide all"; the coordinator's decisions, 2026-10-18): Q1 A (plan-owned erratum, §5f *Seats and seeds of an ITEM*: an addendum given with `--card` takes its live base card's hot seat; no addendum shape is on the hot seat); Q2 B (step 7 refuses an `mk1@<i>` naming no card seat); Q3 B (`member`'s `script:` line in card seats); Q4 A (unchanged); Q5 A (deferred, `mr-fold-j3-audit-unreached-readers`); Q6 A (erratum, AT50's second form); Q7 C+ (`--sibling` on the verb and AT47's line 2a); Q8 A (erratum, AT48's <letters>; row `fj3_at48_letters_alternatives`); Q9 B+ (erratum, the destination rule's header, (a) and (b)). The behaviour changes (Q2, Q3, Q7, Q9) have their `owed-to-build` lines in `mr-fold-j3-build`.
- **Why deferred:** the build waits for every answer and the answers' plan fold.
- **Owning phase:** the J3 plan.
- **Status:** `resolved` (the answers' fold, branch `plan/fold-j3`)
- **Tier:** `v0.1-blocker`

### `mr-fold-j3-audit-unreached-readers`""")
print("followups: ok")

# ======================= WORDING_REVIEW =======================
s = WR.read_text()
i = s.index("### J3 build plan (J3-W127 to J3-W136)")
j = s.index("\n## Part B.", i)
add = """
#### J3-W137 — `--sibling`'s help (the verb's)

- Prints: `mr lost-or-stolen --help`
- SPEC: §5f *`--sibling <mr1>`* (plan-owned erratum, J3-PLAN-OPEN Q7)
- Source: new (J3 plan, the answers' fold, step V; the spec gives no help line; a value that does not decode is refused at step 3 with "sibling <k>: " in place of "card <n>: ")
- Status: open

> A card of another set of yours on these origin paths (one card per value, as `--card`; repeat for each): the successor command's new letters are then fresh of it too, as `create --sibling` requires. It is not a card of this chain and is not analysed

#### J3-W138 — AT47's line 2a, the sibling hint

- Prints: `mr lost-or-stolen` (AT47, before the first new seed's line, when line 3 or 4 prints and no `--sibling` is given)
- SPEC: §5f *AT47*, *The lines*, 2a (plan-owned erratum, J3-PLAN-OPEN Q7, option C+)
- Source: the Opus architect's text (`design/agent-reports/plan-fold-j3-open-opus.md` Q7)
- Status: open

> these letters leave out only what the cards given to this run name: if you have another card on these origin paths (one the command below takes as `--sibling`), run this again with each such card as `--sibling` before you make any seed

#### J3-W139 — the destination rule's header, (a) and (b) on a seed theft

- Prints: `mr member … --for-spend --compromised` (stderr, the destination rule)
- SPEC: §5f *The hot-device recipe per shape* (plan-owned erratum, J3-PLAN-OPEN Q9, option B+)
- Source: the Opus architect's texts (`design/agent-reports/plan-fold-j3-open-opus.md` Q9)
- Status: open

> destination (§7a): never a member of a compromised card; always a place where a path of your own cold keys is open from the moment the funds arrive and no key of the lost device or of a compromised seed can spend, in this order:

>   (a) a member of another card already in every kit on which no compromised seed (a stolen one, or a child that was ever on the lost device, or on any device or cloud backup synced with it) fills any seat, and such a path is open (take it with `mr address` on that card, every receive guardrail on)

>   (b) a member of this card's successor (`mr lost-or-stolen`, given every item that is lost or stolen, prints its command), once it is in every kit, in a shape that replaces a swept one or a shape it carries over, where such a path is open (take it with `mr address` on the successor)
"""
s = s[:j].rstrip("\n") + "\n" + add + s[j:]
s = s.replace("### J3 build plan (J3-W127 to J3-W136)", "### J3 build plan (J3-W127 to J3-W139)", 1)
WR.write_text(s)
print("wording: ok")
