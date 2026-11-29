#!/usr/bin/env python3
"""J3 plan review r1 fold: the plan-owned spec, TRACE, FOLLOWUPS and
WORDING_REVIEW edits. Usage: python3 planowned_r1.py <repo root>
Each edit replaces one text that must occur exactly once."""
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


OLD_HINT = ("these letters leave out only what the cards given to this run name: if you have another card on these "
            "origin paths (one the command below takes as `--sibling`), run this again with each such card as "
            "`--sibling` before you make any seed")
HINT = ("these letters leave out only what the cards given to this run name: if you have another mr1 card on these "
        "origin paths (one the command below takes as `--sibling`), run this again with each such mr1 card as "
        "`--sibling` before you make any seed; an md1 card names no letter: give it to the command below only")

# ======================= SPEC =======================
# front I-1: line 2a
rep(SPEC, """     new seed's line, so that it is read before any seed is made): "these
     letters leave out only what the cards given to this run name: if you
     have another card on these origin paths (one the command below takes
     as `--sibling`), run this again with each such card as `--sibling`
     before you make any seed";
""", """     new seed's line, so that it is read before any seed is made; its mr1
     and md1 clauses: plan-owned erratum, J3 plan review r1 `front` I-1,
     since the verb's `--sibling` takes mr1 cards only): "these letters
     leave out only what the cards given to this run name: if you have
     another mr1 card on these origin paths (one the command below takes
     as `--sibling`), run this again with each such mr1 card as
     `--sibling` before you make any seed; an md1 card names no letter:
     give it to the command below only";
""")
# S I-1: Letters, the hot child
rep(SPEC, """  in place of "for seat @<i>", <what> listing, joined by "and", "seat
  @<i>" for each seat the step could not give a letter, in seat order,
  and "the hot seat's new parent seed" when H-N's <P'> got none.
""", """  in place of "for seat @<i>", <what> listing, joined by "and", "seat
  @<i>" for each seat the step could not give a letter, in seat order,
  and "the hot seat's new parent seed" when H-N's <P'> got none. When
  `@<h>` is in <R>, the step also needs one free letter for the
  successor's new hot child (§5d *Fresh letters*: the child search
  takes only a fresh letter); when none is left after the seats and
  <P'> take theirs, AT17 prints with "the hot seat's new child" last in
  <what> (plan-owned erratum, J3 plan review r1 S I-1).
""")
# L I-1: a retired addendum's hot entry; Q1's sentence follows it
rep(SPEC, """  the positional card is an addendum, which carries no bundle list
  (§5d), its hot seat and hot entry are its live base card's, when that
  card is given (else step 7 refuses every item that needs that card;
  J3-OPEN Q6). An addendum given with `--card` takes its live base
  card's hot seat and hot entry the same way, when that card is given,
  and none otherwise (plan-owned erratum, J3-PLAN-OPEN Q1, option A):
""", """  the positional card is an addendum, which carries no bundle list
  (§5d), its hot seat and hot entry are its own base card's (the base
  card given whose set id is its `parent_set_id`), else its live base
  card's, when that card is given (plan-owned erratum, J3 plan review
  r1 L I-1: a retired addendum keeps the hot child of the set it was
  made for) (else step 7 refuses every item that needs that card;
  J3-OPEN Q6). An addendum given with `--card` takes its hot seat and
  hot entry the same way (its own base card's, else its live base
  card's), when that card is given,
  and none otherwise (plan-owned erratum, J3-PLAN-OPEN Q1, option A):
""")
# M I-1: Build impact (14)'s list
rep(SPEC, """> (`export::member_unlocks`); and `create`'s guardrail lines, role
> table and cost lines of an addendum's shape 0; and `member`'s""", """> (`export::member_unlocks`); and `create`'s guardrail lines, role
> table, cost lines, slot table and row echo of an addendum's shape 0
> (the slot table and row echo: plan-owned erratum, J3 plan review r1
> M I-1); and `member`'s""")
# Build impact (2), (3), (5): the r1 fold's behaviour changes
rep(SPEC, """> I-1, row `fj3_retired_hot_warning`); rows `fj3_refuse_*`,
> `fj3_held_*`, `fj3_addendum_*`;""", """> I-1, row `fj3_retired_hot_warning`; a retired addendum given
> positionally takes its own base card's hot entry, plan-owned erratum,
> J3 plan review r1 L I-1); rows `fj3_refuse_*`,
> `fj3_held_*`, `fj3_addendum_*`;""")
rep(SPEC, """> card seats by the shape's mapping (review r4 I-1)), the wait and the sweep order, the
> compromised and gone seats of the live chain; rows `fj3_compute_*`;""", """> card seats by the shape's mapping (review r4 I-1)), the wait and the sweep order, the
> compromised and gone seats of the live chain (an addendum's hot seat
> and hot entry its own base card's, else its live base card's,
> plan-owned erratum, J3 plan review r1 L I-1); rows `fj3_compute_*`;""")
rep(SPEC, """> AT47 (its <R>, kind, fate, letters with the A skip and condition (iii),
> lines 1 to 10, part 1b,""", """> AT47 (its <R>, kind, fate, letters with the A skip and condition (iii),
> and the new hot child's letter, plan-owned erratum, J3 plan review r1
> S I-1; lines 1 to 10, part 1b,""")

# ======================= TRACE =======================
import re
def trow(name):
    s = TRACE.read_text()
    m = [l for l in s.split("\n") if l.endswith(f"| {name} | |")]
    if len(m) != 1:
        sys.exit(f"TRACE row {name}: {len(m)}")
    return m[0]
def t_append(name, extra):
    l = trow(name)
    m = re.match(r"^(.*) \| ([A-Z]) \| FJ3 \| " + name + r" \| \|$", l)
    rep(TRACE, l, f"{m.group(1)}{extra} | {m.group(2)} | FJ3 | {name} | |")
def t_sub(name, old, new):
    l = trow(name)
    if l.count(old) != 1:
        sys.exit(f"TRACE {name}: {l.count(old)} of {old[:80]!r}")
    rep(TRACE, l, l.replace(old, new))
R1 = "J3 plan review r1"
# front I-1
t_sub("fj3_at47_sibling_hint", f'"{OLD_HINT}"', f'"{HINT}"')
t_sub("fj3_at47_sibling_hint", "(plan, J3-PLAN-OPEN Q7, C+: AT47's line 2a and its condition)",
      f"(plan, J3-PLAN-OPEN Q7, C+: AT47's line 2a and its condition; its mr1 and md1 clauses, {R1} `front` I-1)")
t_append("fj3_flag_sibling_values", f"; N, `ms1@2 --held @0 --sibling <an md1 string>` (`pr41_build.rs`'s public md1 string; {R1} `front` I-1: line 2a sends an md1 card to `create` only): exit 2, stderr holds \"a card argument is an md1 string (not echoed), not an mr1 string; a card is its mr1 strings\"")
# S I-1
t_sub("fj3_at47_letters_short_new_parent", 'after "next:" exactly one line, "no letter is free for the hot seat\'s new parent seed: a set',
      'after "next:" exactly one line, "no letter is free for the hot seat\'s new parent seed and the hot seat\'s new child: a set')
t_sub("fj3_at47_letters_short_new_parent", "(plan step S, lesson (a): AT17's <what> for H-N)",
      f"(plan step S, lesson (a): AT17's <what> for H-N; with \"the hot seat's new child\", {R1} S I-1)")
AT17_TAIL = ("a set has 16 letters (A to P), and the cards of this set's chain have used A, B, C, D, E, F, G, H, I, J, K, L, M, N, O and P, "
             "retired seats included; a used letter stays used while its plates are kept. The way out is a new seed set: see "
             "`mr procedure a-new-set-when-letters-run-out`. Never make it at round 0 from these seeds: that repeats this set's keys")
anchor = trow("fj3_at47_letters_short_new_parent")
rep(TRACE, anchor, anchor + "\n" +
    f"| §5f | L23694 | \"the step also needs one free letter for the successor's new hot child\" | ({R1} S I-1, plan-owned erratum: the new hot child's letter) HS with three addenda whose new seats @3 … @14 take every letter HS does not name, each as `--card`, `hot --held @0,@1` (H-K: `@<h>` in <R>, no other seat replaced): exit 0; after \"next:\" exactly one line, \"no letter is free for the hot seat's new child: {AT17_TAIL}\"; no command | O | FJ3 | fj3_at47_letters_short_hot_child | |")
# OG I-1
anchor = trow("fj3_at50_forms_order")
rep(TRACE, anchor, anchor + "\n" +
    f"| §5f | L23617 | \"Each seed's line prints once, at the lowest seat it fills.\" | ({R1} OG I-1; plan decision G-D7: a hot parent that fills a seat prints at its lowest seat other than the hot seat) HB, `hot --destroyed ms1@2 --held @1` (the hot seat @0, named plain, below B's seat @2): exit 0; the line \"B now exists only on its holder's signer: tell them to engrave a plate now\" exactly once, right after \"seat @1 (letter D): assumed safe, since you did not name it\"; HB, `--destroyed ms1@2 --held @1`: the same | O | FJ3 | fj3_at50_hot_seat_below_parent | |")
# M I-1, M I-2
t_append("fj3_create_addendum_shape0_lines", f"; ({R1} M I-1: the slot table and row echo) ADD0's `create`: stdout has the lines \"  drops: @0, @3\" and \"slot 1: off: unit 0 = `multi(2,@0,@3)`\", and nothing holds \"drops: @0, @1\"")
t_append("fj3_decode_addendum_seat_lines", f"; exactly one line starts \"seat origin paths: \", and nothing holds \"@1 m/270028'/1'/3'\" ({R1} M I-2: the one-shape origin-path line is not printed too)")
# L I-1
t_append("fj3_retired_hot_warning", f"; ({R1} L I-1, plan-owned erratum: a retired addendum takes its own base card's hot entry) AH positional with `--card <HN's strings> --card <HN1's strings>`, `hot --held @0`: exit 0; stderr holds \"warning: card <dAH> is retired: `hot` names its hot child B/24/0 (letter X0); the live chain's hot child is now B/24/1 (letter X1): if the device held X1, run this again with the live card <dHN1> as the card and this one with `--card`\", and exactly one stderr line holds \"is retired\"; stdout has \"EMERGENCY. Whoever holds the hot device can spend shape 1 of card <dHN> now without anyone else: X0 alone meets its threshold. Sweep shape 1 of card <dHN> first.\" and \"sweep order: shape 1 of card <dHN>\"")
t_sub("fj3_retired_hot_no_line", "; AH positional with `--card <HN's strings> --card <HN1's strings>` (AH retired: its hot entry is its live base card HN1's, so the two hot children agree), `hot --held @0`: exit 0, no stderr line holds \"is retired\"",
      f" (its AH leg is `fj3_retired_hot_warning`'s since {R1} L I-1: AH takes its own base card HN's hot entry, so the line prints)")
# the row quoting the sentence L I-1 rewrote: its quote follows (this PR writes TRACE rows)
t_sub("fj3_refuse_at33_addendum", '"When the positional card is an addendum, which carries no bundle list (§5d), its hot seat and hot entry are its live base card\'s, when that card is given"',
      '"When the positional card is an addendum, which carries no bundle list (§5d), its hot seat and hot entry are its own base card\'s (the base card given whose set id is its `parent_set_id`), else its live base card\'s, when that card is given"')
# L I-2: the six legs
t_append("fj3_verdict_at40_forms", f"; ({R1} L I-2: the plain-`root` trigger) HN, `root --root-letters B --held @1`: exit 0, \"your hot wallet's seed is a child of B: sweep it first; it needs no other key\"")
t_append("fj3_held_hot_seat", f"; ({R1} L I-2: `@<h>` held only on a card with the positional card's child) HN with `--card <HN1's strings>`, `ms1@0 --held @2`: exit 0, \"you cannot sweep shape 1 of card <dHN1> now with the seeds you hold. No path of it opens to the seeds you hold: tell the holders of its seats.\"")
t_append("fj3_addendum_needs_base", f"; ({R1} L I-2: the live chain leaves out a retired addendum) AH with `--card <HN's strings> --card <HN1's strings>`, `ms1@3 --held @0`: exit 0, a line starting \"Treat as stolen (recommended): \" ends \"; no seat of the live chain uses the ms1 plate of G, so no successor is needed\"")
t_append("fj3_at47_chain_flags", f"; ({R1} L I-2: a copy read once in the sweep order) that N, N run: \"sweep order: shape 0 of card <dN>\"")
t_append("fj3_at48_chain_cards_order", f"; ({R1} L I-2, row 4's AT48 half, homed here since step H prints AT48) N with `--card <N's strings>`, `ms1@2 --held @0`: exit 0, exactly one line starts \"you cannot sweep shape 0\"")
t_append("fj3_hot_gone_three_conditions", f"; ({R1} L I-2: `--destroyed hot` only on the positional card's child) HN with `--card <HN1's strings>`, `--destroyed hot --destroyed ms1@0 --destroyed signer@0 --held @1`: exit 0, \"shape 1 of card <dHN1>: still spendable now by F (its F path)\" and \"sweep shape 1 of card <dHN1> now by its F path\"")
t_append("fj3_destroyed_root", f"; ({R1} L I-2: a named `ms1@` is a plate of a root-made seed, Q4 D) RN, `ms1@0 --destroyed root --destroyed signer@0 --root-letters B,D --held @1`: exit 0, \"no seat is left without a plate or signer: every shape spends as before\", no \"counted as gone\"")
# fixtures HB, ADD0
rep(TRACE, """  --sibling "<N's strings>"` with the tip; `<dSB>` its digest.
""", f"""  --sibling "<N's strings>"` with the tip; `<dSB>` its digest.
- HB ({R1} OG I-1; row `fj3_at50_hot_seat_below_parent`): `mr create
  --network testnet --shapes <one block
  wsh(or_d(pk(@0),or_i(and_v(v:pkh(@1),older(52560)),pk(@2))))>
  --seat-map hot,D,B --hot-child B:24 --hot @0 --first-hot-child B
  --seeds "<seed B's words at seat 2>" --keys @1=D1r0 @2=B2r0 --role
  alice=creator:B,D --role bob=heir:D` with the tip (the hot seat @0
  below its parent B's seat @2).
- ADD0 ({R1} M I-1; row `fj3_create_addendum_shape0_lines`): J1's A's
  command on N with shape 0 `template
  wsh(or_d(multi(2,@0,@3),and_v(v:pkh(@2),after(999000))))`, `slots
  <file>` (<file> the one line `off keep`) and `delta-blocks 52560`,
  `--keys @0=B0r0 @2=F2r0 @3=G3r0`, and `--reorder-slot --lockup-slot`
  (stored `multi(2,@0,@1)…pkh(@2)`, mapping [0, 3, 2]).
""")

# ======================= FOLLOWUPS =======================
rep(FU, """row `fj3_destination_rule_lines` (header, (a) and (b) legs): `owed-to-build`.
""", f"""row `fj3_destination_rule_lines` (header, (a) and (b) legs): `owed-to-build`.
  - **{R1} `front` I-1** (plan-owned erratum, §5f *AT47*, line 2a): line 2a's mr1 and md1 clauses ("another mr1 card", "each such mr1 card", "; an md1 card names no letter: give it to the command below only"), the verb's `--sibling` taking mr1 cards only; rows `fj3_at47_sibling_hint`, each AT47 row whose block pins line 2a, and `fj3_flag_sibling_values` (its md1 leg): `owed-to-build`.
  - **{R1} S I-1** (plan-owned erratum, §5f *AT47*, *Letters*): AT47's letters count the successor's new hot child when `@<h>` is in <R>, and AT17's <what> ends "the hot seat's new child" when none is left; rows `fj3_at47_letters_short_hot_child` and `fj3_at47_letters_short_new_parent`: `owed-to-build`.
  - **{R1} OG I-1** (plan decision G-D7): AT50's seed line of a hot parent at its lowest seat other than the hot seat; row `fj3_at50_hot_seat_below_parent`: `owed-to-build`.
  - **{R1} M I-1** (plan-owned erratum, Build impact (14)): `create`'s slot table and row echo of an addendum's shape 0 in card seats; row `fj3_create_addendum_shape0_lines` (leg 4): `owed-to-build`.
  - **{R1} L I-1** (plan-owned erratum, §5f *Seats and seeds of an ITEM*): an addendum's hot seat and hot entry its own base card's (the base card given whose set id is its `parent_set_id`), else its live base card's (`lost::hot_of`, the verb's `hot_card`); row `fj3_retired_hot_warning` (its AH leg): `owed-to-build`.
""")
rep(FU, """filed as `mr-fold-j3-audit-unreached-readers`; 2 kept (`member`'s `script:` line, Build impact (13); `create`'s "template, in the stored numbering" line); 18 right; Build impact (14).""",
    """filed as `mr-fold-j3-audit-unreached-readers`; 2 kept (`member`'s `script:` line, Build impact (13); `create`'s "template, in the stored numbering" line); 18 right; Build impact (14). J3 plan review r1 M I-1 added reader 47 (`create`'s slot table and row echo of an addendum's shape 0), wrong, fixed by step M (edit M43) and pinned by leg 4 of `fj3_create_addendum_shape0_lines`.""")

# ======================= WORDING_REVIEW =======================
rep(WR, f"""> {OLD_HINT}
""", f"""> {HINT}
""")
rep(WR, """- Source: the Opus architect's text (`design/agent-reports/plan-fold-j3-open-opus.md` Q7)
- Status: open
""", """- Source: the Opus architect's text (`design/agent-reports/plan-fold-j3-open-opus.md` Q7); its mr1 and md1 clauses from J3 plan review r1 `front` I-1 (`design/agent-reports/plan-fold-j3-r1-front.md`)
- Status: open
""")
rep(WR, """#### J3-W139 — the destination rule's header, (a) and (b) on a seed theft
""", """#### J3-W140 — AT47's AT17 <what>: the hot seat's new child

- Prints: `mr lost-or-stolen` (AT47, in place of its lines after "next:", when no letter is left for the successor's new hot child)
- SPEC: §5f *AT47*, *Letters* (plan-owned erratum, J3 plan review r1 S I-1)
- Source: the reviewer's text (`design/agent-reports/plan-fold-j3-r1-S.md` I-1)
- Status: open

> the hot seat's new child

#### J3-W139 — the destination rule's header, (a) and (b) on a seed theft
""")
print("planowned_r1: ok")
