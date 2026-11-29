# REVIEW-mr1-r189: build readings of PR 44, Q1 to Q10, and its r187 and r188 folds

Counts: 0 / 1 / 3 / 2

## Scope

The whole fold, `git diff 0cf68d8 HEAD -- design/SPEC_refugium_mr1.md`
(416e3a6, 9bf73c9, 022f722), with the r188 fold (`HEAD~1..HEAD`) read
by `--word-diff` and every removed word checked (all removals are the
intended edits or rewraps; no text was lost). Regions: the status entry
L4588-4720, §5a *Rows must yield valid members* L7262-7356 and the
written-form note L7400-7450, §7 `decode` L14930-14938, §7 `export` heir
file L16105-16120, the no-member rules L16195-16312, *Members the row
check refuses* L16313-16371, the "finds nothing" property L16372-16382
and the footer L16433-16451.

Sources: the PR 44 build, `origin/pr44-build` `eb69b04` of
/home/claude/mr-build: `crates/mr-cli/src/export.rs` (the no-member and
`--next` cause lines L1264-1325, the refusal heads L1441-1505,
`count_members` L1764, `card_notes` L1829, the seat remedy pushes
L1165-1169, L1304, L1321), `crates/mr-codec/src/eval.rs`
(`check_written`, `MemberAnalysis`, `is_size_error`),
`crates/mr-codec/src/guard.rs` (`check_member_tree` L393-425,
`policy_warnings`, `no_descriptor_reason` L827), `error.rs`
`RowScriptSize` L2811-2818. Bitcoin facts unchanged since r188; not
rechecked.

Checks: every added line at most 74 characters (none over); no gendered
pronouns; backticks, double quotes and parentheses balance in each
touched block (the status entry's three surplus ")" are the quoted
`"cause)"`, §7's one likewise); "No wire change." present and true;
manual lockstep note present ((1), (2), (3), (7), (9), (10)).

## r188 findings: verification

| r188 | Fixed? | Where | Note |
|---|---|---|---|
| I-1 §4's warning ending P2WSH-only | Yes | L7344-7349; status (2) L4616-4617, (5) L4626-4630 | P2SH text added beside the P2WSH one. |
| I-2 written-form skips and "finds nothing" | Yes | property L4672-4674, L16372-16379; footer L16443-16451; Build impact L4707, tests L4715-4716 | Wording of "checking epoch 0 and E_s" over-claims for the note (M-3). Older "a run that skips a slot never does" summaries now disagree on no-path slots (M-2). |
| M-1 Build impact (2) names `is_size_error` only | Yes | L4682-4691 | `MemberAnalysis`, `error.rs`, `no_descriptor_reason` named; `upgrade` omitted (N-1). |
| M-2 search marked *default* | Yes | status L4610-4613; §5a L7311-7328 | "must search … a rule, not a choice"; *default* kept only for the wording, with a reason. |
| M-3 Q10 card with a seat missing: head unstated | Partly | L16248-16252; status L4666-4668; Build impact L4701-4703 | Head now given, but "as built" and "missing-seat lines kept" are untrue of the build for such a card (I-1); which head "above" is meant is ambiguous (M-1). |
| M-4 stale "the row check does not refuse" | Yes | L16293-16297 | Matches L16201 and the build's `members` count. |
| M-5 heir file says no valid member | Yes | L16114-16118 | |
| M-6 `--next` analogue head and keep clause | Yes | L16298-16308; Build impact L4704-4706, test L4714-4715 | The "else" head is ambiguous (M-1). |
| N-1 ragged line breaks | Yes | L7296-7297, L16200-16202, L16258-16259, L16271-16272 | The fold made a new one (N-2). |
| N-2 the push vs the script grows past 520 | Yes | L4692-4693 | |
| N-3 opaque pointer wording | Yes | L16238-16240, status L4655-4656 | |

## Findings

### I-1 "(each card's missing seats or cause …)", "as built", and "the missing-seat lines kept" are untrue of the build for a Q10 card's own missing seat

L16248-16256: "with a seat of some card missing, it is the empty-run
head above with "(each card's missing seats or cause are named
above)", as built … a seat missing from every seating still gets the
missing-seat lines"; status L4666-4668 ("as built (review r188 M-3)");
Build impact (10) L4701-4703 ("with a seat missing the head with … (as
built), … the missing-seat lines kept").

In `eb69b04` a range card whose valid members are all skipped has
`members == 0` (`count_members` drops row-check, written-form and
no-path members), so it never reaches the remedy pushes: L1165 needs
`members > 0` (`unscanned`), L1304 and L1321 need `narrowed`
(`seat_notes`). Such a card prints no missing-seat lines at all. The
parenthetical "(each card's missing seats or cause are named above)"
is chosen at L1487-1492 on `unscanned` (want-of-seat cards' lines),
not on `seat_notes`, so it appears only when another card in the run
lacks a seat for members it has; a Q10 card whose own seat is missing,
alone in an empty run, gets "(each card's cause is named above)". The
same holds for the `--next` analogue (its seat lines go to
`seat_notes`, L1304). r188 M-3's "the build prints …" quoted the text,
not the condition. An implementer told "as built" and "kept" changes
nothing and fails the spec's own test ("such a card with a seat
missing (the missing-seat lines, no want-of-seat refusal, the "missing
seats or cause" head)").

Fix: L16250-16251 "… are named above)" (*default*: the missing seat is
then part of the cause; review r188 M-3, r189 I-1), the text the
build gives when a want-of-seat card is in the run"; status L4667-4668
"above)", the text the build gives beside a want-of-seat card (review
r188 M-3, r189 I-1)"; Build impact (10) L4700-4703 replace "and with a
seat missing the head with "(each card's missing seats or cause are
named above)" (as built), never the want-of-seat refusal for such a
card, the missing-seat lines kept" by "and with a seat missing the
head with "(each card's missing seats or cause are named above)",
chosen on the card's own missing-seat lines too, not only on a
want-of-seat card's (the build keys it on `unscanned` alone), never
the want-of-seat refusal for such a card; and print the missing-seat
lines for a range card whose valid members are all skipped (the build
gives them only for `--next` targets, its range path needing
`members > 0`)".

### M-1 "the empty-run head above" and the `--next` "else" do not say which head

L16250 "it is the empty-run head above with "(each card's missing
seats or cause are named above)"": the nearest head above is the one
just given, "nothing to export: no member of the given cards is
scanned (…)", so a reader can swap only the parenthetical on it; the
build (and r188 M-3's fix text) mean "nothing to export: no descriptor
of the given cards, their seatings or bundle entries derives from the
keys and seeds given (…)". L16304-16306 repeats the ambiguity: "…
"nothing to export: no member of the given cards is scanned (each
card's cause is named above)" with no seat missing, else "(each card's
missing seats or cause are named above)"". The general empty-run rule
(L16214-16216 "(each card's missing seats are named above)", L16227
"(each card's cause is named above)") also never gives the mixed form,
which the build prints for an invalid card beside a seatless one.

Fix: L16249-16251 "with a seat of some card missing, the head is
"nothing to export: no descriptor of the given cards, their seatings
or bundle entries derives from the keys and seeds given (each card's
missing seats or cause are named above)", …"; L16305-16306 "…, else
the second, "nothing to export: no descriptor … derives from the keys
and seeds given (each card's missing seats or cause are named
above)""; and at L16227 add "; with both, "(each card's missing seats
or cause are named above)", as built".

### M-2 "a run that skips a slot never does" now contradicts the property for no-path slots

L6855-6856, L8610-8611, L8720-8721, L13280-13281, L16625-16626 each
gloss the property as "(§7 `export`: a run that skips a slot never
does)". A slot whose row leaves no spending path is skipped too, yet
the property (L16374-16381) and the Q10 line (L16236-16242: "a member
with no script holds nothing") let such a card find nothing. The fold
sharpened the property to row-check and written-form slots, so the
glosses are now the odd ones out.

Fix: in each, "(§7 `export`: a card with a row the row check refuses
or a slot whose written form fails never does)".

### M-3 The property's "checking epoch 0 and E_s" is said of the written-form note too

L16376-16379: "(§5a *Cheapest form of an added lock*; both named by
§4's warning or note, which every recovery verb prints, checking epoch
0 and E_s whatever the run's `--epochs`)". §5a (L7424-7445) judges the
written form once per slot at minimum lock values, or per member, in
which case a verb names only the members it derives; `member` and
`address` print only the asked member's line. The build's `export`
(`card_notes`) checks every slot of a range run once, which is what
the footer needs.

Fix: "(§5a *Cheapest form of an added lock*; named by §4's warning,
checked at epoch 0 and E_s, or by §5a's written-form note, which
`export` prints for every slot of a range run, whatever its
`--epochs`)", and at L16450 "as §4's warning and, for a range run,
that note print whatever the run's `--epochs`".

### N-1 Build impact (2) leaves `upgrade` out of the refusals

L4688-4689 "as the row check's cause in §4's warning, `member`,
`address` and `create`'s refusal": §5a (L7262) has `create` and
`upgrade` refuse alike. Fix: "`member`, `address`, `create` and
`upgrade`'s refusal".

### N-2 Ragged breaks the fold made

L4719-4720 now start a line with "/ 1 / 5 / 3 and 0 / 2 / 6 / 3"; reflow
so "0 / 1 / 5 / 3" stays on one line (e.g. break before
"`REVIEW-mr1-r188.md`"). L16380-16382 "any other card finds nothing
when a run over" / "its whole range finds no funds (…, r172" / "M-5)."
leaves a 7-character last line; reflow the paragraph.
