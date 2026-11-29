#!/usr/bin/env python3
"""J3-PLAN-OPEN answers' fold: the lead's prose parts (§1, §3, §4, steps 0, 1,
11, 13), fill.py, rows.md and kills.md."""
import pathlib
import sys

P = pathlib.Path("/scratch/code/shibboleth/mr-j3-parts")


def rep(name, old, new, cnt=1):
    p = P / name
    s = p.read_text()
    if s.count(old) != cnt:
        sys.exit(f"{name}: {s.count(old)} of {old[:100]!r}")
    p.write_text(s.replace(old, new))


# ---- §3.2 ----
s = (P / "lead-s3.md").read_text()
a = s.index("### 3.2 J3-PLAN-OPEN questions")
b = s.index("### 3.3 Deferred minors")
NEW32 = """### 3.2 J3-PLAN-OPEN questions (answered)

Each was built for its recommendation; the answers' fold (2026-10-18,
owner ruling "Opus/Fable decide all": the coordinator's decisions on the
architects' reports `design/agent-reports/plan-fold-j3-open-opus.md` and
`…-open-fable.md`; the fold's record
`design/agent-reports/plan-fold-j3-open-fold.md`) wrote one answer line
under each question (step 0 counts those lines: `9`) and folded every
answer that changes the plan into its steps, each step's "Decided" item
giving the consequence there.

- **Q1** (L-Q1): an addendum given with `--card`: which hot seat and hot entry it takes (§5f gave one only to a positional addendum). Built A: every addendum given takes its live base card's.
  J3-PLAN-OPEN Q1 ANSWERED: A, plus one plan-owned spec sentence (§5f *Seats and seeds of an ITEM*: an addendum given with `--card` takes its live base card's hot seat and hot entry, when that card is given, and none otherwise; `create` refuses every addendum shape on the hot seat, chain-wide rule 8 and check 4, so nothing the verb prints depends on it). No code change, no row (the premise's refusal is J1's `fj1_add_chain_checks_on_new_card`).
- **Q2** (V-Q1): `mk1@<i>` naming a seat the positional card lacks. Built A: not refused.
  J3-PLAN-OPEN Q2 ANSWERED: B: step 7's seat refusal answers an `mk1@<i>` item too, plain or with `--destroyed` (plan-owned erratum, §5f step 7). Step V: one match arm in `step7` (edit V2) and `lost_text::no_such_seat`'s doc (V1); row `fj3_refuse_seat_out_of_range` gains the `mk1@7` legs; FOLLOWUPS `mr-fold-j3-build`'s J3-PLAN-OPEN Q2 line, closed by GREEN V.
- **Q3** (M-Q1): `member`'s `script:` line on a shape k ≥ 1 prints the shape's own `@j`. Built A: unchanged.
  J3-PLAN-OPEN Q3 ANSWERED: B: the `script:` line in card seats, like every other member line (plan-owned erratum, Build impact (13) and (14)). Step M: edit M23 maps every member line; row `fj3_member_renumbered_member_lines` leg 1 pins "shape 1: script: wsh(and_v(v:pkh(@1),after(1051560)))" (measured); FOLLOWUPS line closed by GREEN M.
- **Q4** (M-Q2): `create`'s "template, in the stored numbering:" on an addendum. Built A: unchanged.
  J3-PLAN-OPEN Q4 ANSWERED: A: unchanged (the label says what it prints, the wire text; nothing reads it). No plan change.
- **Q5** (M-Q3): two readers no fixture reaches (`create`'s same-seed lines and `CostUnsignable` on an addendum's shape 0). Built A: deferred.
  J3-PLAN-OPEN Q5 ANSWERED: A: deferred, `deferred-minor` `mr-fold-j3-audit-unreached-readers` (its **What** now says the first is unreachable while AT15 and chain-wide check 4 hold). No plan change.
- **Q6** (G-Q1): AT50 for a seatless hot parent with no carrier left while the hot seat is not gone. Built A: no line.
  J3-PLAN-OPEN Q6 ANSWERED: A, with a plan-owned erratum to AT50's second form ("the seat gone, its seed with no carrier left …, or named plain: no line"). No code change; leg 2 of `fj3_hot_gone_three_conditions` cites it.
- **Q7 ⚠** (S-Q1; spec aside A2, re-graded Important: a printed command failed as printed): AT47's fresh letter can be one a `--sibling` set uses. Built A.
  J3-PLAN-OPEN Q7 ANSWERED: C+: the verb takes `--sibling <mr1>` (optional, repeatable, one card per value; read at step 3 with "sibling <k>: "; read only for its letters), AT47's letters are fresh of the `--sibling` cards too, and AT47's line 2a (the sibling hint, the Opus architect's text) prints before the first new seed's line when line 3 or 4 prints and no `--sibling` is given (plan-owned errata, §5f *Invocation*, *`--sibling`*, steps 1 and 3, *Letters*, *The lines*, §7's entry). Code from the Fable architect's measured change (steps V and S), line 2a's place and text from the Opus architect's; rows `fj3_flag_sibling_values` (V), `fj3_at47_sibling_letter`, `fj3_at47_sibling_hint` (S), ten AT47 rows' blocks gain line 2a, and `s_is_at47_line` learns it (dropping that kills `fj3_at47_sibling_hint` and eleven more rows, measured); the manual in lockstep (step T); FOLLOWUPS lines closed by GREEN S and by the toolkit PR.
- **Q8** (H-Q1): AT48's <letters> with several alternatives of two or more seats. Built A: §5f's gloss.
  J3-PLAN-OPEN Q8 ANSWERED: A, with a plan-owned erratum (each set's letters joined as a list, the sets of the fewest size in ascending order of their card seats joined by " or "; the contradictory "the form `member` uses" dropped) and the codec row `fj3_at48_letters_alternatives` (step H; at RED it runs against a stub, edit R920, which step H's edit H4 replaces). No behaviour change.
- **Q9 ⚠** (K-Q1; r3 I-4 note with r4 M-3, re-graded Important: a silent wrong card): the destination rule's (b) on a seed theft. Built A.
  J3-PLAN-OPEN Q9 ANSWERED: B+: (b)'s erratum ("(`mr lost-or-stolen`, given every item that is lost or stolen, prints its command)") and the same seed-theft wording in the rule's header ("no key of the lost device or of a compromised seed can spend") and (a) ("no compromised seed (a stolen one, or a child that was ever on the lost device, …) fills any seat"), the Opus architect's texts (plan-owned erratum, §5f *The hot-device recipe per shape*, Build impact (10)). The literals sit in six places: K3 (widened to the header and (a): an edit ID is a letter and a number, so there is no "K3a"), R701, K18, K19 (each widened the same way), R710, and step T's T10 (the manual's header, (a) and (b) blocks); FOLLOWUPS line closed by GREEN K.

"""
s = s[:a] + NEW32 + s[b:]
(P / "lead-s3.md").write_text(s)

# ---- §3.1 D16, D18 ----
rep("lead-s3.md", """    leg): <NADDED> rows, each in this PR's TRACE section "Fold J, slice
    J3" (plan-owned, quoting the spec) and in §4.3, each naming the
    mutation it kills: <ADDEDLIST>.""", """    leg; and, from the answers' fold, the J3-PLAN-OPEN Q7 and Q8 rows):
    <NADDED> rows, each in this PR's TRACE section "Fold J, slice J3"
    (plan-owned, quoting the spec) and in §4.3, each naming the mutation
    it kills: <ADDEDLIST>.""")
rep("lead-s3.md", """    and none changes what a row pins. Where a section found the spec
    silent, the point is a §3.2 question, built for its recommendation.
""", """    and none changes what a row pins. Where a section found the spec
    silent, the point is a §3.2 question, built for its recommendation.
18. **D18: the J3-PLAN-OPEN answers** (§3.2) are folded into the steps
    they change: V (Q2, Q7), S (Q7), M (Q3), H (Q8), K (Q9), T (Q7, Q9,
    and the manual's lockstep copies of Q1, Q2, Q6 and Q8); each step's
    "Candidate J3-PLAN-OPEN questions" now says "Decided" with the
    consequence there, and the plan-owned spec, TRACE, FOLLOWUPS and
    WORDING_REVIEW texts are the fold's first commit (§3.4).
""")
# ---- §3.3 ----
rep("lead-s3.md", """edits record each disposition. **Re-graded:** ⚠ two re-grade to Important: spec aside A2 (`mr-fold-j3-spec-asides`, Q7) and the r3 I-4 note with r4 M-3 (`mr-fold-j3-spec-r3-deferred-minors`, `mr-fold-j3-spec-r4-deferred-minors`, Q9). No other
deferred minor whose text this PR changes is now Critical or Important.
The ungraded design concerns (seat ITEMs bind to the positional card,
r2 and r3; AT50's "assumed safe" on a `root` run, r1; the destination
rule's hot-loss wording on a seed theft, r3 I-4 note) are the owner's,
not this plan's.""", """edits record each disposition. **Re-graded:** ⚠ two re-graded to Important: spec aside A2 (`mr-fold-j3-spec-asides`, Q7) and the r3 I-4 note with r4 M-3 (`mr-fold-j3-spec-r3-deferred-minors`, `mr-fold-j3-spec-r4-deferred-minors`, Q9); both are now decided (Q7 C+, Q9 B+, §3.2), each with its `owed-to-build` line. No other
deferred minor whose text this PR changes is now Critical or Important.
The ungraded design concerns (seat ITEMs bind to the positional card,
r2 and r3; AT50's "assumed safe" on a `root` run, r1) are the owner's,
not this plan's; the destination rule's hot-loss wording on a seed
theft (r3 I-4 note) is decided by Q9's B+ (the header and (a) as well
as (b)).""")
# ---- §3.4 ----
rep("lead-s3.md", """disposition, the new `mr-fold-j3-audit-unreached-readers`. The quote
check after it: <QUOTECHECK>.""", """disposition, the new `mr-fold-j3-audit-unreached-readers`. The quote
check after it: <QUOTECHECK>.

The answers' fold adds (its own first commit, by
`design/plan-fold-j3-parts/open-fold/planowned_open.py`):
`design/SPEC_refugium_mr1.md`: the plan-owned errata of Q1, Q2, Q3
(Build impact (13) and (14)), Q6, Q7 (*Invocation*, *`--sibling`*, steps
1 and 3, *Letters*, AT47's line 2a, Build impact (1), §7's entry), Q8 and
Q9 (*The hot-device recipe per shape*, Build impact (10)).
`design/TRACE_mr_v0_1.md`: the rows `fj3_flag_sibling_values`,
`fj3_at47_sibling_letter`, `fj3_at47_sibling_hint` and
`fj3_at48_letters_alternatives`, fixture SB, and the texts of the rows
the answers change (`fj3_refuse_seat_out_of_range`,
`fj3_member_renumbered_member_lines`, `fj3_hot_gone_three_conditions`,
`fj3_destination_rule_lines` with its quote, `fj3_flag_verb_listed`, and
ten AT47 rows' line 2a). `design/FOLLOWUPS.md`: `mr-fold-j3-build`'s
five J3-PLAN-OPEN lines (Q2, Q3, Q7, Q7's manual, Q9), the dispositions
in `mr-fold-j3-spec-asides`, `…-spec-r3-deferred-minors`,
`…-spec-r4-deferred-minors` and `mr-fold-j3-audit-unreached-readers`, and
the record `mr-fold-j3-plan-open-questions`. `design/WORDING_REVIEW.md`:
J3-W137 to J3-W139.""")
print("lead-s3: ok")

# ---- rows.md, kills.md ----
s = (P / "rows.md").read_text()
def row_after(s, after, new):
    line = next(l for l in s.split("\n") if l.startswith(f"| `{after}` |"))
    assert s.count(line + "\n") == 1, after
    return s.replace(line + "\n", line + "\n" + new + "\n")
s = row_after(s, "fj3_flag_card_one_value", "| `fj3_flag_sibling_values` | `fj3_los.rs` | V | V |")
s = row_after(s, "fj3_at47_root_line_hot_parent", "| `fj3_at47_sibling_letter` | `fj3_at47.rs` | S | S |\n| `fj3_at47_sibling_hint` | `fj3_at47.rs` | S | S |")
s = row_after(s, "fj3_at48_r_empty_destroyed_rerun", "| `fj3_at48_letters_alternatives` | `fj3_lost.rs` | H | H |")
(P / "rows.md").write_text(s)
k = (P / "kills.md").read_text()
k = k.rstrip("\n") + "\n" + "\n".join([
    "| `fj3_flag_sibling_values` | `--sibling` without its `value_parser` (`foo` exits 1, not 2); the \"sibling <k>: \" prefix dropped |",
    "| `fj3_at47_sibling_letter` | `used` from the chain's cards alone (`.chain(run.siblings.iter())` removed): letter A, and `create` refuses the printed command with AT15 |",
    "| `fj3_at47_sibling_hint` | line 2a's condition `true` (printed with `--sibling`, and on HN `hot`), or never, or after line 5; `s_is_at47_line` (the rows' helper) without line 2a's start (eleven more AT47 rows fail too) |",
    "| `fj3_at48_letters_alternatives` | the joiner \" or \" changed; a set joined other than by `seeds::and_list`; `member`'s \"any 2 of\" form |",
]) + "\n"
k = k.replace("| `fj3_member_renumbered_member_lines` | `member_lines` unmapped (leg 1); the `script:` line mapped too (leg 1);",
              "| `fj3_member_renumbered_member_lines` | `member_lines` unmapped (leg 1); the `script:` line left unmapped (leg 1, J3-PLAN-OPEN Q3);")
assert "the `script:` line left unmapped" in k
(P / "kills.md").write_text(k)
print("rows/kills: ok")
