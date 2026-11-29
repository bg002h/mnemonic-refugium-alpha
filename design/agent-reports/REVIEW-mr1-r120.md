# REVIEW-mr1-r120 — how far create checks, r119 re-check

Scope: `git diff 2460b386..41a83dca -- design/SPEC_refugium_mr1.md`
against `REVIEW-mr1-r119.md`. Read only; the spec was not edited.

## Verdicts on r119

| Item | Verdict | Note |
|---|---|---|
| M-1 suffix limited to rows created without `--lockup-no-window` | resolved | L11203-11205 now "on a lock-up row created without `--lockup-no-window`"; agrees with §7a step (2) L13424, L13438-13439 |
| N-1 "two horizons and the 180-day margin" | resolved | L9427 matches e₂ at L9396-9398 |
| N-2 printed text pointing at the spec | resolved | Now "of the `mr1` specification", the same phrasing as the printed text at L11252; no "spec's" in printed text |
| N-3 status entry wording | resolved | L3491-3492 says what was left as is, r119 line added with 0 / 0 / 1 / 3 |

## Reflow check of the status entry (L3487-3500)

Compared word by word with `git show 2460b386:design/SPEC_refugium_mr1.md`:
the only changes in the diff are the inserted words ("short lines and one
shared at-tip text left as they are; r119, `REVIEW-mr1-r119.md`: new 0 / 0 /
1 / 3, folded") and the re-wrapping of the lines after them, up to "The
thread "Create speed-up evaluation" proposed". No word lost or duplicated;
no stray "> " inside any line; the remaining lines of the entry
are unchanged from 2460b386. Lines over 78 characters at L3537 and L3555
pre-date this commit and are outside the touched ranges.

## New findings

**N-1 (Nit). Orphan "and" line (L9428-9429).** The N-1 edit left "and" on a
line of its own and then "e₂ rounds up to a whole Δ), and" on a short one.
*Fix:* rejoin: "converts the two horizons and the 180-day margin at 9
minutes a block and e₂ rounds up to a whole Δ), and", wrapped at 78.

**N-2 (Nit). Printed suffix has two "which" (L11203-11206).** "a later epoch
is checked at hand-out, which may then need `--reorder-slot`" … "or refuse
for a short lock-up window, which §7a step (2) of the `mr1` specification
handles". The second "which" can be read as attaching to the window.
*Fix:* "…, or refuse for a short lock-up window; the `mr1` specification's
§7a step (2) says what to do".

## Checked and found sound

- M-1 scope matches the creating rule: a row created with the flag repeats
  it at every hand-out, so the suffix is correctly withheld from it.
- Status entry counts (r119 new 0 / 0 / 1 / 3) match REVIEW-mr1-r119.md.
- No other text changed in the diff.

Counts (new findings): C / I / M / N = 0 / 0 / 0 / 2
