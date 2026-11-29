# REVIEW-mr1-r50: adversarial review of the E35–E37 fold (a6b7d3d vs 772c035)

Scope: `design/SPEC_refugium_mr1.md` at `a6b7d3d`, diff against `772c035`;
errata source `SPEC_ERRATA_mr_v0_1.md` §§E35–E37 (build branch, status at
`e69c7f1`). Line numbers are at `a6b7d3d`. Typing claims were re-checked
offline in a scratch crate that pins rust-miniscript at git rev `ff4732e`,
with `Miniscript::<_, Segwitv0>` and a `wsh()` `Descriptor<DescriptorPublicKey>`
with real xpubs and `sanity_check`.

**Counts: 0 Critical, 2 Important, 3 Minor, 4 Nit.**

Faithfulness: every folded bullet matches its erratum's default. The
not-folded bullets (bare-height tip, "after 1 day", `SeatSource`) are
correctly marked superseded. No owner ruling is contradicted. E36 (1) is
verified:

- `or_d(andor(pk(A),pk(B),0),pk(D))` is B, dissat Unique (so d and e), unit
  and safe, and non-malleable; the `wsh()` descriptor passes `sanity_check`.
- `or_d(and_v(v:pk(A),pk(B)),pk(D))` fails "requires its left child be
  dissatisfiable".

E36 (2) arithmetic is verified:

- D(1) = 1,700,000,000 + 87,000,000 = 1,787,000,000, which is the tip.
- 2016·660 = 1,330,560.
- `older(2000)` → 1,320,000 (within) and `older(2016)` → 1,330,560 (tie,
  within): both are refused.
- `older(2400)` → 1,584,000 (passes).
- 2400·540 = 1,296,000.
- Δ 87,000,000 ≥ the 9,830,400 s minimum.
- D(5) = 2,135,000,000 covers tip + 10 y (2,102,576,000), so no
  `--accept-set-end` is needed.
- Epoch 0 is valid.

E37 is stated the same way in both places (L4527–4530, L4781–4785).

---

## Important

### I-1: `--min-lead 0` puts the reworked E36 vectors on an undecided seam. A lock exactly at the tip is "already past" (L6895–6896), so the CLI refuses without `--accept-deadline`, or else takes epoch 2 as the first receivable epoch, and then the vectors fail

The fold's vectors depend on this corner: L4483–4498 (§5c heir vectors),
L6190–6196 (§6 hot/cold vectors), L6436–6439 (§6 2016·ρ block-cancel vector)
and the status block at L1873–1881. At `--min-lead 0` the lock at epoch 1 is
1,787,000,000, which is exactly the tip, and the spec gives two answers for
that case:

- **L3666–3668** (first receivable epoch): "deadlines … are all at least
  `--min-lead` after the tip". Here 0 ≥ 0, so **epoch 1** is receivable.
- **L6895–6896** (§6 *Ranges and bounds*): "A lock exactly `--min-lead` after
  the tip passes; one **at or before the tip** is 'already past'". At lead 0
  these two sentences contradict each other. By the second one the epoch-1
  lock is "already past".
- **L6597–6599**: the deadline guardrail refuses a member any of whose locks
  is "already past … unless given `--accept-deadline`".
- **L3669**: the first receivable epoch "is the earliest epoch the deadline
  guardrail (§6) lets slot 0 hand out". By L6896 that is **epoch 2**.

Both readings break the vectors:

- **Epoch 1 with the guardrail as written:** `create` refuses the member
  without `--accept-deadline`. That contradicts the fold's "no acceptance
  flag is needed" (L1880, and implied at L4485).
- **Epoch 2 by L3669:** the lock is at 1,874,000,000, 87,000,000 s after the
  deposit. It binds, so `older(2000)` and `older(2016)` **pass**. That is the
  exact failure E36 set out to fix.

The spec also never says whether `--min-lead 0` is admitted. §6 says "a
number of days" and §9 Q3 gives the default. Build impact (3) at L1904–1905
leaves this to the build ("confirm that `create` admits `--min-lead 0`"). A
spec decision should not be handed off this way.

(The library vectors pass because the library evaluates at the epoch it is
given and does not apply L6896's tie rule. The CLI path goes through the
guardrail.)

**Fix, option A (recommended; keeps the build's library vectors and inputs).**
1. At L6895–6896, replace "A lock exactly `--min-lead` after the tip passes;
   one at or before the tip is "already past"." with:

   > A lock at least `--min-lead` after the tip passes, so under
   > `--min-lead 0` a lock exactly at the tip passes (it opens for a deposit
   > at the tip, not before it); one before the tip is "already past", and
   > one at the tip under a positive lead is closer than `--min-lead`
   > (*default*, E36).

2. At L6477, after "`--min-lead`, a number of days,", add "0 or more (0
   admitted, *default*, E36),".
3. Drop "confirm that `create` admits `--min-lead 0` if the vectors are also
   run through the CLI" from build impact (3) and replace it with "`create`
   admits `--min-lead 0`, and a lock exactly at the tip passes the deadline
   guardrail there (§6 *Ranges and bounds*)".

**Fix, option B (avoids the tie altogether).** Use `--min-lead 1` and
`--delta-seconds 87086400`. Then D(1) = 1,787,086,400, one day after the
tip. That is exactly `--min-lead` after the tip, so it passes by L6895, and
it is well under 1,320,000 s, so the `older()` still decides every case.
Restate L4488–4490 ("the lock is 1,787,086,400, one day after the tip and the
deposit, so the `older()` decides"), and change L6194–6196 and L6437–6439 to
match. This changes the build's library vectors.

---

### I-2: the new §5a sentence claims removal is safe, but a removal can still break typing, and the spec has lost its only refused-removal vector

At L3906–3917 the general sentence still reads "Removal, add-wait and
add-deadline can be ill-typed or malleable in positions whose parent needs
dissatisfiability". The fold then:

- replaces its only removal example with an add-wait one;
- adds "A removal that restores its split's own type is not such a case".

The removal rule (L3780–3781) says **every** removal "restor[es] the split's
own type". So the new sentence reads as though no removal is ever such a
case. That is false in a shape md1 carries. It is the shape of §5a's own
harness case T1 and the vector at L4028–4029: "the non-d child
`and_v(v:pk(A),pk(B))` of an `or_i` in the X of an `or_d`".

Verified in rust-miniscript ff4732e:

- `wsh(or_d(or_i(pk(@0),and_v(v:pk(@1),pk(@2))),pk(@3)))`: sane, and
  `sanity_check` is Ok with real xpubs.
- Remove the `or_i` alternative `pk(@0)`. By L3783 the survivor "stands
  alone", which gives `or_d(and_v(v:pk(@1),pk(@2)),pk(@3))`. This fails
  typecheck: "requires its left child be dissatisfiable".

The `or_i` was d only through the child that was removed.

The vector list at L4002–4018 has also lost the refused-removal vector. That
vector was r35 N-1's intent: "the refused removal inside the X of an `or_d`
that leaves X non-dissatisfiable, in a shape md1 carries". Now every removal
vector in the list is admitted, so no vector exercises the row check's
removal refusal, and none exercises `mr units`/`decode` marking a unit where
`off` would be refused (L3918–3920).

**Fix.**

1. At L3908–3910, replace "A removal that restores its split's own type is
   not such a case: removing" with:

   > A removal can be such a case when the split was dissatisfiable only
   > through the removed alternative: in
   > `or_d(or_i(pk(A),and_v(v:pk(B),pk(C))),pk(D))`, removing `pk(A)` leaves
   > the X `and_v(v:pk(B),pk(C))`, which is never dissatisfiable, and the row
   > check refuses it (rust-miniscript ff4732e: "requires its left child be
   > dissatisfiable"). Removing

   Keep the rest of the sentence ("… an `andor`'s Z inside the X of an
   `or_d` leaves `andor(X,Y,0)` …").

2. In the vector list, after the E36 item (L4016), add:

   > and the refused removal inside the X of an `or_d` that leaves X
   > non-dissatisfiable, in a shape md1 carries, one vector:
   > `wsh(or_d(or_i(pk(@0),and_v(v:pk(@1),pk(@2))),pk(@3)))` with `pk(@0)`
   > off, refused (P, the member row check, which reports rust-miniscript's
   > type error; `mr units` marks that unit), r35 N-1 restored after E36

3. Add a build-impact item for that vector.

---

## Minor

- **M-1 (L6186–6196):** the hot/cold rationale is wrong for the one-template test. The hot/cold test reads "the template itself" (L6761–6762), so its `after(1700000000)` is past at tip 1,787,000,000 whatever the lead, and the original "already past" was correct there. "sits at the tip at the first receivable epoch … binds at neither" suggests the test runs at an epoch. **Fix:** "each path put on the time axis by a time `after()` that is past at the tip (the one-template test reads the template, whose `after(1700000000)` is D(0)); §5c's heir-vector inputs are named so one run serves both".
- **M-2 (L4566–4568 vs L4576–4578, L6776):** the empty-list form chooses its path by "opening earliest at 660 s" but prints that path's opening at 540 s. With two hot-only paths (a long `older` and a time `after`), the chosen path can print a later date than the other path's own 540 s reading, which understates how soon the hot child can spend. **Fix:** "the one opening earliest at 540 s, the rate it is printed at", or say explicitly that the date printed belongs to the 660 s choice.
- **M-3 (L7581–7585):** the placement rule has three gaps:
  - It anchors on "the creator's hand-out consent lines", which appear only in the creator's kit, so it gives no position in heir, co-signer or helper kits.
  - It calls the parent-plate line an "every-kit" line, but that line is printed only for a hot child's parent.
  - It does not place the `--sibling` letter-collision lines or §7's other note lines (letters-distinct rule, chosen-material cap, §1a lines) that sit between them.

  **Fix:** "In every kit's notes, the privacy, origin-path and 'read by `mr`' lines, then the parent-plate line where printed, come after the hand-out consent lines (creator's kit) or first (other kits), and before the letter table; the sibling letter lines follow them".

## Nit

- **N-1 (L4018):** the ")" after `` `m3_walk_vec_c_andor_x` `` is now unmatched, because "E36)" at L4016 already closes "(including". Change "E36);" to "E36;".
- **N-2 (L7585, L1855):** "letter block table" is a new term. §5c calls it "the table" or the block table (L4219ff, L418). Use one name.
- **N-3 (L6606):** "earliest epoch the tool will hand out (≥ 30 days)" hard-codes 30 days. Once lead 0 is admitted this print is wrong, so print the lead in force (e.g. "(≥ <lead>)").
- **N-4 (L4781–4782, L1861 status):** "the `hot` rerun over every role" should be "over every heir role that lists `hot`", matching L4527 ("every heir role").
