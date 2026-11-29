#!/usr/bin/env python3
"""J3 plan review r2: file every Minor and Nit as deferred-minor (one entry per slice report).
Usage: python3 defer_minors.py <plan worktree>"""
import pathlib, sys
p = pathlib.Path(sys.argv[1]) / "design" / "FOLLOWUPS.md"
s = p.read_text()
anchor = "### `mr-fold-j1-plan-r3-build-stop-and-ask`"
assert s.count(anchor) == 1
WHY = "- **Why deferred:** owner ruling 2026-10-06 21:25 UTC (Minors and Nits are not fixed in the same PR; no re-review round for them); the review's Importants are folded by the J3 plan's r2 fold.\n"
TAIL = "- **Status:** `deferred-minor`\n- **Tier:** `v0.1-nice-to-have`\n\n"
E = []
def entry(slug, title, rep, commit, counts, items, owner):
    E.append(f"### `{slug}` — fold J J3 build plan review r2, slice {title}: the Minors and Nits, deferred\n\n"
             f"- **Surfaced:** 2026-10-18, the J3 build plan's review r2, slice {title} (`design/agent-reports/plan-fold-j3-r2-{rep}.md`, persisted in `{commit}`), {counts}; plan lines at `a5c1b21a`.\n"
             "- **What:** by id (each report holds its full text and fix):\n" + "".join(f"  - {i}\n" for i in items)
             + WHY + f"- **Owning phase:** {owner}\n" + TAIL)
entry("mr-fold-j3-plan-r2-front-M-deferred-minors", "`front-M`", "front-M", "a726eedf", "0C/0I/2M/2N", [
  "M-1: spec §5f *`--sibling <mr1>`*: \"a card of this chain given as `--sibling` changes nothing\" is false when that card is given only as `--sibling` (its letters join `used`); fix \"…keeps AT47's letters off the letters it names\".",
  "M-2: plan §3.2 Q1 and FOLLOWUPS `mr-fold-j3-plan-open-questions` **What** still say \"its live base card's hot seat\"; the r1 fold's spec sentence reads \"its own base card's, else its live base card's\" (text only).",
  "N-1: WORDING_REVIEW's heading \"J3 build plan (J3-W127 to J3-W139)\" holds J3-W140, placed before J3-W139.",
  "N-2: §4.1 says the `fj3_` filter runs \"the J3 rows and the capture test\"; the capture test is `#[ignore]`d, so it runs the rows only.",
], "the J3 plan r3 (M-2, N-1, N-2 are plan and record text; M-1 is spec wording, for the same pass).")
entry("mr-fold-j3-plan-r2-OG-S-deferred-minors", "OG-S (steps 5 to 7)", "OG-S", "3ffbb12a", "0C/0I/2M/1N", [
  "M-1: M-O41 (AT45's <L> from the positional card, not `live_letter`) survives every row; the report gives a leg (HN positional with `--card <HN1>`, `signer@0 --held @1`, wants HN1's child letter). M-O37 stays *Not covered*.",
  "M-2: AT47 line 10's \"add `--root-letters <letters>` after `--no-other-addenda` or the last `--card`\" is pinned as text only; optional leg: fill `fj3_at47_runs_carry_over`'s command with the flag inserted there.",
  "N-1: `fj3_at47_check3_form` pins the check-3 form's `mr procedure a-new-set-when-letters-run-out` as text only (J2's page, run elsewhere).",
], "the J3 build (M-1, M-2 and N-1 as optional legs beside their rows, else §7's known gaps).")
entry("mr-fold-j3-plan-r2-HK-tail-deferred-minors", "HK-tail (steps 8 to 13)", "HK-tail", "2d9f0c88", "0C/1I/0M/1N", [
  "N-1: T17 and step 12's *Items* say `member --compromised --for-spend` prints the destination rule's (b) and (c) lines; since Q9 B+ it prints a changed header, (a), (b) and (c), as T10's lead says.",
], "the J3 plan r3.")
entry("mr-fold-j3-plan-r2-L-V-deferred-minors", "L-V (steps 3 and 4)", "L-V", "6bd65e6e", "0C/2I/3M/1N", [
  "M-1: L's *Decisions*, L-Q1 and V-D6 still say an addendum's hot seat is its live base card's (`live_base_of`); the blocks take the own base card first (`own_base_of`), after the r1 fold's L I-1. Absorbs r1 L M-5.",
  "M-2: `fj3_retired_hot_warning`'s AH leg prints the retired-hot remedy, and no leg runs it (HN's leg does); fails by refusal at worst.",
  "M-3: L mutations surviving every row, each unreachable or needing two unusual conditions: `no_plate_left` reading plain `root` as destroyed; `form_of`'s absolute tie; `form_of`'s longest relative lock; `SeedAnalysis::compromised`'s `root` clause; time rounding, the fingerprint test and the alone-retain (r1 L M-2, N-2).",
  "N-1: r1 V N-1 (step 4's \"Expected: `unexpected: 1`\" has no stop rule) is still unfixed.",
], "the J3 plan r3 (M-1, N-1 are plan text); M-2 to the J3 build as an optional leg; M-3 to §7's known gaps in the J3 plan r3.")
s = s.replace(anchor, "".join(E) + anchor)
p.write_text(s)
print(len(E), "entries")
