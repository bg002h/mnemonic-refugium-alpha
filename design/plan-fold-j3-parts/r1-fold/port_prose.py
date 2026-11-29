#!/usr/bin/env python3
"""J3 plan review r1 fold: the parts' prose, tables, kills and rows for the
eight Importants (after port_text.py and port_blocks.py). Run once."""
import pathlib, re, sys
P = pathlib.Path("/scratch/code/shibboleth/mr-j3-parts")
def rep(name, old, new, cnt=1):
    p = P / name; s = p.read_text()
    if s.count(old) != cnt:
        sys.exit(f"{name}: {s.count(old)} of {old[:100]!r}")
    p.write_text(s.replace(old, new))
def kill_append(row, extra):
    p = P / "kills.md"; s = p.read_text()
    m = re.search(r"^\| `" + row + r"` \| (.+?) \|$", s, re.M)
    assert m, row
    s = s[:m.end(1)] + extra + s[m.end(1):]
    p.write_text(s)
R1 = "J3 plan review r1"
# ---- kills.md (§4.3's Kills column)
kill_append("fj3_flag_sibling_values", f"; `--sibling` taking an md1 card (`CardString {{ mr1_only: false, md1: true }}`; its md1 leg, {R1} `front` I-1; ran in the r1 fold: only this row fails)")
kill_append("fj3_at47_letters_short_new_parent", f"; <what> without \"the hot seat's new child\" ({R1} S I-1; ran in the r1 fold)")
kill_append("fj3_create_addendum_shape0_lines", f"; shape 0's slot table or row echo unmapped (leg 4, fixture ADD0; {R1} M I-1; each ran in the r1 fold: only this row fails)")
kill_append("fj3_decode_addendum_seat_lines", f"; `decode`'s one-shape origin-path branch still taken on an addendum (M37 reverted; {R1} M I-2; ran in the r1 fold: only this row fails)")
kill_append("fj3_retired_hot_warning", f"; an addendum's hot entry read from its live base card, in `lost::hot_of` or in the verb's `hot_card` (its AH leg; {R1} L I-1; each ran in the r1 fold: only this row fails)")
rep("kills.md", "| `fj3_retired_hot_no_line` | the children always \"differ\" (ran, M28); `hot_card` ignoring the addendum's base (ran, M20); also M19, M27a |",
    f"| `fj3_retired_hot_no_line` | the children always \"differ\" (ran, M28); also M19, M27a (its AH leg moved to `fj3_retired_hot_warning` by {R1} L I-1; M20, `hot_card` ignoring the addendum's base, is killed by that row, `fj3_refuse_at33_addendum` and `fj3_addendum_needs_base`, ran in the r1 fold) |")
L2 = {
 "fj3_verdict_at40_forms": "AT40's plain-`root` clause dropped (`|| (plain root && parent root-made)`)",
 "fj3_held_hot_seat": "`--held @<h>` counted on every card (`h.same_child` dropped)",
 "fj3_addendum_needs_base": "a retired addendum kept in the live chain (`!is_retired(i)` dropped)",
 "fj3_at47_chain_flags": "a card given twice read twice (`copy` all false)",
 "fj3_hot_gone_three_conditions": "`--destroyed hot` making the hot seat gone on every card (`h.same_child` dropped)",
 "fj3_destroyed_root": "a named `ms1@` not counted as a plate of a root-made seed (`ms1_plate = !root_made`, Q4 D)",
}
for r, m in L2.items():
    kill_append(r, f"; {m} ({R1} L I-2's leg; ran in the r1 fold: only this row fails)")
rep("kills.md", "| `fj3_at47_letters_short_new_parent` |", f"| `fj3_at47_letters_short_hot_child` | `need` without the successor's new hot child, and <what> without \"the hot seat's new child\" ({R1} S I-1; each ran in the r1 fold) |\n| `fj3_at47_letters_short_new_parent` |")
rep("kills.md", "| `fj3_at50_forms_order` |", f"| `fj3_at50_hot_seat_below_parent` | AT50 taking a seed's lowest seat with the hot seat counted (`s.fills.first().and_then(|f| f.first())`, the filter before {R1} OG I-1; ran in the r1 fold: only this row fails) |\n| `fj3_at50_forms_order` |")
# ---- rows.md
rep("rows.md", "| `fj3_at47_letters_short_new_parent` | `fj3_at47.rs` | S | S |", "| `fj3_at47_letters_short_new_parent` | `fj3_at47.rs` | S | S |\n| `fj3_at47_letters_short_hot_child` | `fj3_at47.rs` | S | S |")
rep("rows.md", "| `fj3_at50_forms_order` | `fj3_los.rs` | G | G |", "| `fj3_at50_forms_order` | `fj3_los.rs` | G | G |\n| `fj3_at50_hot_seat_below_parent` | `fj3_los.rs` | G | G |")
# ---- step tables
rep("S-green.md", "| `fj3_at47_addendum_form` (new) |", f"| `fj3_at47_letters_short_hot_child` (new, {R1} S I-1) | `need` counts the new hot child when `@<h>` is in <R>; AT17's <what> | `need` without it; <what> without \"the hot seat's new child\" (each ran in the r1 fold) |\n| `fj3_at47_addendum_form` (new) |")
rep("S-green.md", "<what> without \"the hot seat's new parent seed\" (ran, M28) |", f"<what> without \"the hot seat's new parent seed\" (ran, M28); <what> without \"the hot seat's new child\" (ran in the r1 fold) |")
rep("G-green.md", "| `fj3_destroyed_at44_at46_forms` (new) |", f"| `fj3_at50_hot_seat_below_parent` (new, {R1} OG I-1; fixture HB, R500) | a hot parent's line at its lowest seat other than the hot seat (G-D7), the hot seat below it | the filter with the hot seat counted (ran in the r1 fold: only this row fails) |\n| `fj3_destroyed_at44_at46_forms` (new) |")
rep("M-green.md", "| `fj3_decode_addendum_seat_lines` | M36, M37 | `decode`'s card-seat branch only for K ≥ 2 |", f"| `fj3_decode_addendum_seat_lines` | M36, M37 | `decode`'s card-seat branch only for K ≥ 2; the one-shape origin-path branch still taken on an addendum (M37 reverted; {R1} M I-2) |")
rep("M-green.md", "| `fj3_create_addendum_shape0_lines` | M38-M42 | `role_table`'s shape 0 with map `None`; shape 0's `policy::guards` lines or cost lines unmapped |", f"| `fj3_create_addendum_shape0_lines` | M38-M43 | `role_table`'s shape 0 with map `None`; shape 0's `policy::guards` lines or cost lines unmapped; shape 0's slot table or row echo unmapped (leg 4, {R1} M I-1) |")
rep("V-green.md", "`hot_card` ignoring the addendum's base (ran, M20); also M19, M27a |", f"also M19, M27a (its AH leg moved to `fj3_retired_hot_warning`, {R1} L I-1, which with `fj3_refuse_at33_addendum` and `fj3_addendum_needs_base` kills M20, ran in the r1 fold) |")
rep("V-green.md", "the \"sibling <k>: \" prefix dropped (both ran in the answers' fold: only this row fails) |", f"the \"sibling <k>: \" prefix dropped (both ran in the answers' fold: only this row fails); `--sibling` taking an md1 card (its md1 leg, {R1} `front` I-1; ran in the r1 fold) |")
# ---- M: the audit, its count, the edit count
rep("M-green.md", "(J3-PLAN-OPEN Q3 B); 28 kept (M-Q2, J3-PLAN-OPEN Q4 A); 29 to 46 right.",
    f"(J3-PLAN-OPEN Q3 B); 28 kept (M-Q2, J3-PLAN-OPEN Q4 A); 29 to 46 right;\n47 wrong, found by the plan's review r1 (M I-1), fixed by M43 and pinned by\nleg 4 of `fj3_create_addendum_shape0_lines`.")
rep("M-green.md", "| 46 | `member.rs` key map :184-195 and `--as policy` notes :413-490; `decode.rs`/`units.rs` template and unit lines | `member`, `decode`, `units` | RIGHT | mapped by `shape_seats`, `p.card`, `in_card_seats` | — |",
    "| 46 | `member.rs` key map :184-195 and `--as policy` notes :413-490; `decode.rs`/`units.rs` template and unit lines | `member`, `decode`, `units` | RIGHT | mapped by `shape_seats`, `p.card`, `in_card_seats` | — |\n"
    f"| 47 | `create.rs` shape 0's `policy::table_lines` and `policy::echo_rows` (:4308, :4309 at `1ae6382c`; {R1} M I-1) | `create` add0 | WRONG | ADD0 (an addendum of N, shape 0 `wsh(or_d(multi(2,@0,@3),and_v(v:pkh(@2),after(999000))))`, stored `multi(2,@0,@1)…pkh(@2)`, rows `off keep`): \"  drops: @0, @1\" and \"slot 1: off: unit 0 = `multi(2,@0,@1)`\" beside the mapped guard lines (card: @0, @3) | M43; `fj3_create_addendum_shape0_lines` (leg 4) |")
rep("M-green.md", "42 edit blocks, M1 to M42, in ten files:", "43 edit blocks, M1 to M43, in ten files:")
rep("M-green.md", "`decode.rs` (M34-M37) and `create.rs` (M38-M42).", "`decode.rs` (M34-M37) and `create.rs` (M38-M43).")
rep("M-green.md", "  `policy::cost_lines` :2840 (a later shape's are mapped by",
    "  `policy::cost_lines` :2840, its slot table and row echo (`policy::table_lines`,\n  `policy::echo_rows`; audit line 47) (a later shape's are mapped by")
# ---- L, V, S, G prose
rep("L-green.md", """   addendum's are its live base card's (`chain.live_base_of(c)`), when
   given and the seat is one the addendum has.""", f"""   addendum's are its own base card's (`own_base_of`: the base card given
   whose set id is its `parent_set_id`, retired or not), else its live base
   card's (`chain.live_base_of(c)`), when given and the seat is one the
   addendum has ({R1} L I-1, a plan-owned erratum to §5f *Seats and seeds
   of an ITEM*).""")
rep("V-green.md", """  positional card, or, for an addendum, `base`, its live base card when
  given);""", f"""  positional card, or, for an addendum, its own base card
  (`lost::own_base_of`), else `base`, its live base card, when given;
  {R1} L I-1);""")
rep("S-green.md", """`at47_short_what(seats, new_parent)` (AT17's <what>:
"seat @<i>" per seat, then "the hot seat's new parent seed", joined by "
and "),""", f"""`at47_short_what(seats, new_parent, hot_child)` (AT17's <what>:
"seat @<i>" per seat, then "the hot seat's new parent seed", then "the hot
seat's new child" ({R1} S I-1), joined by " and "),""")
rep("S-green.md", "   ascending; `need` = `seats`' count, plus 1 under H-N. `conditions`",
    f"   ascending; `need` = `seats`' count, plus 1 under H-N, plus 1 when\n   `@<h>` is in <R> (the successor's new hot child; {R1} S I-1). `conditions`")
rep("S-green.md", """6. A seat with no letter, or H-N with no <P'>: AT17 (`at17_for` with
   `at47_short_what` and `used` ascending), return.""", """6. Fewer pool letters than `need` (a seat with no letter, H-N with no
   <P'>, or no letter left for the new hot child): AT17 (`at17_for` with
   `at47_short_what`, its `hot_child` the `@<h>`-in-<R> test, and `used`
   ascending), return.""")
rep("G-green.md", """  line; else `seed_line` for each seed whose lowest seat on the
  positional card is `i` (decision G-D7): no carrier left → none""", f"""  line; else `seed_line` for each seed whose lowest seat on the
  positional card other than the hot seat is `i`, the hot seat only for a
  parent that fills no other seat (decision G-D7; {R1} OG I-1): no
  carrier left → none""")
rep("G-green.md", """  one that fills a seat prints at that seat, and the hot seat then
  prints no seed line.""", f"""  one that fills a seat prints at that seat, and the hot seat then
  prints no seed line. ({R1} OG I-1: the plan's first filter took the
  lowest seat with the hot seat counted, so a parent whose hot seat has
  the lower number printed at the hot seat, and printed nothing when the
  hot seat was skipped; G3's filter now takes the lowest seat other than
  the hot seat. Row `fj3_at50_hot_seat_below_parent`, fixture HB.)""")
# ---- the manual (T): the two errata's lockstep copies
rep("T-green.md", """bundle list, its hot seat and hot entry are its live base card's, when that card is given;
an addendum given with `--card` takes them the same way.""", """bundle list, its hot seat and hot entry are its own base card's (the base card given whose
set id is its parent set id), else its live base card's, when that card is given; an
addendum given with `--card` takes them the same way.""")
rep("T-green.md", """seat of \\<R\\> took (A skipped when the root line below prints). Its lines, each on its own""", """seat of \\<R\\> took (A skipped when the root line below prints). When `@<h>` is in \\<R\\>, the
successor's new hot child needs a fresh letter too; when too few letters are free, AT47
prints only `create`'s no-letter refusal (AT17), naming each seat, the hot seat's new parent
seed or the hot seat's new child it could give none. Its lines, each on its own""")
print("ok")
