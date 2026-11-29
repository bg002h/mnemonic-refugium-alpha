# FUNDS-mr1-r3 — funds-safety / adversarial review of the slot-table redesign

- **Target:** `design/SPEC_refugium_mr1.md` at `0bbb787` (card-carried slot
  table §5a–§5c, presets, seat map + key check; §3/§4/§6/§7/§10 updated).
  Diff reviewed: `git diff 8859307 0bbb787`; whole spec read.
- **Lens:** funds safety / adversarial. Silent-miss paths, early heir access,
  locked-forever funds, seat-map pitfalls, and inconsistencies between the new
  §5 and the untouched text.
- **Date:** 2026-09-27. **Reviewer:** independent agent (Claude Opus), not the
  author.
- **Settled, not re-raised:** FUNDS-mr1-r1/r2, SAFETY-RECOVERY-mr1-r2 (tip
  check, stale tip, `--for-spend`, stub override, bindings vs rule, 9-min
  conversion, `export` warn-only tip check, sibling question). Items below are
  either new surface from the redesign or places where it reopens a settled
  fix.
- **Checked against source:** md-codec `compute_wallet_policy_id`
  (`crates/md-codec/src/identity.rs`) hashes a presence byte plus the
  fingerprint bytes per `@N` record when present; `liana_unspendable_xpub`
  (`crates/md-codec/src/nums.rs`) takes the chain code from the tap tree's
  leaf-key occurrences in wire order.
- **Arithmetic:** 10 y = 584,400 blocks at 9 min/block; 180 days = 28,800
  blocks; 30 days = 4,800 blocks.

**Counts: 1 Critical / 10 Important / 12 Minor**

---

## Critical

### FS3-1 — Critical — swap-created and shifted absolute locks escape both the "open" test and the deadline check; an heir can spend immediately with no flag

**Sections:** §5a `swap` to-absolute and `shift`, §6 "Short locks…" and
"Deadlines are checked…", §10 "Long sleep".

**Problem.**
1. §6 calls a member *open* when a row lowers a lock below the threshold "by
   halve, set-wait, open or a to-relative swap", or "moves any absolute
   deadline earlier (shift, open, or a clamp at the minimum)". A
   **to-absolute swap is not listed**. The lock it creates has no slot-0
   absolute counterpart, so "moves a deadline earlier" cannot be evaluated
   for it either.
2. The deadline check tests only "the locks still at their epoch values" and
   excludes "locks an open slot sets to their minimum". A shifted lock
   (`H + (e−j)Δ`) is not at its epoch value. A swap-created lock
   (`D_k(e) − jΔ`, clamped) arguably is not either. On the most natural
   reading, neither kind of lock is checked at all.
3. Clamping at the minimum happens whenever `j > e` for a to-absolute swap,
   or whenever `value − jΔ + eΔ < min_k` for a shift. The resulting
   `after(1)` or `after(500000000)` is open **now**.

**Scenario.** The template is
`or_d(pk(O),or_i(and_v(v:pk(H1),after(950000)),and_v(v:pk(H2),older(52560))))`
with Δ = 52,560 and tip 945,000. `mr current --lead 30d` gives e = 0, because
D(0) = 950,000 is 5,000 blocks (≈31 days) away. Row 1 is `keep keep swap:abs:1`,
a long-sleep-style row whose shift is set wrong. `mr address --epoch 0
--slot 1` gives H2's lock as `after(950000 − 52560) = after(897440)`, which
is already past. The row is not "open" (to-absolute is not in the list), and
the lock is not at an "epoch value", so the deadline check is skipped. No
flag is needed, and H2 can sweep the coins in the next block.

Even with j = 0, the lock becomes `after(950000)`: H2 gets access in 31 days
instead of one year after each deposit confirms. No guardrail fires.

The same hole exists for any `shift` row at the current epoch. `--open-slot`
is required there, but the owner consents to "sooner than the template
allows", not to "spendable now", and the deadline check stays silent.

**Fix.**
- (a) Apply the deadline check to **every effective absolute lock of the
  member** that is not at its kind's minimum, whatever produced it (epoch,
  shift, or swap). Refuse past or `< --min-lead` unless
  `--accept-deadline`.
- (b) A lock at its kind's minimum is acceptable only when the row's `open`
  op put it there. A clamp produced by shift or swap is always refused at
  hand-out (`member`/`address`) unless given a dedicated flag, e.g.
  `--accept-clamped`, which prints "spendable immediately by <keys>".
- (c) Replace the enumerated list in the open definition with a semantic
  one. For each spending path, compute its earliest spend time for a
  deposit confirming at the tip: relative locks from confirmation, absolute
  locks at their value. The member is *open* if any path becomes spendable
  earlier than the same path at slot 0 of the same epoch by more than the
  short-delay threshold, or within the threshold of the tip. This covers
  to-absolute, to-relative, shift, clamps and future ops uniformly.
- (d) `create` refuses (P) a swap or shift whose `j` clamps at epoch
  e_hi(tip) or at the first receivable epoch, unless overridden.

---

## Important

### FS3-2 — Important — the §10 long-sleep flow (`current --lead 10y`) is refused by the horizon guardrail for small Δ, and roughly half the time at the suggested default Δ

**Sections:** §10 "Long sleep", §6 "Members beyond the heir's default scan",
§7 `current`.

**How the numbers work.**
- The guardrail allows e ≤ e_hi computed at tip − 28,800. That e_hi is the
  first epoch with D(e) > tip + 555,600.
- `current --lead 10y` returns the first epoch with D(e) ≥ tip + 584,400.
- The two agree only when no epoch deadline falls in the gap between them,
  (tip + 555,600, tip + 584,400).

**Consequences.**
- For Δ < 28,800 (the §4 minimum is 16,384; the §7 example uses 26,280) an
  epoch deadline always falls in that gap. `current --lead 10y` then always
  refuses, and `current` itself applies the guardrail.
- For the suggested Δ = 65,536 it refuses with probability ≈ 28,800/65,536
  ≈ 44 %.
- On a shifted long-sleep slot (`current --slot S`), the epoch is j epochs
  further out still.

The documented once-a-decade flow therefore trains owners to pass
`--beyond-horizon`, which is exactly the heir silent-miss path the guardrail
exists to block. (This is the owner ruling "move coins about once a decade
using far epochs".)

**Fix.** Make the recommended lead and the default horizon consistent. One
option is to set the heir's default horizon to lead_max + 180 days + max
shift·Δ + Δ, for example a 12-year default horizon with a documented
"long-sleep lead ≤ 10 y". Another is to have §10 say `--lead 9y` and have
`current` print the largest lead the guardrail admits. In either case the
horizon must be computed from the member's slot-0 epoch, not from the
shifted deadline. Put the chosen pair in the frozen list (§3).

### FS3-3 — Important — "open" misses order inversions and large to-relative conversions

**Sections:** §6 "Short locks", §5a, §10 "shifts keeping the paths in their
original order".

**Problem.** The old ladder provably preserved the order of relative locks.
The new ops do not:

- `set-wait:4320` on the heir branch (30 days, above the 2016-block
  threshold) with the owner's recovery branch at `older(26280)` lets the
  heir spend five months before the owner's backup key can. The row is not
  open.
- A to-relative swap of a 10-year `after()` to `older(4320)` is not open
  (4320 ≥ 2016). Meanwhile, shifting the same deadline by one epoch (≈114
  days earlier) *is* open. The weaker change is flagged and the far larger
  one is not.

§10 relies on the user to "keep the paths in their original order"; nothing
checks it.

**Fix.** Adopt FS3-1(c)'s semantic definition, and add a separate
**reorder** test in `create`: for each row, compute each path's opening time
at the first receivable epoch and at e_hi, and refuse a row that makes a
path open before another path that opened before it at slot 0, unless
`--reorder-slot` is given. List the inversions by key role. A to-relative
swap is open whenever `v` is shorter than the time from the tip to the
deadline it replaces, which is almost always.

### FS3-4 — Important — lock-up rows can leave no migration window, and the lock-up is never re-flagged at hand-out

**Sections:** §6 "Lock-up slots", §7a migration, §10.

**Problem.** `--lockup-slot` is consent given once at `create`, per row. The
"earliest time any path opens" is printed there, but that value depends on
the epoch.

Scenario: a row applies a to-absolute swap, j = 0, to the owner's own
`older()` path (the §6 example). The owner's path then opens at D(e), the
same instant as the heir path anchored at D(e). The owner has no window to
migrate; spending becomes a race against the heirs.

`member`/`address` neither refuse nor restate the lock-up. `current --slot`
does not warn either.

**Fix.**
- `create` refuses (P) a lock-up row in which the earliest-opening path does
  not open strictly before every path that is locked at slot 0 by at least
  `--min-lead`, with a separate override.
- `member`/`address` on a lock-up row require `--lockup-slot` again and
  print the epoch-specific opening date of each path.

### FS3-5 — Important — clamp placement in `shift` is ambiguous between the op table and the evaluation order; divergent implementations derive different scripts (silent miss)

**Sections:** §5a op table (`shift` → `max(min_k, value − j·Δ_k)`), §5a
"Evaluation" (clamp at step 3, after the epoch shift).

**Problem.**
- The table clamps at step 1; the evaluation text says the clamp happens
  after the epoch shift and that "a shifted lock is always exactly j epochs
  earlier".
- Clamping at step 1 gives `min + eΔ`. Clamping at step 3 gives
  `max(min, value + (e−j)Δ)`. These differ whenever `value − jΔ < min_k`.
- Example: time `after(1800000000)`, Δ = 1 y, j = 42. With the step-3
  clamp, intermediates fall below 500,000,000 and cross into the height
  range.
- The Rust tool and the Go port can each read the text differently. The
  owner's `address` then differs from the heir's `export`, and the funds are
  not found.

Related gaps:
- The integer width and signedness of intermediates are unspecified:
  `value − jΔ` can be negative, and `j` is an unbounded varint.
- It is also unspecified whether non-removal ops are applied before `off`
  removals and keyed by original unit index.

**Fix.**
- The op table states the unclamped value (`value − j·Δ_k`), and step 3 is
  the only clamp.
- Arithmetic is signed 64-bit; `j` is bounded, with a decoder refusal
  (D, e.g. j ≤ 2¹⁶).
- All per-unit ops are applied by original unit identity before removals.
- Test vectors cover a clamping shift, a to-absolute with j > e, and a time
  lock whose intermediate falls below 500,000,000.

### FS3-6 — Important — decode rules now include row sanity checks and a stray "lockless" rule; an issued card can become undecodable

**Sections:** §4 D bullet ("an invalid or lockless member"), §5a "Rows must
yield valid members (D, checked by P)", §3 "a decoder never refuses a card
that any release of the same version could issue", §10 "Pruning".

**Problem.**
1. §4 makes a *lockless* member a decode refusal, but §5a never defines or
   checks "lockless". A creator that implements §5a will issue
   `or_d(pk(O),and_v(v:pk(H),after(N)))` with a row `keep off`, which is the
   §10 pruning use case and yields `pk(O)`. A decoder that implements §4
   then refuses the card, and every funded member of it becomes
   unrecoverable by the tool.
2. Making rust-miniscript's sane check (types, non-malleability, resource
   limits) a *decode* rule ties decodability to an external library's
   behaviour and to the Go port's re-implementation. A future rust-miniscript
   that tightens sanity, or a Go port that differs slightly, refuses
   engraved cards. Recovery verbs are otherwise designed to warn, not
   refuse, on policy.

**Fix.**
- Delete "lockless", or define it in §5a and allow it explicitly (pruning
  needs it).
- Keep as D only structural rules: opcode known, target present, arguments
  in range, S and unit caps, header flags.
- Demote row sanity to P with a loud warning in recovery verbs: derive the
  member anyway and let the heir scan.
- Freeze a per-version test-vector corpus of accepted rows.

### FS3-7 — Important — Liana-style internal key: "chain code is the same for every member" is false once a row removes a tap leaf

**Sections:** §4 Liana bullet, §5a removal in `tr()`.

**Problem.** `liana_unspendable_xpub` hashes the leaf-key **occurrences in
wire order** (nums.rs). Removing any leaf changes that sequence, even when
no key is dropped. One implementation will compute the chain code from the
template's leaves (the spec's words), another from the member's own leaves
(md's own function applied to the member). They produce different internal
keys and therefore different addresses: a silent miss between `address` and
`export`, or between Rust and Go. External tools that rebuild the
Liana-style key from a member descriptor will disagree with `mr`.

**Fix.** Freeze the rule: the chain code is computed from the **template's**
leaf-key occurrences at (0, 0) for every member. Add test vectors for a
member with a removed leaf. Alternatively, refuse `off` on leaves of
Liana-internal-key templates (P and D).

### FS3-8 — Important — the key check's preimage is unpinned (fingerprints change `WalletPolicyId`) and not frozen per version

**Sections:** §5c key check, §3 Versioning.

**Problem.**
- md-codec's `compute_wallet_policy_id` includes a presence byte and the 4
  fingerprint bytes for each `@N` that has one.
- `create` computing the check from fingerprint-free mk1 plates, and an heir
  computing it from seeds (which yield master fingerprints), or the reverse,
  gives a mismatch **for every assignment**. The documented outcome is
  refusal, so seeds-only recovery fails exactly when the plates are gone.
- md's `WalletPolicyId` construction has already changed across md versions
  ("spec v0.13 §5.3"), yet the key check is absent from the §3 frozen list.

**Fix.**
- Define the key check as a construction owned by the `mr` version, for
  example `SHA-256("mr1-keycheck" || stored template bytes || for each @i:
  33-byte pubkey || chain code)[0..4]`: xpubs only, no fingerprints, and
  independent of md-codec's evolution.
- Freeze it and the seat-map semantics (canonical first-appearance labels,
  enforced as D) in §3, with vectors.

### FS3-9 — Important — a wrong `--seat-map` is engraved unverified; seeds-only recovery then fails for the heir

**Sections:** §5c, §7 `create --seat-map`.

**Problem.** `--seat-map A,B,C,A,…` is typed by the owner. `create` holds
only xpubs (and possibly no fingerprints), so it cannot check that
placeholders labelled the same really share a seed. A mislabel (two labels
swapped across origin groups, or two seeds merged into one label) still
engraves a valid-looking map with a correct key check, but no seed
assignment reproduces the xpubs. Every assignment fails, and the heir who
relied on "seeds suffice" is refused.

**Fix.**
- When the keys carry fingerprints, `create` requires the labels to be
  consistent with them (equal fingerprint ⇔ equal label).
- Otherwise `create` prints "seat map unverified" and adds
  `mr verify --seeds` (runs the §5c search offline and must find exactly one
  match) to the "unrecoverable until" line.
- `verify --keys` also checks the key check against the plates. `export` and
  the recovery verbs compare the rule's plate seating against the key check
  and warn loudly on a mismatch. With a key check present, `--try-seatings`
  selects the matching seating offline instead of emitting all K!.

### FS3-10 — Important — e_hi, `current` and the deadline guardrails are defined over "kinds the template has" and "slot 0's deadlines"; they are undefined when a kind comes only from a swap

**Sections:** §7 Recovery default ("For each absolute-lock kind the template
has…"), §6 horizon, §7 `current`, §4 D (anchor), §5 deadline function.

**Problem.** An `older()`-only template whose row applies a to-absolute swap
is admitted with an anchor. The same holds for a height template with a
time-`older()` swap. In both cases, slot 0 has no absolute lock of that
kind, and the template has none.

- The heir's e_hi is taken over an empty set (for the older-only template):
  scan nothing, or scan everything, depending on the implementation.
- `current --slot 0` finds every epoch vacuously "≥ L away" and returns the
  nearest one.
- The horizon guardrail has nothing to test.

The owner and heir functions can diverge, which gives a silent miss.

**Fix.**
- Define e_k, `current`, and the horizon guardrail from `D_k(e)` for every
  kind whose delta is present in the header. The anchor exists for exactly
  this purpose, and `D_k` already equals the template's smallest `after()`
  when one exists, so nothing changes for ordinary sets.
- For slots without an absolute lock, `current` uses `D_k(e)`.
- Also note that the §4 *open* question, whether an older-only template with
  an anchor but no swap is admitted, is moot. The §3 header rules forbid a
  delta or anchor that no slot produces, so such a card cannot exist. Say
  so, or change the header rule.

### FS3-11 — Important — `upgrade`'s synopsis has no slot table, anchors, seat map or row-consent flags

**Sections:** §7 `mr upgrade`, §7 `create` ("the slot table is mandatory and
explicit… no silent default").

**Problem.** `upgrade` issues an `mr1` card but lists none of `--slots` /
`--preset`, `--anchor-*`, `--seat-map` / `--seat-map-from-fingerprints`,
`--same-seed`, `--lockup-slot`, `--open-slot`. An implementer will either
default silently (for example to `classic` or `none`), which contradicts
"no silent default", or omit rows and seat maps from upgraded sets.
Upgrading is the main path for existing funds.

**Fix.** Give `upgrade` the same mandatory `(--slots | --preset)` and the
same optional flags as `create`, and have it print the same table, scan
cost and seat-map verdicts.

---

## Minor

### FS3-12 — `classic` is not "the old table"
Its S is 16 + n rather than a stride of 32, so every member's chain differs
from the old design, and a lock-bearing **root unit** now gets its own
16 + k row, which the old table never opened alone. §7's example ("the
`classic` preset's 32 slots") assumes n = 16. **Fix:** say "modelled on",
state S = 16 + n, and recompute the example from its template.

### FS3-13 — Row equal to slot 0 is not refused
`create` refuses two identical rows but not a row identical to the identity.
Examples are `set-wait` to the current value, or `halve` on locks already
at 1. Such a row doubles the heir's scan for nothing and can mislead the
owner into thinking a travel slot is shorter. **Fix:** treat slot 0 as a
row in the duplicate check (classic excepted).

### FS3-14 — Removing an alternative whose sibling is `0` (from `l:`, `u:`, `and_n`) silently kills an enclosing conjunction
In `or_i(0,X)`, `off` on X leaves `0`. If that sits inside a conjunction,
the whole alternative dies, yet `decode` reports only X as removed.
Separately, "Removing *both* alternatives of one split leaves no spending
path" is false in general (`or_d(A,or_d(B,C))` minus B and C still has A).
It is harmless because it refuses, but it is misstated. **Fix:** refuse
`off` on an alternative whose survivor is the literal `0` (P and D), or
define cascade removal. Correct the sentence.

### FS3-15 — Same-seed guardrail is silent without a seat map
It keys on seat-map labels or the "same origin fingerprint". State that
`create` uses the fingerprints of the supplied records and plates even when
`--fingerprints` is not set. Print "same-seed check not possible: no seat
map or fingerprints" when neither exists.

### FS3-16 — Seeds-only search details
- §5c describes only n seeds for n labels. State the k < n case
  (n!/(n−k)! assignments, with the rest from plates).
- On zero matches, name the likely causes: BIP-39 passphrase, wrong ms1,
  wrong network.
- On multiple matches, export every matching seating labelled, as
  `--try-seatings` does, rather than stopping.

### FS3-17 — One time-kind swap row caps the whole set at 2038
A to-absolute swap of a time `older()` in a height set makes `delta_seconds`
present, so the last valid epoch of **every** slot ends by 2038-01-19.
`create` should name the row responsible ("row 3 ends this set in 2038") and
require confirmation. §3's "a template with both kinds" wording should
become "a set that produces both kinds".

### FS3-18 — Anchor has no sanity bound
A mistyped `--anchor-height 9500000` puts every swap-created deadline ~160
years out. On a lock-up or long-sleep row the heirs are then effectively
locked out, and no guardrail refuses far-future deadlines. **Fix:** default
the anchor from the tip (the first receivable epoch deadline = tip + chosen
lead). Refuse an anchor placing D(0) before the tip or beyond tip + horizon
unless overridden.

### FS3-19 — The slot table is immutable, and S reshuffles every chain
`c = 2·(S·e + s)` means a re-issued card with one more row moves every
member with e ≥ 1. A user who "adds a travel slot" by re-running `create`
(under the sibling attestation) strands earlier funds. **Fix:** `create`
states that the table can never be amended; a new row needs a new set on
new accounts. Optionally consider a fixed stride of 32, so chain positions
stay stable across S.

### FS3-20 — Migration deadline of a relict epoch is its earliest funded slot, not slot 0
Shifted and swapped slots open for heirs up to jΔ before slot 0.
§7a should say to migrate before the earliest deadline among the funded
slots of the relict epoch. `decode`/`member` should print that per epoch.

### FS3-21 — Rows are written by unit index blind
A rows file (`keep halve:1 set-wait:1008 off`) is positional over a walk the
user cannot see before running `create`. A shifted column halves or removes
the wrong branch without tripping any refusal. **Fix:** a `mr units
<template>` preview. Either let rows name units by their keys and locks, or
have `create` echo each op with the unit's keys ("off: branch 2 =
`pk(@2) after(…)`, heir-alone") and require confirmation.

### FS3-22 — The key check makes the card a 32-bit oracle and a linker
Anyone holding the card can confirm a guessed full xpub set offline. A
keyed `WalletPolicyId` published elsewhere (md prints it, and a keyed
upgraded card's (0, 0) mk1 stub *is* it) shares its prefix with the card.
This is low risk. Mention it in §5c Privacy; with FS3-8's own construction,
the linkage to md's id disappears.

### FS3-23 — Stale or inconsistent text
- §9 numbering is out of order (11–14 before 10).
- The status block says "not yet reviewed".
- §2 still says members differ "only" in the template, which reads as
  structure-invariant.
- §5a "Rows must yield valid members (D, checked by P)" conflicts with
  §3's principle once FS3-6 is applied.
- No remaining references to slots 15/16–31, locked branches, stride 32 or
  "all 32 slots" were found outside the superseded-design note. `mr decode`
  and `export` wording was updated consistently.
