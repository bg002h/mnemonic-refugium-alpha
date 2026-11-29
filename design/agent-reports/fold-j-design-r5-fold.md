# Fold J design r5 fold: author report

Branch `spec/fold-j`. Base `7a023f3d` (r5 review, persisted). Fold commit
`aff50afd` (`design/DESIGN_fold_J.md` only, gate output in its message),
then FOLLOWUPS commit `3da0a390`; both pushed. Inputs: `fold-j-design-r5.md`
(0C/3I/5M/5N) and the owner's ruling 2026-10-13: fold I-1, I-2 and I-3 with
their exact fix texts, and defer every Minor and Nit.

**Author model.** The dispatch named Fable at high effort, but this session
ran on Opus 5.5 at high effort, so Opus authored this fold. For fold
accounting in r6, the author is Opus 5.5, high.

## What the fold changed

- **I-1.** AT15: "Or, printed when `--hot-child` names a used letter and the
  hot parent fills no seat:" is replaced with the fix text ("Or, printed when
  the hot parent fills no seat and `--hot-child` names a used letter other
  than <P>, the parent the predecessor's hot entry names:"). §2.1 (line 276)
  now reads "AT15 refuses a used one other than `<P>`".
- **I-2.** AT47: the sentence from "for a parent that fills no seat, AT16's
  one-letter form for <P'> …" through "… listed by the creator's role." is
  replaced with the fix text exactly. The text has two command forms, the
  `<P'>` letter exclusion and the conditional clean-signer line.
- **I-3.** AT80: the seatless second branch is replaced with the fix text
  (`--hot-child LETTER:<len> --first-hot-child LETTER`, LETTER its letter,
  with that seed in `--seeds`), followed by AT16's list form.
- Changed rows are AT15, AT47 and AT80. Each is marked "Changed by fold r5
  (2026-10-13): re-approve", and its source column cites "review r5 I-n". No
  row was added, so the note still has 86 rows.
- FOLLOWUPS: `mr-fold-j-design-r5-deferred-minors` holds M-1 to M-5 and N-1
  to N-5, with status deferred-minor and owning phase J1 spec.

Each fix text fitted its current row verbatim, and no two fixes conflict.

## Stop questions (not decided by me)

1. **Cell 12d still fails, under deferred M-5.** The cell is a seatless,
   root-made hot parent with `root` lost and `--root -`. AT47's root
   parenthetical names "seat @<p>". The I-2 text now says "in both, seed
   <P'> is in `--seeds`", but with `--root -` `create` derives <P'>. AT16's
   one-letter form also prints a free letter, while the new root's mask fixes
   the letter. The cell was ambiguous before this fold, and it is just as
   ambiguous after it. M-5 is the review's fix for it, and the ruling
   deferred M-5.
   Options:
   (a) Keep M-5 deferred. The J1 spec author decides it.
   (b) Fold M-5's fix text now, in a separate commit.
2. **Variant of 12b and 12c: AT80's free-letter list and the run's other new
   seeds.** A signer held seat @0's seed and the seatless parent B, and the
   user dropped `--hot-child`. AT80's seatless form now lists free letters
   (AT16), and nothing says that list excludes the letter this run gives
   seat @0's new seed in `--seeds`. If she picks that letter, the "new
   parent" is a seat's seed, so the hot parent is no longer seatless, and no
   text covers that. AT47's I-2 text excludes "each fresh letter this run
   prints" only in `lost-or-stolen`'s output, not in `create`'s AT80 list.
   This is outside r5's listed cells; it combines 12b and 12c.
   Options:
   (a) File it as a deferred minor for J1.
   (b) Add to AT80: "(the free letters other than each new seed's letter this
       run gives in `--seeds`)".
   (c) Rule that AT16's list in `create` always excludes the letters this
       run's `--seeds` gives. That would be one sentence in §3.2.
3. **Status paragraph.** It has no r5 sentence: the fix texts do not include
   one, and r5 N-1 (now deferred) is itself about Status-paragraph
   accounting.
   Options:
   (a) Leave it, and let the J1 spec author or the next fold add the r4 and
       r5 accounting together.
   (b) Add "Pre-spec review r5 (`design/agent-reports/fold-j-design-r5.md`,
       0C/3I/5M/5N) is folded (owner 2026-10-13: I-1, I-2 and I-3 with the
       reviewer's fix texts; M-1 to M-5 and N-1 to N-5 filed as FU
       `mr-fold-j-design-r5-deferred-minors`)".

## Re-walk of r5's seatless cells with the new texts

| # | case | rule followed literally | thief derives? | command runs? | verdict |
|---|---|---|---|---|---|
| 11 | CO, seatless parent kept, `hot` | AT47 kept line: `--replace @<h> --hot-child B:24`, with seed B. AT15's seatless form excludes <P> = B, so it does not fire. §2.1 allows <X> = <P> | no | yes | OK (I-1 closed) |
| 11b | as 11, record form | as 11. AT15 is keyed on the letter, and B is excluded | no | yes | OK |
| 12 | CO, `signer@B` only | AT41 lists @<h>. The cold text does not print. AT16's one-letter form prints for <P'>, a letter other than any printed fresh letter (none here), and the clean-signer line prints, since the text above did not. Form 1 applies: `--replace @<h> --hot-child P':24 --first-hot-child P'`, with seed P' in `--seeds` and in the role. AT15 does not fire, since P' is fresh | no | yes | OK |
| 12b | CO, `signer@0 signer@B` | The cold text prints fresh letter L, AT76 for @0 and the cold command. The hot line prints <P'> ≠ L, and the clean-signer line is not repeated. Form 2 applies: `--replace @0 --replace @2 --keys @0=KEY --hot-child P':24 --first-hot-child P'`. Both compromised seeds are replaced on the successor | no | yes | OK (I-2 closed) |
| 12c | CO, `--hot-child` dropped | AT80's seatless form prints. Branch 2 says "a free letter (below) … `--hot-child LETTER:<len> --first-hot-child LETTER`", followed by AT16's list form. She picks Q and reruns with seed Q, and AT15 does not fire | no, if she takes branch 2 (owner-ruled residual) | yes | OK (I-3 closed); see stop question 2 for the 12b+12c variant |
| 12d | CO, seatless root-made, `root`, `--root -` | as before: "seat @<p>" in the root parenthetical. The form-2 command says "seed <P'> in `--seeds`", but `create` derives it | no | ambiguous | still M-5: stop question 1 |
| 13 | parent compromised, hot seat kept | `lost-or-stolen` routes to 12 | — | — | via 12 |
| 14s | RM, seatless, no room (AT18) | AT18 and AT81 print `--hot-child B:24`. AT15 excludes B. AT82's third form is "the same child", which B:24 is | n/a | yes | OK (I-1 closed) |
| 18s | RM via AT21 (2) | AT21 prints AT18's hot line and `--hot-child B:<len>`, as in 14s | n/a | yes | OK (I-1 closed) |

## Machine check (also in the fold commit's message)

- `cargo build --locked` finished. `mr --version` prints `mr 0.1.0-dev
  (7a023f3d-dirty)`.
- Every flag in AT15, AT47 and AT80 was checked against `mr create --help`
  (64 flags):
  - Present: `--first-hot-child`, `--hot-child`, `--hot-key`,
    `--hot-parent-fp`, `--hot-parent-passphrase`, `--hot-record`, `--keys`,
    `--retire-child`, `--root`, `--seeds`, `--word1`.
  - Absent: `--replace` and `--supersedes`. Both are fold J's own flags, so
    this is expected; neither `--root-first-card` nor `--addendum-to` occurs
    in these rows.
- AT ids by regex: 86 rows, 86 distinct, contiguous 1..86.
- Model ids or email in the note and in the new FOLLOWUPS entry: 0 hits.

C / I / M / N: n/a (author report; the three stop questions are for the
owner)
