# REVIEW-mr1-r191: build readings of PR 44, Q1 to Q12 and N-4, and its r187 to r190 folds

Counts: 0 / 0 / 2 / 4

## Scope

The whole fold, `git diff 0cf68d8 HEAD -- design/SPEC_refugium_mr1.md`,
with the r190 fold (`HEAD~1..HEAD`, e9109ac) read by `--word-diff`.
Every removed word in the rewrapped regions (r31 fold record
L756-760, status entry L4589-4793, §4 L6425-6433, §5a L7379-7383 and
L7524-7530, §7 L15812-15819 and L16341-16346) is an intended edit or
a rewrap; no text was lost.

Sources: build repo /home/claude/mr-build at `29fd7a9` (now local):
`crates/mr-cli/src/common.rs` (`Report::warn` L324-330, `note`
L371-373), `crates/mr-cli/src/export.rs` (policy warnings L947-952,
`card_tag` L1068-1072, `card_notes` L1862-1869 (called L1093), the emitted/target
heads L1452-1529, `seatings` L2129-2200), `crates/mr-codec/src/
describe.rs` (`OpMark::text` L149-156, `row_check_mark` L219-237,
`unit_lines` L292-319), `crates/mr-codec/src/error.rs`
(`TooManySeatings` L1091-1096, `RowScriptSize` L2849-2852),
`crates/mr-codec/src/eval.rs` (`is_size_error` L1597-1604),
`crates/mr-codec/src/guard.rs` (`no_descriptor_reason` L822-834),
`crates/mr-codec/src/plates.rs` (`check_bound` L1649).

Checks: every added line of the fold at most 74 characters (none
over); no gendered pronouns; no line opens a nested blockquote or a
list marker inside prose (whole spec: no `^> ?>` line); double quotes,
backticks and parentheses balance in each touched block (the status
entry's three surplus ")" are the three quoted `"cause)"`); "No wire
change." present and true; manual `45-mr.md` lockstep note covers
(1), (2), (3), (7) and (9) to (13), every reading that changes printed
text.

## r190 findings: verification

| r190 | Fixed? | Where | Note |
|---|---|---|---|
| I-1 basis `eb69b04` vs `29fd7a9` | Yes | L4723-4728, (12) L4780-4785, (13) L4786-4788 | Basis names `29fd7a9` for Q11, Q12, N-4; (12) and (13) give both the `eb69b04` and the `29fd7a9` delta. Checked below: correct. "reported, not checked here" can now go (N-1). |
| I-2 form of Q11's card name | Yes | §4 L6428-6433; §5a L7382-7383; status (11) L4699-4705; Build impact (11) L4774-4780 | "card <c>: " in `export`, other verbs unprefixed. The build's own per-card tag at `29fd7a9` differs (M-1). |
| M-1 N-4 per card | Yes | §7 L15815-15819; status (13) L4711-4714 | Confirmed per card at `29fd7a9` (below). |
| M-2 invalid card beside Q10 card | Yes | §7 L16344-16346; status L4719-4722; test L4772-4774 | Wording names only the range form (M-2); general rule L16322 has no pointer (N-3). |
| M-3 written-form note unnamed | Yes | §5a L7527-7529; status L4702-4703; Build impact L4775-4780 | Matches `card_notes` (per card, per slot, via `r.note`, not deduplicated). |
| M-4 "> > 0`" nested blockquote | Yes | L4756-4757 | `members > 0` now inside one line; no `^> ?>` line in the spec. |
| N-1 glosses misplaced | Yes | L4690-4691 | "§4, §5c, §7 `create` and §7a". |
| N-2 r31 fold record gloss | Yes | L758-760 | Updated; the status cite reads oddly (N-2). |
| N-3 K placeholder vs literal | Yes | §7 L15815-15817; status L4717-4718 | Matches `error.rs` L1092 "{k}! = {}: raise K with `--try-seatings K`". |

## `29fd7a9` checks (readings (11) to (13))

| Claim | Code at `29fd7a9` | Holds? |
|---|---|---|
| (11) `Report::warn` drops a repeated text | `common.rs` L325-330: `if !self.warnings.contains(&s) { self.warnings.push(s); }` | Yes |
| (11) two cards' same owner-policy warning prints once, no card named | `export.rs` L950-952: `for l in guard::policy_warnings(ev, &card.header.table).lines { r.warn(l); }` (no prefix; same in `decode.rs` L20, `verify.rs` L325, `member.rs` L116) | Yes |
| (11) written-form note per card, unnamed | `export.rs` L1093-1095 `for note in card_notes(ev, &pairs) { r.note(note); }`; `note` pushes without dedup | Yes (printed per card, no card named) |
| (12) P2WSH mark "would be over 3,600 bytes" | `describe.rs` L231-234: `Error::RowScriptSize { .. } => OpMark::RowCheck("its P2WSH script would be over 3,600 bytes, which is not standard".into())`, wrapped by `text()` as "refused by the member row check ({r})" | Yes |
| (12) both `decode` and `mr units` | `describe::unit_lines` (calls `op_mark`, L319) from `decode.rs` L121 and `units.rs` L55, L61, L87 | Yes |
| (12) `sh()` mark must change | `eval.rs` L1600 matches `MaxWitnessScriptSizeExceeded` only; `MaxRedeemScriptSizeExceeded` falls to `type_error` | Yes (build must change) |
| (13) targets-only K! refusal without the time clause | `export.rs` L2193-2195: `if members == 0 { return Err(Failure::fail(format!("{e}"))); }`, else `"{e}; the scan would take {time} per window"` | Yes |
| (13) keyed per card | `seatings` is called once per card (L1073) with that card's `members` (L1041-1044, the card's `pairs`) and `members + writable` as `emitted`; `emitted == 0` returns before the bound (L2173) | Yes: per card, "emitted members all targets" = `members == 0 && emitted > 0` |
| (2) size texts unchanged since `eb69b04` | `error.rs` L2850; `guard.rs` L828 | Yes |

Everything holds. Proposed: replace "reported, not checked here" with
"checked at `29fd7a9`" (N-1).

## Findings

### M-1 Q11's "card <c>: " is not the form the build already gives per-card warnings, and a one-card `export` is not addressed

§4 L6428-6433, status (11) L4699-4705, Build impact (11) L4774-4777.
The spec says each owner-policy warning in `export` starts "card <c>: ",
"as the run's other per-card lines do". At `29fd7a9` the build has two
forms: the empty-run lines `r.line(format!("card {n}: {l}"))`
(`export.rs` L1455, L1470), and a new stderr tag for set-aside plates,
`format!("card {} [{d8}]: ", c.number)` given only `if runs.len() > 1`
(L1068-1072, used at L2147 `r.warn(format!("{card_tag}{l}"))`, errata
E55, journey J1 N-8). The skip line names the card as "of card <d8>".
So stderr can carry "card 2 [a1b2c3d4]: …" beside "card 2: slot 1, …",
and a one-card `export` prefixes the policy warning while the set-aside
warning is bare. An implementer reusing `card_tag`, the natural place
for (11), gets a different text from the spec.

Fix (pick one; *default* proposed: the build's tag):
§4 L6428-6431 "In `export`, which alone reads several cards, each such
warning in a run of several cards starts "card <c> [<d8>]: ", as its
set-aside plate warnings do, and the same text for two cards prints
once per card; a one-card run and a verb that reads one card print it
unprefixed (*default*, PR 44 build reading Q11: …)"; the same in §5a
L7382-7383 and L7527-7529, status (11), and Build impact (11):
"`export` puts the `card_tag` of `29fd7a9` (`export.rs` L1068) before
each owner-policy warning and after "note: " in each written-form
note". Or, keeping "card <c>: ", add to Build impact (11): "and
`card_tag` becomes "card <c>: " too, given in a one-card run", and
drop "as the run's other per-card lines do" in favour of naming the
empty-run lines.

### M-2 The Q10 precedence names only the range form of "no member is valid"

§7 L16344-16346 "beside a card named "no member is valid" the same
head"; status L4719-4722. The invalid-card line has two forms (L16318-
16320): "no member is valid in epochs <lo> … <hi>" and "no member the
`--next` targets name is valid"; the second does not contain the quoted
text. An implementer may apply the Q10 head only beside the range form.
The same holds for a `--next` card of skipped targets (L16392-16408,
"the range card's heads above").

Fix: L16344-16345 "and beside a card with no valid member (either
"no member is valid …" line above) the same head"; status L4720 "with
a card that has no valid member (range or `--next` form) beside a Q10
card, or a card of `--next` targets all skipped"; Build impact test
L4772-4774 add "and the same with an invalid `--next` target".

### N-1 "reported, not checked here" is now stale

Status L4725-4728: "Q11, Q12 and N-4 of the build thread's head
`29fd7a9`, reported, not checked here, neither yet in that branch" and
"the readings stated as the build reports them". Every claim checks at
`29fd7a9` (table above).

Fix: "Q11, Q12 and N-4 of the build thread's head `29fd7a9`, checked
at `29fd7a9` (review r191), neither yet in that branch; review r190
I-1): (1), (3) to (8) none from `eb69b04`, and (13) none from
`29fd7a9`: each matches the PR 44 build, checked against its code;".

### N-2 Two citations stacked on the r31 record clause

Status L4690-4693: "… following it, and the r31 fold record's, which
an earlier fold kept current (review r190 N-2) (review r189 M-2)
(*default*: …". The r189 M-2 cite belongs to the five glosses but now
reads as a second cite for the r31 record, and three parentheses stand
in a row.

Fix: "… and the five "finds nothing" glosses of §4, §5c, §7 `create`
and §7a following it (review r189 M-2), with the r31 fold record's,
which an earlier fold kept current (review r190 N-2) (*default*: …".

### N-3 The general empty-run rule does not point to the Q10 override

§7 L16322-16325: "in an empty run the refusal says "(each card's cause
is named above)" …, as built (review r189 M-1)". The override for an
invalid card beside a Q10 card (L16344-16346) is twenty lines below
and the rule reads as complete.

Fix: after "as built (review r189 M-1)" add "; beside a card whose
valid members are all skipped, with no seat missing, the head below".

### N-4 An older status entry keeps the row-check-only property

L4226-4228: ""`mr export` on it finds nothing", … is a card property,
never true of a card any of whose rows the row check refuses". The
property (L16473-16480) and the r31 record (L758-760, updated in this
round as "kept current") now add a slot whose written form fails. A
fold record, but the same reasoning that updated the r31 record
applies.

Fix: "never true of a card any of whose rows the row check refuses or
any of whose slots' written form fails (review r188 I-2)", or leave it
and say in the status that only the r31 record is kept current.

## Not findings (noted)

- `29fd7a9` also changes texts outside this fold's readings: the
  set-aside line "plates were set aside (above): a plate of another
  card, account or network (check `--network`), or of an earlier or
  later set of this card's seats, fills no seat" (`export.rs` L1732)
  against spec §7 L16292-16293, and the stderr copy of the targets-only
  "nothing to scan" lines only when stdout is redirected (L1456-1459),
  which the spec states for the refusal path (L16294-16296) but not for
  that exit-0 path (L16380-16386). These are the build's errata E55 and
  review pr44 r1 N-2, for a later spec reading.
