# Wording review: master list (J1, J2, later specs)

- Owner ruling (Brian, 2026-10-14, verbatim): "Let's auto approve all wordings and save all wording issues from all rounds in a master list for dedicated review after all specs complete."
- Every wording J1 and J2 introduced is approved as it stands; no wording change is made now. This file is the one list for the dedicated review after all specs (J2, J3 and later) are done.
- Rule: every spec from now on appends its new or changed user-visible wordings (Part A) and its wording issues (Part B) here, instead of holding a wording pass. Later specs use IDs `J3-W…`, `J3-WI…`.
- Status per spec: J1: approved as is 2026-10-14 (auto); J2: approved as is 2026-10-14 (auto); J3: approved as is 2026-10-14 (auto; J3-W1 to J3-W101, Part A section "J3"; its wording issues J3-WI1 to J3-WI6, Part B section "J3").
- Part A carries the wordings verbatim from `design/agent-reports/fold-j1-wordings-for-approval.md` and `design/agent-reports/j2-wording-pass.md`; Part B lists the open wording issues from the J1 and J2 review rounds (WI-n); closed or folded items and behaviour issues are not here.
- FOLLOWUPS: `wording-review-master-list` tracks this file. Statuses of the source entries are unchanged; `mr-fold-j1-wordings-fable-review` (owner 2026-10-13) is the earlier, narrower request for a Fable review of the J1 wordings.
- Spec line numbers are at head `spec/fold-j2` (`22d4007e`), where SPEC and the J2 list agree (SPEC unchanged since `9d5f6380`).

## Part A. Wordings per spec

### J1 (27 wordings; 4 more were superseded inside J1 and are listed at the end)

Carried from `fold-j1-wordings-for-approval.md` (spec head `4611afd8` then). Each wording was checked at head by script (whitespace collapsed) against `design/SPEC_refugium_mr1.md`: 22 match as written; J1-W7, J1-W8, J1-W9, J1-W10 and J1-W26 match in sense (the spec writes the placeholders filled or the text split around a quote, unchanged since the J1 list). **Changed since the J1 list: none.** J1 line numbers moved (J2 added text); "SPEC at head" gives current lines.

#### J1-W1

> if this kit is new to this set

- Prints: `mr create` kit sheet: heading of the chain-card copy line, the mk1-plates line and the ms1-plates line (kit sheets)
- SPEC at head: L21597-21598 (also L21616-21625, the other kit-sheet lines); J1 list: L21403
- Source: fold-j1-spec-r1-fold (d1ed3e6f)
- Status: approved as is 2026-10-14 (auto); J1 list: PENDING (owner 2026-10-13 also approved all pending J1 wordings)

#### J1-W2

> --seeds "KIT_SEEDS"

- Prints: AT4 (`create`, no-address-yet text for a card with a hot seat): the `mr address` command it prints
- SPEC at head: L21142 (AT4); also L21175, L21181 (AT5); J1 list: L20929
- Source: fold-j1-spec-r1-fold (d1ed3e6f)
- Status: approved as is 2026-10-14 (auto); J1 list: PENDING (owner 2026-10-13 also approved all pending J1 wordings)

#### J1-W3

> "HOT_RECORD"

- Prints: AT4: the `mr address` command it prints (only when shape <k> uses the hot seat)
- SPEC at head: L21142, L21157; J1 list: L20929
- Source: fold-j1-spec-r1-fold (d1ed3e6f)
- Status: approved as is 2026-10-14 (auto); J1 list: PENDING (owner 2026-10-13 also approved all pending J1 wordings)

#### J1-W4

> HOT_RECORD the `[fingerprint/path]xpub` record the hot device exports at <hot path>

- Prints: AT4: gloss after the command
- SPEC at head: L21147-21148; J1 list: L20934-20935
- Source: fold-j1-spec-r1-fold (d1ed3e6f)
- Status: approved as is 2026-10-14 (auto); J1 list: PENDING (owner 2026-10-13 also approved all pending J1 wordings)

#### J1-W5

> leaving `--keys` out when this kit holds no plate and no record

- Prints: AT4: tail of the gloss
- SPEC at head: L21149-21150; J1 list: L20936-20937
- Source: fold-j1-spec-r1-fold (d1ed3e6f)
- Status: approved as is 2026-10-14 (auto); J1 list: PENDING (owner 2026-10-13 also approved all pending J1 wordings)

#### J1-W6

> (one `--card MR1_CARD` each, MR1_CARD one quoted value each, a chunked card's strings together)

- Prints: AT53 (kit notes) and the `mr procedure for-a-co-signer` page: gloss of `--card MR1_CARD`
- SPEC at head: L21449-21450; L21531-21532; J1 list: L21236-21237; L21318-21319
- Source: fold-j1-spec-r1-fold (d1ed3e6f)
- Status: approved as is 2026-10-14 (auto); J1 list: PENDING (owner 2026-10-13 also approved all pending J1 wordings)

#### J1-W7

> malformed: card seat @<i> is used by no shape (<i> = m − 1)

- Prints: card decode refusal, canonical rule 5, on an addendum (any verb that reads the card)
- SPEC at head: L10954 (the spec writes the refusal text with <i> = m - 1 split out); J1 list: L10753
- Source: fold-j1-spec-r1-fold (d1ed3e6f)
- Status: approved as is 2026-10-14 (auto); J1 list: PENDING (owner 2026-10-13 also approved all pending J1 wordings)

#### J1-W8

> mr: a positional template: a carry-over successor takes its shapes and fields from the cards it absorbs; give `--room` and `--shapes` for a room successor (a full move)

- Prints: `mr create --supersedes` usage error, exit 2 (carry-over successor with a positional template). Spec writes the message once as "`<flag>`: a carry-over successor ..." with <flag> = "a positional template"; the "mr: " prefix is not written in the spec
- SPEC at head: L20428-20431 (the spec writes the message once, with <flag> filled); J1 list: L20215-20217
- Source: fold-j1-spec-r1-fold (d1ed3e6f)
- Status: approved as is 2026-10-14 (auto); J1 list: PENDING (owner 2026-10-13 also approved all pending J1 wordings)

#### J1-W9

> mr: `<flag>`: a room successor takes every shape from `--shapes <file>`, in card seats

- Prints: `mr create --supersedes --room` usage error, exit 2 (`--template-preset` given); the "mr: " prefix is not written in the spec
- SPEC at head: L20409-20414; J1 list: L20199-20201
- Source: fold-j1-spec-r1-fold (d1ed3e6f)
- Status: approved as is 2026-10-14 (auto); J1 list: PENDING (owner 2026-10-13 also approved all pending J1 wordings)

#### J1-W10

> mr: a positional template: a room successor takes every shape from `--shapes <file>`, in card seats

- Prints: `mr create --supersedes --room` usage error, exit 2 (positional template given). Spec writes it as the line above with <flag> = "a positional template" (printed unquoted); the "mr: " prefix is not written in the spec
- SPEC at head: L20409-20414; J1 list: L20199-20201
- Source: fold-j1-spec-r1-fold (d1ed3e6f)
- Status: approved as is 2026-10-14 (auto); J1 list: PENDING (owner 2026-10-13 also approved all pending J1 wordings)

#### J1-W11

> warning: seat @<h> keeps hot child <P>/<len>/<j> at round <r>, as card <d> names it: if the hot device, or a device or backup synced with it, was ever lost or stolen, this is the thief's key: rerun with `--retire-child <P>/<len>/<j>` (or `--compromised <id>`), which then names the way to a new child

- Prints: `mr create --supersedes` (room successor keeping the hot child): stderr warning, exit 0, after the hot seat's checks
- SPEC at head: L20644-20649; J1 list: L20431-20436
- Source: fold-j1-spec-r1-fold (d1ed3e6f)
- Status: approved as is 2026-10-14 (auto); J1 list: PENDING (owner 2026-10-13 also approved all pending J1 wordings)

#### J1-W12

> THEIR_KIT_MK1_PLATES your kit's mk1 plates and those that came with the new card (one quoted value each)

- Prints: `mr procedure for-a-co-signer` page: gloss in step 1
- SPEC at head: L21536-21537; J1 list: L21323-21324
- Source: fold-j1-r2-fold (afc446e1)
- Status: approved as is 2026-10-14 (auto); J1 list: PENDING (owner 2026-10-13 also approved all pending J1 wordings)

#### J1-W13

> --seeds THEIR_SEEDS

- Prints: AT53 (kit notes) and the `for-a-co-signer` page: step 1 command
- SPEC at head: L21447-21448; L21472; L21529; J1 list: L21234-21235; L21259; L21316
- Source: fold-j1-r3-fold (f58f4ff1)
- Status: approved as is 2026-10-14 (auto); J1 list: PENDING (owner 2026-10-13 also approved all pending J1 wordings)

#### J1-W14

> THEIR_SEEDS your seeds, each its words or its ms1 plate in one quoted value: those this kit holds and any new seed of yours, or hot child's ms1 plate, that came with the new card,

- Prints: AT53 (kit notes) and the `for-a-co-signer` page: gloss in step 1
- SPEC at head: L21451-21453; L21533-21535; J1 list: L21238-21240; L21320-21322
- Source: fold-j1-r3-fold (f58f4ff1)
- Status: approved as is 2026-10-14 (auto); J1 list: PENDING (owner 2026-10-13 also approved all pending J1 wordings)

#### J1-W15

> leaving `--keys` out when there is none

- Prints: AT53 (kit notes) and the `for-a-co-signer` page: after the THEIR_KIT_MK1_PLATES gloss
- SPEC at head: L21459; L21541; J1 list: L21246; L21328
- Source: fold-j1-r3-fold (f58f4ff1)
- Status: approved as is 2026-10-14 (auto); J1 list: PENDING (owner 2026-10-13 also approved all pending J1 wordings)

#### J1-W16

> with `--seeds THEIR_SEEDS` and its "THEIR_SEEDS your seeds, …," clause left out

- Prints: AT53 in a helper's kit (a kit holding no seed)
- SPEC at head: L21471-21473; J1 list: L21258-21260
- Source: fold-j1-r3-fold (f58f4ff1)
- Status: approved as is 2026-10-14 (auto); J1 list: PENDING (owner 2026-10-13 also approved all pending J1 wordings)

#### J1-W17

> A run on an addendum without its parent card among the cards given (the base card whose set id is the addendum's `parent_set_id`: no `--card`, or `--card` with only other cards of the chain, such as the parent's successor) is refused, exit 1 (**AT10**), when a plate at a seat's path fails the stub check

- Prints: AT10 refusal (chain run on an addendum): when it fires (the refusal text itself, "seat @<i>'s plate carries no stub of this addendum's shapes: it was minted for the parent card; give the parent card with `--card`", is not in this report's wordings)
- SPEC at head: L20941-20945; J1 list: L20728-20732
- Source: fold-j1-r3-q1-fold (9f15e64d)
- Status: approved as is 2026-10-14 (auto); J1 list: PENDING (owner 2026-10-13 also approved all pending J1 wordings)

#### J1-W18

> <i> the lowest card seat of the addendum whose plate fails the stub check, in one line however many seats' plates fail and whatever order the plates are given in

- Prints: AT10 refusal: which seat <i> names and that it prints one line
- SPEC at head: L20947-20950; J1 list: L20734-20737
- Source: fold-j1-r3-q1-fold (9f15e64d)
- Status: approved as is 2026-10-14 (auto); J1 list: PENDING (owner 2026-10-13 also approved all pending J1 wordings)

#### J1-W19

> With the parent card given, a plate that fails the stub check meets §2's stub check, not AT10.

- Prints: spec sentence after AT10's clause (which refusal a failing plate meets when the parent card is given)
- SPEC at head: L20953-20955; J1 list: L20740-20742
- Source: fold-j1-r3-q1-fold (9f15e64d)
- Status: approved as is 2026-10-14 (auto); J1 list: PENDING (owner 2026-10-13 also approved all pending J1 wordings)

#### J1-W20

> and, where the kit sheet that came with the new card gives this kit no `--seat-check` value, your signer's `[fingerprint/path]xpub` record at the path of each of your seats that a shape of the new card uses (one quoted value each),

- Prints: AT53 (kit notes): clause in the THEIR_KIT_MK1_PLATES gloss
- SPEC at head: L21455-21458; J1 list: L21242-21245
- Source: fold-j1-r5-fold (4d8b6bd8)
- Status: approved as is 2026-10-14 (auto); J1 list: PENDING (owner 2026-10-13 also approved all pending J1 wordings)

#### J1-W21

> and, where the kit sheet that came with the new card gives your kit no `--seat-check` value, your signer's `[fingerprint/path]xpub` record at the path of each of your seats that a shape of the new card uses (one quoted value each),

- Prints: `mr procedure for-a-co-signer` page: same clause, "your kit" voice
- SPEC at head: L21537-21540; J1 list: L21324-21327
- Source: fold-j1-r5-fold (4d8b6bd8)
- Status: approved as is 2026-10-14 (auto); J1 list: PENDING (owner 2026-10-13 also approved all pending J1 wordings)

#### J1-W22

> and THEIR_KIT_SEAT_CHECKS the `--seat-check` arguments your kit's notes give and those the kit sheet that came with the new card gives, each with its flag

- Prints: `mr procedure for-a-co-signer` page: THEIR_KIT_SEAT_CHECKS gloss (approved wording 4, "your kit" voice only)
- SPEC at head: L21542-21544; J1 list: L21329-21331
- Source: fold-j1-r5-fold (4d8b6bd8)
- Status: approved as is 2026-10-14 (auto); J1 list: PENDING (owner 2026-10-13 also approved all pending J1 wordings)

#### J1-W23

> your check: `mr verify MR1_CARD --card CHAIN_CARD --network <net> --seeds "THEIR_OWN_SEED" --keys THEIR_KIT_MK1_PLATES "THEIR_DEVICE_RECORD" THEIR_KIT_SEAT_CHECKS`, with every other card of this set in this kit as `--card` (one `--card CHAIN_CARD` each), MR1_CARD being this card's strings, CHAIN_CARD another card's strings (one quoted value each; a chunked card's strings together), THEIR_OWN_SEED your seed's words or its ms1 plate, THEIR_KIT_MK1_PLATES this kit's mk1 plates (one quoted value each), THEIR_DEVICE_RECORD your signer's record and THEIR_KIT_SEAT_CHECKS the `--seat-check` arguments this kit's notes give, each with its flag

- Prints: addendum kit notes (`mr create`): the "your check" line, §5c today's check line extended to name the parent; ` "THEIR_DEVICE_RECORD"` and its gloss are printed where today's rule prints them
- SPEC at head: L21487-21496; J1 list: L21274-21283
- Source: fold-j1-r5-fold (4d8b6bd8)
- Status: approved as is 2026-10-14 (auto); J1 list: PENDING (owner 2026-10-13 also approved all pending J1 wordings)

#### J1-W24

> seat @<i>: in no shape of this card, which needs no key there; check this seat's seed or plate with a card that uses it

- Prints: per-seat line of `mr verify`, `mr member` and `mr export` for an addendum's unused parent seat, filled or not
- SPEC at head: L20292-20294; J1 list: L20079-20081
- Source: fold-j1-x2-consensus-ratify (14b9f279); fold-j1-x2-consensus-text (3d358732); fold-j1-x2-fold (ff433b1d)
- Status: approved by the owner 2026-10-13 (X-2 ratify); approved as is 2026-10-14 (auto)

#### J1-W25

> `--seat-check` value <p> names seat @<i>, which no shape of this card uses, so it checks nothing

- Prints: warning (`mr verify`, `mr member`, `mr export`) for a `--seat-check` value naming an unused parent seat
- SPEC at head: L20307-20309; J1 list: L20094-20096
- Source: fold-j1-x2-consensus-ratify (14b9f279); fold-j1-x2-consensus-text (3d358732); fold-j1-x2-fold (ff433b1d)
- Status: approved by the owner 2026-10-13 (X-2 ratify); approved as is 2026-10-14 (auto)

#### J1-W26

> Seed, plate and record lines naming such a seat end with no ", sc:<x>"

- Prints: per-seat seed / plate / record lines ("seed <n> → seat @<i>", "plate <k> → seat @<i>", "record <k> → seat @<i>") of `mr verify`
- SPEC at head: L20299-20302 (the spec writes the three line forms in a list, then "ends with no \", sc:<x>\""); J1 list: L20089
- Source: fold-j1-x2-consensus-ratify (14b9f279); fold-j1-x2-consensus-text (3d358732); fold-j1-x2-fold (ff433b1d)
- Status: approved by the owner 2026-10-13 (X-2 ratify); approved as is 2026-10-14 (auto)

#### J1-W27

> THEIR_KIT_SEAT_CHECKS the `--seat-check` arguments this kit's notes give and those the kit sheet that came with the new card gives, each with its flag

- Prints: AT53 (kit notes): THEIR_KIT_SEAT_CHECKS gloss
- SPEC at head: L21459-21461; J1 list: L21246-21248
- Source: fold-j1-x2-consensus-ratify (14b9f279); fold-j1-x2-fold (ff433b1d)
- Status: approved by the owner 2026-10-13 (X-2 ratify); approved as is 2026-10-14 (auto)

#### J1 wordings superseded inside J1 (not in the spec at head; not counted)

- J1-W28 (J1 list #28): "SEAT_RECORD"  Where: AT5 (registration command): the `mr member` command it printed. Spec: NOT IN SPEC (superseded) - AT5 now reads `--seeds "KIT_SEEDS" --keys KIT_PLATES KIT_SEAT_CHECKS <chain cards>` (L20962-20964). Source: fold-j1-spec-r1-fold (d1ed3e6f).
- J1-W29 (J1 list #29): SEAT_RECORD the `[fingerprint/path]xpub` record this signer exports at <path>, seat @<i>'s path  Where: AT5: gloss after the command. Spec: NOT IN SPEC (superseded) - no SEAT_RECORD gloss remains in AT5. Source: fold-j1-spec-r1-fold (d1ed3e6f).
- J1-W30 (J1 list #30): KIT_SEEDS this kit's seeds (words or ms1 plates, one quoted value each)  Where: AT4 and AT5: gloss of KIT_SEEDS. Spec: NOT IN SPEC (superseded) - current text: "KIT_SEEDS this kit's seeds (words or ms1 plates, one quoted value each, the hot child's own ms1 plate among them where this kit holds it)" at L20931-20933 (AT4), L20963-20965 (AT5). Source: fold-j1-spec-r1-fold (d1ed3e6f).
- J1-W31 (J1 list #31): your check: `mr verify MR1_CARD --card PARENT_CARD --network <net> --seeds "THEIR_OWN_SEED" --keys THEIR_KIT_MK1_PLATES "THEIR_DEVICE_RECORD" THEIR_KIT_SEAT_CHECKS`; gloss: "the parent card's strings (one quoted value; a chunked card's strings together)" and THEIR_KIT_MK1_PLATES "this kit's mk1 plates of this card and of its parent (one quoted value each)"  Where: addendum kit check line (`mr create` kit notes). Spec: NOT IN SPEC (superseded) - replaced by the CHAIN_CARD check line (L21273-21283). Source: fold-j1-x2-fold (ff433b1d).

### J2 (62 wordings, J2-W1 to J2-W62)

Carried verbatim from `j2-wording-pass.md` (spec head `9d5f6380`; SPEC unchanged since, so its line numbers hold at head). IDs are the list's `W1` to `W62`, prefixed `J2-`. Its own header: Spec at head `9d5f6380` (branch `spec/fold-j2`, base `a93c86aa`). Each text is taken from the SPEC at head by script, with the SPEC's line wraps joined by one space; nothing else is changed (`\"` is as written in the SPEC). "SPEC" gives the line range at head; "last changed" is the newest commit `git blame` shows for those lines. "author" is `fold-j2-spec-author.md` §4 (numbered wordings); the fold reports are named by file; "#n" is the number the report gives the wording; "Wn" in r1-open-fold is its own label. Wordings keep the SPEC's placeholders (`<x>` filled by `mr`).

#### J2 section A. `create`: flags, help text, usage refusals, report lines

##### J2-W1 — `--root-letters` help

- Prints: `create --help` (both forms of help)
- SPEC: L21925-21930; last changed: `e86d6771`
- Source: author #22 (new, Q1)
- Supersedes: author #22's text, as reworded by r1-fold #9 (r1 I4)

> The letters your set's roots made, as every line \"root … made letters …\" in the kit notes of this set's cards (the first card's, and each successor's made with `--root -`) gives them, on a later card of a set made with `--root`: `create` then prints the root's move check (T21), and a new root (`--root -`) must replace every seat they fill

##### J2-W2 — `--root-letters` usage refusal (needed, absent)

- Prints: `create --supersedes --root -` without `--root-letters`: usage, exit 2, before any prompt
- SPEC: L21932-21936; last changed: `e86d6771`
- Source: author #23 (new, Q1)
- Supersedes: author #23's text, as reworded by r1-fold #9 (r1 I4)

> `--root` on `--supersedes` needs `--root-letters`, the letters your old roots made (every line \"root … made letters …\" in the kit notes of this set's cards (the first card's, and each successor's made with `--root -`)): a new root must replace every seat they fill

##### J2-W3 — AT87c

- Prints: `create` stderr after "mr: ", exit 1 (letter in `--root-letters` that fills no seat of the cards given), step 6
- SPEC: L21950-21956; last changed: `e86d6771`
- Source: open-consensus-text, New user-facing wordings #1 (applied in 3d90cf06)
- Supersedes: open-consensus-text #1's text, as reworded by r1-fold #9 (r1 I4)

> `--root-letters`: letter <L> fills no seat of the cards given (their letters: <list>). Copy the letters again from every line \"root … made letters …\" in the kit notes of this set's cards (the first card's, and each successor's made with `--root -`): if <L> is not in those lines, give their letters exactly; if it is, a successor replaced its seat, so give the retired card that has it with `--card`, or leave <L> out

##### J2-W4 — AT26b

- Prints: `create --supersedes --root -` with `--root-letters`: stdout, step 6, before any prompt
- SPEC: L21969-21975; last changed: `e86d6771`
- Source: open-consensus-ratify §5 erratum (applied in 3d90cf06); open-fold
- Supersedes: the ratify §5 erratum's text, as reworded by r1-fold #9 (r1 I4)

> `--root-letters <list>`: root-made seats <seats>; every other seat is an ordinary seed to this run. If any line \"root … made letters …\" in the kit notes of this set's cards (the first card's, and each successor's made with `--root -`) names a letter not in <list>, stop and run `create` again with every letter of those lines: a letter left out keeps that seat's old-root seed on this card

##### J2-W5 — AT23 (T25)

- Prints: `create --root -` without `--root-first-card`: usage refusal, exit 2, before any prompt
- SPEC: L21981-21995; last changed: `ca57cac9`
- Source: author #11

> `--root` makes the first card of a new seed set, and only that card. Type `--root-first-card` to confirm that no card has ever been made from root <n> on <network> (a re-run at the first card's sitting is the same first card). `mr` cannot check this: it is your statement. If it is false, `create` makes again every seed root <n> made before, at the same letters: a holder who has left, or a thief who took one of those seeds' plates or signers, then holds a key to the new set, and the new set shares seeds with the old one. To add to an existing set use `mr create --addendum-to` with ordinary seeds; a new root joins a set only on a successor that replaces every seat the old root made (`--supersedes --root - --root-first-card --replace …`)". <n> is the root's number (1 with one `--root -`); with several roots, "root <n>" prints, in both places, as "roots" followed by every root's number joined as a list ("roots 1 and 2"); <network> is the run's network as `mr` prints it ("main", "testnet", "signet" or "regtest")

##### J2-W6 — AT24 (`--root-first-card` help)

- Prints: `create --help` (both forms of help)
- SPEC: L21998-22002; last changed: `ca57cac9`
- Source: author #12 (the author lists the design note's text and F3:384-394's alternative; the SPEC holds the text printed here)

> Confirm that this `--root` run is the root's first card on this network, or a re-run at that card's sitting. A statement, not a check. Confirming it falsely gives every seed the root made before to the new set again: a departed or stolen holder's letter is then a key to the new set

##### J2-W7 — AT26

- Prints: `create` stdout in every `--root` run's report, right after each root's "root <n> has now made letters <list>; it makes no other card" line
- SPEC: L22005-22007; last changed: `ca57cac9`
- Source: author #14

> root <n>: you attested this is its first card on <network>", <n> that root's number and <network> as in AT23.

##### J2-W8 — AT25 (T10)

- Prints: `create` refusal, exit 1, in *Root mode: order of the run* right after the chain
- SPEC: L22032-22037; last changed: `3d90cf06`
- Source: author #13; open-consensus-text, Removed text (Q6 B', applied in 3d90cf06)
- Supersedes: author #13's text with its "seed <m>" filling for a `--seeds` seed, removed by open-consensus-text (Q6 B')

> root <n> made seat @<i> of <card id or key record>: a root makes seeds only at its first card; give that seat's key from its signer, or use a new root", <card id or key record> filled as T5 fills it ("set <set id>" for an mr1 card, "md1 <policy id prefix>" for an md1, "key record" for a `--sibling-keys` value); <i> the seat on that card.

##### J2-W9 — Kept-seat `--seat-map` refusal

- Prints: `create --addendum-to` / `create --supersedes`, exit 1, step 8
- SPEC: L22062-22066; last changed: `ca57cac9`
- Source: author #24 (new)

> `--seat-map`: item <k> gives seat @<i> letter <M>, but this set's cards give it <L> and this run does not replace it: give <L> there (only a `--replace` seat takes a new letter)", <k> the item's position from 1, <M> the item and <L> the letter.

##### J2-W10 — `create` synopsis, `--root` clause

- Prints: `create` synopsis in §7 (usage line of `create --help`)
- SPEC: L24861; last changed: `ca57cac9`
- Source: (not in a fold report)

> [--shapes <file>] [--room <n>] [--root - … --root-first-card [--root-label-set-id]]

##### J2-W11 — `create` synopsis, later-card clause

- Prints: `create` synopsis in §7 (usage line of `create --help`)
- SPEC: L24863; last changed: `ca57cac9`
- Source: (not in a fold report)

> [--card <mr1> …] [--no-other-addenda] [--root-letters <L,…>]]


#### J2 section B. The composed successor command (printed inside AT18 and AT21)

##### J2-W12 — Part 1b

- Prints: AT18 line 4; AT21 option (1) and option (2) commands (every successor command a J2 row composes)
- SPEC: L22074-22077; last changed: `e86d6771`
- Source: r1-fold #16 (r1 I13 (a))

> When the run that prints the command was given `--root-letters`, " `--root-letters <list>`" follows part 1 (after its " `--network <net>`"), <list> the run's `--root-letters` in capitals, each once, ascending, comma-separated.

##### J2-W13 — Part 3, the new-root form

- Prints: AT21 option (2) command
- SPEC: L22079-22085; last changed: `ca57cac9`
- Source: (not in a fold report)

> **Part 3, the new-root form** (AT21's option (2)): "`--root - --root-first-card --seat-map <map>`", <map> one item per card seat of the successor, in card seat order, comma-separated: a kept seat's letter as the cards the run was given show it (the predecessor's, or, for a seat an addendum added, that addendum's), a seat of <R>'s letter from the letters step, `hot` at `@<h>`, and each seat the addendum run adds, `@<s>`, its letter from the letters step (*AT21*, below).

##### J2-W14 — H-S's new-root source line

- Prints: AT21 option (2), after the consent-flag clause, when `@<h>` is root-made; replaces H-S's §5d source line when the new root fills `@<p>`
- SPEC: L22087-22088; last changed: `ca57cac9`
- Source: author #26

> "seed <P'> is the new root's child: `create` derives it; give no seed and no records for it"

##### J2-W15 — Part 4a, the seats an addendum adds

- Prints: AT18 line 4 and AT21 options' commands, after part 4
- SPEC: L22100-22109; last changed: `3d90cf06`
- Source: author §3 Q5 (A); open-consensus-text, Q5 plain A (3d90cf06)

> **Part 4a (J2), the seats an addendum adds**. In AT18's and AT21's commands, for each seat `@<s>` the addendum run adds (its seats above the live chain's highest card seat, §5d), ascending, after part 4: "`--keys @<s>=KEY --word1 @<s>=WORD1`", KEY that seat's key at round 0 (in AT18 the key the addendum run was given for it; in AT21 (2) the new seed's key at seat `@<s>`'s path at round 0) and WORD1 its seed's first word (for a seat a new root fills, the first word of the root's child for it). So the design note's AT21 (2) "…" item "the new person's seat's `--keys @<s>=KEY`" is printed here, not in "…".

##### J2-W16 — One backtick pair per whole command (item 8)

- Prints: AT18 line 4; AT21 option (1) and option (2) commands
- SPEC: L21829-21836; last changed: `3d90cf06`
- Source: open-consensus-text #5; open-consensus-ratify §6 (item 8; applied in 3d90cf06)

> a whole command that a §5e row prints (AT18's line 4, AT21's option (1) and option (2) commands) prints inside one backtick pair, opening before `mr` and closing after its last part (after part 7's "…" when that part prints), its parts joined by one space and no part in its own backticks; a hot flag printed outside a whole command (AT18's line 3; §5d's AT80, AT81 and AT83) keeps its own pair. J3's AT47 follows this item.

##### J2-W17 — Option (1) command: `--network` and `--root-letters`

- Prints: AT21 option (1) command
- SPEC: L22138-22141; last changed: `ca57cac9`
- Source: author #8 (option (1)'s command gains `--network` and `--root-letters` parts)

> option (1)'s command gains " `--network <net>`" when the run's network is not main and, when the run was given `--root-letters`, " `--root-letters <list>`", as part 1 and part 1b do


#### J2 section C. `create --addendum-to` given `--root -` (AT21)

##### J2-W18 — AT21 line

- Prints: `create --addendum-to … --root -`: stderr after "mr: ", exit 1, step 7, before any prompt (one line)
- SPEC: L22116-22131; last changed: `4b4cd032`
- Source: author #8 (AT21 in full, with its J2 additions); r1-fold #5, #10, #14; r3-fold #2; r3-q1-fold
- Supersedes: author #8's AT21 line; its consent-flag clause (r3-fold #2) is now W19

> a root makes seeds at its first card only, so root <n> cannot back a new seat here. Either (1), recommended for one person, funds stay where they are: give the new seat an ordinary seed at a free letter (<free letters>), keep its ms1 plate, write it in the journal, and run `mr create --addendum-to <card strings> <chain flags> …` without `--root`; or (2) a new root for the whole set: a room successor (a full move) that replaces every seat root <n> made (<seats>, the hot seat @<h> included when root <n> made its parent) with a new root's children, gives every other seat a new round, and sweeps every shape: new seeds and plates for each holder of those seats, a new key export for every other holder: make the new root with letters <letters> and <L+>, then run " followed by the command (a room successor in its new-root form, <R> = <seats>), then ", <file> holding every shape of this set's chain (the predecessor's and each addendum's, in card seats) with the new person's seat added as seat @<s>, filled by the new root's child at <L+>; a room successor takes every shape from <file>, and one left out is dropped

##### J2-W19 — Consent-flag clause (AT21 option (2); AT18 line 4, slots form and 8-shapes form)

- Prints: end of the `<file>` sentence in AT21's line, in AT18's line 4 (slots form) and in AT18's line 4 (8-shapes form); in AT21 with the hot source line, the clause is followed by "; " and H-S's new-root source line; in AT18 by "."
- SPEC: L22131-22136; also printed at L22383, L22392; last changed: `d0a6d47f`
- Source: r3-q1-fold, New user-visible wording (option D, d0a6d47f)
- Supersedes: r3-fold #2 (" (… also takes every consent flag, such as `--hot-cold-seed`, that a card of this set was made with or that this addendum's shapes need)")

> (… also takes every consent flag, such as `--hot-cold-seed`, that this run was given or that a card of this set was made with, as its kit notes list them; the successor holds every shape on one card and checks them together, so it may still refuse, naming a flag and why, before anything is made: add the flag if you accept it, and run the command again)

##### J2-W20 — AT21, `<seats>` empty

- Prints: AT21 line, the parenthesis after "replaces every seat root <n> made"
- SPEC: L22153; last changed: `3d90cf06`
- Source: open-consensus-text #2

> reads "(none is left on this set's live cards)"

##### J2-W21 — AT21, no seat for a new root

- Prints: AT21 line: the text after option (1)'s command, in place of option (2)
- SPEC: L22157-22160; last changed: `e278e217`
- Source: r1-fold #10 (r1 I5); r2-fold #9 (r2 I4: condition "In a run given `--root-letters`")
- Supersedes: r1-fold #10's text, as conditioned by r2-fold #9

> option (2) is not printed: the text after option (1)'s command reads ". A new root would make no seed here: a root makes only the creator's and the heirs' seeds"

##### J2-W22 — AT21, letters list and added-seat clause

- Prints: AT21 line: "make the new root with letters <letters> and <L+>" and the `<file>` clause's added-seat words
- SPEC: L22172-22183; last changed: `ca57cac9`
- Source: author #8 (its Q5 bullets: "with letters <letters> and <L+>", "filled by an ordinary seed at <L+>", "the new people's seats added as seats <list>"); open-consensus-text, Q5 plain A

> "<letters> and <L+>" prints as one list: the letters of <R> but `@<h>`, in seat order, then the letter of each added seat the new root fills, joined as a list ("make the new root with letters E and F" for one root-made seat taking E and one added heir's seat taking F; "with letters E" when the added seat is a co-signer's). In the <file> clause, `@<s>` and <L+> are the first added seat and its new letter, and "filled by the new root's child at <L+>" reads "filled by an ordinary seed at <L+>" for a seat the new root does not fill; with several added seats the clause reads "with the new people's seats added as seats <list>, each filled as part 4a gives it"; with none, the words " with the new person's seat added as seat @<s>, filled by the new root's child at <L+>" are left out.

##### J2-W23 — AT21, letters short

- Prints: AT21 line: the part after "a new key export for every other holder:" when the letters step gives too few letters
- SPEC: L22190-22193; last changed: `ca57cac9`
- Source: (not in a fold report)

> replaced by AT17 with "for <what>" in place of "for seat @<i>", <what> listing, joined by "and": "seat @<i>" for each seat of <R> the step could not give a letter, in seat order, and "the new person's seat @<s>" for each added seat it could not.

##### J2-W24 — AT21, without `--root-letters`

- Prints: `create --addendum-to … --root -` given no `--root-letters`: option (2) of AT21
- SPEC: L22195-22202; last changed: `e278e217`
- Source: author #9 (new, Q1); r1-fold #9; r2-fold #10 (r2 I4)
- Supersedes: author #9's text, as reworded by r1-fold #9 (r1 I4) and r2-fold #10 (r2 I4)

> "(2) a new root for the whole set: a room successor (a full move) that replaces every seat root <n> made with a new root's children, gives every other seat a new round, and sweeps every shape: run this command again with `--root-letters <L>,<L>…`, the letters from every line \"root … made letters …\" in the kit notes of this set's cards (the first card's, and each successor's made with `--root -`), and it prints that successor's command", and nothing follows it (this form prints whatever the added seats' roles are)


#### J2 section D. `create --supersedes --root -` keeping a root-made seat (AT22)

##### J2-W25 — AT22

- Prints: `create --supersedes … --root -`: stderr after "mr: ", exit 1, step 8, before any prompt
- SPEC: L22216-22221; last changed: `e86d6771`
- Source: author #10; r1-fold #3 (r1 C1)

> A new root cannot back seats <kept seats>: they come from your old root's words. Giving <replaced seats> a new root would leave you two root plates to guard, each backing part of the set. Give <replaced seats> an ordinary seed with its own plate, or replace every seat your old root made (<all root seats>, the hot seat included when your old root made its parent) to have one new root back them all"

##### J2-W26 — AT22 fills: `<all root seats>`, `<kept seats>`, `<replaced seats>`

- Prints: AT22 line
- SPEC: L22222-22233; last changed: `92025f32`
- Source: r1-open-fold W1 (owner 2026-10-14, r1 open Q1 A)
- Supersedes: r1-fold #4 (<replaced seats>, r1 I13 (b))

> <all root seats> is every root-made seat, ascending; <kept seats> those of them the successor keeps (on its shapes or below its highest card seat, and not in `--replace`, or in `--replace` as a privacy replacement, or, for `@<h>`, whose `@<p>` keeps its seed); <replaced seats> the seats this run may give the new root's children (review r1 I13 (b); owner 2026-10-14, r1 open Q1 A): each `--replace` seat but `@<h>` that is a seed replacement (§5d *Which replacement `create` read*: its letter on this card is not its old one) and each seat the run adds, each whose letter on this card a `creator` or `heir` role of the run lists, ascending (a privacy replacement, `@<h>`, and a seat whose letter only a `cosigner` role or no role lists are never in it); each joined as a list.

##### J2-W27 — AT22, empty form

- Prints: AT22 when `<replaced seats>` is empty
- SPEC: L22236-22244; last changed: `92025f32`
- Source: r1-open-fold W2 (owner 2026-10-14, r1 open Q1 A)
- Supersedes: the empty form r1-fold left open as Q1 options (A) to (C)

> AT22 reads instead: "A new root cannot back seats <kept seats>: they come from your old root's words, and this run gives the new root no seat (a seat replaced at its old letter keeps its seed; a co-signer's seat takes no root child). Leave out `--root -` and `--root-first-card`, or replace every seat your old root made (<all root seats>, the hot seat included when your old root made its parent) at a new letter each to have one new root back them all", its fills and its hot clause as above (`--root-first-card` without `--root -` is an argument parser conflict, so both flags are named).


#### J2 section E. The move check (T21), AT27, AT20, AT29, AT31, the rehearsal line

##### J2-W28 — AT28

- Prints: `create --addendum-to` / `create --supersedes` given `--root-letters`: stdout, right before the order of an addition or of a successor
- SPEC: L22254-22262; last changed: `92025f32`
- Source: r1-open-fold W4 (owner 2026-10-14, r1 open Q2 A)
- Supersedes: author #16 and r1-fold #7 (r1 I3)

> "before you engrave this card or deposit anything: with each root plate of this set that made any of letters <kept root letters> out in turn (the lines \"root … made letters …\" in the kit notes of the first card and of each successor made with `--root -` say which root made which), run `mr child --check --network <net> <new card strings> <chain cards>` once per such plate, typing that plate at its prompt; each run must pass. If a run fails, a key was exported with a passphrase or from another seed: export it again with none and run `create` again. Then put each root plate back"

##### J2-W29 — AT28 fills: `<kept root letters>`, `<new card strings>`, `<chain cards>`, `<net>`

- Prints: AT28 line
- SPEC: L22262-22270; last changed: `92025f32`
- Source: r1-open-fold W5 (r1 open Q2 A; r1 I3)

> <kept root letters> is every letter of `--root-letters` that a seat of the new card has (a kept root-made seat's letter; a seed replacement's new letter is fresh, so never one of them), in capitals, each once, ascending, joined as a list; it is never empty when AT28 prints; with one letter, "any of letters <L>" reads "letter <L>". A root plate of this set none of whose letters is among them is not named: `mr child --check` with it would check no seat and exit 1 (AT27), so AT28 never names a run that fails as printed

##### J2-W30 — AT29

- Prints: `create` stdout, the line after AT76 for each kept root-made seat that is an heir's seat or is `@<p>` (also in AT18 line 2)
- SPEC: L22291-22295; last changed: `ca57cac9`
- Source: author #17 (with `mr child --network <net> --letters <L>`, r8 I-6); trigger changed by r1-open-fold W6 (92025f32)

> "seat @<i> (letter <L>) is root-made and on no signer of yours: get its key at <path> in one of two ways: take the root plate out, run `mr child --network <net> --letters <L>`, load the words on a signer at this sitting with no passphrase, export the key, and wipe that signer; or ask its holder to export it from their own plate"

##### J2-W31 — Successor's root rehearsal line

- Prints: `create --supersedes` without `--root -`, given `--root-letters`: last line of the kit notes of each creator kit
- SPEC: L22303-22314; last changed: `92025f32`
- Source: author #21; r1-fold #8 (r1 I3); r1-open-fold W7
- Supersedes: author #21's text and r1-fold #8's, as reworded by r1-open-fold W7 (r1 open Q2 A)

> "rehearse yearly, on the offline computer: `mr child --check --network <net> MR1_CARD`, typing in turn each root plate of this set that made any of letters <kept root letters> (the lines \"root … made letters …\" in the kit notes of the first card and of each successor made with `--root -` say which root made which; one run per plate, each its ms1 string at the prompt and that root's passphrase from memory, none if it has none), each run must exit 0 (it prints no words); a letter this card replaced prints \"letter <L>: replaced on this card\". If a run fails, or you cannot recall a passphrase: keep every signer, wipe none of them and deposit nothing more to this card's shapes; <the procedure pointer \"Rehearsing the root\">. Then wipe the offline computer: <the wipe line>"

##### J2-W32 — AT27 (`mr child --check` on a successor or an addendum)

- Prints: `mr child --check`: "letter <L>: replaced on this card" in place of T17's line; exit rule
- SPEC: L22322-22330; last changed: `3d90cf06`
- Source: author #15; open-consensus-text #6 (consensus N1: also on an addendum; applied in 3d90cf06)

> When the positional card is a successor (its successor flag set, §3), or an addendum (its addendum flag set: an addendum repeats every seat of its parent, so a mask letter on none of its seats was replaced by a successor of its chain), a letter of the root's mask (or of `--letters`) that no seat of the card has prints "letter <L>: replaced on this card" in place of T17's "letter <L> is on no seat of this card", and it is neither failed nor checked. The exit code stays §7's rule: 0 when no letter failed and at least one letter was checked and matched; so a successor on which every mask letter was replaced exits 1 (nothing checked), with no further line.

##### J2-W33 — AT20 (`mr child --letters` outside the mask)

- Prints: `mr child --letters`: usage refusal, exit 2, before any passphrase prompt
- SPEC: L22336-22342; last changed: `ca57cac9`
- Source: author #7

> "this root's mask does not list <L>: this root makes only letters <list>, fixed in its words. For a new person, make an ordinary seed at a letter no card of this set uses (choose word 1 from that letter's words, and dice or pills for the rest), keep its ms1 plate, write it in the journal, and add it with `mr create --addendum-to`", <list> the mask's letters, ascending, joined as a list.

##### J2-W34 — AT31

- Prints: every `--root` run's creator kit notes (first card; new-root successor), right after the later-card line
- SPEC: L22347-22349; last changed: `ca57cac9`
- Source: author #18

> "later cards of this set keep fingerprints: `mr child` checks nothing without them, and the move check (T21) cannot pass"


#### J2 section F. `create --addendum-to`: no room (AT18)

##### J2-W35 — AT18 line 1, after AT18's first sentence

- Prints: `create --addendum-to` stderr, exit 1, step 7
- SPEC: L22359-22365; last changed: `ca57cac9`
- Source: author #2

> Room is the spare slots kept at the first card so that a later shape's addresses never collide with an earlier one's. You do not need a new wallet: a room successor keeps your seeds, ms1 plates, root plate and letters, and gives every seat a new round, so new keys, new addresses and new mk1 plates, with fresh room; the funds are swept into it and each signer registers the new card. First each holder exports their seat's key at its new path:"

##### J2-W36 — AT18 line 3 (hot line)

- Prints: AT18, on a card with a hot seat (also AT21's "Hot seat not in <seats>" case)
- SPEC: L22373-22375; last changed: `ca57cac9`
- Source: author #3

> "seat @<h> is the hot seat: the successor derives its key at the new round from the same child, <P>/<len>/<j>: give `--hot-child <P>:<len>`, " followed by H-R's source line (§5d).

##### J2-W37 — AT18 line 4, slots form

- Prints: AT18, after "Then run " and the composed command (without the consent-flag clause, which is the clause entry above)
- SPEC: L22379-22383; last changed: `4b4cd032`
- Source: author #4 (r8 I-2 (3)); r3-fold #2; r3-q1-fold
- Supersedes: author #4's line 4 with r3-fold #2's clause (now W19)

> , <file> holding every shape of this set's chain (the predecessor's and each addendum's, in card seats) and the shapes this addendum was to add; a room successor takes every shape from <file>, and one left out is dropped

##### J2-W38 — AT18 line 4, 8-shapes form

- Prints: AT18, after "Then run " and the composed command, when the chain has 8 shapes or the addendum would pass 8 (without the consent-flag clause)
- SPEC: L22388-22392; last changed: `d0a6d47f`
- Source: author #5 (new); r3-fold #2; r3-q1-fold
- Supersedes: author #5's line 4 with r3-fold #2's clause (now W19)

> , <file> holding at most 8 shapes, in card seats: the shapes of this set's chain you keep (the predecessor's and each addendum's) and the shapes this addendum was to add; a room successor takes every shape from <file>, and one left out is dropped

##### J2-W39 — AT18 line 5

- Prints: AT18, last line
- SPEC: L22398-22400; last changed: `ca57cac9`
- Source: author #6

> "Or start a new seed set with new seeds, giving every card of this set as `--sibling`. Never make a new first card from these seeds at round 0: it repeats this set's keys"


#### J2 section G. Letters run out (AT17)

##### J2-W40 — AT17, way out

- Prints: wherever `create` prints AT17's first sentence ("for seat @<i>", "for the hot seat's new parent seed", "for <what>"): continues on the same line
- SPEC: L22411-22413; last changed: `ca57cac9`
- Source: author #1

> " The way out is a new seed set: see `mr procedure a-new-set-when-letters-run-out`. Never make it at round 0 from these seeds: that repeats this set's keys"


#### J2 section H. Day-0 checks, kit notes and closing lines on a later card

##### J2-W41 — Heir plate check on a later card

- Prints: `create --addendum-to` / `create --supersedes` stdout, closing checklist, right after the order of an addition or of a successor (after AT14 on a successor)
- SPEC: L22425-22442; last changed: `e86d6771`
- Source: author #25; r1-fold #11 (r1 I6)
- Supersedes: author #25's text, as extended by r1-fold #11
- Amended: J2-PLAN-OPEN Q2 = B (the J2 plan's answers' fold, a spec erratum, 2026-10-16): the command's `--keys` is one quoted placeholder per mk1 plate, glossed after the command (J2-W65); the J2 plan's S1 fold (Fable S1's Q12 side case, Brian 2026-10-16): its `--seeds` is `"<NAME>_PLATES"`, every ms1 plate of the bag, glossed after the command (J2-W65); quoted below as amended

> **The heir plate check on a later card.** `create --addendum-to` and `create --supersedes` print, on stdout, in the closing checklist, for each seat of the new card whose seed is new on this card (a seat an addendum or a room successor adds, or a seed replacement; never a privacy replacement) and whose letter a role `heir:` lists, one line, right after the order of an addition or of a successor (after AT14 on a successor): "before sealing <name>'s bag: `mr verify MR1_CARD --network <net> --set-id <id> --seeds \"<NAME>_PLATES\" --keys \"<NAME>_BAG_MK1_PLATE_1\" \"<NAME>_BAG_MK1_PLATE_2\" <chain cards>`, <NAME>_PLATES that bag's ms1 plates, comma-separated inside the one pair of quotes, or one pair of quotes each, and <NAME>_BAG_MK1_PLATE_1, <NAME>_BAG_MK1_PLATE_2 and so on that bag's mk1 plates, one quoted value each", <name> the heir's role name, <NAME> it in capitals, <id> the new card's set id, <chain cards> AT4's, MR1_CARD glossed as §7 `create` *Root mode: day-0 checks* glosses today's heir plate check (the new card's strings); one quoted value per mk1 plate, as T20's line gives `\"KEY_1\" \"KEY_2\"` (J2 plan Q2, r1 M13: one value holding several plates is refused); every ms1 plate of the bag in `--seeds` (J2 plan S1: an heir with two or more seeds holds a plate for each, and the line filled with one of them is refused). It is today's heir plate check with <chain cards> added, so an addendum's parent-seat plates pass the stub check (AT10). A new-root successor prints, for each heir seat whose words it printed, today's line with <chain cards> added, in today's place, in place of this line; any other heir seat whose seed is new gets this line.

##### J2-W42 — New-root successor's `mr verify` lines end with `<chain cards>`

- Prints: `create --supersedes … --root -`: T20's `verify` lines and the heir plate checks
- SPEC: L21901-21904; last changed: `e86d6771`
- Source: r1-fold #12 (r1 I7)

> each `mr verify` line it prints (T20's and the heir plate checks) ending with <chain cards> (AT4's), so a kept seat's plate passes the stub check across a chain)

##### J2-W43 — AT32

- Prints: `create --addendum-to`: last line on stdout
- SPEC: L22443-22444; last changed: `ca57cac9`
- Source: author #19 (O30 = B form)

> "next: put this card in every kit; see `mr procedure adding-a-person-addendum`"

##### J2-W44 — Later-card kit line (reworded) and AT31 pointer

- Prints: §7 `create` kit notes (creator kit of every `--root` run): the one later-card line
- SPEC: L25169-25176; last changed: `3d90cf06`
- Source: author #20 (with AT31 after it, #18)

> "later cards are addenda or successors, with ordinary seeds; root-made seeds stay ordinary seeds given by their words (`mr child` on the offline computer prints them from the root plate: <the procedure pointer "Restoring from the root plate">) or their keys; give `create` `--root-letters <list>` on every later card of this set", <list> every mask letter of every root of this run, ascending, comma-separated; then AT31 (§5e).


#### J2 section I. `mr procedure` and `mr --help`: J2's pages

##### J2-W45 — Procedure list: titles and order

- Prints: `mr procedure` (list) and `mr --help`
- SPEC: L22450-22455; last changed: `ca57cac9`
- Source: author #27 to #29 (page titles)

> `mr procedure` lists, after "The journal", in this order, "Adding a person (addendum)", "Replacing a seat" and "A new set when letters run out"; their names, by §5d's rule, are `adding-a-person-addendum`, `replacing-a-seat` and `a-new-set-when-letters-run-out`. `mr --help` prints them after "The journal", in the same order.

##### J2-W46 — Page "Adding a person (addendum)", paragraph 1

- Prints: `mr procedure adding-a-person-addendum`
- SPEC: L22460-22466; last changed: `ca57cac9`
- Source: author #27 (AT58, `mr verify MR1_CARD --network NET --digest DIGEST`)

> "Adding a person: the new person gets an ordinary seed at a free letter and its own ms1 plate, and the addendum card goes into every kit: one per holder of a letter on the card, and a new kit for the new person. For each kit: mail or hand over the card and plates, have the holder run `mr verify MR1_CARD --network NET --digest DIGEST` and tell you it passed, and write both in the journal. Give `--kits-updated` only after every holder has confirmed."

##### J2-W47 — Page "Adding a person (addendum)", paragraph 2 (steps 1 to 4)

- Prints: `mr procedure adding-a-person-addendum`
- SPEC: L22467-22481; last changed: `e86d6771`
- Source: author #27 (steps, new); open-consensus-text #3 (Q1: `--root-letters` in step 3); r1-fold #9, #15 (r1 I4, I12)
- Supersedes: author #27's steps paragraph, as extended by open-consensus-text #3 and reworded by r1-fold #9 and #15

> "1. Make the new person's seed at a free letter: choose word 1 from a free letter's words, and dice or pills for the rest (`mr create --addendum-to` lists the free letters when it refuses a used one), and engrave its ms1 plate. 2. Export the new seed's key at the seat's path: run `mr create --addendum-to` without it, and it prints the path. 3. Run `mr create --addendum-to` with every other card of this set as `--card`, and `--no-other-addenda` when none of them is an addendum of the live card, the new person in a role and, if a root made any seed of this set, `--root-letters` with the letters from every line \"root … made letters …\" in the kit notes of this set's cards (the first card's, and each successor's made with `--root -`): `create` then prints the root's move check, which runs before the card is engraved. 4. Follow the order of an addition that `create` prints; if the new person is an heir, run the heir plate check it prints before sealing the bag."

##### J2-W48 — Page "Adding a person (addendum)", paragraph 3

- Prints: `mr procedure adding-a-person-addendum`
- SPEC: L22482-22487; last changed: `3d90cf06`
- Source: author #27 (AT59, Q2); open-consensus-text #4 (Q2, merged no-`mr` text)
- Supersedes: author #27's AT59 paragraph (Q2), replaced by open-consensus-text #4

> "Call each holder. They read the first 8 characters of the digest on the first \"card digest: \" line that `mr verify MR1_CARD --network NET --digest DIGEST` prints, and you compare them with the journal; a holder without `mr` reads instead the last 8 characters of the card's first string, and you compare them with the same characters of your own copy of the card. Then write \"confirmed\"."

##### J2-W49 — Page "Adding a person (addendum)", paragraph 4 (glosses and journal)

- Prints: `mr procedure adding-a-person-addendum`
- SPEC: L22488-22494; last changed: `ca57cac9`
- Source: author #27 (journal paragraph, Q8)

> "MR1_CARD is the addendum's strings, NET the network your kit notes name, and DIGEST the addendum's card digest, which `create` printed. In the journal write: the new seed made (its letter, never its words); its ms1 plate and each mk1 plate engraved; \"mailed DIGEST_8 to HOLDER, DATE\" for each card you send; \"confirmed DIGEST_8 by HOLDER, DATE\" for each holder whose check passed; and the day every kit holds the card."

##### J2-W50 — Page "Replacing a seat", paragraph 1

- Prints: `mr procedure replacing-a-seat`
- SPEC: L22497-22510; last changed: `e86d6771`
- Source: author #28 (AT78, Q7, r2 M-H); open-consensus-text (Q7)

> "Replacing a seat: the seat keeps its number and gets a new round; a new seed also gets a fresh letter (choose word 1 from a free letter's words; `mr create` lists them when it refuses a used one). Each changed seat's key must be exported at its new path before the card is made: run `mr create --supersedes` once without those keys, with everything else the command takes, and it prints for each one \"seat @<i> (letter <L>): export its key at <path>\". Export each key there, from a clean signer holding its seed (never one that was at a theft's scene), and run the command again with each as `--keys @I=KEY`, I the seat's number; `mr` never derives a cold seat's key from words. Name each replaced seat's seed: a new seed by the seed in `--seeds` or its word 1 as `--word1 @I=WORD1`, the same seed (privacy only) by `--word1 @I=` its own word 1; `create` says whether it read a privacy or a seed replacement."

##### J2-W51 — Page "Replacing a seat", paragraph 2

- Prints: `mr procedure replacing-a-seat`
- SPEC: L22511-22515; last changed: `ca57cac9`
- Source: author #28 (AT62)

> "A signer that makes its own words: check word 1 against the free letters `create` lists, and generate again if it falls in a used letter's words (about U times in 16, with U letters used). A signer you type words into: choose word 1 from a free letter's words. If you skip this, nothing is lost: `create` refuses a used letter."

##### J2-W52 — Page "Replacing a seat", paragraph 3

- Prints: `mr procedure replacing-a-seat`
- SPEC: L22516-22524; last changed: `e86d6771`
- Source: author #28 (paragraph on `--replace`, `--root-letters`, order and heir check, new); open-consensus-text #3; r1-fold #9, #17 (r1 I4, I15)
- Supersedes: author #28's paragraph, as reworded by r1-fold #9 and #17

> "Give `--replace @I` for each seat to replace, I the seat's number; several at once are allowed. If a root made any seed of this set, give `--root-letters` with the letters from every line \"root … made letters …\" in the kit notes of this set's cards (the first card's, and each successor's made with `--root -`): `create` then prints the root's move check, which runs before the card is engraved. A new root may back the new seeds only when every seat your old root made is replaced. Follow the order of a successor that `create` prints; for each replaced heir seat, run the heir plate check it prints before sealing the bag."

##### J2-W53 — Page "Replacing a seat", paragraph 4 (journal)

- Prints: `mr procedure replacing-a-seat`
- SPEC: L22525-22527; last changed: `ca57cac9`
- Source: author #28 (journal paragraph, Q8)

> "In the journal write: each new seed made (its letter, never its words); each ms1 and mk1 plate engraved; the successor made; each kit updated; each sweep done."

##### J2-W54 — Page "A new set when letters run out", paragraph 1

- Prints: `mr procedure a-new-set-when-letters-run-out`
- SPEC: L22529-22532; last changed: `ca57cac9`
- Source: author #29 (O28 = B)

> "A set has 16 letters, A to P, and a letter stays used while its plates are kept, retired seats included. When none is free, `create` refuses a new or replaced seat's seed, and the way out is a new seed set: a new first card, not a successor."

##### J2-W55 — Page "A new set when letters run out", paragraph 2

- Prints: `mr procedure a-new-set-when-letters-run-out`
- SPEC: L22533-22542; last changed: `e86d6771`
- Source: author #29; r1-fold #17 (r1 I15: `@J`, "J that seat's number and R that round")
- Supersedes: author #29's second paragraph, as reworded by r1-fold #17

> "Which seeds carry: a seed never compromised may fill a seat of the new set, keeping its letter, on a round above every round its letter has on any card of this set (`mr decode` prints each card's seats and rounds): give that seat `--round @J=R`, J that seat's number and R that round, and its key exported at the path `create` prints for it. A compromised seed never carries: its seat gets a new seed. New seeds take any letter free in the new set; a letter a retired seed of this set used may come back, and `create` warns of it. A seed a root made carries only as an ordinary seed, given by its key: never give the old root to `create`."

##### J2-W56 — Page "A new set when letters run out", paragraph 3 (the command)

- Prints: `mr procedure a-new-set-when-letters-run-out`
- SPEC: L22543-22552; last changed: `e86d6771`
- Source: author #29 (the runnable command); r1-fold #17 (r1 I15)
- Supersedes: author #29's command paragraph, as reworded by r1-fold #17

> "Run `mr create --network NET --shapes FILE --seat-map MAP --round @J=R --keys @J=KEY --role NAME=ROLE:LETTERS --sibling OLD_CARD --height H --time T`, MAP each seat's letter in seat order, J a seat's number, with one `--round` for each carried seed's seat, one `--keys` for each seat, one `--role` for each holder and one `--sibling` for every card of this set, retired cards included: the collision test then refuses any key this set used. Never answer `--no-other-cards-on-these-paths` here, and never make the new set at round 0 from this set's seeds: that repeats this set's keys."

##### J2-W57 — Page "A new set when letters run out", paragraph 4

- Prints: `mr procedure a-new-set-when-letters-run-out`
- SPEC: L22553-22558; last changed: `ca57cac9`
- Source: author #29

> "Then follow the order of a move that `create` prints: sweep every shape of this set into the new set, and keep this set's cards and plates, labelled as the order says, until `mr export` with every card of this set finds nothing. In the journal write: the new set made, each new seed made (its letter, never its words), each kit updated, each sweep done."


#### J2 section J. Fold I texts J2 rewords in place (procedures, `mr --help`, kit notes)

##### J2-W58 — Root plate paragraph (procedures; first card's kit notes)

- Prints: procedures' root plate paragraph (RPI), the first card's root-plate note
- SPEC: L19698-19701; last changed: `ca57cac9`
- Source: author #30

> (a re-run at that sitting is the same first card, which `create` asks you to confirm with `--root-first-card`; a later card takes no root but a new one, on a successor that replaces every seat the old root made)

##### J2-W59 — "Later cards" paragraph (procedures)

- Prints: procedures' "Later cards" paragraph (RPI)
- SPEC: L19818-19823; last changed: `ca57cac9`
- Source: author #31

> **Later cards** are addenda or successors, with ordinary seeds (`mr procedure adding-a-person-addendum`, `mr procedure replacing-a-seat`); give `create` `--root-letters` with your root letters on each. Root-made seeds are then ordinary seeds, given by their words (steps 1 to 2) or by their keys; wipe as step 5 once the words are used. Loss and theft are a later version of `mr`'s.

##### J2-W60 — *Order of the sitting*, step (5)

- Prints: §5c *Root mode*, order of the sitting (the plate-engraving procedure text)
- SPEC: L14734-14735; last changed: `e86d6771`
- Source: r1-fold #13 (r1 I8, *Texts J2 amends*)

> (5) on the offline computer, `create --root - --root-first-card --keys …`, the root typed at its prompt;

##### J2-W61 — "The first sitting", step 5

- Prints: `mr procedure the-first-sitting`, step 5
- SPEC: L19327-19328; last changed: `e86d6771`
- Source: r1-fold #13 (r1 I8)

> `mr create … --network NET --root - --root-first-card --keys @0=… --role … --seat-map … > report.txt`

##### J2-W62 — "The first sitting", worked example

- Prints: `mr procedure the-first-sitting`, worked example
- SPEC: L19395-19399; last changed: `e86d6771`
- Source: r1-fold #13 (r1 I8)

> `mr create "wsh(or_d(pk(@0),and_v(v:pkh(@1),older(52560))))" --network mainnet --root - --root-first-card --keys @0=REC_B @1=REC_D --role alice=creator:B,D --role bob=heir:D --seat-map B,D > report.txt`


Fold-report items that are rules, not printed text, are not wordings and stay in `j2-wording-pass.md` ("Fold-report items that are rules, not printed text").

### J3 (wordings J3-W1 to J3-W125)

Written by the J3 spec author (`design/agent-reports/fold-j3-spec-author.md`), spec branch `spec/fold-j3`. Each wording below was checked by script (whitespace collapsed, as `scripts/trace-quote-check.py` normalises) against `design/SPEC_refugium_mr1.md` at the J3 author commit; "SPEC" gives its line range there. Wordings keep the SPEC's placeholders (`<x>` filled by `mr`, CAPITALS by the user); `\"` is as written in the SPEC. "Source" says whether the text is the design note's §7.2 row as written, adapted (and how), or new. Status of each: approved as is 2026-10-14 (auto; owner ruling, FOLLOWUPS `wording-review-master-list`).

#### J3-W1 — `mr --help`: the verb's about line

- Prints: `mr --help`, the verb list
- SPEC: L10154-10155
- Source: new (author)
- Status: approved as is 2026-10-14 (auto)

> Say what to do when a plate, signer, card or root plate is lost, stolen or destroyed, from the cards alone

#### J3-W2 — no card strings

- Prints: `mr lost-or-stolen` refusal, usage, exit 2
- SPEC: L22943-22944
- Source: new (author)
- Status: approved as is 2026-10-14 (auto)

> give the card's strings: `mr lost-or-stolen MR1_CARD … ITEM …`, with every other card of this set as `--card`

#### J3-W3 — not an item

- Prints: `mr lost-or-stolen` refusal, usage, exit 2
- SPEC: L22945-22948
- Source: new (author)
- Status: approved as is 2026-10-14 (auto)

> `<value>` is not an item: name `root`, `@<i>`, `ms1@<i>`, `signer@<i>`, `hot`, `mk1@<i>`, `card` or `journal` (<i> a seat number, as `@2`), or the hot seat's parent by its letter as `@<L>`, `ms1@<L>` or `signer@<L>`

#### J3-W4 — AT35, seat form

- Prints: refusal, usage, exit 2
- SPEC: L22949-22952
- Source: design note AT35
- Status: approved as is 2026-10-14 (auto)

> `--destroyed @<i>`: name what was destroyed: `ms1@<i>` (its seed plate) or `signer@<i>` (a signer holding it); seat @<i> lives on while any plate or signer of it survives

#### J3-W5 — AT35, letter form

- Prints: refusal, usage, exit 2
- SPEC: L22953-22955
- Source: new (author; AT35's letter form)
- Status: approved as is 2026-10-14 (auto)

> `--destroyed @<L>`: name what was destroyed: `ms1@<L>` (its seed plate) or `signer@<L>` (a signer holding it); seed <L> lives on while any plate or signer of it survives

#### J3-W6 — item both plain and destroyed

- Prints: refusal, usage, exit 2
- SPEC: L22956-22957
- Source: new (author)
- Status: approved as is 2026-10-14 (auto)

> `<item>` is named both plain and with `--destroyed`: name it once, plain unless you know it was destroyed

#### J3-W7 — no item

- Prints: refusal, usage, exit 2
- SPEC: L22958-22961
- Source: new (author)
- Status: approved as is 2026-10-14 (auto)

> name what is lost, stolen, compromised or destroyed: one or more of `root`, `@<i>`, `ms1@<i>`, `signer@<i>`, `hot`, `mk1@<i>`, `card`, `journal`, plain, or with `--destroyed` only if you know it was destroyed

#### J3-W8 — bad `--held` value

- Prints: refusal, usage, exit 2
- SPEC: L22962-22963
- Source: new (author)
- Status: approved as is 2026-10-14 (auto)

> `--held <value>`: give the seats whose seeds you hold, as `--held @0,@2`, or `--held none`

#### J3-W9 — AT33

- Prints: refusal, usage, exit 2
- SPEC: L22967-22969
- Source: design note AT33; <seats> spelled "@<i> letter <L>"
- Status: approved as is 2026-10-14 (auto)

> say which seats' seeds you hold now, as a plate or on a signer of yours: `--held @<i>,@<j>` (this card's seats: <seats>), or `--held none`

#### J3-W10 — AT34

- Prints: refusal, usage, exit 2
- SPEC: L22973-22977
- Source: design note AT34, "the line" made "every line … (the first card's, and each successor's …)" as J2's AT87c
- Status: approved as is 2026-10-14 (auto)

> `root` needs `--root-letters`: copy the letters from every line \"root … made letters …\" in the kit notes of this set's cards (the first card's, and each successor's made with `--root -`), or from the journal's setup page, as `--root-letters B,C,D`; without them `mr` cannot tell which seats the root made

#### J3-W11 — seat not on the card

- Prints: refusal, exit 1
- SPEC: L22983-22984
- Source: new (author)
- Status: approved as is 2026-10-14 (auto)

> `<item>`: card <d> has no seat @<i>; its seats are <list>

#### J3-W12 — AT79

- Prints: refusal, exit 1
- SPEC: L22987-22988
- Source: design note AT79
- Status: approved as is 2026-10-14 (auto)

> `hot`: this card has no hot seat; name the signer by the seat whose seed it held, as `signer@<i>`

#### J3-W13 — a seat item at the hot seat

- Prints: refusal, exit 1
- SPEC: L22990-22993
- Source: new (review r5 M-3)
- Status: approved as is 2026-10-14 (auto)

> `<item>`: seat @<h> is the hot seat: name the hot device, any device or backup synced with it, or the hot child's own ms1 plate as `hot`, and its parent seed by its parent's carriers

#### J3-W14 — AT86, no seat

- Prints: refusal, exit 1
- SPEC: L22996-22999
- Source: design note AT86
- Status: approved as is 2026-10-14 (auto)

> `<item>`: letter <L> fills no seat of this card and is not the hot seat's parent; name a seat as `@<i>`, `ms1@<i>` or `signer@<i>`, or the hot device as `hot`

#### J3-W15 — AT86, a cold seat's letter

- Prints: refusal, exit 1
- SPEC: L22999-23000
- Source: design note AT86
- Status: approved as is 2026-10-14 (auto)

> `<item>`: letter <L> is seat @<i>'s: name it as `@<i>`, `ms1@<i>` or `signer@<i>`

#### J3-W16 — AT86, the hot child's letter

- Prints: refusal, exit 1
- SPEC: L23001-23003
- Source: review r5 M-3's fix text
- Status: approved as is 2026-10-14 (auto)

> `<item>`: letter <L> is the hot seat @<h>'s child: name the hot device, or any device or backup synced with it, as `hot`

#### J3-W17 — AT87

- Prints: refusal, exit 1
- SPEC: L23007-23013
- Source: design note AT87, "the line" made "every line …"
- Status: approved as is 2026-10-14 (auto)

> `--root-letters`: letter <L> fills no seat of the cards given (their letters: <list>); copy the letters again from every line \"root … made letters …\" in the kit notes of this set's cards (the first card's, and each successor's made with `--root -`), or from the journal's setup page; if <L> is in them, give every card of this set with `--card`, retired cards included

#### J3-W18 — AT36

- Prints: stdout
- SPEC: L23091-23093
- Source: design note AT36
- Status: approved as is 2026-10-14 (auto)

> this verdict covers only the cards given; this set may have addenda: give every card with `--card`

#### J3-W19 — AT37

- Prints: stdout
- SPEC: L23095-23096
- Source: design note AT37 (and "you hold seats <list>")
- Status: approved as is 2026-10-14 (auto)

> you hold no seat of this card

#### J3-W20 — AT38, lead

- Prints: stdout
- SPEC: L23100-23102
- Source: design note AT38, <shape> for "shape <k>"
- Status: approved as is 2026-10-14 (auto)

> EMERGENCY. Whoever holds <what> can spend <shape> now without anyone else: <letters> together meet its threshold. Sweep <shape> first.

#### J3-W21 — AT38, a further shape open now

- Prints: stdout
- SPEC: L23104-23105
- Source: new (author)
- Status: approved as is 2026-10-14 (auto)

> Whoever holds <what> can also spend <shape> now: <letters> together meet its threshold.

#### J3-W22 — AT38, a later opening

- Prints: stdout
- SPEC: L23107-23107
- Source: design note AT38
- Status: approved as is 2026-10-14 (auto)

> <Shape> opens to them <opening>.

#### J3-W23 — AT39

- Prints: stdout
- SPEC: L23113-23114
- Source: design note AT39
- Status: approved as is 2026-10-14 (auto)

> Not an emergency today. Whoever holds <what> cannot spend any shape alone until <until> (<shape>).

#### J3-W24 — Q3 clause (J3-OPEN Q3, option C)

- Prints: stdout
- SPEC: L10148-10149
- Source: new (author)
- Status: approved as is 2026-10-14 (auto)

> A deposit to <shape> older than <n> blocks is open to them now: sweep it first.

#### J3-W25 — AT43, now

- Prints: stdout
- SPEC: L23129-23129
- Source: design note AT43
- Status: approved as is 2026-10-14 (auto)

> <shape>: still spendable now by <letters> (its <path> path)

#### J3-W26 — AT43, frozen

- Prints: stdout
- SPEC: L23130-23131
- Source: design note AT43
- Status: approved as is 2026-10-14 (auto)

> <shape>: frozen until height <h>, then spendable by <letters> (its <path> path)

#### J3-W27 — AT43, relative

- Prints: stdout
- SPEC: L23132-23133
- Source: new (author)
- Status: approved as is 2026-10-14 (auto)

> <shape>: spendable by <letters> <n> blocks after each deposit (its <path> path)

#### J3-W28 — AT43, never

- Prints: stdout
- SPEC: L23136-23136
- Source: design note AT43
- Status: approved as is 2026-10-14 (auto)

> <shape>: never spendable again: its funds are lost

#### J3-W29 — AT43, sweep

- Prints: stdout
- SPEC: L23140-23140
- Source: design note AT43
- Status: approved as is 2026-10-14 (auto)

> sweep <shape> now by its <path> path

#### J3-W30 — AT43, successor

- Prints: stdout
- SPEC: L23140-23141
- Source: design note AT43
- Status: approved as is 2026-10-14 (auto)

> then make a successor replacing seats <list>

#### J3-W31 — no seat gone

- Prints: stdout
- SPEC: L23145-23146
- Source: new (author)
- Status: approved as is 2026-10-14 (auto)

> no seat is left without a plate or signer: every shape spends as before

#### J3-W32 — AT44

- Prints: stdout
- SPEC: L23147-23148
- Source: design note AT44
- Status: approved as is 2026-10-14 (auto)

> `--destroyed`: if anyone could have reached <what> before it was destroyed, run again without `--destroyed`

#### J3-W33 — destroyed hot device

- Prints: stdout
- SPEC: L23150-23152
- Source: new (author; ITEM table)
- Status: approved as is 2026-10-14 (auto)

> the hot device is gone: set up the hot wallet again on a new device from <P>'s same child

#### J3-W34 — destroyed copy

- Prints: stdout
- SPEC: L23153-23154
- Source: ITEM table (also `mk1@<i>`)
- Status: approved as is 2026-10-14 (auto)

> `card`: make a copy from another kit

#### J3-W35 — destroyed journal

- Prints: stdout
- SPEC: L23154-23155
- Source: ITEM table
- Status: approved as is 2026-10-14 (auto)

> `journal`: rewrite it from your kit notes and cards

#### J3-W36 — AT40

- Prints: stdout
- SPEC: L23158-23159
- Source: design note AT40, <L> as <P> (review r4 N-3)
- Status: approved as is 2026-10-14 (auto)

> your hot wallet's seed is a child of <P>: sweep it first; it needs no other key

#### J3-W37 — sweep order

- Prints: stdout
- SPEC: L23161-23162
- Source: new (author)
- Status: approved as is 2026-10-14 (auto)

> sweep order: <list>

#### J3-W38 — AT41

- Prints: stdout
- SPEC: L23166-23169
- Source: design note AT41
- Status: approved as is 2026-10-14 (auto)

> Treat as stolen (recommended): take no address from shapes <ids>, label every copy of every card of this set (below), sweep in the order above, then make a successor replacing seats <list>

#### J3-W39 — AT42, lead

- Prints: stdout
- SPEC: L23171-23172
- Source: design note AT42, "it" made <what>, one line per item
- Status: approved as is 2026-10-14 (auto)

> If you are certain no one has <what>: 

#### J3-W40 — AT42, signer form

- Prints: stdout
- SPEC: L23174-23178
- Source: design note AT42, pointer per O30 = B
- Status: approved as is 2026-10-14 (auto)

> restore a new signer from <L>'s ms1 plate, or, if a root made <L> (your kit notes' line \"root <n> made letters …\" lists <L>), from the root plate on the offline computer: see `mr procedure restoring-from-the-root-plate`

#### J3-W41 — AT42, root form

- Prints: stdout
- SPEC: L23179-23181
- Source: design note AT42
- Status: approved as is 2026-10-14 (auto)

> keep the root plate as lost only if you saw it destroyed: then run again with `--destroyed root`, and act now

#### J3-W42 — privacy form

- Prints: stdout
- SPEC: L23185-23188
- Source: new (author)
- Status: approved as is 2026-10-14 (auto)

> This is privacy only: whoever holds <what> sees <exposed>; no key that spends is exposed. Optionally make a successor with new rounds for seats <seats>: see `mr procedure a-card-copy-or-an-mk1-plate-copy-is-lost-or-stolen`

#### J3-W43 — AT45

- Prints: stdout
- SPEC: L23198-23199
- Source: design note AT45
- Status: approved as is 2026-10-14 (auto)

> COMPROMISED SEAT @<i> (letter <L>) <date>: take no address from shapes <ids>

#### J3-W44 — AT46

- Prints: stdout
- SPEC: L23204-23206
- Source: design note AT46
- Status: approved as is 2026-10-14 (auto)

> journal: DATE: <what> reported missing or taken; treated as stolen (or: not treated as stolen, because REASON); seats <list> compromised; shapes <ids> stopped

#### J3-W45 — AT46, gone seats

- Prints: stdout
- SPEC: L23210-23211
- Source: new (author)
- Status: approved as is 2026-10-14 (auto)

> ; seats <list> left with no plate or signer

#### J3-W46 — AT47, H-K line

- Prints: stdout
- SPEC: L23306-23310
- Source: design note AT47
- Status: approved as is 2026-10-14 (auto)

> `--retire-child <P>/<len>/I` below names one other child of <P>, I its index: give it once for each other child your kit notes list on the stolen device's line and on the line of each device or backup synced with it, and leave it out when they list none

#### J3-W47 — AT47, the room successor's <file> clause

- Prints: stdout
- SPEC: L23323-23326
- Source: review r8 I-2 (4)
- Status: approved as is 2026-10-14 (auto)

> , <file> holding every shape of this set's chain (the predecessor's and each addendum's, in card seats); a room successor takes every shape from <file>, and one left out is dropped

#### J3-W48 — AT47, consent clause

- Prints: stdout
- SPEC: L23327-23331
- Source: J2-OPEN-R3 Q1 option D, for AT47
- Status: approved as is 2026-10-14 (auto)

>  (… also takes every consent flag, such as `--hot-cold-seed`, that a card of this set was made with, as its kit notes list them; the successor checks its shapes at its own tip, so it may still refuse, naming a flag and why, before anything is made: add the flag if you accept it, and run the command again)

#### J3-W49 — AT47, root line

- Prints: stdout
- SPEC: L23356-23362
- Source: design note AT47 (r8 N-2 place; pointer per O30 = B)
- Status: approved as is 2026-10-14 (auto)

> Or, to give seats <list> a new root's children instead of ordinary seeds (one new root plate; see `mr procedure the-root-plate-is-stolen`): make the new root with letters <letters>, and run the same command with `--root - --root-first-card --seat-map <map>` added after `--root-letters <rl>` (and after `--room 16` when the command has it), KEY and WORD1 of seats <list> then from the new root's children

#### J3-W50 — AT47, line 10

- Prints: stdout
- SPEC: L23333-23338
- Source: new (author)
- Status: approved as is 2026-10-14 (auto)

> if a root made any seed of this set, add `--root-letters` with the letters from every line \"root … made letters …\" in the kit notes of this set's cards (the first card's, and each successor's made with `--root -`) after `--no-other-addenda` or the last `--card`: `create` then prints the root's move check, which runs before the card is engraved

#### J3-W51 — AT47, check 3

- Prints: stdout
- SPEC: L23379-23381
- Source: new (J1 open-question fold)
- Status: approved as is 2026-10-14 (auto)

> this chain fails a chain-wide check (above): no successor can absorb it; start a new seed set, giving every card of this set as `--sibling`: see `mr procedure a-new-set-when-letters-run-out`

#### J3-W52 — AT48, lead (J3-OPEN Q2, option C)

- Prints: stdout
- SPEC: L23388-23389
- Source: design note AT48's lead replaced (review r1 N1)
- Status: approved as is 2026-10-14 (auto)

> you cannot sweep <shape> now with the seeds you hold.

#### J3-W53 — AT48, opening

- Prints: stdout
- SPEC: L23390-23393
- Source: design note AT48, with --seeds and <chain cards>
- Status: approved as is 2026-10-14 (auto)

>  Its <path> path opens to you <opening>; then sweep it with `mr member <c's strings> --network <net> --shape <k> --epoch E --slot S --for-spend --height H --time T --seeds THEIR_SEEDS --keys KIT_PLATES KIT_SEAT_CHECKS <chain cards>`.

#### J3-W54 — AT48, shortfall

- Prints: stdout
- SPEC: L23399-23400
- Source: design note AT48, reworded
- Status: approved as is 2026-10-14 (auto)

>  With <letters> as well (from their holders or the estate), you can sweep it now by its <path> path.

#### J3-W55 — AT48, no path

- Prints: stdout
- SPEC: L23405-23406
- Source: new (author)
- Status: approved as is 2026-10-14 (auto)

>  No path of it opens to the seeds you hold: tell the holders of its seats.

#### J3-W56 — AT48, gloss

- Prints: stdout
- SPEC: L23408-23414
- Source: new (author)
- Status: approved as is 2026-10-14 (auto)

> E and S: the epoch and slot of a member that holds funds (`mr export` with every card of this set finds them); THEIR_SEEDS your seeds, each its words or its ms1 plate in one quoted value; KIT_PLATES this kit's mk1 plates (one quoted value each) and KIT_SEAT_CHECKS the `--seat-check` arguments this kit's notes give, each with its flag; H and T the tip's `blocks` and `mediantime` from your node's `bitcoin-cli getblockchaininfo` when you run it

#### J3-W57 — AT49

- Prints: stdout
- SPEC: L23214-23217
- Source: design note AT49
- Status: approved as is 2026-10-14 (auto)

> Everything stored with a stolen item is suspect: name too, plain, every plate or signer that was at the same place. Never load a replacement seed on a signer that was there: set it aside, powered off, for inspection

#### J3-W58 — AT50, not named

- Prints: stdout
- SPEC: L23221-23222
- Source: design note AT50
- Status: approved as is 2026-10-14 (auto)

> seat @<i> (letter <L>): assumed safe, since you did not name it

#### J3-W59 — AT50, held, no plate left

- Prints: stdout
- SPEC: L23226-23227
- Source: design note AT50 with review r1 M5
- Status: approved as is 2026-10-14 (auto)

> <L> now exists only on your signer, unless you hold its own ms1 plate: if you do not, engrave a plate now

#### J3-W60 — AT50, not held, no plate left

- Prints: stdout
- SPEC: L23228-23230
- Source: new (author)
- Status: approved as is 2026-10-14 (auto)

> <L> now exists only on its holder's signer: tell them to engrave a plate now

#### J3-W61 — AT50, root plate gone, holder's plate left

- Prints: stdout
- SPEC: L23232-23233
- Source: design note AT50
- Status: approved as is 2026-10-14 (auto)

> <L> now exists only on its holder's signer and plate: tell them

#### J3-W62 — AT50, signer gone

- Prints: stdout
- SPEC: L23234-23235
- Source: new (author)
- Status: approved as is 2026-10-14 (auto)

> <L>'s signer is gone: restore a new signer from <source>

#### J3-W63 — AT51

- Prints: stdout
- SPEC: L23240-23244
- Source: design note AT51
- Status: approved as is 2026-10-14 (auto)

> Was anything else stored with <what>? Name it too: plain if it is missing or may have been taken, with `--destroyed` if you know it was destroyed: `root`, `@<i>`, `ms1@<i>`, `signer@<i>`, `hot`, `mk1@<i>`, `card`, `journal`. Anything you do not name is assumed safe

#### J3-W64 — AT52

- Prints: kit notes, each co-signer's kit
- SPEC: L23657-23659
- Source: design note AT52
- Status: approved as is 2026-10-14 (auto)

> If any plate or signer of yours is lost or stolen, tell <creator> the same day, even if you rarely sign. If you cannot reach <creator>, tell <heir>

#### J3-W65 — AT72

- Prints: kit notes, the creator's kit
- SPEC: L23639-23641
- Source: design note AT72
- Status: approved as is 2026-10-14 (auto)

> Yearly: run `mr export` with every card of this set, retired ones included, run its scans, and move any late deposit to the live card

#### J3-W66 — AT73

- Prints: kit notes, every kit
- SPEC: L23664-23665
- Source: design note AT73
- Status: approved as is 2026-10-14 (auto)

> <creator>'s journal is kept with <creator>'s kit notes and a card copy. If something is lost or stolen, read its first page

#### J3-W67 — AT57

- Prints: manual, four entries
- SPEC: L23670-23674
- Source: design note AT57 with r8 I-3 (4)
- Status: approved as is 2026-10-14 (auto)

> Run `mr lost-or-stolen` with every card in your kit (one as the card, each other with `--card`); it tells you whether this is an emergency. Name the item plain if it is lost, stolen or compromised (it is then treated as stolen), and with `--destroyed` only if you know it was destroyed

#### J3-W68 — AT66

- Prints: `mr procedure a-forgotten-passphrase`, opening; manual root-mode chapter
- SPEC: L20096-20100
- Source: design note AT66 with r8 I-3 (4)
- Status: approved as is 2026-10-14 (auto)

> The root's passphrase covers every seed this root makes, together. Forget it and the root plate backs none of them; your signers still spend. If it is forgotten, run `mr lost-or-stolen` with every card in your kit (one as the card, each other with `--card`) and `--destroyed root`: a root without its passphrase backs nothing, like a burned one

#### J3-W69 — "A forgotten passphrase", the root paragraph's routes

- Prints: `mr procedure a-forgotten-passphrase`
- SPEC: L20105-20114
- Source: design note §4.4 (changed: replaces "New seeds and a new seed set are a later version of `mr`'s …")
- Status: approved as is 2026-10-14 (auto)

> make a new backup now, before a signer fails, by one of two routes, (a) where a signer shows its seed's words, else (b): (a) engrave an ordinary ms1 plate of each root-made seed from its signer (`ms encode --phrase -`), and keep the root plate while any card of this set uses a seed it made; (b) make a successor replacing each root-made seat (`mr procedure replacing-a-seat`) and sweep, while the signers still work. Keep the old root plate apart afterwards, on the journal's "Retired material" page: the yearly scan with every card of this set still finds a late deposit to a seed it made. Write the route in the journal.

#### J3-W70 — "A forgotten passphrase", the seed paragraph

- Prints: `mr procedure a-forgotten-passphrase`
- SPEC: L20120-20121
- Source: changed (replaces "a move to a new seed set is a later version of `mr`'s")
- Status: approved as is 2026-10-14 (auto)

> on a card made with `--root`, a successor replacing this seat: `mr procedure replacing-a-seat`

#### J3-W71 — "Restoring from the root plate", When line

- Prints: `mr procedure restoring-from-the-root-plate`
- SPEC: L19862-19863
- Source: changed (replaces "a later version of `mr`")
- Status: approved as is 2026-10-14 (auto)

> a stolen signer is not this route: `mr procedure a-seed-plate-or-signer-is-stolen`

#### J3-W72 — "Replacing a seat", the clause J3 restores

- Prints: `mr procedure replacing-a-seat`, first paragraph
- SPEC: L22771-22774
- Source: design note AT78 (J2-OPEN Q7 A)
- Status: approved as is 2026-10-14 (auto)

> (choose word 1 from a free letter's words; `mr lost-or-stolen` prints a fresh letter for each seat it tells you to replace, and `mr create` lists the free letters when it refuses a used one)

#### J3-W73 — destination rule (b)

- Prints: `member --compromised --for-spend`
- SPEC: L23701-23704
- Source: changed (§7a per shape)
- Status: approved as is 2026-10-14 (auto)

>   (b) a member of this card's successor (`mr lost-or-stolen` with `hot` prints its command), once it is in every kit, in a shape that replaces a swept one or a shape it carries over, where such a path is open (take it with `mr address` on the successor)

#### J3-W74 — destination rule (c)

- Prints: `member --compromised --for-spend`
- SPEC: L23704-23708
- Source: changed (O26, AT60)
- Status: approved as is 2026-10-14 (auto)

>   (c) when neither is ready before the thief can act, a plain cold single-sig wallet of yours outside every card, on a fresh seed made from nothing you hold, as a waypoint: move it into (b) as soon as (b) is in every kit

#### J3-W75 — page "Something is lost or stolen: first steps" (whole body)

- Prints: `mr procedure`, `mr --help`, the manual
- SPEC: L23435-23459 (the body, verbatim there; too long to repeat here)
- Source: design note §4.2 and its AT rows, written as pages by the J3 author
- Status: approved as is 2026-10-14 (auto)

#### J3-W76 — page "A seed plate or signer is stolen" (whole body)

- Prints: `mr procedure`, `mr --help`, the manual
- SPEC: L23467-23526 (the body, verbatim there; too long to repeat here)
- Source: design note §4.2 and its AT rows, written as pages by the J3 author
- Status: approved as is 2026-10-14 (auto)

#### J3-W77 — page "The root plate is stolen" (whole body)

- Prints: `mr procedure`, `mr --help`, the manual
- SPEC: L23529-23561 (the body, verbatim there; too long to repeat here)
- Source: design note §4.2 and its AT rows, written as pages by the J3 author
- Status: approved as is 2026-10-14 (auto)

#### J3-W78 — page "A card copy or an mk1 plate copy is lost or stolen" (whole body)

- Prints: `mr procedure`, `mr --help`, the manual
- SPEC: L23564-23575 (the body, verbatim there; too long to repeat here)
- Source: design note §4.2 and its AT rows, written as pages by the J3 author
- Status: approved as is 2026-10-14 (auto)

#### J3-W79 — page "A lost item, kept as lost" (whole body)

- Prints: `mr procedure`, `mr --help`, the manual
- SPEC: L23578-23604 (the body, verbatim there; too long to repeat here)
- Source: design note §4.2 and its AT rows, written as pages by the J3 author
- Status: approved as is 2026-10-14 (auto)

#### J3-W80 — page "An heir finds a chain in the kit" (whole body)

- Prints: `mr procedure`, `mr --help`, the manual
- SPEC: L23607-23618 (the body, verbatim there; too long to repeat here)
- Source: design note §4.2 and its AT rows, written as pages by the J3 author
- Status: approved as is 2026-10-14 (auto)

#### J3-W81 — page "The journal: first pages" (whole body)

- Prints: `mr procedure`, `mr --help`, the manual
- SPEC: L23621-23645 (the body, verbatim there; too long to repeat here)
- Source: design note §4.2 and its AT rows, written as pages by the J3 author
- Status: approved as is 2026-10-14 (auto)

#### J3-W82 — §7a "Hot device lost or stolen", per shape (whole bullet)

- Prints: the manual's recipe (no `mr` output but J3-W the destination rule's lines above)
- SPEC: from L31613 (the bullet, verbatim there)
- Source: design note §4.3 (O14), rewritten in place by the J3 author
- Status: approved as is 2026-10-14 (auto)

**J3-OPEN consensus fold (J3-W83 to J3-W101).** Appended by the fold of `design/agent-reports/fold-j3-consensus-text.md`, items 1 to 8 (J3-OPEN Q1 to Q6 and the `--held` merge, decided 2026-10-14 by Opus+Fable consensus; the fold report is `design/agent-reports/fold-j3-consensus-fold.md`). Each wording was checked by script against `design/SPEC_refugium_mr1.md` at the fold (whitespace collapsed); "SPEC" gives its line range there. A "changed" entry supersedes the entry it names, which stays above as first written; a "removed" entry names a wording no longer printed.

#### J3-W83 — `--held` value refusal, with `--held`'s reading (J3-OPEN Q5, option B)

- Prints: refusal, usage, exit 2
- SPEC: L22986-22988
- Source: changed: J3-W8 gains the tail from "; `--held` reads"; <value> is the first bad value, one beginning `mr1` (either case) printed as "mr1…" (consensus item 5)
- Status: approved as is 2026-10-14 (auto)

> `--held <value>`: give the seats whose seeds you hold, as `--held @0,@2`, or `--held none`; `--held` reads every value up to the next flag, so give the card's strings and the items before it

#### J3-W84 — `--held none` with another value (J3-OPEN Q5, option B)

- Prints: refusal, usage, exit 2
- SPEC: L22991-22992
- Source: new (consensus item 5)
- Status: approved as is 2026-10-14 (auto)

> `--held none` names no seat: give it alone, or only the seats you hold

#### J3-W85 — an addendum given without its base card (J3-OPEN Q6, option B)

- Prints: refusal, exit 1
- SPEC: L23038-23043
- Source: new (consensus item 7, with BEYOND B3)
- Status: approved as is 2026-10-14 (auto)

> `<item>`: card <d> is an addendum of set <parent set id>, and its base card is not given: the base card holds this chain's hot seat, if it has one, and every shape of the seats it shares with this card, so `mr` cannot judge `<item>` from this card alone: give the base card and every other card of this set with `--card`, and run again

#### J3-W86 — AT33, the hot seat in <seats> (J3-OPEN Q1)

- Prints: refusal, usage, exit 2 (inside J3-W9's <seats>)
- SPEC: L23020-23020
- Source: changed: J3-W9's hot-seat entry "@<h> hot" (consensus item 1)
- Status: approved as is 2026-10-14 (auto)

> @<h> hot (its device, its own ms1 plate, or its parent seed)

#### J3-W87 — AT38, lead (J3-OPEN Q3, option D)

- Prints: stdout
- SPEC: L23178-23180
- Source: changed: J3-W20, <shape> after "can spend" becomes <spend> (consensus item 3)
- Status: approved as is 2026-10-14 (auto)

> EMERGENCY. Whoever holds <what> can spend <spend> now without anyone else: <letters> together meet its threshold. Sweep <shape> first.

#### J3-W88 — AT38, a further shape (J3-OPEN Q3, option D)

- Prints: stdout
- SPEC: L23183-23184
- Source: changed: J3-W21, <shape> becomes <spend> (consensus item 3)
- Status: approved as is 2026-10-14 (auto)

> Whoever holds <what> can also spend <spend> now: <letters> together meet its threshold.

#### J3-W89 — AT38, <spend> for an opening now to old deposits (J3-OPEN Q3, option D)

- Prints: stdout (inside J3-W87 and J3-W88)
- SPEC: L23190-23191
- Source: new (consensus item 3); a time lock: "older than <d> days"
- Status: approved as is 2026-10-14 (auto)

> every deposit to <shape> older than <n> blocks

#### J3-W90 — counted as gone (J3-OPEN Q4, option D)

- Prints: stdout, after AT43
- SPEC: L23223-23226
- Source: new (consensus item 4)
- Status: approved as is 2026-10-14 (auto)

> seat @<i> (letter <L>): counted as gone: <why>; whoever still holds <L>, on a signer or its own ms1 plate, runs this again <rerun>, and <L> is not gone

#### J3-W91 — counted as gone, <why> for a root-made seed (J3-OPEN Q4, option D)

- Prints: stdout (inside J3-W90)
- SPEC: L23226-23229
- Source: new (consensus item 4, the c5 word fix)
- Status: approved as is 2026-10-14 (auto)

> its root plate and a signer holding it are destroyed, and `mr` cannot see whether a kit holds its own ms1 plate (the creator's kit holds none; a kit other than the creator's whose role lists <L> does)

#### J3-W92 — counted as gone, <why> for any other seed (J3-OPEN Q4, option D)

- Prints: stdout (inside J3-W90)
- SPEC: L23230-23231
- Source: new (consensus item 4)
- Status: approved as is 2026-10-14 (auto)

> its ms1 plate and a signer holding it are destroyed

#### J3-W93 — counted as gone, <rerun> after `--held none` (J3-OPEN Q4, BEYOND B1)

- Prints: stdout (inside J3-W90)
- SPEC: L23231-23231
- Source: new (consensus item 4)
- Status: approved as is 2026-10-14 (auto)

> with `--held @<i>` in place of `--held none`

#### J3-W94 — counted as gone, <rerun> otherwise (J3-OPEN Q4, BEYOND B1)

- Prints: stdout (inside J3-W90)
- SPEC: L23232-23232
- Source: new (consensus item 4)
- Status: approved as is 2026-10-14 (auto)

> adding `--held @<i>`

#### J3-W95 — AT48, first form: an opening now to old deposits (J3-OPEN Q2, option C′; Q3, option D)

- Prints: stdout
- SPEC: L23487-23492
- Source: new (consensus item 2); a time lock: "older than <d> days" and "once it is <d> days old"
- Status: approved as is 2026-10-14 (auto)

> you can sweep every deposit to <shape> older than <n> blocks now with the seeds you hold, by its <path> path, and each younger deposit once it is <n> blocks old: sweep with `mr member <c's strings> --network <net> --shape <k> --epoch E --slot S --for-spend --height H --time T --seeds THEIR_SEEDS --keys KIT_PLATES KIT_SEAT_CHECKS <chain cards>`.

#### J3-W96 — AT48, shortfall (J3-OPEN Q2, option C′)

- Prints: stdout
- SPEC: L23503-23504
- Source: changed: J3-W54, "sweep it now" becomes "sweep all of it now" on the first form; the second form keeps "sweep it now" (consensus item 2)
- Status: approved as is 2026-10-14 (auto)

>  With <letters> as well (from their holders or the estate), you can sweep all of it now by its <path> path.

#### J3-W97 — AT48, gloss (J3-OPEN Q2, option C′)

- Prints: stdout
- SPEC: L23519-23530
- Source: changed: J3-W56, THEIR_SEEDS's hot-seat clause and KIT_PLATES's text, with "leave `--keys` out" (consensus item 2)
- Status: approved as is 2026-10-14 (auto)

> E and S: the epoch and slot of a member that holds funds (`mr export` with every card of this set finds them); THEIR_SEEDS your seeds, each its words or its ms1 plate in one quoted value (for the hot seat: its parent's, or the hot child's own ms1 plate); KIT_PLATES an mk1 plate (one quoted value each) for every seat whose seed is not in THEIR_SEEDS: your kit holds one for each seat whose seed your role does not list, and for a seat whose seed you no longer hold, any kit whose role does not list its letter holds one; leave `--keys` out when THEIR_SEEDS fill every seat; KIT_SEAT_CHECKS the `--seat-check` arguments this kit's notes give, each with its flag; H and T the tip's `blocks` and `mediantime` from your node's `bitcoin-cli getblockchaininfo` when you run it

#### J3-W98 — AT50, not held, no plate left, a root-made seed (J3-OPEN Q4, option D)

- Prints: stdout
- SPEC: L23321-23324
- Source: new (consensus item 4, the c5 word fix); J3-W60 stays for any other seed
- Status: approved as is 2026-10-14 (auto)

> <L> now exists only on its holder's signer, unless their kit holds its own ms1 plate (the creator's kit holds none; a kit other than the creator's whose role lists <L> does): tell them to engrave a plate now if not

#### J3-W99 — AT50, signer gone, <source> for a root-made seed (J3-OPEN Q4, option D)

- Prints: stdout (inside J3-W62)
- SPEC: L23329-23332
- Source: changed: J3-W62's <source> gains ", or its own ms1 plate …" unless that plate is given with `--destroyed` (consensus item 4, BEYOND B4)
- Status: approved as is 2026-10-14 (auto)

> the root plate on the offline computer (see `mr procedure restoring-from-the-root-plate`), or its own ms1 plate where a kit other than the creator's holds one

#### J3-W100 — removed: J3-W24, Q3 clause (J3-OPEN Q3, option C)

- Prints: no longer printed
- SPEC: none (deleted)
- Source: option D deletes the *Old deposits* bullet; AT38's <spend> (J3-W89) takes its place (consensus item 3)
- Status: approved as is 2026-10-14 (auto)

#### J3-W101 — removed: J3-W61, AT50, root plate gone, holder's plate left

- Prints: no longer printed
- SPEC: none (deleted)
- Source: option D deletes the form; J3-W98 covers the root-made seed (consensus item 4)
- Status: approved as is 2026-10-14 (auto)

#### J3-W102 — AT43, a gone hot seat (review r1 I-1)

- Prints: stdout
- SPEC: L23260-23264
- Source: new (review r1 I-1); replaces "A gone hot seat prints no line of its own"
- Status: approved as is 2026-10-14 (auto)

> seat @<h> (hot): counted as gone: its parent <P>'s plates and a signer holding it, and the hot device, are destroyed; whoever still holds the hot child's own ms1 plate runs this again <rerun>, and the hot seat is not gone

#### J3-W103 — counted as gone, <why>'s `--root-letters` clause (review r1 I-6)

- Prints: stdout (inside J3-W90, after <why>, when the run was given no `--root-letters`)
- SPEC: L23255-23257
- Source: new (review r1 I-6 (b))
- Status: approved as is 2026-10-14 (auto)

> ; if a root made <L>, its root plate still carries it: run this again adding `--root-letters` with the letters from every line \"root … made letters …\" in the kit notes of this set's cards

#### J3-W104 — destroyed hot device, `@<h>` in <R> (review r1 I-2)

- Prints: stdout
- SPEC: L23275-23276
- Source: new (review r1 I-2); J3-W33 now prints only when `@<h>` is not in <R>
- Status: approved as is 2026-10-14 (auto)

> the hot device is gone: the successor's new hot child replaces it (below)

#### J3-W105 — AT42, `hot` form when the run also compromises the parent (review r1 I-2)

- Prints: stdout (after J3-W39)
- SPEC: L23311-23312
- Source: new (review r1 I-2); the same-child form now prints only when `@<h>` is in <R> because of `hot` alone (J3-OPEN-R1 Q1 is open for the parent-gone case)
- Status: approved as is 2026-10-14 (auto)

> set up the hot wallet on a new device from the successor's new hot child (below), never <P>'s same child

#### J3-W106 — AT41, an empty <list> (review r1 I-3)

- Prints: stdout
- SPEC: L23297-23299
- Source: new (review r1 I-3); J3-W38 when <list> is not empty
- Status: approved as is 2026-10-14 (auto)

> Treat as stolen (recommended): take no address from shapes <ids> and sweep in the order above; no seat of the live chain uses <what>, so no successor is needed

#### J3-W107 — AT46, an empty <list> (review r1 I-3)

- Prints: stdout
- SPEC: L23338-23342
- Source: changed: J3-W44 with the clause " seats <list> compromised;" left out when <list> is empty (review r1 I-3); composed from J3-W44 as the SPEC says, so not verbatim there
- Status: approved as is 2026-10-14 (auto)

> journal: DATE: <what> reported missing or taken; treated as stolen (or: not treated as stolen, because REASON); shapes <ids> stopped

#### J3-W108 — AT47, an addendum given without its base card (review r1 I-4)

- Prints: stdout (after "next:")
- SPEC: L23526-23529
- Source: new (review r1 I-4)
- Status: approved as is 2026-10-14 (auto)

> card <d> is an addendum of set <parent set id>: a successor replaces its base card's seats too: give the base card and every other card of this set with `--card`, and run again for the successor's command

#### J3-W109 — a deposit at an older epoch (review r1 I-5)

- Prints: stdout (once, after the first AT43 or AT48 line a member below e_s could change)
- SPEC: L23133-23134
- Source: new (review r1 I-5)
- Status: approved as is 2026-10-14 (auto)

> a deposit still at an older epoch may open sooner: `mr member … --for-spend` on its member gives its paths

#### J3-W110 — page "Something is lost or stolen: first steps", the `--root-letters` sentence (review r1 I-6)

- Prints: `mr procedure`, `mr --help`, the manual
- SPEC: L23616-23620
- Source: changed: J3-W75's sentence "With `root`, add `--root-letters` …" (review r1 I-6 (a))
- Status: approved as is 2026-10-14 (auto)

> On a set made with a root (its kit notes have a line \"root … made letters …\"), always add `--root-letters` with the letters from every such line in the kit notes of this set's cards (the first card's, and each successor's made with `--root -`), or from the journal's setup page.

#### J3-W111 — AT42, `hot`: its two forms by the parent seed (J3-OPEN-R1 Q1)

- Prints: stdout (after J3-W39)
- SPEC: L23316-23322
- Source: changed: when J3-W105 and the same-child form print. The same-child form prints when <P>'s seed has a carrier left and is not compromised; J3-W105 otherwise, so also when the parent's seed has no carrier left (J3-OPEN-R1 Q1, option A). Both texts unchanged.
- Status: approved as is 2026-10-14 (auto)

> set up the hot wallet again on a new device from <P>'s same child

> set up the hot wallet on a new device from the successor's new hot child (below), never <P>'s same child

#### J3-W112 — a deposit at an older epoch: its place (J3-OPEN-R1 Q4)

- Prints: stdout (once, right after the first AT43 or AT48 line a member below e_s could change, so before AT48's "E and S" line)
- SPEC: L23136-23142
- Source: changed: J3-W109's place, decided (J3-OPEN-R1 Q4, option A); text unchanged
- Status: approved as is 2026-10-14 (auto)

> a deposit still at an older epoch may open sooner: `mr member … --for-spend` on its member gives its paths

**J3 review r2 fold (J3-W113 to J3-W119).** Appended by the fold of `design/agent-reports/fold-j3-spec-r2.md` (I-1 to I-4, N-2, N-3; the fold report is `design/agent-reports/fold-j3-r2-fold.md`). "SPEC" gives each wording's line range at the fold; a "changed" entry supersedes the entry it names, which stays above as first written.

#### J3-W113 — a retired positional card: a seat item or `--held` seat bound to the old seed (review r2 I-1)

- Prints: stderr, prefixed "warning: " (after the chain's warnings, before step 7; one per seat ITEM or `--held` seat whose letter on the live chain differs)
- SPEC: L22978-22992
- Source: new (review r2 I-1 (c))
- Status: approved as is 2026-10-14 (auto)

> warning: card <d> is retired: `<item>` names its seat @<i>'s seed, <L>; the live chain's seat @<i> is now <L′>: if what you name is <L′>'s, run this again with the live card <d′> as the card and this one with `--card`

#### J3-W114 — page "Something is lost or stolen: first steps": which card is MR1_CARD (review r2 I-1)

- Prints: `mr procedure`, `mr --help`, the manual
- SPEC: L23638-23642
- Source: changed: J3-W75's parenthesis "(one as MR1_CARD, its strings bare, each other with `--card OTHER_CARD`, its strings in one quoted value)" (review r2 I-1 (a))
- Status: approved as is 2026-10-14 (auto)

> (the live card as MR1_CARD, its strings bare: the card no other card in your kit replaces, which `mr export` with every card names live; for a seat that only an addendum has, that addendum; each other card with `--card OTHER_CARD`, its strings in one quoted value)

#### J3-W115 — AT57, AT66 (both copies) and the journal's page 1: "the live card as the card" (review r2 I-1)

- Prints: the manual (AT57, AT66); `mr procedure a-forgotten-passphrase` (AT66); `mr procedure the-journal-first-pages` (page 1)
- SPEC: AT57 L23875-23877; AT66 L20129-20133 (§5c) and L23888-23892 (§5f); journal page 1 L23828-23829
- Source: changed: J3-W67, J3-W68 and J3-W81's "(one as the card, each other with `--card`)" (review r2 I-1 (b))
- Status: approved as is 2026-10-14 (auto)

> (the live card as the card, each other with `--card`)

#### J3-W116 — §7a, the recipe's `mr lost-or-stolen` sentence (review r2 I-1)

- Prints: the manual's recipe
- SPEC: L31945-31947
- Source: changed: J3-W82's "(§5f; with every other card of the set as `--card`, `--held` and the tip)" (review r2 I-1 (b))
- Status: approved as is 2026-10-14 (auto)

> Run `mr lost-or-stolen MR1_CARD hot` (§5f; MR1_CARD the live card, with every other card of the set as `--card`, `--held` and the tip)

#### J3-W117 — a deposit at another epoch (review r2 I-2, I-3)

- Prints: stdout (once, right after the first AT43 or AT48 line a valid member (e, s), e ≠ e_s, could change; before AT48's "E and S" line when that has not printed yet, and "E and S" follows it when it is the first line to print the `mr member` command)
- SPEC: L23154-23165
- Source: changed: J3-W109's text and J3-W112's trigger (review r2 I-2: the full `mr member` command, as AT48 prints it; review r2 I-3: another epoch, sooner or later; review r2 N-2: the place's parenthesis)
- Status: approved as is 2026-10-14 (auto)

> a deposit at another epoch may open sooner or later: run `mr member <c's strings> --network <net> --shape <k> --epoch E --slot S --for-spend --height H --time T --seeds THEIR_SEEDS --keys KIT_PLATES KIT_SEAT_CHECKS <chain cards>` on its member for its paths

#### J3-W118 — AT46, an empty <ids> (review r2 I-4)

- Prints: stdout
- SPEC: L23370-23377
- Source: changed: J3-W107 with the clause "; shapes <ids> stopped" also left out when <ids> is empty (review r2 I-4); composed from J3-W44 as the SPEC says, so not verbatim there
- Status: approved as is 2026-10-14 (auto)

> journal: DATE: <what> reported missing or taken; treated as stolen (or: not treated as stolen, because REASON)

#### J3-W119 — page "A seed plate or signer is stolen": the successor's hot child (review r2 N-3)

- Prints: `mr procedure`, `mr --help`, the manual
- SPEC: L23727
- Source: changed: J3-W76's "(`create` prints it as hot child LEN/I of seed X)", synced to J1's line "seat @<h> (hot): child <len>/<k> of <P'> (letter <X'>) …" (review r2 N-3)
- Status: approved as is 2026-10-14 (auto)

> (`create` prints it as child LEN/I of P (letter X))

**J3 review r3 fold (J3-W120 to J3-W125).** Appended by the fold of `design/agent-reports/fold-j3-spec-r3.md` (I-1 to I-4, N-1; the fold report is `design/agent-reports/fold-j3-r3-fold.md`). "SPEC" gives each wording's line range at the fold; a "changed" entry supersedes the entry it names, which stays above as first written.

#### J3-W120 — a retired positional card: `hot` bound to the old hot child (review r3 I-1)

- Prints: stderr, prefixed "warning: " (after the chain's warnings, before step 7, in `hot`'s place in step 7's order; when the live chain has a hot seat whose child differs from the positional card's)
- SPEC: L23007-23018
- Source: new (review r3 I-1)
- Status: approved as is 2026-10-14 (auto)

> warning: card <d> is retired: `hot` names its hot child <P>/<len>/<j> (letter <X>); the live chain's hot child is now <P′>/<len′>/<j′> (letter <X′>): if the device held <X′>, run this again with the live card <d′> as the card and this one with `--card`

#### J3-W121 — AT48, first form: `--for-spend --compromised` (review r3 I-4)

- Prints: stdout
- SPEC: L23599-23606
- Source: changed: J3-W95, `--for-spend --compromised` in place of `--for-spend` (review r3 I-4 (a))
- Status: approved as is 2026-10-14 (auto)

> you can sweep every deposit to <shape> older than <n> blocks now with the seeds you hold, by its <path> path, and each younger deposit once it is <n> blocks old: sweep with `mr member <c's strings> --network <net> --shape <k> --epoch E --slot S --for-spend --compromised --height H --time T --seeds THEIR_SEEDS --keys KIT_PLATES KIT_SEAT_CHECKS <chain cards>`.

#### J3-W122 — AT48, opening: `--for-spend --compromised` (review r3 I-4)

- Prints: stdout
- SPEC: L23607-23612
- Source: changed: J3-W53, `--for-spend --compromised` in place of `--for-spend` (review r3 I-4 (a))
- Status: approved as is 2026-10-14 (auto)

>  Its <path> path opens to you <opening>; then sweep it with `mr member <c's strings> --network <net> --shape <k> --epoch E --slot S --for-spend --compromised --height H --time T --seeds THEIR_SEEDS --keys KIT_PLATES KIT_SEAT_CHECKS <chain cards>`.

#### J3-W123 — a deposit at another epoch, after an AT48 line (review r3 I-4)

- Prints: stdout (as J3-W117; this form when the line it follows is an AT48 line; after an AT43 line J3-W117's form, J3-OPEN-R3 Q1)
- SPEC: L23180-23191
- Source: changed: J3-W117, `--for-spend --compromised` in place of `--for-spend` after an AT48 line (review r3 I-4 (a))
- Status: approved as is 2026-10-14 (auto)

> a deposit at another epoch may open sooner or later: run `mr member <c's strings> --network <net> --shape <k> --epoch E --slot S --for-spend --compromised --height H --time T --seeds THEIR_SEEDS --keys KIT_PLATES KIT_SEAT_CHECKS <chain cards>` on its member for its paths

#### J3-W124 — AT48, gloss: where a sweep goes (review r3 I-4)

- Prints: stdout
- SPEC: L23633-23647
- Source: changed: J3-W97, the clause after "when you run it" added (review r3 I-4 (b)); the rest unchanged
- Status: approved as is 2026-10-14 (auto)

> ; sweep what is in a shape of the sweep order only to a destination `mr procedure a-seed-plate-or-signer-is-stolen` step 3 names, never to a card this run names in its sweep order

#### J3-W125 — page "An heir finds a chain in the kit": the late deposit's sweep (review r3 I-3)

- Prints: `mr procedure`, `mr --help`, the manual
- SPEC: L23852-23862
- Source: changed: J3-W80's sentence "sweep it to the live card with `mr member … --for-spend` on the card that holds it." (review r3 I-3; "KIT_PLATES here …" added by the fold: the page's KIT_PLATES, every kit plate, makes `member` refuse a plate of another card)
- Status: approved as is 2026-10-14 (auto)

> sweep it to the live card: run `mr member CARD --network NET --shape K --epoch E --slot S --for-spend --seeds \"YOUR_SEED\" --keys KIT_PLATES --height H --time T`, CARD the strings of the card that holds it, E, S and K the epoch, slot and shape where `export` found it (`--shape K` only on a card with two or more shapes), KIT_PLATES here the mk1 plates your kit holds for that card (`member` refuses a plate of another card), and send it to an address `mr address` gives on the live card, never to the card that held it (its \"migrate on spend\" line does not apply).

#### J3-W126 — a deposit at another epoch: `--compromised` by the shape (J3-OPEN-R3 Q1, option B)

- Prints: stdout (as J3-W117; J3-W123's form when the shape of the line it follows is a compromised shape: every AT48 line's, and an AT43 line's whose shape uses a seat of its card's `T_c`; J3-W117's form after an AT43 line of a shape that is not compromised)
- SPEC: L23185-23205
- Source: changed: J3-W123's trigger (J3-OPEN-R3 Q1, option B); the text is J3-W123's and J3-W117's, unchanged
- Status: approved as is 2026-10-14 (auto)

> a deposit at another epoch may open sooner or later: run `mr member <c's strings> --network <net> --shape <k> --epoch E --slot S --for-spend --compromised --height H --time T --seeds THEIR_SEEDS --keys KIT_PLATES KIT_SEAT_CHECKS <chain cards>` on its member for its paths

### J1 build (STOP 11; J1-W32, J1-W33)

Two manual wordings the J1 build added at step 12, ruled by Brian 2026-10-15 at STOP 11 (`design/agent-reports/build-fold-j1-stop-11.md`). Both are text of the toolkit manual's `mr` chapter, not of `mr`'s output; neither is in the SPEC.

#### J1-W32 — the manual's `--card` place-prefix paragraph (STOP 11)

- Prints: the toolkit manual, `mr` chapter, a paragraph after the Conventions table (plan edit T14); the verbs listed were measured (a valid positional card and a `--card` value with a broken checksum; stderr starts "card 2: ")
- SPEC: none (manual text; the prefix itself is the STOP 5 accepted ruling)
- Source: new (STOP 11 ruling, Brian 2026-10-15)
- Status: approved as ruled 2026-10-15 (STOP 11)

> With `--card`, a card that cannot be read is named by its place (`card 2: the mr1 checksum does not verify ...`), the positional card being card 1. This holds for `decode`, `verify`, `member`, `address`, `current`, `child` and `export`.

#### J1-W33 — the manual's `member --as policy` no-key parenthesis (STOP 11)

- Prints: the toolkit manual, `mr` chapter, the `member` paragraph, after "printing on stderr each seat's xpub text and seat check" (plan edit T15)
- SPEC: none (manual text; the behaviour is the STOP 6 Q1 ruling)
- Source: new (STOP 11 ruling, Brian 2026-10-15)
- Status: approved as ruled 2026-10-15 (STOP 11)

> (the seat check is left out of a seat's note when the run holds no key for some seat the policy uses, and for a card-only seat the note ends at "by design")

### J2 build plan (J2-W63 to J2-W66)

Two printed wordings the J2 build plan writes that the spec does not give (`design/PLAN_build_fold-j2.md`, step F, its "New wordings"; neither is in the SPEC), and two the plan's folds write into the SPEC as errata (J2-W65, the answers' fold; J2-W66, the review r1 fold).

#### J2-W63 — `--root-letters`' invalid-value reason (plan step F)

- Prints: stderr, after clap's "invalid value for '--root-letters <L,…>' at position <k>"; the value is not echoed (`chain_text::ROOT_LETTERS_VALUE`)
- SPEC: §5e *Root-made seats* ("the argument parser refuses any other value, usage, exit 2, clap's own text")
- Source: new (J2 plan, section F)
- Status: open

> give root letters B to P, comma-separated

#### J2-W64 — `--root-letters`' value name (plan step F)

- Prints: `mr create --help` and `-h`, the flag's value name
- SPEC: §5e *Root-made seats* ("`create --root-letters <L>,<L>…`")
- Source: new (J2 plan, section F); the toolkit manual's table writes it `<letters>` (plan step 9, T1)
- Status: open

> <L,…>

#### J2-W65 — the heir plate check's `--keys` and `--seeds` (J2-PLAN-OPEN Q2 = B and the S1 fold, spec erratum)

- Prints: `create` stdout, closing checklist: the heir plate check on a first card (`--root` runs, after the words prefix) and on a later card (right after the order of an addition or of a successor); `mr_codec::error::heir_plate_check`, `heir_plate_check_chain`
- SPEC: §5e *The heir plate check on a later card* and §7 `create` *Root mode: day-0 checks*, as amended by the J2 plan's answers' fold and its S1 fold (§3.4 edits Q6, Q7)
- Source: new (J2 plan, J2-PLAN-OPEN Q2 = B, Opus architect 2026-10-16; re-graded r1 M13, WI-28)
- Amended: the J2 plan's S1 fold (Fable architect S1, Q12's side case, graded Important; Brian 2026-10-16): `--seeds "<NAME>_PLATES"` and its gloss, in place of `--seeds "<NAME>_PLATE"` (one heir on two or more seats holds an ms1 plate per seed; the line filled with one is refused); Fable's wording verbatim, joined to the `--keys` gloss by ", and" as T20's line joins its glosses
- Status: open

> before sealing <name>'s bag: `mr verify MR1_CARD --network <net> --set-id <id> --seeds "<NAME>_PLATES" --keys "<NAME>_BAG_MK1_PLATE_1" "<NAME>_BAG_MK1_PLATE_2"[ <chain cards>]`, <NAME>_PLATES that bag's ms1 plates, comma-separated inside the one pair of quotes, or one pair of quotes each, and <NAME>_BAG_MK1_PLATE_1, <NAME>_BAG_MK1_PLATE_2 and so on that bag's mk1 plates, one quoted value each

#### J2-W66 — AT21's *No room* opener (J2 plan review r1 `front` I1, spec erratum)

- Prints: `create --addendum-to … --root -` stderr, AT21 when AT18 would refuse the addendum (either form): option (1) is not printed and this opener stands in its place, then option (2) from "a room successor (a full move)" on; `mr_codec::chain_text::at21` with `no_room`
- SPEC: §5e *AT21*, *Eight shapes* and *No room*, as amended by the J2 plan's review r1 fold (§3.4 edit Q1)
- Source: new (J2 plan review r1 `front` I1, owner 2026-10-16: option (1) dropped, "no room for this addendum" in AT18's own words, and AT18 in place of AT21 when option (2) would not print either)
- Status: open

> a root makes seeds at its first card only, so root <n> cannot back a new seat here, and this set's chain has no room for this addendum. A new root for the whole set:

### J3 build plan (J3-W127 to J3-W139)

Printed wordings the J3 build plan writes that the spec does not give (`design/PLAN_build_fold-j3.md`, each step's "New wordings"), and the heir page's text as this plan's Q3 decision rewords it in the SPEC.

#### J3-W127 — `mr lost-or-stolen --help`: the positional values

- Prints: `mr lost-or-stolen --help`
- SPEC: §5f *Invocation*
- Source: new (J3 plan, step V, decision V-D2; the spec gives no help line)
- Status: open

> The card's mr1 strings, in the order of its chunks, and the ITEMs, in any order: root, hot, card, journal, @<i>, ms1@<i>, signer@<i>, mk1@<i> (<i> a card seat number), or the hot seat's parent by its letter as @<L>, ms1@<L> or signer@<L>

#### J3-W128 — `--destroyed`'s help

- Prints: `mr lost-or-stolen --help`
- SPEC: §5f *Invocation*, *The rule*
- Source: new (J3 plan, step V, decision V-D2; the spec gives no help line)
- Status: open

> An item you know was destroyed (one ITEM per flag; repeat the flag for each). Name an item lost, stolen, compromised or of unknown fate plain, without this flag

#### J3-W129 — `--root-letters`' help (the verb's)

- Prints: `mr lost-or-stolen --help`
- SPEC: §5f *`--root-letters`*
- Source: new (J3 plan, step V, decision V-D2; the spec gives no help line)
- Status: open

> The letters this set's roots made, as every line "root … made letters …" in the kit notes of this set's cards gives them (letters B to P, comma-separated); needed when `root` is named

#### J3-W130 — `--held`'s help

- Prints: `mr lost-or-stolen --help`
- SPEC: §5f *`--held`*
- Source: new (J3 plan, step V, decision V-D2; the spec gives no help line)
- Status: open

> The seats whose seeds you hold now, as a plate or on a signer of yours (@<i>,@<j>, seats of the positional card), or none. Reads every value up to the next flag, and may be repeated

#### J3-W131 — `--height`'s help (the verb's)

- Prints: `mr lost-or-stolen --help`
- SPEC: §5f *The tip*
- Source: new (J3 plan, step V, decision V-D2; the spec gives no help line)
- Status: open

> The tip's block height (`blocks` in your node's `bitcoin-cli getblockchaininfo`); no tip check runs

#### J3-W132 — `--time`'s help (the verb's)

- Prints: `mr lost-or-stolen --help`
- SPEC: §5f *The tip*
- Source: new (J3 plan, step V, decision V-D2; the spec gives no help line)
- Status: open

> The tip's median time past, unix seconds (`mediantime` in your node's `bitcoin-cli getblockchaininfo`)

#### J3-W133 — AT43's <path> for a path that needs no key

- Prints: `mr lost-or-stolen` stdout, AT43 (no fixture reaches it)
- SPEC: §5f AT43 (<path> "in the shape summary's words")
- Source: new (J3 plan, step G, decision G-D3)
- Status: open

> no key

#### J3-W134 — AT43's <path> for a collapsed `thresh`

- Prints: `mr lost-or-stolen` stdout, AT43 and AT48 <path>
- SPEC: §5f AT43, AT48 ("B", "2 of {B, C, F}")
- Source: new (J3 plan, step G, decision G-D3)
- Status: open

> 1 of {B, C}

#### J3-W135 — AT43's <path> for an `and` with a `multi`

- Prints: `mr lost-or-stolen` stdout, AT43 and AT48 <path>
- SPEC: §5f AT43, AT48
- Source: new (J3 plan, step G, decision G-D3)
- Status: open

> B and 1 of {C, F}

#### J3-W136 — page "An heir finds a chain in the kit": the late deposit's destination (changed; supersedes J3-W125's last clause)

- Prints: `mr procedure an-heir-finds-a-chain-in-the-kit`, `mr --help`
- SPEC: §5f procedure 7, as this plan's must-decide Q3 (option B) rewords it
- Source: J3 plan must-decide `mr-fold-j3-r4-heir-page-destination` (review r4 I-3; the Fable architect's option B; Brian 2026-10-16)
- Status: open

> sweep it off that card: run `mr member CARD … --for-spend --seeds "YOUR_SEED" --keys KIT_PLATES …` … and send it where that run's step (3) says DESTINATION is: when it names a wallet of your own (you sign by an heir's path, after the owner), or offers one "if you are an heir spending after the owner" (this page's reader is), sweep it there with no change, never to a card of this set (§7a); when it names only the address `mr address` gave (you sign on the owner's path, with the other keys), send it to an address `mr address` gives on the live card, never to the card that held it (its "migrate on spend" line does not apply).

#### J3-W137 — `--sibling`'s help (the verb's)

- Prints: `mr lost-or-stolen --help`
- SPEC: §5f *`--sibling <mr1>`* (plan-owned erratum, J3-PLAN-OPEN Q7)
- Source: new (J3 plan, the answers' fold, step V; the spec gives no help line; a value that does not decode is refused at step 3 with "sibling <k>: " in place of "card <n>: ")
- Status: open

> A card of another set of yours on these origin paths (one card per value, as `--card`; repeat for each): the successor command's new letters are then fresh of it too, as `create --sibling` requires. It is not a card of this chain and is not analysed

#### J3-W138 — AT47's line 2a, the sibling hint

- Prints: `mr lost-or-stolen` (AT47, before the first new seed's line, when line 3 or 4 prints and no `--sibling` is given)
- SPEC: §5f *AT47*, *The lines*, 2a (plan-owned erratum, J3-PLAN-OPEN Q7, option C+)
- Source: the Opus architect's text (`design/agent-reports/plan-fold-j3-open-opus.md` Q7); its mr1 and md1 clauses from J3 plan review r1 `front` I-1 (`design/agent-reports/plan-fold-j3-r1-front.md`)
- Status: open

> these letters leave out only what the cards given to this run name: if you have another mr1 card on these origin paths (one the command below takes as `--sibling`), run this again with each such mr1 card as `--sibling` before you make any seed; an md1 card names no letter: give it to the command below only

#### J3-W140 — AT47's AT17 <what>: the hot seat's new child

- Prints: `mr lost-or-stolen` (AT47, in place of its lines after "next:", when no letter is left for the successor's new hot child)
- SPEC: §5f *AT47*, *Letters* (plan-owned erratum, J3 plan review r1 S I-1)
- Source: the reviewer's text (`design/agent-reports/plan-fold-j3-r1-S.md` I-1)
- Status: open

> the hot seat's new child

#### J3-W139 — the destination rule's header, (a) and (b) on a seed theft

- Prints: `mr member … --for-spend --compromised` (stderr, the destination rule)
- SPEC: §5f *The hot-device recipe per shape* (plan-owned erratum, J3-PLAN-OPEN Q9, option B+)
- Source: the Opus architect's texts (`design/agent-reports/plan-fold-j3-open-opus.md` Q9)
- Status: open

> destination (§7a): never a member of a compromised card; always a place where a path of your own cold keys is open from the moment the funds arrive and no key of the lost device or of a compromised seed can spend, in this order:

>   (a) a member of another card already in every kit on which no compromised seed (a stolen one, or a child that was ever on the lost device, or on any device or cloud backup synced with it) fills any seat, and such a path is open (take it with `mr address` on that card, every receive guardrail on)

>   (b) a member of this card's successor (`mr lost-or-stolen`, given every item that is lost or stolen, prints its command), once it is in every kit, in a shape that replaces a swept one or a shape it carries over, where such a path is open (take it with `mr address` on the successor)

### W-14 stage 1 (47 wordings, W14S1-W1 to W14S1-W47; one line each)

Spec PR 112 (branch `spec/w14-stage1`), auto-approved as the 2026-10-14 ruling gives every spec's wordings; each line: id, where it prints, the wording verbatim ("…" an elision), its spec section. No wording issue is open (Part B unchanged).

- **W14S1-W1** (T3g (`create --root`, `mr child`)): > root <n>'s grown window passes index <b+4095> without letter <L> (§5c *Walk 2b*)
- **W14S1-W2** (G18 (codec only)): > coin <c> has no grown window: mr grows seeds for coin 0 (mainnet) and coin 1 (signet, testnet, regtest) only (§5c *Walk 2b*)
- **W14S1-W3** (decode, a horizon of 0 … 10): > a horizon of <y> years is refused: absent means 10, so a written horizon is 11 to 63 (§3 *Horizon*)
- **W14S1-W4** (`create`/`upgrade` `--horizon` above 63): > `--horizon <y>`: the horizon field holds 11 … 63 years (§3) (§7 `create` *Horizon*)
- **W14S1-W5** (`--horizon` help (`create`, `upgrade`)): > The heir's default scan horizon in years (11 … 63; 10 is the default, written by omitting the field) (§7 `create` *Horizon*)
- **W14S1-W6** (T8 (stdout, kit notes), changed part): > run `mr child --check --network <net> --letters <letters> MR1_CARD` at this sitting, typing the plate's ms1 string at its prompt; it exits 0 only when every letter of `--letters` matches its seat (§7 `create` *Root mode: day-0 checks*)
- **W14S1-W7** (the root rehearsal line, changed part): > rehearse yearly, on the offline computer: `mr child --check --network <net> --letters <letters> MR1_CARD`, typing root <n>'s plate (its ms1 string) at its prompt (§7 `create` *Root mode: kits*)
- **W14S1-W8** (the "has no key" root tail, changed part): > `mr` never generates a seed: on the offline computer, `mr child --network <net> --letters <L>`, root <n> typed at its prompt, prints root <n>'s child <L>'s words (§7 `create` *Root mode: keys*)
- **W14S1-W9** (page "The first sitting" step 3): > `mr child --network NET --letters LETTERS`, LETTERS as at step 2, the root's words typed at its prompt, then the same passphrase (§5c procedures)
- **W14S1-W10** (page "The first sitting" step 7): > `mr child --check --network NET --letters LETTERS MR1_CARD`, MR1_CARD the card's strings from `report.txt` and LETTERS the `--letters` of the root's T8 line there; … with that root's LETTERS (its own T8 line); it must exit 0, and it prints "this root makes letters …" (§5c procedures)
- **W14S1-W11** (page "When create refuses a root" step 2.2): > else run `mr child --network NET --letters LETTERS` (LETTERS as in "The first sitting" step 3), load its words, export again, and run `create` again (§5c procedures)
- **W14S1-W12** (page "Restoring from the root plate", more than one root plate): > To tell the plates apart, run `mr child --check --network NET --letters LETTERS MR1_CARD` with each, LETTERS the `--letters` your notes' rehearsal line gives for the root you want: that root's plate exits 0 and prints "this root makes letters …" and no words; another root's plate exits 2 (§5c procedures)
- **W14S1-W13** (page "Restoring from the root plate" step 2's gloss): > (`mr child` prints the words of `--letters` alone) (§5c procedures)
- **W14S1-W14** (page "Restoring from the root plate", *Later cards*): > give `create` on each the flags of the line "later cards …" in the kit notes of this set's newest card, as printed (`--root-letters …` and `--grown none`) (§5c procedures)
- **W14S1-W15** (page "Rehearsing the root" step 1): > `mr child --check --network NET --letters LETTERS MR1_CARD`, LETTERS the `--letters` your kit notes' rehearsal line gives for root N (§5c procedures)
- **W14S1-W16** (`--root-letters` parser reason (any bad value)): > give root letters B to P, comma-separated; with two or more roots, one `--root-letters <n>:<letters>` per root, <n> from 1 (§5e *Root-made seats*)
- **W14S1-W17** (`--root-letters` parser reason (`none`, `<n>:none`)): > a root that made no seat is not taken: every root makes at least one seat on its first card, and its value lists its letters, as the line "later cards …" in the kit notes of this set's newest card prints them (§5e *Root-made seats*)
- **W14S1-W18** (`--root-letters` refusal 1): > `--root-letters`: give one bare list (a set with one root) or one `<n>:<letters>` per root, not both (§5e *Root-made seats*)
- **W14S1-W19** (`--root-letters` refusal 2): > `--root-letters`: root <n> is given twice: give one value per root (§5e *Root-made seats*)
- **W14S1-W20** (`--root-letters` refusal 3): > `--root-letters`: letter <L> is in the lists of roots <n> and <m>: one letter is one seed (§5e *Root-made seats*)
- **W14S1-W21** (`--root-letters` refusal 4): > `--root-letters`: root <n> has no value: give one value per root, 1 … <N> (§5e *Root-made seats*)
- **W14S1-W22** (`create --root-letters` help): > The letters your set's roots made, on a later card of a set made with `--root`: the `--root-letters` values of the line "later cards …" in the kit notes of this set's newest card, as printed (one value `<n>:<letters>` per root, or the bare list when the set has one root): `create` then prints each root's move check (T21), and a new root (`--root -`) must replace every seat they fill (§5e *Root-made seats*)
- **W14S1-W23** (`--root-letters` required with `--supersedes --root -`): > `--root` on `--supersedes` needs `--root-letters`, the letters your old roots made (the `--root-letters` values of the line "later cards …" in the kit notes of this set's newest card, as printed (one value per root, or the bare list when the set has one root)): a new root must replace every seat they fill (§5e *Root-made seats*)
- **W14S1-W24** (AT87c, changed part): > Copy the values again: the `--root-letters` values of the line "later cards …" in the kit notes of this set's newest card, as printed (one value per root, or the bare list when the set has one root). If <L> is not in that line, give its values exactly (§5e *Root-made seats*)
- **W14S1-W25** (AT26b, changed part): > If the line "later cards …" in the kit notes of this set's newest card names a letter that is not in its root's value here, or a root that has no value here, stop and run `create` again with its `--root-letters` values as printed: a letter left out keeps that seat's old-root seed on this card (§5e *Root-made seats*)
- **W14S1-W26** (G31 (root clause), with values): > root values given: `<flags>`; this set has <N> <root|roots>. If the line "later cards …" in the kit notes of this set's newest card gives a root value that is not here, or other letters, stop and run `create` again with its values as printed: a value left out is lost from this card's notes and from every later kit's (§5e *Printed back on every later card*)
- **W14S1-W27** (G31 (root clause), no values): > root values given: none: this run reads this set as made without a root. If the kit notes of this set's newest card have a line "later cards …", stop and run `create` again with its flags as printed: a value left out is lost from this card's notes and from every later kit's (§5e *Printed back on every later card*)
- **W14S1-W28** (the later-card line, changed part): > this set has <N> <root|roots>: give `create` on every later card of this set these flags, as printed: `<root values> --grown none`, and `mr lost-or-stolen` on this set the same flags (§5e *The later-card line on every card*)
- **W14S1-W29** (`--grown` parser reason): > give `none`, as the line "later cards …" in the kit notes of this set's newest card prints it (§5e *`--grown none`*)
- **W14S1-W30** (`--grown none` given twice): > `--grown none` names no seed: give it alone (§5e *`--grown none`*)
- **W14S1-W31** (`--grown` help (`create`, `mr lost-or-stolen`)): > The seeds of this set grown from another seat's seed, as the line "later cards …" in the kit notes of this set's newest card prints them: `none` (§5e *`--grown none`*)
- **W14S1-W32** (AT28): > before you engrave this card or deposit anything: take out each root plate below in turn and run its command, typing that plate at its prompt: <root commands>; each run must pass. … each "with root <n>'s plate, `mr child --check --network <net> --letters <root n's letters> <new card strings> <chain cards>`" (§5e *AT28*)
- **W14S1-W33** (the successor's root rehearsal line): > rehearse yearly, on the offline computer, each root plate named here in turn, its ms1 string at the prompt and that root's passphrase from memory (none if it has none): <root commands>; each run must exit 0 (it prints no words) (§5e *The successor's root rehearsal line*)
- **W14S1-W34** (AT21's option (2) without `--root-letters`, changed part): > run this command again with the `--root-letters` values of the line "later cards …" in the kit notes of this set's newest card, as printed, and it prints that successor's command (§5e *AT21*)
- **W14S1-W35** (`mr lost-or-stolen --root-letters` help): > The letters this set's roots made: the `--root-letters` values of the line "later cards …" in the kit notes of this set's newest card, as printed (one value `<n>:<letters>` per root, or the bare list when the set has one root; letters B to P, comma-separated); needed when `root` is named (§5f)
- **W14S1-W36** (AT34): > `root` needs `--root-letters`: give the `--root-letters` values of the line "later cards …" in the kit notes of this set's newest card, as printed (one value per root, as `--root-letters B,C,D` for one root), or copy them from the journal's setup page; without them `mr` cannot tell which seats the root made (§5f)
- **W14S1-W37** (AT87, changed part): > copy the values again (the `--root-letters` values of the line "later cards …" in the kit notes of this set's newest card, as printed), or from the journal's setup page (§5f)
- **W14S1-W38** (the gone seat's <why>, changed part): > run this again adding the `--root-letters` values of the line "later cards …" in the kit notes of this set's newest card, as printed (§5f)
- **W14S1-W39** (AT47 line 10): > if a root made any seed of this set, add the `--root-letters` values of the line "later cards …" in the kit notes of this set's newest card, as printed, after `--no-other-addenda` or the last `--card`: `create` then prints each root's move check, which runs before the card is engraved (§5f AT47)
- **W14S1-W40** (AT47's root line, changed part): > added after the command's last `--root-letters` value (§5f AT47)
- **W14S1-W41** (page "Adding a person (addendum)" step 3, changed part): > if a root made any seed of this set, the flags of the line "later cards …" in the kit notes of this set's newest card, as printed (`--root-letters …` and `--grown none`): `create` then prints each root's move check (§5e pages)
- **W14S1-W42** (page "Replacing a seat", changed part): > If a root made any seed of this set, give the flags of the line "later cards …" in the kit notes of this set's newest card, as printed (`--root-letters …` and `--grown none`): `create` then prints each root's move check (§5e pages)
- **W14S1-W43** (page "Something is lost or stolen: first steps", changed part): > always add the `--root-letters` values of the line "later cards …" in the kit notes of this set's newest card, as printed, or copy them from the journal's setup page (§5f pages)
- **W14S1-W44** (page "The root plate is stolen" step 1, changed part): > `--root-letters LETTERS` being the `--root-letters` values of the line "later cards …" in the kit notes of this set's newest card, as printed (one `--root-letters` per root) (§5f pages)
- **W14S1-W45** (page "A lost item, kept as lost", the root plate): > (`--root-letters LETTERS` being the `--root-letters` values of the line "later cards …" in the kit notes of this set's newest card, as printed) (§5f pages)
- **W14S1-W46** (page "The journal: first pages", the setup page): > "later-card flags FLAGS", FLAGS the flags of the line "later cards …" in the kit notes of this set's newest card, copied as printed (`--root-letters …` and `--grown none`); write it again after a successor made with `--root -` (§5f pages)
- **W14S1-W47** (AT28's one-root clause, a later card whose `--root-letters` gives one root): > this run read `--root-letters` as one root, so if the line "later cards …" in the kit notes of this set's newest card says this set has two or more roots, stop and run `create` again with that line's `--root-letters` values as printed; otherwise (§5e *The move check T21 on a later card*)

### mr-batch-2 (19 wordings, B2-W1 to B2-W19; one line each)

Spec PR 115 (branch `spec/batch-2`, spec §12), auto-approved as the 2026-10-14 ruling gives every spec's wordings; each line: id, where it prints, the wording verbatim ("…" an elision), its spec section. No wording issue is open (Part B unchanged).

- **B2-W1** (`create --sibling`, the order of a move, step (2), changed part): > and at each kit run `mr verify MR1_CARD --network <net> --digest <digest>` and, at a kit that holds a seed, the `mr verify` line the closing checklist below gives its holder, or, at a kit that holds none (an executor's or a helper's), `mr verify MR1_CARD --network <net> --keys THEIR_KIT_PLATES THEIR_KIT_SEAT_CHECKS`, each with the new card's plates only (never those step (4) keeps for the old set) and THEIR_KIT_SEAT_CHECKS the `--seat-check` arguments the kit's new notes give (§7 `create` *Siblings*)
- **B2-W2** (`create`, "seat map unverified" line, one closed heir): > ; heir <name>, whose card is sealed or with an executor, checks this seat instead with the seat-key lines their kit notes give (§5c)
- **B2-W3** (`create`, "seat map unverified" line, two or more closed heirs): > ; heirs <names>, whose cards are sealed or with an executor, check this seat instead with the seat-key lines their kit notes give (§5c)
- **B2-W4** (`create --addendum-to`, the order of an addition, step 2, changed part): > run `mr verify MR1_CARD --network <net> --digest <d>`, MR1_CARD the kit's copy of this addendum's strings, and `mr verify` with … (§5d)
- **B2-W5** (`create --supersedes`, the order of a successor, step 2, changed part): > run `mr verify MR1_CARD --network <net> --digest <d>`, MR1_CARD the kit's copy of this successor's strings, and `mr verify` with … (§5d)
- **B2-W6** (AT4, changed part): > leaving `--seeds "KIT_SEEDS"` out when KIT_SEEDS is empty (this kit holds no seed, or only seeds with a passphrase, below) and `--keys` out when it holds no plate and no record; a seed with a passphrase cannot be given here (`mr address` takes no passphrase yet): leave it out of KIT_SEEDS; the seats whose master fingerprint this card declares, where a record's passphrase is checked, are <FP_SEATS>; for each seat with that seed's letter and, where that seed is the hot child's parent and this kit holds no hot child's ms1 plate, for the hot seat: if it is not among them, take no address here with that seed, since nothing checks its passphrase and `mr address` takes none yet; otherwise add "SEAT=RECORD" to `--keys`, SEAT the seat (`@0`, `@1`, …) and RECORD the `[fingerprint/path]xpub` record its signer, or for the hot seat the hot device, exports at the seat's origin path (for the hot seat in place of "HOT_RECORD"), then run `mr verify <card strings> --network <net> <chain cards>` with this command's `--seeds` and `--keys`, which must say "verify: passed" (a record it refuses for its fingerprint was exported with a wrong passphrase or from another wallet: export it again), and add `--seat-check SEAT=sc:X` for each such seat, X from that run's "record K → seat SEAT, sc:X" line; this command then refuses, exit 1, naming one such seat and printing the `mk encode` command that mints its mk1 plate: run that, give the plate in place of that seat's "SEAT=RECORD", and run this command again until it prints the address; keep none of these with this kit's seeds once the addresses are taken, (§5d AT4; reviews r1 I-2, r2 I-1, I-2, r3 I-1)
- **B2-W7** (AT53 kit note, changed parts; must-decide B2-MD2): > with every mr1 card in this kit as `--card` except one a move marked (its set id and digest lines marked just 'old set <set id>', or the card "old set <set id>: keep until …": a set this one replaced, §4) and one marked "old set …, replaced by D", on the card or its lines, when card D, the card with that digest, is neither the new card nor given here (an earlier card of a set a move replaced; any other card so marked is this set's, and is given) (… ; never an md1 card) … THEIR_KIT_MK1_PLATES this kit's mk1 plates, except those a move marked "old …: keep until …" and those kept with a card left out above, and those that came with the new card (§5d *Kit notes and pages*; review r1 I-1)
- **B2-W8** (page "For a co-signer" (`mr procedure for-a-co-signer`, `mr --help`), changed parts; must-decide B2-MD2): > with every mr1 card in your kit as `--card` except one a move marked (its set id and digest lines marked just 'old set <set id>', or the card "old set <set id>: keep until …": a set this one replaced, §4) and one marked "old set …, replaced by D", on the card or its lines, when card D, the card with that digest, is neither the new card nor given here (an earlier card of a set a move replaced; any other card so marked is this set's, and is given) (… ; never an md1 card) … THEIR_KIT_MK1_PLATES your kit's mk1 plates, except those a move marked "old …: keep until …" and those kept with a card left out above, and those that came with the new card (§5d *Kit notes and pages*; review r1 I-1)
- **B2-W9** (`mr --help` and `mr procedure if-a-seat-s-key-is-in-doubt`, step 3, added): > NETWORK `mainnet`, `testnet`, `signet` or `regtest` (md's names: md refuses `mr`'s `main`), (§5c *If a seat's key is in doubt*)
- **B2-W10** (`upgrade`, "has no key" at a `00000000` seat, changed part): > KEY its mk1 plate minted with `--origin-fingerprint 00000000`, or the record `[00000000/<path>]XPUB`, XPUB the xpub its signer exports at <m/path> or its mk1 plate carries, written with 00000000 in place of its fingerprint, as the md1 declares (§7 `upgrade`)
- **B2-W11** (`create`, the coin lead, coin type 0): > every key is at its seat's path on mainnet: if this card is for mainnet, rerun with `--network main` and a mainnet tip in `--height` and `--time`; if not, export each key again at the seat's path this line names for it; (§4)
- **B2-W12** (`create`, the coin lead, coin type 1): > every key is at its seat's path on a test network: if this card is for one, rerun with `--network signet`, `--network testnet` or `--network regtest` and that network's tip in `--height` and `--time`; if not, export each key again at the seat's path this line names for it; (§4)
- **B2-W13** (`create`, `--hot-key` record at the other coin type, coin type 0; must-decide B2-MD1): > on mainnet: export the hot child's records again at the paths this line names for them; if this card is for mainnet instead, export every key and every `--hot-key` record again on mainnet and rerun with `--network main` and a mainnet tip in `--height` and `--time` (§5c (d); review r1 I-3)
- **B2-W14** (`create`, `--hot-key` record at the other coin type, coin type 1; must-decide B2-MD1): > on a test network: export the hot child's records again at the paths this line names for them; if this card is for a test network instead, export every key and every `--hot-key` record again on it and rerun with `--network signet`, `--network testnet` or `--network regtest` and that network's tip in `--height` and `--time` (§5c (d); review r1 I-3)
- **B2-W15** (`upgrade`, the witness refusal's remedy, a key from `--keys`, searched): > check that `--keys` holds this wallet's keys (an export made without the wallet's passphrase, or with a wrong one, is another key: see "If a seat's key is in doubt" in `mr --help`); if it does, `upgrade` works only when … (§7 `upgrade`)
- **B2-W16** (`upgrade`, the witness refusal's remedy, a key from `--keys`, not searched): > other seatings of these keys were not searched (more than 6 seats): check that `--keys` holds this wallet's keys (…) and its `@i=` bindings; if they are right, `upgrade` works only when … (§7 `upgrade`)
- **B2-W17** (`address --compromised`, the row-paths line, a path that needs nothing): > anyone (§7 `address` *Its words*)
- **B2-W18** (AT81 on a predecessor without a fingerprint or key at its hot seat): > seat @<h> is the hot seat: set <id>, the card this successor replaces, has no fingerprint or key at seat @<h>, so a room successor cannot keep its child <P>/<len>/<j>: give `--replace @<h> --hot-child <P>:<len>` for a new child, with seed <P> in `--seeds`, and give every card of another set that holds a child of <P> as `--sibling`: the new child must sit above that set's children too (§5d AT81)
- **B2-W19** (the NOFP kit note, changed part): > tell the creator, who mints this set's cards again in order from its first card, with the right letter in `--seat-map` and in its holder's `--role`, each later card from its own inputs with the cards minted before it in place of the old ones, and replaces every card in every kit with its new digest line (the set id, plates and seat checks stay the same); (§6)

### mr-batch-3 (11 wordings, B3-W1 to B3-W11; one line each)

Spec PR 118 (branch `spec/batch-3`, spec §13), auto-approved as the 2026-10-14 ruling gives every spec's wordings; each line: id, where it prints, the wording verbatim ("…" an elision), its spec section. Item (1) prints no new wording. No wording issue is open (Part B unchanged).

- **B3-W1** (AT5, new clause, every line): > ; the seats whose master fingerprint this card declares are <FP_SEATS>; at a seat not among them nothing checks a new export's passphrase (a wrong one gives another key, and `mr member` prints its policy all the same), so take that record only from the device record this kit keeps for the seat (a card without fingerprints asks the creator's kit to keep every seat's device record), never from a new export, and where this kit keeps none, register no policy here with that seed; a plate so minted carries no master fingerprint, so that seat's own signer cannot register this policy until `mr` takes passphrases (§5d AT5)
- **B3-W2** (AT4, the passphrase clause, changed part): > for the hot seat, add "SEAT=RECORD" to `--keys`, … (for the hot seat in place of "HOT_RECORD"); at a seat not among them, where nothing checks a new export's passphrase, RECORD is instead the device record this kit keeps for that seat, never a new export, and "SEAT=RECORD" is added the same way, with its kept record, for every other seat not among them that this kit's seeds fill (a card without fingerprints asks the creator's kit to keep every seat's device record); where this kit keeps no record of such a seat, take no address here with that seed, since `mr address` takes no passphrase yet; then run … and run this command again until it prints the address; once the addresses are taken, keep none of these with this kit's seeds except each device record this kit kept before this run: keep it as before, for the next `mr address`, `mr verify` and `mr member` run, (§5d AT4; review r1 I-1)
- **B3-W3** (`upgrade`, the unsearched `--funded-address` remedy, a key from `--keys`, two seats could swap): > check `--keys`' `@i=` bindings, `--funded-address`, `--index` and that `--keys` holds this wallet's keys (an export made without the wallet's passphrase, or with a wrong one, is another key: see "If a seat's key is in doubt" in `mr --help`); if they are right, … (§7 `upgrade`)
- **B3-W4** (`upgrade`, the same, no two seats could swap): > check `--funded-address`, `--index` and that `--keys` holds this wallet's keys (…); if they are right, … (§7 `upgrade`)
- **B3-W5** (`verify`'s parentage, a `--hot-key` record at coin type 0): > on mainnet: export the hot child's records again at the paths this line names for them; if this card is for mainnet instead, export every `--hot-key` record again on mainnet and rerun with `--network main` (§5c (d))
- **B3-W6** (`verify`'s parentage, a `--hot-key` record at coin type 1): > on a test network: export the hot child's records again at the paths this line names for them; if this card is for a test network instead, export every `--hot-key` record again on it and rerun with `--network signet`, `--network testnet` or `--network regtest` (§5c (d))
- **B3-W7** (a verb that names the tip, text (a), coin type 0): > on mainnet: rerun with `--network main` and a mainnet tip in `--height` and `--time` (§7 `--network` *The tip in a rerun*)
- **B3-W8** (a verb that names the tip, text (a), coin type 1): > on a test network: rerun with `--network signet`, `--network testnet` or `--network regtest` and that network's tip in `--height` and `--time` (§7 `--network`)
- **B3-W9** (a verb that names the tip, text (b), the mixed-network second remedy; the test-network form alike): > ; or, if this wallet is on mainnet, rerun with `--network main` and a mainnet tip in `--height` and `--time`, and export the other keys again there (§7 `--network`)
- **B3-W10** (a verb that names the tip, text (c), the rerun line; the test-network and "another network" forms alike): > these plates are for mainnet; rerun with `--network main` and a mainnet tip in `--height` and `--time` (§7 `--network`)
- **B3-W11** (a verb that names the tip, text (d), the coin-type warning; the coin-1 form alike): > …; if the wallet is on mainnet, rerun with `--network main` and a mainnet tip in `--height` and `--time` (§7 `--network`)

### W-14 stage 2 (63 wordings, W14S2-W1 to W14S2-W63; one line each)

Spec PR 119 (branch `spec/w14-stage2`, spec §11.2), auto-approved as the 2026-10-14 ruling gives every spec's wordings; each line: id, where it prints, the wording verbatim ("…" an elision), its spec section. No wording issue is open (Part B unchanged).

- **W14S2-W1** (`create`, `upgrade`, an unknown `--role` token): > `--role` value <n>: unknown role (creator, heir, cosigner, executor, gift or helper); write `--role NAME=ROLE[:LETTERS]` (§5c *Role grammar and refusal order*) **Retired (E63, gift excision).**
- **W14S2-W2** (`--role <name>=executor:`): > a trailing `:` with no letters (an executor without letters lists none: write `<name>=executor`) (§5c *Role grammar and refusal order*)
- **W14S2-W3** (`--role <name>=gift` or `gift:`): > role <name>=gift lists no seed: its letters are mandatory (`<name>=gift:LETTERS`) (§5c *Kits by role*) **Retired (E63, gift excision).**
- **W14S2-W4** (`--role <name>=creator:`): > role <name>=creator: a trailing `:` with no letters: write `<name>=creator:LETTERS` for the seeds <name>'s kit holds, or `<name>=creator` when <name> holds no seed of this card (§5c *A refuge the creator holds no seat of*) **Retired (E67, FIXED excision).**
- **W14S2-W5** (no creator role): > no role is the creator: add `--role NAME=creator:LETTERS`, or `--role NAME=creator` when the creator holds no seed of this card (§5c *A refuge the creator holds no seat of*) **Retired (E67, FIXED excision).**
- **W14S2-W6** (no `--role` at all): > needs a --role per participant: NAME=creator|heir|cosigner|executor|gift:SEEDS, NAME=creator, NAME=executor or NAME=helper (§11.2 *Help lines*) **Retired (E63, gift excision).**
- **W14S2-W7** (G12, a gift whose kit spends today): > gift <name>'s kit spends today: its seeds satisfy a path of slot 0 that is open for a deposit at the tip at epoch <e> (<keys>): a gift's spending paths open at its date (§5c *Kits by role*) **Retired (E63, gift excision).**
- **W14S2-W8** (`upgrade`, G12 at epoch 0): > gift <name>: the gift's kit spends the funds at (0, 0) today: sweep them, §6 (§5c *Kits by role*) **Retired (E63, gift excision).**
- **W14S2-W9** (a gift role listing `hot`): > role <name>=gift lists `hot`: a gift recipient's kit holds no hot child (§5c *Kits by role*) **Retired (E63, gift excision).**
- **W14S2-W10** (a gift role listing the hot child's parent): > gift <name> lists seed <P>, the hot child's parent: <reason> (§5c *Kits by role*) **Retired (E63, gift excision).**
- **W14S2-W11** (one name and one token twice): > two `--role` values for <name> as <role>: list every letter in one value (§5c *One person, several roles*)
- **W14S2-W12** (the creator's name with another token): > role <name>=<role>: <name> is the creator, and the creator holds no other role: give <name> one `--role` value, `<name>=creator:LETTERS` with every seed <name>'s kit holds, or `<name>=creator` when <name> holds no seed of this card (§5c *One person, several roles*) **Retired (E67, FIXED excision).**
- **W14S2-W13** (`--heir-card`, a value naming no heir or gift role): > …: names no heir or gift role (heir or gift roles: <names>) (§5c *Heir card modes*) **Retired (E63, gift excision).**
- **W14S2-W14** (`--heir-card`, the executor): > …: the executor names no helper role and no executor role without letters (helper roles and executor roles without letters: <names>) (§5c *Heir card modes*)
- **W14S2-W15** (`--heir-card`, two values for one name): > …: <name> already has a card mode (§5c *Heir card modes*)
- **W14S2-W16** (the bag label and the executor's note of a gift kit): > for gift recipient <name> (§5c *Heir card modes*) **Retired (E63, gift excision).**
- **W14S2-W17** (the re-mint item): > an heir or gift role not named is sealed (§7 `create`, the re-mint item) **Retired (E63, gift excision).**
- **W14S2-W18** (W-REGROW (stderr, after "warning: ", and the creator's kit notes)): > refuge <k><q> has no seat of creator <c>'s: <c> cannot spend it with a seed of their own, but can by regrowing the seeds of its spending path <j> (<L,…>) on the offline computer: `mr child --network <net> --letters <root n's letters> MR1_CARD`, typing root <n>'s plate at its prompt and its passphrase from memory (none if it has none), prints their words and exits 0, and refuses, printing no words, on a wrong plate or passphrase[; and `mr child --network <net> --letters <root m's letters> MR1_CARD` with root <m>'s plate] (§5c *A refuge the creator holds no seat of*)
- **W14S2-W19** (W-LOUD's refusal, first line): > refuge <k><q> has no seat of creator <c>'s, and no spending path of it has only seeds <c> can regrow from a plate in <c>'s kit: once it is funded, <c> can never spend it or take it back[ (refuges <list> too)] (§5c *A refuge the creator holds no seat of*)
- **W14S2-W20** (W-LOUD's refusal, why): > why: a refuge its creator can never spend is a gift that cannot be undone (§5c *A refuge the creator holds no seat of*) **Retired (E63, gift excision).**
- **W14S2-W21** (W-LOUD with the flag (stderr, and the creator's kit notes)): > refuge <k><q>: creator <c> can never spend it or take it back (--accept-creator-cannot-spend): no seat of it is <c>'s, and no spending path of it has only seeds <c> can regrow (§5c *A refuge the creator holds no seat of*) **Retired (E67, FIXED excision).**
- **W14S2-W22** (the flag not needed): > `--accept-creator-cannot-spend`: every refuge of this card has a seat of creator <c>'s or a spending path whose seeds <c> can all regrow; the flag changes nothing (§5c *A refuge the creator holds no seat of*) **Retired (E67, FIXED excision).**
- **W14S2-W23** (`--shapes`, a name's length): > refuge name "<text>" has <c> characters: a name has 1 … 40 (§7 `create` *Refuge names and FIXED*)
- **W14S2-W24** (`--shapes`, a name's control character): > refuge name holds a control character: use letters, digits, spaces and punctuation (§7 `create` *Refuge names and FIXED*)
- **W14S2-W25** (`--shapes`, a name's spaces): > refuge name "<text>" begins or ends with a space (§7 `create` *Refuge names and FIXED*)
- **W14S2-W26** (`--shapes`, a name given twice): > refuge name "<text>" is also block <j>'s (§7 `create` *Refuge names and FIXED*)
- **W14S2-W27** (`--shapes`, `fixed` with a value): > `fixed` takes no value: write the line `fixed` alone (§7 `create` *Refuge names and FIXED*) **Retired (E67, FIXED excision).**
- **W14S2-W28** (the refuges block, its first line (every kit)): > this card holds <K> refuges: each refuge is a separate wallet with its own addresses; the spending paths listed under a refuge are alternatives inside that one wallet (§5c *The refuges in the kit notes*)
- **W14S2-W29** (the refuges block, a refuge's line): > refuge <k><q> (shape <k>, id <display id>): <n> spending paths (§5c *The refuges in the kit notes*)
- **W14S2-W30** (the refuges block, a path's line): > spending path <j>: <who>, <when> (§5c *The refuges in the kit notes*)
- **W14S2-W31** (G17, the revocable gift): > the giver can spend this refuge at any time, also after the gift date: a spending condition never expires (§5c *The refuges in the kit notes*) **Retired (E63, gift excision).**
- **W14S2-W32** (a FIXED refuge): > refuge <k> is fixed: its coins stay where they are; no migration (§5c *The refuges in the kit notes*) **Retired (E67, FIXED excision).**
- **W14S2-W33** (the @i table, its heading): > who holds each key of refuge <k><q>: (§5c *The refuges in the kit notes*)
- **W14S2-W34** (the @i table, its columns): > person | role | seed | @i | spending paths it signs (§5c *The refuges in the kit notes*)
- **W14S2-W35** (the alone-spend table, its heading): > who can spend refuge <k><q> alone, counting every seed a person holds or can regrow from a plate they hold (epoch <E>): (§5c *The refuges in the kit notes*)
- **W14S2-W36** (the needs line): > spending path <j> of refuge <k> needs <m> keys, yet <name> alone can spend it: <reason> (§5c *The refuges in the kit notes*)
- **W14S2-W37** (the needs line's root reason): > <name> holds root <n>'s plate, which regrows seeds <letters> (§5c *The refuges in the kit notes*)
- **W14S2-W38** (the closing checklist, the open holders' line (new roles)): > each co-signer, each executor with letters, and each heir and gift recipient whose card is open, runs (§6 the closing checklist) **Retired (E63, gift excision).**
- **W14S2-W39** (the closing checklist, the sealed holders' line (a gift kit)): > each heir and gift recipient whose card is sealed or with an executor runs (§6 the closing checklist) **Retired (E63, gift excision).**
- **W14S2-W40** (`create --sibling`, the order of a move, step (2), changed part): > (a helper's, or an executor's without letters) (§7 `create` *Siblings*)
- **W14S2-W41** (T6 at an executor's seat): > a root makes no executor's seed (§5c *Root mode* T6)
- **W14S2-W42** (T6's no-role form, changed part): > a root makes only the creator's, the heirs' and the gift recipients' seeds (§5c *Root mode* T6) **Retired (E63, gift excision).**
- **W14S2-W43** (Δ's duration, heights): > 1 epoch ≈ 347 … 383 days (§6 *Δ as a duration*)
- **W14S2-W44** (a preset's Δ line): > Δ = 52,560 blocks ≈ 347 … 383 days at 9.5 to 10.5 minutes per block, from the preset (§7 `create` *Template presets*)
- **W14S2-W45** (the suggestion line): > the suggested delta is 52,560 blocks (or 31,536,000 s) (§11.2 *Help lines*)
- **W14S2-W46** (G16, `gift-solo`): > warning: refuge <k><q> is a single-key gift with no executor path: if <recipient>'s seed is lost before the date, nobody can spend it (§7 `create` *The gift presets*) **Retired (E63, gift excision).**
- **W14S2-W47** (the band, a path's opening): > estimated to open between <early> and <late> (block <H>) (§6 *Dates are estimates*)
- **W14S2-W48** (the band, another height): > estimated between <e> and <l> (§11.2 *The date band, site by site*)
- **W14S2-W49** (help, `--role`): > A participant: `<name>=creator|heir|cosigner|executor|gift:<seeds>`, `<name>=creator`, `<name>=executor` or `<name>=helper`; one per participant and role (§11.2 *Help lines*) **Retired (E63, gift excision).**
- **W14S2-W50** (help, `--heir-card`): > An heir or gift role's card mode, one per name: `<name>=sealed|executor:<helper>|open` (default `sealed`: the card and the kit's mk1 plates in a tamper-evident bag in the kit) (§11.2 *Help lines*) **Retired (E63, gift excision).**
- **W14S2-W51** (help, `--accept-creator-cannot-spend`): > Accept a refuge that the creator holds no seat of and can regrow no spending path of: a gift they can never take back (§11.2 *Help lines*) **Retired (E63, gift excision).**
- **W14S2-W52** (help, `--template-preset`): > A template preset instead of a template: owner-heir, 2of3-heir, 3of5-2heirs, gift, gift-solo, or any of them with `-tr` (taproot under `UNSPENDABLE(liana)`) (§11.2 *Help lines*) **Retired (E63, gift excision).**
- **W14S2-W53** (help, `--shapes`): > The card's shapes, one block per shape (`template` in card seats or `preset`, `slots`, `epochs`, `delta-*`, `anchor-*`, `own-wallet`, `name`, `fixed`; blocks separated by an empty line), in place of the template and its table flags (§11.2 *Help lines*) **Retired (E67, FIXED excision).**
- **W14S2-W54** (help, `create --delta-blocks`): > The height delta Δ in blocks (a preset's default: 52,560) (§11.2 *Help lines*)
- **W14S2-W55** (every preset run, and the unknown-preset refusal after the menu): > privacy: every preset's lock is `after(1260000)` plus a multiple of Δ (52,560 blocks unless `--delta-blocks` is given), a gift preset's executor lock `after(1312560)` plus the same, and heir 1's lock `older(65535)`, so a spend that reveals the script marks the wallet as a Refugium preset and gives its epoch; for no shared mark, write the same template with another deadline in place of the preset (§7 `create` *Privacy*) **Retired (E63, gift excision).**
- **W14S2-W56** (the preset menu, `gift` and `gift-tr`): > the recipient after the date, the executor 52,560 blocks later (§7 `create` *The gift presets*) **Retired (E63, gift excision).**
- **W14S2-W57** (the preset menu, `gift-solo` and `gift-solo-tr`): > the recipient alone after the date (§7 `create` *The gift presets*) **Retired (E63, gift excision).**
- **W14S2-W58** (the bag label of a kit that holds no mk1 plate): > sealed: the mr1 card of set <id> (digest <d>), for gift recipient <name>: … (§5c *Heir card modes*) **Retired (E63, gift excision).**
- **W14S2-W59** (`upgrade`, a sealed gift recipient's md1 copy): > gift recipient <name>'s card is sealed: take the md1 copy and any mk1 plate loose in that gift recipient's kit into your keeping at once; … (§5c *Kits by role*; §6 *Upgrade and old md1 copies*) **Retired (E63, gift excision).**
- **W14S2-W60** (`upgrade`, an executor-mode gift recipient's md1 copy): > gift recipient <name>'s card is with executor <helper>: take the md1 copy and any mk1 plate loose in that gift recipient's kit into your keeping at once; … (§5c *Kits by role*; §6 *Upgrade and old md1 copies*) **Retired (E63, gift excision).**
- **W14S2-W61** (the refuges block, a path's <who> with required seats): > <required> with <r> of <others> (§5c *The refuges in the kit notes*)
- **W14S2-W62** (the refuges block, any other path's <who>): > @<i> (<holders>), … and @<l> (<holders>), at least <m> of them as its script requires (the alone-spend table below gives who signs it with whom) (§5c *The refuges in the kit notes*)
- **W14S2-W63** (the extra-plate check on a card whose only seed is L, its plate line and closing-checklist item): > run `mr verify MR1_CARD --network <net> --keys "EXTRA_PLATE_1" "EXTRA_PLATE_2"` before storing them (EXTRA_PLATE_1, EXTRA_PLATE_2 and so on: one quoted value for each extra plate), and check each seat it prints against the plate's label (§5c *Extra plates*; review r3, pre-existing)

### Gift excision (E63; 12 wordings, GX-W1 to GX-W12; one line each)

Spec PR 138 (branch `spec/gift-excision`, spec §14, errata E63; the architect's rulings D1, D2, D3 and D5 give the texts), auto-approved as the 2026-10-14 ruling gives every spec's wordings; same line format as W-14 stage 2. These replace the W14S2 lines marked retired above. No wording issue is open (Part B unchanged).

- **GX-W1** (W-LOUD's refusal, why; replaces W14S2-W20): > why: funds in a refuge its creator can never spend are out of the creator's reach for good (§5c *A refuge the creator holds no seat of*) **Retired (E67, FIXED excision).**
- **GX-W2** (help, `--accept-creator-cannot-spend`; replaces W14S2-W51): > Accept a refuge that the creator holds no seat of and can regrow no spending path of: its funds are out of the creator's reach for good (§11.2 *Help lines*) **Retired (E67, FIXED excision).**
- **GX-W3** (every preset run, and the unknown-preset refusal after the menu; replaces W14S2-W55): > privacy: every preset's lock is `after(1260000)` plus a multiple of Δ (52,560 blocks unless `--delta-blocks` is given), and heir 1's lock `older(65535)`, so a spend that reveals the script marks the wallet as a Refugium preset and gives its epoch; for no shared mark, write the same template with another deadline in place of the preset (§7 `create` *Privacy*)
- **GX-W4** (the kit notes' FIXED item): > refuge <k> is fixed: no routine rollover. Leave other unspent outputs at their intended epoch. Any change kept in this refuge stays at the source member's epoch and policy. Ordinary payments and recovery from compromise are still possible (§7a). (§7a *FIXED and ETERNAL advice*) **Retired (E67, FIXED excision).**
- **GX-W5** (an unknown role, the non-positional form): > unknown role `<role>` (creator, heir, cosigner, executor or helper) (§5c *Role grammar and refusal order*)
- **GX-W6** (`create`, `upgrade`, an unknown `--role` token; replaces W14S2-W1): > `--role` value <n>: unknown role (creator, heir, cosigner, executor or helper); write `--role NAME=ROLE[:LETTERS]` (§5c *Role grammar and refusal order*)
- **GX-W7** (no `--role` at all; replaces W14S2-W6): > <verb> needs a --role per participant: NAME=creator|heir|cosigner|executor:SEEDS, NAME=creator, NAME=executor or NAME=helper (§11.2 *Help lines*)
- **GX-W8** (T6's no-role form, changed part; replaces W14S2-W42): > a root makes only the creator's and the heirs' seeds (§5c *Root mode* T6)
- **GX-W9** (`--heir-card`, a value naming no heir role; replaces W14S2-W13): > …: names no heir role (heir roles: <names>); with no heir role, the parenthesis reads "(the run declares no heir role)" (§5c *Heir card modes*)
- **GX-W10** (the re-mint item; replaces W14S2-W17): > an heir role not named is sealed (§7 `create`, the re-mint item)
- **GX-W11** (help, `--role`; replaces W14S2-W49): > A participant: `<name>=creator|heir|cosigner|executor:<seeds>`, `<name>=creator`, `<name>=executor` or `<name>=helper`; one per participant and role (§11.2 *Help lines*)
- **GX-W12** (help, `--heir-card` and `--template-preset`; replace W14S2-W50 and W14S2-W52): > An heir role's card mode, one per name: `<name>=sealed|executor:<helper>|open` (default `sealed`: the card and the kit's mk1 plates in a tamper-evident bag in the kit) / A template preset instead of a template: owner-heir, 2of3-heir, 3of5-2heirs, or any of them with `-tr` (taproot under `UNSPENDABLE(liana)`) (§11.2 *Help lines*)

### FIXED excision (E67; 6 wordings, FX-W1 to FX-W6; one line each)

Spec PR 142 (branch `spec/fixed-excision`, spec §15, errata E67; the owner's rulings W54 and W70 and the architect's answers give the texts), auto-approved as the 2026-10-14 ruling gives every spec's wordings; same line format as W-14 stage 2. §15 item 8 retires W14S2-W27, W14S2-W32 and GX-W4 (marked above); W14S2-W21, W14S2-W22 and GX-W2 print no more (the flag is gone). No wording issue is open (Part B unchanged).

- **FX-W1** (W-LOUD's refusal, why; supersedes GX-W1): > why: there is no legitimate use for a refuge its creator can never spend, so this refusal has no override; if the aim is cheaper spending for an heir, have the heir sweep the funds to a cheaper wallet when their path unlocks (§5c *A refuge the creator holds no seat of*)
- **FX-W2** (no creator role; supersedes W14S2-W5): > no role is the creator: add `--role NAME=creator:LETTERS`, or, when `--root` or `--root-letters` lets the creator regrow a spending path of every refuge, `--role NAME=creator` (§5c *A refuge the creator holds no seat of*)
- **FX-W3** (`--role <name>=creator:`; supersedes W14S2-W4): > role <name>=creator: a trailing `:` with no letters: write `<name>=creator:LETTERS` for the seeds <name>'s kit holds, or, when `--root` or `--root-letters` lets <name> regrow a spending path of every refuge, `<name>=creator` (§5c *A refuge the creator holds no seat of*)
- **FX-W4** (the creator's name with another token; supersedes W14S2-W12): > role <name>=<role>: <name> is the creator, and the creator holds no other role: give <name> one `--role` value, `<name>=creator:LETTERS` with every seed <name>'s kit holds, or, when `--root` or `--root-letters` lets <name> regrow a spending path of every refuge, `<name>=creator` (§5c *One person, several roles*)
- **FX-W5** (`--shapes`, a `fixed` line; supersedes W14S2-W27): > `--shapes` line <n> (block <b>): `fixed` is not a block key: template, preset, slots, epochs, delta-blocks, delta-seconds, anchor-height, anchor-time, own-wallet, name (§7 `create` *Refuge names*)
- **FX-W6** (help, `--shapes`; supersedes W14S2-W53): > The card's shapes, one block per shape (`template` in card seats or `preset`, `slots`, `epochs`, `delta-*`, `anchor-*`, `own-wallet`, `name`; blocks separated by an empty line), in place of the template and its table flags (§11.2 *Help lines*)

### W-14 stage 2 S4 plan (1 wording, S4P-W1; one line each)

refugium-wallet PR 70 (branch `plan/w14s2-s4`, plan review r1 I-5, erratum S4-E1 to the S4 spec), auto-approved as the 2026-10-14 ruling gives every spec's wordings; same line format as W-14 stage 2. FOLLOWUPS slug (refugium-wallet): `s4-plan-r1-i5-gate13-wording`.

- **S4P-W1** (Create step 3, gate item 13, more than 32 seats): > This card needs <n> seats, and one card holds at most 32: put fewer people on one refuge's spending paths, or remove a person at step 2. (S4 spec step 3 gate item 13)

### W-14 stage 2 S4 close (6 wordings, S4C-W1 to S4C-W6; one line each)

rw design/FIX_w14s2_s4_close.md item 7 (c11, rw main 7b04188d), auto-approved as the 2026-10-14 ruling gives every spec's wordings; same line format as W-14 stage 2 and S4P-W1. Each name is the spoken name only; nothing visible changes.

- **S4C-W1** (Create, a spending path row's Edit button, spoken): > Edit spending path <j> of <refuge name> (FIX_w14s2_s4_close.md item 7, c11)
- **S4C-W2** (Create, a spending path row's Remove button, spoken): > Remove spending path <j> of <refuge name> (FIX_w14s2_s4_close.md item 7, c11)
- **S4C-W3** (Create, a Decaying multisig's first stepper, its fewer button, spoken): > Fewer keys at first (FIX_w14s2_s4_close.md item 7, c11)
- **S4C-W4** (Create, a Decaying multisig's first stepper, its more button, spoken): > More keys at first (FIX_w14s2_s4_close.md item 7, c11)
- **S4C-W5** (Create, a Decaying multisig's second stepper, its fewer button, spoken): > Fewer keys after the wait (FIX_w14s2_s4_close.md item 7, c11)
- **S4C-W6** (Create, a Decaying multisig's second stepper, its more button, spoken): > More keys after the wait (FIX_w14s2_s4_close.md item 7, c11)

### W-14 stage 2 S6 (5 wordings, S6-W1 to S6-W5; one line each)

refugium-wallet `design/SPEC_w14s2_s6_kits.md` (rw origin/main 9565dc06), §S6-12 item 5 and rw FOLLOWUPS `s6-wording-review` (auto-approved, Brian 2026-10-14); same line format as W-14 stage 2 and S4C. S6-W1, S6-W2 and S6-W5 are PROVISIONAL as the spec says (§S6-3, §S6-6). Also on the list as drafted text: K3's line placement on the Creator's kit card (§S6-4, PROVISIONAL layout).

- **S6-W1** (Create step 6, whole-file Save's saved state, S6-T5; PROVISIONAL): > Saved. Save again… (S6 spec §S6-6)
- **S6-W2** (Create step 6, per-kit Save's saved state, S6-T7; PROVISIONAL): > Saved. Save again (S6 spec §S6-6)
- **S6-W3** (Create step 6, per-kit Save's file names): > `kit-notes-<set id>-<token>.txt` and `kit-notes-<set id>-<token>-<role>.txt` (S6 spec §S6-6)
- **S6-W4** (Create step 6, per-kit Save's button, S6-T6, Brian's words, walk K5): > Save this kit's notes (S6 spec §S6-6); it opens a dialog yet carries no "…", unlike "Save as text file…"
- **S6-W5** (Create step 6, the two-kit no-card line; PROVISIONAL): > … in <the Executor row's title>'s kit (Executor). (S6 spec §S6-3, S6-E7; the full line reads "The card and this heir's key plates are in <the Executor row's title>'s kit (Executor).")

### FIX_xr_held_value_position (1 wording, XRHV-W1; one line each)

- **XRHV-W1** (`lost-or-stolen` step 2, a bad `--held` value, usage, exit 2; replaces J3-W8's successor at L1556, whose "mr1…" rule is removed; the owner's ruling, `agent-reports/xr-grade-mr.md` §5 Q1; auto-approved): > `--held` value <k> (not echoed): give the seats whose seeds you hold, as `--held @0,@2`, or `--held none`; `--held` reads every value up to the next flag, so give the card's strings and the items before it (spec §5f step 2)

### mr-gui design boards 2026-11-18 (95 wordings, BD-W1 to BD-W95; one line each)

Holder-facing wordings drawn on the mr-gui design boards of 2026-11-18 (canvas https://claude.ai/artifact/W2PA3Xy4LikEyE93VHZnPt, v11): `VariantsRuledV2.dc.html` (the stacked-variants dashboard, wallet list, wallet screens, Receive consent step), `VariantHiddenRuled.dc.html` (the hidden-but-counted version: hover card, wallet screen, move confirm and signing card) and `HoverDefsRuledV2.dc.html` (definition cards, Settings, turn-off modal, explainer line), all under `/scratch/cache/design-synth2/out-ruled-2-6/`. Rulings: Brian 2026-11-18 (V2-Q2 to V2-Q11, ruled-boards Q2 "consent-step wording as drawn -> WORDING_REVIEW", Q8 "move-confirm and signing card as drawn -> WORDING_REVIEW", backlog 6 Q5 to Q12); the move-to-main button label is RULED "Move them into the main wallet" (V2-Q3), not the drawn placeholder. Status of each: auto-approved (Brian's rule 2026-10-14) and PROVISIONAL: drawn on design boards, no spec yet. The definite-words rule of 2026-11-18 applies (no may/maybe/might/could); the screen text drawn on these three boards holds none of them (board notes do, and are not listed). Text keeps the boards' placeholders ([DATE], [KEYS], [HEIGHT], [FEE], [DEVICE], [ADDRESS]). A V3 redraw (the second reorder case and the warn-only receive) will append more BD-W rows.


- **BD-W1** (frame 1, stacked cell's hover card, first line; V2-Q2 above the cell on the last row; VariantsRuledV2): > Epoch I (epoch 1 in mr)
- **BD-W2** (frame 1, hover card, count line; VariantsRuledV2): > 1.00 BTC in 3 of this cell's 17 wallets.
- **BD-W3** (frame 1, hover card, wallet rows; VariantsRuledV2): > Main wallet; Variant 1, 6-month wait; Variant 15, no wait (each with its amount and tag; naming ruling 2026-11-18)
- **BD-W4** (frame 1, hover card, open-to-heir line; VariantsRuledV2): > 0.10 BTC of it is open to your heirs now.
- **BD-W5** (frame 1, hover card, ring line; VariantsRuledV2): > The ring and the dot follow Variant 15's coins, because they open first.
- **BD-W6** (frame 1, hover card, last line; VariantsRuledV2): > Click to open the list.
- **BD-W7** (frame 1, key line for the layers chip; VariantsRuledV2): > Card edges and a layers chip with a number: more than one wallet in this cell holds coins. The ring and the dot follow whichever coins open first. Click the cell to see each wallet
- **BD-W8** (frame 2, wallet list, title; VariantsRuledV2): > Rainy-day refuge, Epoch I
- **BD-W9** (frame 2, wallet list, row detail for the main wallet; VariantsRuledV2): > 1 of 12 months left
- **BD-W10** (frame 2, wallet list, row detail for a variant; VariantsRuledV2): > 4 of 6 months left
- **BD-W11** (frame 2, wallet list, row detail for the open variant; VariantsRuledV2): > Open now: your heirs can spend these coins
- **BD-W12** (frame 2, wallet list, folded line; VariantsRuledV2): > 14 variants hold no coins
- **BD-W13** (frame 2, wallet list, fold button; VariantsRuledV2): > Show all 17
- **BD-W14** (frame 3, Main wallet screen, wallet strip heading; VariantsRuledV2): > This cell, 3 wallets
- **BD-W15** (frame 3, wallet screen, folded card; VariantsRuledV2): > 14 hold no coins
- **BD-W16** (frame 3, Main wallet screen, Refresh the wait description (main form; P14 ruled the label); VariantsRuledV2): > Your coins stay in this wallet and its 12-month wait starts again.
- **BD-W17** (frame 3, Main wallet screen, Move forward description (main form); VariantsRuledV2): > Your coins go to Epoch II (epoch 2 in mr), a new wallet with its own wait.
- **BD-W18** (frames 3-7, wallet screen, line under the action descriptions; VariantsRuledV2): > Each shows you the change, the fee and the signing step before anything happens.
- **BD-W19** (frame 4, Variant 1 screen, Refresh the wait description (variant form); VariantsRuledV2): > Variant 1's coins stay in Variant 1 and its 6-month wait starts again.
- **BD-W20** (frame 4, Variant 1 screen, Move forward description (variant form; V2-Q4 same variant of the next epoch); VariantsRuledV2): > Variant 1's coins go to Variant 1, 6-month wait, of Epoch II (epoch 2 in mr), with its own wait.
- **BD-W21** (frame 4, Variant 1 screen, move-to-main button; label RULED V2-Q3 (Brian 2026-11-18), the board draws the placeholder [Move them into this wallet]; VariantsRuledV2): > Move them into the main wallet
- **BD-W22** (frame 4, Variant 1 screen, move-to-main description (the amount is drawn as 0.30 BTC); VariantsRuledV2): > Variant 1's 0.30 BTC go into the Main wallet of Epoch I and start its full 12-month wait.
- **BD-W23** (frame 4, Receive here panel before consent, first line (V2-Q4); VariantsRuledV2): > Press Receive to get an address for this wallet.
- **BD-W24** (frame 4, Receive here panel before consent, second line (V2-Q4); VariantsRuledV2): > Refugium asks for your consent first, every time you press Receive here.
- **BD-W25** (frame 5, consent step, title (Q2 as drawn); VariantsRuledV2): > Receive into Variant 1, 6-month wait
- **BD-W26** (frame 5, consent step, warning sentences (reorder only); VariantsRuledV2): > For coins you receive here, the [KEYS] path opens before the [KEYS] path: the reverse of the order your plan put them in. The [KEYS] path can spend these coins first.
- **BD-W27** (frame 5, consent step, lead line, one consent (Q3, Q5); VariantsRuledV2): > Tick the line to show the address. Refugium asks the one consent mr asks for this wallet.
- **BD-W28** (frame 5, consent step, tick line for --reorder-slot; VariantsRuledV2): > I understand these coins can be spent before the path my plan put first.
- **BD-W29** (frame 5, consent step, mr text under the tick, --reorder-slot; VariantsRuledV2): > mr --reorder-slot: a path that opens before the one that opened first at slot 0 can spend the funds before the path the template put first
- **BD-W30** (frame 5, consent step, mr text, hand-out inversion now; VariantsRuledV2): > mr at hand-out: the order of paths is already inverted for a deposit now: the [KEYS] path opens before the [KEYS] path
- **BD-W31** (frames 5-6, consent step, buttons; VariantsRuledV2): > Cancel; Show the address
- **BD-W32** (frame 5, note on remembering (Q4); VariantsRuledV2): > The tick is not kept: every Receive on this wallet asks again.
- **BD-W33** (frame 6, Variant 15 screen, Open tag detail; VariantsRuledV2): > Variant 15 has no wait. Its coins are open to your heirs now, and so are any coins you receive here.
- **BD-W34** (frame 6, Variant 15 screen, deposit-wait line; VariantsRuledV2): > Every deposit into Variant 15 is open to your heirs as soon as it arrives.
- **BD-W35** (frame 6, Variant 15 screen, time-line line; VariantsRuledV2): > No wait runs here: there is nothing to draw on this time line.
- **BD-W36** (frame 6, Variant 15 screen, Epoch line; VariantsRuledV2): > Epoch I (epoch 1 in mr) · no wait: open to your heirs as soon as coins arrive
- **BD-W37** (frame 6, Variant 15 screen, Refresh the wait, switched off, its reason (V2-Q5); VariantsRuledV2): > Variant 15 has no wait, so there is no wait to start again.
- **BD-W38** (frame 6, Variant 15 screen, Move forward description; VariantsRuledV2): > Variant 15's coins go to Variant 15, no wait, of Epoch II (epoch 2 in mr).
- **BD-W39** (frame 6, Variant 15 screen, move-to-main description (amount drawn as 0.10 BTC); VariantsRuledV2): > Variant 15's 0.10 BTC go into the Main wallet of Epoch I and start its full 12-month wait.
- **BD-W40** (frame 6, consent step, title; VariantsRuledV2): > Receive into Variant 15, no wait
- **BD-W41** (frame 6, consent step, warning sentences (open and reorder); VariantsRuledV2): > Coins you receive here are open to your heirs as soon as they arrive. They skip the 12-month wait your main wallet has, and they can be spent before your main wallet's coins.
- **BD-W42** (frame 6, consent step, lead line, several consents (Q3); VariantsRuledV2): > Tick each line to show the address. Refugium asks the same consents mr asks for this wallet.
- **BD-W43** (frame 6, consent step, tick line for --open-slot; VariantsRuledV2): > I understand a key can spend these coins sooner than my refuge's plan allows.
- **BD-W44** (frame 6, consent step, mr text, --open-slot; VariantsRuledV2): > mr --open-slot: in an open member some key can spend sooner than the template allows
- **BD-W45** (frame 6, consent step, tick line for --reorder-slot (same as frame 5); VariantsRuledV2): > I understand these coins can be spent before the path my plan put first.
- **BD-W46** (frame 6, consent step, mr text, --reorder-slot (same as frame 5); VariantsRuledV2): > mr --reorder-slot: a path that opens before the one that opened first at slot 0 can spend the funds before the path the template put first
- **BD-W47** (frame 7, address panel heading; VariantsRuledV2): > Next address, shown after your consent
- **BD-W48** (frame 7, address panel, warning line beside the address; VariantsRuledV2): > Open to your heirs as soon as coins arrive.
- **BD-W49** (frame 7, address panel, stay line (V2-Q11); VariantsRuledV2): > This address shows until you leave this screen. The next Receive asks again.
- **BD-W50** (hover card on Epoch II, heading line; VariantHiddenRuled): > in this epoch of Rainy-day refuge:
- **BD-W51** (hover card, main wallet line; VariantHiddenRuled): > in the Main wallet, its oldest coins 5 of 12 months left
- **BD-W52** (hover card, variant line (the date follows); VariantHiddenRuled): > in Variant 1, 6-month wait: 3 of 6 months left, ends [DATE]. These open to your heirs first, so the ring and the dot follow them.
- **BD-W53** (hover card, hidden-share line; VariantHiddenRuled): > This version does not show variants. Their coins count in every total.
- **BD-W54** (hover card, last line; VariantHiddenRuled): > Click to open this wallet.
- **BD-W55** (key line for the layers mark; VariantHiddenRuled): > Includes coins in a variant wallet, which this version does not show. They count in every total, and the ring and the dot follow whichever coins open first
- **BD-W56** (main wallet screen, total line; VariantHiddenRuled): > in Epoch II with a variant
- **BD-W57** (main wallet screen, hidden-share heading; VariantHiddenRuled): > This epoch also holds
- **BD-W58** (main wallet screen, hidden-share line; VariantHiddenRuled): > 0.02 BTC in Variant 1, 6-month wait, which this version does not show
- **BD-W59** (main wallet screen, variant explanation (the date and the amount are drawn between the parts); VariantHiddenRuled): > A variant is a copy of this wallet with a different wait. This one waits 6 months, not 12: its coins have 3 of 6 months left and open to your heirs on [DATE], before any coins here. The dashboard counts them in Epoch II's 0.37 BTC.
- **BD-W60** (main wallet screen, move button; the board draws the placeholder [Move them into this wallet]; V2-Q3 ruled the label only for a variant's own button, see BD-WI3; VariantHiddenRuled): > [Move them into this wallet]
- **BD-W61** (main wallet screen, Refresh the wait description; VariantHiddenRuled): > Your coins stay in this wallet and the 12-month wait starts again.
- **BD-W62** (main wallet screen, Move forward description; VariantHiddenRuled): > Your coins go to Epoch III (epoch 3 in mr), a new wallet with its own wait.
- **BD-W63** (move confirm, step 1 title; VariantHiddenRuled): > Check the change
- **BD-W64** (move confirm, step labels; VariantHiddenRuled): > Check the change; Sign; Send
- **BD-W65** (move confirm, lead (Q8 as drawn); VariantHiddenRuled): > The 0.02 BTC in Variant 1, 6-month wait, moves into this Main wallet. You sign one transaction. After it, those coins wait this wallet's 12 months: they open to your heirs later than they would have.
- **BD-W66** (move confirm, panel headings; VariantHiddenRuled): > What changes; Before, in Variant 1; After, in the Main wallet
- **BD-W67** (move confirm, before and after lines; VariantHiddenRuled): > Opens in 3 months; A full 12-month wait; Epoch II
- **BD-W68** (move confirm, details rows; VariantHiddenRuled): > Coins moved, from Variant 1, 6-month wait; Network fee, paid from these coins; Arrives in the Main wallet; minus [FEE]; Their new wait ends; [DATE] · block [HEIGHT]
- **BD-W69** (move confirm, cell line; VariantHiddenRuled): > After this, the Epoch II cell follows the Main wallet: 5 of 12 months left, no layers mark
- **BD-W70** (move confirm, signing card, heading; VariantHiddenRuled): > Signing
- **BD-W71** (move confirm, signing card, first paragraph; VariantHiddenRuled): > When you continue, you sign on [DEVICE]. The coins leave Variant 1, so this computer's wallet needs Variant 1's descriptor: Refugium adds it from your seed phrases and card.
- **BD-W72** (move confirm, signing card, policy paragraph; VariantHiddenRuled): > If [DEVICE] has not seen Variant 1's spending policy, it asks you to register it first. Check it on the device's screen.
- **BD-W73** (move confirm, signing card, send line; VariantHiddenRuled): > Nothing is sent until you have signed and then confirmed the send in step 3.
- **BD-W74** (move confirm, footer line; VariantHiddenRuled): > Nothing changes until you sign.
- **BD-W75** (move confirm, buttons; VariantHiddenRuled): > Cancel; Continue
- **BD-W76** (definition card, label above the word; HoverDefsRuledV2): > Definition
- **BD-W77** (definition card for refuge, sentence (ruled 11-18, two-part text; wordsmithing pass still allowed); HoverDefsRuledV2): > A refuge is a main wallet and its time-shifted copies, all derived from the same seed phrases, so one backup covers them all.
- **BD-W78** (definition card, expander button (closed); HoverDefsRuledV2): > More
- **BD-W79** (definition card, More text; HoverDefsRuledV2): > Each copy has its own keys and time locks: later dates each epoch, shorter or split waits for variants. The backup is your seed phrases plus your card.
- **BD-W80** (definition card, expander button (open; V2-Q9); HoverDefsRuledV2): > Less
- **BD-W81** (definition card, source line (Q11); HoverDefsRuledV2): > From the Refugium glossary, refuge.
- **BD-W82** (definition card, setting link; HoverDefsRuledV2): > Turn definitions off in Settings
- **BD-W83** (Settings screen, title and menu item; HoverDefsRuledV2): > Settings
- **BD-W84** (Settings screen, section heading; HoverDefsRuledV2): > Help while you learn
- **BD-W85** (Settings screen, switch label; HoverDefsRuledV2): > Show definitions of Refugium words
- **BD-W86** (Settings screen, switch help line; HoverDefsRuledV2): > Words such as refuge carry a dotted underline. Point at one, or tab to it, to see what it means.
- **BD-W87** (Settings screen, switch states; HoverDefsRuledV2): > On; Off
- **BD-W88** (Settings screen, scope line (Q9); HoverDefsRuledV2): > Kept on this computer, for every Refugium you open here. Never on a card or a backup.
- **BD-W89** (turn-off modal, title; HoverDefsRuledV2): > Definitions are off
- **BD-W90** (turn-off modal, body; HoverDefsRuledV2): > Words such as refuge no longer show what they mean when you point at them or tab to them.
- **BD-W91** (turn-off modal, steps heading; HoverDefsRuledV2): > To turn them back on
- **BD-W92** (turn-off modal, step 1; HoverDefsRuledV2): > Choose Settings in the menu on the left.
- **BD-W93** (turn-off modal, step 2; HoverDefsRuledV2): > Under Help while you learn, turn on Show definitions of Refugium words.
- **BD-W94** (turn-off modal, buttons; HoverDefsRuledV2): > Turn them back on; Keep them off
- **BD-W95** (How Refugium works explainer, turn-back-on line (Q6); HoverDefsRuledV2): > Turned off the definitions of Refugium words? Turn them back on in Settings, under Help while you learn.

## Part B. Wording issues from the J1 and J2 review rounds (open)

Open or deferred items about wording (wrong, ambiguous, unclear, inconsistent, or a suggested rewording) from the J1 and J2 spec reviews, consensus/architect rounds and folds. Already folded or closed items, TRACE-row text, and behaviour issues are not listed; they stay in their FOLLOWUPS entries, whose statuses are unchanged. Reviewer text is quoted verbatim; "none" means the reviewer gave no replacement text. Locations are SPEC lines at head. Source slugs are FOLLOWUPS entries, `rN` reports are in `design/agent-reports/`.

### J1

#### WI-1
- Spec: J1. Location: L21405, L21417 (the orders: "run `mr verify --digest <d>` ..."); L21117, L21139, L21216 (the same command named as having "passed").
- Issue: the orders say "run `mr verify --digest <d>`", which as printed is a usage error (`<mr1>...` required).
- Suggested: Print "`mr verify <card strings> --network <net> --digest <d>`".
- Source: `fold-j1-spec-r1.md` M-1; FOLLOWUPS `mr-fold-j1-spec-r1-deferred-minors` M-1 (also noted in `fold-j1-spec-r4.md`, check 1).

#### WI-2
- Spec: J1. Location: AT80, seatless form, L20692-20696 ("AT16's list form follows on its own line").
- Issue: AT80's seatless form ends with AT16's list even when no letter is fresh (the list is empty).
- Suggested: "say so, or print AT17's sentence there."
- Source: `fold-j1-spec-r1.md` M-2; FOLLOWUPS `mr-fold-j1-spec-r1-deferred-minors` M-2.

#### WI-3
- Spec: J1. Location: L20379 ("give `--room` (16 keeps the default room)"); Q6 remedy L20403-20404; carry-over flags remedy L20428-20431; AT84 remedy L20730-20733; AT74 L20873 ("(`--supersedes ... --room`)").
- Issue: "`--room`" is printed without its value; followed literally, the remedy meets the room-without-`--shapes` refusal, and `--room --shapes f` is a clap usage error.
- Suggested: r1: "Name `--shapes <file>` in both"; r2: Print "`--room 16`".
- Source: `fold-j1-spec-r1.md` M-9; `fold-j1-spec-r2.md` M-9; FOLLOWUPS `mr-fold-j1-spec-r1-deferred-minors` M-9, `mr-fold-j1-spec-r2-deferred-minors` M-9.

#### WI-4
- Spec: J1. Location: L20370 ("(`--room`, default 16)").
- Issue: `--room` takes a value and is what makes a room successor, so "default" reads as optional.
- Suggested: Say "`--room n`, 16 keeping the default room".
- Source: `fold-j1-spec-r1.md` N-1; FOLLOWUPS `mr-fold-j1-spec-r1-deferred-minors` N-1.

#### WI-5
- Spec: J1. Location: AT12 replaced line, L21053.
- Issue: AT12's "your seed still spends card <d old>'s funds" prints for a plate as well (an heir's round-0 plate verifying a room successor).
- Suggested: Say "your seed or plate".
- Source: `fold-j1-spec-r2.md` M-10; FOLLOWUPS `mr-fold-j1-spec-r2-deferred-minors` M-10 (re-graded Minor in `fold-j1-spec-r4.md`, check 5).

#### WI-6
- Spec: J1. Location: AT4 L21142-21146 and AT5 L21172-21176 (`--seeds "KIT_SEEDS"`).
- Issue: `--seeds "KIT_SEEDS"` wraps a several-value placeholder in one pair of quotes, while its gloss says "one quoted value each".
- Suggested: none.
- Source: `fold-j1-spec-r2.md` N-2; FOLLOWUPS `mr-fold-j1-spec-r2-deferred-minors` N-2.

#### WI-7
- Spec: J1. Location: AT4, L21141-21152 (AT5 has the clause at L21181).
- Issue: AT4 has no "leaving `--seeds "KIT_SEEDS"` out when no seed is given", as AT5 has; at a kit holding no seed, `--seeds` with no value is clap's exit 2.
- Suggested: none (the clause AT5 uses: "leaving `--seeds "KIT_SEEDS"` out when no seed is given").
- Source: `fold-j1-r2-consensus-text.md` R2C-1; `fold-j1-r2-consensus-ratify.md` (deferred Minor); FOLLOWUPS `mr-fold-j1-spec-r2-deferred-minors` R2C-1.

#### WI-8
- Spec: J1. Location: sealed heir's bag label, L15667 and L15697 ("<m> mk1 plates"), and the "mk1 plates above" reference.
- Issue: a sealed heir's bag label ("and <n> mk1 plates") and "the mk1 plates above" do not say whether the new-kit part's plates are counted.
- Suggested: none.
- Source: `fold-j1-r2-consensus-text.md` R2C-2; `fold-j1-r2-consensus-opus-on-fable.md` (Residuals); FOLLOWUPS `mr-fold-j1-spec-r2-deferred-minors` R2C-2.

#### WI-9
- Spec: J1. Location: AT10 text, L20946-20949 ("it was minted for the parent card; give the parent card with `--card`").
- Issue: for a failing plate at a new seat the text says "minted for the parent card; give the parent card"; the rerun with `--card` then meets §2's stub check, which converges (the r4 case table calls the text "misleading").
- Suggested: none.
- Source: `fold-j1-spec-r4.md` M-6; FOLLOWUPS `mr-fold-j1-spec-r4-deferred-minors` r4 M-6.

#### WI-10
- Spec: J1. Location: AT53, "with every card in this kit as `--card`", L21449; L21531.
- Issue: a kit that holds another set's `mr1` bundle card meets the not-linked refusal "... ask the sender" when told to give every card in the kit as `--card`.
- Suggested: none.
- Source: `fold-j1-spec-r4.md` M-9; FOLLOWUPS `mr-fold-j1-spec-r4-deferred-minors` r4 M-9.

#### WI-11
- Spec: J1. Location: the co-signer page, L21534 ("those this kit holds").
- Issue: "those this kit holds" on a page that says "your kit" elsewhere.
- Suggested: none.
- Source: `fold-j1-spec-r4.md` N-1; FOLLOWUPS `mr-fold-j1-spec-r4-deferred-minors` r4 N-1.

#### WI-12
- Spec: J1. Location: L20324 ("`create --addendum-to` and the kit texts are unchanged.").
- Issue: the same fold changed AT53's print rule and gloss and the addendum check line, so "the kit texts are unchanged" is not accurate.
- Suggested: Read it as "(c) changes no kit text", or say so.
- Source: `fold-j1-spec-r5.md` M-2; FOLLOWUPS `mr-fold-j1-spec-r4-deferred-minors` r5 M-2.

#### WI-13
- Spec: J1. Location: AT53 sentence, L21476-21477 ("only a value of the new card confirms the holder's seed at a seat the new card uses").
- Issue: a record or plate given at that seat also confirms it. Imprecise, not wrong in effect.
- Suggested: none.
- Source: `fold-j1-spec-r5.md` M-4; FOLLOWUPS `mr-fold-j1-spec-r4-deferred-minors` r5 M-4.

#### WI-14
- Spec: J1. Location: co-signer page L21546 ("keep the older card too") against the kit notes' AT53 L21464 ("keep this card too").
- Issue: the page and the kit notes differ; deliberate but unremarked.
- Suggested: Note it beside I-1's fix so the pages script is not "corrected" to match.
- Source: `fold-j1-spec-r5.md` N-2; FOLLOWUPS `mr-fold-j1-spec-r4-deferred-minors` r5 N-2.

#### WI-15
- Spec: J1. Location: AT53 record clause, L21455-21458; "your kit" voice L21537-21540.
- Issue: where the new card's kit sheet gives a kit no `--seat-check` value, the clause asks for "your signer's" record at each of the holder's seats; at the hot seat that is the seed's key, not the hot child's, so AT53 fails as printed (exit 1). It also gives no pointer to the new sheet's "seat @<i> (letter <L>): origin path" line (r6 M-1). Open as a J1 plan must-decide (graded Important there); its status is unchanged.
- Suggested (reviewer's fix text, verbatim): Replace "your signer's `[fingerprint/path]xpub` record at the path of each of your seats that a shape of the new card uses (one quoted value each)," with "the `[fingerprint/path]xpub` record of each of your seats that a shape of the new card uses, at that seat's path on the new card (the "seat @<i> (letter <L>): origin path" line of that kit sheet): your signer's for a seat your seed fills, and the hot device's for the hot seat (one quoted value each),".
- Source: `fold-j1-spec-r6.md` I-1 and M-1; FOLLOWUPS `mr-fold-j1-r6-at53-hot-record`, `mr-fold-j1-spec-r4-deferred-minors` r6 M-1.

#### WI-16
- Spec: J1. Location: the addendum check line, L21487-21496 ("with every other card of this set in this kit as `--card`"); the order of an addition, L21406, L21418.
- Issue: "every other card of this set" relies on "set" meaning the chain, while the same kit notes say "set <set id>" for each card's own id. Read the other way, the run fails closed with AT10.
- Suggested: none.
- Source: `fold-j1-spec-r6.md` M-3; FOLLOWUPS `mr-fold-j1-spec-r4-deferred-minors` r6 M-3.

#### WI-17
- Spec: J1. Location: helper's AT53, L21471-21473 (and the record clause L21455-21458).
- Issue: the helper's AT53 keeps the record clause ("your seats"), although a helper has none. The spec drops the THEIR_SEEDS clause for a helper but not this one.
- Suggested: none.
- Source: `fold-j1-spec-r6.md` N-1; FOLLOWUPS `mr-fold-j1-spec-r4-deferred-minors` r6 N-1.

#### WI-18
- Spec: J1. Location: the THEIR_KIT_MK1_PLATES gloss, L21451-21458 and L21536-21540.
- Issue: the placeholder THEIR_KIT_MK1_PLATES now also carries records, which its name does not suggest.
- Suggested: none.
- Source: `fold-j1-spec-r6.md` N-2; FOLLOWUPS `mr-fold-j1-spec-r4-deferred-minors` r6 N-2.

### J2

#### WI-19
- Spec: J2. Location: AT74's x < y form, L20862-20875.
- Issue: J1 Q8's optional ending was not folded: chain check 3 refuses that successor with its own remedy (fails closed), but AT74 still names a room successor run it refuses.
- Suggested (from `mr-fold-j2-spec-carried`, verbatim): could end "; a room successor cannot absorb both, since each adds seat @<i>: start a new seed set, giving every card of this set as `--sibling`" in place of its last clause.
- Source: `fold-j2-open-consensus-text.md` F1; FOLLOWUPS `mr-fold-j2-open-deferred-minors` F1, `mr-fold-j2-spec-carried`.

#### WI-20
- Spec: J2. Location: `SeatMapDisagreesSeed` text for a root child, T10 area, L25348 (row `fj2_t10_own_key_seat_letter_check`).
- Issue: it names a root child with no `--seeds` position "seed 0" ("... but seed 0, which derives its key, has letter B"), a position the user never typed. Fails closed.
- Suggested: none.
- Source: `fold-j2-open-consensus-text.md` F5; FOLLOWUPS `mr-fold-j2-open-deferred-minors` F5.

#### WI-21
- Spec: J2. Location: AT23, L21981-21995 (J2-W5), the parenthesis "`--supersedes --root - --root-first-card --replace ...`".
- Issue: AT23's parenthesis omits the now-required `--root-letters`. Fails closed: the usage text names it.
- Suggested: none.
- Source: `fold-j2-spec-r1.md` M4; FOLLOWUPS `mr-fold-j2-spec-r1-deferred-minors` M4.

#### WI-22
- Spec: J2. Location: L21997 and L22244 ("argument parser conflict"); row `fj2_flag_root_letters_values`.
- Issue: "`--root-letters` without a later card" and "`--root-first-card` without `--root -`" are called argument parser conflicts with "clap's own conflict text", but clap reports a missing requirement there, not a conflict.
- Suggested: none.
- Source: `fold-j2-spec-r1.md` M5; FOLLOWUPS `mr-fold-j2-spec-r1-deferred-minors` M5.

#### WI-23
- Spec: J2. Location: §7 `mr child`, L27428 ("(**T17**; on a successor, AT27, §5e)").
- Issue: it omits the addendum case (N1).
- Suggested: none.
- Source: `fold-j2-spec-r1.md` M6; FOLLOWUPS `mr-fold-j2-spec-r1-deferred-minors` M6.

#### WI-24
- Spec: J2. Location: AT27, L22322-22330 (J2-W32), "replaced on this card" at L22326.
- Issue: AT27 prints "replaced on this card" also for a mask letter whose seat a room successor dropped (AT89). Not failed and not checked, so harmless.
- Suggested: none.
- Source: `fold-j2-spec-r1.md` M7; FOLLOWUPS `mr-fold-j2-spec-r1-deferred-minors` M7.

#### WI-25
- Spec: J2. Location: AT21 "Letters short", L22190-22193 (J2-W23).
- Issue: it prints AT17's "no letter is free for ..." when only A (which roots skip) is free, or when fewer letters are free than needed. The wording is inexact; fails closed.
- Suggested: none.
- Source: `fold-j2-spec-r1.md` M8; FOLLOWUPS `mr-fold-j2-spec-r1-deferred-minors` M8.

#### WI-26
- Spec: J2. Location: heir plate check, L22425-22442 (J2-W41): "in the closing checklist" (L22426) and "right after the order" (L22430).
- Issue: the heir plate check is placed "in the closing checklist" and also "right after the order of an addition or of a successor". The rows pin the second.
- Suggested: none.
- Source: `fold-j2-spec-r1.md` M9; FOLLOWUPS `mr-fold-j2-spec-r1-deferred-minors` M9.

#### WI-27
- Spec: J2. Location: AT26b, L21969-21975 (J2-W4), "every other seat is an ordinary seed to this run" at L21970.
- Issue: it is false for seats the new root fills (added seats).
- Suggested: none.
- Source: `fold-j2-spec-r1.md` M10; FOLLOWUPS `mr-fold-j2-spec-r1-deferred-minors` M10.

#### WI-28
- Spec: J2. Location: heir plate check command, L22433-22435 (`--keys "<NAME>_BAG_MK1_PLATES"`).
- Issue: `--keys "<NAME>_BAG_MK1_PLATES"` is one quoted value, but a `--keys` value is one key (`keys.rs:4`); a bag of several plates fails if filled as glossed. Pre-existing (fold I `error::heir_plate_check`).
- Suggested: none.
- Source: `fold-j2-spec-r1.md` M13; FOLLOWUPS `mr-fold-j2-spec-r1-deferred-minors` M13.
- Status: closed 2026-10-16: re-graded Important by the J2 plan and fixed by its spec erratum (J2-PLAN-OPEN Q2 = B; FOLLOWUPS `mr-fold-j2-plan-q2-heir-bag-plates`; the new wording is J2-W65)

#### WI-29
- Spec: J2. Location: AT21 line, L22116-22131 (J2-W18).
- Issue: AT21's "root <n> ... every seat root <n> made" credits the old root's seats to the root given to the addendum run, which is wrong when that root is a fresh one (the design note's wording).
- Suggested: none.
- Source: `fold-j2-spec-r1.md` N2; FOLLOWUPS `mr-fold-j2-spec-r1-deferred-minors` N2.

#### WI-30
- Spec: J2. Location: AT29, L22283-22295 (J2-W30), "on no signer of yours".
- Issue: AT29 tells the creator that the hot parent's seat `@<p>` is "on no signer of yours" even when it is her own seat.
- Suggested: none.
- Source: `fold-j2-spec-r1.md` Design concerns (ungraded); FOLLOWUPS `mr-fold-j2-spec-r1-deferred-minors` (ungraded design concerns).

#### WI-31
- Spec: J2. Location: AT22 non-empty form, L22217-22221 (J2-W25): "replace every seat your old root made (<all root seats>)".
- Issue: may read as already done to a user whose other replacement was a privacy one. Fails closed, prints no command.
- Suggested: append " with a new letter" after the parenthesis, as the empty form has it.
- Source: `fold-j2-r1-open-architect-opus.md`, `fold-j2-r1-open-architect-fable.md` (m1); FOLLOWUPS `mr-fold-j2-r1-open-deferred-minors` m1.

#### WI-32
- Spec: J2. Location: AT28 and the rehearsal line, L22254-22270, L22303-22314 (J2-W28, J2-W31); the sentence "If a run fails, a key was exported with a passphrase ...".
- Issue: a user who runs AT28's or the rehearsal line's command with a root plate it does not name gets exit 1 (AT27) and reads "If a run fails, a key was exported with a passphrase ..."; on a later card a failure means the root plate, its passphrase or (two roots) the plate chosen, so the remedy loops. Fails closed.
- Suggested: none.
- Source: `fold-j2-r1-open-architect-*.md` (m2); `fold-j2-spec-r2.md` Design concerns (ungraded); FOLLOWUPS `mr-fold-j2-r1-open-deferred-minors` m2, `mr-fold-j2-spec-r2-deferred-minors` (ungraded design concerns).

#### WI-33
- Spec: J2. Location: AT22 empty form parenthesis, L22236-22244 (J2-W27).
- Issue: the parenthesis ("a seat replaced at its old letter keeps its seed; a co-signer's seat takes no root child") does not name a seed replacement at a letter no role lists, which also empties <replaced seats>; "this run gives the new root no seat" stays true.
- Suggested: none.
- Source: `fold-j2-r1-open-fold.md` (m3, fold author); FOLLOWUPS `mr-fold-j2-r1-open-deferred-minors` m3.

#### WI-34
- Spec: J2. Location: AT29, L22290-22291 (J2-W30): "take the root plate out".
- Issue: no root is named; with two roots the wrong plate gives AT20's usage refusal, whose way out ("make an ordinary seed ... add it with `mr create --addendum-to`") is advice for another moment. Fails closed.
- Suggested: none.
- Source: `fold-j2-spec-r2.md` M2; FOLLOWUPS `mr-fold-j2-spec-r2-deferred-minors` M2.

#### WI-35
- Spec: J2. Location: T10, L21911: "T10 (below) refuses it whenever a card it made a seat of is given".
- Issue: it overstates: on a `--supersedes --root -` run the old root is refused earlier by AT22 or T11m; T10's only reachable case is a first card given the old set as `--sibling`.
- Suggested: none.
- Source: `fold-j2-spec-r2.md` M3; FOLLOWUPS `mr-fold-j2-spec-r2-deferred-minors` M3.

#### WI-36
- Spec: J2. Location: AT21 "No seat for a new root" form, L22157-22160 (J2-W21), against the AT21 line L22116.
- Issue: in this form the line still opens "Either (1), ..." with no "(2)".
- Suggested: none.
- Source: `fold-j2-spec-r2.md` N1; FOLLOWUPS `mr-fold-j2-spec-r2-deferred-minors` N1.

#### WI-37
- Spec: J2. Location: AT22, L22217 and L22237 ("your old root's words").
- Issue: "your old root's words" is singular on a two-root set.
- Suggested: none.
- Source: `fold-j2-spec-r2.md` N3; FOLLOWUPS `mr-fold-j2-spec-r2-deferred-minors` N3.

#### WI-38
- Spec: J2. Location: AT22 non-empty form, first remedy, L22217-22221 (J2-W25): "Give <replaced seats> an ordinary seed with its own plate".
- Issue: it does not say to drop `--root -` and `--root-first-card`, as the empty form does. Followed alone, the run meets T11m or T20c with the root-refusal tail. Fails closed, prints no command.
- Suggested: none.
- Source: `fold-j2-spec-r3.md` M4; FOLLOWUPS `mr-fold-j2-spec-r3-deferred-minors` M4.

#### WI-39
- Spec: J2. Location: AT87c "or leave <L> out", L21950-21956 (J2-W3), against AT26b "stop and run `create` again with every letter of those lines", L21969-21975 (J2-W4).
- Issue: after a second new-root successor, with the retired card not given, the two conflict: the user is told to stop while leaving the letter out changes no seat. Safe but contradictory.
- Suggested: none.
- Source: `fold-j2-spec-r3.md` M6; FOLLOWUPS `mr-fold-j2-spec-r3-deferred-minors` M6.

#### WI-40
- Spec: J2. Location: "Adding a person" page, step 2, L22467-22481 (J2-W47): "run `mr create --addendum-to` without it".
- Issue: it lacks "with everything else the command takes", the phrase the "Replacing a seat" page carries since r2 M-H. Read in order, the user meets clap's missing `--shapes`, then step 4's addenda-answer refusal. Fails closed.
- Suggested: none (the phrase: "with everything else the command takes").
- Source: `fold-j2-spec-r3.md` M7; FOLLOWUPS `mr-fold-j2-spec-r3-deferred-minors` M7.

#### WI-41
- Spec: J2. Location: §5e item 9 of *What J2 changes in §5d*, L21846.
- Issue: "A card of this set is each card of this set's chain and each card the refused run was given" literally includes `--sibling` and `--bundle-card` cards of other sets; the printed clause rightly says "a card of this set".
- Suggested: Write "each card of this set's chain the refused run was given, retired cards included".
- Source: `fold-j2-spec-r4.md` N1; FOLLOWUPS `mr-fold-j2-spec-r4-deferred-minors` N1.

### J3

Wording issues the J3 spec author met while writing (no review round has run yet). Each is written in the SPEC as stated; the dedicated review decides it.

#### J3-WI1
- Spec: J3. Location: §5f *AT48* (J3-W52).
- Issue: the design note's AT48 lead "you hold no seed of the creator's: you cannot make a successor" can be false: `mr` knows no roles, and `create` takes keys the kit's plates give, so what the runner cannot do is sweep (review r1 N1). The spec writes "you cannot sweep <shape> now with the seeds you hold." under J3-OPEN Q2's option C; the owner's Q2 ruling decides the behaviour, this item only the words.
- Suggested: as written.
- Source: J3 author; design note AT48; review r1 N1.

#### J3-WI2
- Spec: J3. Location: §5f AT50 (J3-W60, J3-W61).
- Issue: the design note's AT50 "<L> now exists only on its holder's signer and plate: tell them" is true only when the root plate is gone and the holder keeps the seed's own ms1 plate; for an ordinary seed whose only plate is destroyed it names a plate that does not exist. The spec splits it: "… only on its holder's signer: tell them to engrave a plate now" (new) and the design note's text for the root case.
- Suggested: as written.
- Source: J3 author.

#### J3-WI3
- Spec: J3. Location: §5f AT42 (J3-W39).
- Issue: the design note's "If you are certain no one has it: " then per item; with several items "it" is ambiguous. The spec prints one line per item, "If you are certain no one has <what>: …".
- Suggested: as written.
- Source: J3 author.

#### J3-WI4
- Spec: J3. Location: §5f AT46's destroyed form.
- Issue: with no seat left only on signers it reads "seats none left only on signers", which is awkward.
- Suggested: "no seat left only on signers" for the empty list.
- Source: J3 author.

#### J3-WI5
- Spec: J3. Location: §5f AT45 (J3-W43).
- Issue: <date> is filled by `mr` from `--time` (the tip's median time past, which lags the clock by about an hour), as the design note's `<date>` convention requires; near midnight UTC the label can carry the previous day.
- Suggested: none (or DATE in capitals, filled by the user, as AT46 has it).
- Source: J3 author.

#### J3-WI6
- Spec: J3. Location: §5f, the triage's <what> words for `mk1@<i>`, `card` and `journal` (§5f *The triage*; J3-W42), and the verb's about line (J3-W1).
- Issue: the design note gives no <what> words for the privacy items, nor an about line for the verb; the author's "an mk1 plate of seat @<i>", "a card copy", "the journal" and "Say what to do when a plate, signer, card or root plate is lost, stolen or destroyed, from the cards alone" are new.
- Suggested: as written.
- Source: J3 author.

### W14S1

#### W14S1-WI1
- Spec: W-14 stage 1. Location: §5e AT87c (W14S1-W24, "or leave <L> out").
- Issue: with one `--root-letters` value per root, "leave <L> out" means editing that root's value; when <L> is the value's only letter the value empties and the parser refuses it (exit 2, it fails closed).
- Suggested: "or leave <L> out of its root's value".
- Source: spec review r1 M1 (`w14-stage1-spec-r1-deferred-minors`), re-parked by the stage 1 plan.

#### W14S1-WI2
- Spec: W-14 stage 1. Location: every stage-1 pointer (AT34, AT87, AT87c, the pages, the gone seat's <why>).
- Issue: each names only "the line \"later cards …\" in the kit notes of this set's newest card"; a holder with an older kit at hand is not told an older card's line may be short.
- Suggested: none (the newest card's line holds every root's value, step L).
- Source: spec review r1 M8, re-parked by the stage 1 plan.

#### W14S1-WI3
- Spec: W-14 stage 1. Location: §5c "The first sitting", its worked example.
- Issue: it prints a bare `mr child --network mainnet` beside step 3's `--letters LETTERS` form (the same words: a bare run prints every mask letter's).
- Suggested: add `--letters B,D` to the example.
- Source: spec review r2 N4, re-parked by the stage 1 plan.

#### W14S1-WI4
- Spec: W-14 stage 1. Location: G31 (W14S1-W26) and the later-card line (W14S1-W28).
- Issue: a lone `1:B,D` prints back as `--root-letters 1:B,D` (G31, part 1b) and as `--root-letters B,D` (the later-card line).
- Suggested: none (both forms are taken).
- Source: spec review r4 S3 N2, re-parked by the stage 1 plan.

#### W14S1-WI5
- Spec: W-14 stage 1. Location: AT31, printed right after the later-card line (W14S1-W28).
- Issue: AT31 also starts "later cards", so "the line \"later cards …\"" reads two lines; only the first holds flags.
- Suggested: name the line by its flags ("the line that ends `… --grown none`").
- Source: spec review r4 S3 N5, re-parked by the stage 1 plan.

### mr-gui design boards 2026-11-18

Wording issues met while listing the BD-W rows; no review has run on them. Each wording is listed as drawn; the dedicated review decides.

#### BD-WI1
- Spec: none (design boards). Location: Receive consent step on Variant 1 and Variant 15 (BD-W26, BD-W28, BD-W43, BD-W45).
- Issue: the holder lines say "your plan", "my plan" and "my refuge's plan" where the mr text beside them says "the template"; two words stand for one thing on one screen.
- Suggested: none (the holder word for mr's "template" is not decided).
- Source: BD-W listing, 2026-11-18.

#### BD-WI2
- Spec: none (design boards). Location: mr text under the tick lines (BD-W29, BD-W30, BD-W44, BD-W46).
- Issue: the quoted mr lines carry mr words a holder has not met: the flag names `--reorder-slot` and `--open-slot`, "slot 0", "an open member", "hand-out".
- Suggested: none (the boards keep mr's text verbatim by design; Q2 sent the wording here).
- Source: BD-W listing, 2026-11-18.

#### BD-WI3
- Spec: none (design boards). Location: the move button on the main wallet's screen in the hidden-but-counted version (BD-W60).
- Issue: V2-Q3 rules the label "Move them into the main wallet" for a variant's own button; the hidden board's button sits on the main wallet's screen, where it moves a variant's coins into this wallet, and is still the placeholder "[Move them into this wallet]". Whether the ruled label also covers it is not decided.
- Suggested: none.
- Source: BD-W listing, 2026-11-18.

#### BD-WI4
- Spec: none (design boards). Location: dashboard cells ("5 of 12 mo left") against list rows, hover cards and wallet screens ("1 of 12 months left").
- Issue: "mo left" and "months left" both appear for the same count.
- Suggested: none.
- Source: BD-W listing, 2026-11-18.

#### BD-WI5
- Spec: none (design boards). Location: the hover card hidden-share line, the key line and the wallet screen share line (BD-W53, BD-W55, BD-W58).
- Issue: "This version does not show variants" names the app's version, a word the holder has no other use for on these screens; the same boards' V2 version shows them.
- Suggested: none.
- Source: BD-W listing, 2026-11-18.

#### BD-WI3-RULED
- Ruled (Brian 2026-11-18): the Main wallet screen's move-in button in the hidden version (v1) reads "Move them into this wallet"; BD-W60's placeholder becomes the final label.
- Rules: BD-WI3 (above; BD-WI3 itself is left as written).

### mr-gui design boards 2026-11-18, V3 block (new wordings of VariantsRuledV3; 20 wordings, BD-W96 to BD-W115; one line each)

Placement: this block sits at the end of the file, not at the end of Part A, because the file is append-only and an insertion after BD-W95 would move existing lines. Only wordings new compared with VariantsRuledV2 are listed (drawn text with svg, style and script dropped, tags stripped, html-unescaped, compared line by line); wordings already listed as BD-W1 to BD-W95 are not repeated (the "Move them into the main wallet" button is BD-W21). Board notes are not holder text and are not listed. Brian ruled 2026-11-18 that v1 offers only mr's built-in variant set: rows tagged "(post-v1: custom variants)" are on V3 frame 6 (one-tick Receive on Variant 3) or frame 9 (warn-only Variant 4), which are out of v1, and are listed for the record.

- **BD-W96** (frame 5, Receive on Variant 1, consent step, new warning above the ticks; V3 open question 4, to this review; VariantsRuledV3): > Coins you receive here open to your heirs after a 6-month wait, sooner than the 12-month wait your main wallet has.
- **BD-W97** (frame 5, consent step, holder wording of the reorder line, V2-Q6 ruled as recommended; the same text is drawn on frame 6 (post-v1: custom variants) and beside the address on frame 9 (post-v1: custom variants); VariantsRuledV3): > Coins you receive here before [DATE] keep your plan's order. For coins received after [DATE], the [KEYS] path opens first.
- **BD-W98** (frame 5, consent step, mr text under the reorder tick; the same text is drawn on frame 6 (post-v1: custom variants) and frame 9 (post-v1: custom variants); VariantsRuledV3): > mr at hand-out: deposit before [DATE] or the order inverts
- **BD-W99** (frame 6, Variant 3 screen, header; VariantsRuledV3) (post-v1: custom variants): > Variant 3, 12-month wait; Epoch I (epoch 1 in mr) · opens after a 12-month wait; 0.00 BTC
- **BD-W100** (frame 6, Variant 3, tab strip and time-line state; VariantsRuledV3) (post-v1: custom variants): > 13 more hold no coins; no coins yet
- **BD-W101** (frame 6, Variant 3 screen, opening line (the date is drawn between the parts); VariantsRuledV3) (post-v1: custom variants): > Variant 3 holds no coins yet. Its [KEYS] path opens on [DATE], one epoch later than in your main wallet.
- **BD-W102** (frame 6, Variant 3 screen, deposit-wait line; VariantsRuledV3) (post-v1: custom variants): > Every deposit into Variant 3 starts its own 12-month wait, as in your main wallet.
- **BD-W103** (frame 6, Variant 3 screen, empty time line; VariantsRuledV3) (post-v1: custom variants): > No coins here yet: the time line fills when coins arrive.
- **BD-W104** (frame 6, Variant 3 screen, Refresh the wait, reason it is off; VariantsRuledV3) (post-v1: custom variants): > Variant 3 holds no coins, so there is no wait to start again.
- **BD-W105** (frame 6, Variant 3 screen, move buttons, reason they are off (shown twice); VariantsRuledV3) (post-v1: custom variants): > Variant 3 holds no coins to move.
- **BD-W106** (frame 6, Variant 3 screen, activity list, empty state; the same line is drawn on frame 9 (post-v1: custom variants); VariantsRuledV3) (post-v1: custom variants): > No activity yet.
- **BD-W107** (frame 6, Variant 3, consent step, title; VariantsRuledV3) (post-v1: custom variants): > Receive into Variant 3, 12-month wait
- **BD-W108** (frame 9, Variant 4 screen, header; VariantsRuledV3) (post-v1: custom variants): > Variant 4, 12-month wait; Epoch I (epoch 1 in mr) · opens after a 12-month wait; 0.00 BTC
- **BD-W109** (frame 9, Variant 4, tab strip and time-line state; VariantsRuledV3) (post-v1: custom variants): > 13 more hold no coins; no coins yet
- **BD-W110** (frame 9, Variant 4 screen, opening line (the date is drawn between the parts); VariantsRuledV3) (post-v1: custom variants): > Variant 4 holds no coins yet. Its [KEYS] path opens on [DATE], two epochs later than in your main wallet.
- **BD-W111** (frame 9, Variant 4 screen, deposit-wait line; VariantsRuledV3) (post-v1: custom variants): > Every deposit into Variant 4 starts its own 12-month wait, as in your main wallet.
- **BD-W112** (frame 9, Variant 4 screen, empty time line; VariantsRuledV3) (post-v1: custom variants): > No coins here yet: the time line fills when coins arrive.
- **BD-W113** (frame 9, Variant 4 screen, Refresh the wait, reason it is off; VariantsRuledV3) (post-v1: custom variants): > Variant 4 holds no coins, so there is no wait to start again.
- **BD-W114** (frame 9, Variant 4 screen, move buttons, reason they are off (shown twice); VariantsRuledV3) (post-v1: custom variants): > Variant 4 holds no coins to move.
- **BD-W115** (frame 9, Variant 4 screen, warning beside the address (no modal, no tick): BD-W97 and BD-W98 drawn together, the mr line under the holder wording; VariantsRuledV3) (post-v1: custom variants): > Coins you receive here before [DATE] keep your plan's order. For coins received after [DATE], the [KEYS] path opens first. mr at hand-out: deposit before [DATE] or the order inverts

### W2 hand-back and label fills (architect r3 I-6, Claude Opus 5.5 claude-opus-5-5, 2026-11-17; 12 wordings, W2-HB-04-F1 to F10, W2-L-02-F1 to F2; one line each)
- **W2-HB-04-F1** (mr-gui, W2-HB-04 `<what differs>`: the plan has root 1, the hand-back has no root block; SPEC_w2 §W2-17): > it has no root 1
- **W2-HB-04-F2** (mr-gui, W2-HB-04 `<what differs>`: the hand-back has a root block, the plan none; SPEC_w2 §W2-17): > it has a root 1, and the plan has none
- **W2-HB-04-F3** (mr-gui, W2-HB-04 `<what differs>`: root 1's `letters`; SPEC_w2 §W2-17): > root 1's letters differ
- **W2-HB-04-F4** (mr-gui, W2-HB-04 `<what differs>`: key count; SPEC_w2 §W2-17): > its number of keys is <n>, and the plan's is <m>
- **W2-HB-04-F5** (mr-gui, W2-HB-04 `<what differs>`: a key's person; SPEC_w2 §W2-17): > key <L>'s person differs
- **W2-HB-04-F6** (mr-gui, W2-HB-04 `<what differs>`: a key's role; SPEC_w2 §W2-17): > key <L>'s role differs
- **W2-HB-04-F7** (mr-gui, W2-HB-04 `<what differs>`: a lettered key's letter; SPEC_w2 §W2-17): > key <L>'s letter differs
- **W2-HB-04-F8** (mr-gui, W2-HB-04 `<what differs>`: a brought key read with another key's letter; SPEC_w2 §W2-17): > two keys have letter <L>
- **W2-HB-04-F9** (mr-gui, W2-HB-04 `<what differs>`: a key's record seats or paths; SPEC_w2 §W2-17): > key <L>'s seats or their paths differ
- **W2-HB-04-F10** (mr-gui, W2-HB-04 `<what differs>`: a hot block the plan lacks; SPEC_w2 §W2-17): > it has a phone wallet, and the plan has none
- **W2-L-02-F1** (mr-gui, W2-L-02 `<what differs>`: the label run's set id; SPEC_w2 §W2-17): > the set id differs
- **W2-L-02-F2** (mr-gui, W2-L-02 `<what differs>`: the first differing card string, from 1; SPEC_w2 §W2-17): > card string <n> differs

### mr-gui walk W3/W4 batch (architect, Claude Opus 5.5 claude-opus-5-5, 2026-11-17; 8 wordings, WK-W1 to WK-W8; one line each)
- **WK-W1** (mr-gui Restore step 6, wallet-file screen, under its first line; SPEC_ui §12.1 item 3 [W3b]): > Press 'Create the wallet' to create it in Bitcoin Core and start watching this Refugium. 'Back' creates nothing.
- **WK-W2** (mr-gui Restore step 6, under a disabled Continue; SPEC_ui §12.1 step 6 [W3b]): > Continue opens Balance once Bitcoin Core is watching this Refugium.
- **WK-W3** (mr-gui Restore step 6 at Watching, under the state's name; SPEC_ui §12.1 item 8 [W3d]): > This Refugium's watch wallet in Bitcoin Core holds <n> transactions. (0: "holds no transactions."; 1: "holds 1 transaction.")
- **WK-W4** (mr-gui Balance row and Send From item, the plain line; SPEC_ui §12.2 "Plain words" [W3e]): > <who>: <when> · <who>: <when> (who: Owner, Heir, Heir or emergency key, No key, <m>-of-<n>, numbered "Heir 1" when repeated)
- **WK-W5** (same, the when-words; [W3e]): > any time | from about <year>-<year> | from about <year> | after the year 9999 | from block <height> | from <YYYY-MM-DD> | about <days> after each deposit | <n> blocks after each deposit | <n> seconds after each deposit
- **WK-W6** (mr-gui Send From item, the sum block; SPEC_ui §12.3 [W4a]): > Confirmed: <sum> sBTC
- **WK-W7** (mr-gui Restore step 5, Checked-not-tied; SPEC_ui §12.1 step 5 [W3a Q2], changed clause): > ... to this wallet: mr's line below says which and why. ...
- **WK-W8** (CONDITIONAL on F1 (a); mr-gui Restore step 6, under the elapsed lines; SPEC_ui §12.1 item 6): > Scanned so far: <p> %
- Status 2026-11-18: F2 (a) and F3 (a) taken as recommended overnight (architect grant); F1 open for Brian, WK-W8 not built.
- **ST-V-04** (W1 sitting `verify`, phone form; architect W1 build r6, agent-reports/architect-w1-build-r6.md lines 78-80, 290-294): current text "a wrong passphrase … (2) check the passphrase" is shown for blocks with no passphrase (the phone wallet seed; a grown key with a plate such as key D), and `verify` asks none (§8.5, B51). Suggested phone form, verbatim: `this plate has letter <L>; the phone wallet seed does not match it: another set's seed. Next: (1) type the plate again from the steel`. Status: for Brian's wording review.

### W1T practice banner (architect, Claude Opus 5.5 claude-opus-5-5, 2026-11-19; 2 wordings, ST-PR-01 and ST-PR-02; one line each)
- **ST-PR-01** (W1T practice TUI, banner row 1; SPEC_w1t §T15.1, §T3.3 item 1 cuts at W = 80; Brian 2026-11-19 ruled shorter texts): > PRACTICE on signet, case <case>: not a real wallet; values are public (replaces "... case <case>: nothing made here is a real wallet; every value is published", 102 characters for brought-phone-1; now 78)
- **ST-PR-02** (same, a changed run, §T12.4): > PRACTICE on signet, case <case>, changed: differs from the stored files (replaces "... case <case>, changed: this run no longer matches the stored files", 94 characters for brought-phone-1; now 80)
- Status: Brian's wording; architect recommendation as written.

### FIX_hot_parent_heir (3 wordings, HPH-W1 to HPH-W3; one line each; Claude Opus 5.5 claude-opus-5-5, 2026-11-19)

- **HPH-W1** (mr-sitting `sit`/`verify`, a plan whose `hot-parent` role is `heir`, exit 2; SPEC_mr_sitting §15 ST-PLAN-28, new; Brian 2026-11-19 "Then modify plan grammar accordingly"; wording delegated to the FIX author; auto-approved): > mr-sitting: plan <path> line <n>: hot-parent <person> heir: the phone wallet's parent cannot be an heir, because mr create refuses such a card; give the parent the role cosigner or executor, on this line and on its key ? block's role line
- **HPH-W2** (mr-sitting `sit`/`verify`, ST-FILE-09's `<rule>` for a bad `hot-parent` value; changed: "(creator, cosigner, heir or executor)" loses `heir`; same source; auto-approved): > hot-parent is a person's name and a role (creator, cosigner or executor)
- **HPH-W3** (mr-sitting `sit`/`verify`, a `hot <L>` plan whose key L has `role heir`, exit 2; SPEC_mr_sitting §15 ST-PLAN-29, new; coordinator 2026-11-19 ruling on STOP-1, "refuse", under Brian's "Then modify plan grammar accordingly"; wording delegated to the FIX author; auto-approved): > mr-sitting: plan <path> line <n>: hot <L>: key <L> has the role heir, and the phone wallet's parent cannot be an heir, because mr create refuses such a card; give key <L> the role cosigner or executor

### mr-gui screens plan, resume 5 (builder-decided texts under the speed ruling; 5 wordings, SCR-W1 to SCR-W5; one line each; Claude Sonnet 5.5 claude-sonnet-5-5, 2026-11-20)

Source for all five: rw#143 head 16a70ac, build report `design/agent-reports/build-screens-plan.md` on build/screens-plan (Resume 3 QUESTION 1; Resume 5 "Decisions logged"). Wording decided by the builder under Brian's speed ruling (11-19/20), awaiting Brian's later review.

- **SCR-W1** (Node screen, "Continue" button label when Node was opened from the Plates rail page; `CONTINUE_PLATES` in refugium-view texts.rs; rw#143 16a70ac, builder-decided, awaiting Brian): > Continue to Plates
- **SCR-W2** (Node screen, same button when opened from the Signers rail page; `CONTINUE_SIGNERS`; same source and status): > Continue to Signers
- **SCR-W3** (Node screen, same button when opened from the Settings rail page; `CONTINUE_SETTINGS`; same source and status): > Continue to Settings
- **SCR-W4** (Node screen, same button when opened from an opened Refugium's wallet screen; refugium-view app.rs `format!("Continue to {}, {}", refuge, epoch)`, <R> the refuge name, <E> the epoch label; same source and status): > Continue to <R>, <E>
- **SCR-W5** (Plates rail page, top button above T-NV-01, and the "Recovery manual" entry on the Settings rail page and the tour page; mr-gui shell.slint NvPage `top-button` / `entries`; the name was already the rail item's caption, new as a button and entries; same source and status): > Recovery manual

### Practice plans, brought parent (1 wording, PDC-W1; Claude Sonnet 5.5 claude-sonnet-5-5, 2026-11-20)

- **PDC-W1** (mr-sitting practice cases brought-phone-1 and brought-phone-2, every screen that names dave's seed: the label reads "Brought seed (dave, cosigner)", "Seed K (dave, cosigner)" where it read "(dave, heir)"; ST-PLAN-28 makes a heir hot parent an error, so the practice plan gives dave the role cosigner, as the card does; coordinator-ruled 11-20, awaiting Brian): > Seed K (dave, cosigner)

### Create's finish (D1b) and the hot Mint device name (4 wordings; Claude Sonnet 5.5 claude-sonnet-5-5, 2026-11-20)

- **D1B-W1** (SP-4 item 3, Create's finish, the sentence group on what the finish button gives Restore and what it shows when it ends; design/SPEC_screens_plan.md at rw#146 eeeaa31; source: architect D1b (rw#146); status: settled when Brian tests): > Pressing it gives Restore three inputs, all from the Mint that gave the Minted card, never from Create's fields as they are now: the card's strings and its digest; as plates, `api::record_plates` of the card and the `keys.keys` values of that Mint's request (each the mk1 plate the kit's `mk encode` command makes, its `@i=` kept); and as seat checks, every `--seat-check` value in that Mint's output that `seatcheck::parse` accepts and whose set id is the card's. It then runs Restore's Check and, only when step 5 is Checked, step 6's run (row E5), showing under the button step 6's item texts, item 3's screen and its actions exactly as Restore step 6 does. When the run ends at Watching, it opens the dashboard and starts a Recheck balance read there, as item 1 does. Anything else watches nothing and stays on this step: a refused `record_plates` shows its refusal; 'Checked, not every seat tied' shows T-EN-05 and mr's verify panel, with no run; any other state shows Restore's text for that state and its action (Try again, Retry, Check again).
- **T-EN-04** (Restore steps 2 to 4, inputs held by Create's finish; source: architect D1b (rw#146); status: settled when Brian tests): > These are the card, the key plates and the seat checks this card was minted with. To check your engraved plates, close this Refugium and open Restore from Start.
- **T-EN-05** (Create's finish, 'Checked, not every seat tied'; source: architect D1b (rw#146); status: settled when Brian tests): > mr could not tie every seat's key to this card with the seat checks its Mint printed, so nothing is watched. Open Restore from Start with your plates and kit notes.
- **MINT-W1** (the hot Mint's device name, sent to `mr create` on stdin by mr-gui; builder rw#144 W2 phase B, judged acceptable by agent-reports/whole-diff-rw144-s1.md: copies create's own prompt example; the holder never sees it before Mint and the device may not be a phone; status: settled when Brian tests): > <holder>'s phone
- **W2-C-09** (mr-gui, the closing result is of another wallet card; design/SPEC_w2_mr_gui_sitting.md at rw build/w2-phase-b 5ccf2a24, warning table; source: architect rw#144 I-1 (C/agent-reports/architect-rw144-i1-i2.md), rw#144 fold r1; status: settled when Brian tests): > The closing result <path> is not for this wallet card: the sitting checked a closing file other than the one Refugium Wallet wrote for this card.
- **W2-HB-04** (mr-gui, W2-HB-04 `<what differs>`: the phone wallet's parent; design/SPEC_w2_mr_gui_sitting.md at rw build/w2-phase-b 5ccf2a24, §W2-7 item 4, last in the order; source: architect rw#144 I-2, rw#144 fold r1; status: settled when Brian tests): > the phone wallet's parent differs
- **FWC-1** (mr-gui step 4, FIRST_WORD_TEXT and the first-word ticks; display condition only, no text changed: shown only for seeds made elsewhere, and the text only when a tick is shown; source: C/agent-reports/architect-first-word-checks.md, walk 2026-11-20 H-7; status: settled when Brian tests): > (no new text; FIRST_WORD_TEXT and FIRST_WORD_LABEL unchanged)
- **T3-OV-01** (mr-sitting TUI, the quit question overlay's title; design/SPEC_w1t_mr_sitting_tui.md T3.3 item 7 / T3.5 D4; source: mr#211; status: open, Brian 2026-11-20 "We will improve wording another day"): > Quit?
- **T3-OV-02** (mr-sitting TUI, the change confirmation overlay's title (§T7.3); design/SPEC_w1t_mr_sitting_tui.md T3.3 item 7 / T3.5 D4; source: mr#211; status: open, Brian 2026-11-20 "We will improve wording another day"): > Change
- **T3-OV-03** (mr-sitting TUI, the glossary overlay's title; design/SPEC_w1t_mr_sitting_tui.md T3.3 item 7 / T3.5 D4; source: mr#211; status: open, Brian 2026-11-20 "We will improve wording another day"): > Glossary
- **T3-OV-04** (mr-sitting TUI, ST-T-13's overlay title (§T5.3); design/SPEC_w1t_mr_sitting_tui.md T3.3 item 7 / T3.5 D4; source: mr#211; status: open, Brian 2026-11-20 "We will improve wording another day"): > Locked
- **T3-OV-05** (mr-sitting TUI, the key row inside ST-T-13's overlay box; design/SPEC_w1t_mr_sitting_tui.md T3.3 item 7 / T3.5 D4; source: mr#211; status: open, Brian 2026-11-20 "We will improve wording another day"): > any key: close

### Owed rows from rw#143 (fold a2992e0f) and rw#149 (file workflow FIX); added by Claude Sonnet 5.5 claude-sonnet-5-5, 2026-11-21

- **SCR-W6** (mr-gui Wallet screen header: "Recheck balance" primary button, with the T-RB-02 read line above it at the right of the title, same as the dashboard, reason line under the button as on the dashboard; source: rw#143 fold a2992e0f, C/agent-reports/fold-rw143-classb.md; status: settled when Brian tests): > Recheck balance (T-RB-01)
- **SCR-W7** (mr-gui S4 card, floor date reached: the card shows the ordinary T-WS-07 line; the subtitle T-WS kind_floor still reads "... not before its date", kept; source: rw#143 fold a2992e0f, C/agent-reports/fold-rw143-classb.md; status: settled when Brian tests): > (the ordinary T-WS-07 line; no new text)
- **T38** (mr-gui Save as dialog, first line; texts decided by the FIX author (N9); source: C/agent-reports/build-fix-file-workflow.md, rw#149; status: settled when Brian tests): > Save your work as a new file, with its own password. <file name> closes and stays as it is.
- **T39** (mr-gui save line, Create detached; same source and status): > Not saved: <file name> keeps the Refugium you minted, so this change makes a new Refugium. Save to put it in a new file.
- **T39R** (mr-gui save line, Restore detached; same source and status): > Not saved: <file name> keeps its Refugium, so a changed Refugium plate or Refugium digest is a new Refugium. Save to put it in a new file.
- **T40** (mr-gui save line, read-only file, change due; same source and status): > Not saved: <file name> holds more than one Refugium, so this version does not write it. Save to put your work in a new file.
- **T41** (mr-gui list intro; same source and status): > <file name> was saved by an earlier version and holds more than one Refugium. This version keeps one Refugium in each file: open one, then Save puts it in a file of its own. Only Delete changes <file name>.
- **T42** (mr-gui New question, saved; same source and status): > Close <file name> and start a new Refugium? All your work is saved in it: there is no unsaved work.
- **T43** (mr-gui New question, unsaved work in Create; same source and status): > Close your work and start a new Refugium? Your work in Create is not saved.
- **T43R** (mr-gui New question, unsaved work in Restore; same source and status): > Close your work and start a new Refugium? Your work in Restore is not saved.
- **T44** (mr-gui New question, unsaved work in Create and a minted Refugium not saved; same source and status): > Close your work and start a new Refugium? Your work in Create is not saved, and the Refugium you minted is not saved anywhere: Close without saving loses both.
- **T44R** (mr-gui New question, unsaved work in Restore and a minted Refugium not saved; same source and status): > Close your work and start a new Refugium? Your work in Restore is not saved, and the Refugium you minted in Create is not saved anywhere: Close without saving loses both.
- **T45** (mr-gui New question, minted Refugium not saved; same source and status): > Close your work and start a new Refugium? The Refugium you minted is not saved anywhere: Close without saving loses it.
- **T46** (mr-gui read-only file question; same source and status): > <file name> holds more than one Refugium, so this version does not write it. Save to put this one in a file of its own.
- **T47a** (mr-gui window title, file open and saved; same source and status): > <file name> - Refugium Wallet
- **T47b** (mr-gui window title, not saved; same source and status): > Not saved - Refugium Wallet
- **T47c** (mr-gui window title, no file; same source and status): > Refugium Wallet
- **T48a** (mr-gui accessible description, open file; same source and status): > Open file: <file name>.
- **T48b** (mr-gui accessible description, open read-only file; same source and status): > Open file: <file name>, which this version does not write.
- **T48c** (mr-gui accessible description, unsaved work in Create; same source and status): > Your work in Create is not saved.
- **T48d** (mr-gui accessible description, unsaved work in Restore; same source and status): > Your work in Restore is not saved.
- **T48e** (mr-gui accessible description, Create work and minted Refugium not saved; same source and status): > Your work in Create and the Refugium you minted are not saved.
- **T48f** (mr-gui accessible description, Restore work and minted Refugium not saved; same source and status): > Your work in Restore and the Refugium you minted are not saved.
- **T48g** (mr-gui accessible description, minted Refugium not saved; same source and status): > The Refugium you minted is not saved anywhere.
- **FW-LABELS** (mr-gui labels from the file workflow FIX: "Save as…" (header button), "Close and start" (New question's first button), "Return to your work" (start screen); same source and status): > Save as… / Close and start / Return to your work

### Sitting kit day (S3 plan, K7.2 and K18 item 9; 3 rows, W-1 to W-3; Claude Sonnet 5.5 claude-sonnet-5-5, 2026-11-22)

- **W-1** (mr-sitting K7.2, empty steel set: ST-SH-01 is not shown; decision D5; no new words; source: C:agent-reports/architect-s3-plan-r1.md; status: PROPOSED): > (no new text: ST-SH-01 is not shown)
- **W-2** (README.md "Install / update", paragraph 1, K18 item 9, S-K18-9; source: C:agent-reports/architect-s3-plan-r1.md; status: PROPOSED): > `mr-sitting`, the sitting program, installs the same way: `cargo install --git https://github.com/bg002h/mnemonic-refugium --locked --force --config net.git-fetch-with-cli=true mr-sitting`. Its steel plates step and its `kit-write`, `kit-wipe` and `erase-sealed` commands run picotool 2.0 or later, found on `PATH`, and your user must be able to open the RP2350 in BOOTSEL mode (a udev rule). The stick image will ship both; until then, install picotool yourself and check it with `picotool version`.
- **W-3** (README.md "Install / update", paragraph 2, K18 item 9, S-K18-9, with practice's steel step; source: C:agent-reports/architect-s3-plan-r1.md; status: PROPOSED): > `mr-sitting practice` serves the SeedHammer emulator from `/usr/share/mr-sitting/emulator/`: the files `index.html`, `wasm_exec.js` and `emu.wasm` that the seedhammer fork's `cmd/emu/build.sh` builds, readable by your user. The stick image will install them; until then, copy them there yourself, for example `sudo install -D -m 0644 -t /usr/share/mr-sitting/emulator/ index.html wasm_exec.js emu.wasm`. Without them, practice warns and lets you cut no steel plate.
- **W-4** (mr-sitting K11 ST-SH-02 `<none>`, third fill: a write has run and the device reads back blank or is left holding the payload; source: C:agent-reports/architect-mr225-stops.md; status: DECIDED (architect, path speed ruling 2026-12-05)): > , or type none to cut no more steel plates in this sitting
- **W-5** (mr-sitting K11 ST-SH-30 `<none>`, third fill, practice; source: C:agent-reports/architect-mr225-stops.md; status: DECIDED (architect, path speed ruling 2026-12-05)): > , or type none to cut no more steel plates in this practice
- **W-6** (mr-sitting K11 ST-END-17 `<device>`: ST-END-04's `<device>` words verbatim; no new words; source: C:agent-reports/architect-mr225-stops.md; status: DECIDED (architect, path speed ruling 2026-12-05)): > (no new text: ST-END-04's `<device>`)

### FIX seat-swap-verify (errata E101; 2 wordings, SSV-W1 and SSV-W2; one line each; Claude Opus 5.5 claude-opus-5-5, 2026-11-23)

- **SSV-W1** (`mr create`/`mr upgrade` closing checklist, every run but `--root`, just before the record item; mr-gui create step 7 Part 2 row; spec §6 *Unengraved sets*, errata E101; Brian 2026-11-23 P6 option (b); wording decided by the FIX author; status: PROPOSED): > `mr` cannot tell which seat a holder belongs at: a wrong plan or seat map mints a card, and a `--role` that swaps two letters mints kits, that pass every other check. So, before engraving: if this run re-mints a lost card, check it with `mr verify MR1_CARD --network <net> --digest KIT_DIGEST`, KIT_DIGEST the card digest your kit notes give, never <digest>, the one this run prints, and if that check fails, engrave nothing, record nothing and correct the input that differs; otherwise, read the role table this run prints against your own plan: each seat's letter, and each holder's seeds, as you planned them
- **SSV-W2** (the same item in a `--root` run; same source and status): > `mr` cannot tell which seat a holder belongs at: a wrong plan or seat map mints a card, and a `--role` that swaps two letters mints kits, that pass every other check. So, before engraving, read the role table this run prints against your own plan: each seat's letter, and each holder's seeds, as you planned them

### Kit-day FOLLOWUPS fix (1 wording, KDF-W1; one line; Claude Opus 5.5 claude-opus-5-5, 2026-11-24)

- **KDF-W1** (mr-sitting K11 ST-KIT-14: kit-write, kit-wipe or erase-sealed stopped by SIGINT, SIGTERM or SIGHUP before picotool's first device step; \<done\> `written` (kit-write, kit-wipe) or `erased` (erase-sealed); exit 1; source: C:agent-reports/architect-kitday-rulings-1124.md R5, design/FIX_kitday_followups.md; status: PROPOSED): > mr-sitting: stopped by a signal before picotool ran: the SeedHammer was not <done>

### FIX mr-ms-s-index (errata E104; 2 wordings, MSI-W1 and MSI-W2; one line each; Claude Sonnet 5.5 claude-sonnet-5-5, 2026-11-24)

- **MSI-W1** (`mr` `--seeds` refusal of an index-`s` K-of-N ms1 string, R1; PR 242, errata E104; source: C:agent-reports/build-fix-bh-mr-ms-s-index.md; status: PROPOSED, architect confirms): > mr: seed <n>: this is the secret share of a K-of-N ms1 set (threshold '<T>', index 's'); it is the secret itself, not a distributed share, and `ms combine` does not take it; combine <T> of the set's distributed shares with `ms combine --to ms1 -` (after entering the shares, one per line, press Enter, then ctrl+d, or ctrl+z then Enter on Windows) and give the result
- **MSI-W2** (`mr` `--seeds` refusal of an other-index K-of-N ms1 share, R2; PR 242, errata E104; same source and status): > mr: seed <n>: this is one share of a K-of-N ms1 set: combine the shares first with `ms combine --to ms1 -` (after entering the shares, one per line, press Enter, then ctrl+d, or ctrl+z then Enter on Windows) and give the result

### rw #207 fold d (1 wording, RW207-M2; one line; Claude Sonnet 5.5 claude-sonnet-5-5, 2026-11-25)

- **RW207-M2** (rw wallet screen: the deposit row and lane of an unconfirmed coin in a wait epoch that a reached separate calendar date opened; source: C:agent-reports/architect-rw207-i1-1124.md Q3; status: DECIDED under the mr-gui path speed ruling): <AMOUNT> alone, in place of T-WS-14 "<AMOUNT> · not confirmed yet: its wait starts when it confirms"

### rw #210 canvas C3b (5 wordings, RW210-W1..W5; one line each; Claude Sonnet 5.5 claude-sonnet-5-5, 2026-11-25)

- **RW210-W1** (rw wallet screen, Receive read (R14; build report line 6); source: C:agent-reports/build-rw-canvas-c3b-1124.md; status: DECIDED under the mr-gui path speed ruling; example heights and dates shown as their format per whole-diff-rw210-s2.md M3): > Press Receive when it has caught up. (was "Show the next address")
- **RW210-W2** (rw Activity WHEN cell, when Core answers (build report line 21); source: C:agent-reports/build-rw-canvas-c3b-1124.md; status: DECIDED under the mr-gui path speed ruling; example heights and dates shown as their format per whole-diff-rw210-s2.md M3): > <YYYY-MM-DD> (UTC; was "N confirmations")
- **RW210-W3** (rw Activity OPENS cell (build report line 28); source: C:agent-reports/build-rw-canvas-c3b-1124.md; status: DECIDED under the mr-gui path speed ruling; example heights and dates shown as their format per whole-diff-rw210-s2.md M3): > block <HEIGHT>, about <Mon YYYY> (was "block <HEIGHT>, estimated between <YYYY-MM-DD> and <YYYY-MM-DD>"); the long form is the hover text: "block <HEIGHT>, estimated between <YYYY-MM-DD> and <YYYY-MM-DD>"
- **RW210-W4** (rw receive picker row (build report line 36); source: C:agent-reports/build-rw-canvas-c3b-1124.md; status: DECIDED under the mr-gui path speed ruling; example heights and dates shown as their format per whole-diff-rw210-s2.md M3): > heading "Family vault" / "Deposits go to Epoch II, which opens to your heirs at block <HEIGHT>, about <Mon YYYY>." (was one line "Family vault: deposits go to Epoch II, which opens to your heirs at block <HEIGHT>, estimated between <YYYY-MM-DD> and <YYYY-MM-DD>")
- **RW210-W5** (rw receive card, header Receive off for any cause; decision 5c (build report line 41); source: C:agent-reports/build-rw-canvas-c3b-1124.md; status: DECIDED under the mr-gui path speed ruling; example heights and dates shown as their format per whole-diff-rw210-s2.md M3): > the board's own sentence (new const RECEIVE_NEEDS_TEXT): "Receive needs a synced node and this Refugium's amounts read."; the card heading "Total in this Refugium" over "Not read yet"

### rw #214 canvas C3c (1 wording, RW214-W1; one line; Claude Sonnet 5.5 claude-sonnet-5-5, 2026-11-25)

- **RW214-W1** (rw Start screen and reopen overview, new-work button; FH-09; board D7-entry-links:25; source: C:agent-reports/build-rw-canvas-c3c-1124.md; status: DECIDED under the mr-gui path speed ruling): > Create a Refugium (was "Create a New Refugium")

### rw #216 canvas C3d (8 wordings, RW216-W1..W8; one line each; Claude Sonnet 5.5 claude-sonnet-5-5, 2026-11-25)

- **RW216-W1** (rw explainer dialog, accessible name of each panel; build report line 29, ruling 1 G5-N8; source: C:agent-reports/build-rw-canvas-c3d-1125.md; status: DECIDED under the mr-gui path speed ruling): > INTRO_A11Y_PANEL = "<title>" (was "How Refugium works, step N of 3: <title>")
- **RW216-W2** (rw confirm picture, floor clause when the wait ends by block height (G3-A2); source: C:agent-reports/build-rw-canvas-c3d-1125.md:20; status: DECIDED under the mr-gui path speed ruling): > "or on {E}'s date if that comes first" (E = the epoch name; was "or at {block} if that comes first")
- **RW216-W3** (rw confirm picture, floor clause when the wait ends by calendar date (G3-A2); source: C:agent-reports/build-rw-canvas-c3d-1125.md:20; status: DECIDED under the mr-gui path speed ruling; the both-kinds case with the block date dropped as the shown opening reads "or on {date} if that comes first", fold-rw216-1125.md I1): > "or on {E}'s date, {date}, if that comes first"
- **RW216-W4** (rw Move forward Details, after-row (G3-A1; board D5:31); source: C:agent-reports/build-rw-canvas-c3d-1125.md:49; status: DECIDED under the mr-gui path speed ruling; fold-rw216-1125.md M4: the banner clause only when the source kind is Open, else "Empty"): > "Empty; the arrival banner clears"
- **RW216-W5** (rw Create kicker (G5-N9 area); source: C:agent-reports/build-rw-canvas-c3d-1125.md:49; status: DECIDED under the mr-gui path speed ruling): > "CREATE A REFUGIUM · STEP n OF 9/10"
- **RW216-W6** (rw Restore kicker; source: C:agent-reports/build-rw-canvas-c3d-1125.md:49; status: DECIDED under the mr-gui path speed ruling): > "OPEN A REFUGIUM FROM ITS PLATES · STEP n OF 6"
- **RW216-W7** (rw balance read line (ruling 3, G1-N12); source: C:agent-reports/build-rw-canvas-c3d-1125.md:49; status: DECIDED under the mr-gui path speed ruling): > "Read from Bitcoin Core at 02:50, block 324,700. Press Recheck balance to read again." (block height grouped, as format::block)
- **RW216-W8** (rw round dashboard header glyph shapes (I2; a design choice, no board text); source: C:agent-reports/fold-rw216-1125.md:11; status: DECIDED under the mr-gui path speed ruling): > 24-grid path strings: Receive `M17 7 7 17 M7 9v8h8` (down-left arrow); How Refugium works `M5 4h10a4 4 0 0 1 4 4v12H9a4 4 0 0 1-4-4z M9 4v16` (book); Recheck keeps the shared RefreshRow refresh glyph, now outlined (the board's "bright border" has no token)

### rw #217 canvas C3e (3 wordings, RW217-W1..W3; one line each; Claude Sonnet 5.5 claude-sonnet-5-5, 2026-11-25)

- **RW217-W1** (rw Create step 9 intro; source: C:agent-reports/build-rw-canvas-c3e-1125.md:31 with the text as merged (fold-rw217); status: DECIDED under the mr-gui path speed ruling; board "check sheet" kept out: not in Create's step 9): > "The first deposit address of this Refugium, shown on a registered signer and ticked against this screen."
- **RW217-W2** (rw Open saved work, row line; source: C:agent-reports/build-rw-canvas-c3e-1125.md:31; status: DECIDED under the mr-gui path speed ruling): > "<kind> · <step> · <last saved>"
- **RW217-W3** (rw Receive picker, title icon (a design choice, no board text); source: C:agent-reports/build-rw-canvas-c3e-1125.md:31; status: DECIDED under the mr-gui path speed ruling): > the Receive arrow
