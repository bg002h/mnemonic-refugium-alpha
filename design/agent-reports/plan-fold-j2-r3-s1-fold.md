# J2 plan r3: review of the S1 fold (`545ef9f6`)

Reviewer: Opus (independent of the fold author). Scope: the fold's diff
only, `git diff a2be0074..545ef9f6`, which includes the WIP commits
`8c56a73d`..`2801fe53`. Owner's scope, as in J2 r2. This is the last round
(Brian 2026-10-15): an Important goes to the build as a stop-and-ask item,
and only a Critical earns a fold.

Settled, not re-derived: Q2 = B stands; the Q12 side case is folded into
Q2's erratum, fold I's heir line included; Fable's Q2 Minor is deferred;
the plural `<NAME>_PLATES` and the ", and" join (as in T20) are accepted.
Taken as machine-verified from the brief: the replay, nextest, regtest,
fmt, clippy, trace-quote-check, the §2 check and the counts.

## Result: 0 Critical / 0 Important / 1 Minor / 1 Nit

Both findings come from `545ef9f6` (fold author Opus, high effort). Both
are text the fold left unchanged, not text it added.

## What I ran (installed `mr 0.1.0-dev (d7447993)`, scratch worktree at `d7447993`, since removed)

A scratch test (never committed) built each card with the repo's own
fixtures. For each card it filled the new line, as C5 prints it, with that
bag's plates, then ran `mr verify`.

| Case | `--seeds` fill | exit | bindings |
|---|---|---|---|
| RJ3H (`j3()`, `bob=heir:D,G`), first card | `D,G` comma | 0 | seed 1 → @3, seed 2 → @6, plates → @0, @1, @2, @4, @5 |
| same | D and G, one quoted value each | 0 | same |
| same | `D, G` (comma and space) | 0 | same |
| same | `G,D` (reversed) | 0 | seed 1 → @6, seed 2 → @3 (correct) |
| same | D alone (the old fill) | 1 | "seat @6, letter G: no seed and no plate given" |
| same | G alone | 1 | names seat @3 |
| J3 (Bob D, Carol G), one seat each | the one plate, every form | 0 | correct |
| Later card, addendum of N with `bob=heir:C,G` (Bob already the heir of @1; G new at @3); `--card "<N>"`; mk1 = the kit sheet's "if new" plates | `C,G`, each, `G,C` | 0 | C → @1, G → @3 |
| same | G alone | 0 | G → @3 |
| J1's A with `dan=heir:G` (the E2 fixture) | G | 0 | G → @3 |
| Seed replacement, N' `carol=heir:F` → S' `carol=heir:H` (@2 F → H) | H | 0 | H → @2 |
| same | `F,H` (the retired plate left in the bag) | 0 | H → @2; F bound to nothing |

- **Kit sheet.** RJ3H's kit bob lists exactly "ms1 plates: seed D, seed G"
  and "mk1 plates: seats @0, @1, @2, @4, @5", as the TRACE row says.
- **No wrong card or seat binding.** No fill in any case bound a seed or a
  plate to the wrong seat. Every fill that went wrong failed closed and
  named the seat.
- **Later cards.** On a later card, either reading of "that bag's ms1
  plates" exits 0 (with or without the parent seat's plate, or a retired
  seed's plate).

Text checks (a Python script, whitespace-normalized):
- C5's format string equals the line in spec §5e (with <chain cards>) and
  in §7 (without them).
- It also equals J2-W65's quote (`[ <chain cards>]` optional) and T17's
  and T18's manual blocks.
- J2-W41's amended quote is in the spec verbatim.
- Q13, B36 (both blocks) and the branch FOLLOWUPS (13) Q2 line agree.
- The spec has two `_PLATES that bag` lines, at L22705 and L26902. That
  matches step 0's expected `2`, and L26902 is where Q20's row cites it.

**Can `fj2_heir_check_two_seats` fail?** Yes:
- It pins the exact new literal through `position(...)`. The old text
  (`--seeds "BOB_PLATE"`, or Q2-B's text without S1) makes it panic.
- A build that printed one line per seat fails `count == 1`.
- Its last leg, D alone exits 1 naming @6, shows the old fill failing.
- At RED it is one of the 84 failures, and it passes from C on.
- `create_args(…, true)` gains `--root-first-card` at F, so it stays valid
  after F.

## Minor

- **M1** (from `545ef9f6`, left unchanged): spec §5c's procedure "An
  heir's plate check fails, or its string is gone" (L19822-19824) still
  paraphrases the check as `--seeds NAME_PLATE`. It also says "a new plate
  from the string it prints for kit NAME", in the singular. For an heir
  on two root-made seats this paraphrase no longer matches the line.
  - Likelihood test: it is a reference in the page text, not the line a
    holder fills, and following it with one plate fails closed (exit 1,
    names the seat).
  - It needs two conditions: an heir on two root-made seats, and a holder
    who follows the page's paraphrase in place of the checklist line.
  - Proposed: `deferred-minor`, with `mr-fold-j2-plan-s1-deferred-minor`.

## Nit

- **N1** (from `545ef9f6`, left unchanged): §7's heir plate check still
  says "run by the creator, who holds the plate until she hands it over".
  That is the singular "the plate" next to the new plural `<NAME>_PLATES`.
