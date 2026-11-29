# PROTOCOL-mr1-r3: protocol facts and miniscript semantics of the card-carried slot table

Lens: PROTOCOL FACTS and MINISCRIPT SEMANTICS, round 3. Target:
`design/SPEC_refugium_mr1.md` @ `0bbb787` (`git diff 8859307 0bbb787`), which
replaces the fixed 32-slot table with a slot table the card carries (§5,
§5a–§5c) and updates §3, §4, §6, §7 and §10.

## Sources

- rust-miniscript at the rev md-codec pins (`ff4732e5`), checked out by cargo
  under `~/.cargo/git/checkouts/rust-miniscript-*/ff4732e/src`:
  `miniscript/types/correctness.rs` (or_b/or_c/or_d/or_i/andor/and_v typing),
  `miniscript/types/malleability.rs` (e/f/s rules), `miniscript/types/extra_props.rs`
  (`TimelockInfo::combine_threshold`, the mixing rule),
  `miniscript/mod.rs` (`from_str` = `ExtParams::sane()`).
- `scripts/factcheck/sources/bip-0379.md` (§ "Timelock Type Mixing", range
  table), `bip-0068.mediawiki`, `bip-0388.mediawiki`.
- md-codec at `/home/claude/descriptor-mnemonic/crates/md-codec/src`:
  `tag.rs`, `nums.rs`, `to_miniscript.rs`, `identity.rs`, `encode.rs`,
  `validate.rs`, `canonicalize.rs`.
- **Empirical harness.** A throwaway binary linked against that same
  rust-miniscript rev parses each candidate with `ExtParams::sane()` and
  `ExtParams::insane()` in `Segwitv0` and reports SANE / INSANE-ONLY / INVALID
  with the library's own error. Case files live in the session scratchpad
  (`r3proto/cases*.txt`), outside the repo. Every "SANE/INVALID" verdict below
  is that harness's output, not a hand derivation.

## Counts

0 Critical / 9 Important / 8 Minor

## Answers to the five questions

1. **Removal rewrites are not always well-typed or non-malleable.** They
   fail whenever the split sits in a position whose parent needs `d`, `u` or
   `e` and the survivor lacks that property (PR3-1). No purely local rewrite is
   valid in every position (replacing the removed alternative with `0` breaks
   `e` in other cases, Z2). So the safety net is necessary, and it is enough
   to stop a broken card from being *issued*. But the rewrites the spec
   documents fail on common shapes where a better local rewrite exists
   (`andor(X,Y,0)`), and the "remove both alternatives" rule contradicts the
   iterative procedure (PR3-3). Also, freezing rust-miniscript's sane check
   as a decode rule makes a library's behavior part of the format (PR3-6).
2. **The add-wait `and_v(v:older(v),X)` is never `d`** and loses `e`. It is
   ill-typed in every `d`-required position: `or_b` (both children), and the
   X of `or_d`/`or_c`/`andor`. That includes both examples the spec itself
   gives (the `a:` wrapper, the "primary branch" lock-up) (PR3-2).
3. **Swaps and minimums are correct in kind and range**, with one exception.
   The spec's mixing rule is stated too broadly, and the rust-miniscript
   claim attached to it is false for cross-type mixing (PR3-5). The shift
   clamp is placed ambiguously, and the two readings give different
   addresses (PR3-4).
4. **BIP 388:** renumbering after dropped keys is mandatory (BIP 388:199, :307;
   md-codec `validate_placeholder_usage`), and the spec does it. It also needs
   to do it when first-appearance order changes with no key dropped
   (tap-only, PM3-2). Same seed across distinct hardened accounts is fine
   under BIP 388 (:70, :193). The spec's "only through hardened" wording is
   overstated (PM3-7). The Liana internal key's chain code *does* change when
   a slot drops a leaf key (PR3-7).
5. Other errors: PR3-8 (key check under-specified on fingerprints), PR3-9
   (`0` branches from `l:`/`u:`), and the minors below.

## Claims verified correct (changed text)

| Claim (§) | Evidence |
|---|---|
| md1 has no `l:`, `u:`, `t:` or `and_n` tags; wrappers are `c v s a d j n` (§5a) | `tag.rs` enum: `Check, Verify, Swap, Alt, DupIf, NonZero, ZeroNotEqual`, `AndV, AndB, AndOr, OrB, OrC, OrD, OrI`, no Likely/Unlikely/AndN. |
| `after`/`older` tags `0x1B`/`0x1C` (§2) | `tag.rs:127-128`. |
| Mins: `older(1)`, `after(1)`, `after(500000000)`, one 512-s unit = `older(4194305)`; 0 invalid (§5a) | BIP 379 range table: `1 ≤ n < 2^31`; harness: all four SANE. BIP 68:36 type flag `1<<22`. |
| `older(1)` still needs one confirmation (§5a) | BIP 68 reference code: `nMinHeight = coinHeight + n − 1`, spend valid in a block above it. |
| Time `after` cap 2³¹ − 1, ends 2038-01-19 03:14:07 UTC; `after(1800000000)` + 1 y → epochs 0…11 (§5) | Harness: `after(2147483647)` SANE, `after(2147483648)` INVALID ("maximum value of 0x7fffffff"). 1.8e9 + 11·31,557,600 = 2,147,133,600 < 2³¹; e = 12 overflows (also with 365-day years). |
| `after(900000)`, Δ = 52,560 → epochs 0…9,495 (§5) | (500,000,000 − 900,000 − 1)/52,560 = 9,495.8. |
| Last index epoch ⌊2²⁸/S⌋ − 1; 8,388,607 at S = 32, 268,435,455 at S = 1 (§5) | Needs 2(S·e + S − 1) + 1 ≤ 2²⁹ − 1 ⇔ S(e + 1) ≤ 2²⁸. |
| halve k ∈ 1…15, set/add-wait 1…65535 within BIP 68's 16-bit field (§5a) | BIP 68:40 mask `0x0000ffff`. |
| `and_v(V,B)=B`, `(V,K)=K`, `(V,V)=V`, so add-wait keeps the base (§5a) | `correctness.rs:335-341`. |
| `or_c` survivor X → `v:X` and survivor Z alone are both V (§5a) | `or_c` is V; harness T6: both SANE. |
| `or_d` survivor Z alone keeps `or_d`'s d/u/e (§5a) | `or_d`: `dissatisfiable = right.d`, `unit = right.u`, `dissat = right.dissat`. |
| Removing the (X,Y) pair of `andor` leaves Z with `andor`'s d/u/e (§5a) | `and_or`: `dissatisfiable = c.d`; `u = b.u && c.u`; `e` from `c.dissat`. |
| The two-`andor` worked example is sane, and removing one alternative stays sane (§5a) | Harness E1: SANE, and SANE after removal. |
| BIP 388 forbids skipped placeholders, so a dropped key forces renumbering (§5a) | BIP 388:174, :199, and invalid example :307 "Skipped key placeholder @1"; md-codec `validate.rs` returns `PlaceholderNotReferenced`. |
| Distinct hardened accounts give distinct keys, as BIP 388 recommends (§5c) | BIP 388:70; pairwise-distinct rule :193. |
| §7 arithmetic: 22 × 6 × 2 = 264; 18,990 epochs × 64 = 1,215,360 | Recomputed. |
| `65,535` blocks ≈ 455 days (§10) | 65,535 × 10 min = 455.1 d (but see PM3-6). |

## Findings

### PR3-1: Important. §5a "Removing a branch": the stated survivors are ill-typed or malleable in d/u/e-required positions

**What's wrong.** A split's replacement must meet whatever the *parent*
requires of that position. The spec's survivors do not always do so:

- **`or_i` survivor loses `d`.** `or_i.d = X.d || Z.d`. Harness B1: base
  `or_d(or_i(pk(A),and_v(v:pk(B),pk(C))),and_v(v:pk(D),older(9)))` is SANE.
  Remove `pk(A)` by the spec's rule and you get
  `or_d(and_v(v:pk(B),pk(C)),…)`, which is **INVALID** ("requires its left
  child be dissatisfiable").
- **`andor` survivor `and_v(v:X,Y)` is never `d`** (`and_v.dissatisfiable =
  false`) and never `e`. Harness B2: `or_d(andor(pk(A),pk(B),pk(C)),…)` is
  SANE. Remove `pk(C)` by the spec's rule and the result is **INVALID**.
- **Type-valid but malleable.** `or_i` is `e` only as (e, f) or (f, e)
  (`malleability.rs:265-271`). Harness B3: base
  `or_d(or_i(or_d(pk(A),and_v(v:pk(B),pk(C))),pk(D)),…)` is SANE. Removing
  `and_v(v:pk(B),pk(C))` turns the inner `or_d` (f) into `pk(A)` (e), and
  the result is **INSANE-ONLY: malleable**.
- `or_b`, `or_d` X, and a dropped `a:`/`s:` Z behaved in every case tried
  (T4, T4b–d). They still inherit the general `u`-position caveat: a
  survivor that is not `u` breaks an `or_d`/`or_c`/`andor` X position.

**Failure scenario.** An owner with a template of shape B1 or B2 asks for a
"no co-signer path" or "no heir-alone path" row. `create` refuses with a
rust-miniscript type error that names a node the owner never wrote. There
is no row encoding that expresses the removal. The safety net stops a broken
card, but the feature is dead for that template shape, and the §10
"Pruning" use case fails for it.

**Can a rewrite be always valid?** No local rewrite is. The candidates:

- Replacing the removed B-typed alternative by `0` fixes B1 (Z1 SANE).
- The same replacement breaks B3 (Z2 malleable, because `0` is `e`).
- `andor(X,Y,0)` (i.e. `and_n`) fixes B2 (SANE): it keeps `d` (`0` is d),
  `u` iff Y is u, and `e` when X is safe. But it needs Y to be B, since `0`
  is B.

**Fix.**

1. For `andor` with Z removed, use `andor(X,Y,0)` when Y is B, and keep
   `and_v(v:X,Y)` only for K/V-typed Y.
2. State plainly that removal can be ill-typed in `d`/`e`-required
   positions (X of `or_b`/`or_c`/`or_d`/`andor`, either child of `or_b`),
   so `create` refuses those rows. Make `decode`'s slot table print "not
   removable" per unit, so an owner learns this before choosing a template.
3. Add B1, B2 and B3 to the test vectors as expected refusals, beside the
   existing "a removal from each split kind".

### PR3-2: Important. §5a "Adding a wait" / §6 lock-up example: `and_v(v:older(v),X)` is ill-typed in every d-required position, including both of the spec's own examples

**What's wrong.** `and_v` is never dissatisfiable, and its `dissat` is
`None` or `Unknown`, never `Unique` (`correctness.rs:335-356`,
`malleability.rs:215-225`). So the add-wait result is never `d` and never
`e`. Harness results:

- **A2:** `or_b(pk(A),a:and_v(v:older(3),pk(B)))` and the `s:` variant are
  **INVALID** ("requires its right child be dissatisfiable"). Inside the
  walk's reach, an `a:`/`s:`-wrapped alternative only occurs as `or_b`'s
  second child, which must be `Wd`. So the spec's example "`a:X` becomes
  `a:and_v(v:older(v),X)`" is **always** ill-typed. §5a's planned test
  vector "an add-wait under an `a:` wrapper" can only be a refusal vector.
- **B5 / A1:** the Liana-style template
  `or_d(pk(A),or_i(and_v(v:pkh(B),older(100)),and_v(v:pkh(C),older(200))))`
  is SANE. Add-wait on the primary `pk(A)` gives **INVALID**. §6 lists
  "add-wait on the primary branch" as the canonical lock-up, but for the most
  common template family that row cannot be built.
- **A3:** `andor(X,Y,Z)`'s alternative is the *pair* (X, Y). The text "the
  branch X becomes `and_v(v:older(v),X)`" does not say where the wait goes
  for a pair. Wrapping X gives **INVALID**; wrapping Y
  (`andor(pk(A),and_v(v:older(3),pk(B)),pk(C))`) is SANE. The rule is
  undefined here, which matters because it is frozen (§3).

Add-wait is valid (A4–A7, W1) on `or_d`/`or_c` Z, on `or_i` children (when
the `or_i` is not itself in a d/e position), on `andor`'s Y and Z, at the
top level, and on whole tap leaves.

**Failure scenario.** An owner with a Liana-shaped template follows §6's
example and asks for a lock-up slot on the primary branch. The request is
refused with a type error, and no row expresses it. Separately, a Go port
that wraps X of an `andor` pair while the Rust tool wraps Y would disagree
on the decode rule "a row that fails §5a".

**Fix.** Make the wait rewrite position-dependent, and freeze it:

- **`andor` pair:** wrap Y.
- **X of `or_d(X,Z)`:** use `andor(X, and_v(v:older(v),1), Z)`. Harness W1
  and W2: SANE, and it keeps `or_d`'s `d`, `u` and `e`. The shorter
  `andor(X,older(v),Z)` is not `u`, so it fails when the `or_d` is itself
  in a `u` position (W3 INVALID).
- **X of `or_c(X,Z)`:** use `andor(X, v:older(v), Z)`.
- **Either child of `or_b`:** refuse, and say why: no timelock is
  dissatisfiable (BIP 379: `d` "cannot rely on timelocks being satisfied").

Replace the `a:` example with one that works, and change §6's lock-up
example to name the valid form.

### PR3-3: Important. §5a: "Removing both alternatives of one split leaves no spending path and is refused" contradicts the iterative removal procedure, and removal inside an `andor` pair is undefined

**What's wrong.** Removals are applied one at a time, "innermost first", and
each replaces a split by its survivor.

- **Nested splits.** In `or_d(or_i(pk(A),pk(B)),pk(C))`, removing `pk(B)`
  leaves `or_d(pk(A),pk(C))`. `pk(A)` is now an alternative of `or_d`, so
  removing it too leaves `pk(C)` (harness R1: SANE). Both alternatives of the
  `or_i` were removed, yet a spending path remains. The blanket sentence says
  refuse; the procedure says `pk(C)`.
- **`andor` pair.** In `andor(or_i(A,B),Y,Z)`, removing A leaves
  `andor(B,Y,Z)`. B is now the X of the pair, not "an alternative of a
  split", so a second removal of B is undefined. Semantically it should drop
  the pair and leave Z.
- **Tap tree.** Removing both alternatives of a split *inside one leaf*
  kills that leaf, not every spending path, and the spec gives no rule for
  it (natural answer: remove the leaf).

**Failure scenario.** Two conforming implementations disagree on whether a
card is decodable (a D rule), or on which script a member has. An heir's
tool that refuses the card, or scans a different script, never finds funds
the owner's tool handed out.

**Fix.** Define removal semantically:

- A removed alternative deletes its path.
- A split with no surviving alternative is itself removed from its parent,
  recursively: from the enclosing split's alternative, from the `andor`
  pair (dropping the pair), and from a tap leaf (dropping the leaf).
- Only the whole script losing every path is refused.

Keep "in reverse unit order". It is order-independent for the cases
checked, but vectors should pin it.

### PR3-4: Important. §5a table op 5 vs "Evaluation": where the shift clamp applies is ambiguous, and the two readings give different addresses

**What's wrong.** Op 5 defines shift as `after → max(min_k, value − j·Δ_k)`
inside the row, which is Evaluation step (1). Step (2) then adds `e·Δ_k`,
and step (3) clamps again. The text also claims "a shifted lock is always
exactly `j` epochs earlier than the same lock at slot 0". The two readings
differ once `value − j·Δ_k < min_k`.

Example: H = 952,560, Δ = 16,384, j = 100, e = 100.

- Clamp in step (1): max(1, 952,560 − 1,638,400) = 1, then + 1,638,400 =
  **1,638,401**.
- Clamp only in step (3): 952,560 + 0 = **952,560**, which is "exactly j
  epochs earlier".

For a time lock, an unclamped intermediate below 500,000,000 would
momentarily be a *height* value. The kind must come from the template lock,
not from the intermediate number.

**Failure scenario.** The Rust tool and the Go port pick different readings.
The owner receives at the member one tool derives, and an heir using the
other tool scans a different script: funds unfound. Every row with
j > (H − min_k)/Δ hits this.

**Fix.** In op 5, write "`value − j·Δ_k`, unclamped; the kind is the
template lock's". State that clamping happens only in step (3), and add a
vector where the clamp engages.

### PR3-5: Important. §4 D-rule "A spending path mixing height and time locks": stated too broadly, and the rust-miniscript claim is false for the broad reading

**What's wrong.** BIP 379 § Timelock Type Mixing (lines 165-173): only
absolute height with absolute time, or relative height with relative time,
are forbidden on one path. It also says "It is also always legal to mix
absolute and relative timelocks (even if one is height based and the other is
time based)". rust-miniscript's `combine_threshold` flags only `csv_h/csv_t`
and `cltv_h/cltv_t` pairs. Harness: `and_v(v:pk(A),and_v(v:after(1700000000),older(10)))`
(absolute time plus relative height) is **SANE**; M2 and M3 (same-type
mixes) are INSANE-ONLY. So "rust-miniscript's sane parse rejects this" is
false for the broad wording. The §5a check says "no height/time mixing on a
path", with the same ambiguity.

This matters more now because the redesign creates new cross-type
situations:

- add-wait is block-only, so it can land on a branch with a time `after`.
- to-relative and to-absolute swaps change a lock's type. A to-absolute swap
  of a block `older` on a path that also has a time `after` creates a *real*
  CLTV mix (B7 INSANE-ONLY). A to-relative swap of a time `after` beside a
  block `older` creates a CSV mix (E4 INSANE-ONLY).

**Failure scenario.** One implementation reads the D rule broadly and
refuses a card that another issued, e.g. a template with a time-`after`
heir path plus a block-`older` recovery key on the same path, or any add-wait
on a time-`after` branch. That violates §3's "a decoder never refuses a card
any release of the same version could issue".

**Fix.** Reword the rule as: "a spending path with both a height and a time
`after()`, or both a block and a time `older()` (BIP 379 §Timelock Type
Mixing; mixing absolute with relative is legal)". Mention in §5a that swaps
and add-wait can create a same-type mix, which `create` then refuses.

### PR3-6: Important. §5a "Rows must yield valid members (D …)": a decode rule is defined as "rust-miniscript's sane check", so a library's behavior becomes part of the format

**What's wrong.** The row check is a **decode** rule, and D rules are frozen
per `mr` version (§3). But it is defined by reference to "rust-miniscript's
sane check run explicitly". That check covers types, non-malleability,
timelock mixing, repeated keys, "safe" top level and resource limits. The
library has changed these across releases, and md-codec pins an unreleased
master rev (`ff4732e`, Cargo.toml comment) that is "MORE PERMISSIVE than the
standard" in at least one place. A Go port must reproduce the exact
predicate, and a rust-miniscript upgrade can change it silently.

**Failure scenario.** A card is issued under one library version. A later
`mr` release of the same card version, built on a newer rust-miniscript (or
the Go port), rejects a row as malleable or over a limit, and refuses to
decode the card. The heir cannot get any member of that set.

**Fix.** Make the row check P-only at `create`, with a warning at decode, or
define it by reference to BIP 379's type, malleability and mixing rules plus
fixed numeric resource limits. Either way, freeze it with vectors that
include the refusals in PR3-1, PR3-2 and PR3-5.

### PR3-7: Important. §4 Liana key plus §5a key drops: "the chain code uses the account xpubs' pubkeys, which are the same for every member" is false once a slot removes a tap leaf

**What's wrong.** md-codec's recipe (`nums.rs` `liana_unspendable_xpub`,
`to_miniscript.rs:458-470`) hashes the tap leaves' key **occurrences**, in
leaf order, "per key OCCURRENCE, not deduplicated". Liana derives it from the
descriptor's actual leaves. When a row removes a leaf, or a branch inside a
leaf, the occurrence list changes, so "the chain code from this member's
leaves" and "the chain code from the card's template" give different internal
keys, and therefore different addresses. The spec states neither.
"Everything that decides a member's … script is frozen" (§3), but this input
is not listed.

**Failure scenario.** The Rust tool computes the chain code from the member
AST (the natural reuse of md-codec). The Go port computes it from the card's
slot-0 tree, which the spec's sentence suggests. For any Liana-key `tr()` set
with a pruning slot, the heir's scan misses every coin in that slot.

**Fix.** Freeze one choice. Recommended: the card's template as written,
slot 0, so it is independent of the row. Say so in §4 and in §3's frozen list,
and add a vector with a leaf-removal row on a Liana-key template.

### PR3-8: Important. §5c key check: "first 4 bytes of the keyed `WalletPolicyId` of member (0, 0)" is ambiguous about fingerprints

**What's wrong.** `identity.rs:263-277`: each `@i` record hashes a presence
byte (bit 0 = fingerprint present) and appends the 4 fingerprint bytes when
present. So the keyed id differs depending on whether fingerprints were
included. At `create` the keys may be mk1 plates with or without origin
fingerprints, or records with them. During seeds-only recovery the tool
*can* compute master fingerprints but does not know whether `create`
included them, and the pattern may be per-key.

**Failure scenario.** The owner creates with fingerprint-bearing records.
The heir recovers from seeds and the tool computes the id without
fingerprints. No assignment matches, and seeds-only recovery reports failure
on a correct seed set. Trying every presence pattern (2^m × n! candidates)
only hides the gap.

**Fix.** Define the key check over a canonical keyed form: xpubs only, every
fingerprint absent, the card's origin paths. Or define a separate hash over
the ordered 33-byte pubkeys (or 65-byte chaincode‖pubkey). Freeze it in §3's
list.

### PR3-9: Important. §5a: `0` alternatives also arise from `l:`/`u:`, not only from `and_n`

**What's wrong.** The spec restricts only `andor(X,Y,0)`'s `0` branch to
keep. `l:X = or_i(0,X)` and `u:X = or_i(X,0)` (which the spec says arrive
that way) also produce `0` alternatives, and those are branches too. Harness
E5: add-wait on that `0` gives a SANE script that differs from slot 0 in
bytes and is identical in spend semantics. So the "two rows produce the same
script" P check does not catch it, and the heir scans a useless slot.
Removing X of `l:X` leaves `or_d(pk(A),0)`, which is sane (L2), but that
alternative's paths are gone while the dead code stays.

Graded Important rather than Minor because the D rule "a row that fails
§5a" then differs between implementations, depending on whether they
generalise the `and_n` restriction.

**Fix.** Generalise the restriction: "any alternative that is the constant
`0` or `1` (from `and_n`, `l:`, `u:`) takes only keep".

### Minor

- **PM3-1: §5a op 7, to-relative argument range and encoding unstated.**
  State v ∈ 1…65535, and that a time `after` becomes `older((1<<22)|v)`. The
  same v then means blocks for one kind and 512-s units for the other. A
  unit can hold both absolute kinds when the branch contains a `thresh(1,…)`
  (a disjunction the walk treats as opaque), so one v covers two different
  durations. Consider refusing that, or giving two arguments.
- **PM3-2: §5a "Keys a slot drops": renumbering is also needed with no key
  dropped.** In `tr()` a key may repeat across leaves (BIP 388 allows it; the
  md-codec Liana doc says "per OCCURRENCE"). Removing the leaf with a key's
  first occurrence can reorder first appearance without dropping any key,
  which breaks BIP 388:199 ordering. md-codec canonicalises on encode, but
  the printed `@i` map and the `--seat` directives must follow the same
  renumbering. Say "renumbers whenever first-appearance order changes".
- **PM3-3: §5a halve/set-wait on `older` values with reserved bits.** BIP 68:238
  leaves bits 16–21 unused (reserved for a soft fork). rust-miniscript
  accepts `older(65536)` (harness V7 SANE), and consensus reads it as a
  zero-length lock. The spec's ops assume "its 16-bit value". Add a D rule
  refusing template `older()` values with bits outside `(1<<22)|0xffff`, or
  with a zero value field.
- **PM3-4: §4 minimum-delta bullet still quotes 32-slot figures.** "2,368
  descriptors" (37 × 32 × 2) and "1.95 B scripts" (30,460 × 64 × 1000) assume
  S = 32. The §7 example was updated to say "with the `classic` preset's 32
  slots"; do the same here, or give the per-slot figure.
- **PM3-5: §5c same-label placeholders must differ in origin path.** Two `@i`
  with the same seed label and the same origin path derive the identical xpub
  (a BIP 388:193 duplicate), and an unhardened-only difference makes one key
  derivable from the other. Make it an explicit D rule: same label implies a
  hardened difference in origin path.
- **PM3-6: §10 "at most 65,535 blocks, about 455 days".** That uses 10
  min/block, while the spec's own convention (§6) is 9 minutes so that
  dates err early: about 410 days. For time-based `older` the cap is 65,535 ×
  512 s ≈ 388 days. Quote the conservative figure.
- **PM3-7: §5c "Seed reuse yields distinct keys only through distinct
  hardened accounts" is overstated.** Distinct unhardened origin steps also
  give distinct keys (BIP 388:70 explicitly does not mandate hardening), but
  those keys are linkable. Say "distinct keys *that are not derivable from
  one another*".
- **PM3-8: §5c / Q13, signer support for one device holding several
  placeholders.** BIP 388 permits it, but whether each signer signs for every
  internal placeholder is not established. Add it to Q13's gate; it is not
  verified here.

## Notes

- `or_c` rewrites, `or_d` survivors, the (X,Y)-pair removal, and tap-leaf
  removal are type-safe in every case tried. The risky cases are the `or_i`
  and `andor`-Z survivors (PR3-1) and add-wait in d-positions (PR3-2).
- "Lock values do not change types, so the two epochs stand for all" holds
  for types and kinds (clamps keep kinds). Script size is monotone in the
  epoch for every op, so checking the last epoch covers resource limits.
