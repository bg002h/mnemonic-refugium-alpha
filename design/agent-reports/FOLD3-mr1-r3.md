# FOLD3-mr1-r3 — scoped re-review of fold 3

- **Target:** `design/SPEC_refugium_mr1.md` at `51b35df` (fold 3), responding to
  `SAFETY-RECOVERY-mr1-r2.md` and `ENCODING-PROTOCOL-mr1-r2.md`.
- **Date:** 2026-09-26. **Reviewer:** independent agent (Claude Opus), not the author.
- **Scope:** (1) does fold 3 close EP2-1, EP2-2, SR2-1..SR2-7 and the partials
  FS-3, FS-5, FS-7, RC-1; (2) did fold 3 introduce a defect in the text it
  changed. Operator rulings in `0af1987` / `654d765` not reviewed. Arithmetic
  already machine-checked by the controller was not redone.
- **Source checked:** `md-codec/src/descriptor_route.rs::taptree_to_node`
  (lines 483–510: a single-leaf tap tree returns the leaf node itself, no
  `TapTree` node; N ≥ 2 leaves give N−1 binary `TapTree` nodes);
  `md-codec/src/identity.rs::compute_wallet_policy_id` (xpubs enter the id
  only when the card carries them; a keyless template's id binds no key).

**Counts (new findings): 1C / 3I / 3M / 0N**

## Verdicts

| ID | Verdict | Note |
|---|---|---|
| EP2-1 | closed | Every `TapTree` node flattened left to right before the split walk; nesting-shape independence stated; 3+-leaf vectors both ways. Residual single-leaf case is new text's gap: F3-1. |
| EP2-2 | closed | `and_n` dropped from the conjunction list, named as `andor(X,Y,0)`. |
| SR2-1 | closed | Guardrail is now `e ≤ e_hi` "whatever the slot", in `current`, `member`, `address`. |
| SR2-2 | closed | Example e_hi = 21 / 1,408; floor 581 / 37,184; 365.25 d stated; e_hi function, horizon and 9-min conversion added to §3's frozen list. |
| SR2-3 | closed | Open = any `older()` below threshold and below its slot-0 value; `older(1440)` template now makes slots 1–14 open. |
| SR2-4 | partly | Override added and records print a notice, but the notice's named remedy (`mr verify --keys`) checks plate stubs against the card, not the records used to fund against the plates: F3-3. Override's "member the stubs do match" is unbounded: F3-6. |
| SR2-5 | partly | `--for-spend`, first-receivable-epoch check and the `upgrade`/`current` flags added. `create` now runs the deadline check but its signature still has no `--accept-deadline` (nor `--lead`, which "the one `mr current` would give" needs): F3-5. |
| SR2-6 | closed | Undefined e_k counts as last valid epoch; the owner test is now `e ≤ e_hi`, so the cross-kind unit conversion is gone. |
| SR2-7 | closed | `address` prints the set id. |
| FS-3 | closed | Residue was SR2-7. |
| FS-5 | closed | Via SR2-1 and SR2-2. |
| FS-7 | partly | Same residue as SR2-4 (F3-3). |
| RC-1 | closed | Via SR2-1 and SR2-2. |

## Question 2 — the coverage claim

"An heir scanning at a later tip computes an e_hi at least as large" is
**true under the stated rule, given accurate tips and one shared function**:
each kind's deadline D_k + e·Δ_k is increasing in e, so the first epoch
beyond tip_k + H is non-decreasing in tip_k; a defined e_k that becomes
undefined jumps to the last valid epoch L, which bounds every capped e_k;
the max of non-decreasing functions is non-decreasing. Mixed sets hold
because both `--height` and `--time` (MTP) are later at a later moment and
`--time` is required whenever the template has a time `after()`. The default
scan `0 … e_hi` includes e_hi, and the owner is allowed exactly `e ≤ e_hi`,
so the boundaries agree. A heir passing a *smaller* `--horizon` is outside
the claim, and `export` prints the horizon it used.

The claim fails in two places the text does not qualify: the owner's tip is
unverified (F3-2), and "the deadline of that kind" is undefined when a
template has several `after()` of one kind, so two conforming ports can
compute different e_hi (F3-4).

`TapTree` flattening is total for 0 and ≥ 2 leaves and consistent with the
pre-order rule, the "never a branch itself" clause and `thresh` opacity. It
is not total for one leaf (F3-1).

Overrides: `--accept-stub-mismatch` defeats nothing silently (it is explicit
and prints). `--for-spend` bundles three receive guardrails behind one flag
and its "not for receiving" mark does not travel with the artifact (F3-7).

## New findings

### F3-1 — Critical — single-leaf `tr()`: is one leaf a split or not?
**Section:** §5 `tr()` bullet; "branch" and "script root not reached by any split" bullets.
**Scenario:** `tr(K, and_v(v:pk(H), after(900000)))`, a very plausible
Refugium template (owner key path, one heir leaf). md-codec encodes a
one-leaf tree as the leaf itself, with no `TapTree` node
(`taptree_to_node`). Reading A: "together the leaves are the alternatives
of one split at the top", so the single leaf is an alternative with no
inner split, hence a branch with a lock, and slot 16 opens the heir's
`after()`. Reading B: one alternative is not a disjunction, so the root is
"not reached by any split", as for `wsh(and_v(v:pk(H),after(900000)))`, and
there are no locked branches; slot 16 produces no member. An owner using
tool A funds slot 16 (with `--open-slot`), and an heir using port B never
scans it. Different member sets for the same card: same class as EP2-1.
The new vector list names "three or more leaves" only.
**Fix:** One sentence: "A `tr()` with exactly one leaf is treated as that
leaf's script root: it is a split only if it has two or more leaves" (or
the opposite, stated). Add one-leaf `tr()` with and without an inner split
to the required vectors.

### F3-2 — Important — coverage claim rests on an unverified owner tip
**Section:** §6 "Members beyond the heir's default scan" (last sentence).
**Scenario:** The owner types `--height 1900000` instead of `900000` into
`current`, then `member`/`address`. Every guardrail is relative to the
typed tip, so `current` itself hands out an epoch around 59 for the §7
example set, the deadline check passes, `e ≤ e_hi(1,900,000)` passes, and
no override is involved. The heir at a real tip of 1,000,000 computes
e_hi ≈ 25 and misses the funds. The spec asserts the default scan "covers
every member the owner could fund without the override", which is false
here. Relative dates anchored on the given tip would look normal (see SR2-9).
**Fix:** Qualify the sentence ("provided the owner's `--height`/`--time`
was not ahead of the real tip"), and make an over-high tip visible: print
the tip's own approximate date from a frozen (height, date) checkpoint in
every verb that takes `--height` (the SR2-9 anchor), so the typo shows up
as a date years in the future.

### F3-3 — Important — the xpub-record notice points to a check that cannot catch the case
**Section:** §2 mk1 binding (new notice); §7 `verify --keys`.
**Scenario:** The owner runs `create`/`address` with `[fp/path]xpub` records
(account 1 by mistake) and funds. Later the owner mints mk1 plates for
account 0 with `--policy-id-stub` from the card. `mr verify --keys <plates>`
compares each plate's stub to the (0, 0) policy id and passes, because the
stub is a function of the card, not of which xpubs were used to fund. (For a
keyless embedded template, `compute_wallet_policy_id` binds no xpub at all.)
The notice says "keys not checked against plates; check the mk1 cards with
`mr verify --keys` before funding", and following it proves nothing about
records vs plates. The heir's plates never derive the funded addresses.
This is a check that reports a PASS it has not earned.
**Fix:** Name a check that compares keys: `mr verify --keys <mk1…>
--records <records…>` fails unless each plate's xpub equals its record, or
the notice tells the user to re-derive the funded address with
`mr address --keys <mk1 cards>` and compare it before funding.

### F3-4 — Important — e_hi is undefined for templates with several `after()` of one kind
**Section:** §7 Recovery Default ("first epoch whose deadline of that kind");
§3, which now freezes "the e_hi function" and §6, which now requires the
owner guardrail to use "exactly the function `export` uses".
**Scenario:** A template has height `after(900000)` on one path and
`after(1000000)` on another. One port reads "deadline" as the earliest
per epoch and another as the latest. The earliest reading gives a larger
e_hi. An owner on the first port funds an epoch the second port's default
scan stops short of. Before fold 3 this was a looser wording issue; fold 3
makes both sides depend on one frozen function, so it must be defined.
**Fix:** "e_k is the first epoch in which **every** `after()` of kind k lies
beyond tip + horizon" (the reading that makes e_hi largest and the scan
safest), plus a two-`after()` vector.

### F3-5 — Minor — `create` signature lacks the flags its new check needs
**Section:** §7 `create`; §6 deadlines.
`create` now checks "the first receivable epoch (the one `mr current` would
give)", but `current` requires `--lead`, which `create` does not take, and
`create` has no `--accept-deadline` for the case where no epoch qualifies.
**Fix:** State that `create`/`upgrade` use the default `--lead` (30 days)
and add `[--lead L] [--accept-deadline]` to `create`.

### F3-6 — Minor — "prints the member the stubs do match, if any" is unbounded
**Section:** §2.
The search space is up to 8,388,608 epochs × 32 slots. No scope is given,
so implementations will differ in what they print.
**Fix:** Bound it (e.g. epochs 0 … e_hi, all slots) or drop the clause and
print the stub and the expected id.

### F3-7 — Minor — `--for-spend` bundles three overrides, and its mark does not travel
**Section:** §6 deadlines; §7 `member`.
One flag skips the open-slot, deadline and horizon guardrails. The "not for
receiving" mark is printed on stdout, but `--as policy|md1|descriptor`
output gets registered on a signer or engraved, and those show receive
addresses with no mark. A user blocked by `--open-slot` can reach for
`--for-spend` instead and receive to an open member.
**Fix:** Make `--for-spend` also require the specific override for each
guardrail it would otherwise trip, or refuse `--as md1` with `--for-spend`
and put the warning inside the descriptor/policy label where the format allows.
