# SAFETY-RECOVERY-mr1-r2 — scoped re-review of fold 2

- **Target:** `design/SPEC_refugium_mr1.md` at `4e37348` (fold 2), responding to
  `FUNDS-mr1-r1.md` and `RECOVERY-mr1-r1.md`.
- **Date:** 2026-09-26. **Reviewer:** independent agent (Claude Opus), not the author.
- **Scope:** (1) does the fold close FS-1..FS-7 and RC-1..RC-6; (2) did the fold
  introduce a new funds-safety or recovery defect. No fresh audit of untouched text.
- **Computed, not estimated** (python, this review): 10 y horizon = 525,600 blocks
  at 10 min/block, 584,000 at 9 min (584,400 with 365.25 d). §7 example
  (`after(952560)`, Δ 26,280, tip 900,000): e_hi = 19 at 10 min, **21 at 9 min**
  (22 epochs, 1,408 descriptors). §4 floor sizing (Δ 1,008): 523 epochs /
  33,472 descriptors at 10 min, **581 epochs / 37,184 at 9 min**.

**Counts (new findings): 0C / 3I / 5M / 1N**

## Prior findings — verdicts

| ID | Verdict | Note |
|---|---|---|
| FS-1 | closed | Ladder slots crossing the short-delay threshold are open (§6); §5 and §10 now say heirs' `older()` shortens too. Residual gap for sub-threshold templates is new text: SR2-3. |
| FS-2 | closed | `--height` mandatory on create/upgrade/member/address; past/near deadline refuses behind `--accept-deadline`. |
| FS-3 | partly | `verify --set-id` proves the deltas; create/upgrade/member/export print the set id. `address` — the verb §7 names for verifying a receive destination — is not stated to print the set id, so an address checked against a non-engraved string is not tied to the recorded id. Minor residue. |
| FS-4 | closed | `export` requires `--height` (`--time`) unless `--epochs`/`--exhaustive`; prints tip, horizon, epoch range. |
| FS-5 | partly | Guardrail added, but it keys on the member's *earliest effective* deadline, which open slots set to `after(1)`; see SR2-1. Also the example/sizing still use 10 min while the rule says 9 min; see SR2-2. |
| FS-6 | closed | Sibling question mandatory on create and upgrade; success output states unrecoverable until engraved and `verify --set-id` passes. |
| FS-7 | partly | Refusal in receive verbs, warning in export. But `--keys` also accepts xpub records, which carry no stub, so the check never runs on that path; and the refusal has no override, which blocks an heir's `member --as policy`; see SR2-4. |
| RC-1 | partly | As FS-5 (SR2-1, SR2-2). `export` now says an empty default scan is not proof of absence. |
| RC-2 | closed | Tip required; per-kind e_k, e_hi = max. Undefined-e_k wording residue: SR2-6. |
| RC-3 | closed | Normative walk over md1 tags covering all four cases, pre-order, vectors required. (Deterministic; `l:` fragmenting a branch is a usability quirk, not a recovery defect, since decode prints each slot's locks.) |
| RC-4 | closed | Default N = 1000, `--range`, top-10 % warning, `address` warns outside the range. |
| RC-5 | closed | e_hi capped at last valid epoch; all-valid when nothing lies beyond. |
| RC-6 | closed | Unknown versions refused; branch/script rules frozen per version. Horizon/conversion not frozen: SR2-2. |

## New findings

### SR2-1 — Important — horizon guardrail keys on effective locks, so open-slot members at far epochs pass it
**Section:** §6 "Members beyond the heir's default scan"; §5 slots 15–31.
**Scenario:** The guardrail refuses "a member whose earliest deadline lies beyond
tip + the default horizon". In slot 15 every lock is at its minimum (`after(1)`),
and in slot 16+k the opened branch's `after()` is `after(1)`, so the member's
earliest deadline is always in the past and the guardrail never fires, whatever
the epoch. But the address still lives on epoch e's branch `c = 2·(32e + s)`.
Owner runs `mr address <mr1> --epoch 40 --slot 15 --open-slot --accept-deadline …`
(e.g. a travel destination built at a far epoch, or a mistyped epoch) and funds
it. The heir's default scan covers epochs 0 … e_hi ≈ 21 and never reaches epoch 40.
The owner acknowledged heir-spendability, never the scan miss.
**Fix:** The horizon guardrail tests epoch e's **slot-0** absolute deadlines (the
epoch's own deadlines), independent of the slot, in `current`, `member` and
`address`.

### SR2-2 — Important — examples still computed at 10 min/block contradict the fold's 9-min rule; conversion and horizon not frozen
**Section:** §6 "Dates are estimates" vs §7 Recovery example and §4 minimum-Δ sizing; §3 Versioning.
**Scenario:** §6 now converts durations at 9 min/block, so the 10-year horizon is
584,000 blocks. The §7 example still says e_hi = 19 (the 10-min answer, 525,600);
at 9 min it is 21. If one implementation's guardrail follows §6 and the heir's
`export` is validated against the §7 example as a vector (or a port keeps 600 s),
the owner at tip 900,000 is allowed to fund epoch 20 (deadline 1,478,160 ≤
1,484,000) while the heir's default scan stops at 19: silent miss. The same split
arises across tool versions, because the horizon default and the block-time
conversion are not in §3's frozen list, yet the owner's guardrail and the heir's
default range must agree on them for the coverage guarantee to hold.
**Fix:** Recompute the example (e_hi = 21, 22 epochs, 1,408 descriptors) and the
floor sizing (581 epochs, 37,184 descriptors); state the year length (365 or
365.25 d); add the default horizon, the 9-min conversion and the e_hi rule to
§3's per-version frozen list.

### SR2-3 — Important — "open" ladder slot misses templates whose `older()` is already below the threshold
**Section:** §6 "Short locks are never handed out by accident".
**Scenario:** A ladder slot is open only when it brings an `older()` *from at or
above* the threshold *to below* it. Template with heir `older(1440)` (~10 days;
`create` warns once about slot 0): slot 14 gives `older(1)`, so the heir can spend
the block after confirmation, yet no slot 1–14 is "open" and `member`/`address`
hand it out without `--open-slot`. That is exactly the harm §6's heading says
cannot happen by accident, and a 10-day reaction window becomes zero.
**Fix:** A ladder slot s ≥ 1 is open when any `older()` in the member is below the
threshold and lower than its slot-0 value.

### SR2-4 — Important — (0, 0) stub refusal has no override and is bypassed by xpub records
**Section:** §2 mk1 binding; §7 `--keys`.
**Scenario (a), blocks an essential path:** the refusal applies to `member` in
every form and names no override (§6's "every refusal names its override" does
not cover §2). An heir whose plates' stubs mismatch — e.g. the owner ran every
verb with `[fp/path]xpub` records and later minted mk1 with a wrong stub — finds
the funds via `export` (warning only) but cannot get `member --as policy|descriptor`
to register the policy on a hardware signer and spend. RC-8's fix asked that keys
that seat never be refused; the fold went the other way without an escape.
**Scenario (b), refusal that cannot fire:** `--keys` accepts xpub records, which
carry no stub, so FS-7's wrong-account case passes silently whenever the owner
uses records instead of plates.
**Fix:** Give the refusal an override (e.g. `--accept-stub-mismatch`) that prints
the member the stubs do match, if any. When keys come as records, `member` and
`address` print "keys not checked against plates; verify with `mr verify` and
the mk1 cards before funding" (or require one mk1 card per key once plates exist).

### SR2-5 — Minor — receive-oriented refusals fire on spend/migration/heir uses of `member`
**Section:** §6 deadlines, open slots, horizon; §7 `member`, `upgrade`.
**Scenario:** Migrating a relict before its deadline, or an heir registering a
found member's policy, needs `member --as policy`; the deadline has passed or is
within `--lead` by construction, so the verb refuses and prints a receive
warning. Overrides exist, so nothing is blocked, but the message misdirects at the
moment of urgency. `upgrade` does not say which member its deadline check applies
to; if (0, 0), upgrading a live md1 near its deadline — the moment upgrade is most
needed — refuses, and `--accept-deadline` is missing from `upgrade`'s signature.
`current` also lacks `--beyond-horizon` in its signature though §6 applies it.
**Fix:** Add `member --for-spend` (skips receive guardrails, prints "not for
receiving"); state that create/upgrade check the first receivable epoch, not
(0, 0); add the missing flags to the signatures.

### SR2-6 — Minor — undefined e_k for one kind in a mixed set
**Section:** §7 Recovery Default.
**Scenario:** Mixed height/time template near the 2038 end: no time epoch lies
beyond the horizon, so e_time is undefined. "e_hi is the largest e_k" read as the
max over defined e_k gives e_height, which can be below an epoch the owner funded
because its time deadline was within the horizon. The owner's "earliest deadline"
across kinds also needs an unstated unit conversion.
**Fix:** "An undefined e_k counts as the last valid epoch"; state the owner's
horizon test per kind (allowed if any kind's deadline is within the horizon).

### SR2-7 — Minor — `address` does not print the set id (FS-3 residue)
**Fix:** `address` prints the set id like `member` and `export`.

### SR2-8 — Minor — mandatory sibling question has no honest path to re-issue or to a new set
**Section:** §7 `create`/`upgrade`; §7 `current` "move to a new set".
**Scenario:** Re-issuing an unfunded card (wrong Δ caught before engraving), or
`current`'s "move to a new set" at a time set's end, collides with the old card
on the same keys; the only way through is a false `--no-existing-sets`, which
recreates FS-3's two-cards situation. "Any key matches" also refuses a shared
heir/cosigner key across otherwise distinct sets.
**Fix:** `current`'s end-of-set message says a new set needs a new account and new
mk1 plates; add `--supersedes <mr1>` for an unfunded card, printing that the old
card must be destroyed.

### SR2-9 — Minor — dates for a height need an anchor the spec does not give
**Section:** §6 dates, §7 `export` "epoch range with dates".
**Fix:** Name the anchor (e.g. the given tip = "now" for relative dates, or a
hard-coded checkpoint height/date) so a stale or mistyped heir `--height` is
visible.

### SR2-10 — Nit — slots 15–31 always trip the deadline refusal
Every open member has `after(1)`, so it needs both `--open-slot` and
`--accept-deadline`. Harmless double gating; say so, or exempt minimum-valued
locks from the deadline check since `--open-slot` already covers them.
