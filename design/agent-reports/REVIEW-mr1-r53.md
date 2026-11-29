# REVIEW mr1 r53: erratum E43 fold (uncommitted diff against HEAD)

Scope: `git diff HEAD -- design/SPEC_refugium_mr1.md`. This covers the new status entry
"Build errata E43 fold" (L2120–2140) and the edited §5c empty-list-form paragraph
(L4862–4873). Reviewer: adversarial subagent, 2026-09-29. Nothing was committed.

## Verdict

**The E43 claim holds.** No admitted template has two paths that the hot seat alone
signs. I found no counterexample, either by hand or with an exhaustive-satisfaction fuzzer
over about 2.3 M generated shapes (details below). The edit to §5c is coherent, and no
other normative text still depends on choosing among several hot-only paths.

The proof sketch justifies the thresh case with the wrong rule, and the new §5c sentence
repeats that gap. Non-malleability does not exclude a second hot-only path. The
requires-a-signature rule (rust-miniscript `SiglessBranch`) does. Some shapes are
non-malleable and still have two or three hot-only satisfactions. sanity_check refuses
them only for `SiglessBranch`. I give corrected wording below.

Findings: Critical 0, Important 1, Minor 2, Nit 3.

## Method and evidence

- **Authoritative rules.** I read rust-miniscript ff4732e
  `src/miniscript/types/malleability.rs` (the same checkout the scratch crate uses) and
  `analyzable.rs::sanity_check`.
  - `sanity_check` checks, in this order: `requires_sig()` (= `mall.safe`,
    SiglessBranch), `is_non_malleable()`, resource limits, repeated keys, mixed
    timelocks.
  - `or_b`/`or_c`/`or_d`/`or_i` non-malleable: requires `left.safe || right.safe`.
    `or_b` also needs both dissats Unique, and `or_c`/`or_d` need the left one Unique.
  - `or_*` safe: `left.safe && right.safe`.
  - `andor` non-malleable: `a.safe || b.safe || c.safe` and a.dissat Unique. `andor`
    safe: `(a.safe || b.safe) && c.safe`.
  - `thresh` non-malleable: `all nm && safe_count >= n - k && all dissat Unique`. So at
    most **k** arguments can be satisfied without a signature. `thresh` safe:
    `safe_count > n - k`, so at most **k − 1** such arguments.
- **Harness.** New bin
  `/tmp/claude-0/-home-claude/848c127d-3868-5b37-b43b-e5b00c901318/scratchpad/r26chk/src/bin/e43.rs`,
  built `--offline`, target kept inside that directory. It computes every script-valid
  satisfaction and dissatisfaction of a parsed miniscript as (key set, lock set), counting
  non-canonical ones too: `or_b` with both sides satisfied, and `thresh` dissatisfactions
  that carry signatures. It then counts satisfactions whose key set is exactly {H}.
  - Case files: `e43_cases.txt` and `e43_cases2.txt` in the same directory.
  - Fuzzer: `e43 fuzz <iters> <seed> <maxdepth>`. It generates random shapes from all
    fragment types, `B`/`W` wrappers, `multi`, height and time `older`/`after`, and up to 12
    distinct keys, one of them H. It keeps those that pass the sane parse plus
    `sanity_check` in the Segwitv0 and Tap contexts.
- **Fuzz results.** Two runs, 24 processes each, depth ≤ 4 and depth ≤ 6.
  - Depth ≤ 6: 2,267,811 shapes generated; 844,270 sane wsh parses and 616,240 sane tap
    parses.
  - **14,664 distinct sane shapes had a hot-only satisfaction**: 3,579 contain `andor`,
    660 `or_b`, 66 a `thresh` with two or more locks on the hot path, and 5,209 are in the
    tap context.
  - **None had a second hot-only satisfaction**, minimal or not. None had a signature-free
    satisfaction, which is a self-check of the enumerator against SiglessBranch.
- **Tap trees.** rust-miniscript's `tr` sanity-checks each leaf on its own. A leaf without
  H needs some other key (case t02 `older(200)` is refused SiglessBranch), so it cannot
  give a hot-only path. H in two leaves is admitted by rust-miniscript but refused by the
  E32 lexer before any parse (§4 D rule, L3552; L7543–7560). The hot seat cannot be the
  internal key (hot-seat rule 1, L5625), and a hot internal key could not also sit in a leaf
  anyway. So `tr(@0,{…,…})` gives at most one hot-only path.
- **Dissatisfied other keys.** Where other keys are dissatisfied (`thresh` arguments, `or_b`
  or `or_d` left sides, `andor` X), each dissatisfaction without a signature is unique:
  every such child must be `Dissat::Unique` under the non-malleability rules, and the
  fuzzer's non-canonical dissatisfactions never produced a second {H} set.
- **Why the claim holds.** A second hot-only path must also go through H's single leaf,
  which cannot repeat (E32). So at every split above H it takes H's side. It can differ only
  in (a) the parts beside the hot path that need no signature, or (b) which other arguments a
  `thresh` above H takes.
  - (a) Non-malleability makes every fragment's no-signature satisfaction unique, by
    induction on the rules above.
  - (b) Every node the hot path satisfies must itself require a signature. Otherwise,
    swapping in its no-signature satisfaction gives the whole script a signature-free
    spend, which SiglessBranch refuses. So a `thresh(k)` there has at most k − 1 arguments
    satisfiable without a signature, and the hot path must take all of them.
  - The same argument rules out the non-minimal `or_b`-both-sides variant.

## Findings

### Important

**I-1. The proof sketch cites non-malleability where the requires-a-signature rule
decides (E43 entry, L2128–2131).** The sketch says: "sane miniscript makes each `or_*` and
`andor` non-malleable, which needs a child that requires a signature, and `thresh(k)` with
more than one keyless way to reach k is likewise malleable, so the rest of the fragment has
at most one keyless satisfaction".

That thresh sentence is accurate as a fact. rust-miniscript's `threshold` needs
`safe_count >= n - k`, so it allows at most k arguments satisfiable without a signature,
which means at most one keyless way to reach k. But it is not the property the hot path
needs. The hot path reaches k with H's argument plus **k − 1** arguments that need no
signature, and non-malleability allows **k** such arguments, which gives k different choices.

Evidence: these shapes are **non-malleable** (`nm=true`) and have several hot-only
satisfactions. sanity_check refuses each one only for SiglessBranch (the sane parse
reports "All spend paths must require a signature"):

- `thresh(2,pk(H),sln:older(100),sln:older(200))`: hot-only {H,100} and {H,200} (c02; also
  refused in Tap, t04).
- `thresh(3,pk(H),s:pk(X),sln:older(100),sln:older(200),sln:older(300))`: three hot-only
  pairs (c16).
- `or_b(pk(H),aln:older(100))`: {H} and {H,100}, the non-minimal both-sides satisfaction
  (b01).

The `or_*` clause has the same gap. `or_d(pk(H),older(10))` is non-malleable, because H's
own child supplies the required signature, so non-malleability does not constrain the
alternative beside H. What does is that the alternative lacks H, since the placeholder does
not repeat. The sketch reaches that point only in its last clause. The conclusion is right,
but a port author who checks the sketch as written will find c02 as an apparent
counterexample to the argument.

Suggested replacement for the sentence from "Checked:" to "either" (keep the rest):

> Checked: a path the hot seat alone signs is a satisfaction whose only signature is the
> hot key's, so every other part of it is met without a signature. The hot placeholder is
> not repeated (E32 "Refuse"), so a second such path would have to pass through the same
> key leaf and take the hot key's side at every disjunction above it, and could differ only
> in the parts met without a signature. Sane miniscript leaves no freedom there.
> Non-malleability gives every fragment at most one satisfaction without a signature (each
> `or_*` and `andor` needs a child that requires a signature; a `thresh(k)` admits at most
> k arguments satisfiable without one; each dissatisfaction without a signature is
> unique). The requires-a-signature check (SiglessBranch) makes every node the path
> satisfies need a signature, since otherwise swapping in its keyless satisfaction would
> spend with none. So a `thresh(k)` on the way to the hot key has at most k − 1 arguments
> satisfiable without a signature, and the path must take them all. (Non-malleability
> alone would allow k: `thresh(2,pk(H),sln:older(100),sln:older(200))` is non-malleable,
> has two such paths, and sanity_check refuses it only as sigless.) For a card with
> `--hot`, the hot-seat test (rules 2–4, §5c) already puts no `thresh` above the hot key
> and no key beside it. Hash fragments are refused at create and upgrade, so every other
> part is a lock.

### Minor

**M-1. The new §5c sentence has the same gap (L4865–4868).** It reads: "sane miniscript
refuses every disjunction and threshold that could be met in two ways without a signature,
the hot placeholder does not repeat (E32) and hash fragments are refused". c02 is a
threshold that can be met in only **one** way without a signature ({100, 200}), and it still
has two hot-only paths.

For the only case where the empty-list form is printed (a card with `--hot`, so the hot seat
has passed the hot-seat test; L4893–4896 route the library-only case to the no-`--hot`
forms), a simpler reason is already in the spec. §6 L7163–7166 uses it: "the hot seat
occurs once (E32) in a key-only unit (hot-seat rules 3 and 4)". The §5a walk does not enter
`thresh` (L4243–4245), so no `thresh` lies above the hot key, and rule 4 forbids keys in
enclosing conjunctions.

Suggested text:

> An admitted card has at most one such path (E43): the hot seat passes the hot-seat test,
> so its key occurs once (E32), alone in a branch of conjunctions and locks under splits
> and conjunctions only (rules 2–4). A second such path would pass through the same key
> leaf and differ only in parts met without a signature, which sane miniscript makes unique
> (non-malleable, and no spend without a signature). So no choice among paths arises.

**M-2. "a sane template holding both lock kinds" is wrong (E43, L2135).** The example
`thresh(3,pk(H),s:pk(X),s:pk(Y),sln:older(100),sln:older(200))` holds two `older` locks,
both relative height locks, not an absolute and a relative lock. The example itself checks
out: it is sane, `s=true nm=true`, and has exactly one hot-only path, {H, older(100),
older(200)} (c01). Suggested wording: "a sane template whose threshold holds two locks".
A further vector that exercises the k − 1 bound is c17, which is sane with exactly one
hot-only path: `thresh(4,pk(H),s:pk(X),s:pk(Y),sln:older(100),sln:older(200),sln:older(300))`.

### Nit

**N-1. The hash-fragment clause does not bear on uniqueness (E43 L2132–2133; §5c
L4867).** Under sanity rules a hash fragment types like a lock: not safe, and it
dissatisfies uniquely. So the uniqueness argument would go through with hashes admitted.
What the refusal buys is that "every other part is met by timelocks alone" (with a hash
present, the other part would be a preimage). "…so the hot key cannot open a second path
either" ties the hash refusal to a second path. Rephrase as in I-1's last sentence.

**N-2. Scope: "admitted template" versus the member.** The path is read at slot 0 of the
first receivable epoch, in the member after rows. The claim carries over because every
member passes `sanity_check` (§5c L5737, r52 N-4) and rows neither repeat placeholders nor
add alternatives. "An admitted card's member" (or a half-clause saying so) would be
exact.

**N-3. Leftover record phrasing.** The E35 fold record at L1849–1850 still says "…the
opening being the path the hot seat alone signs at slot 0 …, the earliest at 660 s". E43's
closing sentence names only "the r50 M-2 note in the E35–E37 fold above" (L1916) as staying
a record. Suggest "the E35 record's 'the earliest at 660 s' and the r50 M-2 note in the
E35–E37 fold above stay as records". Separately, once this review is folded, the heading
could read "Build errata E43 fold, reviewed at r53", matching the E35–E37 heading
(L1835).

## Task 3: coherence and residual references

- The edited §5c paragraph reads coherently. The E35 opening sentence stays, then the new
  at-most-one sentence, then the 9-minutes and 660 s sentence. The last one still says
  that openness at slot 0 is decided at 660 s (the rerun and the hot-path warning, r51
  N-4), keeps `m10a_kitnote_hot_empty_list_form`'s inputs, and keeps the r50 M-2 marker.
  The removed "a port does not re-pick the path at 540 s" is moot once there is one path.
  The "from <date>" paragraph that follows refers only to "the hot path" and "the branch"
  in the singular, which is consistent.
- I grepped for "several", "earliest", "path choice", "re-pick", "chosen path", "two
  paths", "which path", "choice stays", "the hot path's opening", and "hot branch's".
  - Only the historical records mention a choice among hot-only paths: L1849–1850 (E35
    record, see N-3) and L1916 (r50 M-2 record, which E43 keeps deliberately).
  - §6 L7163–7166 (hot-path warning) already assumes a single hot path and is consistent
    with E43.
  - L6497/L6502/L6867 ("which of two paths", "the earliest-opening path") belong to the
    reorder and lock-up tests over **different key sets**, not to hot-only paths. They are
    unaffected.
  - L9049/L9084 "chosen path" concern spend-time path selection and are unaffected.
