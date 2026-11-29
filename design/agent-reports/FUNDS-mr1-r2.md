# FUNDS-mr1-r2 — funds-safety / adversarial review, round 2

- **Target:** `design/SPEC_refugium_mr1.md` at `5522c0d`.
- **Lens:** funds safety / adversarial on the whole current spec. One question:
  how can a user lose funds, or anyone gain spending power earlier than the
  owner intended, under the spec as it now reads?
- **Date:** 2026-09-26. **Reviewer:** independent agent (Claude Opus), not the
  author of the spec or any fold.
- **Settled, not re-derived:** FACTCHECK-mr1; measured scan timings; operator
  rulings in `0af1987 654d765 08d7cc0 f116d77 980df2c 5522c0d` (mainnet;
  one-mr1-per-key-set; heir chooses depth; always warn at set end; ladder
  shortens heirs' waits, deep slots need `--open-slot`; upgrade only when
  unambiguous; mk1 binds (0, 0) id; ≤ 16 branches; canonical order +
  try-seatings; min Δ 16,384 refuse-with-override). Prior reports skimmed;
  closed items are not re-reported. Secret handling: out of scope for blocking.
- **Arithmetic used** (computed): 30 days at 9 min/block = 4,800 blocks;
  180 days at 10 min/block = 25,920 blocks = 1.58 × 16,384.

**Counts: 1C / 4I / 4M / 2N**

---

## Critical

### FS2-1 — Critical — §7 tip check tests only height/time agreement, so a stale tip passes and the deadline guardrail hands out an already-open member

**Section:** §7 preamble (tip check), §6 "Deadlines are checked", `mr current`.

**Scenario.** The tip check refuses a (height, time) pair whose two halves
disagree with the anchor extrapolation. It never tests whether the pair is
*recent*. A stale but self-consistent pair (the user's notes from last year,
a copied example, yesterday's shell history after a long pause) agrees
perfectly and passes. Set `after(952560)`, Δ = 26,280, real tip 968,788. The
owner runs `mr current --height 900000 --time <MTP of 900000> --lead 30d`:
lead = 4,800 blocks, so epoch 0 (deadline 952,560 ≥ 904,800) is chosen and
`member`/`address` at the same stale tip accept it. At the real tip 952,560
has already passed: the first deposit is spendable at once by the single heir
key. This is exactly the outcome §6's deadline refusal exists to prevent, and
the tool has the information to catch the worst case: the release anchor is a
lower bound on the real tip, so any tip below it is provably stale. Nothing in
the spec uses it that way.

**Fix.** In every verb that runs the tip check, refuse a tip whose height is
below the built-in anchor height (no override needed: it is impossible) and
print the anchor's height and date. State that the check bounds staleness only
to the anchor's age, and always print "tip = <height>, ≈ <date>; this must be
the current tip" before any deadline verdict. Consider a warn-only comparison
with the machine clock when one is set (the no-clock rule can stay for
anything that decides a member).

---

## Important

### FS2-2 — Important — `member` and `address` never check explicit `@i=` bindings against the seating rule; the owner can fund a seating no heir scan reaches

**Section:** §4 "Owner side: bindings are explicit", §7 `member`, `address`,
`export --try-seatings`.

**Scenario.** Only `create` and `upgrade` apply the heir's rule to the explicit
bindings. `member` and `address` take `@i=` bindings and the spec requires no
check at all (not the rule, not even that each key *satisfies* its slot's
origin). Months after `create`, the owner receives at epoch 2 and types
`@0=<plate B> @1=<plate A>`. The stub check passes (stubs bind the keyless
(0, 0) policy id, not seating). Addresses are derived from a seating that the
heir's default `export` does not scan. If A and B share an origin,
`--try-seatings` can still find it (≤ 4 shared slots). If they are on
role-distinct accounts — the configuration §4 *strongly recommends* — the swap
is cross-origin, `--try-seatings` explores only shared-origin permutations, and
no heir scan mode ever produces that script; the descriptor also carries a
wrong origin for each key, so standard signers refuse to sign for the owner
too. Funds are then recoverable only by someone hand-crafting the permutation.

**Fix.** In `member` (without `--for-spend`) and `address`, refuse bindings
that differ from the rule's seating on the given plates (ignoring permutation
within a sorted group), with an override for the heir's post-`--try-seatings`
use (e.g. `--seating-from-try`, printing the rule's list beside the one used).
In every verb, refuse a binding whose key does not satisfy its slot (origin
path, declared fingerprint).

### FS2-3 — Important — the horizon guarantee "the §7 tip check bounds that" is false; an owner tip ahead of the real one funds beyond the heir's default scan

**Section:** §6 "Members beyond the heir's default scan", §7 tip check.

**Scenario.** §6 claims the default scan covers every member the owner could
fund without `--beyond-horizon`, "provided the owner's tip was not ahead of
the real one (the §7 tip check bounds that)". It does not: (a) a
self-consistent future pair (a planning spreadsheet, a tip copied from a
testnet/signet explorer whose heights run ahead) passes the check unbounded;
(b) even a height-only error passes silently up to 180 days, i.e. 25,920
blocks = 1.58 Δ at the minimum Δ, so the owner's e_hi can exceed the heir's
by 2 epochs at equal real tips. The owner funds epoch e_hi_owner; the heir
scans soon after the owner's death at the true tip, finds nothing, and is told
only that the owner "could only have funded beyond the horizon with
`--beyond-horizon`" — which is untrue here, so the message steers the heir
away from the exhaustive scan that would find it.

**Fix.** Correct the §6 claim to what is bounded. Compute the owner-side
horizon guardrail with a margin equal to the tip-check tolerance (refuse
e > e_hi(tip − tolerance), i.e. use the heir-conservative tip), or tighten the
warn-free band so it is below Δ_min. Reword `export`'s "not proof of absence"
note to name owner tip error as a cause.

### FS2-4 — Important — `--for-spend` output is fully receivable once imported; "cannot be mistaken for a receive export" is unsound and §7a never retires the relict wallet

**Section:** §6 `member --for-spend`, §7a migration.

**Scenario.** Migration needs the relict member in a coordinator:
`mr member --for-spend --epoch 3 --as descriptor` (or `--as policy`, registered
on a BIP 388 signer). The only marks are a stderr line and the absence of a
label; the multipath descriptor/policy carries both chains, so Sparrow (or the
signer's registered wallet) offers "next receive address" for it like any
other wallet. The one flag skips the deadline, horizon and tip checks at
once. After the sweep the relict wallet stays in the coordinator and on the
signer; months later a payer or the owner receives into it, behind a deadline
that has passed, and the heir key spends immediately. Same for a descriptor
produced for a *future* epoch under `--for-spend`, which bypasses every
receive guardrail in one step.

**Fix.** §7a: after migration, delete or archive the relict wallet in the
coordinator and unregister its policy on every signer; never reuse a relict
receive address. For `--as descriptor` under `--for-spend`, emit
`importdescriptors` JSON with `"active": false` (Core will not hand out
addresses) or descriptors restricted to the funded chains/indices, and state
that other coordinators will offer receive addresses. Refuse `--for-spend` for
an epoch whose deadlines are all still in the future beyond `--lead` unless
the user also passes the specific override (migrations are from relicts; a
future epoch has no reason to be spent "for spend").

### FS2-5 — Important — every legitimate open-slot use trips the deadline refusal, so `--open-slot` travels with `--accept-deadline`, which then silently accepts a past epoch deadline

**Section:** §6 "Short locks" and "Deadlines are checked"; §10.
(Round-2 SR2-10 raised the trip as a Nit; no fold record closes it, and the
combination is the funds issue.)

**Scenario.** In slot 15 every `after()` is `after(1)`, and in slots 16–31
opened locks are at their minimum; §6 refuses "a member whose deadline is
already past", with no exclusion for opened locks. Building a travel move
destination at slot 16 therefore needs `address --open-slot
--accept-deadline`. The user learns the pair. At an epoch whose *unopened*
branch (a second heir's `after(H2)`) is past or inside the lead, the same pair
passes without comment, and the presigned move sends coins where the second
heir can spend at once — not what `--open-slot` consented to.

**Fix.** Apply the deadline check only to locks at their epoch values;
opened locks are consented to by `--open-slot` and are excluded. Then
`--accept-deadline` is never needed for a healthy open-slot use. Also say
whether "a member whose deadline" means any deadline (it should; `current`
already says "every").

---

## Minor

### FS2-6 — Minor — `export` runs no tip sanity check at all; a dropped digit shrinks e_hi and the heir concludes "empty"

**Section:** §7 preamble, `export`. Keeping recovery unblocked does not require
silence: heir types `--height 96878` for 968,788; e_hi collapses to the epochs
whose deadlines precede ~681,000 and a funded current epoch is not scanned.
**Fix:** run the same check warn-only in `export` (and warn on a tip below the
anchor), printing the implied date of the tip prominently.

### FS2-7 — Minor — `upgrade` does not warn when the funded (0, 0) wallet is already past or within its deadline

**Section:** §6 deadlines, §7 `upgrade`. `upgrade` checks only the first
receivable epoch and tells the user to receive via `mr current`. If the live
md1 wallet's `after()` has passed, its existing funds are already open to the
heir key, and upgrade is the one moment the tool sees both the deadline and the
tip. **Fix:** warn at `upgrade` when (0, 0)'s deadlines are past or within
`--lead`: "migrate these funds now (§7a)".

### FS2-8 — Minor — an upgraded wallet's history may exceed `export`'s range 1,000 with no signal to the heir

**Section:** §7 `upgrade`, `export`. A long-lived md1 wallet with UTXOs at
index 1,200–1,500 and nothing unspent in 900–999 gives the heir no top-10 %
warning; default export misses them. **Fix:** `upgrade` asks for (or warns
about) the highest used index and prints the `--range` the heir kit must note.

### FS2-9 — Minor — the "cannot tell whether these share keys" refusal invites `--no-existing-sets`

**Section:** §7 `create`. A user whose sibling md1 is keyless and
fingerprint-free is refused, and the cheapest way past is the attestation flag,
which defeats the one-mr1-per-key-set rule. **Fix:** the refusal names
`--sibling-keys` as the fix and says `--no-existing-sets` would be false here.

---

## Nit

### FS2-10 — Nit — header still says "fold 2 … Not yet re-reviewed"

**Section:** status block. The text has had seven fold rounds; a reviewer
reading the header mis-dates the draft. **Fix:** update the status line.

### FS2-11 — Nit — "tip check bounds that" and "a refusal loses nothing" should name what is not bounded

**Section:** §7 preamble. After FS2-1/FS2-3, state the check's coverage in one
line: catches large height/time disagreement and tips older than the anchor;
does not catch a consistent future tip or errors under the tolerance.
