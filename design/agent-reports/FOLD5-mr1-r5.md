# FOLD5-mr1-r5 — scoped re-review of fold 5

- **Target:** `design/SPEC_refugium_mr1.md` at `1227643` (fold 5), responding to
  `FOLD4-mr1-r4.md`.
- **Date:** 2026-09-26. **Reviewer:** independent agent, not the author.
- **Scope:** (1) does fold 5 close F4-1..F4-6 and the partial F3-7; (2) did
  fold 5 introduce a defect in the text it changed, in particular the
  tip-check tolerance arithmetic and scope-list consistency. No fresh audit
  of untouched text.

**Counts (new findings): 0C / 1I / 1M / 0N**

## Verdicts

| ID | Verdict | Note |
|---|---|---|
| F4-1 | closed | Tolerance is now 180 days + 20 days/year since anchor, override `--accept-tip`, scope named explicitly (`create`, `upgrade`, `current`, `member`/`address` without `--for-spend`; never `export`, `decode`, `verify`, `member --for-spend`). Honest-tip margin grows over time (see arithmetic) so it no longer refuses honest owners. New residual: the growing tolerance itself lets moderate-size typos through after enough years — F5-1. |
| F4-2 | closed | Coverage sentence now reads "...without the override, provided the owner's tip was not ahead of the real one (the §7 tip check bounds that)." |
| F4-3 | closed | New sentence: "It refuses `--as md1`: a card carries no such mark," directly after the descriptor/policy no-label sentence. |
| F4-4 | closed | §2 now says "derived from mk1 cards. Engrave those same cards: the stub binds the (0,0) policy id, not the xpub..." — guarantee no longer overstated. `verify`'s signature is now `--keys <mk1…|records>`, matching the §7 preamble's list of verbs accepting records. |
| F4-5 | closed | Vector list gained "a one-leaf tree with a real and with a NUMS internal key," alongside the pre-existing "a leaf that is itself an `or_d`" (which already covers the inner-split case). Together these cover both axes F4-5 asked for (plain one-leaf, and one-leaf-with-inner-split), plus the NUMS axis F4-6 needed. |
| F4-6 | closed | Rationale replaced: "exactly like a larger tree, whatever the internal key (NUMS included)," dropping the false "key path is always the other way to spend" claim. Rule and worked example (`tr(K,and_v(v:pk(H),after(N)))` → branch 0, slot 16) unchanged. |
| F3-7 | partly (unchanged by this fold) | This fold did not touch `--for-spend`/`--as md1` interaction with `--open-slot`; F4-3's fix (refusing `--as md1` under `--for-spend`) is orthogonal to F3-7's original open-slot-bypass concern, which fold 4 already closed. No regression, but confirm F3-7 was fully closed at fold 4, not reopened here. |

No prior ID left open by this fold except the pre-existing partial status of F3-7, which fold 4 (not fold 5) already recorded as closed via `--open-slot`; fold 5 makes no further change to it.

## Question 2 — the changed text

### (a) Tip-check tolerance arithmetic

Tolerance(t) = 180 + 20·t days, t = years since anchor.
Honest drift, per the report's measured rates: 4.6–16 days/year (spec text
states "5–16" in recent eras; genesis→840,000 average ≈16.14 d/yr).

Margin(t) = Tolerance(t) − 16·t = 180 + 4·t days (using the worst-case 16
d/yr rate). This is monotonically increasing, so an honest tip never
exceeds the tolerance at any elapsed time:

- t = 50: Tolerance = 180 + 1000 = 1180 days. Honest drift ≤ 16·50 = 800
  days. Margin = 380 days. Inside.
- t = 100: Tolerance = 180 + 2000 = 2180 days. Honest drift ≤ 16·100 = 1600
  days. Margin = 580 days. Inside.

So F4-1's headline complaint (honest tips refused after 12–39 years under
the old fixed 180-day rule) is resolved for the full 100-year horizon
checked, with growing rather than shrinking margin.

### (b) Typo detection at year 0, 20, 50

Height range 900,000–2,000,000 (6–7 digits), 10 min/block for the
implied-time comparison.

**Order-of-magnitude typos (dropped or extra digit)** — e.g. 900,000 typed
as 1,900,000 (extra leading digit) or as 90,000 (dropped digit):
- 900,000 → 1,900,000: Δ = 1,000,000 blocks × 10 min = 10,000,000 min =
  6,944.4 days (≈19.0 years).
- 900,000 → 90,000: Δ = 810,000 blocks × 10 min = 8,100,000 min = 5,625
  days (≈15.4 years).

Both vastly exceed Tolerance(0)=180, Tolerance(20)=580, Tolerance(50)=1180,
and even Tolerance(100)=2180. **Caught at year 0, 20, 50 (and 100).**

**Low-place-value digit transposition** — e.g. swapping two adjacent
digits in the tens/hundreds place, such as 1,234,567 ↔ 1,234,657:
Δ ≈ 90–8,100 blocks × 10 min ≈ 0.6–56 days. This is below even
Tolerance(0) = 180 days. **Not caught at year 0, 20, or 50 — but this gap
already existed under the pre-fold fixed-180-day rule** (unchanged by this
fold; not a new defect).

**Mid-place-value digit transposition** — e.g. swapping digits at the
ten-thousands place, 1,234,567 ↔ 1,324,567: Δ = 90,000 blocks × 10 min =
900,000 min = 625 days:
- Tolerance(0) = 180: 625 > 180 → caught.
- Tolerance(20) = 580: 625 > 580 → caught (barely; margin 45 days).
- Tolerance(50) = 1180: 625 < 1180 → **not caught.**

Under the pre-fold fixed-180-day rule this same typo would have been
refused **forever** (625 > 180 at any elapsed time). The fold's fix for
F4-1 necessarily trades that away: because the tolerance now grows without
bound (20 days/year, no cap), any typo whose time-error is below
180 + 20t for the plan's actual elapsed time t eventually stops being
refused, even though it would have been caught earlier in the anchor's
life. This is a genuine, if gradual, reintroduction of the exact risk
F3-2/F4-1 were about — an owner mistypes a height, e_hi moves, and the
heir's default scan misses the funded epoch — for typos in roughly the
600–2,000-day-equivalent range, once the anchor is old enough. Filed as
F5-1 (Important) below.

### (c) Scope-list consistency with other `--height`/`--time` sections

Checked every verb signature and prose mention against the new §7 scope
sentence ("`create`, `upgrade`, `current`, and `member` and `address`
without `--for-spend`... `export`, `decode`, `verify` and `member
--for-spend` never run this check"):

- `create`, `upgrade`: require `--height H --time T` (§7 bullets) — check
  applies. Consistent.
- `current`: requires `--height H --time T` (§7 bullet) — check applies.
  Consistent.
- `member`: requires `--height H --time T`, has a real `--for-spend` flag
  (line 326) — check applies except with `--for-spend`. Consistent, and
  matches the exclusion list's explicit "`member --for-spend`".
- `address`: requires `--height H --time T` (line 332–333) but its flag
  list (`--change`, `--open-slot`, `--accept-deadline`, `--beyond-horizon`,
  `--accept-stub-mismatch`) **has no `--for-spend` flag at all.** The new
  scope sentence's phrasing — "`member` and `address` without
  `--for-spend`" — reads as if both verbs can take `--for-spend`, which is
  false for `address`. The exclusion list on the next line gets it right
  ("`member --for-spend`" only), so the check's actual behavior is
  unambiguous and correct (address always runs the check, since it can't
  pass `--for-spend`) — this is a wording defect in the summary sentence,
  not a functional one. Filed as F5-2 (Minor).
- `export`: takes optional `--height H --time T` (one of its alternate arg
  groups) but is explicitly excluded. Consistent.
- `decode`, `verify`: neither takes `--height`/`--time` at all — consistent
  with being listed in the exclusion (redundant but harmless).

## New findings

### F5-1 — Important — the growing tip-check tolerance eventually stops catching moderate-size height typos that the pre-fold fixed tolerance always caught
**Section:** §7 preamble (tip-check tolerance).
The fix for F4-1 replaced a fixed 180-day tolerance with 180 + 20 days/year
since the anchor, uncapped, to stop the check from refusing honest tips
after 12–39 years. That same unbounded growth means any height error whose
implied-time discrepancy is below 180 + 20t days at elapsed time t goes
undetected once the anchor is old enough — including errors far larger
than plausible honest drift (16 d/yr) but still owner-typo-sized. Worked
example: a digit transposition producing a 625-day discrepancy (§ above)
is caught at year 0 and year 20 but silently passes from roughly year 22
onward, including at year 50 (tolerance 1180 > 625). Under the pre-fold
fixed 180-day rule this exact typo would have been refused at any age.
This reopens the funds-recovery risk the check exists to close (a mistyped
height moves e_hi so the owner funds an epoch the heir's default scan
won't reach), just gated behind decades of elapsed time instead of never
happening.
**Fix:** Cap the tolerance (e.g. stop growing after some bound, or bound it
by a rate close to the measured max drift plus a small fixed margin rather
than letting it grow linearly forever), or widen it only using an actual
measured rate at check time (e.g. accept a range of implied dates computed
from 9–10.5 min/block) rather than a per-year allowance that has no
ceiling.

### F5-2 — Minor — scope sentence implies `address` takes `--for-spend`, which it does not
**Section:** §7 preamble ("`member` and `address` without `--for-spend`").
`address`'s own flag list (line 332–333) has no `--for-spend` option; only
`member` does. The exclusion list two lines later ("`member --for-spend`")
gets this right, so the check's actual behavior is unambiguous and
correct — `address` always runs the tip check. But the summary sentence's
phrasing reads as a parallel construction ("member and address, [both]
without --for-spend"), which could mislead an implementer into adding a
`--for-spend` flag to `address` or believing one already exists.
**Fix:** Reword to "`create`, `upgrade`, `current`, `address`, and `member`
without `--for-spend`" (or otherwise make clear only `member` has that
flag).
