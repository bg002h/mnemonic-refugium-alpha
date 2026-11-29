# W-14 stage 2: STOP-A analysis-limit reachability reconnaissance

Date: 2026-10-30.

Fixed source baseline: `ac87bc01b2104fdefeadb4f39423acd58b007032`.
Worktree: `/scratch/code/shibboleth/mr-w14s2-typed-results`.
Branch: `build/w14-stage2-typed-results`. HEAD matched the baseline and the
worktree was clean on entry. Source references below are baseline-relative;
the inspected source files still matched that commit before writing this report.

Scope: the STOP-A question in `design/agent-reports/w14-stage2-wd-r1-fold.md`,
specifically the `Signs::Tree` calls in `kits/refuges.rs`. This is independent
source analysis, not a typed-API design, implementation, behavior change, or
phase acceptance review. Required ancestor/worktree guidance and the local
architecture routes and delivery receipts were consulted. Their dated product
snapshots are not substituted for the fixed source baseline above.

## Finding

**For admitted cards reaching the existing refuge-output pipeline, STOP-A's
analysis-limit fallback is unreachable at this baseline.** The necessary
`member_paths(epoch, 0)` call rejects first if the later counting walk could
exceed `MAX_PATHS`. This includes intermediate threshold states and the early
Cartesian-product bound, not merely the final number of paths. The swallowed
`Err` is also unreachable there: it can only come from looking up the same
immutable slot tree that the earlier successful call already obtained.

This closes the narrow reachability question by a source argument. It does
not claim that every decodable card passes every work limit, or that arbitrary
publicly constructed `Walk`/`Path` values enjoy the same invariant. No product
decision about new limit text is required by this particular admitted-card
route. No claim of general spending-analysis correctness is made.

## Actual prerequisite and tree invariants

1. `crates/mr-codec/src/kits/refuges.rs:254` builds every refuge through
   `v.ev.member_key_sets(epoch, 0)?`. Its `to_card` at line 282 constructs
   `Signs::Tree` only for `Quorum::Over`, retaining that evaluator and a clone
   of that call's local-seat path. Both later queries use slot **0**. The
   holder's seats are mapped back to local seats; the minimum query uses
   the retained path's local `keys` (lines 56–86).
2. `crates/mr-codec/src/paths.rs:1099` calls `member_paths(e, s)?` before
   attempting the uncollapsed `member_leaf_paths`. Only the **latter**
   call's `TooManyPaths` is caught to permit a tree-derived quorum.
   An error from collapsed `member_paths` escapes. `refuge_tables` and
   `refuges_block` propagate `refuges(card)?` before constructing their
   output (`kits/refuges.rs:644` and `:658`). Thus the direct prerequisite
   suffices; this argument does not need a claim that a distant mint guard
   always rejects the card earlier.
3. Real decoded shapes pass through `unit_walk` before evaluator creation
   (`crates/mr-codec/src/card.rs:1475`–1502). Creation likewise uses
   `unit_walk` (`app/create.rs:1757`, `:1779`). `unit_walk` starts `Ids(0)`
   and calls `from_md1` (`walk.rs:256`); `from_md1` allocates a fresh ID for
   each node recursively (`tree.rs:170`–209). Sibling subtrees therefore
   have disjoint lock-node IDs, even when their lock values are equal.
4. Slot 0 is exactly the cloned template root (`eval.rs:625`–631); only
   subsequent slots undergo row rewrites. All its node IDs are below
   `template_id_limit`. No added-node exception in the counting walk needs
   to be assumed safe for this route.
5. Epoch choice does not change this tree, its leaves, or lock IDs. Cached
   skeletons enumerate with the same walker and limits, then only revalue
   absolute locks (`paths.rs:867`–914, `:1014`–1056). Hence a successful
   cached `member_paths` is not a way around the prerequisite.

## Why the later walk cannot hit the cap

Compare collapsed `Walker::paths` / `Walker::thresh`
(`paths.rs:362`–458) with `signs` (`paths.rs:1286`–1354).
Ignore signature costs initially and compare the sets of lock-node-ID sets
they can produce at corresponding subtrees and threshold states.

The counting walk filters leaves by the selected path and available seats.
Every retained key, multi, hash, lock, true leaf, and taproot key-path choice
also exists in the unrestricted path walker. A removed leaf contributes no
counting state. Both walks use alternatives, conjunctions, and the same
exact-k threshold recurrence. Consequently each counting lock set has a
corresponding unrestricted lock set. Collapsing a threshold unions its keys
and leaves without removing its lock-set entry, so it preserves that support
invariant. Several unrestricted paths may share a lock set; this only makes
their path count greater than the counting map's cardinality.

The cap sites need separate treatment:

- **Alternatives and taproot:** `signs_alt` merges equal lock sets and checks
  the resulting map length (`paths.rs:1261`). `Walker::paths` concatenates
  the unrestricted paths and checks their length. A filtered map cannot
  exceed that unrestricted count.
- **Conjunctions and the conjunction arm of `andor`:** `signs_cross`
  checks the product of its two map sizes before merging (`paths.rs:1269`).
  Each size is bounded by the corresponding unrestricted path count.
  `cross` checks that unrestricted product (`paths.rs:302`), so a counting
  product above 4,096 would already have failed the earlier walk.
- **Thresholds, including intermediate counts below k:** both walkers keep
  the same child-prefix/count dynamic-programming states. The path walker
  checks every insertion into `next[count + 1]`, not just the final state's
  size (`paths.rs:431`–455). The counting state is supported by that map.
  Its union-length checks therefore cannot newly exceed the cap.
- **The subtle threshold product precheck:** unlike `cross`,
  `Walker::thresh` does not explicitly check the product before insertion.
  Nevertheless each pair used by `signs_cross(states[count], child)` has
  its first lock set entirely in preceding children and its second entirely
  in the current child. Those ID universes are disjoint. Union is injective
  on these pairs: intersecting the union with either universe recovers that
  component. Thus a product above 4,096 implies more than 4,096 *distinct*
  unions. All occur in the corresponding unrestricted threshold update;
  its insertion check must fail. Prior contents of `next[count + 1]` cannot
  shrink the set of distinct unions being inserted.

The walkers also agree on supported child-node tags. A tag that reaches the
counting walk's unsupported-tag `None` would have reached the unrestricted
walker's `Error::Md` first. Together with the cap argument, successful earlier
enumeration rules out internal `signs(...) == None` for this route.

## Distinguishing ordinary None, limit None, and Err

`min_signers_within` (`paths.rs:1364`–1376) has two different `Ok(None)`
routes: failure of `signs`, or absence of the requested exact lock set in a
successfully computed map. The first is excluded above. The second remains
normal when the supplied holder seats cannot satisfy that selected path;
`satisfied_by == false` then is not an analysis-limit answer.

For `fewest`, the query supplies **all** of the selected path's keys. Each
enumerated path retains at least one satisfaction witness; collapsed paths
retain the union of their witnesses' keys and leaves and the same lock set.
That witness survives the leaf/seat filter. The map therefore contains the
requested exact lock set, so this call returns `Some(minimum)` rather than
using the all-keys fallback. This is the existing counting interpretation,
including its treatment of hash leaves, not proof that a holder has preimages.

The only `?` that can produce an `Err` inside `min_signers_within` is
`shape_tree(s)`. `member_paths_checks` already obtained the same tree for
slot 0 (`paths.rs:919`–937). `shape_tree` reads the evaluator's stored shapes
(`eval.rs:689`), which are not changed by path caches or the held-seat set.
The fold's wording should therefore not be read as saying that this method
returns `Err(TooManyPaths)` on this path: cap exhaustion is `Ok(None)` here;
the earlier enumeration is what returns `Err(TooManyPaths)`.

## Tests inspected and validation limits

Source inspection, **not test execution**, established the following existing
coverage:

- `tests/jf_items.rs:217`, `jf13_key_sets_past_cap_threshold`: large signing
  sets yield `Groups`; this is not excessive distinct lock sets.
- `tests/jf_items.rs:247`, `jf13_key_sets_past_cap_no_form`: a threshold with
  an older-lock child yields `Over` when a plain k-of form cannot describe it.
- `tests/jf_items.rs:275`, `jf13_min_signers_within_past_cap`: distinguishes
  eight keys now from seven after a lock and checks isolation of alternatives.
  Its legitimate `None` cases are insufficient seats, not cap exhaustion.
- `src/paths.rs:2421`, `gs_skeleton_paths_equal_direct_enumeration`: checks
  cached/direct agreement, including a wide threshold whose uncollapsed
  form exceeds `MAX_PATHS` while its collapsed form succeeds.
- `crates/mr-cli/tests/w14s2_cli.rs:1464`, `w14s2_alone_spend_over_cap`:
  exercises the actual `Tree` output with the council threshold, including
  the alone-spend row and minima of nine and one. It exceeds signing-set
  enumeration capacity, not the lock-set bound addressed by STOP-A.
- `src/paths.rs:2560`, `gs_skeleton_fallback_on_duplicate_ids`: deliberately
  constructs a malformed-ID walk accepted by `Evaluator::from_walk`. This
  demonstrates why the admitted-tree provenance qualifier matters; cached
  fallback behavior does not validate uniqueness for arbitrary callers.

Codec test paths in the first five bullets are relative to `crates/mr-codec/`
unless otherwise stated. These tests do not themselves encode the full
threshold-product implication proved above. No synthetic test was needed to
settle this bounded question; no build, Cargo target, scratch worktree, Core,
wallet, network, commit, or push operation was performed for this recon.

## Handoff and boundaries

The parent can record STOP-A as source-resolved for existing admitted-card
refuge output, with the unique-ID and prior-enumeration prerequisites explicit.
No output change follows from this finding. The parent retains all typed-API
implementation and planning ownership.

If future work bypasses `member_key_sets`/`member_paths`, changes either cap,
allows shared/duplicate lock-node IDs, or promises analysis for arbitrary
hand-built evaluator/path inputs, this proof must be revisited. A product
decision would then be needed about refusal versus an explicit unknown result;
an exhausted computation should not silently become a definitive inability to
spend or an exact all-keys minimum. This report neither selects that behavior
nor expands the current work's authority.

An optional regression for later ownership is the implication that successful
collapsed enumeration on a unique-ID tree prevents counting-walk exhaustion,
with nested thresholds near the cap. Such a regression should distinguish
internal exhaustion from ordinary absence of a satisfying held-seat set.
The present source proof is bounded to the existing slot-0 refuge pipeline;
it is not a new guarantee for every other caller of the shared paths API.
