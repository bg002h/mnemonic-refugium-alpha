# REVIEW-mr1-r147 — the no-bare-0/1, cheapest-added-lock and `export` network fold

## Scope

- **The fold.** I read `git diff c3b90a15..HEAD --
  design/SPEC_refugium_mr1.md` (HEAD 7a8bf157). It adds the status
  entry (L3822-3853) and §5a step 1's link (L6218-6219). It re-spells
  the rewrite examples (L6240, L6253-6254, L6273-6286, L6315, L6328,
  L6345-6347, L6384-6387, L6579-6581) and adds *Cheapest form of an
  added lock* (L6401-6458) and *No bare `0` or `1`* (L6485-6522). In
  §7 it changes `--network` (L10766-10789) and `member` (L12871-12872),
  and it adds §9 Q46 and Q47 (L15372-15398).
- **Background.** I read `RECON-mr1-no-bare-01.md`,
  `RECON-mr1-cheapest-wait.md` and `CONSULT-mr1-cheapest-wait.md`, and
  BIP 379's type tables (`scratchpad/consult/bip-0379.md`).
- **My harness** is in `scratchpad/r147/`.
  - `lower.py` implements the rule exactly as L6401-6447 state it: the
    *Needs* bullet, then the four site forms, with each site named by
    its node in the checked form.
  - It has switches for the readings the text leaves open: whether the
    Y of an `and_n` passes u on, whether `l:`/`u:` are treated as
    `or_i`, and whether Needs is read on the checked tree or on the
    written tree.
  - `corpus.py` builds the cheapest-wait study's corpus:
    - sites A (the `or_d` X), B (`and_n`), C (the `or_c` X) and V
      (`and_v`);
    - 12 wsh and 10 tr units, plus 8 and 6 V units;
    - the study's 22 positions plus 23 more that probe every clause of
      the Needs list, and its 6 V positions;
    - wsh and tr; `older(144)` and `after(1325536)`;
    - 39 composites: the study's composites, the M15 card, nested
      sites, mirrored `or_i` pairs, the removal cases (an `or_d` X
      site whose Z was removed), the spec's own vectors, and `v:`/`n:`
      over an `and_v` site.

    That makes 8,399 members, of which 4,881 have a checked form that
    is valid and sane both as a Miniscript and as a `wsh()`/`tr()`
    Descriptor.
  - `rs/` is rust-miniscript =12.3.7 (offline). For each member it
    reports the type, Miniscript and Descriptor sanity, the lifted
    policy, the script size and the maximum satisfaction size.
  - Coldcard is checked with 6.6.1X's own `shared/miniscript.py`
    (`scratchpad/nobare/ccpy/cc_check.py`), using long key names.
  - `ra.py` runs the consult's R-A as it is literally written.
  - Outputs: `out.txt`, `results.json`.
- **Attribution.**
  - The owner's words, as quoted in the status entry, the two §5a
    paragraphs and Q46, match the strings I was given: "I agree with
    option 2", "Yes for general rule", "Why do we not want the one that
    is cheaper to spend?", "I think both gives the cheapest option for
    spending, right? Do we need a fable consult?" and "Fixed type
    rule".
  - No added line says "ruling", "he" or "his", and none carries a
    model ID. "fable" appears only inside the owner's verbatim quote.
  - The `export` refusal is marked *default* in §7, in the status entry
    and in Q47.
  - Exceptions are listed in M-6.
- **Line lengths.** No added line is over 78 characters. I counted
  characters, not bytes, by script. One line is 78 characters and 79
  bytes because of the `§`.
- **Line numbers** are those of the spec at 7a8bf157.

## Results of the harness

| Reading of L6419-6447 | Members (checked form sane) | Written form valid, sane, same paths, script ≤, max-sat ≤, Coldcard accepts |
|---|---|---|
| As written (the Y of an `and_n` not in the u list) | 4,881 | **4,578; 303 fail** (all are type errors; C-1) |
| Plus "the Y of an `and_n`" in the u list | 4,881 | **4,881** |
| Same, with Needs read on the written tree | 4,881 | 4,881, but 3 composites give a different script (I-1) |
| `l:`/`u:` read as `or_i` (child needs d) | 4,881 | the same scripts as the text: no sane member differs |
| Consult R-A, literally (and_v site swaps whatever u needs) | 4,881 | 161 type errors |
| Consult R-A, literally (`and_n` site uses an `and_v` form whenever no d is needed) | 4,881 | 89 type errors |

With C-1 fixed, these held on every sane member:

- Script savings were exactly the paragraph's figures:
  - `or_d` X site: −2 B (1,288 members) or −1 B (528).
  - `and_n` site: −6 B (286), −5 B (286 + 176 with u needed), −1 B
    (362) or −2 B (318).
  - `and_v` site: −1 B (470), but 0 B in the 34 members where it sits
    under a `v:` (N-2).
  - `or_c` X site: 0 B (264).
- No member's maximum satisfaction size grew, and no lifted policy
  changed.
- Read on the checked tree, the rule is a pure function of that tree,
  so it does not depend on unit order. The two mirrored `or_i`
  composites give mirrored results.

**The vectors at L6453-6458 are correct as computed:**

- M15: `wsh(andor(pk(K),older(3),and_v(v:pkh(H),after(1325536))))`, Bfsm, sane, 70 B (72 B checked).
- `wsh(and_v(v:multi(2,A,B,C),older(144)))`, 109 B (115 B checked).
- `thresh(2,and_n(pk(A),n:older(144)),s:pk(P),s:pk(Q))`.
- `or_b(and_n(pk(A),older(144)),a:pk(P))`.
- `or_d(or_d(andor(pk(A),n:older(144),pk(B)),pk(C)),pk(D))`.

**Where the text departs from the consult's R-A**, and why each
departure is right except the first:

- **The `and_n` Y.** R-A propagates u through "andor Y/Z" on the md1
  tree, where `and_n` *is* `andor(X,Y,0)`, so its Y is covered. The spec
  names `and_n` as a separate parent and leaves its Y out (C-1).
- **The `and_v` site.** R-A swaps to `and_v(v:X,L)` whenever X ends in
  an opcode with a VERIFY form. The spec adds "X is B-typed and the
  slot does not need u". That condition is needed: without it there
  are 161 type errors.
- **The `and_n` site, "needs u, not d".** R-A uses an `and_v` form
  wherever no d is needed. The spec writes `and_v(v:L,X)` when u is
  needed. That is needed too: without it there are 89 type errors.
  `and_v(v:L,X)` is the same size as `and_v(v:X,n:L)` when fv = 1, and
  1 B smaller when fv = 0.
- **`or_i` conservatism.** R-A keeps a d form only when both children
  are lock sites. The spec does so whenever the `or_i`'s slot needs d.
  On sane members the two agree:
  - every type-d slot is also an e slot under sanity, so an `or_i`
    there needs one child e and the other f;
  - a lock site in a d form is not f, so the site must be the e child,
    and it really does need d;
  - the difference shows only on members that are already malleable,
    the consult's E2 class.
- **Wrapper lists** (u: `a: s: j: l: u:`; d: `a: s: c: n:`; `j: l: u:`
  give d; `c: n:` give u) match BIP 379 L140-196. The `l:`/`u:` d-clause
  never changes a sane member.
- **The "last opcode" list** (`CHECKSIG`, `CHECKMULTISIG`, `EQUAL`,
  `NUMEQUAL`) is exactly what rust-bitcoin's `push_verify` merges:
  - `pk` and `pkh` end in `CHECKSIG`;
  - `multi` ends in `CHECKMULTISIG`;
  - `multi_a` ends in `NUMEQUAL`;
  - `thresh` ends in `EQUAL`;
  - `and_b` ends in `BOOLAND` and `n:` in `0NOTEQUAL`, so they are
    excluded;
  - `or_*`, `andor`, `d:` and `j:` end in `ENDIF`, so they are
    excluded.

## Critical

### C-1. The Needs list leaves out the Y of an `and_n`, so the text as written gives type-invalid members

- **Where:** *Needs*, L6422-6425. The u list names "the Y and Z of an
  `andor`", but L6420-6421 list `and_n` as a parent of its own. The site
  definitions name it as a node of its own too ("checked form
  `and_n(X,tv:L)`"). An `and_n`'s Y is therefore under "No other child
  needs either".
- **Why:** BIP 379 gives `andor`'s u as u_Y·u_Z, and for `and_n` that
  is u_Y, since Z = `0` is u. A lock site in the Y of an `and_n` whose
  slot needs u gets a written form that is not u in all three site
  kinds:
  - the `or_d` X site becomes plain `andor(X,L,Z)`;
  - the `and_n` site becomes `and_v(v:X,L)`;
  - the `and_v` site is swapped.

  The member then fails to type-check: 300 single-site members (the Y
  of an `and_n` under an `or_d` X, a `thresh` child and an `andor` X,
  in wsh and tr, with `older` and `after`) and 3 composites.
- **Reachable through the spec's own E36 shape.** Take the template
  `wsh(or_d(andor(pk(@0),pk(@1),pk(@2)),pk(@3)))` (L6576-6581), a row
  with add-wait on the `andor`'s (X, Y) pair, and off on `pk(@2)`:
  - The checked form is
    `or_d(and_n(pk(@0),and_v(v:older(v),pk(@1))),pk(@3))`: Bduesm,
    sane, 117 B.
  - The text writes `or_d(and_n(pk(@0),and_v(v:pk(@1),older(v))),pk(@3))`.
  - rust-miniscript refuses it: "requires its left child be a unit".
  - Coldcard 6.6.1X refuses it: "or_d: X should be du".
  - A user template that contains `and_n` reaches the same case.
  - In the `andor`-X position Coldcard even *accepts* the invalid
    script, because its parser does not check u there. A signer might
    therefore register a member that rust-miniscript cannot parse.
- **Fix:** add "the Y of an `and_n`" to the u list. Say once that
  `and_n(X,Y)` is the node `andor(X,Y,0)`, so `andor`'s rules apply to
  it, with its Z the constant. For example: "...the Y and Z of an
  `andor` (an `and_n`'s Y included), both children of an `or_i`...".
  With this fix, 4,881 of 4,881 pass every check above. Add a vector,
  the E36 row above, written
  `or_d(and_n(pk(@0),and_v(v:older(v),pk(@1))),pk(@3))`, which is
  unchanged.

## Important

### I-1. "The slot" is not tied to a tree: the checked tree and the written tree give different scripts

- **Where:** L6414-6419 ("It runs last ... on the member tree, and
  names each site by the lock's node in the checked form"; "*Needs*
  ... read from the root down").
- **Why:** A site inside the X of another site has one slot in the
  checked tree (the X of an `and_n`, which needs d and u) and a
  different slot once the outer site is written (under `v:`, or the Y
  of an `and_v`, which needs nothing). Example: the template
  `wsh(or_d(pk(@0),pk(@1)))`, with add-wait on the root (B, u, e, so
  the `and_n` form) and on `pk(@0)` (the X of the `or_d`). The checked
  form is `and_n(andor(pk(A),tv:older(144),pk(B)),tv:older(288))`.
  - With Needs read on the checked tree:
    `and_v(v:older(288),andor(pk(A),n:older(144),pk(B)))`, 83 B.
  - With Needs read on the written tree, top down:
    `and_v(v:older(288),andor(pk(A),older(144),pk(B)))`, 82 B.

  Both are valid and sane, but they are different addresses, and a
  fixed type rule exists precisely so that two implementations cannot
  differ. Three composites differ this way, in wsh and tr.
- **Fix:** say "Needs are read on the checked form; each site's
  written form depends only on its checked node and its slot's needs
  there". This is order-free, matches "names each site ... in the
  checked form", and costs 1 B in nested cases. Or specify the
  top-down written-tree reading explicitly. Either way, add the
  example above as a vector.

### I-2. Nothing re-checks the written form

- **Where:** L6404-6410 and the status entry's Build impact (3) and
  (6) (L3843-3852).
- **Why:** The row check judges only the checked form, and the written
  form is trusted by construction. C-1 shows that one missing phrase
  in the Needs list produces unparseable members, and a build that
  mirrors the text would ship them. Recovery derives from the written
  form.
- **Fix:**
  - Add to §5a: "the written form type-checks and is sane wherever the
    checked form is; an implementation asserts this, and a failure is
    an implementation error, never a refusal or a fallback".
  - Add to Build impact (6) a property test over a corpus like this
    review's (every site × position × wsh/tr × `older`/`after`, plus
    composites and removals). It checks that the written form is valid
    and sane, has the same lifted policy, a script and max-sat no
    larger, and is accepted by Coldcard's parser.

## Minor

### M-1. The `and_n` form's e claim is still wrong

- **Where:** L6280-6281: "it is e iff X is e and s".
- **Why:** BIP 379 (L196) gives `andor`'s e as e_Z·(s_X ∨ f_Y). Z =
  `0` is e, and Y = `tv:L` is f (`1` is f), so the `and_n` form is
  **always** e. rust-miniscript agrees:
  - `and_n(or_i(pk(A),pk(B)),tv:older(144))` is Bdues, with X not e;
  - `and_n(or_i(pk(A),n:older(5)),tv:older(144))` is Bduem, with X
    not s.

  The fold corrected n but kept this clause. The s and m clauses are
  right.
- **Fix:** "it is always e (Z = 0 is e and Y is f), s iff X is s,
  non-malleable iff X is non-malleable and e; and it keeps X's o but
  not its n".

### M-2. §7's "No other verb prints ... an importable descriptor from a seat's TLV key" overlooks `member --for-spend`

- **Where:** L10780-10782; compare L10766 (`member` without
  `--for-spend`) and the earlier status entry at L423 (`export` and
  `member --for-spend` fill seats from the TLV).
- **Why:** `--for-spend` prints a descriptor that §7a imports to
  sweep. The exclusion may be deliberate, since it is a spend and not a
  hand-out, but as written the sentence is false. `create`,
  `upgrade`, `verify`, `current`, `decode`, `repair` and `units` check
  out.
- **Fix:** "No other verb hands out an address or a watch-only
  descriptor from a seat's TLV key (`member --for-spend` prints a
  spending descriptor, not a hand-out; ...)". Or extend the refusal to
  it, as *default*.

### M-3. Checked forms read as members elsewhere in §5a

- **Where:**
  - L6240 (the vector list: "giving `and_n(X,tv:older(v))`");
  - L6315 ("becomes `wsh(and_n(multi(2,@0,@1,@2),tv:older(v)))`");
  - L6345-6347 (the add-deadline forms).
- **Why:** The written forms are `and_v(v:X,older(v))` at the root,
  and `wsh(and_v(v:multi(2,@0,@1,@2),older(v)))`, which is itself a
  vector at L6455. A builder who cuts vectors from L6240 or L6315 gets
  the old scripts.
- **Fix:** mark each one "(checked form; written ..., *Cheapest
  form*)".

### M-4. "Fixed per card version; version 0's test cards are re-minted (§3)"

- **Where:** L6451-6453; compare the status entry, "The card's bytes do
  not change" (L3852-3853).
- **Why:**
  - §3 says nothing about re-minting.
  - The card bytes stay the same, so nothing is re-minted. What
    changes is the members derived from them: registrations, addresses
    and any signet funds at the old addresses.
  - "Fixed per card version" while version 0's written forms change in
    place needs one clause saying that this happens before v1.0.
- **Fix:** "the rule is fixed per card version; this release changes
  version 0's written forms before v1.0, so test cards keep their
  bytes but their members' addresses and registrations are redone (the
  M15 signet cards, funds at old addresses swept)".

### M-5. Build impact omissions

- **Where:** status entry L3837-3853.
- **Why and fix:**
  - **The duplicate-row refusal.** `create`'s refusal of a row "that
    produces the same script as slot 0 or as another row" (L6396-6399)
    should name the written script.
  - **Jade's figures.** `create`'s per-member Jade template-length and
    depth figures (L11381-11400) follow `member --as policy`, so they
    change with (1) and (3). Name them so the build re-cuts their
    vectors.
  - **md-codec's `render.rs`.** "a matter for the descriptor-mnemonic
    repo" should name the companion FOLLOWUPS entry under the
    cross-repo convention, or say that none is filed yet.

### M-6. Attribution details

- **Where and fix:**
  - **(a) L6515-6517.** "the owner's words ask for a warning on `l:`,
    `u:` and `and_n` on the premise that Coldcard refuses them". The
    ask and its premise are in option 2's text, which the owner agreed
    to. Write "option 2, which the owner agreed to, asks ...".
  - **(b) L6489-6493.** The quote of option 2 ends "so `create` should
    warn about those". `RECON-mr1-no-bare-01.md` L3-5 quotes it as
    "`create` should warn about `l:`, `u:`, `and_n`". One of the two is
    not verbatim. Check the thread and make them match.
  - **(c) Choices of the fold that are not marked *default*:**
    - the per-site forms and the `or_i` conservatism, if the "Fixed
      type rule" card did not spell them out;
    - adding `upgrade` to the warning (the owner's option names
      `create`);
    - the warning's text (L6513-6514);
    - leaving out `j:`/`nj:` (L6449-6451), unless the card said so.

    Mark them *default*.
  - **(d) L6498-6499.** "an earlier card asking text or script went
    unanswered and is superseded, Q46". Q46 (L15372-15390) does not
    mention that card. Add it there, or drop the cross-reference.

### M-7. Missing vectors

- **Where:** L6453-6458.
- **Fix:** add these:
  - an `and_n` site whose slot needs u but not d: the X of an `andor`
    pair's Y inside an `or_d` X, written `and_v(v:older(v),X)`;
  - an `and_v`-site swap:
    `or_d(pk(@0),and_v(v:and_v(v:pk(@1),pk(@2)),after(D)))`;
  - the C-1 vector;
  - the I-1 nested vector;
  - an `or_d` X site at the root whose Z was removed, written
    `and_v(v:X,older(v))`.

## Nits

### N-1. Stray indentation in step 1

- **Where:** L6216, "      row**: the removal rules ...". The fold
  turned 3 leading spaces into 6.
- **Fix:** restore the 3 spaces.

### N-2. "(1 byte)" for the `and_v` site

- **Where:** L6444.
- **Why:** Under a `v:` wrapper the swap saves nothing, because the
  outer VERIFY stays (34 members, e.g.
  `and_v(v:and_v(v:older(144),thresh(...)),pk(P))`). The script is
  never larger, so this is only a matter of the figure.
- **Fix:** "(1 byte; none under a `v:`)".

### N-3. Inconsistent naming of the build review

- **Where:** Q47 L15392-15393 says "the build's review M-4 of the spec
  PR 34/35 build". §7 (L10767-10768) and the status entry (L3829) say
  "the PR 34/35 build".
- **Fix:** use one wording.

### N-4. "The root's slot"

- **Where:** L6419.
- **Fix:** "a script's root (each tap leaf's, in `tr()`)".

Counts (new findings): C / I / M / N = 1 / 2 / 7 / 4
