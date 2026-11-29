# REVIEW mr1 r46: adversarial re-review of the r45 fold (0329b71)

- **Scope:** `git diff 129185c 0329b71`, which folds `design/agent-reports/REVIEW-mr1-r45.md` (0 C / 2 I / 8 M / 6 N) into `design/SPEC_refugium_mr1.md`. The whole spec was scanned for contradictions the fold introduced.
- **Line numbers** refer to the spec at 0329b71.

## Counts

0 Critical / 0 Important / 3 Minor / 3 Nit

## r45 findings: were they fixed?

| r45 item | Status | Where / note |
|---|---|---|
| I-1 | Fixed | §5c 5008–5013 points to §6. §6 6413–6422 gives the ∀ form "v(S) < v(S \ {τ}) for **every** seat τ" and excludes dominated paths. The "multi-key path" clause is gone. The only remaining "any one seat removed" is in the r44 history note (1517–1519), which is a record, not a rule. |
| I-2 | Fixed | 6420–6449. The test was re-implemented independently and agrees with the definition (below). |
| M-1 | Fixed | 6391–6394, consistent with §5c 4070–4073. |
| M-2 | Fixed | §1 1677–1678, §4 2930–2935, §6 6344–6348, build impact (i). No warning or refusal text is given (**M-2** below). |
| M-3 | Fixed | 2925–2929, 6770–6773, decode order step (4) at 2831. It conflicts with §4's own definition of D (**M-3** below). |
| M-4 | Fixed | 6451–6458. The cross-reference is wrong and the list is incomplete (**M-1** below). |
| M-5 | Fixed | 5878–5880, 6316–6317, 7158–7159. |
| M-6 | Fixed | 6386–6387. Row rewrites are specified (§5a 3337, 3376–3398), so script text order is defined. |
| M-7 | Fixed | 6349–6353. It covers every rate use found: 660 s at 5765–5770, 600 s at 5615 and 6406, 540 s at 6398 and 6400. |
| M-8 | Fixed | 6387–6389. |
| N-1 | Fixed | 6373–6375. The wording is loose (**N-1** below). |
| N-2 | Fixed | 6340–6341. It composes for `sh(wpkh)` and `sh(wsh(…))`. |
| N-3, N-4, N-5, N-6 | Fixed | 6365–6367; 6517–6518; 5012–5016 (the same-seed guardrail at 4853 does refuse first, with override `--same-seed`); 6396–6398. |

## (1) The quorum definition and the linear test, checked independently

The test was re-implemented from the spec text at 6340–6449 **only**, without reading `quorum_check.py`. The script is `scratchpad/r46_check.py`. It covers the following.

**v(S), as the spec defines it:**
- a key: 0 or ∞;
- a multi fragment: at least k of its keys;
- a lock, including past locks (value 0);
- the constants `1` and `0`;
- a hash fragment: ∞;
- an `and` form: the largest of its subs;
- an alternative: the smallest;
- `andor`: min(max(X,Y), Z);
- `thresh`: the k-th smallest;
- wrappers: pass through;
- `tr()`: the alternative of the internal key (sometimes unspendable, None) against its leaves.

**The brute-force definition:** the union, over every S with |S| ≥ 2, of the S for which v(S) < v(S \ {τ}) for all τ ∈ S.

**The linear test:**
- T = {0} ∪ the lock values;
- the walk from the root to x's leaf or multi fragment, applying the `and`, alternative and `thresh` conditions as written;
- `andor` rewritten as the alternative of and(X,Y) against Z;
- `tr()` treated as an alternative;
- the condition v({x}) > t.

**Results:**

- **Main run.** 8 seeds gave about 86,000 random trees with up to 10 seats each, depth up to 4, `thresh` with random k including k = 1 and k = n, and multi fragments with k = 1…m. That is 284,316 seat checks, 125,161 of them quorum members. **0 mismatches.**
- **The harness catches real errors.** Four mutants of the test were run against it, and each one mismatches on many trees:
  - dropping the thresh left inequality: 78 of 3,528 trees;
  - using A in place of ∅ at an alternative: 650;
  - leaving 0 out of T: 169;
  - dropping v({x}) > t: 2,019.
- **Vectors:**
  - r45's I-1 example `or_d(pk(@2),and_v(v:pk(@0),or_i(and_v(v:pk(@1),older(5000)),older(100))))` has no quorum, so the template passes, as build impact (h) says.
  - Vector 2 gives the quorum {@0, @1, @2}, so the template is refused.
  - `multi(1,@0,@1)` has no quorum.
- **The proof sketch at 6439–6443 was checked by hand:**
  - minimal true sets of f_t are the same as quorums;
  - every value of v lies in T ∪ {∞};
  - the read-once relevance rules at `and`, alternative and `thresh`, including the case where x's sub is constant-true at t, which the walk rejects further down.

**Verdict:** the definition and the linear test are equivalent as written.

## (2) The hash-fragment P rule

It is consistent with the texts it touches:

- **§1** (1677–1678), and §2's out-of-scope list (1985).
- **§1a's refusal of a `0x03` hashlock-preimage plate** (1863–1864). This backs "no kit holds a preimage".
- **Hot-seat rule 3** ("no hash", 4910). This is still meaningful: the decode rule at step (4) runs the hot-seat test on cards that another tool made.
- **The decode order.** A P rule is not in it, and this one does not need to be.
- **v = ∞, including under relevance.** A hash under an `and` makes that sub unsatisfiable on A, and under an alternative it passes, which is correct.
- **Paths, opening times and cost.** The "keys, hashes and locks" wording at 5695 and 7160 still applies to paths on the recovery verbs. It is harmless.

The one gap is that no text is given for either side of the rule (M-2).

## (3) The repeated placeholder as a D rule

It is consistent with:

- decode order step (4) (2831–2832);
- the E32 text (6770–6773);
- build impact (c) (1586–1589);
- hot-seat rule 1, whose "occurs exactly once" is now always true of a decodable card. That is redundant but harmless.

It conflicts with §4's definition of a D rule (M-3).

## (4) Rates, tie rule, descriptor layer, M-4 and M-5

These are consistent with the rest of the spec, apart from M-1 and N-1.

---

## Minor

- **M-1 (6455–6457).** "§5a's unlocked paths" is a wrong cross-reference. That print is in §6, "Unlocked paths that a row locks" (6256–6264). The list also leaves out `address`'s retired-row print "this row leaves these paths: <path 1: A alone; …>" (7589–7594), which names paths by their keys. Fix: "(§6's unlocked-path print "unlocked here: <keys>", the shift print "<keys> path opens" of `member` and `address`, `address`'s migration print and its retired-row print "this row leaves these paths", and `current`'s relative-lock line with its key test "keys not all the creator's")".
- **M-2 (2930–2935).** The hash P rule gives no refusal text for `create`/`upgrade`, does not say whether an override exists, and gives no warning text for the recovery verbs. §4's intro (2815–2818) requires "a warning with the consequence". Fix: "`create` and `upgrade` refuse it with no override: "this template has a hash fragment (<fragment>): hashlocks are deferred in this release"; a recovery verb prints "this card's template has a hash fragment: a path through it needs a preimage no kit holds, and mr's tests count it as never spendable"".
- **M-3 (2813–2815 against 2925–2929).** §4 says "**Decode rules** make a card undecodable, because its members would be undefined". The new D rule's members are defined; its reason is that the §6 key-set tests assume each seat occurs once. r45 M-3 flagged exactly this test. Fix at 2813–2815: "…because its members would be undefined, or (a repeated placeholder, below) because the tests every verb relies on assume what it breaks; `decode` and every verb refuse such a card…".

## Nit

- **N-1 (6373–6375).** "Every combination v(S) selects is a lock-set path, which §4's mixing refusal keeps unmixed" is loose on two points:
  - A combination is one choice inside a lock-set path, and that path carries the union of keys (6317–6318). What they share is the lock set.
  - For a row's member, the refusal is §5a's P (3519–3521), and the recovery verbs skip a member that fails it (3537–3540).

  Fix: "Every combination v(S) selects has the lock set of a lock-set path, which §4's mixing rule (and §5a's for rows; a recovery verb skips a member failing it) keeps unmixed, …".
- **N-2 (6418–6420).** "A signer path a quorum would dominate (…) is not a quorum" reads oddly. The path is the dominated one; no quorum dominates it. Fix: "A signer path whose key set spends no later with one of its seats removed (a dominated path) is not a quorum (r45 I-1)".
- **N-3 (1394–1395).** The status line still says "the r45 fold not re-reviewed". Update it to "re-reviewed at r46" when this review is folded, and likewise the r45 fold note at 1540.
