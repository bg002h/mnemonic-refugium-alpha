# FOLD7-mr1-r7 — scoped re-review of fold 7

- **Target:** `design/SPEC_refugium_mr1.md` at commit `91b3dd9` (fold 7),
  responding to `FOLD6-mr1-r6.md` (F6-1), with typo arithmetic carried
  from `FOLD5-mr1-r5.md`.
- **Date:** 2026-09-26. **Reviewer:** independent agent, not the author.
- **Scope:** (1) does the fold close F6-1; (2) did the changed text
  introduce a new defect, checked by arithmetic against the capped
  tolerance `min(180 + 20·years, 365)` and by grepping the spec for any
  recovery/heir/migration/spend path that runs the tip check. No fresh
  audit beyond this.

**Counts (new findings): 0C / 0I / 0M / 0N**

## 1. Does the fold close F6-1?

**Verdict: closed.** F6-1's residual was that an arbitrarily-old binary
(uncapped `180 + 20t`) could let the tolerance grow past any given
typo's discrepancy, silently reintroducing F5-1. Capping at 365 days
removes the "arbitrarily old" variable entirely: tolerance(t) never
exceeds 365 for any t, however large, so a discrepancy that exceeds 365
days is refused at *every* anchor age, including a binary preserved and
run decades after release. This directly answers F6-1's "years-old
binary" scenario rather than merely narrowing it.

## 2. Arithmetic — did the change introduce a new defect?

Tolerance(t) = min(180 + 20t, 365) days, t = years elapsed since the
anchor. Cap reached at t = 9.25y (180 + 20·9.25 = 365); flat at 365 for
all t ≥ 9.25.

**a) FOLD5's ~625-day transposition typo, at every anchor age:**
- t = 0: tolerance 180. 625 > 180 → caught.
- t = 9.25 (cap point): tolerance 365. 625 > 365 → caught.
- t = 20, 50, 100, ∞: tolerance fixed at 365. 625 > 365 → caught.

Since tolerance is monotonically non-decreasing and caps at 365 < 625,
the typo is caught at **every** anchor age with no upper bound on t —
this is what closes F6-1 (previously it silently passed from ~year 22
onward under the uncapped rule).

**b) Anchor age at which an honest tip first gets refused:**
Using the spec's own worst-case drift rate (16 d/yr, per §7 and
FOLD4/5's genesis→840,000 average ≈16.14 d/yr), honest discrepancy at
elapsed time t is ≈16t days.
- Pre-cap (t < 9.25y): margin = tolerance − drift = (180+20t) − 16t =
  180 + 4t, monotonically increasing — never refused in this range
  (matches FOLD5's finding, unaffected by the cap).
- Post-cap (t ≥ 9.25y): tolerance fixed at 365, drift keeps growing at
  16t. Refusal begins when 16t > 365 → t > 22.8y.
  - t = 22: drift 352 < 365 — still accepted.
  - t = 23: drift 368 > 365 — **refused** (first refusal point).

So an honest tip first gets refused, absent `--accept-tip` or a fresher
binary, once the binary's embedded anchor is about **23 years old**.
This is the residual the fold already names and accepts ("an old binary
may then refuse an honest tip... refusal loses nothing") — not re-raised
here per instructions, pending the lossless check below.

**c) Is the refusal truly lossless?** Grepped the full spec for every
verb that runs the check versus every recovery/heir/migration/spend
path:
- Runs the check (all funding-direction, all overridable via
  `--accept-tip`): `create`, `upgrade`, `current`, `address`, `member`
  without `--for-spend`.
- Excluded: `export`, `decode`, `verify` (spec: "recovery is never
  blocked by it") — these are the read/inspection paths, unaffected.
- `member --for-spend` is excluded, and line 246–247 states plainly:
  "`member --for-spend` skips the deadline and horizon guardrails **for
  migrations and heir spends**." So both the migration path (moving
  funds to a fresh epoch, §7 last line / line 412) and heir-spend path
  explicitly use `--for-spend` and never run this check.
- The one included verb that gates a required action ("replace the md1
  card... before the first deposit to any member other than (0,0)",
  §6) is `upgrade`, which is a pre-funding administrative step, not a
  chain-level deadline with a fund-loss consequence — no deposit has
  happened yet, `verify`/`decode` of the still-live md1 card are
  unaffected, and `--accept-tip` unblocks it.

No recovery, heir, migration, or spend path is gated by this check.
The honest-tip refusal at ~23 years is confirmed lossless: it can only
delay a new funding-direction action behind an override flag or a
newer release, never block reading, migrating, or spending funds
already committed.

## Conclusion

No new defects found in the changed text. F6-1 is closed by the 365-day
cap; the residual honest-tip-refusal-at-old-anchor tradeoff (now
dated to ~23 years) is confirmed lossless and is not re-raised.
