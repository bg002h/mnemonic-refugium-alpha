# REVIEW-mr1-r7 — adversarial re-review of the round-6 fold

- **Target:** `design/SPEC_refugium_mr1.md` at `40bf9b1` (fold of
  `REVIEW-mr1-r6.md`), branch `claude/project-thread-4lxmv5`.
- **Date:** 2026-09-28. **Reviewer:** independent agent (Claude Opus), not
  the author. Written incrementally (two earlier runs were killed by
  machine restarts).
- **Sources:** `git show 40bf9b1`; md-codec `crates/md-codec/src/tlv.rs`
  in `/home/claude/descriptor-mnemonic`; the rust-miniscript harness
  `r3proto` (already built).

*(Sections are appended below as they finish.)*

## Harness

The two binaries in `r3proto` were reused without rebuilding:
`target/debug/r3proto` (old 2-column case format, r5/r6 cases) and
`target/debug/types` (4-column `label | ctx | unit | whole`, prints each
unit's rust-miniscript type). Earlier partial outputs were checked before
reuse:

- `types < cases14.txt` and `types < cases15.txt` re-run now: output is
  byte-identical to `r7_cases14.out` / `r7b_cases14.out` and
  `r7_cases15.out`. Valid, reused.
- `r7_cases_r6.out` (r6's V/W/X cases): `r3proto < cases_r6.txt` re-run now,
  byte-identical. Every r6 verdict reproduces (V1, V2, V4, V10, W7, W9:
  `and_n` malleable, `and_v` SANE; V5–V8, X3: `and_n` SANE).
- `r7_rerun_old.txt` holds the r5 S/T cases; not re-run (unchanged rules).
- New this run: `cases16.txt` (N1, N2) in the reviewer scratchpad.

## Part 1 — Verdicts on round-6 findings

| id | verdict | note |
|---|---|---|
| I-1 (I) unknown md1 TLV | **fixed** | §3 now has a closed TLV set as a D rule (0x01, 0x02, 0x03), 0x00 refused via §4, every other tag refused even when md-codec keeps it in `TlvSection::unknown`; `upgrade` refuses and names the tag; the frozen list names the tag set and "md1's wire format as of md-codec v0.48.3"; a refusal vector was added. Checked against `tlv.rs` at `18b4a76` (md-codec 0.48.3): the only defined tags are `TLV_USE_SITE_PATH_OVERRIDES` 0x00, `TLV_FINGERPRINTS` 0x01, `TLV_PUBKEYS` 0x02, `TLV_ORIGIN_PATH_OVERRIDES` 0x03 (lines 11–19); any other 5-bit tag goes to `unknown` (273–284) and is re-emitted by `write` (197). `Descriptor::tlv` is `pub` (`encode.rs:27`), so the rule is implementable as `d.tlv.unknown.is_empty()`. The list in the spec is exact. |
| M-1 add-wait "B and d" | **partly** (residue **M-1** below) | Now "B-typed and e". The harness confirms the e test for every r6 case (re-run, identical). But the rule omits **u**, which `andor`'s X requires, so a B, e, non-u unit gets an ill-typed member where the `and_v` form is SANE; and the "e iff X is e" half of the type-exactness claim needs X to be s. |
| M-2 slot-0 breakpoints, exactness | **fixed** (residue **M-4**) | "any path of the member **or of slot 0**", integer seconds (540/600/660), tie = "not before", half-unit midpoints. Residue: which clock the deposit t runs on for a mixed pair is still open, and "opening times are integers plus t" is true only on one of the readings. |
| M-3 conversion circular | **fixed another way** | The slot-0 order is decided at the nominal 600 s, then the member is tested at 660/540 against that fixed order. Deterministic, errs toward "reordered" on the member side. Acceptable. |
| M-4 deposit range end | **partly** (residues **M-2**, **M-3** below) | The end is now member (e, s)'s own last hand-out tip, and the range always includes the given tip (closes the `--accept-deadline` empty-range case). But r6's proposed cap by slot 0's last tip was not adopted. Instead a member with no absolute lock is tested at one deposit only, which brings back tip-phase dependence and can miss an inversion (M-2), and a member whose locks are *later* than slot 0's is still compared against slot 0 after slot 0's own deadline (M-3). |
| M-5 far-lock phase | **fixed** | To-deadline delay measured at the worst phase (gap `--min-lead` + Δ); path delay = max over its locks, shift counted as jΔ. The gap is a supremum (never reached), which errs toward "too far", as stated. Small ambiguity for a card with both kinds (M-6 below). |
| M-6 admitting string encoders | **fixed** (API dependency) | `decode` and `member --as md1` re-serialise through `encode_payload_unadmitted` + `codex32::wrap_payload` (single) or md-codec's chunk layout over the unadmitted bytes, warn instead of failing, and Q17 records the missing md-codec API. Checked: `wrap_payload` is public (`codex32.rs:82`) and only caps at 80 data symbols; `compute_md1_encoding_id` hashes `encode_payload_for_identity` (non-admitting, `identity.rs:40-47`); `split` calls the admitting `encode_payload` (`chunk.rs:246`). Q17's description is accurate. The F-217 vector now asserts `decode` succeeds. |
| M-7 "byte-identical" | **fixed** | Both occurrences now say "same template id and policy id"; P equals the input bits or the difference is printed. §4's keyless-witness sentence also updated. |
| M-8 padding bound | **fixed** (residue **M-5**) | "at most 7 zero bits", with the reason (`TlvSection::read` rolls back ≤ 7 bits, `tlv.rs:296-300`), ≤ 4 for a single string, Q11 must keep ≤ 7. Residue: the D rule admits 5–7 bits in a single string that no release writes. |
| M-9 consistency | **fixed** | `--min-lead` in the `member` and `address` synopses; lock-up paragraph names `upgrade`; Q10 updated; far-lock threshold "or more" on both sides. |

Round-6 verdicts: 8 fixed (one another way; M-2 and M-8 with a residue
reported below), 2 partly fixed (M-1, M-4), 0 not fixed.

## Part 2 — The open residue: a member with no absolute lock

**Question.** For a member with no absolute lock, §6 now tests the order
"at a single deposit, at the given tip", because the member's opening
times "do not depend on the deposit time". But slot 0's do: slot 0 still
has its `after()`, so which of a slot-0 relative path and a slot-0
absolute path opens first depends on the deposit-to-deadline gap. Can this
open a path early, or hand out funds in an inverted order without a flag?

**Opens a path early: no.** The open test compares each member path with
the *same* path at slot 0. For a member with no absolute lock, every
member path opens at t + (its wait). For the slot-0 counterpart that is
absolute, a later deposit only makes the member path later relative to
it, so the tip is the worst case and the test at the tip is exact. For a
slot-0 counterpart that is relative, the difference does not depend on t.
The residue is confined to the reorder test.

**Inverted order without a flag: yes.** Because the member's order is
fixed and slot 0's order moves with t (as t grows, a slot-0 absolute path
moves ahead of a slot-0 relative path), testing only at the tip misses
every inversion that appears for a *later* deposit. See **M-2** for the
concrete scenario and the fix. It is not rated Important: no path opens
earlier than its slot-0 self, no funds leave the named key set, the row
check and the owner's per-row opening dates still apply, and the verdict
is deterministic for a given tip (no two implementations diverge). It is
a hole in the reorder guardrail's own promise ("any deposit time t"), and
the verdict again depends on the tip's phase, which the spec says it no
longer does.

**Smallest fix** (also closes M-3): end each epoch's deposit range at the
earlier of member (e, s)'s last hand-out tip and **slot 0 of epoch e's**
last hand-out tip, where a wallet with no absolute lock (other than those
`open` set) has no last tip. Only when *neither* has an absolute lock is
one deposit at the given tip enough, since then no opening-time
difference depends on t. This is r6 M-4's proposed cap, which the fold
did not adopt.

## Part 3 — New findings

**Counts (new findings): 0 Critical / 0 Important / 6 Minor.**

### M-1 — The add-wait `and_n` test omits u: a B, e, non-u unit gets an ill-typed member; and "e iff X is e" needs X to be s

**Section:** §5a "Adding a wait", third bullet, and the harness paragraph.

**Problem.** `andor(X,Y,Z)` requires X to be **B, d and u** (miniscript's
"Bdu" requirement on `and_n`/`andor`'s first child). The rule now tests
"B-typed and e". e implies d but not u, so a B, e, non-u unit takes the
`and_n` form and the result does not typecheck. The claim that the form
"keeps X's … u" and is "a type-exact replacement … sane wherever X was"
is false for such an X. Harness (`types`, rust-miniscript `ff4732e`):

| case | context | unit type | `and_n` (rule) | `and_v` |
|---|---|---|---|---|
| A1 `or_i(j:and_v(v:pk(A),after(900000)),pk(C))` | wsh | B d e s, **u=false** | INVALID: "requires its left child be a unit" | SANE |
| A2 same unit as the Z of `or_d(pk(C),…)` | wsh | same | INVALID | SANE |
| A3 same unit as the Z of `andor(pk(A),pk(B),…)` | wsh | same | INVALID | SANE |
| A4 same unit alone at a tap leaf | tr | same | INVALID | SANE |
| N1 `and_v(v:pk(K),or_i(dv:after(900000),pk(C)))` | tr | B d e, u=false | INVALID | SANE |
| N2 `and_v(v:pk(K),or_d(pk(C),dv:after(900000)))` | tr | B d e, u=false | INVALID | SANE |
| E1 `or_b(j:and_v(v:pk(A),after(900000)),a:pk(B))` | wsh | B d e, u=false | INVALID | INVALID (or_b needs d) |

A5 confirms `j:multi(2,A,B)` is u (and non-e), so it correctly takes the
`and_v` form. The e half of the argument has a second gap: in miniscript,
`andor(X,Y,Z)` is e iff X is e, Z is e and (X is s or Y is s). With
Y = `t:v:older(v)` (not s) and Z = `0`, the form is e iff X is **e and
s**, not "iff X is e". Every e unit in the cases is also s, so no
counterexample was found, but the stated proof is wrong for a non-s unit.

**Failure scenario.** A template whose heir branch is written with a `j:`
(or `d:`) wrapper, e.g. `or_i(j:and_v(v:pk(H),after(D)),pk(O))`, and a
row "add-wait 4320 on the heir". The rule picks the `and_n` form, the
member is ill-typed, and `create` refuses the row (P) with no override,
although `and_v(v:older(4320),j:and_v(…))` is SANE. Every implementation
refuses alike, and no funds are at risk, so Minor. But the rewrite is
frozen per `mr` version, so the defect lives as long as the version.

**Fix.**
- Take the `and_n` form iff X is **B, u and e** (Bdu plus e; e implies
  d). Every other unit takes the `and_v` form. E1 is then refused by the
  row check whichever form is chosen, which is correct.
- Correct the argument: "`andor(X,Y,0)` is B, d and u when X is; it is e
  iff X is e and s, s iff X is s, non-malleable iff X is non-malleable and
  e; it keeps X's o and n". Either also require s for the `and_n` form, or
  drop "sane wherever X was" for a non-s X.
- Add A1 and N1 as vectors (non-u e unit takes the `and_v` form).

### M-2 — Reorder test: a member with no absolute lock is tested at one deposit, so an inversion for a later deposit is missed and the verdict depends on the tip's phase

**Section:** §6 "Rows keep the order of paths": "A member with no such
absolute lock has opening times that do not depend on the deposit time,
so it is tested at a single deposit, at the given tip", and the claim
"The verdict therefore does not depend on the tip's phase within an
epoch".

**Problem.** The member's opening times do not depend on t *relative to
each other*, but slot 0's do, and the test compares the two orders. With
the member's order fixed, every inversion that appears only for a deposit
later than the given tip is missed.

**Failure scenario** (all blocks, no conversion). Template: primary
`pk(Owner)`; spouse branch `and_v(v:pk(Spouse),after(D))`; child branch
`and_v(v:pk(Child),older(52560))`. Δ = 65,536, `--min-lead` = 30 days
(≈ 4,800 blocks). Row s: to-wait 60,000 on the spouse unit. The member
has no absolute lock.

- Member (e, s): Child opens at t + 52,560, Spouse at t + 60,000. Child is
  first for every deposit.
- Slot 0 of epoch e, gap g = D(e) − t: Spouse is first iff g < 52,560.
  So the true inversion is every deposit less than 52,560 blocks (≈ 1
  year) before D(e).
- `create` at a tip where the first receivable epoch's gap
  g₀ ∈ [4,800, 70,336) is ≥ 52,560 (≈ 27 % of tips) tests one deposit at
  that tip per epoch: every epoch has g ≥ 52,560, so no inversion, no
  `--reorder-slot` needed. At the other 73 % of tips the same card is
  refused.
- `member --epoch e₀ --slot s` at a tip with g ∈ [52,560, 62,016) (below
  the open test's 2,016-block threshold) is handed out with **no flag at
  all** and without the "deposit before <date> or the order inverts"
  line. Deposits made in the last year before D(e₀) are then spendable by
  the child before the spouse, the inverse of slot 0 for those deposits.

The mirror case (the M-4 example of r6: to-wait on the heir with the owner
at `older(26,280)`) is an over-refusal that depends on the tip's phase in
the same way.

**Fix.** As in Part 2: end the range at the earlier of member (e, s)'s
and slot 0 of epoch e's last hand-out tip (a wallet with no absolute lock
has none); use a single deposit only when neither has an absolute lock.
Replace the sentence quoted above accordingly. With the fix, the scenario
is refused at every tip, and the hand-out prints "deposit before <date>".

### M-3 — Reorder test: a member whose deadline is later than slot 0's is still compared with slot 0 after slot 0's own deadline

**Section:** §6 reorder range ("until the last tip at which member (e, s)
itself passes the deadline guardrail"); §10 long sleep ("A slot with a
positive shift … serves the same end").

**Problem.** For `shift:+j` (or a to-deadline later than D(e)), the
member's last tip is D(e + j) − L, past slot 0's own last tip D(e) − L and
past D(e) itself. For those deposits slot 0's heir path "opens" at D(e),
before the deposit, so every relative path of slot 0 loses to it, and the
member (heir later) is counted as an inversion. It is a comparison with a
slot-0 wallet that could not have received that deposit.

**Failure scenario.** Liana-shaped template: `pk(Owner)`, recovery
`and_v(v:pk(R),older(v_r))`, heir `and_v(v:pk(H),after(D))`. Row:
`shift:+2` on the heir (§10's own example). For t ∈ (D(e) − v_r,
D(e + 2) − v_r) slot 0 has the heir first and the member has the recovery
first, so the row is refused at **every** tip, for **any** v_r > 0,
unless given `--reorder-slot`, which then must be passed at every
hand-out too and consents to any real inversion at that hand-out. With
the cap of Part 2 the row is still refused when v_r > L (the inversion on
(D(e) − v_r, D(e) − L) is a real order change for deposits near the
deadline), but no longer for v_r ≤ L. Owner policy only, so Minor.

**Fix.** The cap of Part 2. In §10, say that a positive heir shift on a
template with a relative path longer than `--min-lead` reorders paths for
deposits near the deadline, so it needs `--reorder-slot`, and that the
refusal's gap list shows it.

### M-4 — Reorder test: the deposit's axis is unspecified for a mixed card, and "opening times are integers plus t" holds on only one reading

**Section:** §6 "Opening times" (new "All arithmetic is in exact
integers … a future height converts to a time as the tip's `--time` plus
its distance from the tip's `--height` at that side's rate") and the
"Exact decision" paragraph.

**Problem.** The fold fixed how a future *lock* height converts, but not
what t, the deposit, is.

- If t is the deposit **time** in seconds, a relative block lock opens at
  t + 540·v or t + 660·v, a height lock is a constant, and every opening
  time is "an integer plus t", as the text says. But then a block-only
  pair (recovery `older(v)` against heir `after(H)`, the common case)
  needs the deposit's height, and §6 says "comparisons of blocks with
  blocks need no conversion".
- If t is the deposit **height**, a block-only pair is exact, but a mixed
  pair converts the deposit height at 540 on one side and 660 on the
  other. The two sides then have slopes 540 and 660 in t, the crossing
  points are not integers, and "the midpoint in half-units" is not exact.
- The range ends (`--min-lead`, a number of days, against a height lock)
  need the same choice.

**Failure scenario.** A card with a height heir `after(H)` and a time
recovery `older((1<<22)|v)` (or `set-wait` near the ±10 % band). Port A
parametrises by time, port B by height. They put the crossing at different
deposits, and one refuses a row near the band edge that the other accepts
(and prints a different "deposit before <date>"). Owner policy, not a
decode rule, so Minor.

**Fix.** Decide each ordered pair (P, Q) on its own axis: deposit height
when both paths are block/height only, deposit time in seconds
otherwise, and map the range ends onto that axis at the nominal 600 s per
block. Since the test is "some pair inverts at some t", evaluating each
pair separately with its own breakpoints is exact, and extra points never
change a verdict. Say how `--min-lead` converts for a height lock (the
deadline guardrail needs this too).

### M-5 — The padding D rule admits 5–7 zero bits after P in a single string, which no release writes

**Section:** §3 "Its bits must equal P … followed by at most 7 zero bits,
and nothing else (D). … A single-string card pads P only to the next
5-bit symbol, so at most 4 bits".

**Problem.** The D rule says ≤ 7; the next sentence describes ≤ 4 for a
single string but does not make it a rule. A single-string `mr1` with one
extra all-zero data symbol after P (5 more zero bits, BCH recomputed)
passes the ≤ 7 rule and md-codec's reader (it rolls a ≤ 7-bit tail back
as padding, `tlv.rs:296-300`). No release writes it, so under §3's own
canonical-bytes principle it should be refused.

**Failure scenario.** A crafted (or a buggy-port) card with the extra `q`
symbol. Port A reads "at most 7 bits (D)" and accepts; port B reads "a
single string … at most 4 bits" as the rule and refuses. The key check
and set id are over P, not the string, so both ports derive the same
members when they accept, and no honest card has this shape. Minor.

**Fix.** Make the rule "zero bits up to the next codex32 symbol boundary
(0–4 bits) for a single string; for a chunked card, exactly the padding
Q11's layout writes, which must be at most 7 bits". Add a single-string
vector with 5 trailing zero bits that must be refused.

### M-6 — Far-lock worst phase is defined "for one kind" only

**Section:** §6 far locks: "deadline-to-tip gap is largest (for one kind,
`--min-lead` + Δ; for `upgrade`'s epoch 0, the given tip)".

**Problem.** For a card with both a height and a time delta, the first
receivable epoch is the smallest e whose deadlines of **every** kind are
at least L after the tip (§5). The earliest tip at which e is first
receivable is the one at which epoch e − 1 stops being receivable, which
the kind whose `D_k'(e − 1)` comes first decides: t* = min over k' of
D_k'(e − 1) − L (a supremum). The other kind's gap at t* is
D_k(e) − t*, which can exceed L + Δ_k when that kind's deadlines run ahead
of the first kind's (anchors and rates differ, and the offset drifts with
e). The text gives only the one-kind value. A port that reads it per kind
as L + Δ_k **under**-measures such a lock's delay, the direction the
check says it avoids; a port that computes t* does not. They can disagree
on a to-deadline row near the 5-year threshold. P only (a typo guard),
Minor.

**Fix.** Define the worst phase for any card as t* = min over kinds of
D_k(e − 1) − L (heights and times compared at the nominal 600 s per
block), where e is the measured epoch, and measure each
to-deadline lock's gap as D_k(e) − t*. For one kind this is L + Δ, as
now. (It is a supremum that is not reached, which errs toward "too far".)


## Part 4 — Checks on the changed text that passed

- **Closed TLV list vs md-codec.** `tlv.rs` at md-codec 0.48.3 defines
  exactly 0x00–0x03 (lines 11–19); tags are 5 bits, so 0x04–0x1F are the
  forward-compat space the rule closes. The rule is checkable from the
  public `Descriptor::tlv.unknown`. Refusing 0x00 whatever it carries is
  consistent with §4's use-site rule. The frozen-list wording ("md1's wire
  format as of md-codec v0.48.3, restricted to that tag set") pins the
  meaning independently of the linked md-codec. The header check
  (`header.rs`: only v4 and v8 accepted) already covers a payload version
  bump, as §3 says.
- **Padding ≤ 7 bits.** Matches `TlvSection::read`: a failed parse with at
  most 7 bits left is rolled back as padding and must be zero
  (`reject_non_zero_pad`); this also covers 5–7 zero bits after the tree
  with no TLVs (phantom tag 0 with length 0 → `EmptyTlvEntry` → rollback).
  P is the last field of the card (§3 layout), so handing
  `decode_payload` the whole run after the header is sound.
- **Unadmitted printing (Q17).** `wrap_payload` is public and does not
  admit; its 80-data-symbol cap is what forces the chunked path.
  `compute_md1_encoding_id` does not admit (`identity.rs:40-47`).
  `split` does (`chunk.rs:246`). Q17 is accurate.
- **Add-wait e test (r6 M-1).** Re-ran `cases_r6.txt`: identical to r6.
  Every d, non-e unit (V1, V2, V4, V10, W7, W9) is malleable under `and_n`
  and SANE under `and_v`; every e unit tried (V5–V8, X3, C1, C2, C4, C5,
  B2) is SANE under `and_n`. `andor(X,t:v:older(v),0)` keeps s, o, n, d,
  u and non-malleability as stated (apart from M-1's u and e points).
  The vectors named in §5b (the `thresh … sln:after` unit and
  `j:multi(2,A,B)`) are d, u, non-e per the harness (B1, A5), so they do
  take the `and_v` form.
- **Reorder order at 600 s (r6 M-3).** Deterministic, and conservative on
  the member side. A slot-0 near-tie within the ±10 % band is decided by
  convention, which is acceptable because every port uses the same
  convention.
- **Reorder range always includes the given tip** (closes the empty-range
  `--accept-deadline` case) and uses the member's own last tip; the
  breakpoint set includes slot 0's paths. Apart from M-2 to M-4, the exact
  decision procedure is sound.
- **Far-lock** worst-phase and per-path max are correct for one kind; the
  shift-as-jΔ bound is unchanged and correct.
- **Consistency fixes** (r6 M-9) all landed; `upgrade`'s refusal list
  names the closed-set refusal.
