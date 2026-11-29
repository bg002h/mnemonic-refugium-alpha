# LEFTOVER-mr1-r1 — scoped review of 8d20c54, ad64d5a

Targets: commit 8d20c54 (fold FOLDR2c minors) and commit ad64d5a (upgrade of
an expired wallet prints the urgent sweep, still issues the card). Question:
did either change introduce a defect or contradiction with the rest of
`design/SPEC_refugium_mr1.md`?

Counts: 0C / 1I / 0M / 0N

## LO-1 (Important) — §4's `create` binding numbering (`@j=`) contradicts §7's synopsis and opening line (still `@i=`)

8d20c54 rewrote the "Owner side: bindings are checked" bullet in §4 (line
~162-166) so that `create` now takes keys as `@j=<mk1 or record>` in
**typed** numbering (translated internally to stored numbering), while
`upgrade` keeps `@i=` in **stored** numbering. Before this fold, both verbs
used `@i=` and the surrounding text was consistent.

The fold did not update the two other places in the spec that describe
`create`'s key-binding syntax, both of which still say `@i=`:

- §7's opening paragraph (line 426): "In `create`, `upgrade`, `member` and
  `address` every key is bound explicitly as `@i=<key>`" — lists `create`
  among the `@i=` verbs.
- `create`'s own command synopsis (line 463): `` `mr create <template> ...
  --keys @i=… …` `` — the CLI signature itself still shows `@i=`.

So the spec now says two different things about how a user is supposed to
type key bindings into `create`: §4 says `@j=` (typed numbering, the whole
point of FR2C-1/FR2C-2 — letting the user bind keys in the order they wrote
the template, with `create` doing the translation), while §7 (both the
general statement and `create`'s own synopsis) still says `@i=` (stored
numbering). This is exactly the "typed/stored numbering text vs §4/§7
wording" case named in the review brief.

This is not just a documentation nit: §7 is the tool's command reference,
the thing an implementer (or the Rust-then-Go port, per §8) reads for the
actual flag semantics. An implementation built off §7 alone would bind
`create`'s keys as stored numbering, silently defeating the FR2C-1/2 fix and
risking implementations diverging between what §4 promises and what §7
specifies for the same verb. Severity Important rather than Critical because
it is a spec self-consistency defect (not yet a shipped divergence), but it
should be fixed before implementation starts.

**Fix:** update line 426 to say `create` binds `@j=` (typed, translated) and
`upgrade`/`member`/`address` bind `@i=` (stored); update `create`'s synopsis
at line 463 to `--keys @j=… …`.

## No other defects found

- **Sweep plan (ad64d5a) vs §7a migration steps and `--for-spend` rules:**
  consistent. The three sweep commands upgrade now prints (`mr current
  --lead <lead>`, `mr address --epoch E' --slot 0`, `mr member --epoch 0
  --slot 0 --for-spend`) match §7a's steps (1)-(3) exactly, and slot 0 is
  never an "open" slot (§6's open-slot definition is slots 15-31 or ladder
  slots 1-14 with a short `older()`), so it needs no `--open-slot`.
  `--for-spend` already skips deadline/horizon guardrails (§6), which is
  required here since (0,0)'s deadline is by hypothesis past or near.
- **Deadline guardrail vs the new "main use case" ruling:** not a new
  contradiction. Even before ad64d5a, the general refuse-on-deadline rule
  (§6, "`create`, `upgrade`, `member` and `address` ... refuse a member ...
  unless `--accept-deadline`") was already followed by an `upgrade`-specific
  carve-out that only warned (never refused) on (0,0)'s deadline ("`upgrade`
  also prints (0, 0)'s deadlines with dates and warns when they are past or
  near"). ad64d5a only expands what the warning prints (the sweep commands);
  it does not change upgrade's refuse/warn behavior, so no new contradiction
  with the general rule is introduced. (`--accept-deadline` remains listed
  in `upgrade`'s flag synopsis; since (0,0) was already warn-only pre-change,
  this is pre-existing, not something ad64d5a introduced.)
- **Horizon guardrail and stale-tip check vs upgrading an expired wallet:**
  no interaction found that blocks or misleads the main use case. The
  horizon guardrail (e_hi) bounds which epochs an heir's default scan
  reaches going forward from the tip; it says nothing about (0,0), which is
  always in scan range. The stale-tip check (§7) only rejects a tip
  inconsistent with the anchor or below it; a genuinely current tip on an
  old, expired wallet passes normally. Neither guardrail was touched by
  either commit.
- **Seating-count definition (FR2C-4, 8d20c54) vs where K! is referenced:**
  the only other reference to `K!`/factorial counting is the same paragraph
  (`export --try-seatings`, line ~539); no other section restates or
  contradicts the count formula.
- **Role table / stored `--keys` line (FR2C-2/3):** consistent with §4's
  seating-rule text and with `member --as md1`'s later use of `@i=` stored
  bindings (line ~168, ~226).
