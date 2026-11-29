# ENCODING-mr1-r1 — encoding/determinism review

Target: `design/SPEC_refugium_mr1.md` at `454cfb1`. Lens: would two independent
implementations (Rust now, a Go port later) produce byte-identical `mr1` cards
and identical members (e, s) — same locked-branch index for slots 16–31 — from
the same inputs, and decode each other's cards?

Method: read `design/agent-reports/FACTCHECK-mr1.md` and md-codec source
(`tree.rs`, `canonicalize.rs`, `varint.rs`, `tag.rs`) at
`descriptor-mnemonic` path-dependency rev pinned by
`scripts/factcheck/Cargo.toml` (`miniscript` rev `ff4732e`). Built a throwaway
scratch crate (`scripts/encoding-scratch`, deleted after use — its findings
are captured verbatim below) against the same pinned `miniscript` rev to test
whether the §5 split-rule's edge cases are constructible in valid miniscript,
since FACTCHECK explicitly flagged the split rule as having "no implementation
yet" and therefore unmeasured.

Not redone (settled per brief): md1 payload embeds verbatim after a padded
header; 80-symbol cap; varint cap 2²⁹−1; ladder arithmetic; D1–D4 (all folded
correctly into the current spec — verified by reading §3 and §5 against
FACTCHECK's D1–D4 text). Not re-flagged (already open in §9 item 1): header
bit layout, set-id hash construction, chunk header layout.

**NC / NI / NM / NN: 2 / 2 / 0 / 0**

## Findings

### EN-1 (Critical) — §5 split rule has no rule for two disjunctions joined by one AND

§5's split algorithm is stated as: "Split the script at its top-level
disjunctions, recursively from the root: `or_b`, `or_c`, `or_d`, `or_i`, and
`andor(X,Y,Z)` as `[X∧Y, Z]`." The only guidance on how recursion reaches a
disjunction that is not literally the tree's root is one example: in
`and_v(v:older(…), or_d(…))`, the `older` is "above the split" and the `or_d`
is where the split happens — i.e. the algorithm must recurse *through*
`and_v` (a non-disjunction, non-listed tag) to find the disjunction nested in
one of its children, and drop the sibling child from every resulting branch.

That per-example rule breaks down the moment **both** children of an AND
contain a disjunction. Compiling the policy
`and(or(and(pk(A),older(5)),and(pk(B),older(10))), or(and(pk(C),older(50)),and(pk(D),older(90))))`
with rust-miniscript's compiler (pinned rev `ff4732e`, `compiler` feature)
produces, verbatim:

```
and_v(v:andor(pk(A),older(5),and_v(v:pk(B),older(10))),andor(pk(C),older(50),and_v(v:pk(D),older(90))))
```

This is a real, compiler-natural shape (not hand-crafted to be pathological):
an `and_v` whose two children are each an `andor` — one wrapped in `v:`, one
bare — each independently a "top-level disjunction" by §5's own list. The
spec gives no rule for this case. A reader could implement any of:

- **First-found wins**: recurse into the left child only, treat the right
  `andor` (and everything under it, including its two locks) as "above the
  split" like the `and_v(v:older,or_d)` example — 2 locked branches total
  (from the left `andor` only).
- **Independent union**: split each side separately and concatenate — 2 + 2 =
  4 branches, but branch *k*'s lock is only half the AND-conjunction (the
  other conjunct's lock is silently dropped from that branch's "minimum of
  kind" set).
- **Cartesian product**: 2 × 2 = 4 branches, each carrying *both* sides'
  locks jointly opened.

These three readings assign **different counts and different lock sets** to
locked-branch indices, so a card built from this template gets a different
"slot 16 + k → k-th locked branch" mapping depending on which reading an
implementation picked. Since `mr member --epoch E --slot S` for S ≥ 16
derives the actual output script/address from that mapping, two
implementations disagreeing here derive **different scripts for the
identical (mr1 card, e, s)** — exactly the Critical bar (a member or address
one tool produces is not what the other tool would produce or accept).

**Fix:** state the split algorithm as a total recursive function over the
whole grammar, not by example: name every tag it recurses through
transparently (the AND-family `and_v`/`and_b`, and every single-child wrapper
`v:`/`s:`/`c:`/`a:`/`u:`/`j:`/`n:`, since the compiler output above needed
`v:` transparency too), and state explicitly what happens when a recursion
step finds a disjunction on **more than one** branch under the same
connective (pick a resolution — first-found, union, or Cartesian — and say
so), plus what happens to the discarded conjunct's locks in the "first-found"
case (are they merged into every winning branch, like `andor`'s shared `Y`,
or excluded like the `and_v(v:older,or_d)` example implies?).

### EN-2 (Critical) — §5 says "`thresh` is not split" but doesn't say whether disjunctions *nested inside* a thresh child are found

Compiling `thresh(2,pk(A),pk(B),or(and(pk(C),older(50)),and(pk(D),older(90))))`
(a realistic "2-of-3, with one of the three itself gated by an either/or
timelock" wallet policy) produces, verbatim, via the pinned compiler:

```
thresh(2,n:andor(pk(C),older(50),j:and_v(v:pk(D),older(90))),s:pk(B),s:pk(A))
```

The middle child of this `thresh` is `n:andor(...)` — a genuine top-level
disjunction (`andor`), reachable only by recursing past the `thresh` node and
through its `n:` wrapper. §5 says "`thresh` is not split" (correct: a k-of-n
threshold's children can't each be opened independently the way an `or_d`'s
can — with `k` of `n` still required, "opening" one child doesn't create an
open spending path on its own). But the sentence only rules out treating
`thresh` **itself** as a split point; it says nothing about whether the
`andor` **nested inside** one of `thresh`'s children is discovered and
assigned a locked-branch slot, or whether the entire `thresh` subtree
(including everything nested inside it) is opaque to the split walk.

This is not a corner case reachable only via contrived syntax — it is exactly
what rust-miniscript's own compiler emits for the natural policy
"2-of-3 where one signer's branch also carries an either/or timelock," and
FACTCHECK's own card E/F samples are `wsh(andor(...))` shapes from a similar
family. Two implementations that disagree on "does split recurse into thresh
children" will assign this template either 0 or 2 locked-branch slots,
diverging exactly as in EN-1 — same Critical bar (different scripts derived
for the same card + (e, s)).

**Fix:** state explicitly whether "not split" means "opaque all the way down
(no locks inside a `thresh` child are ever assigned to a numbered branch,
they are all only reachable via slot 15)" or "the `thresh` node itself is
never a split point, but the walk still recurses into each child looking for
further disjunctions." Given `thresh`'s children can each independently gate
whether their own signer path matters, "opaque all the way down" is probably
the intended (and safer, unambiguous) reading — but the spec needs to say so.

### EN-3 (Important) — no stated rule for more than 16 lock-bearing branches

§5: "Order branches by md1's canonical tree order; index only branches that
contain at least one lock. At most 16 get a slot; the tool names any that
don't." This states the cap but not the selection rule when a template's
split produces more than 16 lock-bearing branches: are slots 16–31 assigned
to the *first* 16 in tree order (silently dropping the rest, which then have
no way to be `--open-slot`-received individually), or does admission (§4)
refuse such a template outright? §4's refusal list doesn't mention this case.
Silent truncation is inferable from "the tool names any that don't [get a
slot]" (implying overflow is tolerated, just reported), but that phrasing is
about branches with *no* lock, not about a lock-bearing branch that loses out
purely because 16 others came first in tree order — a materially different
situation the spec doesn't address. Two implementations could disagree on
which branches are the "first 16" if their split algorithm also disagrees on
how nested disjunctions are counted (compounds with EN-1/EN-2).

**Fix:** state the selection rule for >16 lock-bearing branches (first-16 in
split order, or refuse at `create`) explicitly in §4 or §5.

### EN-4 (Important) — "md1's canonical tree order" names a concept that doesn't exist in md-codec under that name

§5 locked-branches: "Order branches by md1's canonical tree order... computed
from the md1 bytes alone so an heir's tool rebuilds them identically." I
checked `canonicalize.rs` (1576 lines) for any structural reordering of
disjunction/threshold children — the only canonicalization it performs is
**placeholder-index renumbering** (`canonicalize_placeholder_indices`,
first-occurrence pre-order over `@N` references), which never touches branch
order, and is a completely different invariant from "which child of an `or_d`
comes first." `tree.rs`'s `write_node`/`read_node` never sort or reorder
children either — `Body::Children`/`Body::Tr.tree` preserve exactly the order
passed in, so the wire order of an `or_d`'s two children is simply "whatever
order the encoder was given them in" (document/parse order of the original
template string), not a distinct "canonical" order computed by any pass.

This matters because a Go implementer reading the spec's phrase and finding
`canonicalize.rs` (the only thing in md-codec named "canonical") could
reasonably conclude that pass determines branch order, when it does not —
and could then either miss that branch order is just decode-order (harmless,
since decoding the same bytes gives the same order) or, worse, assume some
sorting behavior is expected at *create* time from a template string and
implement one that Rust's `rust-miniscript`-based encoder doesn't perform.
Decode-time this is a non-issue (both tools read the same `Vec<Node>` order
off the wire); create-time (`mr create`/`mr upgrade`, which Go's port must
also support per §8's "engrave" requirement) it is a live divergence risk
tied directly to EN-1/EN-2's underlying "what order does the split walk visit
branches in" question.

**Fix:** replace "md1's canonical tree order" with what it actually is — the
AST child order as `md-codec::tree::Body::Children`/`Body::Tr` encode/decode
it (i.e. the order the original template's disjunction operands were written
in) — and cross-reference that this is unrelated to
`canonicalize_placeholder_indices`, which only renumbers `@N` key
placeholders.

## Not a finding (checked, ruled out)

`andor(X, Y, Z)`'s split-recursion into `X` (the satisfaction arm) when `X`
is itself a disjunction: tried `andor(or_d(pk(A),and_v(v:pkh(B),older(5))),
older(30), pk(C))` and `andor(or_i(and_v(v:pkh(A),older(5)),
and_v(v:pkh(B),older(15))), older(30), pk(C))` against the pinned
`miniscript`'s sane and insane parsers — both rejected ("requires its left
child be dissatisfiable"). `andor`'s `X` arm's dissatisfiability requirement
appears to rule out `X` itself being a lock-bearing disjunction in practice,
so this case is not included as a finding.

## Scratch harness

`scripts/encoding-scratch` (throwaway, not the committed `scripts/factcheck`
gate) was created to test the above shapes against the pinned `miniscript`
rev with the `compiler` feature enabled, and deleted after its output was
captured verbatim into this report — nothing in it is cited by path since
none of it survives.
