# J1 build addendum: answers to the r3 stop-and-asks U1 to U8

The decision record for FOLLOWUPS `mr-fold-j1-plan-r3-build-stop-and-ask`
(J1 build plan review r3, the LAST round), ruled by Brian on 2026-10-15.
Each answer is applied in place in `design/PLAN_build_fold-j1.md` (the
implementer's one source), its spec text (SPEC §5d) and its TRACE rows;
plan §6 item 8 is removed, the entry closed. This record carries no
instruction the plan lacks; the plan binds. No TRACE row is added (FJ1
194, Total 3248); every changed row keeps its quote (allowlist unchanged).

## U1 to U4: the R41 texts (decided together)

Rulings: U1 R4's form (`--room 16 --shapes <file>` …); U2 AT84's "keys at
the new round's paths"; U3 drop every table flag, not only the first; U4
`--horizon` is kept: a room successor accepts it, so the advice never
tells the user to remove it on the way to a room successor; say add, or
take `--horizon` out of the text's reach, whichever is smaller and runs as
printed. One text with `--horizon` out of the replace clause's reach is
smaller than a second `--horizon` text, and runs as printed whichever flag
comes first.

Final texts (`chain_text`, edit R41; SPEC §5d, the same words):

- `NO_REPLACE` (U1): "`--supersedes` without `--room` replaces seats:
  give `--replace @<i>` for each seat to replace, or `--room 16 --shapes
  <file>` for a room successor (a full move; <file> every shape you keep,
  in card seats, keys at the new round's paths)"
- `no_path_convention(d)` (U2, STOP 1): "card {d} has no path
  convention: its successor is a full move, every seat at a new round;
  give `--room 16 --shapes <file>` in place of every shape or field flag
  given but `--horizon` (<file> every shape you keep, in card seats, keys
  at the new round's paths; 16 keeps the default room)"
- `carry_over_flag(flag)` (U2, U3, U4): "{f}: a carry-over successor takes
  its shapes and fields from the cards it absorbs; drop it and every other
  shape or field flag given, or give `--room 16 --shapes <file>` in place
  of every one of them but `--horizon` for a room successor (a full move;
  <file> every shape you keep, in card seats, keys at the new round's
  paths; a room successor takes `--horizon`)" (`{f}` as before: "`--slots`"
  or "a positional template").

Case table (`carry_over_flag`, S's command plus the flags; keys moved to
round 1 as the text says):

| flags given | refusal names | room remedy as printed | result |
|---|---|---|---|
| `--slots f` | `--slots` | `--room 16 --shapes N.shapes` | exit 0 |
| `--horizon 20` | `--horizon` | `--horizon 20 --room 16 --shapes N.shapes` | exit 0, horizon 20 |
| `--slots f --delta-blocks 52560 --horizon 20` | `--slots` | `--horizon 20 --room 16 --shapes N.shapes` | exit 0, horizon 20 |
| any, "drop" remedy | as above | S's command as written | exit 0 |

Locations changed:

- Plan edit R41: `no_path_convention`, `carry_over_flag`, `NO_REPLACE`.
- SPEC §5d *A predecessor without the path convention*, *A successor that
  changes nothing*, *The shapes a room successor takes*.
- TRACE `fj1_succ_no_replace_refused`: the refused command takes N's roles
  (`carol=cosigner:F`), and its room remedy runs as printed: the refused
  command plus `--room 16 --shapes` N's shapes file, keys `@0=B0r1
  @1=C1r1 @2=F2r1`: exit 0, its strings R's. Step S's row cell gives the
  vector.
- TRACE `fj1_succ_no_path_convention_then_runs` and its cell: the new text;
  the remedy's keys are the text's "keys at the new round's paths" (round
  0: no seat of U has a round).
  STOP 1 leg: the refused command with `--delta-blocks 65536 --horizon 20`
  added: exit 1, the same line (this check precedes the flags'); its remedy
  as printed (`--delta-blocks` replaced, `--horizon 20` kept): exit 0,
  horizon 20.
- TRACE `fj1_succ_carry_over_shape_flags_usage` and its cell: the new text;
  the three-flag leg (exit 2, names `--slots`) and the horizon leg (exit 0,
  `header.horizon == Some(20)`).
- Plan §3.3's r1/r2 M-9 row and FOLLOWUPS `mr-fold-j1-spec-r2-deferred-minors`
  M-9: `NO_REPLACE` named as fixed.

## U5: X5.4's retired branch (step X)

Ruling: the reviewer's fix. X5.4 now reads "`ch.is_retired(c)`, `i <
m_c`, `fills(c, i, g)` and some shape of `c` using `i`, tested in that
order (`fills` indexes `seat_letters[i]`)". Location: step X, X5.4 (AT12's
seat lines). Row `fj1_at12_replaced_one_line_per_retired_card` unchanged.

## U6: the no-keys leg's value (step X)

Ruling: the reviewer's fix. In the `fj1_verify_seat_check_in_chain_run`
cell, <u> = `<idUK>:@1=<c>`, <idUK> the text after "set id: " and <c> the
text after "seat @1 (keyed by the card): " in the stdout of `mr verify
<UK's strings> --network testnet`. Location: step X's row cell only.

## U7: RoleChildLetter on an addendum (step A)

Ruling: on an addendum the remedy says to leave the hot child's letter
out of the role, since an addendum cannot change the hot seat; it never
points at `--hot-child`; the same style as today's text.

Final text (new variant `Error::RoleChildLetterAddendum`, fields as
`RoleChildLetter`'s): "role {name} lists letter {letter}, the hot child's
own: an addendum cannot change the hot seat (child {child} of seed
{parent}), so leave {letter} out of this role, or the role out when
{letter} is all it lists" (the last clause: review r1 I-2). A card with
its own hot entry keeps today's `RoleChildLetter` text.

Code (A-4 item 6, `check_roles` change (1), in place of the plain
`card.hot.or(card.chain_hot)` swap):

```rust
            if let Some(h) = card.hot.or(card.chain_hot) {
                if h.seat.is_some() && s.letter == h.child_letter {
                    let (name, letter, child, parent) = (
                        r.name.clone(),
                        letter_char(s.letter),
                        h.child_text(),
                        letter_char(h.parent),
                    );
                    return Err(if card.hot.is_none() {
                        Error::RoleChildLetterAddendum {
                            name,
                            letter,
                            child,
                            parent,
                        }
                    } else {
                        Error::RoleChildLetter {
                            name,
                            letter,
                            child,
                            parent,
                        }
                    });
                }
            }
```

Locations:
A-4 item 6 change (1) and its closing sentence; new edits A19 (the
variant in `error.rs`) and A20 (its fixture in `m9_guard.rs`, which
`m9_guard_separators_error_display` requires, as H10 for
`HotOnKeptUnconfirmed`); step A's expected count 18 → 20 edits; TRACE
`fj1_add_hot_and_bundle_flags_usage` and its cell gain the role leg: AH's
command with `--role eve=cosigner:G,J` (J, X0's letter): exit 1, the line
"mr: role eve lists letter J, the hot child's own: an addendum cannot
change the hot seat (child 24/0 of seed B), so leave J out of this role,
or the role out when J is all it lists"; with `eve=cosigner:G`: exit 0,
AH's strings.

## STOP 1 and STOP 2 (owner rulings 2026-10-15, after the first fold)

STOP 1 (U2's residual): the no-convention check runs before the flag
check (spec step 7), so its remedy also replaces every shape or field
flag but `--horizon`; text and leg above under U1 to U4.

STOP 2 (U7's other half): on an addendum (`card.addendum_seats.is_some()`,
set on every addendum whatever its base's hot entry), a role listing
`hot` is refused through `RoleGrammar` (no new variant) with the `why`
"`<name>`: `hot` names no hot child on an addendum, which cannot change
the hot seat: leave `hot` out of this role, or the role out when `hot` is
all it lists" (`<name>` the role's: review r1 I-1, since
`common::public_text` prints a `RoleGrammar` without its token,
`common.rs:95-97`; the last clause: r1 I-2). The CLI prints: "mr:
`--role`: `eve`: `hot` names no hot child on an addendum, which cannot
change the hot seat: leave `hot` out of this role, or the role out when
`hot` is all it lists; write `--role NAME=ROLE[:LETTERS]`". Other cards
keep today's. Locations: A-4 item 6, `check_roles` change (4) ("four
changes"), the `addendum_seats` doc; TRACE
`fj1_add_hot_and_bundle_flags_usage` and its cell: the `hot` leg
(`eve=cosigner:G,hot`: exit 1, that line; remedy the `eve=cosigner:G`
run, exit 0) and the role-is-all leg (`eve=cosigner:hot`: exit 1, the
same line; the role out, AH's command: exit 0, AH's strings). Review r1's
Minors and Nits: FOLLOWUPS `mr-fold-j1-addendum-r1-deferred-minors`.

## U8: a card given twice on a carry-over (step S)

Ruling: deduplicate, as r2 ruling R6. S-2 item 7 reads "… then each live
addendum's shapes in `σ_base` order (a card `chain.dup_of(i)` names as a
copy is skipped: J1 plan review r2 s1-3 I-1, R6)". Locations: S-2 item 7;
TRACE `fj1_succ_carry_over_makes_successor` and its cell gain a leg: SA's
command with `--card A` given twice: exit 0, SA's strings.

## Gate

Every step applied on a scratch worktree off `53113fef` (counts as the
pre-r3 gate but A 20): commits `dc2535c5`, `1881b84d` (STOP 1-2), `b0902216` (r1 fold) and
`design/agent-reports/plan-fold-j1-addendum-author.md`.
