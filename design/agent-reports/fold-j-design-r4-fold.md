# Fold J design r4 fold: author report

Branch `spec/fold-j`. Base `29e4477d` (the persisted r4 review). Fold
commit on `design/DESIGN_fold_J.md` only, then the FOLLOWUPS commit; both
pushed (shas in the handback). Inputs: `fold-j-design-r4.md` (0C/2I/12M/4N)
and the owner's ruling 2026-10-13: fold I-1, I-2, M-1, M-2, M-3, M-4, M-5,
M-6, M-8, M-10, N-1, N-2, N-4 with the reviewer's exact fix texts; defer
M-7, M-9, M-11, M-12, N-3.

## What the fold changed

- **I-1.** AT47: the seatless substitution gains "a first hot child of a
  new parent seed" in place of "a first hot child of @<p>'s new seed", and
  the sentence "for a parent that fills no seat, AT16's one-letter form for
  <P'> and 'load the new seed's words on a clean signer (never one that was
  at the scene)' print before this line, and the command reads `mr create
  --supersedes <card strings> <chain flags> --replace @<h> --hot-child
  <P'>:<len> --first-hot-child <P'> …`, with seed <P'> in `--seeds` and
  listed by the creator's role". AT80: the third (seatless) form, verbatim,
  printed when the hot parent fills no seat and `--hot-child` is absent or
  names <P>, plus "When `--hot-child` names a fresh letter, print the
  replaced form without "(seat @<p>)" and without `--hot-parent-fp`". §2.1
  "Its refusal": "kept, replaced or seatless form". As ruled, the seatless
  form leads with neither branch (the reviewer's text).
- **I-2.** §7.2 conventions: "`<k>` the index of the child the successor
  takes". AT77 third form: "child <len>/<k> of <P> (letter <X'>) replaces
  child <len'>/<j> of <P> (letter <X>)"; parent-replaced form the same with
  <P'>; "In both forms, <len'> is the predecessor's child length and <len>
  the new child's".
- **M-1** §2.1 History: "…never fires on a successor for the parent its
  entry names; a new parent `<P'>` takes `--first-hot-child <P'>`, as AT47,
  AT80 and AT83 print". **M-2** AT81's trigger and AT18's hot line: "and
  `--shapes` uses @<h>". **M-3** AT21 (2): when the hot seat is not among
  `<seats>`, AT18's hot line prints before the command and the command
  carries `--hot-child <P>:<len>` in place of the two hot flags. **M-4**
  AT43's `<list>` and AT47's replaced seats include @<h> when a seat left
  with no carrier is the hot parent's. **M-5** "What it computes": "with
  `root` named plain" on both the root-made-seat branch and the
  `--root-letters` branch (the finding names both). **M-6** AT86 second
  form: "letter <L> is seat @<i>'s: name it as `@<i>`, `ms1@<i>` or
  `signer@<i>`" (for the hot child's letter, "… or the hot device as
  `hot`"). **M-8** §2.1: "except the history-floor clause and the
  newer-or-shared-index clause (SPEC:16959-16975)". **M-10** AT18, AT81,
  §2.1: "its records at the four account paths and at the new round's
  hot-seat path <path>". **N-1** AT82: "<Y> the letter <reason> names".
  **N-4** "the seed that replaces its parent" in procedure 3 step 3 and
  AT21 (2); AT22 contains no "parent's seat" phrase, so it is unchanged.
- Status paragraph: the r4 fold sentence (it records N-2 as held).
- FOLLOWUPS (second commit): `mr-fold-j-design-r4-deferred-minors` (M-7,
  M-9, M-11, M-12, N-3).

Changed rows, marked "Changed by fold r4 (2026-10-13): re-approve": AT18,
AT21, AT43, AT47, AT77, AT80, AT81, AT82, AT86. No new row; 86 rows.

## Stop questions (not decided by me)

1. **N-2 has no reviewer fix text.** The ruling folds N-2 "with the
   reviewer's stated fix text", but the report only states the defect:
   AT15 ("seed letter <L> at seat @<i> is already used by card <d>…")
   names a seat that does not exist when a fresh seatless parent letter is
   refused as used. **Not folded.** A text for the owner, if wanted: AT15
   gains the form "seed letter <L>, the hot child's new parent's, is
   already used by card <d> of this set's chain: …" followed by AT16's
   list form, printed when `--hot-child` names a used letter and the hot
   parent fills no seat.
2. **Found by the re-walk (cell 12, below): AT77's parent-replaced form
   ends "a child of seat @<p>'s new seed", and in the seatless cell there
   is no seat @<p>.** The I-2 text is exact and gives no seatless variant,
   so I did not change it. A text, if wanted: for a parent that fills no
   seat, the form ends "a child of the new parent seed".
3. **Wording carriers, no content choice** (listed for transparency; each
   carries an instruction the reviewer gave in prose, not a quoted text):
   M-3's AT21 sentence, M-4's parentheses in AT43 and AT47, M-5 applied to
   both branches, M-6's "A letter no seat has: … Or, a letter a seat has:
   …" framing.

## Re-walk of the reviewer's case table with the new texts

Cells 11-12 (seatless hot parent) and every cell AT77 touches (1-7, 12,
14, 19, 22). Kinds and columns as in the r4 table.

| # | case | rule followed literally, with the r4 texts | thief derives? | printed command runs? | verdict |
|---|---|---|---|---|---|
| 1 | CO, phone (`hot`), parent seat kept | AT47 kept line; `--replace @<h> --hot-child <P>:<len>`; AT77: "child 24/<k> of B (letter N) replaces child 24/<j> of B (letter K)", <k> new, <j> old | no | yes | OK (I-2 closed) |
| 2 | CO, voluntary | as 1; AT80 kept form if `--hot-child` missing | no | yes | OK |
| 3 | CO, parent privacy-replaced | next child of P; AT82 form 1; AT77 as 1 | no | yes | OK |
| 4 | CO, parent seed-replaced (`signer@p`) | AT47 replaced line; `--replace @<p> --replace @<h> … --hot-child <P'>:<len> --first-hot-child <P'>`; AT77: "child 24/<k> of Q (letter N) replaces child 24/<j> of B (letter K), round r: a child of seat @0's new seed" | no | yes | OK |
| 5 | CO, phone + parent | as 4 | no | yes | OK |
| 6 | CO/RM, `root`, ordinary P' | as 4; AT77 parent-replaced form | no | yes | OK |
| 7 | CO/RM, `root`, new root | `--root -` derives P'; AT21/AT22 count @<h>; AT77 parent-replaced form | no | yes; AT22 waits on O31 | OK |
| 11 | CO/RM, parent fills no seat, kept; phone stolen | `hot` → AT41 lists @<h>; AT47 kept line (<P> not among the thief's seeds); `--replace @<h> --hot-child <P>:<len>`; §2.1 seatless: X = P, next child above the floor; AT77 third form with <k>/<j> | no | yes | OK; the AT47-vs-AT48 choice still needs `--held` to take the letter (M-7, deferred by ruling) |
| 12 | CO/RM, parent fills no seat, compromised (`signer@B`) | AT86 admits the letter item; "What it computes" adds @<h> (letter named plain); AT41 lists @<h>; cold text does not print; AT16's one-letter form for <P'> and the clean-signer line print; AT47 seatless replaced line ("a first hot child of a new parent seed, never another child of B"); command `--replace @<h> --hot-child <P'>:<len> --first-hot-child <P'> …` with P' in `--seeds`, listed by the creator role | no, when she follows the printed line | yes (every flag but `--supersedes`/`--replace` exists today; `--first-hot-child P'` beside the predecessor's `B` entry passes, hotrun.rs:176-190) | **OK on the printed path.** Two residuals: (a) if she drops `--hot-child` or types `--hot-child B`, AT80's seatless form prints both branches, leading with neither, as ruled; `create` cannot tell kept from replaced here, so the safe outcome rests on her reading the second branch (the reviewer flagged this for a ruling; the owner took the text as written). (b) AT77's parent-replaced print ends "a child of seat @<p>'s new seed" with no @<p> (stop question 2). |
| 13 | parent fills no seat, hot seat kept | `lost-or-stolen` routes to 12 | — | — | via 12 |
| 14 | RM, no-room (AT18) | AT18's hot line (now "and `--shapes` uses @<h>", record form at the four account paths and the hot path); AT77 fourth form "child <len>/<j> of <P> (letter <X>) kept" (<j> = the predecessor's child: correct) | n/a | yes | OK (M-2, M-10 closed) |
| 18 | RM via AT21 (2), hot seat kept | AT21 prints AT18's hot line and `--hot-child <P>:<len>`; AT81 no longer fires as a second refusal | n/a | yes | OK (M-3 closed) |
| 19 | RM, replaced | as 1 / as 4 | no | yes | OK |
| 20 | RM, `--shapes` drops @<h> | AT81's trigger now requires `--shapes` uses @<h>; M-5 bullet applies | n/a | no over-refusal | OK (M-2 closed) |
| 21 | CO, every carrier of P `--destroyed` | AT43's and AT47's lists include @<h>; AT47 prints the parent-replaced line; AT83 does not fire | n/a | yes | OK (M-4 closed) |
| 22 | any, replaced: AT77 print | `<k>` new, `<j>` old, `<len>` new, `<len'>` old | — | correct print | OK (I-2 closed) |
| 23 | P' or fresh seatless parent without `--first-hot-child` | History sentence now says P' takes `--first-hot-child <P'>`; the mandatory-history refusal fires for P' | no | — | OK (M-1 closed) |

## Machine check (also in the fold commit's message)

- `cargo build --locked`: Finished; `mr 0.1.0-dev (29e4477d)`.
- Flags in the touched rows' printed commands against `mr create --help`:
  `--hot-child`, `--first-hot-child`, `--room`, `--root`, `--shapes`,
  `--keys` present; `--supersedes`, `--replace`, `--root-first-card`,
  `--addendum-to` absent (fold J's, listed in §7.2 "Commands checked").
- Hot-record code: `--hot-key`, `--hot-parent-passphrase` and
  `--hot-parent-fp` carry `requires = "hot_record"`
  (`crates/mr-cli/src/create.rs:253-260`), so AT80's seatless form
  ("without `--hot-parent-fp`") and its `--seeds` branch parse;
  `--first-hot-child <P'>` beside a `<P>/…` input passes
  (`crates/mr-cli/src/create/hotrun.rs:176-190`, re-read).
- AT ids by regex: 86 rows, 86 distinct, contiguous 1..86.
- SPEC lines cited by the fold re-read at this head: 16959-16975 (the
  history-floor clause and the "is newer than … let the search take a new
  child" / "shares index" refusals), 17136-17138, 17845-17848 (the four
  account paths), 17648-17651.
- Model ids and email: none in the note or the new FOLLOWUPS entry.

Not run: the rows' `--supersedes` commands end to end (J1's flag); `mr
lost-or-stolen` (J3's verb).

C / I / M / N: n/a (author report; stop questions 1 and 2 above are for
the owner)
