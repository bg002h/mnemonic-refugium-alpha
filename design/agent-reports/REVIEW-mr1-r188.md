# REVIEW-mr1-r188: build readings of PR 44, Q1 to Q10, and its r187 fold

Counts: 0 / 2 / 6 / 3

## Scope

The whole fold, `git diff 0cf68d8 HEAD -- design/SPEC_refugium_mr1.md`
(416e3a6 + 9bf73c9), with the r187 fold (`HEAD~1..HEAD`) read line by
line: the status entry "Build readings of PR 44, Q1 to Q10" (L4588-4695),
§5a *Rows must yield valid members* (L7238-7330), §7 `export` from the
heir file to *Members the row check refuses* and the "finds nothing"
property (L16047-16345), and the finds-nothing footer (L16395-16411).

Sources checked: the PR 44 build at `origin/pr44-build` (eb69b04) of
/home/claude/mr-build (not yet merged into `claude/project-thread-o0042a`,
the branch the Build impact names, as every entry does):
`mr-codec/src/eval.rs` `is_size_error` and `member_analysis`,
`guard.rs` `check_member_tree`, `row_check_skip`, `threshold_epoch`,
`no_descriptor_reason`, `error.rs` `RowScriptSize`, `export.rs`
`skipped_target_head`, `mr-cli/src/export.rs` (empty-run refusal,
invalid-card line), `decode.rs` (prints `policy_warnings` and
`written_form_notes`). The vendored rust-miniscript
(`vendor/miniscript/src/miniscript/limits.rs`: `MAX_OPS_PER_SCRIPT` =
201, `MAX_STANDARD_P2WSH_SCRIPT_SIZE` = 3600, `MAX_SCRIPT_ELEMENT_SIZE` =
520; `context.rs`: Legacy `check_global_consensus_validity` refuses
`pk_cost > 520` as `MaxRedeemScriptSizeExceeded`, Segwitv0
`check_global_policy_validity` refuses `pk_cost > 3600` as
`MaxWitnessScriptSizeExceeded`, both run per node in `from_ast` at
parse; the op count is `check_local_consensus_validity`, run only by
`sanity_check`; `descriptor/sh.rs` `from_tree` takes a bare body in
`Legacy`). Script-number arithmetic: 8,388,607 = 0x7FFFFF is 3 data
bytes (push 4); 8,388,608 needs a 0x00 sign byte, 4 data bytes (push
5): the §5a claim holds.

Checks run: every added line at most 74 characters (awk, none over);
no gendered pronouns in added lines; backticks and double quotes
balance in each touched block; the parenthesis surplus (-3 in the
status entry, -1 in §7) is the quoted `"cause)"` alone; "No wire
change." present (L4694-4695) and true (texts and exit codes only);
manual lockstep note present, now listing (2).

## r187 findings: verification

| r187 | Fixed? | Where | Note |
|---|---|---|---|
| I-1 written-form skips drop "keep this card" | Yes | L16209-16214, status L4654-4658, tests L4686-4687 | Keep clause kept for row-check and written-form skips; ends at "cause)" only for no-path skips alone. Knock-on: the "finds nothing" property and footer still exempt written-form skips (I-2 below). |
| M-1 row check names the size, not the op count | Yes | L7295-7297, status L4605-4606 | Matches `check_member_tree` (size before sanity) and rust-miniscript (size global at parse, ops in `sanity_check`). |
| M-2 bare `sh()` 520-byte limit | Partly | L7298-7305, L16295-16296, L16311-16312, status L4607-4615, Build impact L4671-4678 | §5a and §7 fixed, facts right; §4's warning ending still gives the P2WSH text only (I-1 below); Build impact names `is_size_error` alone (M-1 below); the search, now required, is still marked *default* (M-2 below). |
| M-3 "(named above)" points at nothing | Yes | L16206-16209 | Pointer to `mr decode`, which prints §4's warnings and the written-form notes (`decode.rs` L20, L26), so all three causes are named. Wording opaque (N-3). |
| M-4 missing-seat refusal vs the new line | Partly | L16149-16150, L16219-16223 | Range case settled; L16256-16258 still judges over "targets the row check does not refuse" (M-4 below); the head for a Q10 card with a seat missing is unstated (M-3 below). |
| M-5 empty-run head blames the keys | Partly | L16215-16219 | New head when no seat is missing; the `--next` analogue keeps the old head (M-6 below). |
| N-1 undecided seats labelled "missing" | Yes | L16322-16330, status L4636-4642, Build impact (9) | Three forms given; build change listed. |
| N-2 "(the build had printed none)" | Yes | L4593-4594 | |
| N-3 ragged breaks; *default* reason not in §5a | Partly | L7271-7273 fixed; others not | See N-1 and M-2 below. |

## Findings

### I-1 §4's warning ending still says every size failure is P2WSH's

L7316-7320 (§4's warning ending, in §5a): "<refusal> (the row check's
or the duplicate rule's own text; the row check's, for a script over
the size limit, is "its P2WSH script is over 3,600 bytes, which is not
standard", never "not well-typed" …)". A bare `sh()` body over 520
bytes is "a script over the size limit", so this sentence still
mandates the P2WSH text for it, against L7303-7305 (the P2SH text) and
the Build impact (2), which requires the P2SH text "as the row check's
cause", and §4's warning prints the row check's cause. The status
entry's (5) (L4622-4625) also says the spec gives the size cause "in
§4's warning, the 'skipped: …' line and the no-descriptor head alike,
as it now gives the `sh()` one", which is untrue of §4's warning. The
build shows the risk: `error.rs` `RowScriptSize` documents this very
sentence as its source and hard-codes the P2WSH text, so a port that
widens the size test keeps the wrong text in §4's warning, `member`,
`address` and `create`'s refusal.

Fix (L7318-7320): "… the row check's, for a script over the size
limit, is "its P2WSH script is over 3,600 bytes, which is not
standard", or, for a bare `sh()` body, "its P2SH script is over 520
bytes, the most a spend may push" (above), never "not well-typed",
review r171 M-4, r172 N-3, r173 N-4, r187 M-2), …".

### I-2 Written-form skips: the "finds nothing" property still discards the card

L16336-16344 ("**"`mr export` on it finds nothing"**" … "a card any of
whose rows the row check refuses … never finds nothing, as its skipped
members may hold funds `mr` cannot scan: keep it; any other card finds
nothing when a run over its whole range finds no funds") and the footer
L16407-16411 (only "a row the row check refuses … keep this card").
The r187 I-1 fix rests on "a row-check or written-form skip, whose
member a release may write and its owner fund" (L16211-16214) and so
keeps "keep this card" for a written-form skip. But the property that
§4, §5c, §7 `create` and §7a use to let an owner drop an old card
(keep it "until `mr export` on it finds nothing") still lets a card
whose only skips are written-form failures "find nothing" after a
whole-range run, and the footer gives that run no keep advice; the
slot note ("internal error (a bug) … please report it") gives none
either. An owner can then discard a card whose skipped members, by the
fold's own reasoning, may hold funds. Only a narrowed run where every
valid member is skipped (Q10) gets the keep advice.

Fix (L16338-16342): "a card any of whose rows the row check refuses,
or any of whose slots' written form fails (§5a *Cheapest form of an
added lock*; both named by §4's warning or note, which every recovery
verb prints, checking epoch 0 and E_s whatever the run's `--epochs`),
never finds nothing, as its skipped members may hold funds `mr` cannot
scan: keep it (review r188 I-2)"; and in the footer (L16407-16411) add
"or a slot whose written form fails (its 'note: … internal error'
line above)" beside the row-check case. Build impact (10): add the
footer text and a test (a whole-range run with a written-form slot
prints the keep clause).

### M-1 Build impact (2) names `is_size_error` only

L4671-4678. "`eval.rs` `is_size_error` matches
`MaxWitnessScriptSizeExceeded` only … it must print 'its P2SH script
is over 520 bytes …'". Widening `is_size_error` to
`MaxRedeemScriptSizeExceeded`, the change the paragraph points at,
gives the wrong text twice: `check_member_tree` maps any `size_error`
to `Error::RowScriptSize`, whose `#[error]` text (`error.rs` L2815-
2817) is the P2WSH one, and `guard.rs` `no_descriptor_reason` returns
the P2WSH phrase for any `size_error`. An implementer following the
paragraph's pointer would pass the test only if the test checks the
text. Fix: "(2) the build must change: `eval.rs` `is_size_error`
matches `MaxWitnessScriptSizeExceeded` only, so a bare `sh()` body
over 520 bytes (`MaxRedeemScriptSizeExceeded`) reads 'not well-typed:
…'; `MemberAnalysis` must tell the two sizes apart, `error.rs` gain a
P2SH size error (or `RowScriptSize` a context) with the text 'its P2SH
script is over 520 bytes, the most a spend may push', and `guard.rs`
`no_descriptor_reason` return that phrase for it; …".

### M-2 The threshold search is now required, yet marked *default*

Status L4611 ("§5a now says both, the search *default*, as built"),
§5a L7287-7289 ("(*default* note, PR 44 build reading Q2, review r187
M-1, M-2)") and L7302-7303 ("an implementation searches … (as built,
…)"). Under r187 M-2 the search is needed for correctness: a port that
assumes epoch 0 puts a bare `sh()` member over 520 bytes into a call
Core refuses, failing every other member's scan (r168 C-1). A
*default* marks a choice a port may make otherwise; this is not one.
The reason r187 N-3 asked to copy into §5a ("cheap, unit-tested, and
right should a bound change") was dropped from the status entry, and
§5a's "*default* note" still has no reason. Fix: status L4611 "§5a now
says both, the search required, as built"; §5a L7288 "(PR 44 build
reading Q2, review r187 M-1, M-2)" without "*default* note"; L7302
"an implementation must search for the size's threshold epoch, never
assuming epoch 0 (as built, the search taking any cause)".

### M-3 Q10 card with a seat missing: the empty-run head is unstated

L16215-16223. The new head is given "with no seat of any card
missing", and the want-of-seat refusal "is never given for such a
card". When a Q10 card also has a seat missing from every seating and
the run is empty, neither head is named: the want-of-seat refusal is
excluded, the new head is conditioned away, and the old empty-run head
(L16180-16183) has the parentheses "(each card's missing seats are
named above)" and, for invalid cards, "(each card's cause is named
above)", with no form for both. The build prints "(each card's missing
seats or cause are named above)" (`mr-cli/src/export.rs` L1490-1492),
a text the spec never gives. Fix (after L16219): "with a seat of some
card missing, the head is the empty-run one, 'nothing to export: no
descriptor of the given cards, their seatings or bundle entries
derives from the keys and seeds given (each card's missing seats or
cause are named above)', as built (*default*: the missing seat is then
part of the cause)".

### M-4 Stale "the row check does not refuse" beside the widened rule

L16256-16260: "the refusal for want of a seat is judged over the
card's targets the row check does not refuse". L16149-16150 now says
"judged over the members and targets no skip removes", and L16262-
16276 already exempt `--next` targets skipped by a written-form
failure or a no-path row from the missing-seat refusal. A `--next`
target with a written-form failure on a card with a missing seat is
inside L16258's set and outside L16149's: the two give opposite
answers on whether the want-of-seat refusal fires. Fix (L16257-16258):
"… the refusal for want of a seat is judged over the card's targets no
skip removes (the row check, a written-form failure or a row with no
spending path), and a card whose such targets …".

### M-5 The heir file says a no-member card has no valid member

L16084-16088: "A card with no member to emit says why in the file as
on stdout …; since E51 item 3 such a card is one with no valid member
in the run's range, a card that emits no member for want of a seat
refusing the run with no heir file". Q10 adds a third kind, a card
whose valid members are all skipped, and its line goes "at the heir
file's head" (L16201, L16214-16215 "treated as the invalid-card line
is"). The sentence now excludes it. Fix: "… such a card is one with no
valid member in the run's range, or one whose valid members are all
skipped (its 'no member … is scanned' line, below), a card that emits
no member for want of a seat refusing the run with no heir file".

### M-6 The `--next` analogue keeps the head the fold fixed for ranges

L16261-16271. A card whose `--next` targets are all written-form or
no-path skips emits nothing (only a row-check target prints
descriptors), so a run of such targets alone is refused with the old
head "no descriptor … derives from the keys and seeds given (each
card's cause is named above)": the keys are blamed, the harm r187 M-5
fixed for ranges. Its cause "its written form fails (an internal
error)" also has no keep advice, the harm r187 I-1 fixed for ranges.
Fix: at L16270-16271 "in an empty run refused, with the head 'nothing
to export: no member of the given cards is scanned (each card's cause
is named above)' when no seat is missing (above)", and at L16267
"its written form fails (an internal error; keep this card)". Add both
to Build impact (10) with a test.

### N-1 Ragged line breaks remain or are new

L7272-7274 ("<cause>", as built" on its own short line, then "(review
r168 I-3)"), L16150-16152 ("refusal, not a" then "usage error)", new
in this fold), L16230-16232 ("\"receive:\" and \"change:\" lines" then
"(below)"), L16243-16245 ("that fills it," on its own). Reflow each
paragraph; r187 N-3 is only partly folded.

### N-2 Build impact test: the push grows a byte, the script passes 520

L4676-4678: "an `sh()` slot whose `after()` height push grows past 520
bytes after epoch 0". The push grows from 4 to 5 bytes; the script
grows past 520. Fix: "an `sh()` slot whose script grows past 520 bytes
after epoch 0, an `after()` height crossing 8,388,608".

### N-3 "names a cause's place that every output has" is opaque

L16207-16209: "…", which names a cause's place that every output has,
the heir file included (review r187 M-3)". Fix: "…", a pointer that
holds in every output, the heir file included, where no cause of a
no-path or written-form skip is printed (review r187 M-3)".
