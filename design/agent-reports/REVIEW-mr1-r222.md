# REVIEW-mr1-r222 — Sonnet re-check of the r221 fold (41e44e7d)

Tally: 0 / 0 / 1 / 2

Scope: `git diff ca56b63b 41e44e7d` (design/SPEC_refugium_mr1.md only),
read against REVIEW-mr1-r221.md. Spec lines are those of 41e44e7d.

## Per r221 finding

- M-1 (nested template invalid; unit choice): RESOLVED. The template is
  now `or_d(pk(@0), and_v(v:after(D), or_i(and_v(v:pk(@1), older(N1)),
  and_v(v:pk(@2), older(N2)))))` in `wsh()` (status Build impact (5),
  L5910-5916). It types (check 2) and the unit walk matches (check 3).
- M-2 (window): RESOLVED. "N1 and N2 each more than the short-delay
  threshold ... D(e) at most min(N1, N2) plus the short-delay threshold
  after the tip (no lower bound ...)" matches the derivation (see N-1).
- M-3 (§6 "near"): RESOLVED. §6 now reads "past or within the
  short-delay threshold of the tip" (about L13422-13424).
- N-1 (spend-line cite): PARTLY. §6 L13396-13399 now says "a build
  reading and not a spec section" and names E51, J3 F5 and
  `DEADLINE_SPEND`; the "not a spec section" caveat is what r221 asked
  for. The title "*Remedies that name a flag*" is new and is in no file
  of this repo (see M-1 below).
- N-2 (rewrap): ACCEPTED. About 20 status lines and 25 §6 lines are
  rewrapped, within the touched paragraphs only; no wider than the
  inserted text requires.

## Check 2: template typing (fragment rules; rust-miniscript is not
in ~/.cargo/registry, so not run)

- `pk(@0)` = `c:pk_k`: B, o n d u. So X of `or_d` is B d u, and e.
- `v:after(D)`: `after` is B (z); `v:` gives V. `v:pk(@1)` is V.
- `and_v(v:pk(@1), older(N1))`: V then B gives B. Same for @2.
- `or_i(B, B)`: B (both children one type). Never needs d on children.
- `and_v(v:after(D), or_i(...))`: V then B gives B.
- `or_d(X, Z)`: X is B d u e, Z is B: B at top, valid for `wsh`.
- Non-malleability: `or_i` is m when one child has s (both do, via
  `pk`); `or_d` needs e on X (`pk` is e) and s on X or Z. Timelocks:
  `after(D)` and `older()` are different kinds; no height/time mix.
  Valid, sane `wsh` miniscript.

## Check 3: §5a walk and §5b rows

- Split `or_d`: alternatives `pk(@0)` and the `and_v`. The second holds
  an inner split (`or_i`), so it is no branch; the walk descends it
  (conjunction). Branches in pre-order: 0 `pk(@0)`, 1 and 2 the `or_i`
  alternatives. `after(D)` sits beside the inner split, so it is in no
  branch: the root unit, which comes after the last branch (unit 3).
- Lock-holding units in unit order (§5b L9143-9146): branch 1 (older N1),
  branch 2 (older N2), root (after D); branch 0 has no lock. L = 3, so
  S = 19 (at most 32). Row 16 + k, k = 0..2: row 16 opens branch 1, row
  17 branch 2, row 18 the root unit. Row 18 therefore opens `after(D)`
  alone and keeps both `older()`s as written. The spec text is correct.
- Open test (§6 L13057-13062: a path opens within T of the tip while
  the same path at slot 0 does not, or earlier than slot 0's by more
  than T): `pk(@0)` opens at the tip in both, so it is not counted.
  Paths 1 and 2 open at tip + N in the row and at max(D(e), tip + N) at
  slot 0; the gap is at most T iff D(e) <= tip + N + T for both N, hence
  min(N1, N2). The deadline guardrail meets only the opened `after`.

## Check 4: lost text and cites

- Word-level diff (ignoring `> ` markers): only intended changes. Words
  gone: "nesting", "the outer unit", "fix-list reading" (in §6 only,
  replaced by the E51 title), "near", and the old template. No other
  loss.
- Re-numbered cites in "Build readings of PRs 51 and 52" (L5880-5885):
  every range (§4 L7657-7669, §5 L8354-8358, §6 L13391-13443, §7
  L14376-14377, §7 create L15112-15126, §7 verify L16879-16906) is the
  old range shifted, and the line text at both ends is identical to the
  old ends (checked by diff of the ranges: §4, §5, §7 and §7 verify
  and create identical; §6 differs only by the reflow). The cites
  before L5880 (E47, PR 52) are unmoved. Correct.

## Check 5: style on changed lines

- Longest changed line, counted in characters with the `> ` or indent
  stripped: none over 74 (script over all added lines). No gendered
  pronoun. No list-marker starts. Quotes and backticks balance in the
  added text. No bare 0 or 1 in miniscript (`after(D)`, `older(N1)`;
  "branch 0" and "branches 1 and 2" are unit numbers, in prose). Every
  new *default* gives its reason (the spend-line default keeps its
  "a user refused a hand-out may mean to spend" reason).

## Findings

**M-1 (Minor). L13396-13398: the new cite title cannot be checked here.**
"errata E51 *Remedies that name a flag*" appears nowhere else in the
repo (spec E51 text is at L3073-3220 and the status entry L5832 says
"E51 fix-list reading"; r220 and r221 say "fix-list reading"). The
build's errata file is outside this repo, so a reader cannot confirm
the title, and the fold adds a quoted section name no review saw.
Fix: if the title is from the build's errata file, say "the build's
errata E51, its section *Remedies that name a flag*" and keep "fix-list
reading" as r221 suggested; otherwise revert to "E51 fix-list reading".

**N-1 (Nit). L5914-5920: condition (a) is sufficient, not necessary.**
"with N1 and N2 each more than the short-delay threshold" reads as a
requirement. An N <= T passes the open test whenever D(e) <= tip + T
too (slot 0 opens that path within T as well). r221 M-2 had it as a
necessary condition, which was over-stated. As a test construction it
is safe. Fix (optional): "choose N1 and N2 each more than the
short-delay threshold, so the window below is the whole condition".

**N-2 (Nit). L5832 vs L13397: two names for one cite.** The status
entry (L5832) says "errata E51 fix-list reading", §6 now says "errata
E51 *Remedies that name a flag*". Keep one form in both (see M-1).

## Disposition (spec thread)

- M-1: not a defect. The section title exists in the build's errata,
  `design/SPEC_ERRATA_mr_v0_1.md` L5749 in the build repo ("*Remedies
  that name a flag* (J2 F8, J3 F5, …)"); this review searched only the
  spec repo. Cite kept.
- N-1: kept. The test sets N1 and N2 itself, so the condition reads as
  the test's setup, not as a requirement on users.
- N-2: folded. The status entry now names the same section,
  "errata E51 *Remedies that name a flag*", as §6.
