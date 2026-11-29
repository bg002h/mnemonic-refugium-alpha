# REVIEW-mr1-r247: re-check of the r246 Minors/Nits fold

Scope: `git diff 582507d4 afccac01 -- design/SPEC_refugium_mr1.md` on
branch `claude/spec-thread-4-vlz8ap`, head afccac01, against review
r246 (`design/agent-reports/REVIEW-mr1-r246.md`). Build lines read at
`origin/claude/project-thread-o0042a` 5a05b450 (`git show`), notably
`mr-codec/src/error.rs` `SeatsUnconfirmed` (L1499), `handout.rs`
`migrating_lines` (L1379) and `locked_here` (L1306), `member.rs`
(L643, L684, L700).

Tally (C / I / M / N): 0 / 0 / 2 / 2

## r246 findings: disposition

| r246 | Status | Where (afccac01) |
|---|---|---|
| M-1 keyed `md descriptor` | resolved, but see M-1 below | L9884-9907 |
| M-2 accepted exposure | resolved | L9797-9806 |
| M-3 `address` past E_0 | resolved (dropped); see M-2 | L20079-20084 |
| M-4 "seat map unverified" | resolved; see N-2 | L11345-11352 |
| N-1 range overrun | resolved | entry cites L11854-11856 |
| N-2 `SeatsUnconfirmed` | resolved | L13073-13080, L18987-18995 |
| N-3 trailing empty line | resolved | file ends `Q27).` + one newline |

- M-2 now says that a fresh `create` has nothing that refuses a typed
  rebind and that the role table is the creator's check, and that a
  re-mint run which drops `--seat-map` is caught by the digest
  comparison. Both are true; the entry's item (1) matches.
- N-2: the singular text "its plate or device records" and the plural
  "their plates or device records" now match the build's message. The
  kit-values clause is marked "not yet built". Both previously bare
  *default*s carry the reason "a value that matches in both halves
  confirms a seed, §7 `--seat-check`".
- M-3, soundness: dropping is right. Past E_0 slot 0 has no member
  (§5 L10059-10061), and `address --slot 0` at an epoch past E_0 is
  refused as invalid (§6 L14942). So §7a's "S' = 0" destination does
  not exist there, and the "keep these funds off slot 0" advice has no
  target. Funds still at slot 0 sit at earlier epochs, whose locks
  differ, as the new text says. The §6 text (L14921-14943), the entry's
  item (7) and the build note (`migrating_lines` returning none before
  `locked_here` reads slot 0, L1379 and L1306) agree. See M-2 for what
  §7a and `current` still say.

## Citation script

All 335 L#### citations in the three entries (both "Journeys round 7"
entries and the round-8 entry) were checked. Each old citation (at
582507d4, verified by r246) was mapped through the diff hunks to
afccac01. Every citation with unedited endpoints maps exactly to the
new number. The 16 whose endpoints fall on edited lines were read at
both ends; all start and end on the text they claim:
- L9709 to L9804 and L9742 to L9804 (§4 bindings): end on "was typed,
  and a fresh card has no recorded digest). `member", the same sentence
  the old L9792 ended on.
- L11854 to L11856 (executor values): "height and time when it is run"
  to "for the reasons at the bag label, above;". This is r246 N-1's
  fix.
- L13073 to L13080 and L18987 to L18995, L18999 to L19000 (unconfirmed
  seeds' refusal, `verify`): cover the refusal and the remedy text.
- L20079 to L20084 (`address`): the changed lead-in and the closing
  "no rows):".
- L11339 to L11351 (§5c "seat map unverified"): covers the changed
  form (see N-2).
- L9879 to L9912 (§4 `member --as md1`): see N-1.

## Style

- No changed line is over 74 characters. No gendered pronoun and no
  list-marker line start in any changed line.
- Net balance of parentheses, brackets, quotes and backticks is
  unchanged in every paragraph that has a changed line. The two
  paragraphs that are unbalanced (L9254-9996, one open parenthesis, and
  L11334-11648, one open parenthesis) were so at 582507d4.
- The review line reads "0 / 0 / 4 / 3, folded; ...r247.md: pending",
  in house form. The file ends with a single newline.

## Minor

**M-1. The "no plate seated" clause still contradicts the keyless
note, and the new parenthesis states a wrong rule.**

Where: §4 `member --as md1`, L9899-9907.

- The keyless note fires "on a keyless card, when a seed or a hot
  child fills a seat" (L9898-9899), with no plate in the run. A run
  of seeds only on a keyless card therefore seats no plate and prints a
  note.
- The same paragraph then says "a member no plate seated, on a card
  that does not key every seat, prints no command and no note (the
  notes answer a run that gave plates, review r246 M-1)" (L9904-9907).
  A keyless card is a card that does not key every seat, so the two
  rules disagree there. The parenthesis is false of the keyless note,
  which answers a run that gave seeds.
- The r246 fix removed the collision for the keyed note only. The
  case the clause can mean is a partly keyed card whose unkeyed seats
  are filled by seeds alone, where neither note fires.

Fix: L9904-9907 read "a member no plate seated, on a partly keyed
card, prints no command and no note (the keyed note answers a run that
seated a plate, review r246 M-1)". Item (8) of the entry (L7109-7114)
already says it this way ("on a partly keyed card where the run seats a
plate"); only the §4 clause needs the change.

**M-2. §7a and `current` do not say what an open row past E_0 does.**

Where: §7a L21428-21436; §7 `current` L20255-20260.

The drop of the migrating lines is right (above), but the passages
that send an open row's funds to slot 0 carry no past-E_0 exception:
- §7a: "Only the open refusal ... makes the row an open row: S' = 0,
  and rerun (1) and (2) with `--slot 0`". With E' past E_0, `address
  --epoch E' --slot 0` is refused as invalid (§6 L14942), so the step
  dead-ends with no instruction.
- `current` prints "slot s is an open row at epoch E: its funds
  migrate to slot 0 (§7a)" (L20255-20256) with no exception.

This predates r246, but the drop makes the open refusal past E_0 silent
where it used to give advice, so the gap now matters.

Fix: in §7a after "S' = 0, and rerun (1) and (2) with `--slot 0`", add:
"; when E' is past slot 0's last valid epoch E_0, slot 0 has no member
there (§5) and `address --slot 0` refuses it as invalid, so that row's
funds move by "Moving to a new set" (below)". Have `current`'s open
line read "its funds move to slot 0 (§7a)" only up to E_0, and past E_0
"slot 0 has no member here: move this row's funds by "Moving to a new
set" (§7a)". If the owner wants only the spec fix, the §7a sentence
alone suffices and `current` can cite it.

## Nits

**N-1. The §4 citation ends mid-sentence.** The entry's "L9879 to
L9912" ends on the line "than" (L9912), the first word of "For members
other than (0, 0), stock `md` ...", which is the next sentence's
opening. The text it cites ends at L9911 ("... past (0, 0))."). This
predates the fold (the old L9893 was the same line). Cite L9879 to
L9911.

**N-2. The §5c "seat map unverified" sentence attaches "with the
record double-quoted" to the wrong clause.** L11348-11352 read
"... *default*, E53 M-i, batch N1 choice 3, THEIR_KIT_SEAT_CHECKS
staying in that form and the record narrowed, review r246 M-4, with
the record double-quoted since an unquoted `'` ...". The quoting clause
now trails the r246 note, as if r246 M-4 had double-quoted the record.
Fix: move the quoting clause up: "... the form is `THEIR_KIT_MK1_PLATES
"THEIR_DEVICE_RECORD" THEIR_KIT_SEAT_CHECKS`, the record double-quoted
since an unquoted `'` in its path opens a shell quote (*default*, PR 40
build question) and printed only where the holder's kit notes give no
value, as §6's closing checklist, ...", and keep the provenance list
(E53 M-i, batch N1 choice 3, review r246 M-4) after it.

## Other checks

- Fully keyed `md descriptor` (r246 M-1): the new command carries no
  `--from-mk1` and no `--seat`, which matches md-cli 0.20.3 as r246
  read it. §5c L11796-11798 and the entry (9) agree that `md
  descriptor` renders a fully keyed md1 and refuses a partly keyed one.
  The build note (8) names `md_command` (L643), `partial_md_note`
  (L684) and the keyed-seat skip (L700), all present at 5a05b450.
- The new "seat map unverified" no-fingerprints form agrees with §6's
  closing checklist (L15917-15925) and the passphrase holder's line
  (L15965): the record is printed only where the holder's kit notes give
  no value, and THEIR_KIT_SEAT_CHECKS stays.
- Entry item (1) wording matches the §4 text (fresh `create`: role
  table; re-mint without the map: digest comparison).
