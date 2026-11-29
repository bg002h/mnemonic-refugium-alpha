# FUNDS-mr1-r4 — funds-safety / adversarial re-review of the round-3 fold

- **Target:** `design/SPEC_refugium_mr1.md` at `a08e332` (fold of the
  round-3 reviews, plus the operator's signed `shift` / `to-deadline` and
  signed `scale`). Diff reviewed: `git diff 7a8f0d2 a08e332`; whole spec read.
- **Lens:** funds safety / adversarial on real mainnet funds. First a verdict
  on every FS3-* finding, then defects the fold introduced or left.
- **Date:** 2026-09-27. **Reviewer:** independent agent (Claude Opus), not the
  author.
- **Arithmetic basis:** 9 min/block, 365.25-day years. 10 y = 584,400
  blocks; 180 d = 28,800 blocks; 30 d = 4,800 blocks; 2016 blocks ≈ 12.6 d.

**Counts (new findings): 0 Critical / 6 Important / 8 Minor.**
FS3 verdicts: 14 yes, 6 partly, 0 no. The three partial verdicts that
matter (FS3-3, FS3-4, FS3-9) come back below as new Important findings.

---

## Part 1 — Verdicts on FS3-*

| id | verdict | reason |
|---|---|---|
| FS3-1 (Crit) | **yes** | *Open* is now semantic, based on opening times (§6), so shift, to-deadline, to-wait, clamps and future ops are all covered. The deadline check now covers "every absolute lock, however produced", and excludes only locks set by `open`. A lock clamped by shift or to-deadline also needs `--accept-clamped`. The original scenario (`to-deadline`, j = −1, past deadline) now needs `--open-slot`, `--accept-deadline` and `--accept-clamped`. FS3-1(d) (`create` refusing a clamp at e_hi or the first receivable epoch) was not adopted, but the hand-out checks make that acceptable. |
| FS3-2 | **yes** for slot 0 and for slots with j ≥ 0 | The heir's e_hi now covers tip + H + 180 d. The owner computes it at tip − 180 d, so the owner may fund up to tip + H. `current --lead 10y` returns the first e with D(e) ≥ tip + 584,400, and the owner's e_hi is the first e with D(e) > tip + 584,400, so current ≤ e_hi (equality gives e_hi = current + 1). This holds for each kind separately, and for mixed kinds because max_k e*_k ≤ max_k e_k. **The claim "whatever the slot" is false for j < 0**: see N-7. |
| FS3-3 | **partly** | The semantic open test catches set-wait and to-wait conversions. The new reorder test is evaluated at only two epochs, and inversions between relative and absolute paths happen on an interior interval of epochs (N-3). |
| FS3-4 | **partly** | A window test was added at `create`, and `--lockup-slot` is again required at `member`/`address`. The epoch the window is tested at is unspecified, hand-out prints dates but does not re-test the window, and cross-kind conversion is not conservative (N-4, N-5). |
| FS3-5 | **yes** | There is now one clamp (step 3), signed 64-bit arithmetic, \|j\| ≤ 65,535 enforced as D, ops applied by original unit identity with removals last, and the test vectors asked for are listed. |
| FS3-6 | **yes** | "Lockless" is gone. Sanity checks are now P with a warn-and-skip in recovery verbs, and D keeps only structural rules. The new canonical-bytes D rules ("rows equal to a preset's expansion written out") are strict but consistent with §3. |
| FS3-7 | **yes** | The chain code is fixed to the template's leaf-key occurrences, and a vector for a leaf-removing row is listed. |
| FS3-8 | **yes**, with a wording defect | The key check is now owned by `mr`, uses no fingerprints and is frozen. The byte serialisation is ambiguous (N-10). |
| FS3-9 | **partly** | Fingerprint agreement, "seat map unverified" and `verify --seeds` / `--keys` are in. The key check now *filters* `--try-seatings`, and when the key check was computed from wrong records, that filter deletes the funded seating (N-6). |
| FS3-10 | **yes** | e_k, `current` and the horizon are defined from D_k for every kind in the header. The "moot" case is now a D rule plus Q2. |
| FS3-11 | **yes**, one flag missing | `upgrade` has the table, anchors, seat map and consent flags. It lacks `--accept-anchor` (N-12). |
| FS3-12 | yes | "Modelled on", S = 16 + L. |
| FS3-13 | yes | A row equal to slot 0 is refused. |
| FS3-14 | **partly** | Cascade removal is defined and the misstated sentence is fixed. `off` on X in `or_i(0,X)` / `andor(X,Y,0)` still leaves a surviving `0`, which is not "removed", so the cascade never fires (N-13). |
| FS3-15 | yes | |
| FS3-16 | yes | |
| FS3-17 | yes | The row is named; `--accept-set-end`. The set-end rule itself has a new hole (N-1). |
| FS3-18 | yes for anchors | The same far-future hazard now comes from positive j (N-2). |
| FS3-19 | yes | |
| FS3-20 | yes | |
| FS3-21 | yes | `mr units` exists, and `create` echoes each op against the units. |
| FS3-22 | yes | |
| FS3-23 | yes | §9 numbering, status block and §2 are fixed. |

---

## Part 2 — New findings

### N-1 — Important — one row can invalidate epoch 0 for every slot. An upgraded (0, 0) wallet then drops out of every heir scan.

**Sections:** §5 "An epoch is valid only when every absolute lock of every
slot's member is within its kind's range … last valid epoch …"; §7 default
scan ("capped at the last valid epoch") and `--exhaustive` ("every valid
epoch"); §6 "Every set ends".

**Problem.** Validity is per *epoch*, across all slots. A positive shift or
positive to-deadline therefore limits slot 0 as well. If the shift is large
enough, epoch 0 itself is invalid, and the last valid epoch is −1.

**Scenario.** The owner upgrades a live time-based md1 wallet
`…and_v(v:pk(H),after(1900000000))` (2030) with Δ = 1 y, and adds a row
"heir 10 years later" (`shift:+10`). That lock is 1.9e9 + 10·31.6e6 ≈
2.22e9 > 2³¹ − 1, so epoch 0 is invalid.

- `create`/`upgrade` offer `--accept-set-end` and print "the date the set
  ends". That date is in the past. An owner reads it as the date the new
  *slot* stops mattering, passes the flag, and the card is issued.
- Every heir `export` (default and `--exhaustive`) scans no epochs,
  including the funded (0, 0).
- `verify` still passes, so the owner retires the md1 card.
- The (0, 0) coins are then invisible to the only tool the heir holds.

A height set reaches the same state with `--small-delta` and a large j:
Δ = 16,384 and j = +30,460 reaches 500 M at e = 0.

**Fix.** Make validity per *member*: a member whose lock is out of range
does not exist; slot 0's validity depends only on slot 0, and the heir
scans every valid member. Then "one slot ends the whole set" becomes "one
slot ends early", and `--accept-set-end` becomes `--accept-slot-end`. If
per-epoch validity is kept, then:

- `create`/`upgrade` refuse, **with no override**, a table whose last valid
  epoch is below max(first receivable epoch, e_hi at the tip). `upgrade`
  also refuses when epoch 0 is invalid.
- D-refuse a card whose last valid epoch is < 0.

### N-2 — Important — positive j has no upper sanity bound, so a typo can lock heirs out for generations

**Sections:** §5a `shift` / `to-deadline` (signed, \|j\| ≤ 65,535); §6 (the
deadline check only refuses *near* deadlines); `--accept-anchor` bounds only
the anchor.

**Problem.** FS3-18's hazard (a far-future deadline with no guardrail)
closed for anchors and reopened through positive j.

**Scenario.** The owner wants "heir one extra year" and writes `shift:+52`
(thinking in weeks) on a set with Δ = 52,560 (1 y). The heir path now opens
52 years after each epoch deadline. The row is not *open* (later, not
sooner). It is not a lock-up: the owner's path is still free. It is not a
reorder: the heir already opened last at slot 0. It does not end the set:
900,000 + 52·52,560 ≪ 500 M. `create` accepts it silently. The owner funds
that long-sleep slot and dies, and the heirs cannot spend for five decades.
`to-deadline:+j` has the same problem.

A sign error in the new signed syntax (`+2` for `−2`) is the mirror case.
The row is refused as open only in the negative direction; the positive
direction is silent.

**Fix.**
- `create` prints, per row, each path's opening date at the first
  receivable epoch.
- `create` refuses (P, `--far-deadline`) any path that opens later than
  tip + default horizon + one Δ at the first receivable epoch.
- `member`/`address` print "heir path opens <date> (N years)" for every
  shifted or to-deadline path.

### N-3 — Important — the reorder test samples two epochs, and inversions between relative and absolute paths lie strictly between them

**Sections:** §6 "Rows keep the order of paths…" ("at the first receivable
epoch and at the last valid epoch").

**Problem.** A relative path's opening time is constant in e. An absolute
path's opening time is D(e + j) − tip, which grows linearly. The order at
slot 0 flips at some epoch e1, and the order in the row flips at a
different epoch e2. The set of epochs where the order is inverted is the
interval between them. It contains neither endpoint, so a test at the two
endpoints never sees it.

**Scenario.** The template is
`or_d(pk(O),or_i(and_v(v:pk(R),older(26280)),and_v(v:pk(H),after(N))))`
with Δ = 52,560. The row is `set-wait:65535` on the owner-recovery unit
(a "stricter recovery" slot).

- At the first receivable epoch (deadline ≈ 30 d away), H opens before R
  at slot 0 and in the row. No inversion.
- At the last valid epoch, R opens before H in both. No inversion.
- At any epoch whose deadline is 26,280–65,535 blocks away (about 6–13
  months at 9 min), R opens first at slot 0 but H opens first in the row.
  That is the heir alone up to about 7 months before the owner's recovery
  key.
- `current --lead 9m` lands exactly there. The row is accepted and no flag
  is needed.

A second problem: "the order at slot 0" is itself epoch- and
deposit-time-dependent for relative-vs-absolute pairs, and the text treats
it as a single order.

**Fix.** Define the test over distance d = D(e) − deposit time, as a
continuous variable over [min-lead, horizon + max \|j\|·Δ]. Each opening
time is piecewise linear in d (clamps included), so an inversion exists iff
the pair's difference changes sign on an interval where slot 0 has the
opposite sign. Solve it in closed form, or check every epoch from the first
receivable epoch to e_hi (cheap). State that the test compares, for each
pair, the sign at slot 0 at the *same* d.

### N-4 — Important — the lock-up window test has no defined epoch or deposit time, and hand-out never re-tests it

**Sections:** §6 "Lock-up slots…", `member`/`address` "require
`--lockup-slot` again and print each path's opening date".

**Problem.** The window compares the owner's earliest path with each heir
path. When the owner's path is relative (add-wait lock-up, the §6 example)
and the heir's is absolute, the window is D(e) − tip − v, so it depends on
the epoch. `create` does not say which epoch it tests.

- Tested at the last valid epoch, it always passes.
- At hand-out the window is only *printed*, and `--lockup-slot` is consent
  already given.

**Scenario.** The lock-up row is `add-wait:4320` (30 d) on the owner's
primary branch. The owner runs `address` at an epoch whose heir deadline is
45 days away. min-lead (30 d) is met, and the window is 15 days, below the
promised `--min-lead`. If the deposit confirms two weeks after the address
was handed out, the window is ≈ 1 day. No refusal fires.

**Fix.**
- `create` evaluates the window over the same d-range as N-3.
- `member`/`address` on a lock-up slot **refuse** (flag
  `--lockup-no-window`) when the window at this epoch and tip is below
  `--min-lead`, and print "deposit before <date> or the window closes".

### N-5 — Important — cross-kind comparisons convert blocks at 9 min/block, which is optimistic for "A before B by at least X"

**Sections:** §6 "Opening times" ("compared after converting at 9 minutes
per block, so they err toward 'sooner'").

**Problem.** Erring "sooner" is conservative for the *open* test, which
compares a path with itself and uses the same kind on both sides. It is not
conservative for the reorder and lock-up-window tests, which compare two
different paths. There, a block-based owner path estimated at 9 min looks
earlier than it will really open: real blocks average just under 10 min,
about 11 % later.

**Scenario.** The owner's lock-up path is `older(52560)` (blocks), and the
heir path is a time `after(T)` made by to-deadline of a time `older`, in a
set carrying both deltas. At 9 min the owner path opens in ≈ 328 d, and T
is set 365 d out, so `create` sees a 37-day window ≥ 30 d and passes. At a
real 10 min/block the owner path opens after ≈ 365 d: no window. The same
error hides reorders of up to about 11 % of the span.

**Fix.** For any check of the form "path A must open before path B":

- Convert A's block locks at a pessimistic rate (e.g. 11 min, or the
  historical maximum over a year).
- Convert B's block locks at 9 min.
- Put both rates in the frozen list (§3).

### N-6 — Important — the key check *filters* `--try-seatings`; a key check computed from wrong records then deletes the funded seating

**Sections:** §5c "The key check also seats plates" ("`export
--try-seatings` keeps only the seating that matches"), §2 ("a card minted
from a wrong record still passes the stub check"), §6 "Unengraved sets"
(`verify --keys` only when fingerprints are declared).

**Problem.** `create` computes the key check from the records it is given.
Addresses are handed out only from mk1 cards (`member`/`address`). If the
records and plates differ (§2 warns of exactly this), every funded address
derives from the plates while the key check encodes the records.

- `verify --keys` would catch it, but the "unrecoverable until" line
  requires `verify --keys` only when the card declares fingerprints.
- A card with a seat map and no fingerprints never prompts it.
- The owner-side verbs `member` and `address` never compare the plates with
  the key check.

**Scenario.**
1. The owner creates the card from records, then mints plates from a
   different export of one cosigner's xpub (a wrong account).
2. `member`/`address` fund from the plates, and nothing checks the key
   check.
3. The heir's default `export` warns "rule's seating does not match the key
   check".
4. The heir tries `--try-seatings`, which keeps only seatings matching the
   key check. There are none, so nothing is exported, even though the §4
   rule's seating is the funded one.
5. With seeds, the heir gets a "no match" refusal, which is correct but
   gives no fallback to plates.

**Fix.**
- The key check *orders* seatings and never *removes* them. With zero
  matches, export every seating with a loud "key check matches no seating
  of these plates" warning.
- `member` and `address` refuse (`--accept-keycheck-mismatch`) when the
  plates do not reproduce a present key check. That makes the funding path
  prove the card.
- The "unrecoverable until" line names `verify --keys` whenever a key check
  is present.

---

## Minor

### N-7 — `current` claims the 10-year lead fits "whatever the slot"; false for j < 0, and misleading for open or clamped slots
- For a slot whose after() has shift or to-deadline j < 0, meeting the lead
  needs e = e*₀ + |j| > e_hi. `current` then answers e_hi with a shorter
  lead. The behaviour is safe; the §6 sentence is wrong.
- For a slot whose locks are at their minimum (`open`, or classic rows
  16 + k), no epoch ever puts `after(1)` L away. `current --slot` then says
  "this set ends; move to a new set", which can push an owner to abandon a
  healthy set.

**Fix.**
- Qualify the §6 sentence ("slots whose after()s are not moved earlier").
- `current` ignores locks set by `open` or clamped, and uses D_k(e) for
  them, as it does for a slot with no absolute lock.

### N-8 — Opening-time paths are undefined for removed paths and heavy to enumerate through `thresh`
- Reorder and the lock-up window refer to "every other path that is locked
  at slot 0" and "another path that opened before it", but do not say
  whether a path the row *removes* counts. Removing the owner-recovery path
  lets the heir path open first "forever". Is that a reorder? Say:
  removed paths are excluded, and a row that removes every path opening
  before path P at slot 0 counts as a reorder.
- Paths through a `thresh`/multi are k-of-n subsets. State that
  enumeration is over the distinct lock sets, with key-only subs collapsed,
  so `thresh` does not blow up combinatorially. Add a vector.
- For `tr()`, the key path counts as a lock-free path. With a real internal
  key, a row is therefore never a lock-up. Say so.

### N-9 — `--for-spend` is silent on `--accept-clamped` and `--lockup-slot`
§6 says only that "an open slot still needs `--open-slot`" for `member
--for-spend`. An heir spending from a found clamped or lock-up member should
not have to pass hand-out consent flags. **Fix:** state that `--for-spend`
exempts `--accept-clamped` and `--lockup-slot`, and prints what they would
have warned.

### N-10 — The key-check preimage has ambiguous bytes
- "its 65-byte chain code ‖ compressed public key" reads as a 65-byte chain
  code. It should read "32-byte chain code ‖ 33-byte compressed key".
- "the embedded md1 payload bytes" is ambiguous: md1's payload is a 5-bit
  symbol stream, so the packing and padding into bytes must be specified.
- For a frozen construction the Go port must match exactly. A mismatch
  shows up only as "no match" in a seeds-only recovery.

**Fix:** spell out the serialisation and add vectors with a non-byte-aligned
payload.

### N-11 — Stale scan figure after the +180-day margin
§4 P: "a 10-year horizon is 37 epochs (2,368 descriptors, ≈ 7 minutes)".
That figure assumed the old e_hi, with no margin, at tip = D(0). With the
margin, 613,200 / 16,384 = 37.4 gives e_hi = 38, which is 39 epochs, 2,496
descriptors and about 7.5 minutes. (The §7 example, e_hi = 22 at tip 900,000
with 1,472 descriptors, is correct.) §7 also says "the example below" for an
example that is above.

### N-12 — `upgrade`'s synopsis lacks `--accept-anchor`
The text says anchors "work exactly as in `create`", but the flag is not
listed. `upgrade` of an `older()`-only md1 with a to-deadline row needs the
anchor check too.

### N-13 — `off` next to a constant `0` alternative (FS3-14 remainder)
In `or_i(0,X)` or `andor(X,Y,0)`, removing X leaves `0` "standing alone".
It was not *removed*, so the cascade rule never fires. The enclosing
conjunction's paths die silently, and `decode` lists only X as removed.

**Fix:** treat a surviving constant `0` as "all alternatives removed", so
the cascade applies.

### N-14 — "First receivable epoch" is used but never defined
§5a sanity, §6 reorder and §7 `create` output all use the term. For
`upgrade`, the funded epoch 0 is usually *not* receivable, so sanity checks
at "first receivable" and "last valid" skip epoch 0, where upgraded funds
actually sit.

**Fix:**
- Define it as the first epoch meeting `--min-lead` at the tip.
- For `upgrade`, also build and check every row at epoch 0.

---

## Checks that passed

- **e_hi margin arithmetic.** The owner computes at tip − 28,800 against the
  heir's +28,800, so the owner may fund up to D(e) ≤ tip + 584,400 plus one
  Δ. An heir at the real tip, with the owner's tip at most 180 d ahead,
  covers it. The example e_hi = 22 is correct: D(21) = 1,504,440 <
  1,513,200 < D(22) = 1,530,720.
- **Mixed kinds in `current`:** max_k e*_k ≤ max_k e_k(owner).
- **Positive shift** never makes a member *open*, and never affects heir
  coverage: the scan is by epoch branch, and the deadline only depends on
  e + j.
- **Signed intermediates** fit in i64: \|j\| ≤ 65,535, e < 2²⁸, Δ below the
  varint cap.
- **False-match rate:** 8! = 40,320 assignments / 2³² ≈ 9.4 × 10⁻⁶, which
  matches "about 10⁻⁵".
- **Liana chain code** is fixed to the template. The **D/P split** follows
  §3's principle.
