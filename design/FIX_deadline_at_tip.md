# FIX: a height deadline equal to the tip is past (ruling R2 (a), Brian 2026-11-19)

Author: Claude Opus 5.5 (`claude-opus-5-5`), implementer, 2026-11-19.

Decision source: Brian 2026-11-19, ruling R2 option (a), as recorded in
refugium-wallet `design/PLAN_screens_plan.md` "Rulings owed" R2 (rw `plan/screens-plan` 7500298, L88) and argued in
the coordinator's `agent-reports/architect-screens-plan-r1-r5.md` "## R2" (from L29): "mr changes so a height
deadline equal to the tip is reached and past (`v <= now` for heights); time locks keep `v < now`". With it, H minus
the tip's height is 1 or more for every epoch inside the lead, so no caller passes `blocks_wait_text` less than 1.

Base: mr `origin/master` 4bb56341 (Rust 1.85.0). Line numbers are in the files as they stand there. Toolkit
`origin/master` 5afbdf4b for the manual.

Small-fix track: no flag, type, command or new text is added; which existing text prints at one boundary changes.
**Class: funds-path, class B.** The change decides when an epoch is past: the first receivable epoch at
`--min-lead 0` moves one epoch later when a height deadline equals the tip, and the deadline guardrail refuses a
hand-out it used to pass. A wrong boundary either hands out an address whose heir path already spends in the next
block, or refuses a still-safe one.

**Status: section 8's three points are ruled: Q1 (a) by Brian (2026-11-19), Q2 (b) and Q3 (b) by the architect
(coordinator `agent-reports/architect-mr-deadline-tip.md`, 2026-11-19). Sections 1 to 7 include the three rulings
(sites S3 to S5); the build may proceed.**

## 0. What changes for the holder

Consensus (Core `consensus/tx_verify.cpp` `IsFinalTx`: final when `nLockTime < nBlockHeight`, with
`nBlockHeight` the tip's height + 1, `validation.cpp`): an `after(H)` path spends in the next block once the tip's
height is H. So at tip height H:

- `mr address` / `mr member` (hand-out) of a member whose height lock is H now refuses under every lead,
  `--min-lead 0` included, with the existing line `mr: deadline: height <H> (reached): already past` (exit 1,
  `--accept-deadline` lifts it as before). Before: under `--min-lead 0` it handed out (exit 0, the line
  `deadline: height <H> (reached)`); under a positive lead it refused with `…: closer than --min-lead to the tip`.
- `api::first_receivable_epoch` (and every verb that hands out at the first receivable epoch: `create`, `upgrade`'s
  slot rows, `export`, the hand-out reads) skips that epoch under `min_lead` 0: it answers the next one.
- Time locks: unchanged. A time deadline equal to `--time` (the tip's median time past) is not yet final (BIP 113:
  `nLockTime` must be below the MTP), so it still passes under `--min-lead 0` and is "closer than --min-lead" under a
  positive lead; one second before `--time` is "already past".

## 1. Sites (every place mr compares an absolute lock with the tip; origin/master 4bb56341)

Found by `grep -rn 'tip\.height\|\.height <\|<= tip\|< tip\|> tip\|>= tip' crates/*/src` (76 hits) plus the
callers of `try_first_receivable_epoch` and `lead.blocks`; each hit read.

### 1a. Changed by this FIX (they treat a height lock equal to the tip as not past)

| Site | Code at 4bb56341 | Change |
|---|---|---|
| S1 `crates/mr-codec/src/guard.rs:2385` `deadline_verdict` | `let line = if v < now {` → "already past" | a height lock is past when `v <= now`; a time lock keeps `v < now`. Its doc comment L2333-2341 ("so at lead 0 a lock exactly at the tip passes (not yet past there); … one at the tip under a positive lead is "closer than --min-lead"") is rewritten to the new rule. |
| S2 `crates/mr-codec/src/eval.rs:981-993` `try_first_receivable_epoch` | height target = `tip.height + lead.blocks`; "Smallest e with A + e·Δ ≥ target" (L988) | for the height kind the target is `tip.height + max(lead.blocks, 1)` (a height deadline must be at least the lead after the tip **and** above it); the time kind unchanged. Its doc comment L963-967 says so. Through S2 every caller moves with it: `api.rs:302`, `app/address.rs:302-319`, `handout.rs:780`, `guard.rs:659, 980, 1026, 1139, 1154, 2003, 2154, 2285`, `kits.rs:2010, 4766`, `kits/refuges.rs:213`, `app/create.rs:2662, 2740`, `app/create/policy.rs:120, 147`, `plan_analysis/normalize.rs:725`. |
| S3 `crates/mr-codec/src/app/create/uprun.rs:787-799` `deadline_lines` (Q1 (a), Brian 2026-11-19) | rewrites a height line at the tip ending ": closer than --min-lead to the tip" to ": past (spends in the next block)" when the sweep says "now"; after S1 that line ends ": already past" | the rewrite strips ": already past" instead, under every lead, `--min-lead 0` included; the sweep and at-tip conditions unchanged; its comment names E90. |
| S4 `crates/mr-codec/src/current.rs:232-240` `lead_of` (Q2 (b)) | a height lock's lead is `(v − tip) × 540 s`, so one equal to the tip meets lead 0 | a height lock at or below the tip is past and meets no lead: its lead is `(v − tip) × 540 s − 1` when `v ≤ tip`; `Slot::first`, `Slot::lead` and the refusals follow unchanged (a past lock's lead is below 0, so "this slot ends …" and the scan refusal's "(the longest is none)" read as for any lead below `--min-lead`). Time locks unchanged. |
| S5 `crates/mr-codec/src/guard.rs:3712-3724` `last_tip` (Q3 (b)) | a height lock's last hand-out tip is `v − lead.blocks`, which is v itself under `--min-lead 0`, a tip S1 refuses | `v − max(lead.blocks, 1)`, as S2; time locks keep `v − lead.seconds`; `handout_range` unchanged. |

### 1b. Already `v <= now` for heights (no change; the ruling makes S1 and S2 agree with them)

- `upgrade.rs:757-791` `sweep_00`: `LockKind::Height => v <= now, _ => v < now` (errata E48 (a)).
- `tip.rs:401` `height_when`: `height <= tip.height` → "reached".
- `current.rs:403, 470, 695, 708`; `spending.rs:268`; `guard.rs:1125, 1870, 2308, 2576, 2744, 3544, 3555`;
  `kits.rs:4786, 5234`; `kits/refuges.rs:886, 939`; `handout.rs:484, 1374`; `lost.rs:1015, 1212`;
  `plan_analysis/paths.rs:97`: a height lock above the tip is unreached / gets a date band; at the tip it is reached.

### 1c. Precondition, not a comparison (no change)

- `hot.rs:671-672` `blocks_wait_text`: `debug_assert!(blocks >= 1, …)`. Its mr callers (`hot.rs:705, 767`,
  `handout.rs:492`) pass `H − tip` only for H above the tip (`handout.rs:484` `h > tip`; `hot.rs:747` `delay <= 0`
  returns "now" first). The rw caller `wait_text(H − blocks)` is the one R2 is about: after S2, o (`min_lead` 0)
  never answers an epoch whose height deadline is at or below the tip, so H − blocks ≥ 1 inside the lead.

### 1d. Compare a height lock with the tip; not decided by R2, ruled in section 8 (now S3 to S5 of 1a)

- Q2 `current.rs:232-237` `lead_of` with `Slot::first` L276-291 (`self.lead(mid)? >= lead`): `mr current
  --lead 0 --min-lead 0` takes a height lock equal to the tip as 0 ahead, so it meets lead 0. Ruled (b): S4.
- Q3 `guard.rs:3712-3724` `last_tip` (hand-out range end, used by `handout_range` L3729-3746): `v − lead.blocks`;
  at `--min-lead 0` that is H itself, the tip at which S1 now refuses. Ruled (b): S5.
- Q1 `app/create/uprun.rs:787-799` `deadline_lines`: rewrites the guardrail's "closer than --min-lead" line of a
  height deadline at the tip to "past (spends in the next block)"; after S1 that line no longer exists. Ruled (a)
  (Brian 2026-11-19): S3.

### 1e. Not changed, checked

- `guard.rs:2185-2199` `worst_tip` (t* = min(tip, D_k(e − 1) − L)): an infimum of the tips at which e is first
  receivable; S2 only makes e receivable earlier (at tip D_k(e − 1) under L = 0), so t* stays a lower bound and is
  now exact at L = 0. No change.
- `guard.rs:2769` `anchor_range_verdict` (`a < now`, both kinds): a height anchor equal to `--height` still passes
  the anchor guardrail. It checks a mistyped anchor (spec §7 `create`: "`D_k(0)` is before the tip or beyond tip +
  the horizon"), not a past deadline; under E90 epoch 0 is then past and S2 skips it, so `create` hands out epoch 1.
  No change (`m9_guard_anchor_range_vs_tip` keeps `at(900_000)` = `Pass`).

## 2. Code delta (what the build writes)

- S1: in `deadline_verdict`, the "already past" test is `v <= now` for `LockKind::Height` and `v < now` otherwise;
  the "closer than --min-lead" branch is unchanged (`v - now < need`). Doc comment per 1a.
- S2: in `try_first_receivable_epoch`, the height kind's lead term is `lead.blocks.max(1)`; the
  `Error::TipLeadOverflow` it builds keeps reporting `lead.blocks` as given (the `lead` field is the caller's lead,
  not the raised one). Doc comment per 1a.
- S3 (Q1 (a)): in `deadline_lines`, `l.strip_suffix(": closer than --min-lead to the tip")` becomes
  `l.strip_suffix(": already past")`; the guard `sweep.as_deref() == Some("now") && head.starts_with(&at_tip)` is
  unchanged, so only a height line at the tip is rewritten (a height below the tip keeps "already past", a time
  line never matches `at_tip`). The comment cites E90.
- S4 (Q2 (b)): in `current.rs` `lead_of`, the height arm is
  `let b = i128::from(v) - i128::from(tip.height); b * i128::from(DATE_SECONDS_PER_BLOCK) - i128::from(b <= 0)`,
  with the comment "A height lock at or below the tip is past (E90): it meets no lead, 0 included." No other
  `current` code changes. The module doc (L8-13) gains: "a height lock at or below the tip is past and meets no
  lead (E90)".
- S5 (Q3 (b)): in `guard.rs` `last_tip`, the height arm is `height_on(axis, v - i128::from(lead.blocks.max(1)),
  tip)`; its doc comment: "the earliest of its absolute locks (other than `open`'s) less the lead, a height lock
  less at least one block (E90), converted at 600 s per block".
- Nothing else.

The scratch tree used for section 5 applied exactly S1 (a `match l.kind { LockKind::Height => v <= now, _ => v < now }`)
and S2 (`lead.blocks.max(1)` in the height arm).

## 3. Spec delta (exact texts; matched ignoring line breaks and runs of white space)

### 3.1 `design/SPEC_refugium_mr1.md` §5, L13594-13597

Old: "The **first receivable epoch**, at a given tip, is the smallest e whose deadlines `D_k(e)`, for every kind the
header carries whose `D_k(e)` is in range, are all at least `--min-lead` after the tip (per kind, as validity is)."

New: "The **first receivable epoch**, at a given tip, is the smallest e whose deadlines `D_k(e)`, for every kind the
header carries whose `D_k(e)` is in range, are all at least `--min-lead` after the tip and not past (§6 *Ranges and
bounds*: a height deadline at or below `--height` is past) (per kind, as validity is; E90)."

### 3.2 §6 *Ranges and bounds*, L26690-26704

Old: "A lock at least `--min-lead` after the tip passes, so under `--min-lead 0` a lock exactly at the tip passes (it
is not yet past at the tip); one before the tip is "already past", and one at the tip under a positive lead is closer
than `--min-lead` (*default*, E36, r50 I-1). "At the tip" compares the lock with the tip as given: a height lock with
`--height`, a time lock with `--time` (the tip's median time past). A height lock equal to `--height` is final in the
next block; a time lock equal to `--time` is not yet final there (BIP 113, §7a: `nLockTime` must be below the tip's
median time past) and becomes final once a later block's median time past exceeds it. These rules and the
opening-time tests compare lock values with deposits on the tip's axis and do not model that finality lag, so no
verdict or vector outcome depends on it (r51 N-2), except `upgrade`'s sweep message, which counts a height deadline
at the tip as past ("Deadlines are checked …", above; *default*, E48)."

New: "A lock at least `--min-lead` after the tip that is not past passes. A height lock at or below `--height` is
"already past" under every lead, `--min-lead 0` included: it is final in the next block (ruling R2, Brian
2026-11-19; E90). A time lock before `--time` is "already past"; one equal to `--time` passes under `--min-lead 0`
and is closer than `--min-lead` under a positive lead, since it is not yet final there (BIP 113, §7a: `nLockTime`
must be below the tip's median time past) and becomes final once a later block's median time past exceeds it
(*default*, E36, r50 I-1). "At the tip" compares the lock with the tip as given: a height lock with `--height`, a
time lock with `--time` (the tip's median time past). The deadline guardrail, the first receivable epoch (§5) and
`upgrade`'s sweep message ("Deadlines are checked …", above; E48) all count a height deadline at the tip as past;
the opening-time tests compare lock values with deposits on the tip's axis and do not model the time lock's
finality lag, so no verdict or vector outcome depends on it (r51 N-2)."

### 3.3 §6 "Deadlines are checked …" (`upgrade`), L26091-26099

Old: "This concerns the sweep message and that (0, 0) line only (E52 R2-50, below): the deadline guardrail's "a lock
exactly at the tip passes" (*Ranges and bounds*, E36, r50 I-1) is unchanged, and keeps its tie rule under
`--min-lead 0`, which an owner choosing lead 0 accepts: a deposit to a member whose height lock equals the tip is
spendable by that path in the next block. The guardrail tests the lead the user asked for, and under `--min-lead 0`
a lock at the tip is the user's choice, while the sweep message only reports what is spendable now (*default*,
E48)."

New: "The deadline guardrail (*Ranges and bounds*) and the first receivable epoch (§5) count a height deadline at
the tip as past in the same way, under every lead (ruling R2, Brian 2026-11-19; E90); a time deadline equal to
`--time` keeps the guardrail's tie rule under `--min-lead 0` (E36, r50 I-1)."

The *Prints* sentence that follows, L26100-26105 (Q1 (a), Brian 2026-11-19):

Old: "where a height deadline equal to the tip, under a positive lead and with the sweep message's "now", reads
"…: past (spends in the next block)" in place of the guardrail's "closer than `--min-lead`", which `member` and
`address` keep (*default*, E52 R2-50);"

New: "where a height deadline equal to the tip, under every lead (`--min-lead 0` included) and with the sweep
message's "now", reads "…: past (spends in the next block)" in place of the guardrail's "already past", which
`member` and `address` keep (*default*, E52 R2-50; E90);"

### 3.4 §16 item 3, L37342-37344

Old: "(E is the least e whose deadlines are all at least the lead after the tip,
`try_first_receivable_epoch`, `crates/mr-codec/src/eval.rs@afac5572:L968`)"

New: "(E is the least e whose deadlines are all at least the lead after the tip and not past, a height deadline
above the tip (E90), `try_first_receivable_epoch`, `crates/mr-codec/src/eval.rs@afac5572:L968`)"

### 3.5 Not changed (time axis or history)

- §5c E36 heir vectors, L15876-15890 ("the first receivable epoch is 1, where the lock is 1,787,000,000, the tip
  itself … a lock at the tip passes the deadline guardrail at lead 0"): a **time** lock; it still holds.
- The quoted review and errata history in the spec's front matter (L1878-1990, L2681-2830): records, not rules.
- L24296-24302 (e_s and `mr current`): changed by Q2, 3.10. L25690-25694 and L26681-26682 (last hand-out tip):
  changed by Q3, 3.11.
- §7 `current` L31964-31968 ("so an epoch `current` answers at `--min-lead` M is one whose deadlines `address`
  accepts at the same M", E51 item 7): not changed; S4 makes it true again at M = 0.

### 3.6 `design/SPEC_ERRATA_mr_v0_1.md`: new entry E90 after E89 (the file's last entry)

Title: `## E90 (erratum): a height deadline equal to the tip is past (ruling R2, Brian 2026-11-19)`

Body: "§5 (*first receivable epoch*), §6 (*Ranges and bounds*; "Deadlines are checked …" and its *Prints*; "Rows
keep the order of paths"), §7 (`current`; the triage's e_s), §16 item 3, API §3.10 (its value; the `api_first_epoch_min_lead`
value row and the three sweep rows' refusals). Core takes a height `nLockTime` below the next block's height as final
(`IsFinalTx`), so an `after(H)` path spends in the next block once the tip's height is H. E36 (2) and r50 I-1 let a
height deadline equal to `--height` pass the deadline guardrail under `--min-lead 0` and be "closer than
--min-lead" under a positive lead, and the first receivable epoch at lead 0 admitted it; E48 (a) already counted it
as past for `upgrade`'s sweep. Now the guardrail refuses it as "already past" under every lead and the first
receivable epoch skips it; a time deadline keeps E36's rule (BIP 113: a time lock equal to the tip's median time
past is not yet final). Ruling R2 option (a), Brian 2026-11-19 (refugium-wallet screens plan: a deposit epoch's
wait is then at least 1 block)."

Body, second paragraph: "With it, so that no command answers or hands out what another refuses as past (Q2 (b),
Q3 (b), architect 2026-11-19; Q1 (a), Brian 2026-11-19): `mr current` counts a height lock at or below `--height`
as past and meeting no lead, `--lead 0 --min-lead 0` included; a wallet's last hand-out tip is a height lock less
at least one block; and `upgrade`'s (0, 0) line for a height deadline at the tip, with the sweep's "now", reads
"past (spends in the next block)" in place of the guardrail's "already past" under every lead."

### 3.7 `design/SPEC_mr_codec_api.md` §3.10

- Its value, L725-726, old: "`Some(e)`: e is the smallest epoch whose deadlines `D_k(e)` are all at least `min_lead`
  after the tip (spec §5:" New: "`Some(e)`: e is the smallest epoch whose deadlines `D_k(e)` are all at least
  `min_lead` after the tip and not past, a height deadline above the tip (spec §5, E90:".
- Value row L997, old: ``| `api_first_epoch_min_lead` | A | `None` | 1260000 | 2352268800 | 0 | `Some(0)` | exit 0, "member (0, 0): chain 0, receive chain; shape 0 (id e147e6c5)" | — |``
  New: ``| `api_first_epoch_min_lead` | A | `None` | 1260000 | 2352268800 | 0 | `Some(1)` | exit 0, "member (1, 0): chain 66, receive chain; shape 0 (id e147e6c5)" | exit 1, "mr: deadline: height 1,260,000 (reached): already past" |``
- Test list L1196, old: "with 0, `Some(0)` at 1,260,000 (the deadline at the tip) and `Some(1)` at 1,260,001."
  New: "with 0, `Some(1)` at 1,260,000 (the deadline at the tip is past, E90) and at 1,260,001."
- Value rows L970, L980, L989 (A at 1,260,000; C at 382,561; B at 435,120; default lead): the last column's
  `(reached): closer than --min-lead to the tip"` becomes `(reached): already past"` (the deadline equals the tip).
- Coverage row L1235, old: "0 at 1,260,000 `Some(0)`, at 1,260,001 `Some(1)`"; new: "0 at 1,260,000 and at 1,260,001 `Some(1)` (E90)".
- L1127-1128: re-point both quotes (`crates/mr-codec/src/guard.rs:2387` and `:2390`) to the lines S1 leaves them on.

### 3.8 TRACE (`design/TRACE_mr_v0_1.md`)

- L2026 (`m9_guard_deadline_lock_at_tip`): quote becomes "A height lock at or below `--height` is "already past"
  under every lead" (in 3.2's new text); description: "the deadline guardrail at the tip (E90, ruling R2): a height
  lock at or below `--height` is already past under every lead, `--min-lead 0` included, and the first receivable
  epoch at lead 0 skips it; a time lock equal to `--time` passes under `--min-lead 0`, is closer than --min-lead
  under a positive lead, and one second before `--time` is already past".
- L1044 (`m9_guard_deadline`): append "; E90: `after(1260000)` at tip 1,260,000 under the 30-day lead reads
  "already past" again".
- L7928 (`api_first_epoch_min_lead`): "0 at 1,260,000 and 1,260,001 `Some(1)` (E90)".
- L3697 (`jf2_50_upgrade_at_deadline_says_past`, Q1 (a)): quote unchanged; description becomes "(E52 R2-50, E48
  (a), E90) `upgrade`'s (0, 0) block says a height deadline at the tip is "past (spends in the next block)" beside
  the sweep message, in place of the guardrail's "already past"; one block ahead keeps "closer than --min-lead"".
- L1789 (`m9_guard_readings_ranges_bounds`, Q3 (b)): the description gains "; under `--min-lead 0` a height
  lock's last hand-out tip is the block before it (LONG_SLEEP shift:+1 at e = 0: 1,259,999, E90)".
- New row after L1415 (Q2 (b)): ``| §7 current | L8418 | "a height lock at or below `--height` is past and meets
  no lead" | (E90) `current --lead 0 --min-lead 0` on OH at tip 1,260,000 answers epoch 1, not epoch 0 whose lock
  is the tip; at 1,259,999 epoch 0; a time lock equal to `--time` still meets lead 0 | A | E90 |
  m11_current_height_lock_at_tip_past |  |``. `scripts/trace-runs-rows.txt` gains
  `["m11_current_height_lock_at_tip_past", "not printed"]` (the advisory check flags the row by its hint word
  "lead"; the row is about the epoch `current` answers, no command `mr` prints).
- `scripts/trace-quote-allowlist.txt`: gains no line (the only stranded quote, L2026's, is rewritten). The
  trace-runs allowlist gains and loses no line; the rows list gains that one line.

### 3.9 Toolkit manual (`docs/manual/src/40-cli-reference/45-mr.md`, toolkit 5afbdf4b)

L4759 (`upgrade`, Q1 (a)), old: "(the (0, 0) block reads ``deadline: height 320,000 (reached): past (spends in the
next block)``, not "closer than --min-lead")"; new: "(the (0, 0) block reads ``deadline: height 320,000 (reached):
past (spends in the next block)`` in place of the guardrail's "already past", under every `--min-lead`)". No other
manual line states the guardrail's tie, `current`'s tie or the last hand-out tip at lead 0 (grep "at the tip",
"already past", "min-lead 0", "lead 0" in that file). The manual changes, so the toolkit manual PR merges first and
`ci/toolkit-manual.rev` is bumped to its merge (lockstep rule).

### 3.10 Q2 (b): `mr current` (§7) and the triage's e_s (§6)

§7 `current`, L31955-31956. Old: "a height lock meets L when it is at least ⌈L / 540 s⌉ blocks (9 minutes each)
past the tip." New: "a height lock meets L when it is at least ⌈L / 540 s⌉ blocks (9 minutes each) past the tip
and above it: a height lock at or below `--height` is past and meets no lead, `--lead 0 --min-lead 0` included, as
the deadline guardrail refuses it (*Ranges and bounds*, E90)."

L24300-24302. Old: "e_s is not `mr current`'s epoch, which never answers below `--min-lead` and, with
`--min-lead 0`, takes a lock equal to the tip as still ahead;" New: "e_s is not `mr current`'s epoch, which never
answers below `--min-lead` and, with `--min-lead 0`, takes a time lock equal to the tip as still ahead (a height
lock equal to the tip it counts as past, E90);"

### 3.11 Q3 (b): the last hand-out tip (§6)

"Rows keep the order of paths", L25692-25694. Old: "a wallet's last hand-out tip is the last tip at which each of
its absolute locks, other than those `open` set, is at least `--min-lead` after t, and a wallet with no such
absolute lock has none." New: "a wallet's last hand-out tip is the last tip at which each of its absolute locks,
other than those `open` set, is at least `--min-lead` after t and not past (a height lock above t, E90), and a
wallet with no such absolute lock has none."

*Ranges and bounds*, L26681-26682. Old: "A wallet's last hand-out tip is its earliest absolute lock that `open`
did not set, less `--min-lead`;" New: "A wallet's last hand-out tip is its earliest absolute lock that `open` did
not set, less `--min-lead`, and a height lock less at least one block (under `--min-lead 0` the block before it,
where the deadline guardrail still passes; E90);"

## 4. Vectors that regenerate (`mr vectors --out DIR`, `corpus_m9.rs:458-500`)

- `crates/mr-codec/tests/vectors/m9_guard_vec_deadline_at_tip_lead0.json`: the height case becomes
  `"outcome": "refuse"`, line `deadline: height 1,260,000 (reached): already past`; the time case is unchanged
  (pass).
- `m9_guard_vec_deadline_at_tip_lead30.json`: the height case's line becomes `…(reached): already past` (still
  refuse); the time case is unchanged (closer than --min-lead).
- `m9_guard_vec_deadline_before_tip.json`: unchanged.
The vector names stay (they are TRACE ids); their manifest entries are unchanged.

## 5. RED rows (each run on origin/master 4bb56341 with the test change below applied as a scratch change; output pasted)

Command (one run, all four rows):

```
cargo nextest run --locked -p mr-codec -E 'test(/(^|::)(m9_guard_deadline|m9_guard_deadline_lock_at_tip|api_first_epoch_min_lead|api_first_epoch_time_lock)$/)' --no-fail-fast
```

- **R1 (S1, positive lead)** `m9_guard_deadline`: at tip 1,260,000 under L30, `after(1260000)` (member (0, 0) of
  OWNER_HEIR `keep shift:+1`) reads exactly `deadline: height 1,260,000 (reached): already past` (was: ends with
  "closer than --min-lead to the tip"). RED, for the stated reason:
  `FAIL m9_guard::m9_guard_deadline` … `panicked at crates/mr-codec/tests/m9_guard.rs:2375:5:`
  `["deadline: height 1,260,000 (reached): closer than --min-lead to the tip"]`
- **R2 (S1 at lead 0, and S2 through the chain)** `m9_guard_deadline_lock_at_tip`: at tip 1,260,000 under L0 the
  verdict is `Refuse`, flag `--accept-deadline`, one line `deadline: height 1,260,000 (reached): already past`;
  under L30 at the tip it is "already past" (`past`, was `closer`); the chain case: OWNER_HEIR, Δ 52,560, tip
  1,312,560, L0: `try_first_receivable_epoch` = `Some(2)` (was `Some(1)`), `deadline_verdict(e = 1)` refuses with
  `deadline: height 1,312,560 (reached): already past`, and at tip 1,312,559 the first receivable epoch is still
  `Some(1)`. Every time-axis assertion of this test is unchanged. RED, for the stated reason:
  `FAIL m9_guard::m9_guard_deadline_lock_at_tip` … `panicked at crates/mr-codec/tests/m9_guard.rs:2434:5:`
  `left: Pass` / `right: Refuse` (the L0 verdict at the tip).
- **R3 (S2 through the API and `mr address`)** `api_first_epoch_min_lead`: its third row becomes A, tip
  (1,260,000, 2,352,268,800), `min_lead` 0, value `Some(1)`, member `member (1, 0): chain 66, receive chain; shape 0
  (id e147e6c5)`, below `Refused("mr: deadline: height 1,260,000 (reached): already past")`. RED:
  `FAIL api_first_epoch::api_first_epoch_min_lead` … `panicked at crates/mr-codec/tests/api_first_epoch.rs:298:5:`
  `20ff6d4daf365b43 None at 1260000/2352268800` `left: Some(0)` `right: Some(1)`.
- **R3-spec (the same row through the spec gate)** with 3.7's value row applied:
  `bash scripts/api-first-epoch-spec-gate.sh` → `FAIL value `api_first_epoch_min_lead` A shape=`None` h=1260000
  min_lead=0: at 0: exit 0, expected exit 1, "mr: deadline: height 1,260,000 (reached): already past"`. (The gate
  also prints 14 `FAIL quote …` lines on unmodified origin/master, stale code quotes outside this change; the gate
  is not in CI. With the row edit it prints 15 FAIL lines: those 14 plus this one.)
- **R4 (time control, `v < now` unchanged)**: `api_first_epoch_time_lock` (T at height 335,000: `Some(0)` at time
  1,797,408,000, `Some(1)` at 1,797,408,001) PASSES in the same run, unchanged; and the unmodified
  `m9_guard_deadline_lock_at_tip` and `m13b_fold_r2_sweep_time_before_tip_only` PASS on origin/master
  (`cargo nextest run --locked --workspace -E 'test(/(^|::)(m9_guard_deadline_lock_at_tip|m13b_fold_r2_sweep_time_before_tip_only|jf2_50_upgrade_at_deadline_says_past)$/)'`
  → `3 tests run: 3 passed`): a time lock equal to `--time` passes under L0, is closer under L30, is past one second
  later, and `try_first_receivable_epoch` at tip time 1,787,000,000, Δ 87,000,000 s, L0 stays `Some(1)`. Those
  time assertions stay word for word in R2's changed test, so GREEN re-proves them.

Summary line of the run: `4 tests run: 1 passed, 3 failed, 1328 skipped`.

Rows added by section 8's rulings (architect, run on 8a31d1fa2 = 4bb56341's code with only the test change below
applied; GREEN with S1 to S5 applied):

```
cargo nextest run --locked --workspace -E 'test(/(^|::)(m11_current_height_lock_at_tip_past|m9_guard_readings_ranges_bounds)$/)' --no-fail-fast
```

- **R5 (S4, Q2 (b))** new test `m11_current_height_lock_at_tip_past`, appended to `crates/mr-cli/tests/m11_current.rs`:

```rust
/// Spec §7 `current` (E90, ruling R2): a height lock at or below `--height`
/// is past and meets no lead, `--lead 0 --min-lead 0` included, so
/// `current` never answers an epoch `address --min-lead 0` refuses as past;
/// a time lock equal to `--time` still meets lead 0 (BIP 113).
#[test]
fn m11_current_height_lock_at_tip_past() {
    let zero = ["--lead", "0", "--min-lead", "0"];
    let fx = Fx::new(OH);
    // At tip 1,260,000 = D(0), epoch 0's lock is past: epoch 1 (1,312,560).
    answer(&current_at(&fx, (1_260_000, TIP.1), &zero), 0, 1);
    // One block earlier, epoch 0's lock is one block ahead: it meets lead 0.
    answer(&current_at(&fx, (1_259_999, TIP.1), &zero), 0, 0);
    // A time lock equal to `--time` meets lead 0 (unchanged).
    answer(&current_at(&time_card(), (TIP.0, 1_950_000_000), &zero), 0, 0);
}
```

  RED: `FAIL m11_current::m11_current_height_lock_at_tip_past` … `panicked at crates/mr-cli/tests/m11_current.rs:97:5:`
  `missing "slot 0: epoch 1\n" in:` `slot 0: epoch 0`. GREEN with S4 (full-suite run with S1, S2, S4, S5: PASS).
- **R6 (S5, Q3 (b))** in `m9_guard_readings_ranges_bounds`, directly after
  `assert_eq!(inv[0].deposits.1, 1_255_680);`:

```rust
    // Under `--min-lead 0` a height lock's last hand-out tip is the block
    // before it, where the guardrail still passes (E90: at the lock it is
    // past): slot 0's D − 1 = 1,259,999.
    let inv = guard::reorder_at(&e, 0, 1, tip(900_000), Lead::from_days(0)).unwrap();
    assert_eq!(inv[0].deposits.1, 1_259_999);
```

  RED: `FAIL m9_guard::m9_guard_readings_ranges_bounds` … `panicked at crates/mr-codec/tests/m9_guard.rs:3793:5:`
  `left: 1260000` `right: 1259999`. GREEN with S5: in the full-suite run (S1, S2, S4, S5) the test fails only at
  L3881, section 6's own S1 assertion (L3876 + the 5 lines above), past L3793.
- **Q1 (a), S3**: no new row; `jf2_50_upgrade_at_deadline_says_past` is unchanged and is S3's RED (section 6: it
  fails with S1 alone) and GREEN.

## 6. Tests that change (those that fail on a tree with S1 and S2 applied; names unchanged)

Full suite on the scratch tree (S1 + S2 only), `cargo nextest run --locked --workspace --all-targets --all-features
--no-fail-fast` (output kept outside the repo):
`Summary [ 480.615s] 5043 tests run: 5031 passed (26 slow), 12 failed, 34 skipped`. The 12, and what each becomes, then a 13th that fails only once section 4's vectors are written:

| Test (file:line of the first failing assertion) | Failure on the scratch tree | The change |
|---|---|---|
| `m9_guard_deadline` (`m9_guard.rs:2375`) | `["deadline: height 1,260,000 (reached): closer than --min-lead to the tip"]` | R1 |
| `m9_guard_deadline_lock_at_tip` (`m9_guard.rs:2434`) | `left: Pass` `right: Refuse` (the test as on master expects Pass) | R2; its doc comment (L2410-2416) says the new rule |
| `api_first_epoch_min_lead` (`api_first_epoch.rs:298`) | `left: Some(1)` `right: Some(0)` | R3 |
| `api_first_epoch_one_refuge_sweep` (`api_first_epoch.rs:315`) | A at 1,260,000, default lead: at `Some(0)` the refusal is `mr: deadline: height 1,260,000 (reached): already past` | the row's `Below::Refused` line becomes that line; spec value row L970 likewise (3.7) |
| `api_first_epoch_late_start_sweep` (`api_first_epoch.rs:315`) | C at 382,561: `mr: deadline: height 382,561 (reached): already past` | the same; spec value row L980 |
| `api_first_epoch_second_refuge_sweep` (`api_first_epoch.rs:315`) | B at 435,120: `mr: deadline: height 435,120 (reached): already past` | the same; spec value row L989 |
| `m3_eval_first_receivable_epoch` (`m3_eval.rs:966`) | two kinds, tip height 900,000 + 20·52,560 = D_height(20), lead 0: `left: Some(21)` `right: Some(20)` | the expected value becomes `Some(21)`, with the comment "the height deadline at the tip is past (E90)"; the doc comment's quote (L937-939) becomes 3.1's new text |
| `m9_guard_readings_ranges_bounds` (`m9_guard.rs:3876`) | `["deadline: height 1,260,000 (reached): already past"]` `left: Refuse` `right: Pass` | at tip 1,260,000 under lead 0 the outcome is `Refuse` with that line; under L30 the line ends "): already past" (was "closer"); the comment L3861-3863 says the new rule |
| `w14s2_plan_timing` (`w14s2_plan.rs:1896`) | `left: [Height { block: 1302660, reached: false }]` `right: [Height { block: 1250100, reached: true }]` | at tip 1,250,100 under `min_lead_days` 0 the plan's epoch is now 1 (its lock 1,302,660, unreached); the expected value becomes that: the expected conditions become `[PlanCondition::Height { block: 1_302_660, reached: false }]` and L1903's `assert!(…opens.is_empty())` becomes `assert_eq!(known(&result.refuges[0].paths)[0].opens, vec![Opens::Band { block: 1_302_660, early: "2027-12-28".into(), late: "2028-02-02".into() }])`; its comment says the height deadline at the tip is past (E90), so the plan answers epoch 1 |
| `w14s1_hdr_cards_unchanged_at_31_or_less` (`w14s1_codec.rs:811`) | after section 4's regeneration, `left: "f105ce71290f9ccbb06c85fe70ce0b1fff311fb59edb7726d330224f37e46252"` `right: "b74eb821…"` | a `const E90: [&str; 2]` of `m9_guard_vec_deadline_at_tip_lead0.json` and `m9_guard_vec_deadline_at_tip_lead30.json`, left out of the hash and added to the STAGE2/E88 guard loop as E88's are; `names.len()` 409 → 407; `BASE` becomes `88a97fba1ca79d010527d460d44c9bbb6dca4b679e214dc0c1474a91c06592ed` (the same rule's hash with the two left out: the same over 4bb56341's vectors and the regenerated ones) |
| `jf2_50_upgrade_at_deadline_says_past` (`jf2_items.rs:3654`) | the (0, 0) line is `  deadline: height 1,000,000 (reached): already past` | unchanged: S3 (Q1 (a)) restores its line |
| `m9_corpus_committed` (`m9_cost.rs:493`) and `corpus_drift_gate` (`m1_cli.rs:110`) | `m9_guard_vec_deadline_at_tip_lead0.json drifted; rerun \`mr vectors --out\`` | the vectors of section 4 regenerate; R2's vector loop (L2495-2519) expects, per vector, the height case's outcome and line end and the time case's separately (`at_tip_lead0`: height refuse "): already past", time pass ")"; `before_tip`: both refuse "): already past"; `at_tip_lead30`: height refuse "): already past", time refuse "): closer than --min-lead to the tip") |

The TRACE descriptions of these rows that state the old values (3.8, and the `m3_eval_first_receivable_epoch`, `m9_guard_readings_ranges_bounds` and `w14s2_plan_timing` rows where they quote a value) are updated with them; no TRACE quote other than L2026's is stranded (checked: `python3 scripts/trace-quote-check.py` with 3.1 and 3.2's first sentences applied reports one new miss, "TRACE L2026 m9_guard_deadline_lock_at_tip: not in the spec").)

## 7. Spec-sentence to row coverage map

| Sentence (new text) | Rows |
|---|---|
| 3.1 §5 "and not past … a height deadline at or below `--height` is past" | R2 (chain: `Some(2)` at 1,312,560), R3, R3-spec |
| 3.2 "A height lock at or below `--height` is "already past" under every lead, `--min-lead 0` included" | R1 (L30), R2 (L0) |
| 3.2 "A time lock … equal to `--time` passes under `--min-lead 0` and is closer … under a positive lead" | R4 |
| 3.3 guardrail and first receivable epoch count it as past; time keeps the tie | R1, R2, R4 |
| 3.4 §16 item 3 "and not past, a height deadline above the tip" | R2 (the same function) |
| 3.6 E90 | gate: title present, spec text names E90 |
| 3.7 API value row | R3, R3-spec |
| 3.3 *Prints* "under every lead … in place of the guardrail's "already past"" (Q1 (a)) | `jf2_50_upgrade_at_deadline_says_past` |
| 3.10 §7 `current` "a height lock at or below `--height` is past and meets no lead" (Q2 (b)) | R5 |
| 3.10 L24300-24302 e_s vs `current` | none (a contrast note; R5 runs its `current` half) |
| 3.11 both last-hand-out-tip sentences (Q3 (b)) | R6 |

## 8. Points the ruling does not decide (STOP; the coordinator or Brian rules)

- **Q1 `upgrade`'s (0, 0) line at the tip (printed text; blocks GREEN).** `uprun.rs:787-799` turns the guardrail's
  `deadline: height <tip> (…): closer than --min-lead to the tip` into `  deadline: height <tip> (…): past (spends in
  the next block)` when the sweep says "now" (E52 R2-50; spec L26100-26105; manual L4757-4760; test
  `jf2_50_upgrade_at_deadline_says_past`, TRACE L3697). After S1 the guardrail line at the tip is `…(reached):
  already past` under every lead, so that rewrite never fires and `upgrade` would print `  deadline: height 1,000,000
  (reached): already past` (the scratch run's only CLI failure, `jf2_50_upgrade_at_deadline_says_past`). Under
  `--min-lead 0` the old line was `  deadline: height <tip> (reached)` with no suffix. Options: (a) keep E52 R2-50's
  text: rewrite a height line at the tip ending ": already past" to ": past (spends in the next block)", under every
  lead, `--min-lead 0` now included (spec and manual reworded to say "in place of the guardrail's "already past""),
  test unchanged; (b) drop the rewrite: `upgrade` prints the guardrail's "already past" like `member` and `address`
  (spec L26100-26105 sentence and manual L4757-4760 rewritten, `jf2_50` asserts the new line, `ci/toolkit-manual.rev`
  bumped); (c) another text.
- **Q2 `mr current --lead 0 --min-lead 0` and a height lock equal to the tip.** `current.rs:232-291` measures a
  height lock's lead as `(v − tip) × 540 s` and answers the first epoch whose lead is at least `--lead`; with
  `--min-lead 0` it answers an epoch whose height lock equals the tip. The spec says so on purpose (L24300-24302:
  "`mr current`'s epoch, which never answers below `--min-lead` and, with `--min-lead 0`, takes a lock equal to the
  tip as still ahead"; J3-OPEN-R1 Q3 option D, L25246-25253). After S1 and S2 that epoch is one `mr address --min-lead
  0` refuses. Options: (a) leave `current` and the spec as they are (the ruling names the deadline guard only);
  (b) make `current` skip a height lock at or below the tip under `--lead 0` too (its refusal texts, which print the
  best lead found, then need a rule for a past lock's lead).
- **Q3 the hand-out range's end at `--min-lead 0`.** Spec §6 L25688-25694 defines a wallet's last hand-out tip as
  "the last tip at which member (e, s) passes the deadline guardrail" and "the last tip at which each of its
  absolute locks … is at least `--min-lead` after t"; *Ranges and bounds* L26681-26682 gives it as "its earliest
  absolute lock that `open` did not set, less `--min-lead`", which `guard.rs:3712-3724` `last_tip` implements. After
  S1, under `--min-lead 0` the last tip at which a height lock H passes is H − 1, not H. Options: (a) leave
  `last_tip` and both spec sentences (the range then includes one deposit tip, H, that the guardrail now refuses:
  the reorder and lock-up window tests may judge one extra deposit); (b) make a height lock's last hand-out tip
  `H − max(lead, 1)` and reword both sentences (no RED row is written yet: section 6's scratch run shows no test
  that depends on it).
- **Rulings (2026-11-19).** Q1: (a), Brian. Q2: (b), architect: §7's E51 item 7 promises that an epoch `current`
  answers at `--min-lead` M is one `address` accepts at M; under (a) that fails at M = 0 for a height lock at the
  tip, and L24300-24302 only records the old tie to tell e_s apart. Rule: a height lock at or below the tip meets
  no lead (S4); a past lock's lead prints as for any lead below `--min-lead` ("none"), so no new refusal text.
  Q3: (b), architect: L25688-25694 defines the last hand-out tip by the guardrail; L26681-26682's formula must
  agree with it after S1, and S5 is S2's `max(lead, 1)`. Neither ruling depends on Q1.

Machine-checked for this document: every RED line in section 5 and every name in section 6 is pasted from a run
on origin/master 4bb56341 (outputs kept outside the repo); every file:line in sections 1 and 3 was read at
4bb56341. Not checked: the new spec texts' wording (review), and that section 8's options are complete.
