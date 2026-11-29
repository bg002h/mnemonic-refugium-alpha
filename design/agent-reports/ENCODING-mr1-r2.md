# ENCODING-mr1-r2 — round-2 encoding/determinism review

Target: `design/SPEC_refugium_mr1.md` at `5522c0d`. Lens: would two independent
implementations (Rust now, a Go port later) produce byte-identical `mr1`
cards, identical members (e, s) — chains, lock values, locked-branch index —
identical seatings under the §4 heir rule, identical e_hi / scan ranges and
batch splits, and decode each other's cards?

Method: read the current spec in full, plus `FACTCHECK-mr1.md`,
`ENCODING-mr1-r1.md` (EN-1..EN-4) and `ENCODING-PROTOCOL-mr1-r2.md`
(EP2-1, EP2-2) to establish what is already settled and folded. Verified by
direct textual comparison that the current §5 text is the fold that answers
EN-1..EN-4 and EP2-1/EP2-2 verbatim (the two-`andor` example, the "opaque all
the way down" `thresh` rule, the pre-order/`Body::Children` order statement,
the `TapTree`-flattening sentence, and the `and_n → andor(X,Y,0)` rewrite are
all present in the 5522c0d text). No new scratch harness was built: every
question below resolves by hand-applying the spec's own stated rules to
concrete shapes, the same method the prior encoding rounds used for cases the
current text already central to the brief. `scripts/factcheck/` and
`md-codec` source were consulted to confirm wire-tag/field facts (`tag.rs`,
`tree.rs`) but not recompiled, since no shape below turns on a new compiler
output.

**NC / NI / NM / NN: 1 / 2 / 0 / 0**

## Worked cases — §5 locked-branch walk (6 shapes)

1. **One-leaf `tr()`**, `tr(K, and_v(v:pk(H), after(N)))`: spec states this
   directly — "a tree of one leaf... is a split with that single
   alternative... the leaf is branch 0 and slot 16 opens it." Unambiguous
   (real key or NUMS internal key, both stated).
2. **Nested TapTree**, e.g. 3 leaves wire-encoded as `TapTree(TapTree(L1,L2),
   L3)` (`descriptor_route.rs::taptree_to_node`'s binary nesting): spec's
   flattening sentence ("The walk first flattens every `TapTree` node, at any
   depth, into its leaves in left-to-right order... `{A,{B,C}}` and
   `{{A,B},C}` give the same three alternatives") resolves this exactly —
   closes EP2-1. Unambiguous.
3. **`thresh` with an inner `or_d`, not at the root** — e.g.
   `and_v(v:pk(A), or_d(pk(B), thresh(2,pk(C),pk(D),or_d(pk(E),and_v(v:pk(F),older(50))))))`.
   Walk: `and_v` conjunction, descend both; `pk(A)` no lock; `or_d` is a
   split, alternatives `pk(B)` (no lock, unindexed) and the `thresh(...)`
   subtree. `thresh` and "everything inside it" is opaque regardless of
   depth, so the nested `or_d`/`older(50)` inside it never surfaces as a
   separate branch — the whole `thresh` subtree is branch 0 (1 locked
   branch, `older(50)` belongs to it). Unambiguous, and confirms "opaque all
   the way down" applies transitively, not just to a `thresh` that is
   itself the tree root (the case EN-2/EP2 originally worked).
4. **`andor` with the disjunction in `Y`** (satisfaction side) —
   `andor(pk(C), or_d(pk(D), and_v(v:pk(E), older(30))), pk(F))`: the `(X,Y)`
   pair is a conjunction the walk descends through; `X=pk(C)` has no lock and
   sits beside the reachable split in `Y`, by the same precedent as
   `and_v(v:older(n), or_d(...))`; branches are `pk(D)` (unindexed) and
   `and_v(v:pk(E),older(30))` (indexed), plus `Z=pk(F)` (no lock, second
   top-level alternative). 1 locked branch. Unambiguous under the general
   recursive definition ("a branch is an alternative of a split whose
   subtree contains no split the walk would reach"), which is now stated as
   a total rule rather than by example.
5. **`andor` with the disjunction in `Z`** (the mirror case, not previously
   worked in either prior encoding round) —
   `andor(pk(A), older(10), or_d(pk(B), and_v(v:pk(C), older(20))))`: the
   `(X,Y)` pair (`pk(A)`, `older(10)`) contains no further reachable split,
   so it is one branch (`older(10)` indexed). `Z`'s subtree does contain a
   reachable split (`or_d`), so `Z` is not itself a branch; the walk
   continues into it, giving `pk(B)` (unindexed) and
   `and_v(v:pk(C),older(20))` (indexed). Total 2 locked branches, in
   pre-order: `(X,Y)`'s `older(10)` first, then `Z`'s `older(20)`.
   Unambiguous, symmetric with case 4 — confirms the recursive definition is
   genuinely total over both `andor` alternatives, not just the one worked
   example the spec text carries.
6. **`l:`/`u:` wrappers**, `or_i(0,X)` / `or_i(X,0)`: `False` alternative has
   no lock and is excluded by "index only branches that contain at least one
   lock"; `X` is the sole indexed alternative. Matches the spec's own
   preamble on how `l:`/`u:` arrive on the wire. Unambiguous.

All six hand-applied shapes resolve to one answer under the current text. The
§5 walk, as written in 5522c0d, is a total function over every case tried —
this is a genuine improvement over both 454cfb1 (r1) and the intermediate
fold r2-protocol reviewed, and I found no new split-rule ambiguity.

## Worked cases — §4 seating rule (4 configurations)

Seating is under dedicated parallel review this round (`rereview-seating` ×4);
this pass is confirmatory, scoped to encoding/determinism (is the *algorithm*
a total, order-independent function of its inputs), not exhaustive policy
review.

1. **Shared origins** (two slots with identical origin path, no declared
   fingerprint, e.g. two `sortedmulti` cosigners both at
   `m/48'/0'/5'/2'/<c;c+1>/*`): step 1 (fingerprint match) doesn't apply
   (no fingerprint declared); step 2 doesn't apply (both slots satisfied by
   either of 2 keys); step 3 assigns by ascending bytewise order of each
   key's 33-byte compressed pubkey, lowest key to lowest `@i`. Deterministic
   — the ordering key (compressed pubkey bytes) is a total order with no
   ties possible for distinct keys (duplicates are refused separately, BIP
   388).
2. **Partial fingerprints** (one slot declares a fingerprint, a sibling slot
   at a different origin does not): step 1 resolves the fingerprint-bearing
   slot from the pool first (removing that key and slot from further
   consideration); the remaining slot then falls to step 2 or 3 over the
   remaining keys. The three steps are explicitly ordered and each removes
   what it resolves before the next runs, so there is no dependency-order
   ambiguity between "which slot gets processed first" among same-step
   candidates — step 3's bytewise order is exactly the tie-break the text
   supplies for that step's remaining ties.
3. **`sortedmulti` group**: text explicitly states seating still assigns
   `@i` by canonical order (step 3) *within* a `sortedmulti`/`sortedmulti_a`
   group, and that only the `create`/`upgrade` "would the rule seat any key
   differently" comparison treats permutations within one such group as
   equivalent (since `sortedmulti` re-sorts pubkeys at script-construction
   time regardless of placeholder order). This is a clean, explicit
   carve-out — no ambiguity found.
4. **Missing plate**: step-3 assignment can't complete (a slot has no
   satisfying key left) → the algorithm "fails," and the failure is required
   to name the gap kind (missing plate / extra plate / conflicting
   fingerprint), triggering `--try-seatings`. Deterministic in that both
   implementations reach the same fail/succeed verdict from the same key set
   — the only avenue for divergence would be *which* gap-kind label is
   printed on a failure with multiple simultaneous causes, which is a UX/
   error-message question, not a scripts-diverge question, so it does not
   meet this review's Critical/Important bar.

No new encoding-relevant seating finding. (Non-encoding seating concerns —
policy soundness, UX of the refusal/override flow — are the dedicated
seating reviewers' scope.)

## e_hi for a mixed height+time template

Worked example: template has an independent height-based `after(H)` branch
(delta_blocks = 52,560, ≈1 year) and an independent time-based `after(T)`
branch (delta_seconds = 31,536,000, ≈1 year), on different spending paths
(admission permits this — §4 only refuses height+time mixed on the *same*
path). Tip height 900,000, tip time ≈ now.

- `e_k(height)`: first e with `H + e·52,560 > tip_height + 584,400`
  (10-year horizon in blocks). Well-defined per the stated formula.
- `e_k(time)`: first e with `T + e·31,536,000 > tip_time + horizon_seconds`.
  Well-defined per the same formula, independently.
- `e_hi = max(e_k(height), e_k(time))`, capped at "the last valid epoch."

The per-kind e_k computation is unambiguous and both implementations compute
the same numbers from the same inputs. The gap is in what "the last valid
epoch" itself means for a template that mixes kinds:

### EN2-1 (Important) — "the last valid epoch" for a mixed-kind template silently equals the *shorter*-lived kind's structural cap, and the spec's own framing obscures this

§5's epoch-axis text states the admission-time cap kind-by-kind ("Refuse an
epoch where a height would reach 500,000,000 **or** a time would exceed
2³¹−1... Time-based sets therefore end at 2038-01-19... Height sets run far
longer") and its two illustrative examples are each single-kind
(`after(1800000000)` alone; `after(900000)` alone). Read literally, the
"refuse an epoch where...A or B" disjunction *does* give a well-defined,
deterministic answer for a template that has branches of both kinds: the
whole epoch (all its branches, of either kind) is refused once *either*
kind's structural cap is reached, so "the last valid epoch" is a single
scalar equal to `min` of the two per-kind caps — almost always the time
cap (2038), regardless of how far the height branches could otherwise run.

This is a real ambiguity for two reasons, not just an undocumented
consequence:

1. **The two illustrative examples are both single-kind**, and the connecting
   prose ("Time-based sets... Height sets...") reads as presenting two
   alternative *kinds of set*, not two *parts of one set*. A careful reader
   could just as reasonably conclude each kind's branches are capped
   independently — i.e. a mixed template's height branches keep working
   past epoch ~11–90 (whatever epoch trips the 2038 cap) while only its
   time branches become undefined past that point — since nothing in §5 or
   §7 explicitly rules that reading out, and §6's singular "the last valid
   epoch" language is compatible with either a single set-wide scalar or a
   summary of "the smallest per-kind cap, printed once."
2. **The two readings produce different refuse/accept verdicts for the same
   (card, e, s)** on a height-only branch past the time cap: under the
   global-min reading, `member --epoch 50` on the height branch of the
   example above is refused (whole epoch beyond "the last valid epoch");
   under the per-kind reading, it succeeds and derives a script. That is a
   funds-recovery-relevant divergence — an heir using an implementation that
   read this the second way could locate and derive a member the other
   implementation refuses to scan for or export.

Since admission does not forbid a template with independent height- and
time-locked branches (only same-path mixing is refused), this case is
reachable by an ordinary template design (e.g. a long height-based
inheritance ladder plus one small time-locked emergency branch), and the
resulting truncation — the *entire* set's usable epoch range collapsing to
whatever the smaller of the two kinds' caps allows, typically under 2038 —
is severe enough (potentially thousands of otherwise-valid height epochs
becoming unreachable) that the spec should state the rule explicitly rather
than leave it inferable from a disjunction buried in one sentence.

**Fix:** add one explicit sentence: "the last valid epoch of a set is the
smallest of each present kind's own last valid epoch; mixing an absolute
time-lock branch into a template with a height-based branch caps the whole
set's lifetime at whichever kind's structural limit (usually 2038 for the
time branch) is reached first, however long the height branches could
otherwise run — `create`/`upgrade` should say so explicitly when a template
mixes kinds, not just print the resulting date."

## Frozen-per-version list completeness

§3's versioning paragraph enumerates what "decides a member's branch or
script" and is therefore frozen per `mr` version: "the stride of 32, the
branch formula, the slot table, the minimums, the ladder and the
locked-branch algorithm (§5)," plus what "the owner's guardrails and the
heir's default scan must agree on": "the e_hi function, the default horizon
... and the 9-minute block conversion (§7)."

### EN2-2 (Critical) — the §4 seating rule is not in the frozen-per-version list, despite being exactly what decides which key fills which script slot

The §4 seating algorithm (satisfaction test, the three-step
fingerprint/uniqueness/canonical-order procedure, and the failure
conditions) determines **which pubkey occupies which `@i` placeholder**,
which is precisely "everything that decides a member's... script" by the
frozen-list's own stated criterion — a different seating produces a
different set of pubkeys in the compiled script for the identical (mr1 card,
e, s). Yet §4's rule is never named in §3's enumeration, which lists only
§5's branch/lock machinery and §7's scan machinery.

This is exactly the property the brief's central question names —
"identical seatings under the §4 heir rule" — and it is a real gap, not
merely a documentation nicety: nothing in the current text obligates a
future `mr` release (Rust or the Go port) to bump the version number before
changing any part of the seating algorithm (e.g. fixing a tie-break edge
case, changing how a `sortedmulti` group's internal permutation-equivalence
is decided, or altering step ordering). Two tool builds at the *same*
declared `mr` version could then seat the identical key set differently and
derive different scripts for the identical card and (e, s) — the Critical
bar this review uses, and directly on point for a Rust/Go interop question
since the two ports are near-guaranteed to be built and updated on different
schedules.

**Fix:** add the §4 seating rule (the satisfaction test and all three
steps, in order) to the frozen-per-version enumeration in §3, alongside the
§5 locked-branch algorithm it already lists.

### EN2-3 (Important) — §4 admission predicates and the header-flag consistency check are also absent from the frozen list, though §4 itself says it runs at decode

§4 is headed "Admission (refuse on create and on decode)" — i.e. the full
admission rule set (no-timelock refusal, delta-minimum refusal, mixed
height/time-on-one-path refusal, Liana-unspendable refusal, the >16
lock-bearing-branches refusal, and the seating-ambiguity refusal covered
above) is explicitly re-run by `decode`, not just by `create`/`upgrade`.
Separately, §3 states the header's presence flags are "normative: decode
reads them before the template and refuses when a flag disagrees with the
template's lock kinds" — another decode-time refusal predicate.

None of these decode-time refusal predicates appear in §3's frozen-per-
version list either. Because a card's `mr` version number is the only
signal a decoder has for "which ruleset applies," and the frozen list is
the thing that pins that ruleset in place, an admission or flag-consistency
change that ships without a version bump could cause a future tool release
to newly *refuse to decode* a card that an earlier release (at the same
declared version) accepted and that may already hold funds — or, in the
other direction, newly *accept* a card an earlier release correctly
refused, admitting a shape whose per-member script derivation was never
validated against §5's own invariants. Either direction is exactly the
"two implementations disagree on whether this card decodes at all" failure
mode the brief's central question asks about.

**Fix:** either (a) add "every §4 admission predicate, and the header
presence-flag consistency check" to the frozen-per-version list, or (b) if
some admission rules are deliberately meant to evolve without a version
bump (e.g. tightening a refusal is presumed always safe because it can only
refuse cards a stricter rule would have refused anyway), say so explicitly
and explain why loosening never needs to happen — the current text is
simply silent on which category each §4 rule falls into.

## Not re-flagged (already settled by this fold)

- EN-1/EN-2/EN-3/EN-4 (r1) and EP2-1/EP2-2 (protocol r2): all confirmed
  closed by direct comparison of the fold text against each finding's own
  cited example; see the six worked shapes above, several of which reuse the
  prior rounds' own compiler-derived examples and get the same answer the
  prior rounds' authors predicted the fix would produce.
- D1–D4 (`FACTCHECK-mr1.md`): re-read against current §5/§7 text; still
  folded correctly (ladder bottoms at 3 not 1 per the current table's
  15-slot ladder — matches D1's correction; the 2³¹−1 `after()` cap is now
  stated directly in §5's epoch axis — matches D2; the Liana-unspendable
  shape is now an explicit §4 admission refusal — matches D3; chunking and
  the 80-symbol cap are stated in §3 — matches D4).
- Header bit layout, set-id hash construction, chunk header layout: still
  open per §9 item 1, correctly not claimed settled anywhere in the current
  text; nothing in this round's findings depends on resolving them.

## Scratch harness

None created. Every question above resolves by hand-applying the spec's own
stated rules and by reading `md-codec`'s `tag.rs`/`tree.rs`/
`descriptor_route.rs` (already on disk from prior rounds, not modified) for
wire-shape facts; no shape here produces a compiler output not already on
record from `ENCODING-mr1-r1.md` or `ENCODING-PROTOCOL-mr1-r2.md`, so no new
`scripts/enc2-scratch/` crate was needed.
