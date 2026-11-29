# REVIEW mr1 r8 — breadth-review fold (commit cd035c7)

Reviewer: adversarial subagent, 2026-09-28. Scope: the breadth-review fold
(epoch-less / anchor-only cards, whole-script root unit, 4-bit opcode with
add-deadline-height/time, `classic` refusal at L = 0, taproot key-path
notice, §10 pattern, Q18 warn guardrail).

Status: COMPLETE. **0 Critical, 1 Important, 5 Minor, 2 Nit.**

## Findings

### Harness evidence (check 1)

rust-miniscript at rev ff4732e (the rev md-codec pins), `from_str_ext` with
`ExtParams::sane()` (top-level must be B). Binary:
`<scratch>/r3proto/src/bin/r8.rs`; inputs `r8_cases.txt`, `r8_cases2.txt`;
outputs `r8_cases.out`, `r8_cases2.out` in the same directory. Type columns
are base / d / u / e(Dissat::Unique) / s / non-malleable.

Whole-script root unit (branchless), add-wait and add-deadline:

| case | ctx | member | verdict |
|---|---|---|---|
| bare `multi` add-wait (and_n) | wsh | `andor(multi(2,A,B,C),and_v(v:older(144),1),0)` | SANE, Bdues |
| bare `multi` add-dl-height / add-dl-time (and_n) | wsh | `andor(multi(..),and_v(v:after(952560 / 1800000000),1),0)` | SANE |
| bare `pk` add-wait / add-dl (and_n) | wsh, tap | `andor(pk(A),and_v(v:older(144)/after(952560),1),0)` | SANE |
| bare `pkh` add-wait (and_n) | wsh | `andor(pkh(A),..,0)` | SANE |
| key-only `thresh(2,pk,s:pk,s:pk)` (e) add-wait / add-dl (and_n) | wsh, tap | `andor(thresh(..),and_v(v:..,1),0)` | SANE |
| `thresh(1,..)`, `thresh(3,..)` (e) | wsh | and_n | SANE |
| lock-bearing `thresh(2,pk,s:pk,sln:older(144))` (d, not e) add-dl | wsh, tap | rule picks and_v: `and_v(v:after(D),thresh(..))` | SANE; the and_n form would be malleable (INSANE-ONLY), so the typed rule is load-bearing |
| `thresh(..,sln:after(900000))` (d, not e) add-wait | wsh | and_v form | SANE; and_n malleable |
| `and_v(v:pk(A),older(144))` add-dl h / t (and_v) | wsh, tap | `and_v(v:after(D),and_v(v:pk(A),older(144)))` | SANE |
| `and_v(v:pk(A),after(900000))` add-wait (and_v) | wsh, tap | | SANE |
| `and_v(v:multi(..),older(4032))` add-dl (and_v) | wsh | | SANE |
| `and_b(pk,s:pk)` add-wait / add-dl (and_n) | wsh | | SANE |
| `multi` add-wait / add-dl (and_n) | sh (Legacy) | | SANE |
| `multi_a` leaf add-wait / add-dl h / t (and_n) | tap | | SANE |

add-deadline in each non-root form, with `after`:

| form | ctx | member | verdict |
|---|---|---|---|
| X of `or_d` (h, t) | wsh, tap | `andor(pk(A),and_v(v:after(D),1),and_v(v:pk(B),older(144)))` | SANE |
| X of `or_d`, Z holds a height `after`; add-dl-time on X (cross-path) | wsh | `andor(multi(..),and_v(v:after(1800000000),1),and_v(v:pk(D),after(900000)))` | SANE (mixing only across paths) |
| X of `or_c` (h, t; Z with `older` and with `after`) | wsh, tap | `and_v(andor(pk(A),v:after(D),v:and_v(..)),pk(C))` | SANE |
| and_n form in `or_i`, in each child of `or_b`, in Z of `or_d`, nested `or_d` | wsh, tap | | SANE |
| and_v form: `andor` pair (Y B and Y K-headed), `j:` unit, Z of `or_d` | wsh, tap | | SANE |
| `n:`-headed X of `or_d` (split rewrite) | wsh | `andor(n:pk(A),and_v(v:after(D),1),pk(B))` | SANE |
| add-dl + `off` of the sibling in the same row (or_d → `andor(X,Y,0)`; or_c → `and_v(v:X,v:after(D))`) | wsh, tap | | SANE |
| add-dl-time on a branch below a root-unit height `after` | wsh | | INSANE-ONLY (mixing), as §4/§5a require `create` to refuse |

Verdict on check 1: every add-wait / add-deadline rewrite the spec
prescribes is sane in wsh, sh and tap, and the B,u,e test picks the right
form on every root unit tried (forcing and_n on a non-e thresh is
malleable). `after`/`older` typing is identical, as §5a claims. One harness
result contradicts a §5a premise; see I1.

### I1 (Important). The `sortedmulti` refusal rests on a row check that the pinned library passes; the `sortedmulti_a` leaf case is not covered at all

§5a (whole-script root paragraph) says a bare `sortedmulti` root "cannot
take either form ... the member is not valid miniscript and md1 cannot
encode it. `create` refuses such a row by the row check below". But the
row check's criteria are "well-typed, non-malleable, no timelock mixing,
within the script limits, at least one spending path", and at the rev
md-codec pins (ff4732e, which carries PR #915 moving `sortedmulti` into
`Terminal`), rust-miniscript parses `andor(sortedmulti(2,A,B,C),and_v(v:older(144),1),0)`
as **SANE** (harness R9), and likewise `andor(sortedmulti_a(2,A,B,C),..,0)`
in Tap (W2). md-codec's own `descriptor_route::terminal_to_node` also maps
an inner `Terminal::SortedMulti` to `Tag::SortedMulti` without refusing;
only `to_miniscript.rs:852` refuses it on the way back. So "md1 cannot
encode it" is not quite true either: the wire carries it, the conversion
to a descriptor refuses.

The tap case is not addressed anywhere: a `tr()` leaf `sortedmulti_a(..)`
is a **branch**, so add-wait or add-deadline on it is structurally valid
(D check passes) and wraps it in `andor(..)`, which BIP 386/388 and
md-codec forbid (sortedmulti_a only at a leaf's root). The fold's
paragraph speaks only of the bare `sortedmulti` root unit.

Scenario: an implementation (or the Go port) runs the row check as the
spec lists it, using rust-miniscript at the pinned rev. `create` accepts
`tr(NUMS,{sortedmulti_a(2,@0,@1,@2),and_v(v:pk(@3),older(52560))})` with a
row `add-deadline-height:+1 keep`; `member`/`address` build the member with
rust-miniscript's `Terminal::SortedMultiA` and hand out addresses. The
funds sit under a descriptor that Bitcoin Core rejects (BIP 386/383
place `sortedmulti_a`/`sortedmulti` only at the top of a leaf / of
`sh`/`wsh`), that BIP 388 signers cannot register, and that md-codec
refuses to render (`member --as md1`, and any code path through
`to_miniscript`). The heir's documented recovery path (`scantxoutset` over
the exported descriptors, §7) fails for that slot, and a second
implementation built on md-codec's conversion skips the member while the
first derives it. That is recovery failure and implementation divergence.

Fix: make the rule explicit and positional rather than inferred from
"valid miniscript": (a) add to §5a's row check (P) "no `sortedmulti` or
`sortedmulti_a` fragment except as the whole of a `wsh()`/`sh()` body or
of a tap leaf", checked on the md1 tree, since rust-miniscript at the
pinned rev accepts both nested; (b) say add-wait and add-deadline on a
unit that **is** a `sortedmulti` root or a `sortedmulti_a` leaf are
refused by `create` and marked unavailable by `mr units` (both cases, not
only the root); (c) consider making it a D rule instead ("add-wait /
add-deadline on a unit whose node is `sortedmulti` or `sortedmulti_a`"),
which is purely syntactic, costs nothing, and removes the divergence
entirely; (d) correct "md1 cannot encode it" to "md-codec refuses to
convert it to a descriptor (`to_miniscript.rs`)"; (e) add the tap-leaf
case to the test-vector list.

### M1 (Minor). Root units that carry no miniscript: key-path `tr()`, and `wpkh`/`pkh`/`sh(wpkh)`

§5a lists "a `tr()` with no script tree" among branchless templates whose
root unit "is **the whole script**", then two paragraphs later says the
key-path-only `tr()` root "carries no script, so every operation but keep
has no target there (D)". §4's enumerated D rule refuses add-wait /
add-deadline only "on a root unit that is not the whole script", which the
key-path root *is*, by the first sentence. md1 also encodes `wpkh(@0)`,
`pkh(@0)` and `sh(wpkh(@0))`, which now pass admission (lockless templates
are admitted, §4) and have a root unit with no miniscript to rewrite; the
spec says nothing about them. Scenario: one decoder follows §4's list and
accepts a card with `add-wait:144` on a `wpkh` root (then fails to build
that member and "names the one it skipped"), another follows the key-path
analogy and refuses the card (D). No release issues such a card (the row
check fails), so no funds are at risk, but the D rule is supposed to be
exact. Fix: define "a root unit with no script": the key path of a
key-path-only `tr()`, and the key of `wpkh`, top-level `pkh`, `sh(wpkh)`;
on it every operation but keep has no target (D), list it in §4's D
bullet, and drop "or a `tr()` with no script tree" from the "whole script"
sentence. Add `wpkh(@0)` to the test vectors (U = 1, S = 1 only).

### M2 (Minor). Far-lock t* at a first receivable epoch of 0 can be later than the real tip

The folded gap `D_k(e + j) − t*` is correct (see check 4 below), but t* =
min_k D_k(e − 1) − L is the earliest tip at which e is first receivable
only for e ≥ 1. For e = 0 every tip up to D_k(0) − L makes epoch 0 first
receivable, so the worst tip is the given tip, not D_k(−1) − L, and when
the given tip is earlier than D_k(−1) − L the check under-measures.
Anchor-only cards make this common: `create` admits an anchor with D(0)
up to tip + 10 years, and epoch 0 is then first receivable. Scenario:
anchor-only height card, D(0) = tip + 5 y, Δ = 65,536 blocks, a lock-up row
`add-deadline-height:+2` on a bare `multi`; real delay for a deposit at the
tip ≈ 5 y + 2Δ ≈ 7.5 y, computed (j + 1)Δ + L ≈ 3.8 y, so `--far-slot` is
not demanded. Funds are locked, not lost, and the per-row opening dates
are printed, hence Minor. Fix: t* = min(given tip, min_k D_k(e − 1) − L)
(which also covers `upgrade`'s epoch 0 without the special case).

### M3 (Minor). Set-end refusal names only a positive shift

§5 "One slot can end the whole set early (a positive shift, or a row that
produces a time lock in a height set)". A positive j on add-deadline (and
on to-deadline, pre-existing) also moves a lock A + (e + j)Δ toward the
range end and ends the set j epochs early. Likewise an `--epochs`
anchor-only **time** delta beside a height template ends a height set at
2038 (every D_k the header carries must be in range), with no row to name
and so, as written, no `--accept-set-end`. Fix: "a row with positive j
(shift, to-deadline, add-deadline), a row that produces a time lock in a
height set, or an opted-in time delta on a height set".

### M4 (Minor). Anchors have no lower bound

Validity bounds D_k(e) only from above ("a height below 500,000,000, a
time at most 2³¹ − 1"). Locks clamp from below, but an anchor-only D_k is
not a lock. A card with `anchor_time` = 100 decodes, e_time is computed
from a "time" of 100 s, and every add-deadline-time lock clamps to
500,000,000 (open). Deterministic, but a time anchor that reads as a height
is surely a mistake, and `--accept-anchor` lets it through `create`. Fix:
D rule `anchor_height` ≥ 1 and < 500,000,000, `anchor_time` ≥ 500,000,000
and ≤ 2³¹ − 1.

### M5 (Minor). Test-vector gap: bare `thresh` root unit

§5a names "a bare `thresh`" as a branchless template, and the harness shows
the typed rule is load-bearing there: a key-only thresh is e (and_n form,
sane), a lock-bearing one is d but not e (the and_n form is malleable, the
and_v form is sane). The branchless test vectors list `multi`, `pk`,
`sortedmulti` and key-path `tr()` only. Fix: add both thresh roots, with
add-wait and add-deadline.

### N1 (Nit). "the slot table can add locks later" (§4, epoch-less bullet)

The table is fixed at creation (§5). "Later" means later deposits, not
later rows; an owner could read it as the latter. Say "slots declared now
can carry locks the template lacks".

### N2 (Nit). `export` synopsis requires a tip or an epoch range

§7: `(--height H --time T … | --epochs a..b | --exhaustive)` is
mandatory, while the epoch-less text says `export` "needs no tip". Say
that for an epoch-less card the group is optional and defaults to
`--epochs 0..0`.

## Check 2: encoding

A decoder can parse and validate every card `create` issues, including
epoch-less and anchor-only ones. Parse order is flags, deltas, anchors, U,
S, preset/rows, seat map, then the md1 payload; nothing in a row depends
on the payload (the opcode fixes whether an argument follows and whether
it is zigzag), and U is carried for exactly that reason. The per-kind flag
states are closed: (no delta, no anchor), (delta, template `after()` as
anchor), (delta, header anchor); an anchor without its delta, an anchor
beside a template `after()` of its kind, and a delta with neither are D
refusals; an unused delta is accepted, which is what makes anchor-only
cards decodable without knowing about `--epochs`. "Some slot produces"
is syntactic (the template's `after()`, a to-deadline of a unit with that
kind of `older()`, an add-deadline of that kind), so a row whose
add-deadline unit is later swept away by a cascading `off` still requires
the delta; that is unambiguous as written. U is now 1…16 and written as U
(not U − 1); 0 and 17…31 are caught by the "U equals the walk" check.
Opcodes 10–15 are refused; keep has no opcode (mask bit 0), so a set mask
bit always carries a non-keep op. Issues found: M1 (root units without a
script) and M4 (anchor lower bounds); neither affects a card any release
issues.

## Check 3: funds safety without an epoch axis and with add-deadline

- **Epoch-less.** No row can produce an `after()` (to-deadline and
  add-deadline need a deadline function, D), so the deadline guardrail,
  the far-lock t* term, and the reorder range all collapse correctly to
  one deposit at the tip at epoch 0; the open test and lock-up window test
  are relative-only and unchanged; e_hi = 0 and every verb refuses e ≥ 1,
  so the heir's scan of the S slots of epoch 0 is exactly the set of
  receivable members. No miss found.
- **Anchor-only.** The owner's hand-out cap e ≤ e_hi(tip − 180 d) and the
  heir's e_hi use the same function over every D_k the header carries,
  including the opted-in one, so the default scan covers every member the
  owner can fund. A past epoch of an anchor-only older-only set can be
  handed out (no absolute lock trips the deadline guardrail), but it lies
  inside 0 … e_hi and is scanned. No miss found.
- **add-deadline.** Adds a lock, so it never opens a path early (open test
  holds; a clamped one needs `--accept-clamped`). It enters the reorder and
  lock-up tests as any absolute lock (last hand-out tip included), the
  deadline guardrail, epoch validity (so the last valid epoch accounts for
  j), and the scan argument "a slot's deadline at epoch e depends only on
  e, j and D_k". Timelock mixing it can create is caught by the row check
  (harness M1). Gaps: M2 (far-lock at e = 0), M3 (set-end naming).
- **Unlocked-path warning (Q18).** Sound as a warning; the lock-up
  guardrail already forces consent where the row removes the last
  unlocked path. No funds issue.

Can the heir's scan miss a funded member? Not through any path introduced
by this fold, provided I1 is fixed (otherwise a funded member can exist
that the documented Core scan cannot parse).

## Check 4: the far-lock gap D_k(e + j) − t*

Correct, and a real fix. Under the old D_k(e) − t* a to-deadline with
j > 0 was under-measured by j·Δ, so exactly the gross error the check
exists for (a large positive j) escaped it. With the value at evaluation
step 2 (A_k + (e + j)Δ_k), the gap is (j + 1)Δ + L at the worst tip phase,
independent of e, consistent with the "shift counts as j·Δ" rule and with
the j = 0 example ("`--min-lead` + Δ"); negative j (including clamped
locks) gives a gap at or below zero, never a false refusal. The same
formula for add-deadline, with slot 0's path opening at the deposit when
it had no lock, is right. The one defect is the boundary e = 0 (M2),
where t* is not the earliest tip; it predates the fold but anchor-only
cards make it reachable in ordinary use.

## Counts

Critical 0, Important 1 (I1), Minor 5 (M1–M5), Nit 2 (N1–N2).
