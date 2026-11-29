# REVIEW mr1 r78 (minor-only re-check of the r77 fixes)

Verdict: 0 Critical, 0 Major, 0 Minor, 1 Nit (cosmetic).

## Checks
- Minor-1 (2587): applied with the reviewer's wording. Correct.
- Minor-2 (11671-11678): header now "(Closed, owner 2026-10-01: **only warn**, never refuse.)"; body "(the question was ...)". Matches the Q2/Q18/Q34/Q37 form. Correct.
- Nit-1 (2853-2855): applied. Correct.
- Nit-2 (3318): "(its text *default*, E47)". Correct.
- Nit-3: kept unchanged (2849, "Merging PRs thread"), verified by the spec thread. Fine.
- Nit-4 (2627-2629): reflowed as suggested; "so it stays" removed. Correct.
- Nit-5 (2695): "01:17" added; matches 2832, 3301, 8617, 9666. Correct.
- Lost content: none. Every '-' line is kept or reworded; the (l) clause, "(*default*, E47)" provenance and the Q38 question text survive.
- Q38 mentions (2587, 2628, 2790, 2844, 2849-2850, 2907, 3311, 3322, 4545, 9647, 11671) all agree: closed, only warn; the others cite Q38 only for seeds not matching a `00000000` fingerprint.

## Findings
- Nit-1 (2854-2855): the reflow left an overlong line ("are unchanged: warning was already the *default* (E47). **Build impact**: none; matches the") followed by a short "build." line. Cosmetic only; optionally rewrap. No content problem.
