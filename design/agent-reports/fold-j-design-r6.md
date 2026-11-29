# Fold J design note: pre-spec review r6 (scoped to the r5 fold)

**Counts: 0 Critical / 2 Important / 4 Minor / 3 Nit.**

Artifact: `design/DESIGN_fold_J.md`, branch `spec/fold-j`, head `eeb52654`.
Diff reviewed: `git diff 7a023f3d 0d6e66fd -- design/DESIGN_fold_J.md
design/FOLLOWUPS.md` (r5 fold `aff50afd`: AT15, AT47, AT80, §2.1 line 280;
FOLLOWUPS `3da0a390`; owner-ruled bookkeeping `0d6e66fd`). Inputs:
`fold-j-design-r5.md`, `fold-j-design-r5-fold.md`,
`fold-j-r5-stops-architect-opus.md`, `fold-j-r5-stops-architect-fable.md`.
Normative: `design/SPEC_refugium_mr1.md`. Line numbers are at `eeb52654`
(AT15 1600, AT47 1632, AT80 1665, AT84 1669, "…" convention 1581, §4.5
"What it computes" 1312-1322).

Machine checks run for this review: `cargo build --locked` finished, `mr
0.1.0-dev (eeb52654)`. `mr create --help` has `--hot-child`,
`--first-hot-child`, `--seeds`, `--word1`, `--keys`, `--retire-child`,
`--hot-record`, `--hot-key`, `--hot-parent-passphrase`, `--hot-parent-fp`,
`--role`, `--room`, `--root` and `--sibling`. `--supersedes`, `--replace`,
`--root-first-card` and `--addendum-to` are absent, which is expected.

**Answer to the one question.**
- **r5 I-1 is closed.** AT15's seatless form now exempts <P>, so
  `--hot-child B` passes in cells 11, 11b, 14s and 18s.
- **r5 I-3 is closed.** AT80's seatless second branch prints AT16's list
  and a user-filled LETTER.
- **r5 I-2 is closed only on one reading, which the text does not decide.**
  The fix gives the seatless hot line a command that names every replaced
  seat, but the cold text above it still prints its own complete
  command. Run as printed in cell 12b, that command leaves the thief B's
  child, which was r5 I-2's step 4, and nothing refuses it (r6 I-1).
- **One adjacent cell is still open.** The kept-parent line is the same
  shape as I-2 mirrored, and the r5 fold left it alone. When the phone
  and another seat's seed are both taken, it prints no command that names
  both. The only printed command leaves the thief the stolen phone's
  child (r6 I-2). The defect predates r5 (r3), and the r5 reviewer's case
  table never tested this cell. Since r5 I-1's fix, it is also reachable
  for seatless parents.

---

## Case table (r4/r5 method)

CO = carry-over successor, RM = room successor. "Thief?" asks whether a
holder of what was lost keeps or derives a key on the successor when the
printed text is followed literally.

| # | kind | hot seat | parent | lost / input | literal texts (r5 fold applied) | thief? | runs? | verdict |
|---|---|---|---|---|---|---|---|---|
| 11 | CO | replaced | seatless, kept | `hot` | AT47 kept, `hot`-only command `--replace @2 --hot-child B:24`, seed B. AT15 exempts <P> = B | no | yes | OK (r5 I-1 closed) |
| 11b | CO | replaced | seatless, kept | `hot`, record form | as 11 | no | yes | OK |
| 14s / 18s | RM | kept | seatless | none (AT18, AT81, AT21 (2)) | `--hot-child B:24`; AT15 exempts B; AT82 third form passes (same child) | n/a | yes | OK |
| 14s-u | RM | kept | seatless | user types `--hot-child A:24`, A a used seat letter | AT15's seatless form fires (its trigger has no `--replace @<h>`) and says "make a new seed". AT82 then sends her back to B. Order undecided | n/a | after 2 refusals | M-1 |
| 12 | CO | replaced | seatless, stolen | `signer@B` | form 1: `--replace @2 --hot-child P':24 --first-hot-child P'`, P' printed by AT16's one-letter form | no | yes | OK |
| 12b | CO | replaced | seatless, stolen | `signer@0 signer@B` | The cold text prints `--replace @0 --keys @0=KEY` as a complete command, then form 2 `--replace @0 --replace @2 --keys @0=KEY --hot-child P':24 --first-hot-child P'`. Form 2 is right. The first command, run as printed, carries @2 (child of B); AT80, AT83 and AT84 cannot fire | **yes, on the first command** | yes | **I-1** |
| 12c | CO | replaced | seatless, stolen | `--hot-child` dropped | AT80 seatless: branch 2, LETTER, AT16 list | no (branch 2; owner-ruled residual otherwise) | yes | OK (r5 I-3 closed) |
| 12c-u | CO | replaced | seatless | `--hot-child A:24`, A used, neither source | AT80's forms cover absent, <P> and fresh letters only. AT15's seatless form also applies. Which fires is undecided | no | refusal | M-2 |
| R1 | CO | replaced | seat @1, root-made | `root` (root made @0 = A, @1 = P) | AT41 lists @0, @1, @2. Seat-parent command `--replace @1 --replace @2 … --keys @1=KEY …`. By §7.2's "…" (1581, "flags the run's own refusals name"), --replace @0 is not in it, and r5's form 2 now spells out the other seats only for the seatless parent | **yes (@0)** | yes | **I-1** |
| R1b | CO | replaced | seat @1 | `signer@0 signer@1` | as R1 | **yes (@0)** | yes | **I-1** |
| K1 | CO | replaced | seatless, kept | `hot signer@0` (B in a vault) | Cold command `--replace @0 --keys @0=KEY …`. The kept line says "give `--hot-child B:24` …" and gives a command for a `hot`-only run only. Run as printed: @2 is carried | **yes (phone's child)** | yes | **I-2** |
| K1' | as K1 | | | user adds the kept line's flags to the cold command | AT84 fires; its first remedy is "drop `--hot-child`", which carries @2 | **yes** | yes | **I-2** (and M-4) |
| K2 | CO | replaced | seat @p, kept | `hot signer@0` | as K1 (since r3) | **yes** | yes | **I-2** |
| D1 | CO | replaced | seatless, destroyed | `--destroyed hot signer@B` | The kept test's seatless clause ("<P> not among the thief's seeds") picks the kept line, which asks for B. AT80's seatless branch 2 rescues | no | after refusal | M-3 |
| S2w | CO | replaced | seatless, stolen | 12b + 12c, @0's new seed by `--word1` (letter L), user picks L from AT80's list | A given seed whose letter a seat takes, the hot child's parent: `HotParentSharedLetter` (`crates/mr-codec/src/seating.rs:5654-5668`) | no | refusal | not raised (S-2 stays deferred) |

---

## Important

### I-1. AT47's replaced line: when both the cold text and the hot line print, which command runs is not decided, and both readings leave the thief a key in some cell

**Tags.** The seatless half (cell 12b) is **from r5 fold (aff50afd)**: it
sits in r5 I-2's own fix text, which the fold applied verbatim, so the
defect is the r5 reviewer's. The seat-parent half (cells R1, R1b) is
**pre-existing (r3)**. The r5 fold sharpened it: the fix now spells out
the other replaced seats in the seatless command only.

**Where.** AT47 (design 1632). The cold text ends with a complete command,
"`mr create --supersedes <card strings> <chain flags> --replace @<i> …
--keys @<i>=KEY …`", and it prints whenever a seat other than the hot
seat is replaced. The parent-replaced line then says "the command then
reads …" (seat parent), and the r5 text says "the command reads …"
(seatless).

The row does not say whether those words replace the cold command or add
a second one. An implementer must choose between the two readings:
- **Two commands print.** In cell 12b the first one, the cold command
  `--replace @0 --keys @0=KEY`, runs without @2. @<h> is not in
  `--replace`, so AT80 does not fire. The parent fills no seat, so AT83
  cannot fire. No `--hot-child` is given, so AT84 does not fire. The
  successor carries @2's child of B, and the thief holds B. This is r5
  I-2's own step 4, so on this reading r5 I-2 is not closed.
- **One command, the hot line's.** The seat-parent form
  "`--replace @<p> --replace @<h> … --keys @<p>=KEY …`" names only @<p>
  and @<h>. §7.2 (1581) defines "…" as "flags the run's own refusals name
  (the tip, a key per seat)", and no refusal names a compromised seat's
  missing `--replace`. The r5 seatless form 2 now writes "`--replace @<i>
  … --replace @<h> --keys @<i>=KEY …`, @<i> each other seat replaced"
  explicitly, so by contrast the seat form reads as not carrying them.

**Literal failing case (cell R1, the common root journey).**
1. Bob's root made A (@0) and P (@1, the hot parent). His hot seat @2 is
   a child of P. The root plate is stolen. He runs `mr lost-or-stolen
   CARD root --root-letters A,P --held …`.
2. §4.5 (1316-1320) gives the thief @0, @1 and @2, and AT41 lists all
   three. @1 is among them, so AT47 prints the parent-replaced line,
   whose command is `mr create --supersedes … --replace @1 --replace @2
   --keys @1=KEY --hot-child P':24 --first-hot-child P' …`.
3. He runs it. `create` has no record that A is compromised, so @0 is
   carried over and keeps the thief's root-derived key. Every shape that
   uses @0 and no replaced seat is carried over unswept with A in it.
   Where @0 alone satisfies a path, the thief spends it.
4. In cell 12b, on the two-command reading, the same happens to @2 if he
   runs the first command.

**Fix (exact text).** In AT47, make two changes.

(a) Replace "(this text prints only when a seat other than the hot seat is
replaced)" with:

"(this text prints only when a seat other than the hot seat is replaced;
when the hot seat is replaced too, its last clause prints as "…when its
holder keeps the words, in the command below; `mr` never derives a cold
seat's key from words", without its own command, and the hot line's
command is the only command the run prints)"

(b) Replace "the command then reads "`mr create --supersedes <card
strings> <chain flags> --replace @<p> --replace @<h> … --keys @<p>=KEY …
--hot-child <P'>:<len> --first-hot-child <P'> …`"" with:

"the command then reads "`mr create --supersedes <card strings> <chain
flags> --replace @<i> … --replace @<h> --keys @<i>=KEY … --hot-child
<P'>:<len> --first-hot-child <P'> …`", @<i> each seat replaced but the
hot seat, @<p> among them"

The r5 seatless sentence (two forms, the <P'> exclusion and the
conditional clean-signer line) stays as folded. Source column: add
"; review r6 I-1".

### I-2. AT47's kept line gives no command when another seat is replaced too, so the only printed command carries the stolen phone's child, and AT84's first remedy does the same

**Tags.** **Pre-existing (r3)**: the kept line's "for a `hot`-only run"
command and AT84's remedy order. The r5 reviewer's case table missed it:
cells 1-7 tested "phone / parent / root" one at a time, never a phone
plus a cold seat. **Since r5 fold (aff50afd)** the seatless variant is
also reachable: before it, AT15 refused `--hot-child B`. This is r5 I-2's
shape on the kept side, and the r5 fold did not mirror its fix there.

**Where.** AT47 (design 1632), kept line: "…, and `--retire-child
<P>/<len>/<i>` for every other child …"; for a `hot`-only run the command
is "`mr create --supersedes <card strings> <chain flags> --replace @<h>
--hot-child <P>:<len> …`"". No text gives the command for a kept-parent
run that also replaces another seat. AT84 (1669) is also involved. It
refuses `--hot-child` on a carry-over without `--replace @<h>`, and its
first remedy is "drop `--hot-child`".

**Literal failing case (cell K1, and K2 for a seat parent).**
1. Alice's phone (hot seat @2, a child of B, a seatless parent kept in a
   vault) and her signer for seat @0 (seed A) are taken in one burglary.
   She runs `mr lost-or-stolen CARD hot signer@0 --held …`. The thief's
   keys are @0 and @2 (§4.5, 1316-1322). B is not among them, so AT47
   prints the kept line.
2. The cold text prints "next: fresh letter L …", AT76 for @0 (AT76 is
   never for the hot seat), and the command `mr create --supersedes …
   --replace @0 --keys @0=KEY …`. The kept line prints "seat @2 is the hot
   seat: the successor takes the next hot child of B …: give `--hot-child
   B:24`, with seed B in `--seeds` …, and `--retire-child …`". It prints no
   command, because the run is not `hot`-only.
3. She runs the printed command. This is a carry-over with @2 not in
   `--replace` and no `--hot-child`, so no refusal fires (AT80 needs
   `--replace @2`; AT83 needs a seat parent seed-replaced). §2.1 (322-325)
   carries @2's key. The thief holds the phone, so the thief keeps @2's
   key on the live successor, in every shape that uses @2 and not @0.
4. Or she adds the kept line's flags to that command. AT84 fires: "this
   successor keeps seat @2's hot child and its key …: drop `--hot-child`;
   or add `--replace @2` …". She takes its first remedy, and the result is
   as in step 3.
5. Cell K2 is the same with a seat parent @p that is kept.

**Fix (exact text).** In AT47's kept line, replace "; for a `hot`-only run
the command is "`mr create --supersedes <card strings> <chain flags>
--replace @<h> --hot-child <P>:<len> …`"" with:

"; the command reads "`mr create --supersedes <card strings> <chain flags>
--replace @<h> --hot-child <P>:<len> …`" when @<h> is the only replaced
seat (a `hot`-only run), else "`mr create --supersedes <card strings>
<chain flags> --replace @<i> … --replace @<h> --keys @<i>=KEY …
--hot-child <P>:<len> …`", @<i> each other seat replaced"

With I-1 (a), the cold text then prints no command of its own in this
run. Source column: add "; review r6 I-2". AT84's remedy order is M-4.

---

## Minors (one line each, with fix text)

- **M-1** (pre-existing, r4 N-2 text; the r5 fold narrowed it but did not change this). AT15's seatless trigger has no `--replace @<h>`, so in a room successor `--hot-child A` (a used letter, not <P>) gets "make a new seed" before AT82 sends the user back to <P>. Fix: "printed when `--replace @<h>` is given, the hot parent fills no seat and `--hot-child` names a used letter other than <P> …".
- **M-2** (pre-existing r4). With the hot parent filling no seat, a `--hot-child` that names a used letter other than <P> and gives neither source matches no AT80 form (absent, <P>, fresh), while AT15 also applies, so which refusal prints is undecided. Fix: append to AT80 "A used letter other than <P>, when the hot parent fills no seat: AT15's second form, in place of AT80".
- **M-3** (pre-existing r4; r5 M-1's filed fix does not cover it). In `--destroyed hot signer@B` (seatless B destroyed), the kept test's clause "<P> not among the thief's seeds" picks the kept line, which asks for the destroyed B; AT80 branch 2 rescues. Fix (for the FU's M-1): "and, for a parent that fills no seat, <P> neither among the thief's seeds nor destroyed".
- **M-4** (pre-existing r3). AT84's first remedy, "drop `--hot-child`", carries a stolen hot child when the user came from a theft run (cell K1'). Fix: put "add `--replace @<h>` for a new child (always, when the hot device was lost or stolen)" first, then "or drop `--hot-child` …".

## Nits (one line each, with fix text)

- **N-1** (from 0d6e66fd, the architects' text). The r5 Status sentence lists "M-1 to M-5 and N-1 to N-5" as filed but not S-2, which the same FU entry holds. Fix: add "; and stop-question item S-2, filed there too".
- **N-2** (from 0d6e66fd, the Opus architect's text, which omits the Fable architect's "add §3.2"). The FU entry's "Where:" line lacks §3.2, where S-2's fix goes. Fix: add "§3.2" after "§2.1".
- **N-3** (pre-existing r2). In AT80, with no `--hot-child`, `<len>` in "`--hot-child <P>:<len>`" and "`LETTER:<len>`" has no defined value. Fix: "<len> the given length or, with no `--hot-child`, the predecessor's child length".

---

## Not raised

- **S-2's `--word1` variant**, which the Opus architect left unchecked.
  A seatless new parent at the letter of a key-only seat (`--word1 @0`) is
  refused today: a given seed whose letter a seat takes, the parent of a
  seated child, gets `HotParentSharedLetter`
  (`crates/mr-codec/src/seating.rs:5654-5668`). That is a refusal, not a
  wrong card or binding, so S-2 stays deferred.
- **M-5, cell 12d.** The FU warning is accurate as written. It is
  owner-ruled and deferred.
- **The owner-ruled residual.** `--hot-child B` with seed B after B was
  stolen still gives a child of B. The r5 I-1 exemption removes AT15's
  accidental block of that path. The residual is settled.

## Fold accounting

- From the r5 fold `aff50afd` (author Opus 5.5, high, transcribing r5's
  fix texts): I-1's seatless half. The defect sits in r5 I-2's own fix
  text, not in the transcription.
- From `0d6e66fd` (author Opus 5.5, high, transcribing architect texts):
  N-1 and N-2, both in the architects' texts.
- Pre-existing: I-1's seat-parent half (r3), I-2 (r3; seatless
  reachability since aff50afd), M-1, M-2 and M-3 (r4), M-4 (r3) and N-3
  (r2).
- No r5 finding reopens, except r5 I-2's step 4 on the two-command reading
  (r6 I-1).

C / I / M / N: 0 / 2 / 4 / 3
