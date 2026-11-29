# REVIEW-mr1-r75: Q39's default adopted (the cross-card-impossible print)

**Scope.** This round reviews the working tree against `14182e9`
(`git diff 14182e9 -- design/SPEC_refugium_mr1.md`): 41 '-' lines, all
read. The fold record is `design/agent-reports/FOLD-e48.md`, "Q39
default".

**Counts: 0 Critical / 0 Important / 2 Minor / 2 Nit.**

## Verified

- **Trigger claim: a hot child exists only with `--hot-child`.** This
  holds in the spec.
  - `--hot` requires `--hot-child`, a usage error (L9233).
  - `--hot-on` requires `--hot`.
  - `--first-hot-child` without `--hot-child` is refused.
  - The hot-child search runs from `--hot-child`'s parent, in `create`
    and `upgrade` (L5967, L6924, L10975).
  - `--hot-child` without `--hot` (the cheap wallet alone, L176) still
    makes a hot child. Triggering on `--hot-child` rather than `--hot`
    is therefore right, since the guardrail across the given cards
    applies to that child too.
  - No other route in `create` or `upgrade` makes one.
- **Consistency with §5c.**
  - The md1 paragraph (L6649–6651) now says that where nothing decides,
    there is no refusal and no letter-only line, and points to the
    print.
  - The print's selection ("a seat that no fingerprint, identified key
    or candidate key decides (above)") uses the same three routes in the
    same order as that paragraph and the guardrail.
  - The set-aside md1 is excluded on both sides.
  - The `--seeds` route works through seat letters, so dropping "no
    `--seeds`" is correct for an md1.
- **Ruling (2)'s scope.** §2 already lists the cross-card-impossible
  print among the readers that take `00000000` as no fingerprint. The
  new text says the same ("counts as no fingerprint there (§2)").
- **The per-seat change.** A partly TLV-keyed md1 is now listed for its
  undecided seats, and its keyed seats count as decided. The same holds
  for an md1 whose `--sibling-keys` cover only some paths. This is the
  correct reading of the purpose. It differs from the build:
  `crosscard_impossible` drops any card with `has_sibling_keys` or any
  identified key. Build impact (4) covers the difference ("one line per
  given md1 with an undecided seat").
- **Build impact (4).** The function named (`create.rs`
  `crosscard_impossible`) and its current condition (`seeds` gives
  `None`) are as stated at `e808d37`. M14 is the plan's next milestone
  (Core regtest end-to-end; `IMPLEMENTATION_PLAN_mr_v0_1.md` L82).
- **"The build agreeing" cannot be checked from the repository.** The
  build branch has no commit after `e808d37`. I take it from the fold
  record and the coordinator.
- **'-' lines.** All 41 were read:
  - the status header and the r74 lines, re-dated;
  - the E47 amendment header;
  - status (f)'s open sentence and Build impact (1) and (3)'s tail, with
    (3)'s words kept;
  - the §5c "Where nothing decides" line;
  - the 11 lines of the old print paragraph. The `00000000` point is
    kept. The Pubkeys TLV point is kept, now per seat;
  - the 17 lines of the open Q39. The problem statement is kept in the
    closed text.

  No requirement or vector was lost.

## Minor

### m-1. The E47 fold entry still adopts the old print condition and says it matches the build

**Where.**
- E47 fold status: reading (p) at L2596–2598 ("(p) the
  cross-card-impossible print's text and its condition, one line naming
  every such card (§5c)").
- Build impact (11) at L2627–2628 ("the texts, the seed count, the
  cross-card-impossible print and the checklist order: match the build
  default").

**Problem.** Both now describe a text and condition that §5c no longer
has. The r73 fold annotated the same entry's Build impact (3) when the
owner's ruling closed it, so the precedent is to annotate here too.

**Fix.**
- In (p), after "(§5c)", add: "(superseded: the print's trigger and
  text are §9 Q39's, closed 2026-10-01; the E47 amendment entry below)".
- In Build impact (11), after "the cross-card-impossible print", add:
  "(as built then; the spec now differs, the E47 amendment's Build
  impact (4))".

### m-2. Status (f) still states the old whole-card exclusion, and Build impact (1)'s exception leaves out the selection

**Where.** E47 amendment status (f), L2877–2879, and Build impact (1),
L2887–2888.

**Problem.**
- (f) opens with "(f) the cross-card-impossible print reads `00000000`
  as no fingerprint and does not list an md1 whose Pubkeys TLV keys a
  seat (§5c)". It then adopts a per-seat rule under which such an md1
  is listed for its undecided seats. That first clause now contradicts
  §5c L7472–7473 ("a seat the card's Pubkeys TLV keys is decided, so it
  is not listed").
- Build impact (1) excepts only "(f) but for its trigger and text". The
  selection, which seats and cards are listed, also differs from the
  build (see Verified).

**Fix.**
- In (f), change the clause to: "does not list a seat its Pubkeys TLV
  keys (as built, it does not list an md1 whose Pubkeys TLV keys any
  seat, or that was given `--sibling-keys`)".
- In Build impact (1), change the exception to: "and (f) but for its
  trigger, its selection (per seat) and its text (4)".

## Nit

### n-1. The as-built print is described in muddled terms

**Where.** Status (f) L2880 and §9 Q39 L11665: "so it never reports a
check it could not make".

**Problem.** The print exists to report a check that could not be made.
The point is that, as built, it appears only where there was no check
to make.

**Fix.** "so it appears only where there is no hot child and so nothing
to check".

### n-2. Q39's closed form departs from §9's convention

**Where.** §9 Q39 L11662–11663.

**Problem.** Closed §9 entries open with the parenthetical "(Closed,
<who> <date>: …)", as Q31–Q34 and Q37 do. Q39 instead reads "**Closed**
as *default* (spec thread, 2026-10-01; …)".

**Fix.** "39. (Closed as *default*, spec thread 2026-10-01, the build
agreeing: the print runs on `--hot-child` runs.) **The
cross-card-impossible print** …".
