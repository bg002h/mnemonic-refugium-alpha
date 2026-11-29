#!/usr/bin/env python3
"""J3 plan review r2 fold: port the three Importants into the parts.
Code and rows are taken from the dev tree (/scratch/code/shibboleth/mr-j3-r2-dev,
fmt-clean, measured); prose, kills and bookkeeping are replaced by exact text.
Run once, on the pre-r2-fold parts."""
import pathlib, subprocess, sys
P = pathlib.Path("/scratch/code/shibboleth/mr-j3-parts")
DEV = pathlib.Path("/scratch/code/shibboleth/mr-j3-r2-dev")

def rep(name, old, new, cnt=1):
    p = P / name; s = p.read_text()
    if s.count(old) != cnt:
        sys.exit(f"{name}: {s.count(old)} of {old[:120]!r}")
    p.write_text(s.replace(old, new))

def fn_text(src, name):
    a = src.index(f"fn {name}() {{")
    b = src.index("\n}\n", a) + 3
    return src[a:b]

def head(path):
    return subprocess.run(["git", "show", f"HEAD:{path}"], cwd=DEV, capture_output=True, text=True, check=True).stdout

# ---- rows: whole functions from the dev tree ----
for part, f, name in [("H-red.md", "crates/mr-cli/tests/fj3_at47.rs", "fj3_compute_renumbered_shape"),
                      ("V-red.md", "crates/mr-cli/tests/fj3_los.rs", "fj3_retired_hot_no_line"),
                      ("G-red.md", "crates/mr-cli/tests/fj3_los.rs", "fj3_destroyed_item_lines")]:
    old = fn_text(head(f), name); new = fn_text((DEV / f).read_text(), name)
    assert old != new
    rep(part, old, new)

# ---- H1: drop h_path_words and h_parts (as the dev tree) ----
h = (P / "H-green.md").read_text()
a = h.index("/// §5f *AT48*, \"\\<path\\> is that path's keys in summary words\"")
b = h.index("/// §5f *Paths*, a relative part's words")
assert h[a:b].count("fn h_parts(") == 1
(P / "H-green.md").write_text(h[:a] + h[b:])

# ---- H3: at48_line's words ----
rep("H-green.md", """    let shape = card.shape(k).ok()?;
    let map = shape.card_seat_map();
    let root = &shape.evaluator().walk().root;
    let words = |p: &mr_codec::paths::Path| lost_text::h_path_words(root, &p.leaves, &map, letters);
""", """    let words = |slot: usize, p: &mr_codec::paths::Path| lost::path_key_words(card, k, slot, p);
""")
rep("H-green.md", "&words(&o.path),", "&words(o.slot, &o.path),", 2)
rep("H-green.md", "&words(&x.path),", "&words(x.slot, &x.path),")
# the H3 block must now equal the dev tree's sweep.rs from its `use` line
sw = (DEV / "crates/mr-cli/src/lost_or_stolen/sweep.rs").read_text()
h = (P / "H-green.md").read_text()
assert sw[sw.index("use mr_codec::lost::{self"):] .rstrip("\n") in h, "H3 differs from dev sweep.rs"
lt = (DEV / "crates/mr-codec/src/lost_text.rs").read_text()
assert "h_path_words" not in lt

# ---- H prose ----
rep("H-green.md", """run given two or more cards), `h_path_words(root, leaves, map, letters)`
with its private walk `h_parts` (<path>, below), `h_relative(rel)` ("<n> blocks" or "<d> days"),""",
"""run given two or more cards), `h_relative(rel)` ("<n> blocks" or "<d> days"),""")
rep("H-green.md", """- **<path>** ("that path's keys in summary words", §7 `address`, *A path in
  words*): the path's keys only, read from the shape's template tree over
  the path's leaves (`Path::leaves`, node ids): a key is its card seat's
  letter; a `multi` "<k> of {…}" with its keys' letters (a 2-of-2 `multi`
  too: TRACE's "2 of {B, F}" on RV); a `thresh` "<k> of {…}" with each of
  its branches on the path, a branch of two or more parts in parentheses; a
  `tr()` key path its internal key's letter; any other node its parts on
  the path (an `and` both, an `or` the branch on the path); locks and
  hashes no word; the parts joined by " and ". The minimal signing sets
  cannot give these words (a 2-of-2 `multi` and two `pk`s have the same one
  set), so the tree is read (decision H-D2).""",
"""- **<path>** ("that path's keys in summary words", §7 `address`, *A path in
  words*): step G's `lost::path_key_words(card, k, slot, path)` (G2), the
  walk AT43's <path> uses, so AT43 and AT48 word one path alike: it reads
  the slot's template tree over the path's leaves, a key as its card
  seat's letter, a `multi` "<k> of {…}" (a 2-of-2 `multi` too: TRACE's "2
  of {B, F}" on RV), and a `thresh` with a lock child as its remaining
  quorum ("1 of {B, C}"). The minimal signing sets cannot give these words
  (a 2-of-2 `multi` and two `pk`s have the same one set), so the tree is
  read (decision H-D2; H1 has no walk of its own since J3 plan review r2
  HK-tail I-1).""")
rep("H-green.md", "| `fj3_at48_text` | `at48_line`'s first form (`Form::Relative`), `h_path_words` \"D\"/\"B\",",
    "| `fj3_at48_text` | `at48_line`'s first form (`Form::Relative`), `path_key_words` \"D\"/\"B\",")
rep("H-green.md", """| `fj3_compute_renumbered_shape` | <path> in card seats from the tree ("2 of {B, F}"); no AT48 line for shape 0 (<U> = {@0} opens it now); the codec leg | M18 (`multi` as letters: "B and F"); M3 |""",
"""| `fj3_compute_renumbered_shape` | <path> in card seats from the tree ("2 of {B, F}"); no AT48 line for shape 0 (<U> = {@0} opens it now); the codec leg; the thresh leg (J3 plan review r2 HK-tail I-1: `wsh(thresh(2,pk(@0),s:pk(@1),sln:after(1001000)))`, `ms1@1 --held @0`, "Its 1 of {B, C} path") | M18 (`multi` as letters: "B and F", on G2's `path_key_words` since the r2 fold); M3; the thresh leg: G's M26 (`k_rest` = k, the lock child not subtracted) and AT48's <path> by H1's old walk (`h_path_words`, the pre-fold code), each ran in the r2 fold (M26: this row and `fj3_destroyed_at43_path_words` fail; the old walk: only this row) |""")
rep("H-green.md", """  defines (`h_shape`, `h_path_words`, `h_parts`, `h_relative`,""",
    """  defines (`h_shape`, `h_relative`,""")
rep("H-green.md", """- **H-D2.** Decided: <path> is read from the shape's template tree over the
  path's leaves (H1's `h_path_words`), never from `Quorum`. Consequence:
  `multi(2,@0,@2)` reads "2 of {B, F}" (TRACE `fj3_compute_renumbered_shape`),
  not "B and F", which the one minimal set {@0, @2} would give (measured:
  the `Quorum`-based draft printed "B and F" and "B and C"). Section G's
  AT43 <path> must give the same words for the same path (G's progress
  notes a tree walk too): the lead compares the two.""",
"""- **H-D2.** Decided (J3 plan review r2 HK-tail I-1): <path> is step G's
  `lost::path_key_words` (G2), the walk AT43 uses, so AT43 and AT48 word a
  path alike (a `thresh` with a lock child reads its remaining quorum, "1
  of {B, C}"); H1 has no walk of its own, and never reads `Quorum`.
  Consequence: `multi(2,@0,@2)` reads "2 of {B, F}" (TRACE
  `fj3_compute_renumbered_shape`), not "B and F", which the one minimal
  set {@0, @2} would give; on `wsh(thresh(2,pk(@0),s:pk(@1),sln:after(1001000)))`
  with C stolen and B held, AT48 reads "Its 1 of {B, C} path opens to you
  at height 1,001,000", as AT43 reads "its 1 of {B, C} path" (measured
  in the r2 fold; H1's old walk printed "2 of {B, C}"). Row
  `fj3_compute_renumbered_shape`'s thresh leg pins it.""")
rep("H-green.md", """- **<path> past the simple forms** (a `thresh` of sub-policies, a `tr()`
  key path, a mixed `and`/`or` within a `thresh`): built by H-D2's walk, not
  reached by a row; every row's <path> is a key or a `multi`.""",
"""- **<path> past the simple forms** (a `thresh` of sub-policies, a `tr()`
  key path, a mixed `and`/`or` within a `thresh`): G2's walk (H-D2), which
  G's `fj3_destroyed_at43_path_words` pins for AT43; no H row reaches them
  but the thresh leg of `fj3_compute_renumbered_shape` (a `thresh` with a
  lock child).""")
rep("H-green.md", """- `H-planowned.md`'s `part_h` on a copy of `c54b294f`'s `design/`""",
"""- J3 plan review r2 fold (HK-tail I-1): H1's `h_path_words` and `h_parts`
  deleted and H3's `words` calling G2's `path_key_words`, measured on the r1
  fold's replay head `2dc2f49c` (`/scratch/code/shibboleth/mr-j3-r2-dev`):
  `4202 tests run: 4202 passed, 34 skipped`, fmt, clippy and rustdoc 0.
  M18 is restated on G2 (`path_key_words`' `multi` arm as `keys.join(" and ")`):
  nine rows fail, `fj3_compute_renumbered_shape` and `fj3_at48_shortfall`
  among them. The thresh leg fails under G's M26 (`k_rest` = k) and under
  the pre-fold H1 and H3 (`design/plan-fold-j3-parts/r2-fold/mut-results.txt`).
- `H-planowned.md`'s `part_h` on a copy of `c54b294f`'s `design/`""")

# ---- kills (§4.3) and the V and G row tables ----
rep("kills.md", """| `fj3_compute_renumbered_shape` | M18 (`multi` as letters: "B and F"); M3 |""",
"""| `fj3_compute_renumbered_shape` | M18 (`multi` as letters: "B and F", on G2's `path_key_words` since J3 plan review r2); M3; its thresh leg (J3 plan review r2 HK-tail I-1): G's M26 (`k_rest` = k) and AT48's <path> by H1's old walk, each ran in the r2 fold |""")
rep("kills.md", """| `fj3_retired_hot_no_line` | the children always "differ" (ran, M28); also""",
"""| `fj3_retired_hot_no_line` | the children always "differ" (M28: its HN kept-hot-seat successor leg, J3 plan review r2 L-V I-1; ran in the r2 fold: only this row fails); also""")
rep("V-green.md", """| `fj3_retired_hot_no_line` (new) | `retired_warnings`' `hot` arm, `hot_card` | the children always "differ" (ran, M28); also""",
"""| `fj3_retired_hot_no_line` (new) | `retired_warnings`' `hot` arm, `hot_card`; HN with its kept-hot-seat successor (the children agree: no line) | the children always "differ" (M28: its HN kept-hot-seat successor leg, J3 plan review r2 L-V I-1; ran in the r2 fold: only this row fails); also""")
rep("kills.md", """| `fj3_destroyed_item_lines` | M10 (`Item::Card` line dropped) |""",
"""| `fj3_destroyed_item_lines` | M10 (`Item::Card` line dropped); `named` without `hot` (L1's `Item::Hot => {}`; J3 plan review r2 L-V I-2; ran in the r2 fold: only this row fails) |""")
rep("G-green.md", """| `fj3_destroyed_item_lines` | `at44`'s `hot` (same child), `card`, `journal` lines after AT44 | M10 (`Item::Card` line dropped) |""",
"""| `fj3_destroyed_item_lines` | `at44`'s `hot` (same child), `card`, `journal` lines after AT44; with `hot` named, plain or `--destroyed`, no "seat @2 (hot): assumed safe" line (L1's `named`) | M10 (`Item::Card` line dropped); `named` without `hot` (L1's `Item::Hot => {}`; J3 plan review r2 L-V I-2; ran in the r2 fold: only this row fails) |""")

# ---- bookkeeping: B25, §2's table, NB ----
p = P / "lead-B-edits.md"; s = p.read_text().rstrip("\n") + "\n"
t = "row `fj3_compute_renumbered_shape` (its thresh leg)"
s += f"\n#### Edit B25: `design/FOLLOWUPS.md` (replace)\n\n````text\n{t}: `owed-to-build`.\n````\n\n````text\n{t}: `resolved <GH>` (RED <RED>).\n````\n"
p.write_text(s)
rep("fill.py", '"NB": "24",', '"NB": "25",')
rep("fill.py", """| **J3 plan review r1 L I-1** | an addendum's hot seat and hot entry its own base card's, else its live base card's | L, V | S |\"\"\"""",
"""| **J3 plan review r1 L I-1** | an addendum's hot seat and hot entry its own base card's, else its live base card's | L, V | S |
| **J3 plan review r2 HK-tail I-1** | AT48's <path> by G2's `lost::path_key_words`, AT43's walk | H | H |\"\"\"""")
rep("lead-s3.md", """    filed `deferred-minor`, one entry per report.
""", """    filed `deferred-minor`, one entry per report.
20. **D20: the plan's review r2** (four slice reports,
    `design/agent-reports/plan-fold-j3-r2-*.md`, 0 C / 3 I; folded at
    the owner's "Opus/Fable decide all"; the fold's record
    `design/agent-reports/plan-fold-j3-r2-fold.md`): each Important is
    folded with its report's fix text, and every new leg names the
    one-line mutation it kills, each run in the fold and killed:
    - HK-tail I-1: AT48's <path> is step G's `lost::path_key_words`
      (H3's `words`); H1's `h_path_words` and `h_parts` are deleted;
      H-D2 is rewritten; `fj3_compute_renumbered_shape` gains the thresh
      leg (`wsh(thresh(2,pk(@0),s:pk(@1),sln:after(1001000)))`, `ms1@1
      --held @0`, "Its 1 of {B, C} path"). **Decided:** (a) the walk is
      step G's (edit G2), not step L's as the report says, so H-D2 and
      the prose name G2; consequence: none (H follows G); (b) the leg
      builds its card inline with `two_seats`' arguments, since
      `two_seats` is private to `fj3_common`; consequence: no edit to
      `fj3_common`; (c) M18 is restated on G2's `multi` arm, since H1's
      is gone; it still fails `fj3_compute_renumbered_shape` and
      `fj3_at48_shortfall` (measured); (d) H's stop question no longer
      lists `h_path_words` and `h_parts`, and its *Not covered* names
      G2's walk.
    - L-V I-1: `fj3_retired_hot_no_line` gains the report's HN leg with
      its kept-hot-seat successor (no `hot` line); it kills M28, so the
      Kills cells (§4.3, V) say so.
    - L-V I-2: `fj3_destroyed_item_lines` gains the report's leg (HN,
      `--destroyed hot --held @0` and `hot --held @0,@1`: no "seat @2
      (hot): assumed safe" line); it kills `named` without `hot`.

    **Decided:** only HK-tail I-1 changes what the build prints, so it
    alone has a FOLLOWUPS line (`mr-fold-j3-build`), closed by step 11's
    B25 (GH); L-V I-1 and I-2 add legs to rows whose lines are already
    owed. The r2 Minors and Nits are filed `deferred-minor`, one entry
    per report.
""")
print("ok")
