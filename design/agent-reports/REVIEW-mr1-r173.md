# REVIEW-mr1-r173 — fold of r172 (emitted targets, keep the card)

C / I / M / N = 0 / 0 / 2 / 4

Scope: `git diff HEAD~1 -- design/SPEC_refugium_mr1.md` on
`claude/project-thread-4lxmv5`, read in full, against r172's ten
findings. Sites read: status entry L4163-4330 and its Build impact;
§5a L6905-6925; SAME_ARGUMENTS L11657-11664; K! L14608-14620; privacy
line L14962-14970; empty-run rules L15034-15100; *Members the row check
refuses* L15100-15195; empty-scan causes L15250-15256. The M-4 claim
about `gap_continuation` was checked against
`origin/claude/project-thread-o0042a` `mr-codec/src/export.rs`: it
prints "`mr export SAME_ARGUMENTS --history {next_args}`" itself, so
dropping `--history` from SAME_ARGUMENTS removes the doubled flag with
no build change but the help text.

## Status of r172 findings

- **M-1: fixed.** A target with no descriptor under any seating is not
  emitted (§7, K!, status alike); its heads print in a refused run;
  a <reason> head prints once per target. Residual: M-1 below.
- **M-2: fixed.** "No call at all (no other member, bundle account or
  discovery account to scan)". Residual wording gap: N-1.
- **M-3: fixed in the sentence.** The refusal is judged over targets
  the row check does not refuse. The headline rule (L15040) is not
  amended: N-2.
- **M-4: fixed.** SAME_ARGUMENTS leaves out `--history` in L11659 and
  the status entry; Build impact says the gap continuation, its tests
  and the snapshot stand and only the definition changes. Matches the
  build.
- **M-5: fixed.** One rule (card property, never for a card with a
  refused row, whatever `--epochs`); definition, cause line, skip line
  agree. A cause-line gap remains: M-2 below.
- **N-1: fixed.** Caveat dropped from the skip line, the status entry
  and Build impact; the `--next 0:ENTRY` caveat is kept where needed.
- **N-2: fixed.** "seat @<i> missing" / "seats @<i>, @<j> missing";
  the empty-run parenthetical is "(each card's cause is named above)".
- **N-3: fixed.** §5a gives the size phrase (attachment: N-4).
- **N-4: fixed.** "and so every address of those descriptors".
- **N-5: fixed.** The skip line ends at "may hold funds" in a run whose
  `--next` targets cover every skipped member of the slot; Build
  impact tests now list the cause line, the privacy variant and the
  shortened skip line.

## Minor

**M-1. "Within the seatings K! bounds" is circular for a target that is
never emitted.** §7 (L15114-15117) says a head "is printed once per
seating, within the seatings K! bounds". K! (L14610-14614) counts only
the seatings of *emitted* members, and the same fold says a target with
no descriptor under any seating is not emitted. A target missing a seat
in every seating therefore has no seating counted, yet prints a head
per seating. Under `--try-seatings` that is the unbounded repetition
r172 M-1 raised; only the <reason> head was made once per target.
Fix: say missing-seat heads of a never-emitted target print once per
target, naming the seats missing in every seating, or count such a
target's seatings under K!.

**M-2. The empty-scan cause line cites a "skipped:" line the run may
not print.** L15253-15256 says, "on a card with a row the row check
refuses", "a skipped slot (its 'skipped: … owner policy' line) is not
scanned". The definition is deliberately card-wide "whatever the run's
`--epochs`", but the skip line is printed only for slots with such
members "in the run's epochs". A run whose `--epochs` miss the slot
prints the cause line with no skipped line to point at. Fix: "a slot the
row check refuses (§4's warning; a 'skipped: …' line when the run
reaches it)".

## Nit

**N-1. "Whose emitted members are all such targets" is vacuously true
of a run that emits nothing.** L15119-15121: a run of only no-descriptor
targets has no emitted member, so the sentence would give "nothing to
scan", exit 0, against the empty-run refusal (exit 1) two lines above.
Intent is clear from "prints their lines"; add "at least one".

**N-2. The headline refusal rule is not amended for M-3.** L15040-15042
still says a card "which emits none of them for want of a seat" refuses
the run; a skipped target whose descriptors print now emits one. The
override sits in a later sentence ("whatever its skipped targets
print"). Add "(judged over targets the row check does not refuse,
below)" to the rule.

**N-3. "A refused run prints the network line alone" (L14943) is now
false.** Missing-seat lines already printed before a refusal, and the
fold adds no-descriptor heads. The sentence is about the testnet note
and bitcoin.conf lines; say "none of the testnet note or bitcoin.conf
lines" instead of "alone".

**N-4. Wrap and attachment.** (a) §5a L6912-6915: "which for a script
over the size limit is ..." hangs on "the row check's or the duplicate
rule's own text"; it is only the row check's. (b) L6918 is a 28-character
short line mid-paragraph ("`export`, while `member` and"), and L14968
ends a paragraph on an 18-character line ("r172 N-4)."); both reflow.

## Checked, no finding

- **Line length.** No added line has content over 74 characters; the
  three 75/76-character diff lines are status-entry lines whose "> "
  prefix is the excess (content 73/74).
- **Pronouns.** None gendered in the added lines.
- **Balance.** Quotes, parentheses and backticks balance in the status
  entry, the empty-run block, *Members the row check refuses*, the
  privacy line and the cause line (counted by script).
- **Status entry against §7.** The emitted definition, once-per-target
  <reason> head, "nothing to scan" close, SAME_ARGUMENTS, cause line,
  privacy variant and Build impact (2) match §7 and each other.
- **SAME_ARGUMENTS (L11659) and the discovery and next-window stems.**
  Quick-run stems carry no `--history`; the `--history` continuation
  prints its own. No contradiction.
- **§5a warning.** Matches the status entry's size phrase.
