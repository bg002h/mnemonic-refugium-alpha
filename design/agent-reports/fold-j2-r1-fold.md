# Fold J slice J2 spec: fold of review r1

Fold author: Opus, high effort. Branch `spec/fold-j2`, base `2f215fd5`
(the commit persisting `fold-j2-spec-r1.md`). Commits: fold `e86d6771`
(spec, TRACE), FOLLOWUPS `ca742dbe`, this report (the commit after it).

**Outcome:** C1 and I1 to I15 are folded, 16 of 16. Two points need a
decision that goes beyond r1's fix text, the frozen note and the rulings.
Each is marked in the spec and is a STOP for the architects and then the
owner:
- **J2-OPEN-R1 Q1**: AT22's <replaced seats> after C1 (C1 with I13 (b)).
- **J2-OPEN-R1 Q2**: AT28 and the rehearsal line for a root plate that
  makes no seat the card keeps (I3).

r1's 16 Minors, 2 Nits and its ungraded design concerns are filed as
`deferred-minor` in FOLLOWUPS `mr-fold-j2-spec-r1-deferred-minors` and
are not fixed. §5d and `design/DESIGN_fold_J.md` are unchanged. No wire
bits change.

Line numbers below are at `e86d6771` (SPEC = `design/SPEC_refugium_mr1.md`,
TRACE = `design/TRACE_mr_v0_1.md`).

## Per finding

- **C1, folded; the <replaced seats> part is STOP Q1.**
  - SPEC:21802-21806, *A new root at a successor*: r1's text, "each is in
    `--replace` as a seed replacement (a new letter; a privacy replacement
    keeps the old root's seed), or, for `@<h>`, in `--replace` with
    `@<p>` a seed replacement; or is left out …".
  - SPEC:22117-22120: AT22 now runs in step 8, "right after the letters
    are read (it needs each replaced seat's letter), still before any
    prompt".
  - SPEC:22127-22129, <kept seats>: r1's text.
  - *The J2 steps* (SPEC:22474-22484): step 7 no longer runs AT22, and
    step 8 does.
  - Row `fj2_at22_privacy_replacement` (TRACE:6569) is r1's row. It pins
    only "mr: A new root cannot back seats @0: they come from your old
    root's words." and is gated on Q1.
- **I1, folded.** AT21 runs in step 7 "right after the `--shapes` file is
  read and σ_base computed, before no room (AT18); nothing is read from
  stdin" (SPEC:22024-22027). Step 7 is reordered as r1 gives it
  (SPEC:22474). The `fj2_at21_text` rule names it (TRACE:6558).
- **I2, folded.** r1's paragraph is in *The new-root form*
  (SPEC:22005-22011). The J2 steps gain step 9, and step 10 gains AT80's
  deferred form (SPEC:22485-22492).
  - `fj2_at21_hot_parent_root_made` (TRACE:6566) now says the run gives
    neither seed <P'> nor its records, and exits 0.
  - New negative row `fj2_at80_new_root_lacks_hot_parent` (TRACE:6567): a
    root whose mask lacks <P'> gives AT80's parent-replaced form with
    H-S's §5d source line. The new-root line applies only "when the new
    root fills `@<p>`", so §5d's source line is the one that prints.
- **I3, folded as r1's text; a sub-case is STOP Q2.**
  - AT28 (SPEC:22162-22168) and the rehearsal line (SPEC:22197-22203)
    now run once per root plate.
  - Rows `fj2_t21_at28_addendum` (TRACE:6578) and
    `fj2_t21_rehearsal_line_successor` (TRACE:6586) are re-pinned, and
    their quotes are rewritten.
  - New row `fj2_t21_two_roots` (TRACE:6587) uses the new fixtures RJ
    (J3b on testnet) and RJS (TRACE:6488). It is gated on Q2.
  - The marker is at SPEC:22211.
- **I4, folded.** "the line … in your first card's kit notes" becomes
  "every line \"root … made letters …\" in the kit notes of this set's
  cards (the first card's, and each successor's made with `--root -`)"
  in eight places:
  - the `--root-letters` help (SPEC:21844);
  - the usage text (SPEC:21851);
  - AT87c (SPEC:21869-21872);
  - AT26b (SPEC:21887-21891);
  - AT21 "Without `--root-letters`" (SPEC:22103-22106);
  - the Adding page (SPEC:22377-22379);
  - the Replacing page (SPEC:22420-22423).

  Rows changed:
  - `fj2_root_letters_no_seat` (TRACE:6552) and
    `fj2_root_letters_printed_back` (TRACE:6553): exact texts re-pinned.
  - `fj2_flag_root_letters_help` (TRACE:6555): its quote is now "as every
    line".
  - `fj2_at21_without_root_letters` (TRACE:6562): re-pinned.
  - New row `fj2_root_letters_every_kit_line` (TRACE:6554) uses the new
    fixture RNR (TRACE:6482). Given B,D,E,F and `--card RN`, AT22
    refuses. Given B,D alone, it pins AT26b's new text.
- **I5, folded.** r1's bullet is at SPEC:22063-22066. New row
  `fj2_at21_no_seat_for_new_root` (TRACE:6564). F4 is closed in FOLLOWUPS.
- **I6, folded.** (a) "a seat an addendum or a room successor adds"
  (SPEC:22329-22331). (b) r1's sentence is at SPEC:22342-22345. New rows
  `fj2_heir_check_room_successor_added_seat` (TRACE:6602) and
  `fj2_heir_check_new_root_successor` (TRACE:6603, on RBR).
- **I7, folded.** In *It is that root's first card* (SPEC:21819-21822),
  each `mr verify` line ends with <chain cards>.
  `fj2_newroot_carry_over_runs` (TRACE:6571) now runs the T20 line with
  carol's and dan's RB plates and expects exit 0.
- **I8, folded.**
  - `--root-first-card` is added in three places: §5c *Order of the
    sitting* (5) (SPEC:14693), "The first sitting" step 5 (SPEC:19286)
    and its worked example (SPEC:19355).
  - New paragraph *Texts J2 amends* (SPEC:22510).
  - Build impact (16) gains RPI:142 and RPI:211 at `b3950a26`. RPI is
    unchanged since then; both lines were checked.
  - Build impact (18) gains MAN:691 and MAN:760 at `1b788d7b`, checked
    with `git show`.
  - New row `fj2_proc_first_sitting_text` (TRACE:6606).
- **I9, folded.** Option (1)'s command ends with " …" inside its pair
  (SPEC:22031). r1's bullet is at SPEC:22050-22053. "The command's '…' is
  §5d's" now reads "Option (2)'s command's '…' is §5d's" (SPEC:22115),
  since two "…" now exist. `fj2_at21_text` and `fj2_at21_option1_runs`
  are re-pinned, and the latter's quote is rewritten.
- **I10, folded.** `fj2_at21_option2_runs` (TRACE:6560) now pins r1's
  three AT9 lines, in order.
- **I11, folded.**
  - *Rows J2 changes* (TRACE:6523) gains `fj1_add_eight_shapes_refused`,
    `fj1_proc_list`, `fj1_proc_help_appends_pages` and the J1
    `create --addendum-to` stdout assertions.
  - The rename to `fj1_hot_no_free_letter_for_new_parent` is made in
    TRACE (*Rows J2 changes* and `fj2_at17_text`), in Build impact (19)
    and in FOLLOWUPS (19).
  - All four J1 names were checked to exist in TRACE.
- **I12, folded.** The page now reads: "with every other card of this set
  as `--card`, and `--no-other-addenda` when none of them is an addendum
  of the live card" (SPEC:22374-22376). `fj2_proc_page_adding_a_person`
  pins it.
- **I13, folded.**
  - (a) Part 1b reads "<list> the run's `--root-letters` in capitals, each
    once, ascending, comma-separated" (SPEC:21993). It is pinned in
    `fj2_flag_root_letters_values` (RBA with `b,b`).
  - (b) r1's <replaced seats> is at SPEC:22129-22131. New row
    `fj2_at22_new_root_added_seats_only` (TRACE:6570). Its expected text
    is the same under every Q1 option. The rest of (b) is Q1.
- **I14, folded.** r1's appended run is in `fj2_at21_no_live_root_seat`
  (TRACE:6563).
- **I15, folded.**
  - `@<j>` becomes `@J` (SPEC:22438, 22446) and `@<i>` becomes `@I`
    (SPEC:22408-22411, 22420).
  - Glosses: "J that seat's number" and "J a seat's number" on the
    new-set page; "I the seat's number" on the replacing page.
  - AT76's quoted output stays as a quotation.
  - `fj2_proc_page_new_set` and `fj2_proc_page_replacing_a_seat` pin the
    new tokens.

The status block's J2 entry gains a "Review r1" sentence (SPEC:9954) and
the Build impact amendments to (2), (3), (10), (13), (16), (18) and (19).

## STOPs (for the Opus and Fable architects, then the owner)

**Q1. AT22's <replaced seats> after C1** (SPEC:22135, gates
`fj2_at22_privacy_replacement`).

r1 I13 (b)'s text lists "its `--replace` seats". After C1 that list
includes:
- privacy replacements, which C1 now counts as kept;
- a seed replacement at a co-signer's letter, which is an ordinary seed
  (T6).

The list can also be empty, as in C1's own row.

User moment: on RB, Alice gives `--root -` with a privacy replacement
of @0. AT22 would read "cannot back seats @0 … Giving @0 a new root …".

Options:
- (A) The list is the run's seed-replaced seats plus its added seats,
  each one whose letter a `creator` or `heir` role lists. When the list
  is empty, AT22 reads: "A new root cannot back seats <kept seats>: they
  come from your old root's words. Leave out `--root -`, or replace every
  seat your old root made (<all root seats>…) with a new letter to have
  one new root back them all".
- (B) The list as in (A), and "none" when it is empty.
- (C) r1's text as it stands.

Recommendation: (A).

**Q2. A root plate whose letters the card no longer keeps** (SPEC:22211,
gates `fj2_t21_at28_addendum`, `fj2_t21_rehearsal_line_successor` and
`fj2_t21_two_roots`).

With two roots, a successor can keep seats of one root only. The other
root's `mr child --check` then prints only "replaced on this card" lines
and exits 1 (AT27's rule: nothing checked). AT28's "If a run fails, a key
was exported with a passphrase …" then sends the user to re-export keys
that were right.

Options:
- (A) Name only the root plates that made a letter of a seat this card
  keeps (the kit lines say which).
- (B) Change AT27's exit rule: when every mask letter was replaced, exit 0
  with "root <n> made no seat of this card".
- (C) Tell the user that an all-"replaced" run means a root the card no
  longer uses.

Recommendation: (A). It keeps AT27's fail-closed exit, and a stranger's
plate never reads as passed.

## New wordings for the owner (numbered)

1. *A new root at a successor*: "each is in `--replace` as a seed
   replacement (a new letter; a privacy replacement keeps the old root's
   seed), or, for `@<h>`, in `--replace` with `@<p>` a seed replacement;
   or is left out of a room successor's shapes by *Dropping a seat*
   (§5d)" (r1 C1).
2. AT22's place: "in step 8 of *What `create` checks*, right after the
   letters are read (it needs each replaced seat's letter), still before
   any prompt" (r1 C1).
3. AT22's <kept seats>: "… and not in `--replace`, or in `--replace` as a
   privacy replacement, or, for `@<h>`, whose `@<p>` keeps its seed"
   (r1 C1).
4. AT22's <replaced seats>: "the seats this run gives the new root's
   children (its `--replace` seats and the seats it adds whose letter is
   in a creator's or heir's role), ascending" (r1 I13 (b); Q1).
5. AT21's place: "in step 7 of *What `create` checks*, right after the
   `--shapes` file is read and σ_base computed, before no room (AT18);
   nothing is read from stdin" (r1 I1).
6. AT80 deferred: "In a `--supersedes` run given `--root -`, step 9's
   AT80 does not fire for `--hot-child <P'>:<len>` when `<P'>` is the
   letter the run's `--seat-map` gives `@<p>`: the new root derives that
   child after the roots are read (step 10). Right after the mask checks
   of step 10, if no root's mask lists `<P'>` and neither source is
   given, AT80 fires then, in its parent-replaced form." (r1 I2)
7. AT28: "before you engrave this card or deposit anything: with each
   root plate of this set out in turn, run `mr child --check --network
   <net> <new card strings> <chain cards>` once per root plate, typing
   that plate at its prompt; each run must pass. If a run fails, a key
   was exported with a passphrase or from another seed: export it again
   with none and run `create` again. Then put each root plate back".
   This is r1 I3's text. "If a run fails" and "each root plate back" are
   the fold's grammar completions of r1's "…".
8. Rehearsal line: "… typing each root plate of this set in turn
   (together they made letters <letters>; one run per plate, each its
   ms1 string at the prompt and that root's passphrase from memory, none
   if it has none), each run must exit 0 (it prints no words); … If a run
   fails, or you cannot recall a passphrase: …". This is r1 I3's text.
   "none if it has none", "If a run fails" and "a passphrase" are the
   fold's completions.
9. The kit-line pointer, in eight places: "every line \"root … made
   letters …\" in the kit notes of this set's cards (the first card's,
   and each successor's made with `--root -`)" (r1 I4). The fold made
   these grammar completions:
   - AT87c: "if <L> is not in those lines, give their letters exactly";
   - AT26b: "If any line … names a letter not in <list>, stop and run
     `create` again with every letter of those lines".
10. AT21 "No seat for a new root": "When <seats> is empty and no added
    seat is one the new root fills, option (2) is not printed: the text
    after option (1)'s command reads \". A new root would make no seed
    here: a root makes only the creator's and the heirs' seeds\"" (r1
    I5). Read literally, " without `--root`" goes too. The row pins that
    reading.
11. Heir plate check: "(a seat an addendum or a room successor adds, or
    a seed replacement; never a privacy replacement)". "A new-root
    successor prints, for each heir seat whose words it printed, today's
    line with <chain cards> added, in today's place, in place of this
    line; any other heir seat whose seed is new gets this line." (r1 I6)
12. A new-root successor's day-0 checks: "each `mr verify` line it prints
    (T20's and the heir plate checks) ending with <chain cards> (AT4's),
    so a kept seat's plate passes the stub check across a chain" (r1 I7).
13. *Texts J2 amends*, with `--root-first-card` in §5c's three
    first-sitting commands (r1 I8).
14. AT21 option (1): its command now ends with " …". The new bullet:
    "Option (1)'s \"…\" stands for the rest of this run's command line
    but `--root -` and `--root-first-card`: its `--shapes`, `--keys`,
    `--word1`, `--seat-map`, `--role`, the tip and the sibling answer,
    the new seat's `--keys` and `--word1` now that seat's ordinary
    seed's". "Option (2)'s command's \"…\" is §5d's." (r1 I9; the second
    sentence is the fold's disambiguation.)
15. Adding page: "with every other card of this set as `--card`, and
    `--no-other-addenda` when none of them is an addendum of the live
    card" (r1 I12).
16. Part 1b: "<list> the run's `--root-letters` in capitals, each once,
    ascending, comma-separated" (r1 I13 (a)).
17. Pages: `--round @J=R`, "J that seat's number and R that round"; "J a
    seat's number" in the command paragraph; `--keys @I=KEY`, "I the
    seat's number"; `--word1 @I=WORD1`; `--word1 @I=`; "Give `--replace
    @I` for each seat to replace, I the seat's number;" (r1 I15).

## Gate (at `e86d6771`)

- `python3 scripts/trace-quote-check.py`: "3925 rows with a Quote
  column: 3304 quote spec text, 621 cite none; 192 rows with a quote the
  spec does not hold (194 pieces: 0 new, 194 allowlisted); 0 stale
  allowlist entries; 0 unparsed".
- `git diff --stat scripts/`: empty, so the allowlist is unchanged. The
  four quotes the fold stranded were rewritten in their rows.
- `cargo build --locked`: "Finished `dev` profile".
- `J2-OPEN-R1` markers:
  - SPEC: 2 marker spots, `<!-- J2-OPEN-R1: Q1 -->` and `Q2`. Six lines
    name the marker in all, counting the bold headings and the status
    block.
  - TRACE: 4 rows carry it in their Gate column.
- The changed lines were scanned for model ids, emails and secrets: none.

## Observations (not folded; for r2)

- AT28's and the rehearsal line's trigger is "keeps a root-made seat (one
  not in `--replace`)". After C1, a privacy-replaced root-made seat is
  still the old root's seed, but this trigger excludes it. If every
  root-made seat is privacy-replaced, no move check prints. This is C1's
  sibling in T21; r1 did not raise it.
- Pre-existing (fold I): the worked example lacks `--preset`, the tip and
  the sibling answer, so it does not run as printed.
  `fj2_proc_first_sitting_text` supplies them and says so.
