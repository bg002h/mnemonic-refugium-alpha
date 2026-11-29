# REVIEW mr1 r54: scoped re-review of the E43 fold (r53 findings)

Scope: `git diff -- design/SPEC_refugium_mr1.md` (uncommitted). This covers the status
entry "Build errata E43 fold, reviewed at r53" (L2120–2160) and the edited §5c empty-list
paragraph (L4882–4895). Reviewer: adversarial subagent, 2026-09-29. Nothing was
committed.

## Verdict

**The fold is correct and complete.** All six r53 findings are folded. The E43 claim, its
proof sketch and the two example vectors are accurate against rust-miniscript ff4732e.
Nothing in the fold contradicts other spec text.

I found one Minor imprecision in the new §5c paraphrase of the hot-seat rules and three
Nits.

Findings: **Critical 0, Important 0, Minor 1, Nit 3.**

## 1. r53 findings: fold check

| r53 | Folded? | Where / note |
|---|---|---|
| I-1 (non-malleability versus SiglessBranch in the sketch) | Yes, verbatim | L2127–2149. The sentence from "Checked:" through "every other part is a lock" is r53's suggested text. |
| M-1 (§5c sentence had the same gap) | Yes, verbatim | L4884–4889. It also takes N-2's "An admitted card's member". |
| M-2 ("both lock kinds" was wrong) | Yes | L2154–2157. It now reads "Sane templates whose threshold holds several locks" and adds r53's c17 vector as the second example. |
| N-1 (the hash clause does not bear on uniqueness) | Yes | L2147–2148. It now reads "Hash fragments are refused … so every other part is a lock". The "cannot open a second path" link is gone. |
| N-2 (scope: template versus member) | Yes | §5c says "An admitted card's member". E43 adds "The claim is read in the member after rows, which passes `sanity_check` like every member (r52 N-4)". |
| N-3 (leftover record, heading) | Yes | L2159–2160 names both the E35 record's "the earliest at 660 s" (L1850) and the r50 M-2 note. The heading reads "reviewed at r53". The count line "0 Critical / 1 Important / 2 Minor / 3 Nit, all folded" matches r53. |

## 2. Accuracy against rust-miniscript and the spec's own rules

- **Non-malleability clauses.** These are correct per `types/malleability.rs`:
  - `or_*` needs `left.safe || right.safe`, and `andor` needs `a.safe || b.safe || c.safe`, so each "needs a child that requires a signature".
  - `thresh` needs `safe_count >= n − k`, so at most k arguments are unsafe.
  - The dissatisfactions involved must be `Unique`.
- **SiglessBranch clause.** This is correct. Suppose a node on the way to H had a keyless satisfaction. Swapping it in would drop H as well, and the rest of the path is keyless, so the whole script would spend with no signature, which `sanity_check` refuses. So a `thresh(k)` on that way has at most k − 1 arguments satisfiable without a signature. (Its type-level twin is `thresh` safe: `safe_count > n − k`.)
- **Parenthetical counterexample.** I re-ran it, offline, with the r53 harness (`e43 cases < e43_r54.txt`):
  - `thresh(2,pk(H),sln:older(100),sln:older(200))` is `s=false nm=true`, with two H-only sets.
  - It is refused only with "All spend paths must require a signature".
- **Hot-seat rules 2–4 (§5c L5643–5660), actually:**
  - (2) the occurrence lies in a §5a branch, not the root unit;
  - (3) B's leaves are the one key leaf plus only `older`, `after` and `1`, and its inner nodes are conjunctions or single-child wrappers (no other key, hash, `thresh` or multi);
  - (4) no key occurs in any conjunct of a conjunction that encloses B.

  §5a (L4261–4265) says the walk "does not enter `thresh` or any multi fragment". So a branch never lies under a `thresh`. The E43 entry's "the hot-seat test (rules 2–4, §5c) already puts no `thresh` above the hot key and no key beside it" is therefore faithful: rule 2's "branch" imports §5a's opacity, and rules 3 and 4 give "no key beside it".

  The §5c sentence is close but not exact. See M-1.
- **Other supporting claims.**
  - E32 "Refuse" (L1413–1418) is the lexer refusal of a repeated placeholder, as cited.
  - Hash refusal at create and upgrade is §4 L3577–3579, as cited.
  - "about 2.27 million" and "14,664" match r53's depth ≤ 6 run.

## 3. Example vectors (harness re-run, offline)

`r26chk/e43_r54.txt`, both contexts:

| vector | wsh | tap |
|---|---|---|
| `thresh(3,pk(H),s:pk(X),s:pk(Y),sln:older(100),sln:older(200))` | SANE, s=true nm=true, keyless sats 0, H-only = {older(100), older(200)} only (1) | same |
| `thresh(4,pk(H),s:pk(X),s:pk(Y),sln:older(100),sln:older(200),sln:older(300))` | SANE, s=true nm=true, keyless sats 0, H-only = {older(100), older(200), older(300)} only (1) | same |

Each vector has exactly one hot-only path, and that path takes every lock (k − 1 = n_locks). The text "each have exactly one such path, taking every lock" is accurate.

## 4. Coherence with other text

- §5c L4859–4861 says "By hot-seat rules 3 and 4 … the hot key sits alone in a key-only branch", and §6 L7185–7188 says the hot seat "occurs once (E32) in a key-only unit". Both agree with the new sentence.
- A grep for "earliest at 660", "re-pick", "choice stays", "chosen path" and "several" found only the following:
  - the E35 record (L1850) and the E43 entry itself (L2126, L2159), both deliberately kept as records;
  - spend-time "chosen path" (L9071, L9106), which is unrelated.
- The removed "a port does not re-pick the path at 540 s" is moot now that there is only one path. The 660 s open-test sentence and the `m10a_kitnote_hot_empty_list_form` / r50 M-2 marker are kept.
- Nothing new contradicts other text.

## Findings

### Minor

**M-1. The §5c paraphrase of rules 2–4 attributes to them what comes from §5a, omits
wrappers, and does not carry rule 4's content (L4886–4887).** The sentence reads: "alone in
a branch of conjunctions and locks under splits and conjunctions only (rules 2–4)".

- "Alone in a branch of conjunctions and locks" is rule 3, less its wrappers and the constant `1`.
- "Under splits and conjunctions only" is not stated by any of rules 2–4. It follows from rule 2's "branch" together with §5a's walk, which descends only through splits, conjunctions and single-child wrappers and does not enter `thresh`. So wrappers can also lie above B.
- Rule 4 (no key in an enclosing conjunction) is cited but not paraphrased.

The conclusion is unaffected, since uniqueness needs only "no `thresh` above the hot key". But a port author checking "(rules 2–4)" against L5647–5660 will not find the "under … only" claim there.

Suggested text:

> …so its key occurs once (E32), alone with locks in a branch (rules 2 and 3), which
> §5a's walk reaches through splits, conjunctions and wrappers only, never inside a
> `thresh`, with no key in any enclosing conjunction (rule 4).

### Nit

**N-1. "every other part is a lock" is loose for dissatisfied parts (E43, L2148).** A
hot-only path can dissatisfy parts that hold keys. For example, in
`or_d(pk(@1),and_v(v:pk(@0),older(144)))` the path through `@0` dissatisfies `pk(@1)`
with an empty push. That part is "met without a signature", but it is not a lock. The
preceding "(each dissatisfaction without a signature is unique)" covers it logically.

Suggested text:

> …so every other part the path satisfies is a lock, and every part it dissatisfies is
> dissatisfied without a signature, uniquely.

**N-2. The two `thresh` vectors are not `--hot` cards (E43, L2154–2157).** Both are bare
`thresh` templates. The hot seat lies inside a `thresh`, in the root unit, so it fails
hot-seat rules 2 and 3, and the empty-list form is never printed for them. They illustrate
the general sane-miniscript bound (k − 1) that the proof sketch relies on, which is fine.
But in an entry about "an admitted card's member", a reader may take them as card vectors.

Suggested text, appended after "taking every lock":

> (they illustrate the k − 1 bound in general miniscript; on a card with `--hot` no
> `thresh` lies above the hot key)

**N-3. Reflow.** Four lines added by the fold overrun the file's usual wrap of about 80
columns:
- L2120 (the heading line), 89 columns;
- L2156–2157 (the second vector and "…No wire change. **Build impact**:"), 81 and 87 columns;
- L4890, "no spend without a signature). So no choice among paths arises. The date or N printed is that path's", 104 columns.

They are cosmetic only. Suggest re-wrapping the edited paragraph and entry.
