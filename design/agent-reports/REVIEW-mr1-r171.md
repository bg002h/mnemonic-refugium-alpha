# REVIEW-mr1-r171 — fold of r170 (one skip line per card and slot)

C / I / M / N = 0 / 1 / 6 / 5

Scope: `git diff origin/master -- design/SPEC_refugium_mr1.md` on
`claude/project-thread-4lxmv5` @ ed5f09116. That covers:
- the status entry "Four build readings…", L4163-4265;
- the M11, PR 41 marks, L2332-2335, L2372-2373, L3917-3919;
- §2, L4763-4784; §5a, L6829-6866, L6922-6926, L6949-6960;
- §6, L11209-11213; §7 `--keys`, L11436-11447, L11486, L11511-11515;
- §7 `decode` L13753; §7 `member` L14053-14069; `address` L14124;
- §7 `export`: K! L14550-14552, main calls L14591-14594, `--history`
  L14735-14736, heir file L14900-14914, L15033-15081.

Build claims were checked against `origin/claude/project-thread-o0042a`
at fd427786c, fetched for this review (the local ref was stale at
4b3ab6819, and the crates differ between the two, so r170's "identical
crates" note no longer applies to this tip). Files read at fd427786c:
`mr-cli/src/export.rs`, `mr-codec/src/{guard,eval,plates,error,
export}.rs`, `mr-cli/tests/m11_cross.rs`, `mr-codec/tests/m9_guard.rs`,
`mr-codec/tests/m5_fold.rs`.

## Status of r170 findings

- **I-1: fixed, with one residue.** The descriptor head carries
  "[card <d8>, seating <k>]" ("[card <d8>]" with one seating, as
  `export.rs` L2240-2244 does). It is printed per seating and gets a
  missing-seat text. K! counts these targets. The residue is that the
  §7 "`--next` refusal" text still says no seat is missing (M-2).
- **I-2: fixed.** One line per card and slot, and descriptors only for
  `--next` member targets. But the route that line prescribes lands on
  the empty-run refusal (I-1 below).
- **M-1: fixed.** Status and §7 agree. Mixed targets get a cause list,
  and "printed above" now refers to stdout. A small gap remains (N-4).
- **M-2: fixed.** The new ending is in §5a and in Build impact (2), with
  `m11_cross.rs` and `m9_guard.rs`.
- **M-3: fixed.** The text now says "no call or output", covers
  `--history`, and the heir file gets the slot line. The privacy text
  is only glossed (N-5).
- **M-4: fixed.** The reading taken is "keep the skip, print its
  descriptors". The "not for Core" wording is a nit (N-5).
- **M-5: fixed** for <reason>. Not fixed for <cause> in the size case
  (M-4 below).
- **M-6: fixed** in §7 `member` and in status (3).
- **M-7: fixed.** "receive:" and "change:" lines, receive first.
- **M-8: fixed** in (4), §2 and Build impact (4). The `--keys-file`
  form of the stripped-record refusal is not well-defined (M-5 below).
- **N-1, N-2: fixed.**
- **N-3: fixed**, though the shortcut is overstated (N-1 below).
- **N-4: fixed** for the two sites named. Two more remain (N-2 below).

## `--next 0:<d8>:EPOCH/<s>` against §7's grammar: valid

§7 (L14825-14854) is `--next <k>[:<target>]`, with k ≥ 0 when a
target is given. The member target is `[<prefix>:]<e>/<s>`, and the
prefix is 8 to 16 lower-case hex digits.
- `0:<d8>:EPOCH/<s>` reads as k = 0 with the target
  `<d8>:EPOCH/<s>`. <d8> is 8 hex digits, so it is never an entry's
  letter.
- The build parses it the same way: `parse_next` splits at the first
  `:`, `resolve_prefix` resolves the prefix, and `export.rs` L928
  takes `d8 = c.digest[..8]`.
- The prefix is required with several cards, and the line always
  gives it, so the stem is valid in every run.

What the stem leads to is the problem (I-1, M-1).

## Per card and slot, not per seating: sound

The row check judges the template's md1 tree with placeholders
(`guard::check_member_tree`). Seats change only which keys fill the
placeholders:
- the keys have a fixed width;
- each seat's path is distinct (32·r + i), so the keys are distinct.

So whether a member is skipped, and its script size, do not depend on
the seating. The build already prints `skipped_lines` once per card,
before the seating loop (`export.rs` L2208-2209). The per-seating part,
the descriptors, is correctly kept to `--next` targets.

## Important

**I-1. The route the skip line prescribes ends in the empty-run
refusal. A port may also refuse before it prints the descriptors.**

The skip line tells the user to run `mr export SAME_ARGUMENTS --next
0:<d8>:EPOCH/<s>`. That run has one member target, and a target
narrows the run to its own descriptors. So:
- no card member is emitted, since the target is skipped and the §7
  card line itself reads "no member the `--next` targets name is
  emitted";
- no bundle or discovery account is emitted either.

§7 then says (L14984-14985, L15016-15018, L15032-15033):
- "So is a run that emits no descriptor at all" is refused, exit 1;
- the new card line "is treated as the invalid-target line is (named,
  not refused in a run with other descriptors)", and in an empty run
  it is refused.

The documented route therefore ends in two problems:
- **Exit 1.** It ends with "nothing to export: no descriptor of the
  given cards, their seatings or bundle entries derives from the keys
  and seeds given (each card's cause is named above)". That is false
  right after the member's descriptors, which do derive from those
  keys.
- **The descriptors may not print at all.** The order of a refused run
  is fixed: the refusal checks come "before the discovery count and the
  descriptor list" (L14877-14880). A refused run "prints no scan call…".
  The spec does not say whether the target's descriptor lines are part
  of "the descriptor list". So one port could print them and another
  could refuse first.

The K! text adds a second meaning of "emitted": "a `--next` target the
row check refuses counting as emitted". That makes the two readings
equally plausible.

Fix. Say that a `--next` target the row check refuses counts as
emitted for the empty-run rule too, or that it is exempt from that
rule. Then a run whose only targets are such members:
- prints their head and descriptor lines;
- prints no call (and no heir file, which `--next` excludes anyway);
- exits 0;
- gets a closing line instead of the refusal, such as "nothing to scan:
  the members the `--next` targets name are skipped (above)".

State where in the output these lines sit relative to the refusal
checks, and add the case to Build impact (2) and its tests.

## Minor

**M-1. The stem is refused in a `--heir-file` run, and SAME_ARGUMENTS
is undefined against `--next`.**

- **`--heir-file`.** "`--heir-file` with a `--next` target is refused"
  (L14922). A run given `--heir-file` prints the full skip line, with
  its command, on stderr, and on stdout too, where stdout is printed.
  Its SAME_ARGUMENTS hold `--heir-file`, so the command it prints is
  refused. The spec's own precedent for a `--next 0:ENTRY` hint adds ",
  without `--heir-file`, which covers the whole run" when the flag is
  given (L15014). The skip line needs the same caveat.
- **An existing `--next`.** Take a run of `--next 2`, or one with
  targets at k ≥ 1. If SAME_ARGUMENTS keeps those values, the stem
  repeats `--next` with two different k. That is refused ("--next may
  be repeated only with one k…", `next_targets`, `export.rs`
  L1718-1730).

  The existing probe stem `SAME_ARGUMENTS --next <k + 1>` only works if
  SAME_ARGUMENTS leaves out `--next`, but the spec never says so
  (L11600, L14691). Say it once, for every `export` stem: "the run's
  arguments less its `--next` and `--heir-file` values".

**M-2. "no seat is missing for it" contradicts the per-seating "(seat
@<i> missing)" text, and a missing seat's remedy is never printed.**

The new §7 card line "never gets the missing-seat text, as no seat is
missing for it" (L15041-15042). Yet the descriptor block for the same
target prints "…; no descriptor can be written for it under seating
<k> (seat @<i> missing)" (L15074-15075).

When every seating lacks seat @i, both texts print, and there are
three problems:
- the user gets no descriptor;
- the user is never shown the "card <c>: seat @<i> (letter <L>…) is
  missing: give its mk1 plate with `--keys`, or seed <L> with
  `--seeds`" remedy line, which is what would let them get one;
- the stated reason is false.

Separately, the text names a single seat, "seat @<i>". A seating can
lack several, and the build lists them all ("seat 1, seat 2",
`export.rs` L2212-2219).

Fix:
- reword the reason, "as the row check, not a seat, keeps it from
  every call";
- print the missing-seat remedy lines for a seat missing from every
  seating, without the refusal;
- say "(seats @<i>, @<j> missing)".

**M-3. The three "superseded" marks describe the withdrawn
per-member-descriptor design.**

- **L2332-2335 (M11).** It reads "keeps it out of every Core call and
  names it with its descriptor where one can be written". That is now
  wrong twice over:
  - the member is kept out of every call **and output**;
  - it is named per card and slot, and its descriptors are printed only
    for a `--next` target.
- **L2372-2373.** "which adds the skipped member's descriptor" has the
  same problem.
- **L3918-3919 (PR 41).** "`export` skips and names each member failing
  it" should say it names them per card and slot.

These marks are what a reader of the older entries meets first.

**M-4. In the size case, <cause> still reads "not well-typed" (r170
M-5 residue).**

The skip line's <cause> and the target head's "(<cause>)" are "the row
check's own text". In the build, the size case reaches the row check as
`RowCheck { reason: "not well-typed: <miniscript's size error>" }`:
- `member_analysis` maps every `Descriptor::from_str` failure to
  `type_error` (`eval.rs` L1586-1590);
- `check_member_tree` then prefixes "not well-typed: " (`guard.rs`
  L424-425).

So a well-typed member over 3,600 bytes prints a head that contradicts
itself: "…refuses (the member is not valid miniscript policy: not
well-typed: …); no descriptor can be written for it (its P2WSH script
is over 3,600 bytes, which is not standard)". §4's warning carries the
same false "not well-typed".

Build impact (2) names the misclassification only as the reason
<reason> needs new code. It leaves the row-check text as is.

Fix: say that the row check's text for the size case is the size
phrase, and put `check_member_tree` and `member_analysis` in Build
impact (2).

**M-5. The `--keys-file` form of the stripped-record refusal is not
well-formed.**

§2 (L4780-4784) builds the refusal from "…last step is hardened: " and
"the warning's advice from 'if a shell stripped its `'`s' on, with its
<flag> and its `--keys-file` line form".

That file-line form is defined only as the warning's "text after
'(spec §3)'", which begins "; a `--keys-file` line is read as
written…" (L4771-4773). Spliced in, it gives "…is hardened: ; a
`--keys-file` line…".

Give the refusal's file-line text in full. Build impact (4)'s single
`STRIPPED_RECORD_HINT` change cannot produce two different splices
from one constant without the spec saying which text each site gets.

**M-6. A slot the row check skips is not among the "finds nothing"
causes, so the old-card retirement rule can discard a card with funds.**

Five places tell the user to "keep [the old card] until `mr export` on
it finds nothing": L758, L6390, L6413, L8120 and L15313.

The skipped members of a card from another release are now in no call.
So `export` "finds nothing" even when they hold funds. The scan-coverage
paragraph lists "known causes" of an empty scan (L15132-15143) and does
not name this one. The skip line does name the slot, but the retirement
advice ignores it.

Fix: add "a slot `export` skipped (its 'skipped: … owner policy' line):
check its members' descriptors by hand first" to the known causes. Or
have the skip line say that the card is not empty until those members
are checked. r170 M-3 floated this; the fold did not take it.

## Nit

**N-1. Build impact (2) says "a check per slot at epoch 0 and E_s
settles" which members fail. It does not, for the size case.**
- The two checks show whether a slot has failing members. When the size
  case first fails at E_s, the threshold epoch has to be found as well,
  by a search such as bisection. Say "with, for the size, a search for
  its threshold epoch".
- Status (2) also says "else its written form, which the size test
  judges too". This reads as the row check judging the written form.
  It judges the checked form (`guard.rs` L439-454, and §7's own "a
  checked form over the limit whose written form fits is still
  skipped"). Say "which the no-descriptor size test judges".

**N-2. Two more doc comments quote §5a text the fold removed.** Neither
is in Build impact (2):
- `mr-codec/src/guard.rs` L724 ("spec §5a: 'it derives the others and
  names it'");
- `mr-cli/src/export.rs` L1464-1466 (`member_skips`, the same quote).

**N-3. The two new texts are shaped differently.**
- **The cause.** The skip line writes "(owner policy, which `create`
  refuses: <cause>)", while the target head writes "owner policy, which
  `create` refuses (<cause>)". Pick one.
- **The missing-seat ending.** It repeats the seating already in the
  tag: "[card <d8>, seating <k>] … under seating <k> (…)".
- **The "…" in the endings.** It does not say whether "its descriptors,
  for a recovery by hand…:" is kept before "; no descriptor can be
  written…". Spell out the whole head for each ending.

**N-4. Two gaps in the cause list and the status entry.**
- **A target in a no-spending-path slot.** The slot's own refusal has no
  <cause> in the §7 list ("invalid", "its written form fails…", "the
  row check refuses it…").
- **The status entry's (2).** It omits §7's condition "some of them
  members skipped". As written, it would also rename the existing
  all-invalid line "no member the `--next` targets name is valid".

**N-5. Two printed texts are left as they were.**
- **The heir-file privacy line.** The printed text still says "this
  file holds every descriptor". Only a spec gloss records the exception
  (L14900-14902), so the reader of the file never sees it. Consider
  printing "every descriptor but the skipped members' (named above)".
- **"not for Core or a signer".** In the lowered-size corner, which the
  fold now prints with descriptors, Core may take the written form.
  "not for Core" holds only as advice. r170 M-4 suggested "Core may
  take its written form" for that case.

## Checked, no finding

- **Line length and pronouns.** Every added line is ≤ 74 characters,
  counted in code points. There are no gendered pronouns.
- **Balance.** Quotes, backticks and parentheses balance in every new
  printed text:
  - the skip line, in the status entry and in §7;
  - the card line and its three causes;
  - the target head, the receive and change lines, the three <reason>
    phrases and the missing-seat ending;
  - §2's stripped-record refusal and its file-line text;
  - the §7 `member` check order.
- **The `--next` grammar.** It is valid and matches the build (above).
- **Card and seating tags.** <d8> and "[card <d8>]" for a single
  seating match the build's `many` rule (`export.rs` L2240-2244). The
  card lines keep <c>, the card number, as before.
- **K!.** "counted under K! as an emitted member's" agrees with the
  bound's own text at L14550-14552. A target set naming only skipped
  members is now bounded.
- **"no call or output".** It holds in §5a, the main and probe calls,
  `--history` (both outputs) and the heir file (slot line without its
  command). The probe calls are "the same descriptors".
- **Build impact (2), the starting state.** It describes the build
  correctly:
  - `member_skips` drops written-form failures only (`export.rs`
    L1469-1491);
  - `skipped_lines` and `runs_text` exist and print on stdout only;
  - `policy_warnings` uses one SUFFIX for the row check, the no-path
    row and the duplicate row (`guard.rs` L662-675), so splitting the
    three endings is real new work, as stated;
  - the pinned suffix is in `m9_guard.rs` L113-117 and in the
    `m11_cross.rs` L158 comment.
- **Build impact (4).** It names the right sites:
  - `plates.rs` L456 (seed material, `--keys`-literal);
  - L546 (missing strings);
  - L182 `STRIPPED_RECORD_HINT`, used by the warning at L197 and the
    depth refusal at L683;
  - `MERGED_RECORDS_HINT` at L158.
- **The no-path ending kept "as built".** It is consistent. The no-path
  row is a slot refusal (`NoSpendingPath`, "slot <s>: the row leaves no
  spending path"), not a member skip. Epoch-0-invalid, which shares the
  build's SUFFIX, is a D rule, so a decoded card never reaches it.
- **§6's sentence and §5a's written-form paragraph.** Both now name
  `export` and its `--try-seatings` as the skipping verb (r170 N-1).
