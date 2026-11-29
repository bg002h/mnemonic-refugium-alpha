# REVIEW-mr1-r192: re-check of the r191 fold (commit 3cb759ab)

Counts: 0 / 0 / 0 / 2 (Sonnet re-check)

## Scope

`git diff HEAD~1 HEAD -- design/SPEC_refugium_mr1.md` (read with
`-w --word-diff`, the status entry being rewrapped), against the build
at `29fd7a9` (`crates/mr-cli/src/export.rs`, extracted to a scratch
file). No spec edit, no commit.

## r191 findings: verification

| r191 | Fixed? | Where (current lines) | Note |
|---|---|---|---|
| M-1 tag | Yes, the build's tag adopted | §4 L6464-6471; §5a L7420-7421, L7566-7568; status (11) L4707-4716; Build impact (11) L4803-4811 | Tag "card <c> [<d8>]: " only in a run of several cards, as `export.rs` L1068-1072 (`if runs.len() > 1`, `format!("card {} [{d8}]: ", c.number)`). One-card run and one-card verbs untagged, stated in all five places. Build impact (11) names `card_tag` and a one-card run untagged. |
| M-2 both forms | Yes | status L4730-4736; §7 L16358-16359 and the Q10 precedence text; test L4801-4803 | Both quoted forms named, plus the `--next`-all-skipped card; test adds the invalid `--next` target. |
| N-1 stale "not checked" | Yes | L4750-4751 | "checked at `29fd7a9` (review r191)"; (13) to (15) none from `29fd7a9`. |
| N-2 stacked cites | Yes, acceptably | L4689-4692 (status, "following it (review r189 M-2), with the r31 fold record's ... (review r190 N-2), and the PR 44 entry's (review r191 N-4)") | Reads in order; "(*default*:" follows directly, as before. |
| N-3 pointer to Q10 head | Yes | §7 L16342-16344 | "beside a card whose valid members are all skipped, with no seat missing, the head below (review r191 N-3)". |
| N-4 old entry | Yes | L4226-4228 | "refuses or any of whose slots' written form fails (review r188 I-2)". |

## Readings (14) and (15) against `29fd7a9`

| Claim | Code | Holds? |
|---|---|---|
| (14) text, exact | `export.rs` L1732: "plates were set aside (above): a plate of another card, account or network (check `--network`), or of an earlier or later set of this card's seats, fills no seat" | Yes; spec L4737-4741 and §7 L16330-16332 match word for word (line breaks aside). Pushed under `!seating.set_aside.is_empty()`. |
| (15) exit-0 run of `--next` targets alone, copy to stderr only when stdout is not a terminal | L1456-1459: `if remedy_copy_on_stderr(crate::out::stdout_is_terminal()) { r.warn(format!("card {n}: {l}")); }` for `seat_notes` and `no_member`, then `r.line("nothing to scan: ...")`, `SUCCESS`; `remedy_copy_on_stderr(t) = !t` (L1647). Comment: "As the refusal path below ... (review pr44 r1 N-2)". | Yes. The refusal path L1470-1477 has the same guard. The "nothing to scan" line and the skipped heads (`r.lines(target_lines)`) are not copied, matching "its per-card lines". |
| Quote "nothing to scan: the members the `--next` targets name are skipped (above)" | L1460 reads "... are skipped (above)" | Yes (spec L16428-16429). |

## Regression greps

- Tag "card <c>": the remaining "card <c>: " uses (L4666, L16317, L16336, L16358-16370, L16442) are the empty-run and head lines, which the build prints as `format!("card {n}: {l}")` (L1455, L1470), a different line from the tag. No contradiction.
- "untagged"/"unprefixed": no stale "unprefixed" text; all five places say "untagged".
- Q10 head, "set-aside", "nothing to scan": consistent; the only text for the set-aside line is L16330-16332 (the old shorter form is gone).
- Quotes and backticks: even counts in the status entry (104, 210), §4, §5a and §7 blocks touched. No `^> ?>` line in the spec. No gendered pronoun, no prose line opening with a list marker in the added text. No added line over 74 characters (`awk 'length>75'` empty).

## Findings

### N-1 Manual lockstep list stops at (14)

L4822-4823 (Build impact end): "the toolkit manual `45-mr.md` in lockstep for (1), (2), (3), (7) and (9) to (14)". (15) changes where printed lines go, a documented behaviour of `export`; (14) was added to the list, (15) was not.

Fix: "(9) to (15)", or add "(15) changes no printed text" if the manual does not mirror streams.

### N-2 Source clause omits (14) and (15)

L4589-4593: "source: the build thread v2's messages on its PR 44 build, Q10 from its build review r1 M-1, Q11, Q12 and N-4 from the build at head `29fd7a9`". (14) and (15) are also read from `29fd7a9` and from the build's errata E55 and review pr44 r1 N-2, now only named in their own text.

Fix: "Q11, Q12, N-4, (14) and (15) from the build at head `29fd7a9`".
