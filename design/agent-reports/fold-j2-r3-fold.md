# Fold J slice J2 spec, review r3: fold report

Author: Opus, high effort. Branch `spec/fold-j2`, base `a2904108` (r3
review persisted). Input: `design/agent-reports/fold-j2-spec-r3.md`
(0C/3I/11M/2N). Rule applied (owner, set before any review): from r3,
row-text Importants go to the J2 build as must-fix FOLLOWUPS and are not
folded; design Importants are folded; r4 is the last spec round.

Commits: fold `4b4cd032` (SPEC, TRACE); FOLLOWUPS `175cb371`; this
report in the third commit.

**One STOP: J2-OPEN-R3 Q1** (below). Everything else is folded.

## Per finding

### I1 [design]: folded, with STOP J2-OPEN-R3 Q1

What changed (line numbers at `4b4cd032`):
- SPEC:21832-21840, §5e *What J2 changes in §5d*, new item 9: in a
  command a §5e row prints (AT18's line 4, AT21's option (2)), "…" also
  stands for the twelve consent flags the reviewer lists, "that a card
  of this set was made with or that the shapes this addendum was to add
  need", typed as for any `create`.
- SPEC:21842-21870, the `<!-- J2-OPEN-R3: Q1 -->` marker and its
  paragraph (options A, B, C; user moment; recommendation).
- SPEC:22130-22132, AT21's line: the consent-flag clause after "and one
  left out is dropped".
- SPEC:22202-22207, AT21's *The hot source line* bullet: the line's last
  words are now the clause's ("… or that this addendum's shapes need)");
  *Option (2)'s command's "…"* names item 9.
- SPEC:22379-22381 (slots form) and SPEC:22385-22387 (8-shapes form),
  AT18 line 4: the clause before the closing period.
- SPEC:22391, AT18's "The "…" is §5d's" names item 9.
- SPEC:21796-21797, §5e's opening: every J2 question ruled "but
  J2-OPEN-R3 Q1 … open for the owner".
- Status block SPEC:9988-9998 (the "Review r3" sentence and the open
  Q1), Build impact (2) SPEC:10014-10015 and (8) SPEC:10038-10039.

TRACE (rows by name; line numbers at `4b4cd032`):
- Header TRACE:6400-6404: the owner ruled every J2 question but
  J2-OPEN-R3 Q1; the rows it touches name it in their Gate, written as
  option B.
- Re-pinned with the clause: `fj2_at21_text` (6576), `fj2_at21_no_live_root_seat`
  (6581: the <file> clause followed at once by the clause, the line
  ending there), `fj2_at21_hot_parent_root_made` (6584: "…, and one left
  out is dropped (…clause…); seed <P'> is the new root's child …"),
  `fj2_at18_slots_text` (6614), `fj2_at18_eight_shapes` (6616),
  `fj2_at18_hot_line` (6617: "line 4 ends with `fj2_at18_slots_text`'s
  consent-flag clause").
- The five fills reworded to "'…' as §5d and §5e item 9 list it,
  `--hot-cold-seed` among them", each with its true reason:
  `fj2_at21_no_live_root_seat` (RS2A's shape puts @0, which spends alone
  in RN's shape, in a quorum), `fj2_at21_hot_parent_root_made` (the added
  shape, beside J1_TEMPLATE), `fj2_at18_slots_runs` (N0 was made with
  it), `fj2_at18_eight_shapes` (N8 was made with it), `fj2_at18_hot_line`
  (A.shapes, beside J1_TEMPLATE; HN was made without it). The old "as
  J1's N needs it" was wrong for RS2A, RH and AHN0.
- `fj2_at21_option2_runs` (6578): its fill names item 9 ("no consent
  flag: RB was made with none and RBA's shape needs none"); not gated
  (it passes under every option).
- Gate "J2-OPEN-R3 Q1" on nine rows: `fj2_flag_root_letters_values`,
  `fj2_at21_text`, `fj2_at21_cosigner_seat_ordinary` (both inherit
  `fj2_at21_text`'s text), `fj2_at21_no_live_root_seat`,
  `fj2_at21_hot_parent_root_made`, `fj2_at18_slots_text`,
  `fj2_at18_slots_runs`, `fj2_at18_eight_shapes`, `fj2_at18_hot_line`.

### I2 [design]: folded as the reviewer's text

- SPEC:22089-22095, *H-S's new-root source line*: AT80 is not fired at
  step 9 only "when `--replace @<p>` is a seed replacement on this run
  (§5d *Which replacement `create` read*) and `<P'>` is the letter the
  run's `--seat-map` gives `@<p>`; with `@<p>` kept or privacy-replaced,
  AT80 fires at step 9 in its parent-kept form, as in any run (review r3
  I2). In the deferred case the new root derives that child …". This
  matches §5d's own *The parent's fate* (replaced only when `@<p>` is in
  <R> with a new seed). Step 9's parenthesis ("deferred to step 10 for a
  new root's hot parent") is unchanged; it points to this paragraph.
- Build impact (3) SPEC:10023-10026 names it and the new row.
- New row `fj2_at80_kept_parent_not_deferred` (TRACE:6586), right after
  `fj2_at80_new_root_lacks_hot_parent`. Fixture RHK as the reviewer gave
  it, with J1's `HN.shapes` (journey J4's two blocks) for "J4's two
  blocks" and the tip and `--no-other-cards-on-these-paths` added; the
  fixture asserts RHK exits 0 and that its seat @2's letter (child 24/0
  of C) is not E, else stop and ask (E is the successor's new letter; a
  collision would give AT15 at step 8 instead). Successor as the
  reviewer gave it: exit 1, stderr exactly AT80's parent-kept form,
  filled from §5d (SPEC AT80 and H-K's source line), the same text as
  J1's `fj1_hot_at80_parent_kept` with C for B: "mr: `--replace @2`:
  seat @2 is the hot seat, and the successor takes the next hot child of
  seed C: give `--hot-child C:24`, with seed C in `--seeds`, or with the
  new child's `--hot-record`, `--hot-key` (its records at the four
  account paths and at the new round's hot-seat path m/270028'/1'/34')
  and `--hot-parent-passphrase yes|no`, and `--hot-parent-fp <fp>`, seed
  C's master fingerprint; give every card of another set that holds a
  child of C as `--sibling`: the new child must sit above that set's
  children too"; nothing read from stdin; no card made. Then (run what
  you print, AT80's advice) the same with `--seeds "<seed C's words>"`:
  exit 0, seats @0 E, @1 C, @2 the letter of child 24/1 of C, rounds 1,
  0, 1. Note: the reviewer's sketch of the text ("give `--replace @2
  --hot-child C:24`") includes `--replace @2`; §5d's AT80 prints only
  the hot flags after "give ", as J1's row pins, so the row follows §5d.

### I3 [row-text]: not folded; FOLLOWUPS

`mr-fold-j2-build` line **r3 I3** (FOLLOWUPS:3410): must-fix in the J2
build's RED commit, the reviewer's Fix text verbatim.

### Minors and Nits

All 11 Minors, both Nits and r3's ungraded design concern:
`mr-fold-j2-spec-r3-deferred-minors` (FOLLOWUPS:3542), status
`deferred-minor`, one line each with location and owning phase; nothing
fixed. r2's deferred consent-flag concern is marked re-graded (r3 I1).

## STOP: J2-OPEN-R3 Q1, which consent flags "…" stands for

Marker at SPEC:21842; FOLLOWUPS `mr-fold-j2-r3-open-questions` (open).

The reviewer's text ("each consent flag this set's first card was made
with") leaves three of the reviewer's own five reworded fills false.
RS2A's first card RN is `root_fixtures::j1()`, RH is `j4()`, AHN0's is
J1's HN: none takes `--hot-cold-seed` (root_fixtures `j1()`/`j4()`
carry no such argument; TRACE's J1 note lists `--hot-cold-seed` for N,
X, S, SA and R only). Their successors need it because the addendum's
shape (`multi(2,@0,…)`) puts @0, which spends alone, in a quorum. The
refused addendum run stops at step 7 (AT21, AT18), before the
guardrails, so it never told the user.

- **A** (reviewer verbatim): the first card's consent flags. Those three
  rows add `--hot-cold-seed` "as the run asks"; on such a set the
  printed command still fails as printed (closed: the refusal names the
  flag; nothing made).
- **B** (written in the spec now): any card of this set's flags, and
  those the added shapes need. A user who cannot tell what the added
  shapes need learns it from the successor's refusal, which names the
  flag. Copying a card's flags is safe: today's `create` warns, never
  refuses, an unneeded row consent (`create/policy.rs`, "A row consent
  no row needs is warned, never refused") or `--hot-cold-seed`
  (`create.rs`, "the flag changes nothing").
- **C**: `mr` runs the consent guardrails over the successor's shapes
  before printing AT18/AT21 and prints the needed flags as a new part
  after part 6. The command then runs as printed; build cost (step 7
  would need the successor's seats and tip).

Recommendation: **B** for J2. Every row is decided and no path gives a
wrong card; C can be filed for J3 if the owner wants the command whole.
Under A, the three rows and the clause's wording change. Under C, item
9, the clause and all nine gated rows are rewritten.

## Checks run

- `python3 scripts/trace-quote-check.py` (after the fold): "3932 rows
  with a Quote column: 3311 quote spec text, 621 cite none; 192 rows
  with a quote the spec does not hold (194 pieces: 0 new, 194
  allowlisted); 0 stale allowlist entries; 0 unparsed", exit 0. Also
  run after the SPEC edits alone, before TRACE: 0 new, 0 stale, so no
  spec edit stranded a quote. Allowlist unchanged.
- `python3 scripts/test_trace_quote_check.py`: "Ran 22 tests … OK".
- `grep -c 'J2-OPEN'`: SPEC 10 (5 ruled mentions at base `a2904108` + 5
  J2-OPEN-R3 lines), TRACE 10 (base 0; header + 9 gated rows). All
  J2-OPEN-R3, from the one stop.
- `git diff --stat a2904108 -- scripts/ design/DESIGN_fold_J.md`: empty.
- §5d (SPEC 20111-21755) unchanged: every SPEC hunk is in the status
  block or at line 21796 or later.
- Changed lines scanned for model ids, emails, secrets: none.
- Run what you print, against the real CLI where it has the flags:
  `cargo build --locked`, then RHK's first-card command at head with
  `--root-first-card` left out (J2 flag, unbuilt), a dummy `--keys` value
  and `HN.shapes` written from `root_fixtures` (J1_TEMPLATE, J4_SHAPE_1,
  `slots none`): it passed clap (`--hot` requires `--hot-child`, given;
  `--shapes` conflicts with none given) and `rootrun::usage` (the `--root`
  value `-`, T16 `--seat-map` given, no `--no-fingerprints`). It
  printed the root-mode banner and exited 1 on the dummy key, not 2. The successor
  command uses J1's `--supersedes`/`--replace`/`--no-other-addenda` and
  J2's `--root-first-card`/`--root-letters`, which head lacks. It was
  checked against the spec's step 1: T25 satisfied (`--root-first-card`),
  T16 satisfied (`--seat-map E,C,hot`), the `--root-letters` usage refusal
  satisfied, `--root-letters` with `--supersedes`, `--root-first-card`
  with `--root -`. Step 8: the kept-seat refusal passes (item 2 C is
  the card's C; `hot` at the hot seat @2). AT22 does not fire, since @0
  is seed-replaced and @2's parent C is not root-made (*Root-made
  seats*). AT80 at step 9 is the first refusal.
- The fold adds no printed command. The clause is advice inside AT18 and
  AT21, outside their one backtick pair (§5e item 8).
- Advice lens: (1) The clause, followed literally (B): the user adds
  every flag a card of the set was made with and any the added shapes
  need. The successor passes, or refuses by name, exit 1, with nothing
  made. An extra flag is warned (row consents, `--hot-cold-seed`,
  `--heir-holds-hot-path` "is not needed here"). No wrong card and no
  wrong seat binding: the clause adds no `--replace`, `--keys`,
  `--word1` or `--seat-map` item. (2) AT80's parent-kept form in the
  RHK case, followed (`--seeds` C added): passes (row pins exit 0). The
  old deferred path's `--first-hot-child C` is no longer printed.

## New wordings Brian will see (verbatim)

1. §5e item 9: "*The successor command*, *What "…" stands for* (review
   r3 I1): in a command a §5e row prints (AT18's line 4, AT21's option
   (2)), "…" also stands for each consent flag (`--hot-cold-seed`,
   `--accept-deadline`, `--small-delta`, `--same-seed`, `--lockup-slot`,
   `--lockup-no-window`, `--reorder-slot`, `--far-slot`, `--open-slot`,
   `--accept-set-end`, `--accept-anchor`, `--heir-holds-hot-path`) that
   a card of this set was made with or that the shapes this addendum was
   to add need, typed as for any `create`: a successor runs the
   guardrails on every shape, and the refused addendum run stopped
   before them."
2. The printed clause, in AT21's line and AT18's line 4 (both forms),
   right after "and one left out is dropped": " (… also takes every
   consent flag, such as `--hot-cold-seed`, that a card of this set was
   made with or that this addendum's shapes need)" (AT18: then ".").
3. AT80's deferral test: "when `--replace @<p>` is a seed replacement on
   this run (§5d *Which replacement `create` read*) and `<P'>` is the
   letter the run's `--seat-map` gives `@<p>`; with `@<p>` kept or
   privacy-replaced, AT80 fires at step 9 in its parent-kept form, as in
   any run (review r3 I2). In the deferred case the new root derives
   that child after the roots are read (step 10)."
4. The J2-OPEN-R3 Q1 paragraph (SPEC:21843-21870), which goes away when
   the owner rules.

Author: Opus, high.
