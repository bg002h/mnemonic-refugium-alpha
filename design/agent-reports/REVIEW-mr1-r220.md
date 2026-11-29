# REVIEW-mr1-r220: build readings of PRs 51 and 52, r219 fold (28ac3da5, after 68bd8d64)

Counts: 0 / 0 / 4 / 4

Scope: `git diff 68bd8d64 HEAD -- design/SPEC_refugium_mr1.md`, HEAD
28ac3da5 (`git pull`: already up to date), and closest of all the r219
fold, `git diff 9cee1d20 28ac3da5`. The build was read by hash at
`/home/claude/mr-build` `47953d0`: `mr-codec/src/handout.rs` (`checks`,
L131-159, `OPEN_LOCK_NOTE` L167, `DEADLINE_SPEND` L171,
`deadline_current_line`), `mr-codec/src/guard.rs` (`open_verdict`,
`open_handout`, `open_lock_refused`, `deadline_verdict`,
`Verdict::refusal_text`), `mr-codec/src/error.rs` (`Error::Guardrail`),
`mr-cli/src/address.rs` (L150-200), `mr-cli/src/create/policy.rs`
(L130-202), `mr-cli/src/verify/parentage.rs` (L100-135, L280-345),
`mr-codec/src/seating.rs` (L4440-4476) and `mr-cli/src/export.rs`
(L967-981).

No Critical or Important finding. Every r219 finding is fixed. One
reading is left over from I-1: the new rule names its trigger by one
cause, but other causes are common. The note's words "open row" and
"too" are then wrong in that case. The spend line is now spec text at
one refusal only, with no reason of its own.

## Facts verified

- **I-1, as folded, matches the code's shape and is complete.**
  - *"In this run" is well defined.* `member` and `address` each take
    one `--epoch` and one `--slot` (`address.rs` L24, L27) and call
    `handout::checks` once for that member (`address.rs` L156,
    `member.rs` L173). `verify`, `export` and `seat` never reach this
    branch. So "the open test refuses the same member in this run" can
    only mean that call's open verdict. The words "in this run" add
    nothing, but they are not wrong.
  - *Both refusals can print for one member.* With neither flag given,
    `open_handout` refuses an open member. The R2-24 branch then also
    refuses (`handout.rs` L144-157: `!open_consent`,
    `!accept_deadline`, `!for_spend`, and the check with open locks
    excluded passes). Under the new text exactly one of the two names
    `--open-slot` on an "override:" line, the open refusal's.
    `address.rs` prints the "if you are migrating" lines between them
    (L169-180). So "printed before it" still holds.
  - *Neither cannot print an override.* The open test either refuses,
    and names the flag, or passes, and the deadline refusal now names
    it itself. A marked row with its bit set, `--open-slot`,
    `--accept-deadline` and `--for-spend` each keep the branch from
    firing. The note itself also names `--open-slot` in both cases.
  - *The test in Build impact (5) can be built.* Take an
    `after()`-only template with one lock-holding unit (L = 1, S = 17),
    and create a `classic` card at a tip before epoch 0's deadline.
    Then run `mr address --epoch 0 --slot 15` at a tip past that
    deadline.
    - Slot 15's paths are A (no lock) and B (`after` set to 1). Slot
      0's B opens at D(0), which is past, so both open at once. The
      open test (`open_handout` / `open_test`) passes.
    - Reorder finds no inversion. It is not a lock-up, since A
      spends without a lock. The horizon is not reached. `open` locks
      are not clamped (`clamped_verdict` counts only `Shift` and
      `Deadline`).
    - The deadline check fails on height 1 and passes with that lock
      excluded, so the R2-24 branch fires alone.
  - *Funds are safe either way.* The member is refused until a flag is
    given.
- **M-2 coverage is complete.** I grepped for "at `create` only", "for
  `create`", "consent at `create`" and "At `create`**". Every hit about
  the open exclusion is now covered:
  - E47 (i) L2585 and L2587, through the erratum's "in both places";
  - E47 build readings (7) L2637;
  - §6 L13363, which reads "at `create` or `upgrade`";
  - §3 L6728-6729, which already said "`create` or `upgrade`".

  The other hits are not about the exclusion:
  - L1736 (r48 m1);
  - L2295 and L17503 (the 600 s rate);
  - L3226 (the R2-12 repeat warning);
  - L12988, a test vector in which `create` is the verb exercised;
  - L13686 and L14053.
- **N-1 is consistent with §7 `verify`.** Two empty answers are "seed L
  without a passphrase, refused by step (1)'s `--hot-parent-passphrase`
  mismatch text" (L16824-16827). An empty value is the same.
  - Under `yes`, the mismatch text refuses it, and nothing is asked:
    `parentage.rs` asks once more only when `said_yes &&
    parent.has_passphrase() && !fills(..)`, L320.
  - Under `no`, it passes, since `said_yes != has_passphrase()` is
    false.

  This matches the end-of-input rule's own reason: "an empty answer is
  a passphrase of none, not a missing one" (L16832-16833).
- **N-2.** The fourth condition now has "no `--word1 @j` is given",
  which matches `seating.rs`: `word1[u]` is tested before `by_record[u]`
  (L4462-4474). See N-2 below for the third condition.
- **N-3.** §7 L14330-14331 now reads "the card's tag after "warning: "",
  matching `pr48_build.rs`'s "warning: card 1 [". See N-3 below for §4.
- **N-4.** Fixed (§6 L13385-13387).
- **N-5.** Fixed (§5 L8322-8324, "for a marked row"). The fold's claim
  that journeys r4 J5's row was marked is borne out by review r121 I1's
  fix (L44): "the J5 card (`keep shift:-1`, own-wallet,
  `--open-slot`)".
- **N-6.** The PR 52 summary at L5489 is now in the erratum. The cites
  are right at `47953d0`:
  - `policy.rs` L181-200 runs from the comment "A refusal that is only
    the `open` lock's" to the `return Err` block's close;
  - L169 is `open_excluded`;
  - L174-176 are the `open_lock_refused` need;
  - `export.rs` L969-980 runs from the comment to the loop's close.
- **N-7.** The ragged lines r219 named are reflowed. The short lines
  left in the entry are forced by a long code token on the next line:
  - L5896, by `guard::open_lock_refused`;
  - L5901, by `pr49_upgrade_open_slot_needed_for_open_lock_deadline`;
  - L5905, by `pr52_upgrade_open_lock_deadline_refused_without_open_slot`;
  - L5815, by the quoted "override: --open-slot".
- **M-3, M-4.** Both are folded as proposed (status L5832-5836,
  L5886-5889).
- **Item 6 is still safe.** The exclusion covers only
  `LockOrigin::Open` locks (`guard.rs` `deadline_verdict`). Such a lock
  is always height 1 or time 0: past, never "near". So excluding it
  cannot hide a near deadline. Every `Shift`, `Deadline` and epoch lock
  still meets the guardrail at the first receivable epoch, the
  `keep shift:-1` clamp included.
  - A slot-1-and-up row receives only by a hand-out (§7 L14240-14242,
    §5 L8325-8326), where:
    - an unmarked row meets the open test and the R2-24 branch;
    - a marked row with no bit meets them the same way;
    - a marked row with its bit set was consented at `upgrade` with
      `--open-slot`.
  - (0, 0) has no `open` lock.
  - `--for-spend` skips the deadline guardrail but keeps the open test
    (`handout.rs` L70-73, L91), and it emits a spend, not a receive
    address.
  - `export` marks open members not-for-receiving.
  - Nothing new lets `upgrade` mint an unchecked past or near deadline.
- **Text lost (9cee1d20 against 28ac3da5).** Removed and added text
  were compared clause by clause. Each removal is a deliberate change:
  - item 5's "printed once, by the open test's refusal of the same row
    before it" is replaced by the two-case rule;
  - "as built there" is dropped from the *default*, which is now a
    build change;
  - "(1) none, as built" becomes "(1) no code change … add rows";
  - Build impact (5) "as built at hand-out (`handout.rs`,
    `jf2_24_open_row_refusal_no_accept_deadline`)" becomes a change,
    and the test is still named;
  - "Reviews: pending" becomes the r219 line.

  Every cite and test name that 9cee1d20 gave is still there. The §6
  and §7 reflows keep every clause.
- **Status cites at HEAD.** Each was checked by line:
  - the E47 entry, L2584-2590 and L2634-2637;
  - the PR 52 entry, L5450-5455, L5489 and L5554-5557;
  - §4, L7632-7636;
  - §5, L8322-8326;
  - §6, L13363-13397;
  - §7, L14330-14331;
  - §7 `create`, L15070-15080;
  - §7 `verify`, L16836-16854.
- **The spend line is the code's text, verbatim.** It matches
  `DEADLINE_SPEND`, `handout.rs` L171. It is accurate:
  - `--for-spend` skips the deadline guardrail through `take(.., skip)`;
  - `address` and `member` push the line on every deadline refusal
    without `--accept-deadline` and `--for-spend`, L135-137.

  See M-4 for its scope and reason.
- **Style.** Python was run over all 253 added lines (L5766-16854).
  - No line is over 74 characters.
  - No gendered pronoun.
  - No line starts with a list marker.
  - Backticks, double quotes, parentheses and asterisks balance over:
    - the entry, L5766-5918;
    - §5, L8319-8327;
    - §6, L13355-13398;
    - §7, L14318-14348;
    - §7 `create`, L15066-15084;
    - §7 `verify`, L16836-16860.
  - The file ends with a newline.
  - *Default* markers: two places lack a reason (M-4 and N-1).
  - Ragged lines: one (N-4).

## Minor

**M-1. The rule names one cause for the open test passing, and that
cause is not the only one or the common one.** §6 L13376-13379 reads
"when the open test passes the member (slot 0's path open too at that
epoch, its deadline past or within the short-delay threshold of the
tip)". Status item (5), L5814-5815, reads "slot 0's path being open
too at that epoch".

- The open test passes when no path of the member opens within the
  threshold, nor earlier than slot 0's same path by more than the
  threshold (§6 L13021-13027). An opened `after()` can leave every path
  it sits on still held by another lock that `open` did not touch.
- Example: a `classic` row 16 + k that opens only an outer unit's
  `after(D)` above inner alternatives that hold their own `older()`.
  Take `or_d(pk(A), and_v(v:after(D), or_d(and_v(v:pk(B), older(N1)),
  and_v(v:pk(C), older(N2)))))`, and the row that opens the outer unit.
  - At an epoch with D(e) within N1 + the threshold of the tip, the
    member is not open. The open test passes, though slot 0's B path is
    itself held by `older(N1)` and is not open.
  - D(e) may be months ahead and pass the deadline guardrail at slot 0.
  - The opened `after(1)` is past, so the R2-24 branch fires.

  So the "passes" case is not limited to an epoch whose slot-0 deadline
  is past or two weeks off. It can arise at an ordinary receivable
  epoch on any nested template.
- A port author reading the parenthetical as the condition would test
  only the past-deadline case (the one Build impact (5) names).

*Fix:*
- In §6, read: "when the open test passes the member (no path then
  opens within the short-delay threshold or earlier than slot 0's by
  more than it: slot 0's own deadline at that epoch past or near, say,
  or another lock on the opened path still holding it), this refusal
  prints "override: --open-slot" itself".
- In status (5), read "when the open test passes the member (§6)" and
  drop "slot 0's path being open too at that epoch".
- In Build impact (5), add a second test: the nested template above,
  `classic` row 16 + k for the outer unit, handed out at an epoch with
  D(e) in that window. It is refused with the note and "override:
  --open-slot", exit 1, and the open test prints nothing.

**M-2. The note "(the open row's lock: `--open-slot` lifts this too)"
is wrong when the open test passed.** §6 L13368-13369; status
L5807-5809; `OPEN_LOCK_NOTE`, `handout.rs` L167.

- "Open row" is a defined term: "one whose destination member the open
  test finds open … so that `mr address` refuses it without
  `--open-slot`" (§7a L18728-18730; status L743-745). In the case that
  I-1 and M-1 cover, the open test passed. By that definition the row
  is not an open row at this epoch: §7a's migration keeps its funds at
  S′ = S, not slot 0.
- "Too" meant "as well as the open refusal above" (the code comment
  at `handout.rs` L138-142: "is lifted by `--open-slot` too, which the
  open guardrail above already demands"). With no open refusal printed,
  "too" refers to nothing. The refusal prints no "override:
  --accept-deadline" line for it to refer to either.
- §6 L13351's deadline label "(any time, an open row)" already uses
  "open row" for "a height of 1 or less, set by `open`". That is a
  second sense, older than this fold. This case is where the two senses
  meet on one screen.

*Fix:* keep the build's text where the open test refused, which leaves
`m11_golden__address_open_refused` unchanged. Give the passing case its
own text. In §6 read: "the refusal adds, as the line before the one
naming `member --for-spend`, "(the open row's lock: `--open-slot` lifts
this too)" when the open test refused the member, and "(a lock that
`open` set: `--open-slot` lifts this)" when it passed it (*default*:
"open row" is §7a's term for a row the open test finds open, and "too"
points at that test's refusal, so neither holds when the test passed)".
Mirror this in status (5) and Build impact (5): `handout.rs` picks the
note by the open verdict.

**M-3. "As the line before its last" puts the note in the wrong
place.** §6 L13369-13370 reads "as the line before its last, which
names `member --for-spend`". Status L5809-5810 reads "as the line
before its last, the line naming `member --for-spend`".

- The refusal's last line is "why: …", or "override: --open-slot" in
  the case the fold just added. It is not the spend line.
  `Error::Guardrail`'s text is `lines`, then "why:" (`handout.rs`
  L155), and `Verdict::refusal_text` adds "override:" after "why:"
  (`guard.rs` L329-339). §6 L12740 itself says each refusal "prints why
  it exists".
- So "its last" and "which names `member --for-spend`" contradict each
  other. This is r219 M-1's first suggested wording; its second, "before
  the line naming `member --for-spend`", was exact.

*Fix:* read "as the line just before the one naming `member
--for-spend` (…), which precedes its "why:" line" in both places.

**M-4. The spend line is spec text at one refusal only, with no reason
of its own.** §6 L13370-13372; status L5810.

- `handout.rs` L135-137 pushes `DEADLINE_SPEND` onto every hand-out
  deadline refusal without `--accept-deadline` and `--for-spend`, the
  usual one included. The code comment gives its source: "errata E51
  "fix-list Minors and Nits"; journey J3 F5".
- The spec has the line nowhere else. A grep for "rather than hand it
  out", "skips this guardrail" and "fix-list Minors and Nits" finds
  only L13371. So §6 now gives the line inside the R2-24 sentence, as
  that refusal's anchor, and says nothing of "the usual one" printing
  it too.
- "As built" is the only warrant. No *default* gives a reason. Item 5's
  *default* reasons are about the override flag, not this line.
- The text is accurate: `--for-spend` does skip the deadline guardrail
  (`take(.., skip)`, L207-217). But where the open test also refused,
  `member --for-spend` still needs `--open-slot` (L70-73, L91). Saying
  so would help the reader.

*Fix:* state the line once, at the guardrail's refusal, not inside the
R2-24 sentence. After "unless given `--accept-deadline`" (L13359),
read: "A hand-out it refuses (`member` without `--for-spend`,
`address`) ends its lines with "to spend from this member rather than
hand it out, run `mr member` with `--for-spend`, which skips this
guardrail" (*default*, as built, the build's E51 fix-list reading,
journey J3 F5: a user refused a hand-out may mean to spend from that
member, and `--for-spend` is the verb that does; the open test still
applies there)". In the R2-24 sentence, keep only "as the line just
before the spend line (above)". Add to the status entry's item (5)
that the line is now spec text for every hand-out deadline refusal,
with Build impact "none, as built (`handout.rs` L135-137)".

## Nit

**N-1. The empty-value rule has no cite, and an earlier sentence is
still unqualified.** §7 `verify` L16848-16850, L16834-16836.

- "an empty value is seed L without a passphrase, as two empty answers
  are, so it passes that check with `no` and is refused by its text
  with `yes`, nothing asked" carries neither a *default* nor "(review
  r219 N-1)". The status entry has the cite and §7 does not.
- L16834-16836 still read "§5c's `--passphrase <n>=…` … is taken in
  its place, … a no-seat parent's then asked once more (step (1))".
  That has no "not empty, with `yes`", so it disagrees with the
  sentence after it in the `no` and empty cases.

*Fix:*
- After "nothing asked", add "(*default*, review r219 N-1: an empty
  answer is a passphrase of none, above)".
- At L16836, read "a no-seat parent's then asked once more when the
  value is not empty and `--hot-parent-passphrase yes` is given (step
  (1))".

**N-2. The third typed-letter condition still reads "alone".** §7
`create` L15066-15067 reads "the card carries no fingerprints and
`--word1 @j` alone confirms the seat".

- With `--word1 @j` given for a record's hot seat, the record confirms
  the seat too. On that reading "alone" fails. The fourth condition now
  fails too ("no `--word1 @j` is given"), so no text holds, and "the
  first of these four that holds" prints none.
- The build prints the `--word1` text (`seating.rs` L4462-4467).

*Fix:* read "and `--word1 @j` confirms the seat (a record's hot seat
included)". This is r219 N-2's second option; the fold took only the
first.

**N-3. §4 still says the tag starts the warning.**

- §4 L7625-7626 reads "each such warning in a run of several cards
  starts "card <c> [<d8>]: "".
- §4 L7633-7634 reads "§7's coin-type warning … starts with the card's
  tag too".
- §7 L14331 now says "after "warning: "", and status (4), L5800, says
  both at once: "starts with the card's tag too, after "warning: "".

*Fix:* at §4 L7626, read "starts, after "warning: ", "card <c> [<d8>]:
"". In status (4), read "carries the card's tag too, after "warning:
"".

**N-4. One ragged line.** §7 `verify` L16854 (41 characters, "sitting,
checks the other seeds), and a") is followed by "`--passphrase` value
for another seed …", which fits. That is where the reflow stopped.

*Fix:* reflow L16851-16858.
