# FUNDS-mr1-r1 — funds-safety / adversarial review

- **Target:** `design/SPEC_refugium_mr1.md` at `454cfb1` (fold 1).
- **Lens:** funds safety / adversarial. One question: how can a user lose funds, or an heir (or anyone holding a subset of keys) gain spending power earlier than the owner intended?
- **Date:** 2026-09-26.
- **Reviewer:** independent agent (Claude Opus), not the author of the spec or the fold.
- **Settled, not re-derived:** FACTCHECK-mr1 (ladder values, max epoch, miniscript bounds, BIP 65/68 constants, payload verbatim, 80-symbol cap). Operator rulings (mainnet this cycle; one-mr1-per-key-set purpose; heir chooses scan depth) taken as given.
- **Arithmetic used below** (computed, not estimated): `52560 >> 4 = 3285`, `52560 >> 5 = 1642`, `52560 >> 14 = 3`; the §7 Recovery example (`after(952560)`, Δ 26,280, tip 900,000, 10 y = 525,600 blocks) reproduces e_hi = 19 and 18,990 exhaustive epochs.

**Counts: 2C / 5I / 6M / 1N**

---

## Critical

### FS-1 — Critical — ladder slots 0–14 shorten an heir's `older()` too; §10's "gives nobody the funds" is false
**Section:** §5 slot table (slots 0–14), §6 bullet 1, §10.
**Scenario:** Admitted template (has an `after()`, no mixing): `wsh(or_d(multi(2,A,B), or_i(and_v(v:pk(H1),older(52560)), and_v(v:pk(H2),after(T)))))` — heir H1 inherits after ~1 year of coin inactivity, a standard pattern. The halving ladder applies to *every* `older()` together, so slot 4 gives H1 `older(3285)` (~23 days, under no §6 warning since it exceeds 2016), slot 5 gives 1642, slot 14 gives `older(3)`. None of these needs `--open-slot`. Following §10, the owner presigns a travel move from (e, 0) to (e, 14) and leaves it with a trusted person; once broadcast, H1 alone can spend three blocks later. §10 states "Broadcasting it gives nobody the funds; it only restarts the relative lock at the shorter value", and §6 tells the user that single-heir spending is what distinguishes slots 15–31 — both false for any template whose heir path uses `older()`. Early single-key heir access the owner did not intend.
**Fix:** Either restrict the ladder to `older()` locks the user marks as non-heir (or to locks in branches containing ≥ k keys), or treat any slot in which a single-key path's effective lock drops below a threshold exactly like slots 15–31 (refuse without `--open-slot`, same message). Correct §10 and §6 to say which locks the ladder shortens.

### FS-2 — Critical — the deadline guardrail on `member`/`address` cannot fire, and a past deadline is only a warning
**Section:** §6 bullet 2 vs §7 `member`, `address` signatures.
**Scenario:** §6 says `member` and `address` "take `--height`" and warn on past deadlines, but the §7 signatures for both omit `--height`/`--time`, and §7 `current` says the tool never reads the clock. Owner runs `mr address <mr1> --epoch 0 --slot 0 --index 0 --keys …` a year after creation (or after `upgrade` of an md1 whose `after(H)` is near). No height is given, so no check runs; epoch 0's heir `after(H)` has already passed; the deposit is spendable by a single heir key in the next block. Even with `--height`, an already-passed deadline is only a *warning*, while an opened slot 15–31 — functionally identical (`after` satisfied now) — is a *refusal*. A guardrail that cannot fire, on the verb §7 names as the receive-verification path.
**Fix:** Make `--height` (and `--time` when the template has a time `after()`) mandatory on `member` (receivable forms) and `address`; refuse, not warn, when any absolute deadline of the member is already past or within `--lead`, behind the same kind of explicit override as `--open-slot`.

---

## Important

### FS-3 — `mr verify --against` cannot detect a card with the wrong deltas; nothing ties receive addresses to the engraved card
**Section:** §7 `verify`, `upgrade`; §6 bullet 5 ("Retire the md1 only after `mr verify` passes"); §2 mk1 binding.
**Scenario:** Owner runs `mr upgrade md1 --delta-blocks 26280 --height …`, derives and funds (3, 0) from that output, then re-runs with `--delta-blocks 52560` (experimenting, or a typo corrected the wrong way) and engraves that string. `mr verify <engraved> --against md1` passes, because it checks only the epoch-0 policy id, which is identical for any delta; mk1 stubs bind to that same id, so they pass too. The heir's export from the engraved card derives epoch 3 with `after(H + 3·52560)` — different scripts — and finds nothing. The same holds for `create` run twice. Silent miss of every epoch ≥ 1.
**Fix:** `create`/`upgrade` print the set id prominently and tell the owner to record it; `member`, `address` and `export` print the set id of the card they used; `verify` takes `--set-id` (or the originally issued string) and fails on mismatch. Say in §6 that `verify --against` proves (0, 0) only.

### FS-4 — `export`'s default range has no tip input
**Section:** §7 `export` signature vs §7 Recovery (Default).
**Scenario:** The default range is "epochs 0 … e_hi, where e_hi is the first epoch whose earliest deadline lies beyond tip + `--horizon`", but `export` takes no `--height`/`--time`, and the tool never reads the clock. An implementation must invent the anchor; the natural fallback — anchoring on epoch 0's deadline — reproduces J5-1: after 10 years of diligent migration the funded epoch lies past e_hi and the heir's default scan returns nothing. The J5-1 fix is not implementable as specified.
**Fix:** `export` requires `--height` (and `--time` for time sets) whenever `--epochs` and `--exhaustive` are absent, and prints the anchor and the resulting e_hi with its date.

### FS-5 — the owner can fund an epoch the heir's default scan will never reach, with no warning
**Section:** §7 `current` (`--lead` uncapped), §7 `member`/`address` (any `--epoch`), §7 Recovery (default horizon 10 y).
**Scenario:** Deep-storage owner runs `mr current --lead 15y` (or picks `--epoch 40` directly for "20 years out") and funds it, then dies a year later. Heir runs the documented default: e_hi is the first epoch beyond tip + 10 y, so the funded epoch (deadline ≈ tip + 14 y) is not scanned. "Found nothing" looks like a complete answer; the operator ruling lets the heir choose `--exhaustive`, but nothing tells them this set needs it. Coverage is guaranteed only when L ≤ horizon (derivation: funded deadline ≤ deposit tip + L + Δ, and e_hi covers up to heir tip + horizon + Δ).
**Fix:** `current`, `member` and `address` warn (or refuse without an override) when the member's earliest deadline exceeds tip + the default horizon, stating "an heir's default scan will not find this; tell them to use --exhaustive or --horizon N". `export` output says a default-range empty result is not proof of absence and names the exhaustive range.

### FS-6 — the one-`mr1`-per-key-set rule is opt-in, so it cannot prevent the harm it exists for
**Section:** §4 last bullet, §7 `create` (and `upgrade`, which runs no sibling check at all).
**Scenario:** The operator's stated harm is a second set whose card never gets engraved, so an heir holding the plates never learns it exists. The careless user this targets is exactly the one who omits the optional `--sibling`. `mr create <template2> --keys <same mk1s> --height …` succeeds, prints a reminder, and emits a second set on the same accounts; the user funds it from the terminal output and never engraves it. Same for a second `upgrade` of the same md1. The fold's fix (J7-1) prints a notice; it is still a refusal that does not refuse.
**Fix:** Make the question mandatory: `create`/`upgrade` refuse unless given either `--sibling …` or an explicit `--no-existing-sets` attestation, and the success output states the set is unrecoverable until its card is engraved and `mr verify` passes.

### FS-7 — outcome of the (0, 0) stub check is unspecified; md only warns, so a foreign mk1 yields addresses the heir cannot reproduce
**Section:** §2 mk1 binding ("checks the stubs there").
**Scenario:** Owner holds mk1 plates for account 0 (this set) and account 1 (a separate md1 wallet, stub bound elsewhere). They pass the account-1 plate to `mr address` by mistake. md's own stub mismatch is a warning ("stub matches neither … verify address 0 before trusting", JOURNEY grounding). If `mr` inherits that, it derives a valid address the owner can spend but whose key set differs from the set's plates; the heir seats the correct account-0 plates and scans scripts that never held funds. Silent miss after the owner's death.
**Fix:** In every verb that emits a receivable member or address (`member`, `address`, `create`, `upgrade`), a stub mismatch at (0, 0) is a refusal; `export` may keep it as a loud warning so an heir can still try.

---

## Minor

### FS-8 — Minor — 600 s/block makes printed dates and `--lead` conversions optimistic
**Section:** §6 bullet 2 (approximate dates), §7 `current`, §7a "Track deadlines by hand".
**Scenario:** Historical average is below 600 s (block 840,000 arrived ~15.3 years after genesis, ≈ 9.6 min). A `2y` lead converted at 600 s arrives roughly a month early; an owner who tracks relicts by the printed calendar dates, as §7a instructs, migrates after the heir `after()` has opened.
**Fix:** Print heights as authoritative and compute dates/lead conversions with a conservative block time (e.g. 9 min), stating the assumption.

### FS-9 — Minor — migration guidance is per member, not per epoch, and ignores addresses already handed out
**Section:** §7a bullet 1.
**Scenario:** A broadcast travel move put coins in (e, 14); on return the owner sweeps (e, 0) "the relict member" and forgets (e, 14). Separately, a payer reusing an old (e, 0) address after migration lands funds behind the old deadline.
**Fix:** Say "every funded slot of the relict epoch", and that relict addresses stay live: re-check relicts by scan before each deadline.

### FS-10 — Minor — no minimum Δ; a tiny Δ makes recovery infeasible
**Section:** §4 Admission (only Δ = 0 refused).
**Scenario:** `--delta-blocks 6` (unit confusion) gives 87,600 epochs in the 10-year default horizon, 5.6 M descriptors, ~5.6 × 10⁸ scripts at range 100 — the heir's default scan becomes impractical.
**Fix:** Refuse Δ below a floor (e.g. 1008 blocks / one week) and have `create` print the default and exhaustive scan sizes.

### FS-11 — Minor — address index and heir tip are unchecked against the scan
**Section:** §7 `address`, `export`.
**Scenario:** Owner uses `--index 250`; export's range (100 in the spec's own sizing) misses it. An heir typing a stale or mistyped `--height` lowers e_hi silently.
**Fix:** `address` warns when the index exceeds export's default range; `export` echoes the tip it anchored on with its date.

### FS-12 — Minor — the indistinguishable-slot refusal is a syntactic proxy
**Section:** §4 "Indistinguishable key slots".
**Scenario:** Three slots share an origin; one carries a fingerprint. Read as "carry no fingerprints" at card level, the rule passes, yet two slots remain unseatable without notes (heir must try permutations).
**Fix:** Define the refusal as md's seating test: refuse whenever more than one complete assignment exists.

### FS-13 — Minor — `current` behaviour when no epoch satisfies the lead is unspecified
**Section:** §7 `current`, §5 epoch bounds.
**Scenario:** A time set in 2035 with `--lead 5y`: no valid epoch (≤ 2038-01-19) qualifies. If `current` returns the last valid epoch, the owner funds a member whose heir lock opens in under 3 years.
**Fix:** `current` refuses with "no epoch meets this lead; this set ends at <date>; move to a new set".

---

## Nit

### FS-14 — Nit — `--sibling` has no way to carry the sibling's keys
**Section:** §7 `create`. Comparison is "by xpub", falling back to (fingerprint, origin) "when given without its keys", but the signature offers no input for sibling mk1 cards. Add `--sibling-keys` or state that xpub comparison uses `--keys` seated against the sibling.
