# FOLD4-mr1-r4 — scoped re-review of fold 4

- **Target:** `design/SPEC_refugium_mr1.md` at `2be2477` (fold 4), responding to
  `FOLD3-mr1-r3.md`.
- **Date:** 2026-09-26. **Reviewer:** independent agent (Claude Opus), not the author.
- **Scope:** (1) does fold 4 close F3-1..F3-7 and the partials SR2-4, FS-7,
  SR2-5; (2) did fold 4 introduce a defect in the text it changed. Operator
  rulings in `0af1987` / `654d765` not reviewed. No fresh audit of untouched text.
- **Source checked:**
  - `md-codec/src/tree.rs:333-337` — the decoder reads `Tag::TapTree` as
    exactly two children; a one-child `TapTree` cannot exist on the wire.
  - `md-codec/src/descriptor_route.rs:480-510` (`taptree_to_node`) — a
    single-leaf tree "falls out as the bare leaf node".
  - `md-codec/src/compose/tr.rs` (`spine`) — "one leaf is bare; no leaf is
    no tree". Both encode routes agree.
  - `md encode --path bip48 'tr(@0/<0;1>/*,and_v(v:pk(@1/<0;1>/*),after(1000000)))'`
    encodes (124 payload bits) and `md inspect` round-trips the template.
  - `render.rs:707`, `to_miniscript.rs:648` both reject a `TapTree` without 2 children.
  - Spec line 115: a NUMS internal key is admissible.

**Counts (new findings): 0C / 1I / 4M / 1N**

## Verdicts

| ID | Verdict | Note |
|---|---|---|
| F3-1 | closed | One-leaf rule is stated and total (0 leaves: no branches; 1 leaf: split with one alternative; ≥2: flattened split). Consistent with the "branch" definition and the pre-order rule: a one-leaf `or_d` is not itself a branch, its alternatives are. md-codec confirmed to encode one leaf bare. Required-vector list not updated: F4-5. Rationale wrong for NUMS: F4-6. |
| F3-2 | closed | The typo scenario (1,900,000 for 900,000 ≈ 19 years) is now refused. Residual: the coverage sentence is still unqualified and the 180-day tolerance lets a tip run ahead (F4-2). The new check itself introduces F4-1. |
| F3-3 | closed | Misleading notice removed; `member`/`address` require mk1. The new guarantee sentence overstates (F4-4). |
| F3-4 | closed | "Earliest deadline of the kind" beyond tip + H is equivalent to "every deadline of the kind beyond", i.e. the largest-e_hi reading; deterministic because all locks of a kind share Δ. |
| F3-5 | closed | `create`/`upgrade` take `[--lead L] [--accept-deadline]`; §6 default 30 days applies. |
| F3-6 | closed | Override prints the (0,0) id and stubs; no search. |
| F3-7 | partly | `--for-spend` no longer bypasses `--open-slot`. `--as md1` output with `--for-spend` still carries no mark and is not refused (F4-3). |
| SR2-4 | closed | Via F3-3 and F3-6. |
| FS-7 | closed | Via F3-3. |
| SR2-5 | closed | Via F3-5. |

## Question 2 — the changed text

**(a) One-leaf tap tree.** Total and consistent (see F3-1 row). md-codec
cannot encode a one-leaf `TapTree` node at all, so every conforming decoder
sees the bare leaf and applies the same rule. Only defects: no vector (F4-5),
and the stated reason is false under a NUMS internal key (F4-6), which does
not change the rule's output.

**(b) 180-day tip check.** Real block times run faster than 10 minutes.
Measured from halving heights: genesis (2009-01-03) → 840,000 (2024-04-20) is
5,586 days, 804,384 blocks at 10 min vs 840,000 actual: **+247 days** of drift
over 15.3 years (≈16 d/yr). 420,000 (2016-07-09) → 630,000 (2020-05-11):
+56 days in 3.84 years (≈14.6 d/yr). 630,000 → 840,000 (2020-05-11 →
2024-04-20): +18 days in 3.94 years (≈4.6 d/yr). At 4.6–16 d/yr, an honest
tip crosses 180 days **12–39 years** after the anchor, well inside a set's
life. An anchor chosen far back (e.g. genesis) already fails honest tips
today. The scope "owner-side verbs" is undefined, and no override is named:
F4-1.

**(c) xpub records only for create/upgrade/decode/verify.** No essential path
is blocked: `create` needs no plate, prints the (0,0) id, plates are minted,
then `member`/`address` run on mk1 cards; an heir holds mk1 plates, which
`export` accepts; anyone holding only an xpub record can make an mk1 card
with `mk encode --policy-id-stub`. Two small issues in F4-4.

## New findings

### F4-1 — Important — the tip-consistency check refuses honest users within a set's life, with undefined scope and no override
**Section:** §7 preamble (new text); §6 "Every refusal below names its override flag".
**Scenario:** Anchor frozen at release in 2026. Block times keep the
2016–2024 pace (≈5–15 days/year ahead of 10-minute spacing). Around 2038–2065
an owner running the archived version gives the true tip and MTP; height and
time disagree by >180 days against the anchor at 10 min/block, and
`create`/`member`/`address`/`current` refuse with no override. §6 says every
refusal names its override, and this one names none. "Owner-side verbs" is
not defined. One port may treat `export` or `member --for-spend` (the heir's
spend path per §6) as covered, and then an heir decades later, using the tool
kept with the plates, cannot export or build a spend. The plan is also free
to choose an old anchor: genesis at 10 min/block is already +247 days off
today.
**Fix:** List the verbs the check applies to (`create`, `upgrade`, `current`,
`member` without `--for-spend`, `address`) and state that `export` and
`member --for-spend` never apply it. Replace the fixed 10-min tolerance with a
rate band, e.g. accept when the time implied at 9–10.5 min/block from the
anchor brackets the given time ±180 days, or widen the tolerance with the
distance from the anchor. Require the anchor to be no older than the
release. Add an override (`--accept-tip`) that prints both implied dates.

### F4-2 — Minor — the coverage claim is still unqualified
**Section:** §6 "Members beyond the heir's default scan", last sentence.
The check admits an owner tip up to 180 days ahead of the real one. An heir
scanning less than that long after funding can compute a smaller e_hi and
miss the funded epoch in the default scan. Recoverable with `--horizon` or
`--exhaustive`, and unlikely because heirs usually scan years later, but the
sentence still promises full coverage. F3-2's fix asked for this
qualification.
**Fix:** Add "provided the owner's tip was not ahead of the real tip (the
§7 check bounds this to 180 days)".

### F4-3 — Minor — `member --for-spend --as md1` is unmarked
**Section:** §6 deadlines bullet.
The new "no change or receive label" wording covers `descriptor` and `policy`
only. An md1 card output is an ordinary wallet card, and a signer that
registers it shows receive addresses for a member whose deadline may already
be past. "Label" is also undefined for a BIP 388 policy, which must carry
`/<0;1>/*` and so always shows receive and change addresses.
**Fix:** Refuse `--as md1` with `--for-spend`, and define what the
descriptor/policy output omits, or drop the claim that it "cannot be
mistaken".

### F4-4 — Minor — xpub restriction: guarantee overstated; `verify` signature disagrees
**Section:** §2 (new sentence); §7 preamble and `mr verify` signature.
"So every address that receives funds was derived from the plates an heir
will hold" holds only if the mk1 cards used for `address` are the ones
engraved. An mk1 card minted from a wrong xpub record with the correct stub
passes the stub check: the stub does not bind the xpub, and for a keyless
template the id binds no key (`identity.rs`). Separately, §7 says `verify`
accepts xpub records, but its signature reads `--keys <mk1…>`.
**Fix:** Say "derived from mk1 cards; engrave those same cards". Make
`verify`'s signature `--keys <mk1…|records>` or drop `verify` from the
records list.

### F4-5 — Minor — required vectors omit the one-leaf `tr()`
**Section:** §5, last bullet (vector list).
F3-1's fix asked for one-leaf `tr()` vectors, with and without an inner
split. The list still names only "three or more leaves" and "a leaf that is
itself an `or_d`" (which does not say one-leaf).
**Fix:** Add `tr(K,and_v(v:pk(H),after(N)))` → one branch, and
`tr(K,or_d(pk(A),and_v(v:pk(H),after(N))))` → branches from the `or_d` only.

### F4-6 — Nit — one-leaf rationale is false for a NUMS internal key
**Section:** §5 `tr()` bullet.
"Because the key path is always the other way to spend" is false for
`tr(NUMS, leaf)`, which line 115 admits. The rule still applies and is
deterministic (slot 16 then duplicates slot 15's effect on that leaf), so
only the reason is wrong.
**Fix:** Drop the "because" clause or say "regardless of the internal key".
