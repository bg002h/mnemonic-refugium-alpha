#!/usr/bin/env python3
"""J3 plan review r1 fold: step 11's B20-B24 (the r1 fold's FOLLOWUPS lines),
§2's item table rows, NFN and NB in fill.py, §3.1 D19 and §3.4. Run once."""
import pathlib, sys
P = pathlib.Path("/scratch/code/shibboleth/mr-j3-parts")
def rep(name, old, new, cnt=1):
    p = P / name; s = p.read_text()
    if s.count(old) != cnt:
        sys.exit(f"{name}: {s.count(old)} of {old[:100]!r}")
    p.write_text(s.replace(old, new))
B = [
 ("`fj3_at47_sibling_hint`, each AT47 row whose block pins line 2a, and `fj3_flag_sibling_values` (its md1 leg)", "GS"),
 ("rows `fj3_at47_letters_short_hot_child` and `fj3_at47_letters_short_new_parent`", "GS"),
 ("row `fj3_at50_hot_seat_below_parent`", "GG"),
 ("row `fj3_create_addendum_shape0_lines` (leg 4)", "GM"),
 ("row `fj3_retired_hot_warning` (its AH leg)", "GS"),
]
p = P / "lead-B-edits.md"; s = p.read_text().rstrip("\n") + "\n"
for k, (t, g) in enumerate(B, start=20):
    s += f"\n#### Edit B{k}: `design/FOLLOWUPS.md` (replace)\n\n````text\n{t}: `owed-to-build`.\n````\n\n````text\n{t}: `resolved <{g}>` (RED <RED>).\n````\n"
p.write_text(s)
rep("fill.py", '"NFN": "187",', '"NFN": "189",')
rep("fill.py", '"NB": "19",', '"NB": "24",')
rep("fill.py", '| **J3-PLAN-OPEN Q9** | the destination rule\'s header, (a) and (b) | K | K |"""',
    '''| **J3-PLAN-OPEN Q9** | the destination rule's header, (a) and (b) | K | K |
| **J3 plan review r1 `front` I-1** | AT47's line 2a: its mr1 and md1 clauses; the md1 leg of `fj3_flag_sibling_values` | S, V | S |
| **J3 plan review r1 S I-1** | AT47's letters count the successor's new hot child; AT17's "the hot seat's new child" | S | S |
| **J3 plan review r1 OG I-1** | AT50's seed line at its lowest seat other than the hot seat | G | G |
| **J3 plan review r1 M I-1** | `create`'s slot table and row echo of an addendum's shape 0 in card seats | M | M |
| **J3 plan review r1 L I-1** | an addendum's hot seat and hot entry its own base card's, else its live base card's | L, V | S |"""''')
rep("lead-s3.md", """    WORDING_REVIEW texts are the fold's first commit (§3.4).
""", """    WORDING_REVIEW texts are the fold's first commit (§3.4).
19. **D19: the plan's review r1** (eight slice reports,
    `design/agent-reports/plan-fold-j3-r1-*.md`, 0 C / 8 I; folded at
    the owner's "Opus/Fable decide all"; the fold's record
    `design/agent-reports/plan-fold-j3-r1-fold.md`): each Important is
    folded with its report's fix text, and every new row or leg names the
    one-line mutation it kills, each run in the fold and killed:
    - `front` I-1: AT47's line 2a says "another mr1 card", "each such mr1
      card" and "; an md1 card names no letter: give it to the command
      below only" (plan-owned erratum; S2, the rows' literal, T's copy);
      `fj3_flag_sibling_values` gains an md1 leg. **Decided:** the leg
      pins the refusal the build prints for an md1 value, "a card
      argument is an md1 string (not echoed), not an mr1 string; a card
      is its mr1 strings" (measured), not the report's "a card argument
      is not an mr1 string", which clap prints for other values only;
      consequence: none beyond the leg's text.
    - S I-1: AT47's `need` counts the successor's new hot child when
      `@<h>` is in <R>, and AT17's <what> ends "the hot seat's new
      child" (plan-owned erratum, §5f *Letters*; S1, S3); new row
      `fj3_at47_letters_short_hot_child`. **Decided:** on H-N with no
      letter left, <what> names both "the hot seat's new parent seed and
      the hot seat's new child", as the erratum's "last in <what>" reads;
      consequence: `fj3_at47_letters_short_new_parent` and its TRACE
      text are re-pinned to that line.
    - OG I-1: G3's `at50` takes a seed's lowest seat other than the hot
      seat (G-D7); new row `fj3_at50_hot_seat_below_parent`, fixture HB
      (R500, R503).
    - M I-1: edit M43 maps `create`'s shape-0 slot table and row echo;
      audit line 47; leg 4 of `fj3_create_addendum_shape0_lines`, fixture
      ADD0 (R105). **Decided:** Build impact (14)'s list names them
      (plan-owned erratum) rather than leaning on its general sentence,
      so that the item lists every reader the build maps.
    - M I-2: `fj3_decode_addendum_seat_lines` asserts one origin-path line
      and no "@1 m/270028'/1'/3'" (kills M37 reverted).
    - L I-1: an addendum's hot seat and hot entry are its own base card's
      (`lost::own_base_of`), else its live base card's, in `lost::hot_of`
      and the verb's `hot_card` (plan-owned erratum, §5f *Seats and seeds
      of an ITEM*); the AH leg of `fj3_retired_hot_warning`.
      **Decided:** (a) Q1's sentence for an addendum given with `--card`
      follows the same rule ("its own base card's, else its live base
      card's"), so the two sentences agree; consequence: none printed, as
      Q1 says; (b) the AH leg of `fj3_retired_hot_no_line`, which pinned
      the old reading, is removed (the row keeps its N leg); M20 stays
      killed, by `fj3_retired_hot_warning`, `fj3_refuse_at33_addendum`
      and `fj3_addendum_needs_base`; (c) `fj3_refuse_at33_addendum`'s
      TRACE quote follows the rewritten sentence; (d) the AH leg also
      pins the verdict on HN's shape 1, which step O prints; the row is
      homed S, so it passes there.
    - L I-2: six legs, with the report's runs and lines, in
      `fj3_verdict_at40_forms`, `fj3_held_hot_seat`,
      `fj3_addendum_needs_base`, `fj3_at47_chain_flags`,
      `fj3_hot_gone_three_conditions` and `fj3_destroyed_root`.
    - `tail` I-1: step 13's status block is scripted (J2's step 10.4 with
      J3's names, the path `…/refugium-coordinator/coordinator/status/`,
      the commit and push to `coordinator`, `status-pushed`), and §6
      names the same path.

    Each behaviour change has its FOLLOWUPS line (`mr-fold-j3-build`),
    closed by step 11's B20 to B24; the manual (T) carries the line 2a,
    letters and *Seats and seeds* changes. The r1 Minors and Nits are
    filed `deferred-minor`, one entry per report.
""")
print("ok")
