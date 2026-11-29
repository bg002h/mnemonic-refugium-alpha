# REVIEW mr1 r45: adversarial re-review of the r44 fold (129185c)

- **Scope:** `git diff 2da5b8a 129185c`, which folds `design/agent-reports/REVIEW-mr1-r44.md` (1 I / 8 M / 5 N) into `design/SPEC_refugium_mr1.md`. The main change is §6 *Signer paths*: the **counting reading** v(S) replaces the enumeration of signer paths. The whole spec was scanned for contradictions the fold introduced.
- **Line numbers** refer to the spec at 129185c.
- **External check:** md-codec `crates/md-codec/src/validate.rs` `validate_placeholder_usage` (l.17–37) checks only that every `@i` is referenced and that first occurrences are in order. It does not refuse a repeated placeholder, which confirms the premise of r44 M-1(b). md-codec also carries hash fragments (`tag.rs`: `Sha256`, `Hash160`, `Ripemd160`, …), which matters for M-2 below.

## Counts

0 Critical / 2 Important / 8 Minor / 6 Nit

## r44 findings: were they fixed?

| r44 item | Status | Where / note |
|---|---|---|
| I-1 | Fixed, but defined twice | 4943–4954, 6305–6306, 6330–6340. The two definitions disagree (**I-1** below). |
| M-1 (a)(b) | Fixed | 6646–6659, 2777. Whether it is a D rule is left implicit (M-3). |
| M-2 | Fixed | 4437–4441. The example re-derives: S = {@2} gives ∞. |
| M-3 | Fixed | 1961–1962, 7154–7157. Consistent with the surplus rule at 1987–1991. |
| M-4 | Fixed, option (b) | 6259–6340. The scan note does not hold at the spec's own seat limit (**I-2**). |
| M-5 | Fixed | 6342–6345. The "serve only" list is still incomplete (M-4). |
| M-6 | Fixed | 6403–6407. One overlap with the script-text rule (N-4). |
| M-7 | Fixed | 2984–2988. |
| M-8, N-1 | Fixed | 6284–6296. Some path wording is left over (N-3). |
| N-2, N-3, N-4, N-5 | Fixed | 1595–1597, 7286–7287, 7515–7517, 5695–5696. |

## Semantics of v(S): verified

Every fragment the spec admits was checked against miniscript satisfaction semantics.

- **Keys and multi fragments.**
  - `pk_k`, `pk_h`, and `pk`/`pkh` through `c:`: a key gives 0 or ∞. Correct.
  - `multi`, `sortedmulti`, `multi_a`, `sortedmulti_a`: 0 when S holds at least k keys, else ∞. Correct.
- **Conjunctions: the maximum.**
  - `and_v`, `and_b`.
  - `and_n` = `andor(X,Y,0)`, so max(X,Y) against ∞.
  - `andor(X,Y,Z)` = min(max(X,Y), Z). Correct.
  - The dissatisfactions these fragments need (X of `andor`, `or_b`, `or_c`, `or_d`; the unchosen subs of a `thresh`) are unconditional, with no signature, because the typing requires `d`. So they cost no key and no wait.
- **Disjunctions: the minimum.**
  - `or_b`, `or_c`, `or_d`, `or_i`.
  - `tr()`: the key path against the leaves. An unspendable internal key gives ∞.
- **`thresh(k,…)`:** the k-th smallest. It is ∞ when fewer than k subs are finite. This is correct because a sub satisfied at t stays satisfied later (locks only open).
- **Wrappers.** `a: s: c: d: v: j: n:` pass the value through. `l:X` = `or_i(0,X)` gives min(∞, X) = X. `u:` gives the same. `t:X` = `and_v(X,1)` gives max(X, 0) = X. All correct.
- **Mixing** (the question raised in this round). v(S) always takes the value of a single choice at each alternative and each `thresh`, and that choice is a lock-set path of §6 *Paths*. §4 (2862–2869) and §5a P (3457) refuse a template or member path that mixes a height and a time `after()`, or a block and a time `older()`. Every combination v(S) can select is therefore unmixed, so v(S) is attainable in one transaction. Mixing an absolute with a relative lock is legal (nLockTime together with nSequence).
  - One caveat: the argument needs *Paths* to take exactly k subs (M-5).
  - A member that fails the P checks (possible only across releases) is skipped by the recovery verbs (3473–3476), so no test sees it. The spec does not say any of this (N-1).
- **Binding-lock tie rule** (6306–6311). It is well defined wherever it is used:
  - The softer text is printed only when 0 < v < ∞.
  - Every positive finite value comes from some lock, so a key or constant with "none" never wins a positive tie.
  - A `thresh` tie among subs at the k-th value picks the first of them.
  - One gap: "template order" is undefined for a lock that a row adds (M-6).

## Vectors re-derived

- **Heir test** (4027–4032, at 660 s; threshold 2016 · 660 = 1,330,560 s):
  - `older(2400)` gives 1,584,000 s: passes.
  - `older(2000)` gives 1,320,000 s: refused.
  - `older(2016)` gives 1,330,560 s: refused (the tie).
  - At 540 s, `older(2400)` is 1,296,000 s. All as stated.
- **Template `older()` warning and hot/cold** (5704–5709): 2016 and 2015 fire, 2017 does not; hot/cold counts 2016, not 2400. Unchanged.
- **No-cold-owner-key** (5566–5578):
  - `or_d(pk(@0),thresh(2,pk(@1),s:pk(@2)))` with S = {@1}: `thresh` gives its 2nd smallest of (0, ∞) = ∞, and `pk(@0)` gives ∞. So there is no owner-cold path and the warning fires.
  - The liana table with slot 0 `off`: slot 0 gives ∞ (warns); slot 3 gives 0.
  - `or_d(pk(@1),and_v(v:pk(@0),older(1000)))` with S = {@0}: 1000 · 600 s, with binding lock `older(1000)`, printed "opens 1,000 blocks after each deposit".
  - All as stated.
- **Survivability** (4439–4441): `multi(2,@0,@1,@2)` with @0 and @1 of seed A; losing A leaves S = {@2}, which gives ∞. Not survivable, as stated.
- **New hot/cold vector 1**, `wsh(multi(1,@0,@1))`:
  - S = {@0,@1} gives 0, and each removal still gives 0. No quorum, so it passes.
  - E29 agrees: the paths are {@0} and {@1}.
  - It rules out r44's misreading of "a quorum is any path of two keys" only when @0 and @1 are distinct seeds (N-5).
- **New hot/cold vector 2**, `wsh(or_d(multi(2,@0,@1,@2),and_v(v:pkh(@3),older(144))))` with one seed on @0 and @3:
  - v({@3}) = 144 · 660 = 95,040 s, within 1,330,560 s.
  - {@0,@1} gives 0, while {@0} and {@1} each give ∞. So it is a quorum and the template is refused, as stated.
  - The same-seed guardrail (4788–4791) does not fire, since @0 and @3 are not in one fragment or conjunction.
  - It parses sane: `or_d` X = `multi`, which is Bdu.
- **Build impact (h)** (1576–1581): the claim is correct. A counting quorum S is a minimal true set of f_t = [v(·) ≤ t] at t = v(S). With every placeholder occurring once, that is the key set of a lock-set path with two or more keys. So counting ⊆ E29, and the two differ only on dominated paths (I-1).

---

## Important

### I-1: "multi-key quorum" is defined twice, and the definitions disagree (4943–4949, 6305–6306, 6332–6334)

**The three texts:**

- **§5c (4943–4945)** defines the quorum as "a signer path (§6 *Paths*) that no single key satisfies, with a seat of that seed among its keys". It then adds, in parentheses, "decided by §6's counting reading: a key set … that spends earlier than it does with any one seat removed".
- **§6 (6305–6306)** adds "a signer path is **multi-key** when no set of one key satisfies it".
- **§6 (6300)** defines "S satisfies a signer path" as "v(S) is finite". That is a statement about the whole tree, since the counting reading no longer enumerates signer paths as objects.

**Problem 1: the path wording and the counting wording disagree.** Take seed A on @1 and @2 of the sane template

`wsh(or_d(pk(@2),and_v(v:pk(@0),or_i(and_v(v:pk(@1),older(5000)),older(100)))))`

- @2 alone spends now, so seed A is on an open single-key path.
- **Path wording:** the path {@0, @1, `older(5000)`} is one that no single key satisfies, and @1 is among its keys. So it is a quorum, and the template is refused without `--hot-cold-seed`.
- **Counting wording:** every set containing @1 spends no later with @1 removed:
  - {@0,@1} and {@0} both give 100 blocks;
  - {@1,@2} and {@2} both give 0.
  So there is no quorum, and the template passes.

Two ports reading the same sentence decide a no-override-flag refusal differently. The counting answer is the intended one: @1 there is dominated and adds nothing an attacker needs.

**Problem 2: the §6 "multi-key" sentence reads as a global condition.** Read with 6300, it means "no seat alone can spend the member at all". Under that reading vector 2 has no multi-key path, since v({@3}) is finite, which contradicts the vector.

**Problem 3: "any one seat removed" can be read as ∃ instead of ∀.** Under ∃ it is wrong. In `or_d(multi(2,@1,@2),pk(@0))`, S = {@0,@1} gives 0 and S \ {@0} = {@1} gives ∞. So @0, which alone spends now and needs no co-signer, would count as "in a quorum".

**Fix:**

- At 4942–4949, replace "**multi-key quorum**: a signer path (§6 *Paths*) that no single key satisfies, with a seat of that seed among its keys (for a `multi`-family fragment, among the fragment's keys), so … (*default*, r44 I-1; decided by §6's counting reading: … removed)" with:

  > **multi-key quorum**, as §6 *Signer paths* defines it for the hot/cold test: a key set of two or more seats, a seat of that seed among them, each of whose seats it needs, so a `multi(1,…)` or `thresh(1,…)` alternative is single-key paths, never a quorum (*default*, r44 I-1, r45 I-1)

- At 6305–6306, delete "; a signer path is **multi-key** when no set of one key satisfies it (the hot/cold quorum below)".
- At 6333–6334, replace "has v(S) smaller than v of S with any one of its seats removed" with:

  > has v(S) smaller than v(S \ {τ}) for **every** seat τ of S

- After "never a quorum (r44 I-1)", add:

  > A signer path a quorum would dominate (one whose seats spend no later with one of them removed) is not a quorum (r45 I-1).

### I-2: the offered 2ⁿ scan is infeasible at the spec's own limit, and the alternative is not specified (6337–6340)

**What the text offers:** "a port may scan the key sets (at most 2ⁿ for n seats) or … decide each seat per lock value without scanning".

**Why the scan is not a usable default:**

- A card has up to 32 placeholders: `@i` 0 … 31 (2413), m ≤ 32 (3844).
- At n = 32 the scan is 2³¹ key sets per seed, each a full tree evaluation. That is hours of `create` time per seed.
- The spec bounds comparable work elsewhere with a refusal (the 4,096-path bound, 6256–6258).

**Why the alternative does not help:** "decide each seat per lock value" is not specified well enough to implement. A port that follows the text therefore has either an unusable method or none. Correctness is not at stake, since "the result … is normative".

**Fix:** replace "a port may scan … without scanning" with:

> A port may use this equivalent test, linear in the tree for each seat and each lock value. Let T be 0 together with each lock's wait at 660 s. Seat x is in a multi-key quorum iff some t in T has both of these:
>
> - v({x}) > t;
> - x is **relevant** to f_t = [v(·) ≤ t]: at every node from x's leaf to the root, with A the set of every seat,
>   - at an `and` form, every other sub d has v_d(A) ≤ t;
>   - at an alternative, every other sub d has v_d(∅) > t;
>   - at a `thresh(k)`, #{d ≠ x's sub : v_d(∅) ≤ t} ≤ k − 1 ≤ #{d ≠ x's sub : v_d(A) ≤ t};
>   - a multi fragment always passes.
>
> This holds because every placeholder occurs once (E32), so f_t is read-once, and x lies in a minimal true set of two or more seats iff x is relevant and {x} is not true. A port may also scan the key sets, at most 2ⁿ, when n is small (r45 I-2).

**Hand-checks of this test:**

- Vector 2, x = @0, t = 0: `multi` passes; at `or_d` the other sub gives ∞ on ∅. So @0 is relevant, and v({@0}) = ∞ > 0: quorum.
- `multi(1,@0,@1)`: v({@0}) = 0 at the only t, 0. No quorum.
- I-1's dominated example, x = @1:
  - at t = 100 · 660 and at t = 5000 · 660, the `or_i` sibling `older(100)` is already true on ∅;
  - at t = 0, the conjunct `older(5000)` is false on A.

  So @1 is never relevant. No quorum.

---

## Minor

- **M-1 (6312–6314).** The heir-test bullet says only "the hot seat added for the rerun". §5c (4006–4007) also counts the hot seat as held when the kit lists the hot child's parent, in the base test. Fix: "S is the seats the kit holds, with the hot seat when the kit lists the hot child's parent, and added for the rerun when it lists `hot`".
- **M-2 (6273–6298).** v(S) has no rule for a hash fragment (`sha256`, `hash256`, `ripemd160`, `hash160`). md1 carries them, "Hashlocks are deferred" (1624) refuses nothing, and hot-seat rule 3 (4845) implies they can occur. Fix: "`create` and `upgrade` refuse a template with a hash fragment (P; hashlocks are deferred, §1)"; or pin "a hash fragment: ∞ (no kit holds a preimage)".
- **M-3 (2777, 6655–6659).** `decode` refusing at step (4) makes a repeated placeholder a **D** rule. So every verb refuses it, `export` and `member --for-spend` included (2759–2760). But §4's rule list has no "D:" bullet for it, and its members are defined, which is §4's own test for D. Fix: add "- D: a template in which one `@i` occurs more than once (§7 `create`, E32, r44 M-1): every verb refuses it, since the key-set tests (§6) assume each seat occurs once" to §4's list, or make it P with recovery verbs warning.
- **M-4 (6342–6345).** "The lock-set paths … serve **only** the comparisons … and the spending cost's paths" is false. The prints that name a path by its keys also use them: §5a's unlocked paths (6194–6197), the shift print "<keys> path opens" (6098–6100), the migration print (7485–7489), and `current`'s relative-lock line with its key test "keys not all the creator's" (7500–7509). Fix: add "and every print that names a path by its keys (those four), whose key test is by lock-set path".
- **M-5 (6250–6251, 7044, 5813).** Lock-set *Paths* still say "satisfying subsets" of a `thresh`, without "exactly k". This matters because a superset of k subs also satisfies. Read as supersets, `thresh(1,…)` with a height and a time `after()` has a mixed "path" and is refused by §4's explicit check, although it is sane (rust-miniscript flags mixing only for k > 1). The cost's subset enumeration and the 4,096 count also inflate, and the mixing argument above needs exactly k. Fix, at 6250: "one per distinct lock set of its choices of exactly k subs (§6 *Signer paths*, r44 M-8)".
- **M-6 (6311).** The tie is broken by "the sub first in template order", but a lock that add-wait or add-deadline adds is not in the template. Fix: "first in the member's script text order".
- **M-7 (6275–6278).** The rate list gives no rate for the hot-path warning's N or the heir notes, and it reads as exhaustive. Fix: "660 s wherever a test decides by the threshold, 600 s for the no-cold-owner-key text, 540 s wherever an 'after N days' N is printed; finiteness and v = 0 need no rate".
- **M-8 (6338).** "The result, not the method, is normative" sits under the hot/cold bullet only. The same holds for every key-set test (a port may enumerate paths if it gets the same v). Fix: move it to after 6311, "The tests read:", as "each test's result, not its method, is normative".

## Nit

- **N-1 (after 6298).** Add: "Every combination v(S) selects is a lock-set path, which §4's mixing refusal keeps unmixed, so v(S) is attainable in one transaction".
- **N-2 (6273).** Name the descriptor layer: "`wsh()` and `sh()` take their body's value; `wpkh()`, `pkh()` and a key-path-only `tr()` are a key".
- **N-3 (6284–6288).** In the counting reading, "so a path is a choice … splits again, and a superset of subs never makes a path with more keys" is left-over enumeration language. Shorten it to "(exactly k subs are satisfied, the rest dissatisfied at no cost)".
- **N-4 (6399–6405).** "A time lock's value in a refusal" takes separators, but a refusal that quotes script (`after(1700000000)`, `after(<out of range: time N>)`) must not. Say "a time lock's value printed outside script text".
- **N-5 (4949–4951).** Vector 1 should name its seeds ("seeds A on @0 and B on @1"). With one seed on both seats the same-seed guardrail refuses first, and with distinct seeds the vector is what separates r44's misreading.
- **N-6 (6318–6319).** Say that the hot-path warning's N is also v evaluated at 540 s, as for "key @i alone spends".

## Checks that came back clean

- **Key-set tests against their prior intent:**
  - heir test and rerun (4014–4018, 6312);
  - hot-path warning (6315–6317; by rules 1, 3 and 4, v({hot}) is the hot branch's opening including enclosing locks);
  - "key @i alone spends", one line per seat, taking the earliest opening (4877–4880, 7259–7260, 6318);
  - BIP-85 root (5459–5463, 6320–6322);
  - no-cold-owner-key: v = 0 iff a path has no `older()` and every `after()` is past; the hot seat is never in S because the hot child is not an owner cold seed (5527–5532, 6323–6326);
  - survivability (4437–4441, 6327–6329).
- **E32:**
  - The lexer runs before parse in `wsh()` and `tr()`.
  - `upgrade` refuses, confirmed against md-codec's decoder.
  - `decode` step (4) lists the refusal (2777–2779).
  - Build impact (c) is consistent. Only the D/P question remains (M-3).
- **M-3, M-7, N-3, N-4:** consistent with §2's surplus rule, §4 seating and §7's `member --as policy`.
- **Status block and build impact** (1504–1603): consistent with the normative text, apart from I-1's double definition.
