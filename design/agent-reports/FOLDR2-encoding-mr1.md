# FOLDR2-encoding-mr1 — scoped re-review of the round-2 fold (encoding/protocol lens)

Target: commit `bbc1bcf` ("Fold round-2 reviews into the mr1 spec"), answering
`design/agent-reports/ENCODING-mr1-r2.md` and `PROTOCOL-mr1-r2.md`. Scope per
brief: (1) does the fold close EN2-1/EN2-2/EN2-3/PF2-1, (2) did the fold add
an ambiguity or wrong fact. No fresh audit elsewhere; other r2 lenses
(FUNDS-, RECOVERY-, JOURNEY-) and the parallel seating re-reviews are out of
scope here.

**NC / NI / NM / NN: 1 / 0 / 0 / 0**

## 1. Verdict table

| ID | Verdict | Evidence |
|---|---|---|
| EN2-1 | **Closed** | §5 epoch-axis paragraph now states explicitly: "A set's **last valid epoch** is the smallest of each present kind's own last valid epoch... `create` and `upgrade` say so explicitly for such a template." Matches EN2-1's suggested fix near-verbatim; resolves the "global-min vs. per-kind" reading ambiguity the finding identified. |
| EN2-2 | **Closed** | §3's frozen-per-version list now adds: "So is everything that decides which key fills which slot: the §4 seating rule (the *satisfies* test, its three steps, the 33-byte sort key, stored `@i` numbering) and the chain convention (`c` receive, `c + 1` change)." This is exactly the fix EN2-2 requested. |
| EN2-3 | **Closed** | §4 is split into D (decode, frozen)/P (policy) rules, and §3 adds: "So are the **decode rules** of §4 and the header-flag check: a decoder never refuses a card that any release of the same version could issue." This takes fix-option (a) (freeze the admission predicates and the flag-consistency check as a class), which EN2-3 offered as acceptable. |
| PF2-1 | **Closed** | The floor-delta bullet now states the anchor: "with epoch 0's deadline at height 952,560," and recomputing the exhaustive-scan clause with that anchor reproduces 30,460 exactly (verified: `(499,999,999 − 952,560) // 16,384 + 1 = 30,460`, matching the fold commit's own stated gate math). The 37-epoch/2,368-descriptor clause is anchor-invariant (a pure function of Δ and the horizon, since the anchor cancels out of the relative-horizon calc) and still checks out at 37/2,368 independent of which H is used. |

No prior ID from either source report is left open.

## 2. New ambiguity / wrong-fact check

**D/P labels vs. "a decoder never refuses a card any release of the same
version could issue":** checked all D- and P-marked §4 bullets against
this invariant. Consistent: every P-marked rule (delta floor, placeholder
first-appearance-order, seating-unambiguity, one-card-per-key-set) binds
only `create`/`upgrade`, never `decode` — so a card that an older release's
laxer policy let through still decodes under a later release with a
stricter policy, satisfying the invariant. The placeholder-order rule (P)
is in particular *not* a decode-checkable predicate at all: md-codec's
encoder always canonicalizes before the bytes ever reach the wire, so any
already-encoded card's stored numbering is canonical by construction,
regardless of what policy admitted it — `decode` has no way to observe "was
this typed out of order," which is why P (not D) is the correct label here.
No inconsistency found.

**"First-appearance order" vs. `canonicalize_placeholder_indices`:** read
`md-codec/src/canonicalize.rs::walk_collect_first` — it is a full pre-order
document traversal that *descends into* `Body::Variable` (the `thresh`/multi
family), unlike §5's locked-branch walk, which explicitly treats `thresh`
as opaque and does not descend into it. The two "first appearance" notions
(placeholder canonicalization vs. branch/lock indexing) are genuinely
different traversals over the same tree. This is not flagged as a new
finding: `mr` "reuses md-codec" (§7), so `create`'s own out-of-order check is
expected to call the real `canonicalize_placeholder_indices` rather than
reimplement it, and any Go port's md-codec equivalent must already replicate
that function bit-for-bit for basic wire interop (a requirement that
predates and is independent of this mr-spec rule, and was already the
ENCODING rounds' top-level question). So the traversal is pinned by
md-codec's own spec, not left to mr's spec to redefine — no new ambiguity
from this fold.

**Factual claims added in this fold, checked against source:**
- "md's template id for a keyless card, its `WalletPolicyId` for a keyed
  one" (§2 mk1 binding) — confirmed against `md-codec/src/identity.rs`:
  `WalletDescriptorTemplateId`/`compute_wallet_descriptor_template_id`
  (hashes only tree/use-site-path content, no key material — the "keyless"
  id) and `WalletPolicyId`/`compute_wallet_policy_id` (includes per-`@N`
  presence/fingerprint/xpub bytes — the "keyed" id) both exist exactly as
  described and both canonicalize placeholders first. Correct.
- "180 days of blocks (28,800 at 9 minutes...)" (§6 horizon guardrail) —
  arithmetic check: 180 × 24 × 60 / 9 = 28,800. Correct.
- 952,560-anchor exhaustive-scan recomputation — verified above under PF2-1.
  Correct.
- `mk encode --from-md1` / `--policy-id-stub` flag forms (§2) and Core's
  multipath-descriptor support cutoff (§7 `member --as descriptor`) are not
  checkable against this brief's given sources (no `mk` crate is present in
  `descriptor-mnemonic`; Core's multipath-flag history was not re-derived
  from Core source this pass) — flagging as unverified-by-this-pass rather
  than wrong; nothing in the ENCODING/PROTOCOL r2 reports' own scope
  depended on them either.

### FR2E-1 (Critical) — the §5 epoch-axis formula and the new "last valid epoch = min over kinds" rule, the exact subject of EN2-1's fix, were not added to §3's frozen-per-version list

§3's frozen-per-version enumeration lists, by name, the §5 subsections it
pins: "the stride of 32, the branch formula, the slot table, the minimums,
the ladder and the locked-branch algorithm (§5)" — each of these names a
distinct §5 subsection heading (Branch; the ladder table; Minimum of each
kind; Locked branches). The fold correctly added the §4 seating rule and the
chain convention to this list in response to EN2-2, using exactly the same
reasoning EN2-2 supplied: "everything that decides which key fills which
slot" must be frozen, because a different rule value at the same declared
version would derive a different script for an identical (card, e, s).

The same reasoning applies verbatim to §5's **Epoch axis** subsection — the
`H + e·delta_blocks` / `T + e·delta_seconds` formula, the 500,000,000 /
2³¹−1 structural caps, and the fold's own new sentence answering EN2-1
("a set's last valid epoch is the smallest of each present kind's own last
valid epoch"). This is not a documentation nicety:

1. **It decides a member's script**, in exactly EN2-2's sense: the literal
   timelock value embedded in every absolute-lock branch of member (e, s)
   is computed by this formula. If a future release changed the epoch-axis
   formula, the caps, or the min-over-kinds rule — nothing in §3 forbids
   this without a version bump, since none of these terms is named there —
   two tool builds at the identical declared `mr` version could derive
   different scripts for the identical card and (e, s). That is precisely
   the Critical bar EN2-2 itself used, for the same class of gap.
2. **It decides a decode verdict's own output**: `mr decode <mr1>` is
   specified (§7) to print "the last valid epoch" directly. Since decode
   takes no keys or slot arguments, this printed value depends *only* on
   the epoch-axis formula and the (now-fixed) min-over-kinds rule — so two
   decoders at the same declared version could print different "last valid
   epoch" values for the same card, an observable interop failure distinct
   from (1).
3. **The omission is freshly relevant because of this very fold**: EN2-1
   forced the exact rule that is missing from §3 to be stated normatively
   in §5 for the first time. The fold added the rule to §5 but not to §3's
   enumeration, in contrast to EN2-2/EN2-3, where the corresponding §3
   additions were made in the same commit. This looks like an oversight of
   scope rather than a deliberate choice — nothing in the fold text argues
   the epoch-axis formula is meant to be freely revisable across a fixed
   version the way, say, the release-anchor height explicitly is (§7 states
   outright that the anchor "is not frozen per version"; no equivalent
   statement exists for the epoch axis).

**Fix:** add "the epoch-axis formula (height/time `after()` mapping, the
500,000,000 / 2³¹−1 caps, and the last-valid-epoch-is-the-minimum-over-kinds
rule)" to §3's frozen-per-version list, alongside the branch formula, slot
table, minimums, ladder and locked-branch algorithm it already names.
