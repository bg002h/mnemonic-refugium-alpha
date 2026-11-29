# Fold J design note: pre-spec review r5 (scoped to the r4 fold)

**Counts: 0 Critical / 3 Important / 5 Minor / 5 Nit.**

Artifact: `design/DESIGN_fold_J.md` at `ecab0ccc` (branch `spec/fold-j`,
head `a1729861`). Diff reviewed: `git diff 29e4477d ecab0ccc --
design/DESIGN_fold_J.md` (r4 fold `21a8dfe1`, stop-question texts
`ecab0ccc`). Inputs: `fold-j-design-r4.md`, `fold-j-design-r4-fold.md`,
`fold-j-design-r4-fold-addendum.md`. Normative: `design/SPEC_refugium_mr1.md`.
The r4 fold, and its addendum, were authored by Fable at high effort.

Machine checks run for this review: `cargo build --locked` finished, `mr
0.1.0-dev (a1729861)`. `mr create --help` lists `--hot-child`,
`--first-hot-child`, `--seeds`, `--role`, `--retire-child`, `--hot-record`,
`--hot-key`, `--hot-parent-passphrase`, `--hot-parent-fp`, `--room`,
`--root`, `--shapes`, `--sibling`, `--compromised`, `--keys` and `--word1`.
`--supersedes`, `--replace`, `--root-first-card` and `--addendum-to` are
absent, which is expected. `create` refuses an empty `--role`
(`crates/mr-cli/src/create.rs:1913`), so every successor run carries roles.
`--hot-parent-fp` is optional when no seat has the parent's letter, and
accepted when given (`crates/mr-codec/src/hotrecord.rs:380-440`). SPEC
16959-16975, 17134-17140 and 17842-17850 were re-read: M-8, M-1 and M-10
cite them correctly.

**Answer to the one question.** r4 I-2 is closed. r4 I-1 is closed on
the path it described: a seatless hot parent is compromised and nothing
else is. The folded minors close, except as noted below. The fold opens
three new Importants, all in the seatless cells:
- The new AT15 form refuses `--hot-child <P>` itself. That blocks the
  seatless **kept** path in both successor kinds, which is the most common
  journey: a phone stolen and a dedicated hot-parent seed (I-1).
- The seatless **replaced** command drops every other replaced seat. A
  signer that held both a cold seat's seed and the seatless parent then
  leaves the thief a key on the successor (I-2).
- AT80's seatless form prints `<P'>`, which has no value in that run (I-3).

---

## Case table (r4 method, seatless and changed cells)

CO = carry-over successor, RM = room successor. "Thief derives?" asks
whether a holder of what was lost derives a successor key.

| # | kind | hot seat | parent's seat | lost | literal texts, r4 fold applied | thief derives? | command runs? | verdict |
|---|---|---|---|---|---|---|---|---|
| 1-7, 19 | CO/RM | replaced | a seat: kept, privacy- or seed-replaced, root-made | phone / parent / root | AT47 and AT80 unchanged for seat parents. AT77 now prints `<k>` new and `<j>` old | no | yes | OK (I-2 closed) |
| 11 | CO | replaced | fills no seat, kept | phone (`hot`) | AT47 kept line: `--replace @<h> --hot-child B:24 …`. `create`: B is used by the predecessor (hot entry, SPEC:17650; "used" per §3.2 and F3 §2.5), and the hot parent fills no seat, so the **new AT15 form fires**. Its remedy is "make a new seed". AT80's first seatless branch prints the same refused flag | no | **no** | **I-1** |
| 11b | CO | replaced | fills no seat, kept | phone, record form | as 11. AT15 keys on the letter, not on the source | no | **no** | **I-1** |
| 12 | CO | replaced | fills no seat, compromised | `signer@B` only | AT86 admits B. @<h> joins the thief's keys. AT16's one-letter form for P' and the clean-signer line print. Command: `--replace @<h> --hot-child P':24 --first-hot-child P'`. AT15's new form does not fire, since P' is fresh | no | yes | OK (r4 I-1 closed) |
| 12b | CO | replaced | fills no seat, compromised | `signer@0 signer@B` (one signer held A and B; the ITEM table says to name one item per seed) | The cold text prints `--replace @0 --keys @0=KEY`. The hot line then says "the command reads" `--replace @<h> --hot-child P':24 …`, with no `--replace @0` and no `--keys`. The two letters can also collide: cold `<L>` and AT16's `<P'>` are each "a fresh letter" | **yes**: run as printed, the command keeps @0's seed. Run the cold command alone, and it keeps B's child (seatless, so AT83 cannot fire) | the printed command runs, but it gives a wrong card | **I-2** |
| 12c | CO | replaced | fills no seat, compromised | user drops `--hot-child` | AT80's seatless form: both branches, as ruled. The second branch prints `<P'>`, which is undefined in this run | no if she takes branch 2 | placeholder | **I-3** |
| 12d | CO | replaced | fills no seat, root-made, new root | `root` + `--root-letters …B…` | AT47's root parenthetical names "seat @<p>". The seatless command says "seed <P'> in `--seeds`", but `create` derives P' | no | ambiguous | M-5 |
| 13 | CO | kept | fills no seat, compromised | parent | `lost-or-stolen` adds @<h> and routes to 12 | — | — | via 12 |
| 14s | RM | kept | fills no seat | nothing (AT18 no room) | AT18 and AT81 print `--hot-child B:24`. AT15's new form fires (I-1). AT15's fix (new seed) gives `--hot-child P'`, and AT82 then refuses (letter differs from the entry) and sends her back to B. The loop has no exit unless she reads AT81's "add `--replace @<h>`" | n/a | **no** | **I-1** |
| 18s | RM via AT21 (2) | kept | fills no seat, not root-made | none | AT21's new M-3 clause prints AT18's hot line and `--hot-child B:<len>`: as 14s | n/a | **no** | **I-1** |
| 20 | RM | not in the new shapes | any | nothing | AT81 now needs "`--shapes` uses @<h>". A room successor given a template instead of `--shapes` is unspecified | n/a | — | M-2 |
| 21 | CO | replaced | a seat with no carrier (`--destroyed`) | nothing | AT43 and the replaced-seat list now include @<h>. But AT47's kept test reads only AT41's list (empty here), so the **kept** line prints `--hot-child <P>` with seed P, which was destroyed. AT82 then gives P' | no | not as printed; AT82 rescues | M-1 |
| 22 | any | replaced | any | any | AT77 prints `<k>` new and `<j>` old, `<len>` new and `<len'>` old. Seatless ending added | — | correct | OK |
| 23 | CO | replaced | P' or fresh seatless, no `--first-hot-child` | — | History bullet now names `--first-hot-child <P'>` | no | — | OK (M-1 r4 closed) |
| — | `lost-or-stolen` | — | — | `signer@K`, K the hot child's letter | AT86's new second form tells her to name `@<h>`, `ms1@<h>` or `signer@<h>`. No text defines those items for the hot seat, and `--destroyed signer@<h>` would report @<h> as having no carrier | no | over-action | M-3 |

---

## Important

### I-1. AT15's seatless form refuses `--hot-child <P>`, the hot parent's own letter, so the seatless kept path cannot run (from r4 fold, `ecab0ccc`, N-2 text)

**Cells:** 11, 11b, 14s and 18s: every successor that keeps a seatless hot
parent.

**Where.** AT15 (design 1596): "Or, printed when `--hot-child` names a
used letter and the hot parent fills no seat: "seed letter <L>, the hot
child's new parent's, is already used by card <d> of this set's chain:
…"". The trigger does not exclude <P>. <P> is always a used letter: the
predecessor's hot entry names it (SPEC:17650, "a role … lists it and the
hot entry names its letter"). "Used" means named by any card given to
the run (§3.2, design 861-865; F3 §2.5 "a letter any card given to the run
has used"). §2.1 (design 274-276) intends AT15 to refuse only a *fresh*
letter that turns out to be used. The row's text does not say so.

**Literal failing case.**
1. Alice's hot seat @2 is a child of B, a dedicated seed that fills no
   seat (SPEC:17648-17651). Her phone is stolen. She runs `mr
   lost-or-stolen CARD hot --held …`. AT47's kept line prints the `hot`-only
   command `mr create --supersedes … --replace @2 --hot-child B:24 …`, with
   seed B in `--seeds`.
2. She runs it. `--hot-child` names B, a used letter, and the hot parent
   fills no seat, so `create` prints "seed letter B, the hot child's new
   parent's, is already used by card <d> of this set's chain: …" and the
   free-letter list. B is not a new parent. The printed command cannot run.
3. AT80's seatless branch for "only the hot device was taken" prints the
   same refused flag.
4. Room successor (AT18 or AT81, or AT21 (2) through the M-3 clause): she
   gives `--hot-child B:24`, and AT15 refuses it. She follows AT15 and
   gives `--hot-child P':24`. AT82 then refuses: the letter is not the
   entry's, "give `--hot-child B:<len'>`". The refusals loop. The only
   exit is AT81's last clause, `--replace @<h>`, which forces a new hot
   wallet she did not need.

The outcome is safe but blocks her: no seatless card can keep its hot
parent across a successor, which contradicts §2.1, AT47, AT80, AT81 and
AT18.

**Fix (exact text).** In AT15, replace "Or, printed when `--hot-child`
names a used letter and the hot parent fills no seat:" with "Or, printed
when the hot parent fills no seat and `--hot-child` names a used letter
other than <P>, the parent the predecessor's hot entry names:". In §2.1
(design 275-276), replace "AT15 refuses a used one" with "AT15 refuses a
used one other than `<P>`".

### I-2. The seatless replaced command drops every other replaced seat, so a signer that held a cold seat's seed and the seatless parent leaves the thief a key on the successor (from r4 fold, `21a8dfe1`; the text is r4 I-1's own fix, folded verbatim)

**Cell:** 12b. Also any seatless replaced run where AT41 or AT43 lists a
seat besides @<h>, for example `root` with a seatless root-made parent.

**Where.** AT47 (design 1628). The seat-parent command reads "`… --replace
@<p> --replace @<h> … --keys @<p>=KEY … --hot-child <P'>:<len>
--first-hot-child <P'> …`". The "…" after `--replace @<h>` and after
`--keys` carries the other replaced seats. The seatless sentence then
says "**the command reads** "`mr create --supersedes <card strings>
<chain flags> --replace @<h> --hot-child <P'>:<len> --first-hot-child
<P'> …`"". It has no slot for another `--replace` or any `--keys`. Its
own lead-in prints the clean-signer line itself, which assumes the cold
text did not print, that is, a hot-parent-only run. The row's last
sentence ("The replaced seats are AT41's or AT43's list") contradicts the
printed command. An implementer must choose between them. Separately,
"AT16's one-letter form for <P'>" and the cold text's "fresh letter <L>"
are each computed as "a fresh letter", and nothing makes them differ.

**Literal failing case.**
1. Alice's signer held seat @0's seed A and the seatless hot parent B. It
   is stolen. As the ITEM table says ("name one per seed it held"), she
   runs `mr lost-or-stolen CARD signer@0 signer@B --held …`. AT41 lists
   @0 and @2.
2. The cold text prints, because a seat other than the hot seat is
   replaced: "next: fresh letter <L> …", AT76 for @0, and "`mr create
   --supersedes … --replace @0 … --keys @0=KEY …`". The seatless hot line
   follows: AT16's one-letter form for <P'> and "the command reads `mr
   create --supersedes … --replace @2 --hot-child <P'>:24 --first-hot-child
   <P'> …`".
3. She runs the command the text calls *the* command. `create` has no
   record that A is compromised, so it carries @0 over. The successor
   keeps the thief's seed at @0, and every shape that uses only @0 and
   kept seats is carried over unswept. Where @0 alone satisfies a path
   (owner-heir's owner path), the thief spends it.
4. If she runs the cold command instead, @2 is not replaced. Its parent
   fills no seat, so AT83 cannot fire, and the successor keeps B's child,
   which the thief derives (r3 C-1's outcome).
5. If `<L>` and `<P'>` print as the same letter, she makes two seeds at
   one letter, and `create` refuses with a fingerprint or letter text
   that does not explain the cause.

**Fix (exact text).** In AT47, replace the sentence beginning "for a
parent that fills no seat, AT16's one-letter form for <P'> …" up to "…
listed by the creator's role." with:

"for a parent that fills no seat, AT16's one-letter form for <P'> (a free
letter other than each fresh letter this run prints for a replaced seat)
and, unless the text above printed it, "load the new seed's words on a
clean signer (never one that was at the scene)" print before this line;
the command reads "`mr create --supersedes <card strings> <chain flags>
--replace @<h> --hot-child <P'>:<len> --first-hot-child <P'> …`" when
@<h> is the only replaced seat, else "`mr create --supersedes <card
strings> <chain flags> --replace @<i> … --replace @<h> --keys @<i>=KEY …
--hot-child <P'>:<len> --first-hot-child <P'> …`", @<i> each other seat
replaced; in both, seed <P'> is in `--seeds` and listed by the creator's
role."

### I-3. AT80's seatless form prints `<P'>`, which has no value in the run that prints it (from r4 fold, `21a8dfe1`; r4 I-1's fix text, folded verbatim)

**Cell:** 12c.

**Where.** AT80 (design 1661), seatless form. It is printed when
`--hot-child` "is absent or names <P>", and it says "make a new parent
seed at a fresh letter <P'>, list it in your creator role, and give
`--hot-child <P'>:<len> --first-hot-child <P'>`". §7.2's convention
(design 1547) defines `<P'>` as "the letter of the seed that replaces
seat `@<p>` on the successor". That seat does not exist, and the run
names no new parent. An implementer must choose between printing a
literal "<P'>", picking a letter (which §3.2 forbids: "`create` does not
pick it … Every text that asks for a new seed prints the free letters as
word ranges (AT16)"), or printing the AT16 list. This is the only
new-seed text that prints no AT16 list.

**Literal failing case.** Cell 12 with `--hot-child` dropped. Read
literally, the refusal prints "make a new parent seed at a fresh letter
<P'> … give `--hot-child <P'>:24 --first-hot-child <P'>`", with angle
brackets and no free letters listed. She guesses a letter. If it is
used, AT15 catches it, so no key is lost. But the text is not
determined by the design, and it breaks §3.2's rule.

**Fix (exact text).** In AT80's seatless form, replace "make a new parent
seed at a fresh letter <P'>, list it in your creator role, and give
`--hot-child <P'>:<len> --first-hot-child <P'>`, with seed <P'> in
`--seeds`" with "make a new parent seed at a free letter (below), list it
in your creator role, and give `--hot-child LETTER:<len>
--first-hot-child LETTER`, LETTER its letter, with that seed in `--seeds`",
followed by AT16's list form.

---

## Minors (one line each, with fix text)

- **M-1** (from r4 fold, M-4). AT47's kept test reads only "@<p> not among the seats AT41 lists". In a `--destroyed`-only run (cell 21) that list is empty, so the kept line asks for seed P, which was destroyed (AT82 rescues). Fix: "@<p> not among the seats AT41 or AT43 lists".
- **M-2** (from r4 fold, M-2). "`--shapes` uses @<h>" (AT18, AT81) leaves undecided a room successor given a template (`mr create` takes "a template or `--shapes`", design 1574-1575). Fix: "and the successor's shapes (`--shapes` or the template) use @<h>", and the same words in §2.1's M-5 bullet.
- **M-3** (from r4 fold, M-6). For the hot child's letter, AT86's second form points to `@<h>`, `ms1@<h>` and `signer@<h>`. No text defines those items for the hot seat: AT42's `signer@<i>` advice ("restore … from <L>'s ms1 plate") is wrong for a hot child, and `--destroyed signer@<h>` would report @<h> as having no carrier. Fix: for the hot child's letter, "`<item>`: letter <L> is the hot seat @<h>'s child: name the hot device, or any device or backup synced with it, as `hot`".
- **M-4** (from r4 fold, `ecab0ccc`). AT15's seatless form ends "…: …". §7.2 defines "…" as "flags the run's own refusals name", so the text is undetermined. Fix: spell out "a letter is never reused within a chain while its plates are kept. Make a new seed at a free letter. ".
- **M-5** (pre-existing r3; sharper after r4). For a seatless root-made parent with `--root -` (cell 12d), AT47's root parenthetical says "<P'> is the letter of the new root's mask that fills seat @<p>", and the seatless command says "seed <P'> in `--seeds`". Fix: add to the seatless substitution "and, with `--root -`, "that makes the new parent" in place of "that fills seat @<p>", with no seed <P'> in `--seeds`".

## Nits (one line each, with fix text)

- **N-1** (from r4 fold, `ecab0ccc`; the author's first bookkeeping point, ruled a finding). The Status paragraph's r4 sentence lists N-2 as neither folded nor deferred, so one of r4's four Nits is unaccounted. Fix: after "N-1 and N-4 with the reviewer's fix texts", add "; N-2 and AT77's seatless ending (the fold's re-walk) with the texts the owner accepted 2026-10-13".
- **N-2** (from r4 fold, `ecab0ccc`; the author's second point, ruled a finding). AT77's source column does not cite the seatless ending's origin. Fix: append "; r4 fold re-walk, cell 12 (owner 2026-10-13)".
- **N-3** (from r4 fold, M-5). "plain or root-made, with `root` named plain" (design 1314-1316) can be read as qualifying the plain branch too. The next clause ("a plain item naming the parent's seed adds the hot seat as well") still adds the hot seat, so no result changes. Fix: "(its parent's seat named plain, or root-made with `root` named plain; or, for a parent that fills no seat, its letter named plain, or in `--root-letters` with `root` named plain; …)".
- **N-4** (from r4 fold, I-1). AT80: "print the replaced form without "(seat @<p>)" and without `--hot-parent-fp`" leaves "`--hot-parent-passphrase` and" dangling. Fix: "… and without "and `--hot-parent-fp <fp>`, seed <P'>'s master fingerprint", ending "and `--hot-parent-passphrase`"".
- **N-5** (from r4 fold, I-1). AT47's seatless replaced line keeps "`--hot-parent-fp`" in its record branch, which AT80 drops (harmless: the code accepts an unneeded fp). Its closing words "with seed <P'> in `--seeds`" also contradict the line's "or with the new child's `--hot-record` …". Fix: add "and without `--hot-parent-fp`" to the seatless substitution, and write "with seed <P'> in `--seeds` (or the new child's records) and listed by the creator's role".

---

## Not raised

- **Owner-ruled.** AT80's seatless form leads with neither branch. A user
  who gives `--hot-child B:24` with seed B after B was stolen still gets
  a child of B, because `create` cannot tell kept from replaced there.
  This is r4 I-1's settled residual.
- **Deferred.** M-7, M-9, M-11, M-12 and N-3 of r4.
- **Out of scope (pre-existing).** Whether a successor's `--role` must
  match the predecessor's, and whether a replaced seatless parent's
  bundle-list entry is carried. AT47 and AT80 now say "list it in your
  creator role", and `create` requires `--role` on every run, so this is
  mechanically possible. It is a fresh-audit question, outside this
  round's scope; it may deserve a J1 spec line.

## Fold accounting

- From the r4 fold (author Fable, high effort): all 3 I, 4 of 5 M and all
  5 N.
  - I-1, M-4, N-1 and N-2 come from `ecab0ccc`, the owner-accepted
    stop-question texts and their bookkeeping.
  - I-2, I-3, M-1, M-2, M-3, N-3, N-4 and N-5 come from `21a8dfe1`.
- I-2 and I-3 sit in r4 I-1's own fix text, which the fold applied
  verbatim. The defect is the r4 reviewer's, not the fold author's
  transcription.
- M-5 is pre-existing (r3).
- No r4 finding reopens.

C / I / M / N: 0 / 3 / 5 / 5
