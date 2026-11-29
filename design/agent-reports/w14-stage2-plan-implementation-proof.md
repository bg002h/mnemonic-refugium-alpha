# Public-plan slot-zero counting proof

Source inspected: a6cf8784 on build/w14-stage2-plan-analysis. This proves the
new analyzer route's cap implication; it does not borrow admission from a
fabricated card, the old actual-output proof, or an arbitrary caller-made tree.
References are repository-relative; source hashes accompany final gate evidence.
No claim here replaces the public/private fixtures, mutations or review.

## Fresh unique IDs

`plan_analysis/normalize.rs::templates` parses each supported declaration with
synthetic public keys, invokes `unit_walk`, and checks type/size/sanity and the
supported sorted-fragment boundary. `walk.rs::unit_walk` starts `Ids(0)`;
`tree.rs::from_md1` allocates fresh IDs recursively. The route therefore begins
with disjoint node-ID universes for sibling subtrees, even for equal lock values.

The proof does not rely solely on that construction. Before enumeration,
`plan_analysis/paths.rs::prerequisites` walks the actual slot-zero tree with
`unique_ids`: every ID is strictly below `walk.next_id` and is inserted exactly
once in a fresh set. Reused IDs and IDs beyond the limit fail closed. The test
faults rebuild the evaluator from the bad walk, so comparing two copies alone
cannot accidentally substitute for this uniqueness check.

## Immutable slot-zero tree

Normalization constructs `Evaluator::from_walk(template.walk.clone(), axis,
rows)` and supplies the checked chain layout. Evaluator construction stores the
unmodified template root in slot0 (`eval.rs`, shape construction at627); later
row rewrites affect later slots. `prerequisites` compares the actual slot0 tree
against both the normalized walk and evaluator walk, checks the ID limit, axis,
slot count and each row. A separately valid but changed tree is rejected.

`computed` borrows this same shape immutably across enumeration and quorum
queries. It retains the enumerated local `(Path, Quorum)` pairs in the shape;
`holders.rs::facts` consumes those pairs with the same evaluator/map, never a
caller-supplied or reconstructed path. Every precise tree query explicitly uses
slot0. Epoch changes lock values, not this tree's IDs or structure. Cached
`member_paths` skeletons use the same walker and limit, only revaluing absolute
locks; they cannot bypass the collapsed enumeration cap.

## Total mappings

Normalization checks declaration IDs and typed-seat numbering independently.
At the operation boundary `prerequisites` requires unique stored seats and
stable PlanIds, contiguous local key indices, equal map/key cardinality, an
injective local-to-stored map and a stable mapping for every mapped seat.
All plan `Signs::from_local` calls receive that checked map. Tree satisfaction
maps held stored seats back to local seats; quorum minima use the retained
local path keys. Output identities come through stored-seat-to-PlanId lookups.

The shared constructor's legacy identity fallback remains for actual reporting;
the public route proves its missing-entry branch unreachable before calling it.
A private missing-map fault must produce InternalInvariant, never an identity
answer. Known plan paths and their retained rules are created together, so the
holder phase cannot run on unchecked rules after a failed prerequisite.

## Collapsed enumeration first

`plan_analysis/paths.rs::computed` calls `member_key_sets(epoch,0)` only after
all prerequisites. `paths.rs::member_key_sets` first calls `member_paths(e,s)?`.
Its collapsed failure propagates before any attempt to enumerate key subsets.
Only overflow of the separate `member_leaf_paths` expansion permits
Quorum::Groups/Over. No qualifying epoch is an explicit timing result and skips
path computation; it is never replaced with epoch0.

For Over, `spending::Signs` uses `min_signers_precise` on the retained path.
The required earlier collapsed success is therefore on the exact tree, slot,
ID limit and path provenance used by the counting recurrence. Sets/Groups use
the exact retained representation and do not substitute seat count on failure.

## Injective composition

Compare `paths.rs::Walker::paths/thresh` with `signs` on corresponding subtrees.
Every counting state is a lock-ID set with a minimum signature cost. Its leaf
and held-seat filters only remove witnesses from the unrestricted collapsed
walker. Keys, multis, hashes, constants, locks and taproot choices have the same
support there; a disabled leaf contributes no counting state. Merging signature
costs does not create new lock sets. Collapsing unions keys/leaves of witnesses
with the same locks, preserving support for each retained set.

Alternative unions are no larger than the unrestricted alternatives, which are
capped. At an ordinary conjunction, the two counting-map sizes are bounded by
the corresponding unrestricted path counts, whose Cartesian product is checked
by `cross` before construction. This also covers the conjunction arm of andor.

At a threshold update the preceding-child lock universe and current-child lock
universe are disjoint, by checked unique IDs. Their union map is injective:
intersecting a union with either universe recovers its component. Thus a product
of more than4096 counting pairs implies more than4096 distinct unrestricted
unions in the matching threshold update. This is why the early `signs_cross`
product check cannot newly fail merely because the collapsed walker checks
insertions rather than explicitly checking that product.

## Intermediate threshold states

Both recurrences start with the empty witness at count0 and, for every child,
clone the previous prefix states and update count+1 for every count below k.
The support induction applies to **every child prefix and every count0..k**,
including counts that will never appear in the final state's answer.
`Walker::thresh` checks `next[count+1].len()` after every insertion, not just
its final state. `signs` checks each product and alternative union in the same
prefix/count recurrence. Existing entries cannot erase the distinct unions
from any single product. Therefore every counting cap site is bounded by the
prior successful collapsed walk, including intermediate states in15-of15.
The private boundary test intentionally demonstrates why considering only the
final path count would be insufficient; its malformed/internal trees are not
claimed to be supported public templates.

## Precise failure results

`CountingFailure` distinguishes Limit, UnsupportedTree and evaluator Tree error
from exact `Ok(None)` (no witness for the requested exact lock set). All supported
node forms in the counting walk have matching earlier walker support; a truly
unsupported form would fail earlier. Tree lookup reads the same stored slot0.
With all of a retained path's keys, at least one of its collapsed witnesses
survives; quorum computation must return an exact minimum, not absent witness.

The implication is a normal-route argument, not permission to swallow errors.
Any broken invariant, absent full-path witness or counting failure becomes
Unavailable/InternalInvariant. Collapsed TooManyPaths becomes
Unavailable/CollapsedPathLimit. Dependencies and aggregate path counts retain
those blockers. Holder queries also retain precise counting failures. Test-only
caller-local faults exercise those real translation/dependency sites. The old
public `min_signers_within` wrapper deliberately retains its historical lossy
None/error contract, and actual adapters retain legacy fallback conventions.

## Separate collaborator budget

The proof bounds a single signing computation, not the number of subsets of
people. `holders.rs` passes `Some(PLAN_COLLABORATOR_STEPS)` (65536) to the shared
cardinality/lexicographic search. Each candidate consumes exactly one step;
the check occurs before the next candidate, so a success on candidate65536
is known, while a request for candidate65537 is unavailable. The budget starts
fresh for each person/path cell. Role-first person order supplies tie ordering.

Exact all-people-union impossibility, disjoint/signs-nothing and already-alone
checks need no subset budget. Exhaustion is CollaboratorLimit in only that cell;
paths, creator, Needs and other decidable cells remain independently available.
The private companion pins production65536 and the actual adapter's explicit
`ACTUAL_COLLABORATOR_BUDGET=None`, and exercises the complete analyzer pipeline.
The actual adapter therefore remains unbounded. No timing/cancellation/global
mutable switch can turn this deterministic budget into a negative spend answer.
