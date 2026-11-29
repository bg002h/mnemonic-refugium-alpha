# Fold J design note: pre-spec review r4 (scoped to the r3 fold)

**Counts: 0 Critical / 2 Important / 12 Minor / 4 Nit.**

Artifact: `design/DESIGN_fold_J.md` at `f34df573` (fold `61f38b14`,
FOLLOWUPS `f34df573`; branch `spec/fold-j`, head `e4f9ab64`). Diff
reviewed: `git diff b14634df f34df573`. Inputs: `fold-j-design-r3.md`,
`fold-j-design-r3-advice.md` (accepted as written), `fold-j-design-r3-fold.md`.
Normative: `design/SPEC_refugium_mr1.md` (line numbers at this head).
Build: `cargo build --locked` at this head; `mr create --help` lists every
non-fold-J flag the hot rows print. `--hot-parent-fp` requires `--hot-record`
(`crates/mr-cli/src/create.rs:260`), and the record form takes
`--first-hot-child` today (`crates/mr-cli/tests/pr45_build.rs:138-145`).
`hotrecord.rs:395-401` requires `--hot-parent-fp` only when a seat of the
parent's letter is on the card. I did not relitigate the rulings or advice
texts. AT contiguity and the author's flag check are taken as verified.

**Answer to the one question.** In every cell where the hot parent fills a
seat, the hot seat is now safe: no stolen or retired key spends on the
successor, AT82 and AT83 refuse the two ways back into C-1, and every
printed command runs. The one cell that is not settled is a **hot parent
that fills no seat** (sweep 2 made it reachable in this fold). There,
AT47's command names a seat that does not exist, and AT80 has no form for
it. AT80's natural form, followed literally, sends a user whose parent was
stolen back to a child of the stolen seed (I-1). Separately, the new
placeholder convention reverses AT77's old and new child (I-2).

---

## Case table

Kinds: CO = carry-over successor, RM = room successor, AD = addendum.
"Thief derives?" asks whether a holder of what was lost derives the
successor's hot-seat key.

| # | kind | hot seat | parent's seat | lost | rule followed literally → successor's hot child | thief derives? | printed command runs? | verdict |
|---|---|---|---|---|---|---|---|---|
| 1 | CO | replaced | kept | phone (`hot`) | §2.1 kept, AT47 kept: next child of P above j, `--retire-child` for synced children | no (a child cannot reach a sibling) | yes (AT47 hot-only command; "…" = `--seeds`/record, per AT80) | OK |
| 2 | CO | replaced | kept | nothing (voluntary) | next child of P; `--supersedes` card's child retired | no | yes (AT80 kept) | OK |
| 3 | CO | replaced | privacy-replaced (same P, new round) | phone | §2.1 "or a privacy replacement": next child of P; AT82 form 1 guards the letter | no | yes | OK |
| 4 | CO | replaced | seed-replaced (P→P') | `signer@p`/`ms1@p`/`@p` | first child of P', `--first-hot-child P'`; AT82 form 2 refuses `--hot-child P` | no | yes (AT47 replaced; `--first-hot-child P'` beside a `P/…` input passes, hotrun.rs:176-190) | OK |
| 5 | CO | replaced | seed-replaced | phone + parent | as 4 | no | yes | OK |
| 6 | CO/RM | replaced | root-made, ordinary P' | `root` | child of P' (ordinary, new entropy) | no | yes | OK |
| 7 | CO/RM | replaced | root-made, new root | `root` | child of P', a new root's child that `create` derives | no | yes; AT22 waits on O31 (open by ruling) | OK |
| 8 | CO | kept | kept / privacy | nothing, or another seat | key carried; `--hot-child` refused (AT84) | n/a | Pubkeys card yes; keyless card: hot key source unstated (M-11) | OK |
| 9 | CO | kept | seed-replaced | parent | AT83 refuses, remedy `--replace @h` + P' flags | — | AT83 names the remedy | OK |
| 10 | CO/RM | kept | root-made | `root` | AT83 (ordinary P') or O22/AT22 (new root) refuses | — | yes | OK |
| 11 | CO/RM | replaced | parent fills no seat, kept | phone | next child of P (§2.1 seatless: X = P) | no | `--held` cannot name P (M-7) | OK |
| 12 | CO/RM | replaced | parent fills no seat, compromised | `signer@<P>` etc. (AT86 letter items) | §2.1 accepts X = P or a fresh letter; AT47 seatless form | no if fresh; **yes if X = P** | **AT47 prints `--replace @<p>`, `--keys @<p>=KEY` and "@<p>'s new seed" for a seat that does not exist, and no seed-making text. AT80 has no seatless form, so the natural choice prints "next hot child of seed <P>"** | **I-1** |
| 13 | CO/RM | kept | parent fills no seat, compromised | parent | `create` cannot see it; `lost-or-stolen` adds @h → cell 12 | — | — | via 12 |
| 14 | RM | kept | kept | nothing (AT18 no-room) | same child P/len/j at the new round, no search; AT81/AT18 | n/a | yes (AT18 prints `--hot-child`); record form short of the four account paths (M-10) | OK |
| 15 | RM | kept | kept | phone, retire input given | AT85 refuses, remedy `--replace @h` | — | yes | OK |
| 16 | RM | kept | seed-replaced | parent | AT83 | — | yes | OK |
| 17 | RM (AT21 (2)) | in `<seats>` | root-made | none (new person) | P' from the new root | no | yes | OK |
| 18 | RM (AT21 (2)) | kept | not root-made | none | same child at the new round | n/a | AT21's command has no `--hot-child`, so AT81 fires as a second refusal (M-3) | Minor |
| 19 | RM | replaced | kept / seed-replaced | phone / parent | as 1 / as 4 | no | yes | OK |
| 20 | RM | — (`--shapes` drops @h) | any | nothing | M-5 bullet: no hot seat. AT81 still fires literally (M-2) | n/a | over-refusal | Minor |
| 21 | CO | kept | every carrier of P `--destroyed` | nothing stolen | AT43/AT47 list @p only, so AT83 fires as a second refusal (M-4) | n/a | via AT83 | Minor |
| 22 | any | replaced | any | any | AT77's per-seat print: under the r3 convention `<j>` = predecessor's index, the line says the old child replaces the new (I-2) | — | wrong print | **I-2** |
| 23 | any | replaced | seed-replaced or seatless fresh | `--first-hot-child` omitted | History bullet: "never fires on a successor". SPEC:17136-17138: P' has no history input (M-1) | no | — | Minor |
| 24 | AD | untouched (rule 8: @h in one shape chain-wide) | any | nothing | addendum changes no seat; `--hot`/`--hot-child` on `--addendum-to` undecided (M-12) | n/a | — | Minor (pre-existing) |
| 25 | AD | — | — | any theft | an addendum replaces nothing; `lost-or-stolen` never prints one | — | — | not our concern |

---

## Important

### I-1. A hot parent that fills no seat has no runnable AT47 command, and AT80 has no form for it: the natural reading sends a stolen seatless parent back to its own next child (from 61f38b14)

**Cell:** 12 (and 13 via `lost-or-stolen`). Either successor kind, the hot
seat replaced, its parent P a seed that fills no seat (SPEC:17648-17651),
and P's signer or plate stolen. The fold made this reachable: sweep 2's
letter items `@<L>`, `ms1@<L>`, `signer@<L>` (design 1274) and AT86.

**Where.**
- AT47's parent-replaced line (design 1617). Its seatless substitution
  (`"its parent <P>" without "(seat @<p>)"`, and "the fresh letter you
  choose for the new parent …" in place of "for seat @<p> above") leaves
  "the successor takes a first hot child of **@<p>'s new seed**". It also
  leaves "the command then reads `mr create --supersedes … --replace @<p>
  --replace @<h> … --keys @<p>=KEY … --hot-child <P'>:<len>
  --first-hot-child <P'> …`" unchanged.
- AT47's cold text ("next: fresh letter <L>: choose word 1 … load the new
  seed's words on a clean signer …") "prints only when a seat other than
  the hot seat is replaced". AT41's list in this cell is @<h> alone (design
  1303-1308), so no text tells the user how to make P', which letters are
  free, or never to use a signer from the scene.
- AT80 (design 1650) and §2.1 "Its refusal" (295-301): "with AT80 in its
  kept or replaced form". Both forms are keyed on seat @<p> keeping or
  replacing its seed. §2.1 (269-271) lets a seatless parent's `--hot-child`
  name either P or a fresh letter, so `create` cannot tell kept from
  replaced, and AT82 never fires there.

**Literal failing case.**
1. Alice's card has hot seat @2. Its parent B fills no seat (the creator's
   role lists B). The signer holding B is stolen. She runs `mr
   lost-or-stolen CARD signer@B --held … `. "What it computes" adds @2,
   AT41 says "replacing seats @2", and the cold text does not print.
2. AT47 prints "seat @2 is the hot seat and its parent B is replaced: the
   successor takes a first hot child of @<p>'s new seed …" and the command
   `mr create --supersedes … --replace @<p> --replace @2 … --keys @<p>=KEY …
   --hot-child <P'>:24 --first-hot-child <P'> …`. There is no @<p> to fill,
   and nothing has told her to make P' or which letters are free. The
   command cannot be run as printed.
3. She types what she can: `mr create --supersedes … --replace @2`. With no
   `--hot-child`, `create` prints AT80. AT80 has two forms keyed on @<p>.
   Here nothing replaces any seat, so the only form whose condition is
   not false is "Parent kept": "the successor takes the next hot child of
   seed B: give `--hot-child B:24`, with seed B in `--seeds` …".
4. She follows it. The successor's hot seat is child 24/j″ of B. The thief
   holds B and derives every child of B (§4.1, design 1045-1052). The hot
   seat passes the hot-seat test, so the thief alone spends the swept
   shape's hot path on the new card. This is r3 C-1's outcome in the
   seatless cell.

**Fix (exact text).**
- **AT47, the seatless substitution:** add a third replacement, "a first
  hot child of a new parent seed" in place of "a first hot child of
  @<p>'s new seed". Then: "for a parent that fills no seat, AT16's
  one-letter form for <P'> and 'load the new seed's words on a clean
  signer (never one that was at the scene)' print before this line, and
  the command reads "`mr create --supersedes <card strings> <chain flags>
  --replace @<h> --hot-child <P'>:<len> --first-hot-child <P'> …`", with
  seed <P'> in `--seeds` and listed by the creator's role".
- **AT80, add a third form**, printed when the hot parent fills no seat
  and `--hot-child` is absent or names <P>: "`--replace @<h>`: seat @<h>
  is the hot seat, and its parent <P> fills no seat of this card. If only
  the hot device was taken, give `--hot-child <P>:<len>`, with seed <P>
  in `--seeds` or with the new child's `--hot-record`, `--hot-key` and
  `--hot-parent-passphrase`. If seed <P> may have been taken, never take
  another child of it: make a new parent seed at a fresh letter <P'>,
  list it in your creator role, and give `--hot-child <P'>:<len>
  --first-hot-child <P'>`, with seed <P'> in `--seeds`". When `--hot-child`
  names a fresh letter, print the replaced form without "(seat @<p>)"
  and without `--hot-parent-fp`.
- **§2.1 "Its refusal":** change "with AT80 in its kept or replaced form"
  to "with AT80 in its kept, replaced or seatless form".
- This needs an owner ruling only on whether AT80's seatless form leads
  with the safe branch. The text above leads with neither. It gives both,
  as AT41/AT42 do.

---

### I-2. The r3 placeholder convention makes `<j>` the predecessor's child, but AT77's two replacement forms use `<j>` for the new child, so a literal print reverses old and new (from 61f38b14)

**Cell:** 22, every `--replace @<h>`.

**Where.**
- §7.2 conventions (design 1535-1538, added by this fold): "In the hot rows
  … `<j>` the predecessor's child index".
- AT77 (1647), third form: "seat @<i> (hot): child <len>/<j> of <P> (letter
  <X'>) replaces child <len'>/<j'> of <P> (letter <X>)". The
  parent-replaced form reads the same with <P'>.
- AT77's fourth form, AT47 ("above index <j>, the stolen child's"), AT18,
  AT81, AT82 and AT85 all use `<j>` as the predecessor's index, as the
  convention says.

**Literal failing case.** The predecessor's hot child is B/24/3 (letter K),
and the phone holding it is stolen. The successor takes B/24/5 (letter N).
- Following the convention, an implementer fills `<j>` = 3. The fresh
  `<j'>` can only be 5, so `create` prints "seat @2 (hot): child 24/3 of B
  (letter N) replaces child 24/5 of B (letter K)". The child named as
  replacing is the stolen one, and the indexes are now paired with the
  wrong letters.
- AT61 tells her to "load the hot child the successor made". AT77 is the
  line in `create`'s output that names it per seat.
- Loading 24/3 puts the thief's child back on the new phone, so deposits
  to its cheap hot wallet go to a wallet the thief drains.
- One partial safeguard is today's first-receive-address check, which
  `create` prints for the new child (SPEC:22755-22762). It catches the
  mismatch only if she runs it before any deposit.
- The implementer has to choose between the convention and the sentence's
  sense. Both are normative text.

**Fix (exact text).**
- **§7.2 conventions:** after "`<j>` the predecessor's child index" add
  "; `<k>` the index of the child the successor takes".
- **AT77, third form:** "seat @<i> (hot): child <len>/<k> of <P> (letter
  <X'>) replaces child <len'>/<j> of <P> (letter <X>), round <r>: a new
  child of the same parent".
- **AT77, parent-replaced form:** "seat @<i> (hot): child <len>/<k> of <P'>
  (letter <X'>) replaces child <len'>/<j> of <P> (letter <X>), round <r>:
  a child of seat @<p>'s new seed".
- In both forms, <len'> is the predecessor's child length and <len> the
  new child's.

---

## Minors (recorded, not gating)

- **M-1** (from 61f38b14). §2.1 History (340-346) says the `--supersedes` card means "the 'history is missing' refusal never fires on a successor". But that card is a history input only for P (278-281), and SPEC:17136-17138 requires one per `--hot-child` parent. So a P' or fresh seatless parent given without `--first-hot-child` gets two opposite answers. Say "for the parent its entry names; a new parent P' takes `--first-hot-child <P'>`, as AT47, AT80 and AT83 print".
- **M-2** (from 61f38b14). AT81's trigger ("on a card with a hot seat, @<h> not in `--replace`, without `--hot-child`") also fires when the room successor's `--shapes` does not use @<h>. The M-5 bullet (333-339) says that successor has no hot seat, and AT18 always prints `--hot-child` on such a card. Add "and `--shapes` uses @<h>" to AT81's trigger and AT18's hot line.
- **M-3** (from 61f38b14). AT21 (2) prints the hot flags only when the root made the hot parent. Otherwise it is a room successor that keeps @<h>, so its command reaches AT81 as a second refusal. Add AT18's hot line and `--hot-child <P>:<len>` for that case.
- **M-4** (from 61f38b14). Under `--destroyed` of every carrier of seat @<p>'s seed (AT43 "then make a successor replacing seats <list>"), the list is @<p> only. AT47's command then reaches AT83. Add @<h> to AT43's and AT47's list when the seat left with no carrier is the hot parent's.
- **M-5** (from 61f38b14). "What it computes" (1303-1306) adds the hot seat when its parent's seat is "root-made", or its letter is "in `--root-letters`", without requiring `root` to be named plain. Literally, `--destroyed root --root-letters …` then puts @<h> among the thief's keys and gives a false EMERGENCY. Say "root-made, with `root` named plain".
- **M-6** (from 61f38b14). AT86 fires for "any letter but a seatless hot parent's". That includes a letter that fills a seat, and the hot child's own letter, and AT86's text ("letter <L> fills no seat of this card") is false for both. Add a form: "letter <L> is seat @<i>'s: name it as `@<i>`, `ms1@<i>` or `signer@<i>`" (for the hot child's letter, "… or the hot device as `hot`").
- **M-7** (from 61f38b14). `--held` takes seats (AT33), so a runner cannot declare a seatless hot parent held. In cells 11 and 12 the AT47-versus-AT48 choice (design 1329-1334) cannot be made from the inputs. Let `--held` take the hot parent's letter too.
- **M-8** (from 61f38b14). §2.1 (320-321) runs §5c's `--hot-on` checks "except the at-floor test". §5c lists the index-equals-floor clause separately from the "is newer than … let the search take a new child" and "shares index" refusals (SPEC:16959-16975). A `--sibling` card with a newer child of P, which the History bullet itself recommends, then either refuses the room successor with advice it cannot follow or does not refuse at all. Name the clauses skipped: "the history-floor clause and the newer-or-shared-index clause".
- **M-9** (from 61f38b14). §2.1's AT85 trigger reads "a `--compromised` card naming it". The §5c retired check it says runs refuses a retired child at <j> **or above**, including another set's compromised child above <j>. Say which: the narrow list, or §5c's "at or above".
- **M-10** (from 61f38b14). AT18, AT81 and §2.1 (311) give the record form as "`--hot-key` (its records at the new round's path <path>)". The record form needs a record at each of m/86', 84', 49' and 44' /coin'/0' plus the hot path (SPEC:17845-17848). Write "its records at the four account paths and at the new round's hot-seat path <path>".
- **M-11** (pre-existing; AT84 makes it sharper). A carry-over that keeps @<h> on a keyless card takes the hot key "from … the `--keys` given" (design 312-314), that is, the hot seat's mk1 plate. But today's no-key refusal lists "every seat but the hot one, whose key is derived" (SPEC:21699-21708), and AT84 now refuses `--hot-child`. Say that a carry-over's no-key list names @<h> and its mk1 plate.
- **M-12** (pre-existing). `--hot`, `--hot-on` and `--hot-child` with `--addendum-to` are undecided (§2.1 rules them only for `--supersedes`). For example, an addendum's cheap-wallet child of P would sit beside the base card's hot entry with no stated history role. Refuse them with `--addendum-to` in one sentence, or rule otherwise.

## Nits

- **N-1** (from 61f38b14). AT82 prints "give `--hot-child <Y>:<len'>`", and <Y> is not defined. Say "<Y> the letter <reason> names".
- **N-2** (from 61f38b14). For a fresh seatless parent letter, AT15 ("seed letter <L> at seat @<i> is already used", design 1585) names a seat that does not exist (§2.1 270-271).
- **N-3** (pre-existing). AT40 says "a child of <L>", where the r3 convention names the hot parent <P>.
- **N-4** (from 61f38b14). §4.2 procedure 3 step 3 (1135-1138), AT21 (2) and AT22 speak of "the seed that replaces its parent's seat". A seatless root-made hot parent has no such seat. Use "the seed that replaces its parent".

---

Fold accounting: of these findings, 2 I, 10 M and 3 N come from the previous
round's fix commit `61f38b14`. M-11, M-12 and N-3 are pre-existing.
`61f38b14` was authored at high effort under the stop-and-ask rule. Its
texts are the advice's, verbatim: I-1 sits in sweep 2's text, and I-2 in
the interaction between the placeholder paragraph and C-1 text (7). No
earlier r3 finding reopens. C-1's seat-parent cells (1-10, 19) and I-1's
room-successor cells (14-16) are closed.

C / I / M / N: 0 / 2 / 12 / 4
