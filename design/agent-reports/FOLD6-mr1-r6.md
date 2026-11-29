# FOLD6-mr1-r6 — scoped re-review of fold 6

- **Target:** `design/SPEC_refugium_mr1.md` at commit `7126ebb` (fold 6),
  responding to `FOLD5-mr1-r5.md`.
- **Date:** 2026-09-26. **Reviewer:** independent agent, not the author.
- **Scope:** (1) does fold 6 close F5-1 and F5-2; (2) did the changed text
  (§7 tip-check preamble) introduce a new defect, specifically whether the
  anchor decides any member or card byte, and whether refreshing it per
  release can make two tool versions derive different members/scan ranges.
  No fresh audit of untouched text.

**Counts (new findings): 0C / 1I / 0M / 0N**

## Verdicts

| ID | Verdict | Note |
|---|---|---|
| F5-1 | closed, with a residual (F6-1) | The fixed-anchor-forever design that made tolerance grow without bound relative to a single frozen anchor is replaced: "the anchor decides no member and no card byte, so it is not frozen per version: each tool release refreshes it to a recent block, which keeps the tolerance near 180 days." This does solve the mathematical problem FOLD5 measured (a single anchor aging 22+ years lets a ~625-day typo through) **for a heir/owner running a current-enough tool release**. It does not address what happens when the binary actually run is itself decades old (see F6-1). |
| F5-2 | closed | §7 preamble now reads "`create`, `upgrade`, `current`, `address`, and `member` without `--for-spend`," which no longer groups `address` with `member` as if both could take `--for-spend`. Confirmed against `address`'s flag list (line 332–333, no `--for-spend`) and the exclusion list ("`member --for-spend`" only) — consistent. |

No prior ID left open by this fold except the residual on F5-1 recorded as new finding F6-1.

## Question 2 — does the anchor decide any member or card byte, and can refreshing it split tool versions?

Checked every place the anchor/tip appears:

- **§3 frozen-per-version list** (lines 79–85): names "the stride of 32, the
  branch formula, the slot table, the minimums, the ladder and the
  locked-branch algorithm," and separately "the e_hi function, the default
  horizon … and the 9-minute block conversion." The anchor is **not** in
  this list, confirming the commit's stated gate.
- **§5** (member/branch derivation, e_hi formula at lines 359–372): e_hi is
  computed from the **caller-supplied** tip (`--height`/`--time`) and the
  frozen default horizon — the anchor never enters this formula. Two tool
  versions given the *same* `--height`/`--time` input therefore compute the
  *same* e_hi, the same branch/slot table, and encode the same card bytes,
  regardless of which anchor each version carries.
- **§7 e_hi and tip-check text** (lines 283–303): the anchor is used only to
  accept-or-refuse/warn on the supplied tip before it is handed to the
  (anchor-independent) e_hi function. It is a gate on the input, not an
  input to derivation.

So the claim holds: refreshing the anchor per release changes only whether
a given tip is accepted without `--accept-tip`, never what member, script,
or card byte results from an accepted tip. Two tool versions fed the same
tip and keys always derive the same members and scan ranges.

### Residual risk: a years-old binary

The fix's safety depends on an assumption the changed text does not state:
that the binary actually invoked carries a recently-refreshed anchor. `mr`
is specified as an **offline** tool (§7 header) for **heir recovery**,
which by the spec's own design (10-year default horizon, "every set ends"
warnings out to 2038/height 500,000,000) is expected to be used by
someone other than the owner, potentially decades after the card was
engraved, from whatever preserved binary/media survives — not necessarily
the latest release. If that binary's embedded anchor is itself 22+ years
stale (FOLD5's own worked example: a 625-day-discrepancy height typo is
caught through year ~20 but silently passes from ~year 22 onward), the
exact F5-1 defect reappears for that binary, unmitigated by the fact that
*other, newer* binaries would have refreshed anchors. The spec has no
mechanism tying anchor freshness to the age of the binary in the heir's
hand (no expiry, no "refuse if this binary is itself N years old," no
pointer to re-derive/re-verify against a newer release before trusting the
tip check) — this is nowhere in §3, §5, or §7.

This is worse than telling the user nothing: the fold's prose reads as a
general fix ("keeps the tolerance near 180 days," full stop), which would
lead an implementer or a future reviewer to treat F5-1 as fully closed
rather than closed-conditional-on-update-cadence — precisely the kind of
silent gap the tip check exists to eliminate elsewhere. Filed as F6-1.

## New findings

### F6-1 — Important — the anchor-refresh fix for F5-1 assumes tool updates reach the binary actually used, which conflicts with `mr`'s own offline/long-horizon heir-recovery design
**Section:** §7 preamble (tip-check tolerance / anchor refresh).
Fold 6 solves F5-1's unbounded-tolerance problem by refreshing the anchor
each tool release rather than freezing it once. That is sound *if* the
binary being run has a recent anchor. But `mr` is specified as an offline
tool meant to be used by an heir, potentially many years after the owner
engraved the card, from whatever copy of the tool was preserved alongside
it (the spec's own horizon defaults and "every set ends" language plan for
decade-plus timelines). Nothing in §3, §5, or §7 ties the tolerance's
safety to the age of the binary itself, or requires/checks that a fresher
release is used before trusting the tip check. A heir running a 22+-year-old
preserved binary reintroduces exactly the gap FOLD5 measured for F5-1: a
moderate height typo (e.g. the ~625-day-discrepancy digit transposition)
stops being refused, silently moving e_hi and risking the owner's/heir's
funds falling outside the default scan — the same funds-recovery failure
mode the check exists to close, now gated on binary age instead of anchor
age, with no gate against a stale binary.
**Fix:** Either (a) give the tool an explicit shelf-life check independent
of the tip check — e.g. refuse or loudly warn when the binary's own
embedded build/anchor date is itself more than N years old, pointing the
user at a newer release or a fallback verification path — or (b) state
plainly in §7 that the tip-check's safety is conditional on running a
tool release from within the last ~decade, and give heirs a way to verify
that without network access (e.g. compare the embedded anchor's block
height against an independently-known checkpoint).
