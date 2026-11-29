# FOLDR2c-mr1: scoped re-review of the FOLDR2b fold

- **Target:** `design/SPEC_refugium_mr1.md` at `2c25f25`. The fold is `0b890be` + `2c25f25`, and it answers `FOLDR2b-mr1.md`.
- **Date:** 2026-09-27. **Reviewer:** an independent agent (Claude Opus) that did not write the fold.
- **Two questions only:**
  1. Does the fold close FR2S-1 (the residue), FR2B-1 … FR2B-4?
  2. Did the changed text add a defect?
- **Scope:** the diff, plus the passages it depends on:
  - §3 frozen list
  - §4 seating
  - §5 order note
  - §7 preamble, `create`, `upgrade`, `member`, `address` and `export`
  - §7 Recovery notes
  - md-codec `canonicalize.rs`

**Counts (new findings): 0C / 0I / 4M / 0N**

## Verdicts

| ID | Verdict | Note |
|---|---|---|
| FR2S-1 (residue I) | **closed** | This took the finding's third option. `create` reads typed `@j`, translates the bindings itself, and prints a role table that includes spending paths. No renumbered template is shown to the user, so an up-arrow rerun of `create` cannot move a key into another role. Later-verb reuse of typed bindings is covered in FR2C-3 (Minor). |
| FR2B-1 (I) | **closed** | Four parts, all closed:<br>• The fallback is "exactly as `--try-seatings` does, under the same bound".<br>• The count is the product of group factorials with sorted-group permutations counted once, bounded by K! (24).<br>• Anything beyond the bound is refused with the count and time. It never truncates.<br>• The pre-emit script count and time are inherited.<br>"A seating not tried" is now listed in the absence note. Residue in the count definition: FR2C-4 (Minor). |
| FR2B-2 (M) | **closed** | "`member --for-spend` then needs explicit `@i=` bindings for those slots." |
| FR2B-3 (M) | **closed** | `--network` now selects xpub or tpub. Off mainnet, the height/time check only warns. |
| FR2B-4 (N) | **closed** | The note now reads "lists known causes, among them …", so the list is non-exhaustive. |

## Question 2: what the changed text added

### Is the typed→stored mapping well defined?

**Yes.** Here is how md-codec builds it, from `canonicalize_placeholder_indices` (canonicalize.rs:159–195):

- It builds `perm[old] = new`, where `new` is the position at which `old` is first met in a pre-order walk.
- The walk visits the `tr` internal key before the tree, then `Children` / `Variable` / `MultiKeys` indices in written order.
- It returns `PlaceholderNotReferenced` if any `@i` is never referenced, so `perm` is always a total bijection.
- The decoder rejects non-canonical wires, so every stored mr1 template is canonical.

What follows for `mr`:

- For a given typed template, the typed→stored map is unique and deterministic.
- `mr` can always recover which typed placeholder became which stored one.
- `perm` is private: `canonicalize_placeholder_indices` returns `()`. So `mr` must recompute the map with its own walk. See FR2C-1.

### Leftovers

- A grep for "renumbered", "Q-1" and "first-appearance" finds only the new §4 bullet itself.
- §5 line 325 ("its only canonicalisation renumbers `@N` placeholders, which does not affect this order") is still correct.
- No text still says `create` refuses out-of-order templates.
- Stale wording remains elsewhere (FR2C-2).

### Does another verb take typed numbering?

**No.** `upgrade` takes an md1 card, which is already canonical, so for `upgrade` typed and stored numbering are the same.

- `member`, `address` and `export` are stated to use stored numbering.
- The §3 frozen list says "stored `@i` numbering", which is consistent.
- The hazard is not re-opened, except for the owner reusing `create`'s typed bindings on later verbs (FR2C-3). That reuse is refused loudly on every verb except `--for-spend`, and it cannot fund a wrong script.

### Is the K! bound consistent?

**Yes.**

- §4 defers to "the same bound (below)".
- §7 defines the count and the "at most K!" test, with K = 4 by default (24 seatings).
- The old "K shared slots" wording is gone.
- The default `export` fallback uses the default K.

The one soft spot is the dedupe term (FR2C-4).

## New findings

### FR2C-1: Minor: the spec does not pin how `create` derives the typed→stored map, or check it against md-codec

**Section:** §4 "Placeholders out of first-appearance order".

**What is missing.**
- md-codec does not expose `perm`, so `mr` re-implements the pre-order walk. Two details decide the walk: the `tr` internal key comes before the tree, and `MultiKeys` indices are taken in written order, not sorted.
- If `mr`'s walk differs from md-codec's, the keys are bound to the wrong roles consistently.
- The §4 comparison against the heir's rule can then still pass, because the rule runs on the stored template that was actually encoded.
- The role table is the only guard, and it depends on the owner reading it.

**Fix.** Say that `create` applies its map to the typed template and requires the result to be already canonical (md-codec's first-occurrence validation passes, i.e. its canonicalisation is the identity).

- Only one permutation of a given tree yields first-occurrence order, so this check proves that `mr`'s map equals md-codec's.
- The check is one line.
- It is worth adding to the test vectors (typed template → stored template → map).

### FR2C-2: Minor: other passages still say `@i=` without saying that `create` reads typed numbering; §7 `create` does not list the role table

**Sections:** §4 owner-side bullet (line 160); §7 preamble (lines 414–417); §7 `create` synopsis.

**The stale passages.**
- §4 line 159 defines seating "in the card's stored numbering".
- Line 160 then says "`create` and `upgrade` take every key as `@i=…`".
- The §7 preamble says "In `create`, `upgrade`, `member` and `address` every key is bound explicitly as `@i=<key>`". It covers `--keys-file` the same way.

**Why it matters.** Read alone, each of these tells an implementer that `create`'s bindings are in stored numbering. §4 also says `create` "appl[ies] the heir's rule to the explicit bindings" without saying that this happens after translation.

**The missing output.** The §7 `create` output list ("Prints the set id, the (0, 0) md1 card and stub …") omits the role table that §4 requires.

**Fix.**
- In §4 owner-side and the §7 preamble, say "`create` in typed numbering (translated, §4), every other verb in stored numbering".
- Say that the seating check runs on the translated bindings.
- Add the stored template and role table to `create`'s printed outputs.

### FR2C-3: Minor: reusing `create`'s typed bindings on later verbs is not diagnosed as such, and `member --for-spend` accepts them

**Sections:** §4 owner side; §4 `--try-seatings` bullet.

**Where the hazard remains.** The owner who types an out-of-order template naturally reuses the same `--keys @j=…` from shell history on `address` or `member`. Those verbs read the bindings as stored numbering.

**What each verb does with them.**
- `member` and `address` without `--for-spend` refuse, because the binding differs from the rule or the key does not satisfy the slot. That is loud and safe.
- The refusal does not name the likely cause ("these look like `create`'s typed numbering; the stored numbering is …").
- `member --for-spend` accepts a binding that differs from the rule and only prints the rule's list beside it. It then builds a spend wallet for scripts that hold nothing.

No funds are lost, since `--for-spend` funds nothing, but the result is a confusing dead end.

**Fix.** When a refused or rule-differing binding equals the rule's seating under the template's typed→stored permutation, say so. This works only when the verb can know the permutation, and it cannot from the card alone. The simpler fix is to have the role table from `create` print the stored `--keys` line for later verbs.

### FR2C-4: Minor: "sorted-group permutations counted once" leaves the count formula ambiguous when sorted groups and origin groups only partly overlap

**Section:** §7 `export --try-seatings`.

**Why this is now a boundary question.** The count now decides emit versus refuse at K!, so its definition matters at the boundary.

**Where the formula breaks down.**
- "Product over undecided origin groups of each group's size factorial, with sorted-group permutations counted once" is clear when each sorted group lies inside one origin group and each placeholder sits in at most one sorted group.
- It is unclear in two cases:
  - a sorted group spans only part of an origin group's slots, or spans two origin groups;
  - a placeholder appears in two sorted groups, or in both a sorted and an unsorted position.
- In those cases, permuting within one group changes another group's script.
- The number of distinct seatings, counting equal-script seatings once, is well defined, but the stated formula is not obviously it.

**Consequence.** Two implementations can disagree on whether a set sits at or below 24. The result is a loud emit/refuse divergence, never a silent miss.

**Fix.** Define the count as the number of seatings that give distinct scripts: seatings are identified only when they differ by a permutation within one sorted group that changes no script. Alternatively, apply the dedupe only when the sorted group's placeholders occur nowhere else. Add a test vector for each case.
