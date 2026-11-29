# ENCODING-PROTOCOL-mr1-r2 — scoped re-review of fold `4e37348`

Target: `design/SPEC_refugium_mr1.md` as folded by commit `4e37348bb39a24ff9072b2700708fccc3f3cf9ce`
("Fold round-1 lens reviews into the mr1 spec (fold 2)"). Answers whether that
fold closes `ENCODING-mr1-r1.md`'s EN-1..EN-4 and `PROTOCOL-mr1-r1.md`'s PF-1,
and whether the new §5 locked-branch walk is total and unambiguous over every
`md-codec::tag::Tag` variant. No fresh audit beyond these two questions.

Sources: the fold diff (`git show 4e37348`); `md-codec/src/tag.rs` (36-variant
`Tag` enum, `0x00..=0x23`); `md-codec/src/tree.rs` (`Body` shapes, `Body::Tr`,
`write_node`); `md-codec/src/descriptor_route.rs` (`descriptor_from_text` →
`from_str` → `terminal_to_node`/`taptree_to_node`, the actual encode path a
template takes) and `to_miniscript.rs` (its inverse, `node_to_miniscript`);
`md-codec/src/compose/mod.rs` (the *unused-by-`mr`* cost-based lowering, kept
separate for contrast); Bitcoin Core `src/serialize.h` and
`src/httpserver.cpp` at `/scratch/code/bitcoin` (re-spot-checked, unchanged
since PF-1). No scratch harness was needed — every question here resolves by
reading `tag.rs`/`tree.rs`/`descriptor_route.rs` against the spec text, not by
compiling miniscript.

**NC / NI / NM / NN (new findings only): 1 / 0 / 1 / 0**

## 1. Verdict per prior ID

| ID | Verdict | Why |
|---|---|---|
| EN-1 (two disjunctions joined by one AND) | **closed** | New §5 states explicitly: "Two splits under one conjunction are independent," worked through the *exact* compiler-output example EN-1 cited (`and_v(v:andor(pk(A),older(5),...),andor(pk(C),older(50),...))` → four branches, "opening one lowers only that alternative's locks; the other conjunct's lock still applies"). Hand-applied below; matches. |
| EN-2 (`thresh` opacity re: nested disjunctions) | **closed** | New §5: "It does not enter `thresh` or any multi fragment: a `thresh` and everything inside it is opaque, and its locks belong to whatever branch contains the `thresh`" — resolves EN-2's exact ambiguity ("opaque all the way down" was chosen, matching the report's own recommended fix). Hand-applied below against EN-2's own `thresh(2,n:andor(...),...)` example: 0 locked branches, confirmed unambiguous. |
| EN-3 (>16 lock-bearing branches) | **closed** | §4 gained "More than 16 lock-bearing branches (§5). *(default)*" — an outright admission-time refusal, exactly one of the two fixes EN-3 proposed. |
| EN-4 ("md1's canonical tree order" names nothing real) | **closed** | §5 now says "Order is pre-order, left to right, over the tree exactly as md1 encodes and decodes it (`Body::Children` and tap-leaf order). md1 never reorders children; its only canonicalisation renumbers `@N` placeholders, which does not affect this order." This is the exact fix EN-4 asked for, and it is factually correct for the path `mr` actually uses (verified below) — but see EP2-1: for `tr()` with more than 2 leaves, "tap-leaf order" is not itself defined by anything in the walk rule, and the rule never says a `Tag::TapTree` node must be descended into. |
| PF-1 (`--exhaustive` vs. Core's 32 MiB RPC body cap) | **closed** | §7 `export` now states the cap explicitly with the same citations PF-1 used (`MAX_SIZE`, `src/serialize.h`, `src/httpserver.cpp`) and requires batching, "each batch is a full pass over the UTXO set" — re-spot-checked both citations against the current checkout (`serialize.h:32` `MAX_SIZE = 0x02000000`; `httpserver.cpp:471` `evhttp_set_max_body_size(http, MAX_SIZE)`), unchanged, both hold. |

No prior ID is open.

## 2. Is the walk now total and unambiguous over every `Tag` variant?

**No — one gap, around `Tag::TapTree`, described in EP2-1.** Every other tag
is covered without ambiguity. Full per-tag table (36 tags, `tag.rs` primary
codes `0x00..=0x23`, matching its own "36 operators" count):

| Tag | Wire role | How the §5 walk treats it |
|---|---|---|
| `Wpkh`, `Pkh` | bare key descriptor, `Body::KeyArg` | Terminal, no children, no lock. Can only be the whole descriptor — never inside a branch walk. |
| `Wsh`, `Sh` | descriptor wrapper, one `Body::Children` child | Not named in the wrapper list (`a:,s:,c:,d:,v:,j:,n:`), but "script root" is implicitly *inside* `wsh(...)`/`sh(...)` — the only sane reading, not itself an ambiguity. |
| `Tr` | `Body::Tr{internal_key, tree: Option<Box<Node>>}` | Handled by the tr()-specific sentence, not the generic split/conjunction/wrapper lists. `internal_key` never carries a lock. |
| `TapTree` | **binary** combinator, `Body::Children([left,right])`, built by `taptree_to_node` "combining adjacent equal-depth siblings" — i.e. nested for >2 leaves | **Not listed anywhere** as a split, a conjunction, or a wrapper. See EP2-1. |
| `Multi`,`SortedMulti`,`MultiA`,`SortedMultiA` | `Body::MultiKeys`, no children | No lock is representable inside a multi fragment; opaque trivially (matches "does not enter... any multi fragment"). |
| `PkK`,`PkH` | leaf, `Body::KeyArg` | Terminal, no lock. |
| `Check`(`c:`),`Verify`(`v:`),`Swap`(`s:`),`Alt`(`a:`),`DupIf`(`d:`),`NonZero`(`j:`),`ZeroNotEqual`(`n:`) | single-child wrappers | All 7 BIP-379 wrapper letters are exactly the "single-child wrappers" list — descended through transparently. Complete, no omission. |
| `AndV`,`AndB` | 2-child conjunctions | Named explicitly ("conjunctions... `and_v`, `and_b`... "); walk descends into both children. |
| `AndOr` | `Body::Children([X,Y,Z])`, confirmed in that order (`descriptor_route.rs`/`to_miniscript.rs`) | Split: alternatives are the `(X,Y)` pair (itself walked as a conjunction) and `Z`, in that pre-order. |
| `OrB`,`OrC`,`OrD`,`OrI` | 2-child disjunctions | Named splits; 2 alternatives = the 2 children. `OrI` covers `l:X`≡`or_i(0,X)` and `u:X`≡`or_i(X,0)` — the `False`-literal alternative always has no lock and is correctly excluded by "index only branches with a lock." |
| `Thresh` | `Body::Variable{k,children}` | Explicitly opaque, "not split," locks inside belong to whatever branch (or nothing, if `Thresh` is the unreached root) contains it. |
| `After`,`Older` | `Body::Timelock(u32)` leaf | The only lock-bearing tags; leaves, no children. |
| `Sha256`,`Hash160`,`Hash256`,`Ripemd160`,`RawPkH` | hash/leaf literals | No lock, no children, dead ends for the walk. |
| `False`,`True` | `Body::Empty` | The literal `0`/`1` that make `or_i(0,X)`/`and_v(X,1)` stand in for `l:`/`u:`/`t:`. No lock. |

**And_n note (folded into the Minor below, not a table row):** `and_n(X,Y)` is
not a `Terminal`/`Tag` variant at all — `to_miniscript.rs`/`descriptor_route.rs`
have no `AndN` arm; rust-miniscript itself only produces `Terminal::AndOr(X,Y,
Terminal::False)`. §5 lists `and_n` as one of the "conjunctions" the walk
descends through, alongside real tags `and_v`/`and_b` — but there is no wire
tag by that name to descend through. See EP2-2.

### Hand-applied cases

1. **Two-`andor` example already in §5** (`and_v(v:andor(pk(A),older(5),...),
   andor(pk(C),older(50),...))`): 4 branches, pre-order — `[pk(A)∧older(5)]`,
   `[and_v(v:pk(B),older(10))]`, `[pk(C)∧older(50)]`,
   `[and_v(v:pk(D),older(90))]`. Matches the spec's own worked answer exactly.
   No divergence possible.

2. **`thresh(2,n:andor(pk(C),older(50),j:and_v(v:pk(D),older(90))),s:pk(B),
   s:pk(A))`** (EN-2's own example, as the whole root): `Thresh` is the root
   and is opaque, and "If the script root is not reached by any split (e.g. a
   bare `thresh`), there are no locked branches." **0 locked branches** — the
   two `older()` inside the nested `andor` are reachable only via slot 15 (all
   open) or their slot-0 template values. Unambiguous.

3. **`or_i(0,X)`** (the `l:` wrapper): `OrI` split, alternatives `[False, X]`.
   `False` has no lock (excluded by "index only branches with a lock");
   `X` is indexed as the sole locked branch if it has no further reachable
   split. Clean — this is exactly how the spec's own preamble says `l:`/`u:`
   are meant to be read off the wire (`or_i(0,X)`/`or_i(X,0)`), and the rule
   handles it with no extra casework needed.

4. **`and_v(v:older(n), or_d(...))`**: this is the spec's own cited example —
   `older(n)` is "a lock... beside an inner split," belongs to no branch
   (open only at slot 15); `or_d`'s two children are the branches (assuming
   no further nested split in either). Unambiguous, verbatim match.

5. **Multi-leaf `tr()` where a leaf is itself an `or_d`** — e.g. 3 leaves
   `L1, L2, L3=or_d(pk(A),and_v(v:pk(B),older(100)))`, wire-encoded (per
   `taptree_to_node`) as nested binary `TapTree` nodes, e.g.
   `TapTree(TapTree(L1,L2), L3)`. **This is EP2-1 — see below.** Two readings
   genuinely diverge: "at each leaf" (flatten past `TapTree` nesting first,
   then walk each leaf) gives 4 branches (`L1`, `L2`, `pk(A)`,
   `and_v(v:pk(B),older(100))`); a reader following only the enumerated
   split/conjunction/wrapper tag lists — which never mention `TapTree` — has
   no stated rule for descending into the *nested* `TapTree(L1,L2)` node, and
   could treat it as a single opaque branch merging `L1` and `L2` (2 branches
   total at the top, one of which silently absorbs two leaves' worth of
   locks). Different branch counts → different `slot 16+k` → different
   derived scripts for the same `(mr1, e, s)`.

6. **`andor` whose `Y` (not `Z`) contains a disjunction** — e.g.
   `andor(pk(C), or_d(pk(D),and_v(v:pk(E),older(30))), pk(F))`: the `(X,Y)`
   pair is explicitly a conjunction (stated rule), so the walk descends into
   it exactly as the `and_v(v:older,or_d)` precedent: `X=pk(C)` has no lock
   and is not itself an alternative of anything reached, `Y`'s `or_d` is the
   reachable split, giving branches `pk(D)` and `and_v(v:pk(E),older(30))`
   (pre-order, since `(X,Y)` precedes `Z` in `Body::Children` order); `Z=pk(F)`
   is the second top-level alternative (no lock, unindexed). This generalises
   cleanly from the stated rules with no new casework — **not a finding**,
   though the §5 test-vector list (which does name "a `thresh` with a
   disjunction inside it," `l:`/`u:` wrappers and "a multi-leaf `tr()`")
   could usefully also name this shape; that's a documentation nicety, not
   a gap in the rule itself.

## New findings

### EP2-1 (Critical) — `Tag::TapTree`'s binary nesting is outside every list the walk names

**What's wrong.** §5's operative rule enumerates exactly three categories of
node the walk treats specially: splits (`or_b`, `or_c`, `or_d`, `or_i`,
`andor`), conjunctions (`and_v`, `and_b`, `and_n`, the `(X,Y)` pair of an
`andor`), and single-child wrappers (`a:`,`s:`,`c:`,`d:`,`v:`,`j:`,`n:`).
`Tag::TapTree` is in none of them. The only place a `tr()` tree is addressed
is the separate sentence "In `tr()`, every tap-tree leaf is one alternative
of a single split at the tree's top" — which is not how `md-codec` actually
represents a tap tree on the wire. `descriptor_route.rs::taptree_to_node`
builds `Tag::TapTree` as a strictly **binary** combinator
(`Body::Children([left, right])`), nesting it recursively whenever a tap
tree has more than 2 leaves ("combining adjacent equal-depth siblings" from
`TapTree::leaves()`'s depth-first list) — there is no wire representation of
"one split with N alternatives" for N>2; it is N−1 nested `Tag::TapTree`
nodes.

**Why it's Critical, not editorial.** A reader who takes the codified
split/conjunction/wrapper lists literally — which is the only place the spec
gives a *mechanical* rule, as opposed to prose — has no instruction to
descend into a `Tag::TapTree` node at all. Since `thresh` is the only tag
the rule calls out as deliberately opaque, and `TapTree` isn't mentioned
either way, a literal implementation could just as easily treat an inner
`TapTree(L1,L2)` node the way it treats an inner `thresh`: as a subtree with
"no split the walk would reach," folding two leaves' worth of locks into a
single branch. A second implementation that instead honors "at each leaf"
literally — flattening the tap tree to its leaf list before running the
split walk on each leaf independently — gets a different branch count and a
different lock assignment for the identical template. That is exactly the
Critical bar this review uses: two conforming readings derive different
`slot 16+k → locked branch` maps, hence different scripts for the same
`(mr1 card, e, s)`. This gap is only reachable at 3+ leaves (a 2-leaf `tr()`
has exactly one `TapTree` node whose 2 children already are the leaves, so
both readings coincide there) — but §5's own required-test-vector list
explicitly promises "a multi-leaf `tr()`" vector, i.e. the fold anticipates
exactly this shape without yet giving the rule that would make one answer
inescapable.

**Fix.** Add `Tag::TapTree` explicitly to the walk: state that a `TapTree`
node is descended into unconditionally (its two children are recursively
flattened to the leaf list, in `Body::Children` pre-order, matching
`taptree_to_node`'s own left/right nesting), and that this flattening happens
*before*, and independently of, the split/conjunction/wrapper walk that then
runs starting at each leaf. That single sentence closes the gap for any
leaf count.

### EP2-2 (Minor) — `and_n` is listed as a conjunction tag that doesn't exist on the wire

§5's conjunction list is "`and_v`, `and_b`, `and_n`, and the `(X, Y)` pair of
an `andor`." `and_n` has no `Tag` variant and no `Terminal::AndN` in
rust-miniscript at the pin this repo uses — `and_n(X,Y)` only ever reaches
`md-codec` as `Terminal::AndOr(X, Y, Terminal::False)`, i.e. `Tag::AndOr`
with a `False` third child, which is already a **split** under §5's own
first bullet, not a conjunction. In practice this causes no divergence (an
`andor(X,Y,False)` walked as an ordinary split gives the same branches a
"transparent and_n" reading would, since the `False` alternative always has
no lock and drops out) — it's a naming error, not a live ambiguity, but it
could send an implementer looking for a wire tag that isn't there. **Fix:**
drop `and_n` from the conjunction list, or replace it with "`andor(X,Y,0)`
(the wire form of `and_n`), whose `False` alternative is always unindexed."

## Not re-flagged / re-confirmed correct

- "md1 never reorders children" (EN-4's replacement text): re-confirmed true
  for the path a template actually takes — `descriptor_route.rs`'s
  `descriptor_from_text` (`MsDescriptor::from_str`, a straight parse, no
  cost-based compiler) and `terminal_to_node`/`wrap2` (children written in
  the exact order the `Terminal` AST holds them). `md-codec` does have a
  separate cost-based lowering (`compose/mod.rs`) whose own doc comment notes
  rust-miniscript's *compiler* — a different code path — "reordered" taproot
  leaves by cost; that compiler is explicitly not what builds an `mr1`
  template (the compose module is `mnemonic-engrave`'s wallet-policy
  composer, a different plan), so the spec's claim holds for `mr`'s actual
  encode path. Worth a one-line guard in a future fold ("as long as `mr
  create` parses template text directly and never routes it through the
  cost-based compiler") but not a defect today — recorded here, not filed as
  a new finding since nothing in the current fold text is wrong.
- PF-1's two citations (`serialize.h:32`, `httpserver.cpp:471`) re-verified
  byte-for-byte against the current `/scratch/code/bitcoin` checkout;
  unchanged.

## Scratch harness

None created — every question above resolved by reading `tag.rs`, `tree.rs`,
`descriptor_route.rs`, `to_miniscript.rs` and `compose/mod.rs` against the
spec's own text; no scratch crate under `scripts/rr-scratch/` was needed or
left behind.
