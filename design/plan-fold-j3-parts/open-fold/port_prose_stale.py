#!/usr/bin/env python3
"""J3-PLAN-OPEN answers' fold: the sections' prose that described the
built-A state of an answered question."""
import pathlib
import sys

P = pathlib.Path("/scratch/code/shibboleth/mr-j3-parts")


def rep(name, old, new, cnt=1):
    p = P / name
    s = p.read_text()
    if s.count(old) != cnt:
        sys.exit(f"{name}: {s.count(old)} of {old[:100]!r}")
    p.write_text(s.replace(old, new))


rep("M-green.md", """comes from the shape's evaluator). The one exception: `member`'s `script:`
line (a `member_lines` line starting "script: ") is kept as it is (Build
impact (13); candidate question M-Q1).""", """comes from the shape's evaluator), `member`'s `script:` line among them
(J3-PLAN-OPEN Q3, option B: the answers' fold dropped the exception
Build impact (13) had made for it).""")
rep("M-green.md", """27 wrong but unreached (M-Q3); 9 and 28 kept (M-Q1, M-Q2); 29 to 46 right.""",
    """27 wrong but unreached (M-Q3, J3-PLAN-OPEN Q5 A); 9 fixed too
(J3-PLAN-OPEN Q3 B); 28 kept (M-Q2, J3-PLAN-OPEN Q4 A); 29 to 46 right.""")
rep("V-green.md", """  the addendum bullet's list name it apart): step 7 refuses it neither at
  the hot seat (TRACE `fj3_refuse_hot_seat_item`'s `mk1@2` leg, exit 0)
  nor past the card's seats (candidate question V-Q1).""", """  the addendum bullet's list name it apart): step 7 does not refuse it at
  the hot seat (TRACE `fj3_refuse_hot_seat_item`'s `mk1@2` leg, exit 0);
  past the card's seats it is refused with the seat refusal (J3-PLAN-OPEN
  Q2, option B: the erratum to step 7's seat bullet; V-Q1 below).""")
rep("S-green.md", """  `letters_named`). `mr lost-or-stolen` takes no `--sibling`, so a
  sibling set's letters are not read (candidate question S-Q1). Rows""", """  `letters_named`), and each `--sibling` card's the same way
  (J3-PLAN-OPEN Q7, option C+; S-Q1 below). Rows""")
rep("S-green.md", """- **`mr-fold-j3-spec-asides` A2** (AT47's letter can be one a sibling set
  uses): ⚠ asked, S-Q1; built as A. Re-graded by the likelihood test:
  Important unless the owner accepts A (a printed command fails as
  printed; it fails closed).""", """- **`mr-fold-j3-spec-asides` A2** (AT47's letter can be one a sibling set
  uses): re-graded Important by the likelihood test (a printed command
  failed as printed), asked as S-Q1, and decided J3-PLAN-OPEN Q7, option
  C+ (S-Q1 below): rows `fj3_at47_sibling_letter`, `fj3_at47_sibling_hint`.""")
rep("H-green.md", """decisions, not wordings: <path> (H-D2), "time <t>" (H-D6), <letters> with
several alternatives (H-Q1).""", """decisions, not wordings: <path> (H-D2), "time <t>" (H-D6); <letters> with
several alternatives is the spec's own text now (J3-PLAN-OPEN Q8's
erratum).""")
rep("H-green.md", """- **<letters> with several alternatives of two or more seats** (H-Q1): no
  fixture reaches it.""", """- **<letters> with several alternatives of two or more seats** (H-Q1,
  J3-PLAN-OPEN Q8): no CLI fixture reaches it; the codec row
  `fj3_at48_letters_alternatives` pins `h_letters`' joins, not
  `fewest_with`'s order of the sets.""")
rep("K-green.md", """  hot-loss wording on a seed theft): **⚠ re-graded Important** by the
  advice lens on (b)'s new parenthetical, which this step builds: K-Q1.""", """  hot-loss wording on a seed theft): **⚠ re-graded Important** by the
  advice lens on (b)'s new parenthetical: K-Q1, decided J3-PLAN-OPEN Q9,
  option B+ (the header, (a) and (b) in the seed-theft wording, built
  here).""")
print("stale: ok")

# V's "What to build": the clap arg, step 3's read, step 7's arm
rep("V-green.md", """  <L,…>`, `value_parser = chain_text::parse_root_letters`); `held:
  Vec<String>` (`--held <seats>...`, `num_args = 1..`, `Append`); `height:""", """  <L,…>`, `value_parser = chain_text::parse_root_letters`); `sibling:
  Vec<String>` (`--sibling <mr1>`, `value_parser = common::CardString {
  mr1_only: true, md1: false }`; J3-PLAN-OPEN Q7); `held:
  Vec<String>` (`--held <seats>...`, `num_args = 1..`, `Append`); `height:""")
rep("V-green.md", """  step 3 `common::read_chain_cards(&values.strings, &a.chain.card,
  network)?`; step 4""", """  step 3 `common::read_chain_cards(&values.strings, &a.chain.card,
  network)?`, then each `--sibling` value by `common::read_card` over
  `common::card_value_strings`, its failure prefixed "sibling <k>: "
  (J3-PLAN-OPEN Q7); step 4""")
rep("V-green.md", """  (filling no seat) passes, any other → `at86_no_seat`; `root`,
  `mk1@<i>` (decision V-D8: not a seat ITEM), `card`, `journal` pass;""", """  (filling no seat) passes, any other → `at86_no_seat`; `mk1@<i>` past
  the card's seats → `no_such_seat(<item>, …)` (J3-PLAN-OPEN Q2, B; at
  the hot seat it passes, decision V-D8); `root`, `card`, `journal` pass;""")
# S's "What to build": the letters' set and line 2a
rep("S-green.md", """5. Letters: `used` = every letter any card given names (seat letters;
   each bundle entry's letter and child letter); `fresh` the others,""", """5. Letters: `used` = every letter any card given, or any `--sibling`
   card (`run.siblings`, J3-PLAN-OPEN Q7), names (seat letters; each
   bundle entry's letter and child letter); `fresh` the others,""")
rep("S-green.md", """7. Line 2 (room); line 3 per seat; line 4 (H-N); line 5 when line 3 or 4
   printed;""", """7. Line 2 (room); line 2a (`AT47_SIBLING_HINT`) when line 3 or 4 prints
   and `run.siblings` is empty (J3-PLAN-OPEN Q7); line 3 per seat; line 4
   (H-N); line 5 when line 3 or 4 printed;""")
print("stale 2: ok")

rep("H-green.md", """with its private walk `h_parts` (<path>, below), `h_letters(alternatives,
letters)` (<letters>), `h_relative(rel)`""", """with its private walk `h_parts` (<path>, below), `h_relative(rel)`""")
rep("H-green.md", """  defines (`h_shape`, `h_path_words`, `h_parts`, `h_letters`, `h_relative`,""",
    """  defines (`h_shape`, `h_path_words`, `h_parts`, `h_relative`,""")
s = (P / "H-green.md").read_text()
i = s.index("`h_opening(abs, rel)` (<opening>:")
j = s.index("\n\n", i)
s = s[:j] + """ **H4** replaces step 1's stub `h_letters` (R920, J3-PLAN-OPEN Q8) with
`h_letters(alternatives, letters)` (<letters>: each set's letters by
`seeds::and_list`, the sets joined by " or ").""" + s[j:]
(P / "H-green.md").write_text(s)
rep("S-green.md", """("next:"), `AT47_NO_PATH_CONVENTION` (line 2), `at47_seat(i, letter)`""",
    """("next:"), `AT47_NO_PATH_CONVENTION` (line 2), `AT47_SIBLING_HINT` (line
2a, J3-PLAN-OPEN Q7), `at47_seat(i, letter)`""")
print("stale 3: ok")
