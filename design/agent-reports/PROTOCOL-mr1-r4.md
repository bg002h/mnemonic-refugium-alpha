# PROTOCOL-mr1-r4: scoped re-review of the round-3 fold (protocol facts, miniscript semantics)

Lens: PROTOCOL FACTS and MINISCRIPT SEMANTICS. Target:
`design/SPEC_refugium_mr1.md` @ `a08e332` (`git diff 7a8f0d2 a08e332`), which
folds `PROTOCOL-mr1-r3.md` and adds the operator's signed `shift`, signed
`to-deadline` j and signed `scale` (by 2^k, replacing halve). Read in full:
§3, §4, §5, §5a, §5b, §5c; spot-checked §6, §7 and §10 for text that uses the
new operators.

## Sources

- rust-miniscript at md-codec's pinned rev `ff4732e`
  (`miniscript/types/malleability.rs`: `and_or`, `or_d`, `or_c`, `or_i`;
  `correctness.rs`).
- `scripts/factcheck/sources/bip-0068.mediawiki` (lines 30-40, 74-83,
  236-249), `bip-0379.md` (§ Timelock Type Mixing).
- **Empirical harness:** the round-3 binary (`r3proto`, session scratchpad,
  outside the repo), linked to the same rust-miniscript rev. It parses each
  case in `Segwitv0` with `ExtParams::sane()` and `insane()` and prints
  SANE / INSANE-ONLY / INVALID. New case files: `cases5.txt` to
  `cases7.txt`. Every verdict below comes from the harness.

## Counts

Round-3 findings: 15 of 17 fixed, 2 partly fixed (PR3-9, PM3-3), 0 not fixed.
New findings: 0 Critical / 1 Important / 6 Minor.

## Round-3 findings: status

| Finding | Fixed? | Evidence / reason |
|---|---|---|
| PR3-1 removal survivors ill-typed | **Yes** | A surviving pair becomes `andor(X,Y,0)` when Y is B. Harness: R1 `or_d(andor(pk(A),pk(B),0),…)` SANE (the r3 B2 shape), and R2, R3, R4 (in `or_b` X) are SANE too. `or_i` survivors in `d` positions are still refused, as the spec now says; `mr units`/`decode` mark the unit. The K-typed-Y residue is PM4-5. |
| PR3-2 add-wait never `d` | **Yes** | The rewrites now depend on position. `or_d` X → `andor(X,and_v(v:older(v),1),Z)`: W1 (the Liana shape, §6's "add-wait on the primary branch") SANE; W2 (inner `or_d` in a `u` position) SANE; W3 (under `or_b`) SANE; W8 (`multi` X), W9 (`and_b` X), W11/W12 (chained) SANE. `or_c` X → `andor(X,v:older(v),Z)`: C1, C2 SANE. Pair Y → `and_v(v:older(v),Y)` for Y of type B, V and K, and inside an `and_n`: P1–P5 SANE. In rust-miniscript's `and_or` rules, `andor(X,W,Z)` with `W` = `and_v(v:older(v),1)` has exactly `or_d(X,Z)`'s d, u, dissat, safe and non-malleable properties (W is `u`, dissat None, not safe), so the rewrite changes no property. The same holds for `or_c`. `or_b` children are refused; see PM4-2. |
| PR3-3 "remove both" vs iteration | **Yes** | New cascade rule: a split with no surviving alternative removes the nearest enclosing alternative (outer split, `andor` pair, tap leaf), and the row is refused only when none remains. It is consistent with the two-`andor` example. Residue: PM4-3. |
| PR3-4 shift clamp placement | **Yes** | Step 2 is `H + (e+j)·Δ_k` and `A_k + (e+j)·Δ_k`, clamped only in step 3. Kinds come from the lock, never from the number. Vectors are listed for a clamping shift, to-deadline with −j > e, and a time value below 5·10⁸. |
| PR3-5 mixing rule too broad | **Yes** | Reworded to same-type only, with "mixing absolute with relative is legal". This matches BIP 379 and rust-miniscript's `combine_threshold` (r3 M2/M3 INSANE-ONLY; W6, a block `older` from add-wait beside a time `after` on another path, is SANE). The sentence "sane parse rejects the forbidden mixes, `from_str_insane` accepts them" is true (r3 harness). |
| PR3-6 library as decode rule | **Yes** | The row check is P only. Recovery verbs derive the other members and name any member they skip. |
| PR3-7 Liana chain code | **Yes** | It is computed once from the template as written and listed among the frozen items in §3. |
| PR3-8 key check vs fingerprints | **Yes** | It uses its own hash over the payload plus per-`@i` chain code ‖ pubkey, never fingerprints. The md1 payload bytes are on the card, so they are not ambiguous. Wording nit: PM4-6. |
| PR3-9 `0` from `l:`/`u:` | **Partly** | The D rule now allows only keep on a constant `0`/`1` from `and_n`, `l:` and `u:`. But removing the *non-constant* sibling leaves a bare `0` standing, which the cascade does not catch (PM4-3). |
| PM3-1 to-wait range/encoding | **Yes** | v is 1…65535. A time `after` becomes `older((1<<22)\|v)` (BIP 68 type flag, 512 s units; T1, T2 SANE). A unit with `after()`s of both kinds is refused (D). |
| PM3-2 renumbering without drops | **Yes** | Renumbering now also happens when first-appearance order changes. |
| PM3-3 reserved `older` bits | **Partly** | The D rule was added and is right in effect, but it misdescribes bit 31 (PM4-1). |
| PM3-4 32-slot figures | **Yes** | Now "at S = 32". |
| PM3-5 same label, same origin | **Yes** | D rule: placeholders with the same label need a hardened difference in their resolved origin. |
| PM3-6 65,535 blocks | **Yes** | 65,535 × 9 min = 409.6 d ≈ 410; 65,535 × 512 s = 388.4 d. |
| PM3-7 hardened wording | **Yes** | Now "distinct keys that cannot be derived from one another only through distinct hardened steps". |
| PM3-8 signer, several seats | **Yes** | Added to Q13's gate. |

## New operators: verified

| Claim | Verdict |
|---|---|
| scale: `min(65535, max(1, ⌊v·2ᵏ⌋))` on the 16-bit field, k ∈ ±1…15, time flag kept | Correct. The largest intermediate is 65535·2¹⁵ < 2³¹, well within i64. The clamp keeps the result inside BIP 68's 16-bit field (`0x0000ffff`, BIP 68:40). A negative k equals the old halving. `classic` uses k = −s for s = 1…14, which is in range. |
| set-wait / add-wait v ∈ 1…65535 | Correct. That is BIP 68's 16-bit field. `older(65535)` SANE (T6). |
| shift: `H + (e+j)·Δ_k`, negative j is earlier | Correct and consistent: §5 says a "positive shift" ends the set early, and §10 says "heir two epochs later". The old sign convention (`value − j·Δ`) has been removed everywhere. |
| to-deadline: `A_k + (e+j)·Δ_k`, j = 0 lands on `D_k(e)` | Correct. The header flag for delta presence covers block→height and time→time. |
| to-wait: time `after` → `older((1<<22)\|v)` | Correct per BIP 68:36 and :249 (`(nSequence & 0xffff) << 9`). The minimum time `older` of one 512-s unit is `older(4194305)`. |
| BIP 379 mixing D rule (reworded) | Correct (see PR3-5). |
| "Lock values do not change types; script size is monotone in e" | Holds for the new ops. `after`/`older` typing does not depend on the value. A clamp raises low values to the minimum, so value, and therefore push size, is non-decreasing in e. to-wait and set-wait values do not depend on e. |
| 3-bit opcode (§5b) | 8 non-keep ops (off, scale, set-wait, add-wait, shift, open, to-wait, to-deadline) fit in 3 bits, and keep costs only its mask bit. Consistent. |

## New findings

### PR4-1: Important. §5a Evaluation + "Removing a branch": a removal whose split was already rewritten by the same row's add-wait is undefined, and the two readings differ, one of which drops the wait

**What's wrong.** Step 1 applies non-removal operations in unit order and
removals "last, innermost first". An add-wait on the X of `or_d(X,Z)` or
`or_c(X,Z)` *changes the split's kind* to `andor`. If the same row also
removes Z, the removal rules can be read two ways, keyed by the kind of the
split:

- **As rewritten (`andor`):** the surviving pair (X, `and_v(v:older(v),1)`)
  → `andor(pk(A),and_v(v:older(3),1),0)` (harness M1 SANE). For `or_c`:
  pair (X, `v:older(v)`) with a V-typed Y → `and_v(v:X,v:older(v))`
  → `and_v(and_v(v:pk(A),v:older(3)),pk(C))` (M2 SANE).
- **As written (`or_d`/`or_c`):** the survivor X stands alone (`pk(A)`,
  M1b SANE), or becomes `v:X`, and **the wait disappears**.

The spec keys units by "original unit identity" but does not say whether a
split's *kind* for the removal table is the original or the rewritten one.

**Failure scenario.** An owner builds a "savings, no heir" slot: add-wait on
the primary, off on the heir path. The Rust tool builds `andor(…,0)`, and a
port builds `pk(A)`. The two derive different addresses for every member of
that slot, so the heir's port-based scan misses the funds. Under the
as-written reading the owner also gets an unlocked single-key member where
they asked for a lock-up. §6 does not flag it, because the lost wait no
longer makes it a lock-up row.

**Fix.** State that removals act on the tree *as already rewritten by the
row*: the removal table applies to the split's current kind, so the wait
survives. Add vectors for add-wait on the `or_d` X plus off on its Z, and
the same for `or_c`. Alternatively, refuse (D) a row that combines add-wait
on a split's X with off on its Z. The first is better, because it keeps a
meaningful row.

### PM4-1: Minor. §4 reserved-bits D rule: bit 31 is not "reserved and ignored by consensus"

The rule says "bits 16–21 and 23–31 are reserved by BIP 68 and ignored by
consensus today". Bit 31 is BIP 68's **disable flag**
(`SEQUENCE_LOCKTIME_DISABLE_FLAG`, BIP 68:30, :74): the relative lock is
disabled, and under BIP 112 an operand with it set makes `OP_CSV` a NOP. It
also cannot occur in a template: BIP 379 bounds `older(n)` to n < 2³¹, and
the harness rejects `older(2147483649)` ("not a valid BIP68 relative
locktime", T4). Only bits 16–21 (BIP 68:238) and 23–30 (BIP 68:236) are
meaningless while bit 31 is unset. The refusal itself is right, since
`older(8388609)` (bit 23) and `older(4194304)` (zero value) are SANE in
rust-miniscript (T3, T5), so the D rule adds real protection.
**Fix:** write "bits 16–21 and 23–30 (no meaning under BIP 68); bit 31, the
disable flag, is already excluded by BIP 379's range".

### PM4-2: Minor. §5a add-wait on an `or_b` child: "refused (a timelock is never dissatisfiable)" is unnecessary; `and_n` form works for any Bdu unit

`andor(X,and_v(v:older(v),1),0)` (that is, `and_n(X, t:v:older(v))`) is
B, d (from `0`), u (`and_v(…,1)` is u, `0` is u), and e whenever X is e. In
rust-miniscript's `and_or`, dissat is `(_, None, Unique)` → Unique, and
non-malleability no longer needs a safe child because `0` counts as safe.
Harness:

- N1 `or_b(andor(pk(A),and_v(v:older(3),1),0),a:pk(B))` SANE
- N2 `or_b(pk(A),a:andor(pk(B),and_v(v:older(3),1),0))` SANE
- N4: add-wait on an `or_i` child inside an `or_d` X (the r3 B1 shape) is
  INVALID with the spec's `and_v` form and SANE with the `and_n` form.

Semantics: the path needs X and the wait, and X's own dissatisfaction still
dissatisfies it. The refusal is safe, but the stated reason is not what
blocks it: what blocks it is that `and_v` is never `d`. It also makes more
units "no add-wait" than necessary. **Fix (optional, frozen-rule
change):** for a unit X that is Bdu in a position whose parent needs d or e
(`or_b` children, `or_i` children under such a parent), use
`andor(X,and_v(v:older(v),1),0)`. Otherwise keep the text but correct the
reason.

### PM4-3: Minor. §5a removal: a constant `0` left standing is not cascaded (PR3-9 residue)

Removing the non-constant sibling of `or_i(0,X)` (from `l:`), of
`or_i(X,0)` (from `u:`), or the (X,Y) pair of `andor(X,Y,0)` (from `and_n`)
leaves the `0` alternative to "stand alone". The cascade rule fires only
when *all* alternatives were removed, and the `0` was not removed. Results:
`or_d(pk(A),0)` (Z1 SANE) and `or_d(0,pk(C))` (R8 SANE). These are valid
but have a dead alternative, and they differ in script from the clean
survivor. A top-level `0` or `and_v(v:pk(A),0)` is caught only by the P
check (R9/R9b INSANE). The literal rule is deterministic, but an
implementation that "sensibly" cascades gets a different script.
**Fix:** "a constant `0` alternative counts as already removed". Add a
vector for `l:` and one for `and_n`.

### PM4-4: Minor. §5a add-wait descent wording

(a) Descent through `a:` and `s:` never applies. Those wrappers head an
alternative only as `or_b`'s second child, which is refused. (b) "The
insertion point descends … Then, by the unit's position" can be read as
descending first and then judging the position. For an `n:`-headed `or_d`
X, that reading gives `or_d(n:and_v(v:older(3),pk(A)),pk(B))` (D3
INVALID), while the intended X-of-`or_d` rewrite
`andor(n:pk(A),and_v(v:older(3),1),pk(B))` is SANE.
**Fix:** say that descent applies only to the `and_v(v:older(v),·)` forms
(pair Y and "any other branch"), and drop `a:`/`s:` from the list, or keep
them with a note that they matter only under `or_b`. Descent through `v:`
and `n:` in those forms is well-typed (D1, D2 SANE).

### PM4-5: Minor. §5a pair survivor with a K-typed Y is still ill-typed in `d` positions

The fallback `and_v(v:X,Y)` for non-B Y is never `d`. For
`or_d(c:andor(pk(A),pk_k(B),pk_k(C)),pk(D))` (R6 base SANE), removing Z
gives `or_d(c:and_v(v:pk(A),pk_k(B)),pk(D))`, which is INVALID ("requires
its left child be dissatisfiable"). The P net and the per-unit "no off"
mark cover it. **Fix:** include it among the refusal vectors, and in the
text's example of positions where removal is refused.

### PM4-6: Minor. §5c key check: "its 65-byte chain code ‖ compressed public key"

The chain code is 32 bytes and the compressed key 33. The 65 bytes are the
concatenation. **Fix:** "its 32-byte chain code ‖ 33-byte compressed public
key (65 bytes)".

## Notes

- Every rewrite in the task list was checked empirically. `andor(X,Y,0)`
  survivor: SANE in every B-typed-Y case tried, including nested in `or_d` X
  and `or_b` X, and with a non-safe X (R7). The `or_d`-X and `or_c`-X
  add-wait rewrites: SANE in every case where the base is sane (a malleable
  base stays malleable, W4). `and_v(v:older(v),Y)` in an `andor` pair:
  SANE for B, V and K Y.
- One edge, not a defect: for `or_d` X with a non-safe X, the base itself is
  refused by the sane top-level "requires a signature" rule (W5), so the
  rewrite cannot make it worse. For an `or_c` X that is non-safe (C3) both
  the base and the rewrite are SANE.
