# REVIEW-mr1-r190: build readings of PR 44, Q1 to Q12 and N-4, and its r187 to r189 folds

Counts: 0 / 2 / 4 / 3

## Scope

The whole fold, `git diff 0cf68d8 HEAD -- design/SPEC_refugium_mr1.md`
(416e3a6, 9bf73c9, 022f722, 8a21b3c), with the r189 fold and readings
Q11, Q12 and N-4 (`HEAD~1..HEAD`) read by `--word-diff`. Every removed
word in the rewrapped regions (§4 *Order of a move* L6889-6894, §5c
L8650-8656 and the extra-plate paragraph L8760-8766, §7 `create`'s
sibling note L13321-13326, §7a L16675-16680, §7 `export` L16274-16356,
L16426-16436, footer L16496-16504) is either an intended edit or a
rewrap; no text was lost or altered.

Sources: PR 44 build `eb69b04` of /home/claude/mr-build:
`crates/mr-cli/src/common.rs` (`Report::warn` L324-330, `note`
L371), `crates/mr-cli/src/export.rs` (policy warnings L950-952,
`card_notes` L1087, L1829; the no-member branch L1264-1325; refusal
heads L1441-1505; the K! check L2137-2159),
`crates/mr-codec/src/describe.rs` (`OpMark::text` L148-156,
`row_check_mark` L219-233), `crates/mr-codec/src/guard.rs`
(`check_member_tree` L393-425), `crates/mr-codec/src/error.rs`
(`RowCheck`, `RowScriptSize` L2796-2818). Head `29fd7a9` is not
available here: the Q12 "would be over" texts, the N-4 targets-only
refusal without its time clause, and any Q11 change since `eb69b04`
could not be checked; they are taken as the build thread reports them.

Checks: every added line at most 74 characters (none over); no gendered
pronouns; double quotes, backticks and parentheses balance in each
touched block (the status entry's three surplus ")" are the three
quoted `"cause)"`); "No wire change." present and true (all thirteen
readings are of `mr` output text; no card field changes); manual
`45-mr.md` lockstep note present, "(1), (2), (3), (7) and (9) to (13)",
which covers every reading that changes printed text.

## r189 findings: verification

| r189 | Fixed? | Where | Note |
|---|---|---|---|
| I-1 "as built" and "missing-seat lines kept" untrue for a Q10 card's own seat | Yes | §7 L16297-16308; status L4665-4672; Build impact (10) L4723-4731, tests L4737-4739 | "as built" gone; the text is now "the text the build gives beside a want-of-seat card"; Build impact asks for the head keyed on the card's own seat lines and for the range card's missing-seat lines; checked against `eb69b04` L1264-1325 (range path never pushes `seat_notes`). The fix line breaks into a nested blockquote (M-4). |
| M-1 which head is meant | Yes | §7 L16297-16303, L16349-16352; general rule L16274-16277 | Both heads spelled in full; the mixed parenthesis for an invalid card beside a seatless one is "as built", confirmed at `eb69b04` L1487-1492. A run with both an invalid card and a Q10 card is still unspecified (M-2). |
| M-2 "a run that skips a slot never does" glosses | Yes | L6893, L8654, L8764, L13325, L16679 | Five glosses changed. The status calls them "§4, §5c and §7a"; L13325 is §7 `create` (N-1). The r31 fold log at L759 keeps the old gloss (N-2). |
| M-3 "checking epoch 0 and E_s" said of the note | Yes | L16428-16432; footer L16502-16503 | Matches `card_notes` (once per slot among the run's pairs). |
| N-1 `upgrade` left out | Yes | L4711 | |
| N-2 ragged breaks | Yes | L4750-4751; L16432-16435 | |

## Findings

### I-1 Build impact's basis is `eb69b04`, but (12) and (13) are "as built" only at `29fd7a9`

Status L4689-4699, L4700-4702, L4748-4750; §5a L7329-7333; §7
L15768-15774. The status head says Q11, Q12 and N-4 are read "from the
build at head `29fd7a9`", while Build impact says "the readings are of
the PR 44 build at `origin/pr44-build` `eb69b04`" and "(1), (3) to (8)
and (13) none: each matches the PR 44 build". At `eb69b04`:

- (13): `export.rs` L2154-2158 appends "; the scan would take {time}
  per window" to every K! refusal, a targets-only card included (the
  return at L2137 needs `emitted == 0`, not `members == 0`), so (13)
  is a change from `eb69b04`, not "none".
- (12): `describe.rs` L231 maps `Error::RowScriptSize` by
  `other.to_string()`, so the P2WSH mark reads "refused by the member
  row check (slot <s>, epoch <e>: its P2WSH script is over 3,600 bytes,
  which is not standard)" (`error.rs` L2815-2817), not "its P2WSH script
  would be over 3,600 bytes, which is not standard"; "the build must
  change for the `sh()` mark only" is false from `eb69b04`.

An implementer working from the stated basis (or from the branch
`claude/project-thread-o0042a`, older still) leaves both unchanged.

Fix: L4700-4702 "(the readings are of the PR 44 build at
`origin/pr44-build` `eb69b04`, Q11, Q12 and N-4 of its head `29fd7a9`,
neither yet in that branch)"; and add at the end of (12) and (13) in
Build impact: "(12) … ; from `eb69b04`, whose mark gives the P2WSH
size as `RowScriptSize`'s text with its slot and epoch, the P2WSH mark
changes too; (13) none from `29fd7a9`; from `eb69b04`, which gives the
clause to every K! refusal, the targets-only form drops it; test: a
targets-only card over K!".

### I-2 Q11 says each warning "names its card" but gives no form, and covers single-card verbs

§4 L6388-6391: "every recovery verb (`decode`, `verify`, `export`,
`member --for-spend`) … prints a warning with the consequence. Each
such warning names its card". §5a L7336-7340 still quotes the warning
as "slot <s>, epoch <e>: <cause>", and L7387-7397 its ending; neither
says how the card is named. Only `export` reads several cards; it
names cards elsewhere as "card <c>: …" (`export.rs` L1435, L1446,
spec L16233, L16272). An implementer cannot tell whether `decode`,
`verify` and `member` must change their warnings too (and their golden
outputs), nor whether the name is the run's card number, the digest's
<d8> or the set id.

Fix: §4 L6388-6391 "In `export`, which alone reads several cards, each
such warning starts "card <c>: ", as the run's other per-card lines
do, and the same text for two cards prints once per card; a verb that
reads one card prints it as below (*default*, PR 44 build reading Q11:
the owner must know which card to act on)"; §5a L7340 after
"<cause>", as built" add "("card <c>: " before it in `export`, §4)";
status (11) L4687-4689 "each such warning in `export` starts "card
<c>: ", and …"; Build impact (11) "the build must change: `export`
prefixes "card <c>: " to each owner-policy warning (or `Report::warn`
drops a repeat only within one card) …; `decode`, `verify` and `member`
unchanged".

### M-1 N-4 is stated per run, but the bound and its time are per card

§7 L15770-15774 "a run whose only members are `--next` targets the row
check refuses, which have no scan, ends at "`--try-seatings K`""; status
(13) L4694-4699 likewise. The K! check and the time it quotes are
computed per card (`export.rs` L2140-2158: `count` and `members` are the
card's). In a run where card 1 scans a range and card 2's only members
are such targets over K!, the spec's wording asks for the time clause
(the run has a scan), and the time quoted would be card 2's, 0
descriptors. Could not check what `29fd7a9` keys on.

Fix: L15770-15772 "a card whose emitted members are all `--next`
targets the row check refuses, which it does not scan, ends at
"`--try-seatings K`"", and status (13) "a card whose only emitted
members are …".

### M-2 A run with both an invalid card and a Q10 card, no seat missing, has two heads

§7 L16274-16277: an empty run with an invalid card refuses with "(each
card's cause is named above)" on the general head, "nothing to export:
no descriptor … derives from the keys and seeds given"; L16293-16297:
an empty run with a Q10 card and no seat missing refuses "nothing to
export: no member of the given cards is scanned (each card's cause is
named above)". A run holding one of each meets both rules; the spec
does not say which head wins. (`eb69b04` prints the first, both cards
going to `no_member`.)

Fix: after L16297 "…, since the keys and seeds are not at fault
(review r187 M-5)" add "; beside a card named "no member is valid",
the same head (*default*: neither card's cause is the keys)".

### M-3 The written-form note is not named by card either

Q11's reason ("the owner must know which card to act on") holds for
§5a's written-form note, which `export` prints per card and slot
(`export.rs` L1087, `card_notes`, "note: …" naming the slot, not the
card), and which the empty-scan footer cites as "its 'note: … internal
error' line above" (L16494). Two cards of one template print two
unnamed identical notes. The fold names only §4's warning.

Fix: §5a L7484-7486 "print the slot line with "note: " in place of "mr:
", `export` putting "card <c>: " after "note: " (as for §4's warning,
PR 44 build reading Q11)", and add it to Build impact (11).

### M-4 The status entry's "> > 0`" line makes a nested blockquote

L4729-4730: "(the build gives them only for `--next` targets, its range
path needing `members" / "> > 0`; review r189 I-1);". In Markdown the
second line opens a nested blockquote, which ends the paragraph mid
code span: the rest of Build impact renders as a separate, nested
quote and `members > 0` is lost as code.

Fix: rewrap so the break falls before "`members > 0`", e.g. L4729
"> gives them only for `--next` targets, its range path needing" and
L4730 "> `members > 0`; review r189 I-1); the same heads, chosen the
same way, for a" (reflow the following lines to 74).

### N-1 "the five … glosses of §4, §5c and §7a" misplaces one

Status L4675-4677. L13325 is in §7 (`create`'s `--sibling` note), not
§4, §5c or §7a. Fix: "the five "finds nothing" glosses of §4, §5c, §7
`create` and §7a".

### N-2 The r31 fold log keeps the old gloss

L758-759: "(a run that skips a slot never does, §7 `export`, review
r171 M-6)". It is a fold record, but it was updated once already (it
cites r171) and now disagrees with the property for no-path slots.
Fix: "(a card with a row the row check refuses or a slot whose written
form fails never does, §7 `export`, review r171 M-6, r189 M-2)", or
leave it and accept the record as historical.

### N-3 "K" is a placeholder in "K! = B" but literal in "raise K with `--try-seatings K`"

§7 L15768-15770 and status L4698-4699. The build prints "4! = 24: raise
K with `--try-seatings K`" (`error.rs` L1058): the first K is the number,
the other two are the letter. Fix: after "B being K!'s value" add ",
"raise K with `--try-seatings K`" printed as is".
