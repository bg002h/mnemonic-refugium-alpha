# REVIEW-mr1-r136 — the r135 fold of the PR 31 and PR 32 build readings

## Scope

- **The fix.** I read commits fca48916 and 1a279f03
  (`git diff 53f1b359..1a279f03 -- design/SPEC_refugium_mr1.md`)
  against every r135 item and its proposed fix.
- **The whole fold.** I swept
  `git diff 1f53d2e2..1a279f03 -- design/SPEC_refugium_mr1.md` for
  Critical and Important problems. I checked the quoted texts against
  the build's FOLLOWUPS entries `mr-spec-pr31-build-defaults` and
  `mr-spec-pr32-build-defaults`
  (`git show origin/claude/project-thread-o0042a:design/FOLLOWUPS.md`)
  and against the build's `crates/mr-cli/src/verify.rs`
  (`run_seat_lines`, `read_capped`) and `crates/mr-codec/src/kits.rs`
  (`kit_notes`) on that branch.
- **Consistency.** I checked the new texts against:
  - §3's digest rules (L5296-5313);
  - §1a's kit rules and the offline-test exception (L3790-3825,
    L4025-4060);
  - §5c *Heir card modes*, its *Moves, re-mints and labels*
    (L7109-7240), and the given-seed rule "A given seed must fill a
    seat or agree with what fills it" (L7909-7948);
  - §6's closing checklist (L10030-10095);
  - §7's kit notes, *Placement* and *Kits* listing (L11566-11800);
  - §7 `verify`'s card form (L12380-12395) and its `--seat-lines`
    form (L12453-12517);
  - §7a's uses of the recorded digest (L13800-13830) and its move
    steps (L13980-13992);
  - the status-entry history of E50 reading 2 (L3072-3077).
- **Attribution.** I checked every place the fold names who decided
  what, against 1a279f03's own change of "the owner's rulings" to
  *default*.
- **Line lengths.** No added line is over 78 characters. No model ID
  appears.
- **Line numbers** are those of the spec at 1a279f03.

## Verdict on r135

| r135 | Verdict | Where at 1a279f03 |
|------|---------|-------------------|
| I-1 | Fixed as proposed. The executor-mode heir's kit keeps a reworded digest line. Residuals: M-2, N-2, N-3 and N-6 below. | §3 L5303-5310; status L3687-3691; Build impact (2) L3723-3725 |
| M-1 | Fixed: a stdout note names the missing-line case and the pass is qualified. Residual: when the qualified line prints is unclear (M-1 below). | L12505-12517; Build impact (1) L3716-3722 |
| M-2 | Fixed by option (a): every seed that agrees with no line is skipped. Residual: this departs, unstated, from §5c's card-form refusal (M-3 below). | L12505-12517; status L3682-3687 |
| M-3 | Fixed. The parenthesis is gone, and the step again matches the build's print (`guard.rs`). | L10086-10087 |
| M-4 | Fixed. There is now one condition, the build's, and the read-as clause adds only the refused-window case. | L11578-11581, L11586-11588 |
| N-1 | Fixed: the path shape is at 270028, so the condition is no longer circular. Residual: `<k>` now names two things (N-1 below). | L12475-12476 |
| N-2 | Moot. With I-1 taken, every kit prints both lines, so "after the set-id and digest lines" is true. | L11601 |
| N-3 | Fixed. | L3729-3731 |
| N-4 | Fixed. Both file texts are quoted and match `read_capped` byte for byte. The two refusals made before the lines are read now come first. | L12456-12468 |
| N-5 | Fixed. | L12482 |
| N-6 | Fixed. The sentence now agrees with build reading (6). | L9662-9664 |

## Verdict notes

- **The quotes still match the build.** I re-checked the texts the fix
  adds or moves:
  - "`--seat-lines` reads no card: give it with `--seeds` alone";
  - "`--seat-lines` checks seeds: give the kit's seeds with `--seeds`";
  - the 1 MiB refusal;
  - "cannot read the file: <reason>" (the `io::Error` display) and its
    UTF-8 form.

  All of them are `verify.rs` at the build branch, byte for byte. The
  card check runs before the `--seeds` check, and both run before
  `read_capped`, as the body now says.
- **Build impact (2) names the right line.** `kit_notes` prints "card
  digest {}: this kit must hold the engraving with this digest" in
  every kit, the executor-mode heir's included. So (2) is a real
  change, and the rest of the fold needs no build change for it.
- **I-1 fits §7a.** L13803-13805 ("an executor-mode heir's kit none,
  its executor's kit holding it … and the kit's recorded card digest
  (§3) confirms it") and L13823-13825 now hold for every kit. Before
  the fold they held for every kit only because §3 said every kit
  records the digest.
- **The skip hides no error that a present line would catch.**
  "seat @<i>, letter <L>: no given seed has this letter" (L12493) and
  the derive failure still need an agreeing seed for every line. A
  wrong lone seed therefore still fails its line, as the heir-card-modes
  entry's test "failing on a wrong seed, a wrong letter" (L3475)
  expects.
- **The new path text agrees with §3.** §3 calls the convention
  `m/270028'/c'/(32·r_i + i)'` (L4850) and freezes the number per
  version (L4781-4790). A line from an explicit-path `upgrade` card
  (`m/48'/…`) does not have the shape and is not tested. A line at the
  provisional 499' is not tested either, and its card is refused at
  the purpose number anyway (L3620-3624).
- **The hot line is consistent.** L12482's "<C>, not its <P>" matches
  §5c's line "(hot child <len>/<i> of seed <P>, letter <C>)", where
  <C> is the child's own letter (L7179-7180). The skip note's "(letter
  <L>)" is word 1's letter, which for the child's words is <C>.
- **Attribution after 1a279f03.** No text in the fold calls an r135
  ruling the owner's. The status entry says "with *default* rulings"
  (L3657) and "as ruled on r135" (L3681-3682). The body says
  "*default*, the ruling on …" (L12510). The words "ruling" and
  "ruled" still read as the owner's in this spec (N-4).
- **The sweep found no Critical or Important problem** in the
  PR 31 and PR 32 texts that r135 already checked. PR 32 (4)-(7) and
  PR 31 (1)-(10) and (12) are quoted as the FOLLOWUPS entries give
  them.

## Critical

None.

## Important

None.

## Minor

### M-1. When the run ends "passed for the seeds these lines name" is unclear

- **Where:**
  - L12505-12509: "… is skipped, not failed: on stdout, before the
    closing line, '…', and the run then ends 'verify: passed for the
    seeds these lines name'".
  - Status entry L3685-3686 and Build impact (1) L3720.
- **Why:**
  - The body reads as if the qualified line prints only when a seed
    was skipped. Build impact (1) and the status entry can be read
    either way.
  - "The closing line" is defined nowhere else in the spec. The build
    ends every pass with "verify: passed" (`run_seat_lines`).
  - The missing-line case that r135 M-1 names can occur without a
    skipped seed. An heir who leaves out both a line and that seat's
    seed sees a plain "verify: passed". The qualified words are true of
    every `--seat-lines` pass, since the form checks only the seeds its
    lines name.
- **Fix:** make the closing line unconditional. At L12508-12509 write:
  "…, a seat-key line is missing'; every `--seat-lines` run that
  passes ends 'verify: passed for the seeds these lines name', not the
  card form's 'verify: passed'". In Build impact (1) write: "and every
  passing `--seat-lines` run ends 'verify: passed for the seeds these
  lines name'".

### M-2. A move does not give the executor-mode heir's kit its new digest line

- **Where:** §5c *Moves, re-mints and labels*, L7229-7231: "At an
  executor-mode heir's kit the new card and plates go to the
  executor's kit instead, and the heir's kit gets the new seat-key
  lines and the note."
- **Why:**
  - I-1 makes this kit's digest line how the heir picks out the
    executor's current card (§3 L5308-5310).
  - On a move, §7a step (4) keeps the old card and its plates in every
    kit until `mr export` on it finds nothing (L13991-13995). So the
    executor holds two cards.
  - If the heir's kit keeps only the old set id and digest lines, two
    things go wrong:
    - the heir's check passes on the old card, which the move has
      swept;
    - the heir's check fails on the new card, "the card digest is …,
      not …: this is not that engraving" (`verify.rs`).

    The heir is then sent away from the card that holds the funds.
  - The sealed kit's path gets the new label and bag (L7219-7227). The
    executor-mode path names the seat-key lines and "the note", but not
    the set id or digest lines.
- **Fix:** at L7230-7231 write: "and the heir's kit gets the new set
  id and digest lines (§3), the new seat-key lines and the note,
  keeping the old set id and digest lines while the executor keeps the
  old card (§7a step (4))".

### M-3. The seat-line skip departs, unstated, from §5c's card-form rule

- **Where:**
  - L12510-12515: "a seed the kit holds for its bundle list only, or a
    `held` seed sharing a seat's letter, fills no line, … so the skip
    hides no seat error the lines catch".
  - Status entry L3682-3687.
- **Why:**
  - §5c's rule for `verify` (L7909-7948, E50 reading 2) refuses a
    given seed of a seat's letter that agrees with nothing: "derives no
    seat's key: a wrong seed, a wrong passphrase, or another card's seed
    of letter <L>? drop it or fix it, and verify each card with the
    seeds of its own seats". It adds "A `held` entry exempts nothing
    extra" (L7946-7947).
  - §6's checklist restates that rule (L10031-10034): a held seed that
    shares a seat letter "is refused as a wrong seed, … verify each
    card with the seeds of its own seats".
  - The `--seat-lines` form is still `verify`. Under the fold it now
    skips that very seed with a stdout note, and gives the `held`
    seed sharing a seat's letter as its reason.
  - The owner's own words for E50 reading 2 (L3072-3077) are "a given
    seed of a letter no seat uses is named, never refused", and a run
    in which no seed agrees is refused. They do not name the
    seat-letter refusal, which is the spec's reading. So the uniform
    skip breaks no owner ruling. It does break the reading that §5c
    files under that ruling's heading. A reader of §5c and §7 now finds
    two answers in one verb, with no word on why they differ.
  - What differs in substance is that the lines list only the kit's
    seats, not the card's. So "a line's letter" is not "a seat's
    letter", and a skip cannot tell a seed of an unlined seat from a
    stray one. That is a sound reason, but the body does not give it.
- **Fix:** pick one of:
  - (a) Keep the uniform skip, and state the departure. At L12510-12515
    write: "(*default*, the fold's reading of the PR 31 build's review
    M-3 and review r135 M-1, M-2; unlike the card form, §5c 'A given
    seed must fill a seat or agree with what fills it', which refuses
    an unchecked seed of a seat's letter, this form does not, since
    its lines list only the kit's seats and it cannot tell a seed of a
    seat whose line is missing from a stray one: the note names both;
    each line has already needed its own agreeing seed …)". Drop
    "or a `held` seed sharing a seat's letter" from the reason, or
    add "which the card form refuses".
  - (b) Restore the failure for a seed of a line's letter, after §5c,
    and keep the skip for other letters with M-1's note. In §6's
    seat-line step, add §5c's advice: "give only the seeds of your
    kit's seat-key lines".

  (a) keeps r135 M-2's safer behaviour. Either way, the choice is a
  *default*. If the owner should see it, raise it as a decision card;
  do not record it as the owner's.

## Nits

### N-1. `<k>` names both the line number and the path index

- **Where:** L12472-12476: "'`--seat-lines` line <k>: …', <k> its
  line number, …; so is a line whose origin path has the convention's
  shape, `m/270028'/<coin>'/<k>'` …, and whose k mod 32 is not its
  seat".
- **Why:** the second refusal shares the first one's text, so `<k>`
  is the line number there, and `<k>` in the path is another number.
- **Fix:** write the path `m/270028'/<coin>'/<x>'` and "whose x mod
  32 is not its seat".

### N-2. The reworded digest line does not say whether DIGEST is filled in

- **Where:** §3 L5304-5307: "… run `mr verify MR1_CARD --network <net>
  --digest DIGEST` on it first".
- **Why:** the bag label's identical command fills DIGEST with the
  card's digest (L7135-7137, PR 31 (2)). The checklist keeps a
  placeholder. The build needs one rule for this new text.
- **Fix:** add "(DIGEST filled in with <d>, as on a sealed heir's bag
  label, §5c)", or print `--digest <d>`.

### N-3. "a checksum of bytes the holder already has" is not true for this kit

- **Where:** §3 L5311-5313.
- **Why:** an executor-mode heir's kit now records the digest of a
  card it does not hold.
- **Fix:** "It is a checksum of the card's bytes, so it reveals
  nothing the card does not, and finds no member without the card".

### N-4. "Ruled" and "the ruling on" still read as the owner's

- **Where:**
  - L3657: "with *default* rulings on I-1, M-1 to M-4";
  - L3681-3682: "Ruled (*default*, from the PR 31 review, as ruled on
    r135)";
  - L12510: "(*default*, the ruling on the PR 31 build's review M-3
    …)".
- **Why:** in this spec, "ruling" names the owner's decisions ("owner
  ruling", "under the ruling"). A choice of the fold's is a "reading"
  (e.g. L3614, "*default*: the fold's reading of the rulings above").
  1a279f03 removed "owner's" but kept the word.
- **Fix:** write "with *default* readings on I-1, M-1 to M-4", "Read
  (*default*, from the PR 31 review and review r135)" and
  "(*default*, the fold's reading of the PR 31 build's review M-3 …)".

### N-5. One status entry uses M-3, M-4 and N-2 for two reviews

- **Where:**
  - L3682-3693 and Build impact (1)-(3) (L3722-3726): M-3, M-4 and N-2
    are the PR 31 build review's.
  - L3702-3714: M-4, M-3 and N-2 are r135's ("r135 M-4", "N-2 is
    moot", "r135 M-3").
- **Why:** "(N-2)" in Build impact (3) and "N-2 is moot" sit 13 lines
  apart and mean different findings.
- **Fix:** write "PR 31 review M-3", "PR 31 review M-4" and "PR 31
  review N-2" in L3682-3693 and in Build impact (1)-(3), and "r135
  N-2" at L3713.

### N-6. §3 cites only the PR 31 review for the reworded line

- **Where:** §3 L5307-5310: "*default*, the PR 31 build's review M-4:
  …, while the digest is how that heir tells the executor's card from
  an older one of the same set id".
- **Why:** the PR 31 review proposed a rewording. The kept line, the
  `mr verify` clause and the reason after "while" are r135 I-1's.
- **Fix:** "*default*, the PR 31 build's review M-4 and review r135
  I-1: …".

Counts (new findings): C / I / M / N = 0 / 0 / 3 / 6
