# Fold J design r3 fold: author report

Branch `spec/fold-j`. Base `b14634df` (the persisted advice). Fold commit
`61f38b14` (`design/DESIGN_fold_J.md` only); FOLLOWUPS commit `f34df573`;
both pushed. Inputs: `fold-j-design-r3.md` (1C/1I/8M/3N),
`fold-j-design-r3-advice.md`, the owner's ruling 2026-10-13 "Accept all"
(C-1, I-1 with the three refinements, the five further cases, AT81-AT86,
the nine entangled Minors and Nits, exactly as the advice writes them; M-4
and N-3 to FOLLOWUPS; the adjacent root-seats gap recorded as an open item,
not decided).

## What the fold changed (all texts verbatim from the advice)

- §2.1 "A replaced hot seat" bullet and its sub-bullets (C-1 text (1)):
  the parent is the seed filling seat `@<p>` on the successor; "The letter
  `--hot-child` names" (AT82); "The parent's seat replaced without the hot
  seat" (AT83, the O22 check counts `@<h>`); "The stolen child" (kit line
  SPEC:17109-17111, synced devices, M-2); "Its refusal" (M-1,
  `--hot-parent-fp`).
- §2.1 `--hot`/`--hot-on` bullet (I-1 text (1)): room successor's hot seat
  (implicit `--hot-on`, no at-floor test, AT81/AT82/AT85, AT77 fourth
  form); carry-over `--hot-child` refused (AT84, M-6); `--shapes` and the
  hot seat (M-5); History (M-8).
- §3.2 line "tells them apart by the seat's letter" (C-1 text (2)).
- §4.2 procedure 2 hot bullet (text (3)); procedure 3 step 3 (text (4)).
- §4.5 ITEM table: the letter forms `@<L>`, `ms1@<L>`, `signer@<L>`
  (sweep 2); "What it computes" clause (sweep 2).
- §7.2: placeholder paragraph gains `<h>`, `<p>`, `<P>`, `<P'>`, `<j>`;
  "Commands checked" gains the r3 re-run line. Rows changed and marked
  "Changed by fold r3: re-approve": AT18, AT21, AT22, AT47, AT61, AT77,
  AT80. Rows new and marked "New in fold r3: approve": AT81, AT82, AT83,
  AT84, AT85, AT86.
- §7.3: new open item **O31** (how `create --supersedes --root -` knows
  the old root's seats; for the J2 spec; `--root-letters` named as one
  candidate; not decided).
- Status paragraph: the r3 fold sentence.
- FOLLOWUPS (second commit): `mr-fold-j-design-r3-deferred-minors` (M-4,
  N-3; `deferred-minor`; owning phase J1 spec).

## Choices made beyond the literal text: none

Every wording is the advice file's or the controller's message. Two
placements were mine and carry no content: the placeholder definitions
went into §7.2's existing placeholder paragraph (the advice defines them
in its own header), and the "Commands checked" re-run line follows the r2
fold's form. No question is open for the owner from this fold.

## Machine check (at `61f38b14`'s tree; also in the commit message)

- `cargo build --locked`: Finished; `mr 0.1.0-dev (b14634df-dirty)`.
- `mr create --help`: every flag a touched or new row prints exists today
  (`--hot-child`, `--hot-record`, `--hot-key`, `--hot-parent-passphrase`,
  `--hot-parent-fp`, `--retire-child`, `--first-hot-child`,
  `--compromised`, `--seeds`, `--keys`, `--room`, `--root`, `--shapes`,
  `--sibling`, `--hot`, `--hot-on`) except the fold J flags listed in §7.2
  (`--supersedes`, `--replace`, `--root-first-card`, `--addendum-to`,
  `--card`), absent as expected.
- Runs: `--hot-child A:24 --first-hot-child A --retire-child B/24/0`
  passes the history checks (next refusal: the missing seat key);
  `--hot-record` without `--hot-child` is clap's usage error; the record
  form with a fixture tpub `--hot-key` and `--hot-parent-fp` parses and
  stops at the missing-key refusal. The `--hot-parent-fp` refusal the
  record forms now pre-empt is `crates/mr-codec/src/hotrecord.rs:399`;
  `--first-hot-child` is refused beside a `--retire-child` of the same
  letter only (`crates/mr-cli/src/create/hotrun.rs:176-190`).
- AT ids by regex (`^\| AT[0-9]+ \|`): 86 rows, 86 distinct, contiguous
  1..86.
- SPEC lines cited by the fold re-read at this head: 13901-13906,
  14328-14335, 17105, 17109-17111, 17136-17138, 17284-17285, 17293-17300,
  17438-17448, 17648-17651, 17650, 18056-18066, 18138-18141, 18166-18170,
  21698, 22670-22676, 22763-22768, 22773-22776.
- Model ids and email: none in the note or FOLLOWUPS (the grep's only
  hits are the fork branch name `origin/claude/…`).

Not run: the AT rows' `--supersedes` commands end to end (the flag is
J1's); `mr lost-or-stolen` (J3's verb).

C / I / M / N: n/a (author report)
