# J2-PLAN-OPEN Fable architect, slice S1 (Q2, Q11, Q12)

Brief: `coordinator/briefs/plan-fold-j2-open-fable-slice.md`. Independent
decisions on the frozen J2 spec's terms and the code (`d7447993` base, J1
built); questions and author recommendations as they stood at `6fae6c0a`.
Opus comparison is a separate last pass, written after every decision below.

## Q2 ⚠ (re-graded Important): `--keys \"<NAME>_BAG_MK1_PLATES\"` holds several plates

**Options.** A: keep the frozen text (one quoted placeholder). B (author's
recommendation): a spec erratum printing one numbered quoted value per
plate, `--keys \"<NAME>_BAG_MK1_PLATE_1\" \"<NAME>_BAG_MK1_PLATE_2\"`,
T20's form. C (mine): a spec erratum printing the placeholder **bare**,
`--seeds \"<NAME>_PLATE\" --keys <NAME>_BAG_MK1_PLATES <chain cards>`, the
form the spec already rules for a kit's mk1 plates.

**Pick: C.** B is also right as printed; A is not.

**Why.**
1. Machine-settled at `d7447993` (installed `mr 0.1.0-dev (d7447993)`), on
   a signet `2of3-heir` card whose heir `dan` holds seed P and whose bag
   holds the mk1 plates of seats @0 and @1 (two plates, two strings each,
   minted by the printed `mk encode` lines; dan's ms1 by `ms encode
   --phrase -`), running `mr verify MR1_CARD --network signet --set-id
   5a90546d6186da22 --seeds "<dan's ms1>" --keys …` under `bash -c`:
   | `--keys` fill | exit | result |
   |---|---|---|
   | both plates in ONE pair of quotes (A, filled as glossed), ungrouped or as engraved | 1 | ``mr: `--keys` value 1: key 1: its strings belong to 2 plates: give each plate as its own quoted value`` |
   | one pair of quotes per plate (B), ungrouped or as engraved | 0 | `plate 1 → seat @0`, `plate 2 → seat @1`, `seed 1 → seat @2`, `seed 1 → seat @3` |
   | bare, every string (or every 5-character group, as engraved) its own word (C) | 0 | same four lines |
   | each string its own pair of quotes | 0 | same four lines |
   | one plate only, quoted | 1 | `seat @1, letter H: no seed and no plate given` (fails closed) |
   So A fails as filled whenever the bag holds two or more plates. That is
   not a later-card case only: this is a FIRST card, and every 2-of-3 heir
   bag holds two plates (a kit "needs an mk1 plate for each seat whose seed
   it does not hold", §5 *Kits by role*). Fold I's test shape
   (`fi_checklist_j1_heir_plate_check_passes`: one key in the bag) is the
   only shape in which A passes. The Important stands; the erratum must
   change fold I's line and J2's together, as the question says.
2. The spec's own rule for a kit's mk1 plates (frozen spec L26190-26200,
   *default*, spec PR 41 and journeys r5 r163 M-5): `THEIR_KIT_PLATES`,
   `THEIR_KIT_MK1_PLATES` and `EXECUTOR_KIT_PLATES` "stay bare … they
   stand for plates only, which a user may paste bare, `--keys` rejoining
   a plate a shell split, or quote one plate per pair of quotes; the
   numbered form is the build's for §6's 'unrecoverable until' line, the
   extra-plate lines and §5c's `--accept-unconfirmed-seeds` warning". The
   heir's bag holds a kit's mk1 plates and nothing else, so it is the bare
   case, not the numbered one. The frozen fold I day-0 sentence is already
   bare: "`--seeds <NAME>_PLATE --keys <that bag's mk1 plates>`" (L26852);
   the quotes came in with the build (`error::heir_plate_check`) and J2's
   §5e line copied the build. The built kit lines beside it already print
   this split: `--seeds "THEIR_OWN_SEED" --keys THEIR_KIT_MK1_PLATES
   THEIR_KIT_SEAT_CHECKS` (measured, this card's stdout L86, L166). C
   makes the heir line match the line next to it; B adds a second
   placeholder family for the same thing.
3. Advice lens, every fill C reaches (run above): bare → 0; one plate per
   pair of quotes → 0; one string per pair of quotes → 0; everything in one
   pair of quotes → exit 1 naming the fix. No fill gives a wrong result.
   The seed side stays quoted: `<NAME>_PLATE` is one ms1 string.

**Exact text C implies.** §5e *The heir plate check on a later card*:
"before sealing <name>'s bag: `mr verify MR1_CARD --network <net> --set-id
<id> --seeds \"<NAME>_PLATE\" --keys <NAME>_BAG_MK1_PLATES <chain
cards>`", and in the gloss "… <NAME>_BAG_MK1_PLATES that bag's mk1 plates,
pasted bare or one plate per pair of quotes". §7 *Root mode: day-0 checks*
(fold I): the same command without <chain cards>; its sentence may name the
placeholder. Build: `error::heir_plate_check` and step C's
`heir_plate_check_chain` drop the `\"` around `{up}_BAG_MK1_PLATES`; the
fold I heir rows (`fi8_checklist.rs` `heir_check`, `jf7` heir rows) and
`fj2_heir_check_*` expected literals follow; the toolkit manual's `mr`
chapter in lockstep (printed-text change). If Brian prefers B, the same
sites change to `\"{up}_BAG_MK1_PLATE_1\" \"{up}_BAG_MK1_PLATE_2\"` with
T20's "and so on … one quoted value each" gloss; both are correct as
printed.

**Consequence in plain words.** The creator pastes the heir's plates after
`--keys` as they read them off the engraving, and the check passes; quoting
each plate also passes; only stuffing every plate into one pair of quotes is
refused, and the refusal says what to do. Today's line is refused for every
heir bag of two or more plates, which is the usual bag.

**NEEDS BRIAN:** no (an erratum is his ruling either way; C and B both
settle the Important; I give C as the spec-consistent one).

## Q11: which card AT22's hot clause reads

**Options.** A (author, built at step N as `hot_h.is_some()`): the
predecessor, the live base card whose hot entry the chain has. B: the new
card.

**Pick: A.**

**Why.**
1. The clause qualifies <all root seats>, "every seat your old root made".
   Root-made seats are defined on the live chain (frozen spec L22169-22173,
   *Root-made seats*: a card seat of the live chain whose letter is in
   `--root-letters`, "or … the hot seat `@<h>` [when] its parent `<P>`
   fills a seat `@<p>` that is root-made"). So <all root seats> can hold
   the predecessor's `@<h>` on a successor that drops it; the clause is
   what explains that entry. Under B a room successor dropping `@<h>`
   would list `@<h>` among <all root seats> and omit the sentence that
   says why; the list and its explanation would disagree.
2. AT21 reads the same clause (L22379-22380, ", the hot seat @<h> included
   when root <n> made its parent" "prints only on a card with a hot seat")
   on the live base card, the only card an addendum run has. AT22 is the
   successor's form of the same refusal and sits in step 8, before the
   successor's own hot seat exists: the plan's step N runs AT80's deferral
   and `successor_hot` after AT22 (N items 5 and 6), so B is not even
   settled when AT22 prints without reordering the checks.
3. No printed command is involved; AT22 is a refusal (exit 1) whose remedy
   is the same under A and B. No row reaches the case (RB and RN have no
   hot seat; RHK's successor keeps no root-made seat); none is needed.

**Exact behaviour.** `chain_text::at22(kept, replaced, all, hot_card)`
with `hot_card = hot_h.is_some()`, the predecessor's hot entry, as step N
item 5 builds it. No spec text changes.

**Consequence in plain words.** Any successor of a card with a hot seat that
is refused by AT22 carries ", the hot seat included when your old root made
its parent", a room successor that drops the hot seat included; there it
reads as a reminder that the dropped seat was the old root's too.

**NEEDS BRIAN:** no.

## Q12: the heir plate check for one heir with several new seats, or a letter two heirs list

**Options.** A (author, built at step K's `heir_check_lines`): one line per
new seat and per `heir` role listing its letter, each distinct line once
(seats ascending, then `--role` order). B: one line per seat, the first
heir role only. C: one line per seat, duplicates kept.

**Pick: A.**

**Why.**
1. The line names the heir (<name>, <NAME>) and the set id, never the
   seat, so two new seats of one heir give byte-identical lines; it is
   "before sealing <name>'s bag", and a bag is sealed once. One line per
   distinct text is one check per bag.
2. It is fold I's shipped behaviour: `rootrun::checklist_lines`
   (`crates/mr-cli/src/create/rootrun.rs:813-826`) iterates heir kits, not
   heir seats, with `words_printed = any(...)`, one line per heir kit,
   although §7's sentence says "for every heir seat whose words this run
   printed". A keeps the later card's line consistent with the first
   card's.
3. B is wrong: a letter may be in two roles' lists (frozen spec L16366,
   "A letter may appear in two roles' lists … `create` prints each such
   letter"); B would print the second heir's line never, and that heir's
   bag would be sealed without its check, a missing check, not a refusal.
4. C prints the same line twice for one bag; harmless noise, but "one
   line" per check is the natural reading.

**Exact behaviour.** Step K's `heir_check_lines` as drafted: for each new
seed's seat ascending, for each `heir` role listing its letter in `--role`
order, `heir_plate_check_chain(name, net, set_id, chain)`, pushed when
not already present. No spec text changes for the rule.

**Consequence in plain words.** Each heir whose bag gains a new seed gets
the check once, whatever the number of seats or of heirs sharing a letter.

**⚠ Finding, advice lens on the "one heir, several new seats" case (new,
measured; Important by the rule that re-graded Q2).** The line's seed side
is `--seeds \"<NAME>_PLATE\"`, glossed "the heir's ms1 plate", one plate.
An heir listed on two seats whose seeds are both new holds two ms1 plates.
Reachable: `mr create` at `d7447993` accepts `--template-preset
3of5-2heirs … --role owner=creator:A,H,P --role dan=heir:I,C` (dan's kit:
"ms1 plates: seed I, seed C; mk1 plates: seats @0, @1, @2"; on
`2of3-heir` the same shape is refused, "heir dan's kit spends today", so
it needs a template with two non-spending heir seats). Running the line on
that card (set id `f0704d7cadcb5f61`, three bag plates bare):
| `--seeds` fill | exit | result |
|---|---|---|
| one ms1 plate, as the placeholder reads | 1 | ``mr: seat @4, letter C: no seed and no plate given: give seat @4's seed with `--seeds` or its mk1 plate with `--keys`…`` |
| two ms1 plates, one pair of quotes each | 0 | `plate 1 → seat @0` … `seed 2 → seat @6`, seven lines |
| two ms1 plates comma-separated in one pair of quotes | 0 | same seven lines |
| two ms1 plates space-joined in one pair of quotes | 1 | ``mr: seed 1: the ms1 plate has 100 characters, and no ms1 plate has that many: a character is left out or added…`` (fails closed; the diagnosis misreads the join, a Nit for FOLLOWUPS) |
So the printed command, filled as glossed, fails closed in this case and
names the fix. Under the likelihood test it fails closed (1) but a printed
command fails as filled (2), the same shape as Q2's r1 M13, which the plan
re-graded Important on exactly that ground; the configuration is one
unusual condition (one heir on two new seats), not two. I grade it
Important for consistency with Q2 and recommend folding it into Q2's
erratum, since fold I's line shares it (a first card's heir on two
root-made seats): print `--seeds \"<NAME>_PLATES\"` glossed "that bag's
ms1 plates, comma-separated inside the one pair of quotes, or one pair of
quotes each" (comma-separation is `--seeds`' own rule: "seeds separated by
commas", and the later-card kit line already prints `--seeds
\"THEIR_SEEDS\"` this way); or keep the singular placeholder and add
that gloss. Brian may instead rule it Minor (fails closed, names the fix,
rare); either way it does not move Q12's pick. The Q2 table's forms were
re-run on this 3-plate bag: all three plates in one pair of quotes exits 1
("its strings belong to 3 plates"); one pair of quotes each, and bare, exit
0.

**NEEDS BRIAN:** no for the pick; the ⚠ finding's grade and erratum are
his, with Q2.

## Comparison with the Opus architect (read after every decision above)

Read: `design/agent-reports/plan-fold-j2-open-opus.md` Q2, Q11, Q12 and
*Critical / Important*; the plan's `ANSWERED` lines (Q2 B, Q11 A, Q12 A).

- **Q2: DIFFER on the form, AGREE on the substance.** Both reject A for
  the same measured reason (a bag of two or more plates fails as filled,
  on first cards too) and both change fold I's line with J2's. Opus picks
  B (numbered, one pair of quotes per plate, T20's convention), already
  folded (§3.4 edits Q6 to Q9, step C edit C5, R112 to R114, etc.). I pick
  C (the placeholder bare, the spec's own rule for a kit's mk1 plates,
  L26190-26200, and the form the kit lines beside it already print:
  `--seeds "THEIR_OWN_SEED" --keys THEIR_KIT_MK1_PLATES`). Both run as
  printed in every fill measured (2-plate and 3-plate bags): B is not a
  defect, so I raise no C/I against the fold. If B stands, one Minor for
  the erratum's wording: L26196 says "the numbered form is the build's
  for" three named lines and kit-plate placeholders "stay bare"; the heir
  line should be added to that list (or the rule reworded) so the spec
  does not contradict itself. If Brian prefers C, the fold is smaller
  than B's (drop two `\"` in two functions and the rows' literals; no
  `_1`/`_2` fills).
- **Q11: AGREE** (A, the predecessor), same three reasons.
- **Q12: AGREE** on the pick (A). **DIFFER on the side case:** Opus left
  "one heir with two new seeds … one `\"<NAME>_PLATE\"`" as an ungraded,
  unmeasured observation for the whole-diff review. I measured it (above):
  `create` accepts the layout on `3of5-2heirs`; the line filled with one
  plate exits 1 naming the uncovered seat; two plates pass quoted each or
  comma-separated. I grade it ⚠ Important by the rule that re-graded Q2
  (a printed command fails as filled; fails closed) and recommend deciding
  it now inside Q2's erratum (`--seeds \"<NAME>_PLATES\"` glossed
  "comma-separated in the one pair of quotes, or one pair of quotes each"),
  fold I's line included; Brian may rule it Minor.

## Housekeeping

Machine checks ran against the installed `mr 0.1.0-dev (d7447993)`, `mk
0.13.0`, `ms 0.20.1` in `/scratch/code/shibboleth/mr-scratch-j2-s1`
(removed), with a stdlib-only BIP-32 deriver cross-checked against `ms
derive` on two values (master fingerprint `73c5da0a`; `m/84'/1'/0'` and
`m/270028'/1'/2'/1'` tpubs identical) before use. Test seeds signet only.
Note: before I had written Q2, a grep of the current spec for the
placeholder showed me that its line had already changed to a numbered
form; I decided from the `6fae6c0a` text and the measurements regardless.
No plan, spec, TRACE or FOLLOWUPS edit.

## Progress

- Questions done: Q2, Q11, Q12; Opus comparison written
- Next step: none (complete)
