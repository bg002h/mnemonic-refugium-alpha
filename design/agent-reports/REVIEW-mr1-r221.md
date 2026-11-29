# REVIEW-mr1-r221 — Sonnet re-check of the r220 fold (404c9fa9)

Tally: 0 / 0 / 3 / 2

Scope: `git diff a6c63880 404c9fa9` (design/SPEC_refugium_mr1.md only),
read against REVIEW-mr1-r220.md. Spec lines are those of 404c9fa9.

## Per r220 finding

- M-1 (open test passes for other causes): PARTLY. The §6 parenthetical
  (L13409-13413) and status (5) now name the general condition, and
  Build impact (5) adds a nested test. But the nested template is not
  valid miniscript and its window is incomplete (M-1, M-2 below), and
  the parenthetical says "near" (M-3).
- M-2 (note wording): RESOLVED. Two notes, picked by the open verdict,
  with a reason (§6 L13400-13407, status (5)).
- M-3 (note position): RESOLVED. "the line just before the spend line"
  in both places; spend line is "the last line before its why: line".
- M-4 (spend line scope and reason): RESOLVED, with a cite caveat
  (N-1 below). Stated once at the guardrail (§6 L13384-13391) with a
  reason, plus Build impact "none, as built".
- N-1 (empty value): RESOLVED (§7 verify L16868-16895: once-more asked
  only for a non-empty value with yes; default with reason added).
- N-2 (third condition "alone"): RESOLVED (§7 create L15101-15103,
  "(a record's hot seat included)"); consistent with the fourth
  condition.
- N-3 (§4 tag position): RESOLVED (§4 L7648-7660 and status (4),
  "after "warning: "").
- N-4 (ragged line): RESOLVED (reflowed through L16895).

## Findings

**M-1 (Minor). The nested test template is not valid miniscript.**
Status Build impact (5), the `or_d(pk(A), and_v(v:after(D),
or_d(and_v(v:pk(B), older(N1)), and_v(v:pk(C), older(N2)))))` test
(about L5902-5914). `or_d(X,Z)` needs X to be B, d, u. An
`and_v(v:pk(B), older(N1))` is never dissatisfiable (the spec's own
§5a text: the `and_v` form "is never dissatisfiable"), so the inner
`or_d` is ill-typed and a port cannot build the test. The template was
copied from r220 M-1 without a type check.
Fix: use `or_i` for the inner split: `or_d(pk(A), and_v(v:after(D),
or_i(and_v(v:pk(B), older(N1)), and_v(v:pk(C), older(N2)))))`. Both
`or_i` children are B, so it types. Also name the unit that "row
16 + k" opens by §5a's walk: the `after(D)` sits above the inner split,
so it may belong to the root unit (a lock outside every branch), not to
a branch; and `open` sets every lock of its unit to the minimum, so
confirm the inner `older()`s are not in that unit. If they are, the
example does not keep them (check against the walk before the test is
built).

**M-2 (Minor). The test window (derived, not copied) is incomplete.**
Same place. Re-derived from §6 (open test L13019-13027, L13045: a path
opens within the short-delay threshold T of the tip, or earlier than
its slot 0 counterpart by more than T). In the opened row, `after(D)`
is 1, so path B opens at tip + N1 and path C at tip + N2. At slot 0,
B opens at max(D(e), tip + N1). The open test passes when:
(a) N1 > T and N2 > T (else a path opens within T and the test
refuses), and (b) D(e) - tip - N <= T for each of N1, N2, i.e. D(e) <=
tip + min(N1, N2) + T. There is no lower bound: D(e) past is also
fine (that is test 1's case). The fold's "D(e) is within N1 plus the
short-delay threshold of the tip" is the right shape but misses (a),
uses N1 where it must be min(N1, N2), and reads as two-sided. The
deadline guardrail does not narrow it (the only absolute lock is the
opened one, excluded), and the horizon is not reached.
Fix: "with N1 and N2 each more than the short-delay threshold, at an
epoch whose D(e) is at most min(N1, N2) plus the short-delay threshold
after the tip".

**M-3 (Minor). "past or near" in §6 is wrong for "near".** §6
L13411-13412: "slot 0's own deadline at that epoch past or near". Near
in §6 means within `--min-lead` (30 days default), longer than T (about
two weeks). A slot 0 deadline 20 days off is "near" but the opened path
opens 20 days earlier than slot 0's, more than T, so the open test
refuses, not passes. The old text said "within the short-delay
threshold of the tip", which was right.
Fix: "slot 0's own deadline at that epoch past or within the short-delay
threshold of the tip".

**N-1 (Nit). The spend-line cite points to text the spec lacks.**
§6 L13387-13388 and status L5831-5833 cite "the build's errata E51
fix-list reading, journey J3 F5". The spec has E51 text (L3073-3110,
L3149) but nothing on the spend line, and no "J3 F5" (only "journeys r6
J3 N-D", L5094, L15871, a different item). Judgment: acceptable as
provenance, since the reason is given in its own words ("a user refused
a hand-out may mean to spend...") and the status entry says "the
build's". In the normative §6 body it can mislead a reader who looks up
J3 F5. Suggested wording for §6: "(*default*, as built, a build
comment's E51 fix-list reading, journey J3 F5, not a spec section;
build readings of PRs 51 and 52, item 5: a user refused ...)". The
status entry can keep its wording. (Not verified: whether E51's "the
`address` reminder on a refused run", L3100, is this line; if so cite
that instead.)

**N-2 (Nit). Wide rewrap.** The status entry is rewrapped from item (1)
through the end (about 140 lines) and §7 verify about 25 lines, to
absorb a few inserted words. No text is lost (a word-level diff of old
and new, ignoring `> ` markers, shows only the intended insertions,
replacements and cite renumbering). Locality was not kept, so the diff
is hard to read; accept, but a future fold should rewrap only the
touched paragraph.

## Other checks

- Lost text: none. Word diff shows only intended changes ("alone"
  dropped by design; "line before its last" replaced).
- Cites at this fold: §4 L7648-7660, §5 L8345-8349, §6 L13382-13432,
  §7 L14365-14366, §7 create L15101-15115, §7 verify L16868-16895 all
  check by line (L13432 starts the next topic; the range is a little
  loose at that end).
- Style on added lines (counted in characters, "> " not counted): none
  over 74 (the awk hits are the multibyte "…" and the "> " prefix). No
  gendered pronoun. No line starts with a list marker. No bare 0 or 1
  inside the new miniscript. Every new *default* gives a reason (the
  spend-line and note defaults do). Quotes and backticks balance in the
  new §6, §4, §7 text.
