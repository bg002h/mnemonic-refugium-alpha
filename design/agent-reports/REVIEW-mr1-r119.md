# REVIEW-mr1-r119 — how far create checks, r118 Minor re-check

Scope: `git diff dc7b664b..2460b386 -- design/SPEC_refugium_mr1.md`
against `REVIEW-mr1-r118.md`. Read only; the spec was not edited.

## Verdicts on r118

| Item | Verdict | Note |
|---|---|---|
| M-1 `<date>` gloss | resolved | Right figure and reason; see numeric check |
| M-2 kit-note suffix vs §7a | partly | Lock-up pointer added, but not limited to a row created without the flag (I-1 below is Minor M-1) |
| M-3 "time axis" | resolved | Now "a card whose only kind is time"; the pair-axis case is stated |
| N-1 "S' stays S" | resolved | "never to slot 0"; the open-refusal exception is two lines below |
| N-2 ambiguous "it" | resolved | "outlasts e₂" |
| N-3 shared at-tip text | left as is | By decision |
| N-4 short ragged lines | left as is | By decision; no line over 78 chars in the touched ranges |

## Numeric check of the `<date>` gloss (L9421-9428)

- Horizon 10 years doubled: 20 years. §7 (L13286-13300, L9956-9958) takes
  the horizon in years of 365.25 days at 9 minutes a block: 58,440
  blocks a year, so 2H = 1,168,800 blocks.
- Plus one 180-day margin: 28,800 blocks (180 x 160). Total 1,197,600.
- e₂ is the first epoch whose D_k is strictly beyond tip + 1,197,600, so
  D_k(e₂) lies 0 to Δ further (Δ = 52,560 by default).
- Dated at 600 s a block (§6): 1,197,600 x 600 / 31,557,600 s =
  22.77 years; with one whole Δ more, 23.77 years. "About 23 to 24" is
  right for the default Δ. At Δ = 65,536 the top is 24.02 years, still
  "about 24".
- The reason given (9 minutes in §7, 600 s at print, e₂ rounded up to a
  whole Δ) is the correct one; the 180-day margin is correctly not
  singled out. The qualifier "e₂ above e_f" correctly excludes the
  c = e_f case that r118 noted.

## New findings

**M-1 (Minor). Kit-note suffix still names a window refusal for a row
that consented to the window (L11199-11201 vs L13440-13447).**
The new text, "(on a lock-up row, '... or refuse for a short window:
see the spec's §7a step (2)')", applies to any lock-up row the cap
stopped. A lock-up row created with `--lockup-no-window` repeats that
flag at every hand-out (§7a step (2), "for a row created with it"), so
it cannot refuse for a short window; the suffix is false for it. Only
a lock-up row created without the flag can.
*Fix:* "(on a lock-up row created without `--lockup-no-window`, '... or
refuse for a short window: see the spec's §7a step (2)')". Also
reword the clause so it parses: "which may then need `--reorder-slot`
or, on such a row, be refused for a short window (§7a step (2))".

**N-1 (Nit). "the horizon" in the gloss (L9426-9427).** "converts the
horizon and its 180-day margin" reads as the 10-year horizon, while e₂
uses twice the horizon (L9396-9398, L9433). Write "converts two
horizons and one 180-day margin".

**N-2 (Nit). Printed text points into the spec (L11200).** The suffix
sends the reader of a kit note to "the spec's §7a step (2)". Other kit
notes cite only flags and sections as `(r.. , §..)` tags in the spec,
not in printed text. Optional: print "see the heir's guide" or the
manual section the manual mirror uses, if one exists.

**N-3 (Nit). Status entry says "folded" (L3491).** r118's N-3 and N-4
were left as they are, as for r117's "folded". Say "Minors folded,
Nits N-1/N-2 folded" if the entry is to be exact.

## Checked and found sound

- No cross-reference broke: §5, §7, §7a step (2), "Moving to a new set"
  all exist and say what the new text says.
- N-1 text agrees with L13428-13447 (only the open refusal goes to
  slot 0) and with the ended-row case.
- M-3 parenthetical (a pair decided on the time axis on a height card is
  capped like any other) agrees with §6 **Axis** (L9288-9296).
- Status entry counts (new 0 / 0 / 3 / 4) match r118.
- No line over 78 characters in L3487-3500, L9395-9445, L11190-11205,
  L13420-13440.

Counts (new findings): C / I / M / N = 0 / 0 / 1 / 3
