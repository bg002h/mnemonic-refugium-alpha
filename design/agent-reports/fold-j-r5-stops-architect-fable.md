# Fold J r5 fold: the three stop questions, architect answer (Fable)

Repo `/scratch/code/shibboleth/mr-fold-j`, branch `spec/fold-j`, head
`4b273a9f`. Inputs read: `fold-j-design-r5-fold.md` ("Stop questions" and
the re-walk table), `fold-j-design-r5.md` (M-5, N-1, I-2, I-3), FOLLOWUPS
`mr-fold-j-design-r5-deferred-minors` (FU:2863-2881), the design note's
Status paragraph (design 3-31), §2.1 (253-306), §3.2 (830-913), §3.3
(915-932), §4.5 (1249-1346), §7.2 conventions (1535-1549), rows AT15, AT16,
AT47, AT77, AT80, AT82, AT83 (1596, 1597, 1628, 1658, 1661, 1663, 1664), O29
and O31 (1700-1745); SPEC:13901-13906 (the hot child in root mode),
17648-17651 (a parent that fills no seat), 22106-22114 (`create`'s letter
checks: "two seeds of one letter" is a refusal). Settled rulings r1-r5 are
taken as given; nothing outside the three cells was audited. The bar for
folding a deferred item now: a printed text would give a wrong card, a wrong
seat binding, an unrunnable command, or leave a thief a key.

**Picks.** Q1: (a). Q2: (a), with (c)'s sentence recorded as the fix text.
Q3: (b), in the Status paragraph's existing form. None of the three blocks.

---

## Q1. Cell 12d (seatless root-made parent, `root` lost, `--root -`): M-5

**Pick: (a), keep M-5 deferred.**

**Walk of the texts as they stand** (AT47, design 1628). Alice's root made
B (the seatless hot parent), C (@0) and D (@1); the root is stolen; she
runs `mr lost-or-stolen CARD root --root-letters B,C,D --held …`. The
thief's keys are @0, @1 and @<h> (§4.5 "What it computes", 1312-1316).
AT47 prints:
1. the cold text (a seat other than the hot seat is replaced): fresh
   letters, AT76 per seat, and the command "`mr create --supersedes <card
   strings> <chain flags> --replace @<i> … --keys @<i>=KEY …`". This text
   has **no `--root -` form at all**: the only route it prints is ordinary
   seeds at fresh letters.
2. the hot line, parent replaced, seatless substitution: "its parent B is
   replaced: the successor takes a first hot child of a new parent seed
   … <P'> the fresh letter you choose for the new parent, which your
   creator role lists", preceded by AT16's one-letter form for <P'> and
   followed by form 2: "`… --replace @0 --replace @1 --replace @<h> --keys
   @0=KEY --keys @1=KEY … --hot-child <P'>:<len> --first-hot-child <P'>
   …`", "seed <P'> in `--seeds`".
3. the root parenthetical, which prints in every `root` run: "with `--root
   -`, <P'> is the letter of the new root's mask that fills seat @<p>;
   `create` derives that seed". In this cell `<p>` has no value.

**Against the bar.**
- *Ordinary-seed route* (the one the printed command gives): she makes
  seed P' from new entropy, lists it in her creator role, gives it in
  `--seeds`. The command runs; AT15 does not fire (P' is fresh); the
  thief, holding the old root, derives nothing of P'. Card correct, seat
  binding correct (a new seatless parent, AT77's seatless ending). This
  is the re-walk's "thief derives? no".
- *New-root route* (the aside): the only wrong words are "fills seat
  @<p>", an undetermined placeholder in a parenthetical, and the
  "seed <P'> in `--seeds`" clause, which the same parenthetical already
  contradicts with "`create` derives that seed". A reader who takes the
  aside knows the seed is derived. And this route is **not yet
  specifiable**: `create --supersedes --root -` needs to know which seats
  the old root made, which is O31 (design 1733-1743, "Until it is
  decided, AT22 cannot be printed"), owned by the J2 spec. Nothing
  printed today lets her run it either way.
- So leaving M-5: no wrong card, no wrong binding, the printed command
  runs, no key to the thief. Not Critical/Important. **Deferral stands.**

**Why not (b).** M-5's fix text is also incomplete for the cell, so a
separate commit now would not close 12d:
- AT16's one-letter form ("fresh letter <P'>: choose word 1 from <P'>'s
  words") still prints before the hot line (I-2's text), but a new root's
  child has no word 1 to choose; its letter is fixed at `mr root
  --letters` (§3.3, 923). M-5 does not touch that sentence.
- The cold text (item 1 above) prints no `--root - --root-first-card`
  form, so the new-root route is an aside for the cold seats too.
- The route depends on O31. The seatless root-made parent is not even a
  "root-made seat" (§2.1 281-282 counts @<h> root-made "when @<p> is";
  there is no @<p>), so the O22 "every root-made seat" check needs a
  seatless clause from the same spec author.
These belong together in the J1 spec's root-successor hot line, where
the FU already sends M-5. The r3 fold wrote the parenthetical for the
seat case (`fold-j-design-r3-advice.md:174-175`); the seatless parent
came with r4 I-1, which is why it was never adapted.

**If the owner folds M-5 anyway**, the exact text (so the two architects'
answers can be compared): in AT47 (design 1628), in the seatless
substitution, after `and "the fresh letter you choose for the new parent,
which your creator role lists" in place of "for seat @<p> above"`, insert:
`, and, with `--root -`, "that makes the new parent" in place of "that
fills seat @<p>", with no seed <P'> in `--seeds``. Source column: add
"; review r5 M-5". I do not recommend it: see above.

**Optional, no design change:** append to FU:2873 (the M-5 line) the
clause "; the fix is partial: AT16's one-letter form still prints in a
`root` run, the cold text has no `--root -` form, and the route waits on
O31". This only sharpens what the J1 author inherits.

---

## Q2. AT80's free-letter list and this run's `--seeds` letters (12b + 12c)

**Pick: (a), file as a deferred minor, with (c)'s sentence as its fix
text.** Not blocking.

**Walk.** Signer held A (@0) and the seatless parent B; she runs
`lost-or-stolen … signer@0 signer@B`, gets I-2's form 2, drops
`--hot-child`/`--first-hot-child`, and runs `create --supersedes … --replace
@0 --replace @<h> --keys @0=KEY --seeds <L>` (L the new @0 seed). AT80's
seatless form prints, then AT16's list form. "Free" is "a letter that no
card given to `create` names" (§3.2, 860-861): L is in `--seeds` but no
card names it yet, so L is listed. Two readings:
1. She **makes a new seed in L's range** (AT16's instruction, "Choose word
   1 from a free letter's words"). `--seeds` now has two seeds of letter
   L. `create` refuses: "two seeds of one letter" is a letter check over
   the seat map (SPEC:22112). Safe, recoverable (she makes another seed at
   another letter), but the refusal does not name the cause, exactly as
   r5 I-2 step 5 described for `lost-or-stolen`'s side of the same
   collision.
2. She **reuses @0's seed L as the parent** (`--hot-child L:24
   --first-hot-child L`, seed L already in `--seeds`). §2.1 (274-276)
   accepts it: `<X>` may be "a fresh letter (a new parent, which a role
   lists)", and AT15 fires only on a used letter. The parent then fills
   seat @0, which SPEC:17648-17649 allows ("It may fill a cold seat of
   this card"). AT83 cannot fire (@<h> is in `--replace`). The card is the
   one her flags describe; AT77 prints its seatless ending "a child of the
   new parent seed", which is now slightly off (the parent fills @0), a
   report-line nit. The thief holds A and B, not L: derives nothing.

**Against the bar.** Reading 1: the command she assembles cannot run, but
AT80 printed no command with L in it; she chose L from a list of several,
and the refusal is safe. Reading 2: a valid card, a binding she typed, no
key to the thief. Neither is a wrong card, a wrong binding forced by the
text, a printed command that cannot run, or a leaked key. **Minor.**

**Why (c) over (b) as the recorded fix.** (b) patches AT80 only. Every
AT16 list `create` prints has the same hole: AT15's list after a refused
letter, AT17's "used <list>", AT21 (1)'s "<free letters>", AT80. A run
whose `--seeds` or `--word1` already gives a letter must never list it as
one to make a seed at, because `create` refuses two seeds of one letter.
One sentence in §3.2 covers all of them, and it is the rule I-2's text
already applies on the `lost-or-stolen` side ("a free letter other than
each fresh letter this run prints for a replaced seat").

**Exact texts.**
- FU entry `mr-fold-j-design-r5-deferred-minors`, after the N-5 line
  (FU:2878), a new line:
  `  - F-1 (fold r5 re-walk, stop question 2; not in the report): in `create`, AT16's list form after AT80's seatless form (and after AT15, AT17 and AT21) counts as free each letter this run's `--seeds` or `--word1` gives for a replaced seat, since no card names it yet; a user who makes the new parent at that letter gives two seeds of one letter, which `create` refuses (SPEC:22112) without naming the cause, or reuses that seat's seed as the parent, which then fills a seat. Fix (§3.2, "Choosing the fresh letter", after the AT16 sentence): "In a `create` run, that list also leaves out each letter the run's `--seeds` or `--word1` gives: a seed given to the run is not one to make again, and `create` refuses two seeds of one letter."`
  And in the entry's "Where:" line (FU:2867), add "§3.2" after "§2.1".
- If the owner prefers to fold (c) now instead: §3.2 (design 866-873),
  after "(AT16; a letter L is BIP-39 words 128·L … 128·L + 127,
  SPEC:82-83)." insert the sentence quoted above. No §7.2 row changes, so
  no re-approval mark; AT16's source column could gain "; fold r5 stop 2".

---

## Q3. The Status paragraph has no r5 sentence

**Pick: (b).** Not blocking: the Status paragraph prints nothing and binds
nothing. But it is the fold's own bookkeeping, which every earlier fold
wrote in the same paragraph (r1-r4, design 10-31), and the next reader of
the note (the J1 spec author) reads it first to learn which reviews are
folded. It is not a deferred Minor: N-1 is about the r4 sentence
(missing N-2) and stays deferred; adding the r5 sentence does not touch
the r4 sentence.

**Exact text.** Design line 31, after "Every §7.2 row the r4 fold changed
is marked there likewise.", append (same paragraph, same form as the r4
sentence):

`**Pre-spec review r5** (`design/agent-reports/fold-j-design-r5.md`, 0C/3I/5M/5N) is folded (owner 2026-10-13: I-1, I-2 and I-3 with the reviewer's fix texts; M-1 to M-5 and N-1 to N-5 filed as FU `mr-fold-j-design-r5-deferred-minors`). Every §7.2 row the r5 fold changed is marked there likewise.`

The fold report's draft (b) lacks the last sentence; the three changed rows
(AT15, AT47, AT80) carry the r5 mark, so the sentence is true and keeps
the paragraph's pattern. No model id or email enters the note.

---

## Summary table

| Q | pick | blocks by the bar? | why |
|---|---|---|---|
| 1 | (a) M-5 stays deferred | no | the printed command is the ordinary-seed route, which runs and leaks no key; the `--root -` aside is undetermined in one placeholder but already says "`create` derives that seed", and the route waits on O31 (J2); M-5's fix is partial anyway |
| 2 | (a) defer, record (c) as the fix | no | picking the `--seeds` letter gives a safe but unexplained refusal, or a valid card the user typed; no printed command fails as printed; (c) is one §3.2 sentence that fixes every `create` AT16 list |
| 3 | (b) add the r5 sentence | no | bookkeeping only; same form as r1-r4; leaves N-1 deferred |

C / I / M / N: n/a (consult; no new finding raised beyond stop question 2's
item, which is a Minor to file)
