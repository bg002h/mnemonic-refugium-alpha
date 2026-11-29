# REVIEW-mr1-r148 — the r147 fold

## Scope

- **The fold.** I read `git diff 7a8bf157..HEAD --
  design/SPEC_refugium_mr1.md` (HEAD 8b97c022) against every r147 item
  and its proposed fix, and the whole change `git diff c3b90a15..HEAD`
  for new issues.
- **Consistency.** I checked §5a *Cheapest form of an added lock*
  (L6414-6489) against *Adding a wait* and *Adding a deadline*
  (L6276-6368), §7 `--network` (L10797-10825) against §7 `member`
  (L12914-12917), the status entry (L3822-3861) and §9 Q46/Q47
  (L15408-15434).
- **Harness.** `scratchpad/r148/` is r147's harness brought to the text
  as now written:
  - `lower.py` reads *Needs* on the checked form, with the Y of an
    `and_n` taking u from its slot (L6443-6444), and the four per-site
    forms of L6451-6466. The old reading (`and_n` Y passes no u), the
    `l:`/`u:`-as-`or_i` reading and the written-tree reading remain as
    switches for comparison.
  - It adds `lower_ordered`, which pins each slot's needs to node
    identity on the checked tree and then lowers the sites one at a time
    in pre-order, post-order and six random orders; and `mirror`, which
    swaps every `or_i`'s children and reverses `thresh`'s W children,
    to check that lowering commutes with reordering units.
  - `corpus.py` is r147's corpus plus 12 composites: every vector at
    L6475-6489 (the E36 row, the needs-u-not-d `and_n` site, the
    `and_v` swap, the root `and_n` after a removal), in wsh and tr
    where they apply. 8,411 members, 4,891 with a checked form valid and
    sane as a Miniscript and as a `wsh()`/`tr()` Descriptor.
  - rust-miniscript =12.3.7 (`r147/rs/`) and Coldcard 6.6.1X's
    `shared/miniscript.py` (`nobare/ccpy/cc_check.py`) as in r147.
  - Outputs: `r148/out.txt`, `r148/results.json`.
- **Attribution.** The owner's words in the status entry (L3824-3828),
  §5a (L6414-6416, L6518-6524, L6529-6530) and Q46 (L15408, L15416-15418)
  match the given strings verbatim: "I agree with option 2", "Yes for
  general rule", "Why do we not want the one that is cheaper to
  spend?", "I think both gives the cheapest option for spending, right?
  Do we need a fable consult?" and "Fixed type rule". Option 2's text
  is now introduced "as the M15 thread wrote it" (L6519-6520), and its
  warning ask is "option 2, which the owner agreed to" (L6548). The
  per-site forms, the warning wording, `upgrade` and the `export`
  refusal are marked *default*. No added line says "ruling", "he",
  "his" or "him", and none carries a model ID; "fable" occurs only
  inside the owner's quote. Exceptions: new M-1, N-5.
- **Line lengths.** No added line in `c3b90a15..HEAD` is over 78
  characters (counted in characters, by script).
- **Line numbers** are those of the spec at 8b97c022.

## Results of the harness

| Reading | Checked form sane | Written form valid, sane, same lifted paths, script ≤, max-sat ≤, Coldcard accepts |
|---|---|---|
| **The text at HEAD** (needs on the checked form, `and_n` Y passes u) | 4,891 | **4,891** |
| Old text (`and_n` Y passes no u) | 4,891 | 4,586; 305 type errors |
| `l:`/`u:` read as `or_i` (child needs d) | 4,891 | 4,891, and the same scripts as the text on all 4,891 |
| Needs read on the written tree, top down | 4,891 | 4,891, but 3 members give a different script |

- **Order-free.** All 8,411 members give the same written form under
  all eight site orders, and lowering commutes with `mirror` on all of
  them (1,083 sane members have a mirror that differs from themselves).
  The checked-form reading is a pure function of the checked tree.
- **Savings** match the text: `or_d` X site 2 B (1,288) or 1 B (528);
  `and_n` site 6 B (286), 5 B (286, plus 176 needing u), 2 B (318) or
  1 B (362); `and_v` site 1 B (470), 0 B under a `v:` (34); `or_c` X site
  0 B (264). No maximum satisfaction size grows.

**The vectors at L6475-6489, computed:**

| Vector | Checked | Written (wsh) | Stated in the text |
|---|---|---|---|
| M15 | `andor(pk(K),tv:older(3),and_v(v:pkh(H),after(1325536)))` 72 B | `andor(pk(K),older(3),and_v(v:pkh(H),after(1325536)))` 70 B, Bfsm | yes, correct |
| Root `and_n` site | `and_n(multi(2,A,B,C),tv:older(144))` 115 B | `and_v(v:multi(2,A,B,C),older(144))` 109 B | yes, correct |
| `thresh` child | `thresh(2,and_n(pk(A),tv:older(144)),s:pk(P),s:pk(Q))` | `and_n(pk(A),n:older(144))` in place, 120 B | yes, correct |
| Under `or_b` | `or_b(and_n(pk(A),tv:older(144)),a:pk(P))` | `or_b(and_n(pk(A),older(144)),a:pk(P))` 81 B | yes, correct |
| `or_d` X in an `or_d` X | `or_d(or_d(andor(pk(A),tv:older(144),pk(B)),pk(C)),pk(D))` | `andor(pk(A),n:older(144),pk(B))` in place, 154 B | yes, correct |
| E36 row | `or_d(and_n(pk(@0),and_v(v:older(v),pk(@1))),pk(@3))` 117 B | unchanged, Bduesm, sane, Coldcard accepts | yes, correct |
| I-1 nested | `and_n(andor(pk(A),tv:older(144),pk(B)),tv:older(288))` 89 B | `and_v(v:older(288),andor(pk(A),n:older(144),pk(B)))` 83 B (tr 81 B) | **no** |
| `and_n` site, needs u not d | e.g. `or_d(andor(pk(@0),and_n(pk(@1),tv:older(v)),pk(@3)),pk(@4))` 156 B | `or_d(andor(pk(@0),and_v(v:older(v),pk(@1)),pk(@3)),pk(@4))` 151 B | form only, no template |
| `and_v` swap | e.g. `or_d(pk(@0),and_v(v:older(v),and_v(v:pk(@1),pk(@2))))` 113 B | `or_d(pk(@0),and_v(v:and_v(v:pk(@1),pk(@2)),older(v)))` 112 B | form only, no template |
| Root `and_n` after a removal | `and_n(pk(@0),tv:older(v))` 45 B | `and_v(v:pk(@0),older(v))` 39 B (tr 38 B), Bonfsm | **no** |

The section's wsh `and_n` vector (`wsh(and_v(v:multi(2,@0,@1,@2),older(v)))`)
is 109 B against 115 B checked; every written vector above is sane,
keeps its lifted paths, and is accepted by Coldcard's parser.

## Verdict on r147

| r147 | Verdict | Where at 8b97c022 |
|------|---------|-------------------|
| C-1 | Fixed: `and_n(X,Y)` is named as the node `andor(X,Y,0)` in the X list, and "the Y of an `and_n` included" in the u list; the E36 row is a vector. 4,891 of 4,891 pass. | L6439-6444; L6480-6484 |
| I-1 | Fixed: sites and needs are read on the checked form, "so lowering one site never changes another's form"; order-free in the harness. The vector is listed, but without its written form (new M-2). | L6428-6431; L6485-6486 |
| I-2 | Partly: §5a now says the written form type-checks and is sane wherever the checked form is, an implementation asserts it and a property test checks it; Build impact (3) and (6) carry both. What a failed assertion does, and the test's size and Coldcard checks, are not said (new M-4). | L6431-6434; L3847-3848; L3855-3856 |
| M-1 | Fixed: "it is always e (BIP 379)"; the s and m clauses stand (BIP 379 L196: m needs e_X and s_X ∨ s_Y ∨ s_Z, and `0` is s). | L6290-6297 |
| M-2 | Fixed by extension: `member` with or without `--for-spend` is now refused like `address` and `export`. Its vector, its *default* mark in §7 and `member`'s own paragraph are missing (new M-1). | L10798-10803; L10814-10817; L3836-3837; L3852-3854; L15431-15432 |
| M-3 | Partly: *Adding a wait* and *Adding a deadline* now say their forms are checked forms, which covers L6327. The vector list at L6247-6248 ("giving `and_n(X,tv:older(v))`") comes before that note and is still unmarked (new N-1). | L6277-6279; L6354-6355 |
| M-4 | Partly: "re-minted (§3)" is gone and the members are re-derived and re-registered before v1.0. Funds at old signet addresses, and how "fixed per card version" squares with changing version 0 now, are not said (new M-5). | L6471-6474; L3846-3847 |
| M-5 | Fixed in Build impact: the duplicate-row refusal on written scripts, Jade's figures on the written template, and md-codec's `render.rs` as a cross-repo follow-up to be filed. The §5a sentence itself is unchanged (new N-6). | L3847-3850; L3857-3859 |
| M-6 (a) | Fixed: "option 2, which the owner agreed to, asks ...". | L6548-6550 |
| M-6 (b) | Partly: the spec now says the quote is "as the M15 thread wrote it"; `RECON-mr1-no-bare-01.md` L3-5 still quotes a different ending (new N-5). | L6519-6524 |
| M-6 (c) | Fixed: per-site forms *default* detail; warning wording and `upgrade` *default*; `j:`/`nj:` "left out as the card's context said" (an attribution to the card I cannot check from here). | L6434-6436; L6545-6547; L6468 |
| M-6 (d) | Fixed: the cross-reference to Q46 is dropped; the earlier card "is superseded by it". | L6529-6531 |
| M-7 | Partly: all five vectors are listed, but four lack a template and row or a written form (new M-2). | L6475-6489 |
| N-1 | Fixed: 3 spaces. | L6224 |
| N-2 | Fixed: "(1 byte, none under a `v:` wrapper)". | L6463 |
| N-3 | Fixed: "build review M-4 of the PR 34/35 build" in all three places. | L3828-3829; L10801; L15428 |
| N-4 | Fixed: "The root's slot (a `wsh()` body or a tap leaf)". | L6438-6439 |

## Critical

None.

## Important

None.

## Minor

### M-1. `member --for-spend`'s refusal: no vector, no *default* mark in §7, and `member`'s own text still says "a hand-out"

- **Where:** §7 `--network` L10798-10803 and the vector list
  L10817-10825; §7 `member` L12914-12917; Build impact (5) L3852-3854;
  Q47 L15431-15433.
- **Why:**
  - Build impact (5) says `export` and `member --for-spend` refuse
    "with their vectors", and Q47 says "with a vector". §7's list has
    two `address` vectors and one `export` vector, and none for
    `member` with or without `--for-spend`.
  - In §7 the *default* mark sits inside `export`'s parenthetical
    ("*default*, build review M-4 ..., Q47"). The extension to
    `--for-spend` cites only "r147 M-2", so §7 does not mark it as
    Claude's choice. The status entry does (L3836-3838).
  - §7 calls `member --for-spend` "a hand-out", which it is not (it is
    a spend, §7a), and `member`'s own paragraph still says only that "a
    hand-out from it on the path convention needs `--network` given"
    (L12915-12917). A reader of `member` alone would think
    `--for-spend` runs.
- **Fix:**
  - §7: "a hand-out (`address`, or `member` without `--for-spend`), a
    spend descriptor (`member --for-spend`, *default*, r147 M-2) or an
    `export` (...)".
  - Add the vector "the fully keyed signet card, `member --for-spend`
    with no `--network`, refused" and, since nothing tests plain
    `member` either, "`member` with no `--network`, refused".
  - §7 `member`: "a hand-out or a `--for-spend` run from it on the path
    convention needs `--network` given".
  - Q47: "with vectors".

### M-2. Four of the new vectors cannot be cut as written

- **Where:** L6484-6489.
- **Why:** A vector is template → row → written member. Of the five
  added for r147:
  - the I-1 vector gives only the checked form, in literal keys and
    values (`pk(A)`, `144`, `288`), and no written form;
  - "an `and_n` site that needs u but not d (`and_v(v:older(v),X)`)"
    and "an `and_v` site swapped to `and_v(v:X,older(v))`" give the
    site's form but no template, row or whole member;
  - "a root `and_n` site left after a removal" gives nothing to compare
    against.

  A builder must invent the templates, and two builders will invent
  different ones.
- **Fix:** state each one whole (all checked in this review's harness,
  wsh, sane, Coldcard-accepted):
  - template `wsh(or_d(pk(@0),pk(@1)))`, add-wait v′ on `pk(@0)` and
    add-wait v on the root: checked
    `and_n(andor(pk(@0),tv:older(v′),pk(@1)),tv:older(v))`, written
    `wsh(and_v(v:older(v),andor(pk(@0),n:older(v′),pk(@1))))` (83 B at
    144/288; the written-tree reading would give `older(v′)`, 82 B);
  - template `wsh(or_d(andor(pk(@0),or_d(pk(@1),pk(@2)),pk(@3)),pk(@4)))`,
    add-wait on `pk(@1)` and off on `pk(@2)`: written
    `wsh(or_d(andor(pk(@0),and_v(v:older(v),pk(@1)),pk(@3)),pk(@4)))`
    (the member drops `@2`, so `member --as policy` renumbers);
  - template `wsh(or_d(pk(@0),and_v(v:pk(@1),pk(@2))))`, add-wait on
    the Z: written `wsh(or_d(pk(@0),and_v(v:and_v(v:pk(@1),pk(@2)),older(v))))`;
  - template `wsh(or_d(pk(@0),pk(@1)))`, add-wait on `pk(@0)` and off on
    `pk(@1)`: written `wsh(and_v(v:pk(@0),older(v)))`.

### M-3. "The per-site forms below are the consult's R-A as the spec states it" points a builder at R-A

- **Where:** L6434-6436.
- **Why:** r147 showed that the spec's forms depart from R-A as the
  consult writes it in two places that matter: the `and_v` site's "X is
  B-typed and the slot does not need u" (R-A literally: 161 type
  errors) and the `and_n` site's needs-u-not-d form `and_v(v:L,X)` (R-A
  literally: 89 type errors), plus the conservative `or_i` reading. "Are
  the consult's R-A" invites a builder to implement from
  `CONSULT-mr1-cheapest-wait.md`, which mistypes members.
- **Fix:** "The per-site forms below are the spec's, from the consult's
  R-A with two corrections that keep every written form typed (the
  `and_v` site's B and no-u condition, the `and_n` site's needs-u form;
  r147) and `or_i` read conservatively; where they differ from the
  consult, these govern (*default* detail of the owner's choice)."

### M-4. What a failed written-form assertion does is not said, and the property test is narrower than r147's checks

- **Where:** L6431-6434; Build impact (3) and (6), L3847-3848,
  L3855-3856. r147 I-2 residual.
- **Why:**
  - An assertion in recovery would abort the verb. §5a's row-check
    paragraph (L6407-6409) has recovery derive every other member and
    name the one it skipped; the assertion's failure has no such rule,
    and a builder might "recover" by falling back to the checked form,
    which is a different address.
  - Build impact (6)'s property test checks type, sanity and spending
    paths. It leaves out that the script and maximum satisfaction are
    no larger (the rule's whole point) and Coldcard's acceptance (which
    (4) covers only for presets and row operations, not for user
    templates with `and_n`, where Coldcard accepts an unparseable member,
    r147 C-1).
- **Fix:** "a failure is an implementation error, never a refusal of
  the row and never a fallback to the checked form; a recovery verb
  treats that member as one failing the row check (it derives the
  others and names it)". Build impact (6): "... type-checks, is sane,
  keeps the checked form's spending paths, is no larger in script or
  maximum satisfaction, and is accepted by Coldcard's parser, over every
  site, position, `wsh`/`tr` and lock kind, plus composites and
  removals".

### M-5. The change to version 0's written forms: old signet funds and "fixed per card version"

- **Where:** L6471-6474; Build impact (3) L3846-3847. r147 M-4
  residual.
- **Why:** A release with this rule never derives an added-lock
  member's checked-form script. Signet funds already at those addresses
  (the M15 rehearsal) are invisible to `export` and recovery after the
  upgrade. And "the rule is fixed per card version" sits next to a
  change of version 0's rule with no clause saying this one change is
  allowed because it is before v1.0.
- **Fix:** "The rule is fixed per card version from v1.0; this release
  changes version 0's written forms before then. Card bytes do not
  change; members with added locks get new scripts, addresses and
  signer registrations, so the signet test members are re-derived and
  re-registered, and funds at their old addresses are swept with the
  earlier build first."

## Nits

### N-1. One checked form still reads as a member in step 1's vector list

- **Where:** L6247-6248, "add-wait on the X of an `or_d` with off on its
  Z (giving `and_n(X,tv:older(v))`)". The "checked forms" note is at
  L6277, after it.
- **Fix:** "(checked `and_n(X,tv:older(v))`, written per *Cheapest
  form*)".

### N-2. §7 `--network`: two short lines and a clause made redundant

- **Where:** L10802-10803 ("flag, whatever its" alone on a line),
  L10818-10819 ("`--network`, refused; a"); L10814-10817.
- **Why:** The reflow left two short lines. "No other verb prints ...
  (`member --for-spend`, whose descriptor a wallet imports to spend, is
  covered above)" names a verb that is not "other", since the main
  sentence now names it.
- **Fix:** reflow the paragraph; drop the `member --for-spend` clause
  from the "No other verb" sentence.

### N-3. The vectors mix placeholder styles

- **Where:** L6475-6489.
- **Why:** The M15 vector is called "the M15 add-wait card" but is a
  member, with literal `K`, `H`, `3` and `1325536`; the I-1 vector uses
  `A`, `B`, `144`, `288`; the rest use `@i` and `v`. The E36 vector
  keeps the card's `pk(@3)`, which `member --as policy` prints as
  `pk(@2)` (the member drops `@2`, L6617-6618).
- **Fix:** "the M15 add-wait member"; write every vector with `@i` and
  `v`, and say the `@i` are the card's.

### N-4. `l:` and `u:` fall under two Needs clauses

- **Where:** L6443-6450.
- **Why:** `l:X` is `or_i(0,X)` (L6534-6535), so its X is both "a child
  of an `or_i`", which needs d conservatively, and the child of an
  `l:` wrapper, which "gives d". The harness finds no sane member where
  the two differ (0 of 4,891), so this is wording only.
- **Fix:** "both children of an `or_i` (other than the constant's
  sibling in `l:` or `u:`, which give d)".

### N-5. Option 2's wording differs between the spec and the recon

- **Where:** L6519-6524 against `RECON-mr1-no-bare-01.md` L3-5. r147
  M-6 (b) residual.
- **Why:** The spec now says the quote is "as the M15 thread wrote it",
  ending "so `create` should warn about those." The recon quotes, with
  an ellipsis, "`create` should warn about `l:`, `u:`, `and_n`", and
  calls it a "ruling". If the spec's is the thread's text, the recon's
  is a paraphrase in quotation marks.
- **Fix:** check the thread once; add a line to the recon that its
  quote is condensed and the spec's §5a has the thread's text.

### N-6. Small drift between the status entry and §5a

- **Where:** status entry L3835-3836; §5a L6409-6412 and L6432-6433.
- **Fix:**
  - The status entry says the `and_n` form's properties were corrected
    "(it drops n)"; add "and is always e" (r147 M-1).
  - §5a's duplicate-row refusal ("a row that produces the same script
    as slot 0") does not say the written script; Build impact (3) does.
    Add "written" in §5a.
  - "checked over 4,881 members in `REVIEW-mr1-r147.md`" can add
    "and 4,891 in r148".

### N-7. The `or_c` X site after its Z is removed is not named

- **Where:** L6248-6249 ("giving `and_v(v:X,v:older(v))`") against
  L6427-6431 and L6465-6466.
- **Why:** An `or_d` X site whose Z was removed is named an `and_n`
  site. The `or_c` X site whose Z was removed becomes `and_v(v:X,v:L)`,
  which matches none of the four checked forms, so it is left
  unchanged, which is right (it is V and already minimal), but only by
  omission.
- **Fix:** "(... an `or_c` X site whose Z a removal took,
  `and_v(v:X,v:L)`, is unchanged)".

Counts (new findings): C / I / M / N = 0 / 0 / 5 / 7
