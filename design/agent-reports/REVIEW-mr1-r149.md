# REVIEW-mr1-r149 — the r148 fold

## Scope

- **The fold.** I read `git diff 8b97c022..HEAD --
  design/SPEC_refugium_mr1.md design/agent-reports/RECON-mr1-no-bare-01.md`
  (commits 5f15f11d and c39701ba) against every r148 item and its
  proposed fix, and with `--word-diff` for lost words.
- **Consistency.** I checked §7 `--network` (L10818-10889) against Q47
  (L15452-15459), the status entry's Build impact (5) (L3854-3856),
  §7 `member` (L12939-12942) and the TLV paragraph (L10876-10880); and
  §5a *Cheapest form of an added lock* (L6416-6513) against its own
  rule text.
- **Harness.** `scratchpad/r148/r149v.py` lowers each stated vector's
  checked form with `lower.py` (the text as at HEAD) and compares it to
  the written form the spec states; the checked and written forms then
  go through the rust-miniscript checker of r147.
- **Attribution.** The added lines of the spec and the recon contain no
  "ruling", "he", "his", "him" or model ID. "Owner" occurs twice, both
  of the owner's actual choice: "(*default* detail of the owner's
  choice, r148 M-3)" (L6446; the choice is "Fixed type rule") and the
  recon note ("agreed by the owner"). The new clauses (the assertion
  failure rule, the `member --for-spend` refusal, the re-mint and sweep
  sentence) are marked *default* or carry the review item.
- **Line lengths.** No added line of the spec or the recon is over 78
  characters (counted in characters, by script).
- **Words lost.** None. `--word-diff` shows only the intended
  removals: the "`member --for-spend` ... is covered above" clause, the
  old "card"/"as the spec states it" wording, and reflowed words.
- **Line numbers** are those of the spec at HEAD (c39701ba).

## Vectors, computed

| Vector (L6488-6513) | Checked form (wsh, keys A.., v = 144) | Written form, as stated | Result |
|---|---|---|---|
| M15 | `andor(pk(A),tv:older(3),and_v(v:pkh(H),after(1325536)))` 72 B | `andor(pk(@0),older(3),and_v(v:pkh(@1),after(D)))` | equals the lowering; 70 B, Bfsm, sane |
| I-1 nested | `and_n(andor(pk(A),tv:older(144),pk(B)),tv:older(288))` 89 B | `and_v(v:older(v),andor(pk(@0),n:older(v′),pk(@1)))` | equals the lowering; 83 B, Busm, sane |
| E36 row | `or_d(and_n(pk(A),and_v(v:older(144),pk(B))),pk(D))` 117 B | unchanged | equals; Bduesm, sane |
| `and_n` needs u, not d | `or_d(andor(pk(A),and_n(pk(B),tv:older(144)),pk(D)),pk(E))` 156 B | `or_d(andor(pk(@0),and_v(v:older(v),pk(@1)),pk(@3)),pk(@4))` | equals; 151 B, sane |
| `and_v` swap | `or_d(pk(A),and_v(v:older(144),and_v(v:pk(B),pk(C))))` 113 B | `or_d(pk(@0),and_v(v:and_v(v:pk(@1),pk(@2)),older(v)))` | equals; 112 B, sane |
| Root `and_n` after a removal | `and_n(pk(A),tv:older(144))` 45 B | `and_v(v:pk(@0),older(v))` | equals; 39 B, Bonfsm, sane |

Every vector states its template, row operation and written form whole.
The checked forms are what the *Adding a wait* rules give for the stated
template and operation; the written forms are what the rule text above
them gives, with needs read on the checked form (the `and_n` site of the
third row needs u and not d, as stated).

## Verdict on r148

| r148 | Verdict | Where at c39701ba |
|------|---------|-------------------|
| M-1 | Partly: the refusal is now stated for `address`, `member` without `--for-spend`, `member --for-spend` (*default*, r147 M-2) and `export`; the vector for `member --for-spend` is added; the `*default*` mark and the "a spend's" wording replace "a hand-out"; `member`'s own text says "a hand-out or a `--for-spend` member from it". Not done: Q47 still says "with a vector" and the plain `member` vector is not added (new N-1). | L10822-10829; L10846-10847; L12940-12942; L15457-15458 |
| M-2 | Fixed: all four vectors are stated whole (template, row, written form), and each equals the lowering and is sane (table above). The M15 vector is also whole. | L6488-6513 |
| M-3 | Fixed: "the spec's, from the consult's R-A with two corrections ... where they differ from the consult, these govern". | L6442-6446 |
| M-4 | Fixed: "a failure is an implementation error, never a refusal of the row and never a fallback to the checked form; a recovery verb treats that member as one failing the row check"; Build impact (6) now names script and maximum satisfaction no larger, Coldcard's parser, and composites and removals. What `member` and `address` do on a failure is not said (new N-2). | L6439-6442; L3857-3862 |
| M-5 | Fixed: "fixed per card version from v1.0; this release changes version 0's written forms before then"; re-derived, re-registered, "funds at their old addresses are swept with the earlier build first". | L6483-6487 |
| N-1 | Fixed: "(giving the checked form `and_n(X,tv:older(v))`)". | L6251 |
| N-2 | Fixed: the paragraph is reflowed and the `member --for-spend` clause is out of the "No other verb" sentence. One short line is left (new N-3). | L10822-10849; L10887 |
| N-3 | Fixed: "the M15 add-wait member"; every vector uses `@i` and `v`, with "(the `@i` are the card's)", which covers the E36 `pk(@3)`. The three older form-only vectors (`thresh`, `or_b`, `or_d` in `or_d`) keep `X`, as before. | L6488-6513 |
| N-4 | Fixed: "(other than the constant's sibling in `l:` or `u:`, which give d; read conservatively ...)". | L6459-6462 |
| N-5 | Fixed: the recon carries "the quote above is condensed ... §5a of the spec quotes it in full". The recon's own line 3 still says "ruling" (new N-4). | RECON L8-10; L3 |
| N-6 | Fixed: "(it drops n and is always e)"; "written script" in the duplicate-row refusal; "and 4,891 in r148". | L3836; L6413; L6437 |
| N-7 | Fixed: "an `or_c` X site whose Z a removal took, `and_v(v:X,v:L)`, is unchanged, r148 N-7", in the sites paragraph rather than the step 1 list, which is enough. | L6434-6435 |

## Checks asked for

- **§7 `--network` against Q47, Build impact (5), `member` and the TLV
  paragraph.** All four verbs are covered in §7 (L10822-10829), the TLV
  paragraph ("a hand-out, a `--for-spend` member or an `export`",
  L10876-10880) and `member` (L12940-12942). Q47 names `export` and
  `member --for-spend`, the status entry's Build impact (5) the same,
  with "their vectors": consistent, since `address` and plain `member`
  were already refused. The "No other verb" sentence is now true.
- **Vectors whole and consistent with the rule text.** Yes; computed
  above. The M15 `after(D)` is the spec's usual placeholder (L6360).
- **Reflow.** No words lost; no added line over 78 characters.
- **Attribution.** Clean (see Scope).

## Critical

None.

## Important

None.

## Minor

None.

## Nits

### N-1. Q47 says "with a vector" and plain `member` has no vector

- **Where:** Q47 L15457-15458; §7 vector list L10844-10849.
- **Why:** §7 now lists two vectors for the new refusals (`export`,
  `member --for-spend`), and Q47 still says "with a vector". The
  plain `member` refusal, which §7 states, has no vector (r148 M-1
  asked for it in a parenthesis).
- **Fix:** Q47 "with vectors"; add "`member` with no `--network`,
  refused" to §7's list.

### N-2. A failed assertion in `member` or `address` is not said

- **Where:** L6439-6442.
- **Why:** "Never a refusal of the row" and "a recovery verb treats that
  member as one failing the row check" sit side by side. The first
  rules out an exit-1 refusal the user could take for a bad row; the
  second says recovery skips and names the member. Neither says what
  `member` or `address` do, which a builder will have to choose (an
  internal error, exit 2?).
- **Fix:** add "`member` and `address` stop with an internal error
  naming the member and the check that failed".

### N-3. Reflow left a short line, and "a spend's `member --for-spend`" reads oddly

- **Where:** L10887 (`main`";` alone on a line); L10823.
- **Fix:** reflow the paragraph's last two lines; "or a `member
  --for-spend`, whose descriptor a wallet imports to spend (*default*,
  r147 M-2)".

### N-4. The recon's line 3 still calls option 2 a "ruling"

- **Where:** `RECON-mr1-no-bare-01.md` L3, against its new note
  (L8-10) and the spec's "agreed to".
- **Why:** The note says the owner agreed to the thread's text; line 3
  still says "the owner's 'option 2' ruling". It is the owner's own
  choice, so no attribution rule is broken; the two words do not
  match.
- **Fix:** "the owner's agreed 'option 2'".

Counts (new findings): C / I / M / N = 0 / 0 / 0 / 4
