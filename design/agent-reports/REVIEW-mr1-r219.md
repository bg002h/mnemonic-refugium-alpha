# REVIEW-mr1-r219: build readings of PRs 51 and 52 (9cee1d20, after 68bd8d64)

Counts: 0 / 1 / 4 / 7

Scope: `git diff 68bd8d64 9cee1d20 -- design/SPEC_refugium_mr1.md`, HEAD
9cee1d20 (`git pull`: already up to date). The build was read by hash at
`/home/claude/mr-build` `47953d0`: TRACE "Spec PR 51/52 build log",
`agent-reports/whole-diff-mr-pr51-r1.md` and `-r2.md`,
`verify/parentage.rs`, `create/hotrun.rs`, `create/policy.rs`,
`mr-cli/src/export.rs`, `mr-codec/src/seating.rs`, `handout.rs` (both
crates), `guard.rs` (`deadline_verdict`, `open_lock_refused`,
`open_handout`, `open_verdict`), `error.rs` (`Error::Guardrail`),
`common.rs` (`ask`, `ask_secret`, `Report::warn`) and the snapshot
`m11_golden__address_open_refused`.

One Important finding: item 5's claim that the open test always refuses
the same row first is false at some epochs. The build then prints a
deadline refusal with no override line.

## Facts verified

- **Item 6 is safe.** No `upgrade` under the new text mints a card with
  a past or near deadline at its first receivable epoch that no check or
  consent catches.
  - The exclusion covers only locks with `LockOrigin::Open`
    (`guard.rs` `deadline_verdict`). Every other lock of every row still
    meets the guardrail at the first receivable epoch, as at `create`.
    That includes a `keep shift:-1` clamp, whose origin is `Shift`.
  - *Unmarked row, through `upgrade`.* The open test prints the row and
    never refuses it ("not refused here; `member` and `address` refuse it
    without `--open-slot`", `open_verdict`). The guardrail leaves the
    `open` lock out, and no bit is set. At hand-out the open test meets
    the row with no bit (`open_handout`). The guardrail excludes the lock
    only with `--open-slot` (`handout.rs`:
    `consents.open_slot || consented_open`), so without that flag one of
    the two refuses. §5 L8294-8296 ("`address` runs the open refusal and
    the deadline guardrail again, as on a `create`d card") and §6
    L13332-13336 (the consent condition at hand-out) say the same.
  - *Marked row, through `upgrade`.* The open test runs over the row's
    whole receivable range and refuses without `--open-slot`. With the
    flag the bit is set (`policy.rs` L136-144). At hand-out the bit skips
    the open test and excludes the `open` lock only. That is E47's
    one-time consent, the same as `create`'s.
  - Slot 0 has no `open` lock (`uprun.rs` L571, r2). The (0, 0) sweep
    sends coins through `mr address`, which runs every guardrail.
  - §7 L14240-14242: neither verb prints an address of slot 1 and up, so
    those rows receive only by a hand-out. The fold's reason holds.
- **No other text contradicts the new reading.** Checked: §5 L8278-8296;
  §6's open test L13010-13018 ("Only a marked row is refused there"
  sits at L13016-13017, split across a line break); §7 *How `upgrade`
  runs* L16205-16210 and its *deadline and sweep prints* L16447; §7 kit
  notes L15496-15500; §7a L18685-18692; §10 L19962. None presumes an
  `upgrade` refusal of an `open` lock. §5 L8292-8293 has a stale clause
  (N-5).
- **Item 1.** The texts are verbatim:
  - `parentage.rs` L300 and L303 hold the two questions.
  - L317 and `hotrun.rs` L420 hold the once-more question, word for
    word.
  - End of input goes to `none_given` (L118-122) and a differing answer
    to `differs` (L125-129). Those are §7 `verify`'s two texts
    (L16771-16772, L16792-16793).
  - With `no` there is no ask: the ask needs `said_yes`. The mismatch
    check follows at once, `said_yes != parent.has_passphrase()`.
  - The questions go to stderr (`ask`, `crate::out::prompt`).
- **Item 3.** The order in `seating.rs` L4446-4474 is seed, fingerprints,
  `--word1`, record, as written. The record branch is L4468-4474.
  - A record's hot seat never meets the seed loop (`by_record` skips it,
    L4136), so "no given seed checks it" is always true there.
  - At `create` the word is required (`--hot-record
    <letter>/<12|24>/<i>=<word>`, L15315), so the record does give word
    1.
  - It is reachable: `pr45_record_unneeded_accept_typed_letter_warned`
    runs with `--no-fingerprints`.
- **Item 4.** In the build the tag goes after "warning: " ("warning: card
  1 [", `pr48_build.rs` L689, L714). The tag is §4's "card <c> [<d8>]:
  ", the same format. `export.rs` L969-980 leaves `CoinType` untagged.
  The code comment quoted ("names the network the run reads on, not the
  card") is verbatim. `Report::warn` drops the same text a second time,
  so today two cards with the same coin-type warning print it once.
- **Item 5 at hand-out.** The snapshot `m11_golden__address_open_refused`
  prints:
  1. the open refusal, ending "override: --open-slot";
  2. "deadline: height 1 (any time, an open row): already past";
  3. the note;
  4. "to spend from this member rather than hand it out, …";
  5. "why: …".

  The deadline refusal has no override line (`handout.rs` L144-157:
  `text` is only the lines and "why:"). The note goes before the last
  line (`v.lines.len() - 1`), which is the spend line, not "why:".
- **Item 6, build side.** `policy.rs` L168-169 (`open_excluded`) and
  L174-176 (`open_lock_refused`) are cited rightly. Every test named in
  Build impact (2), (3), (5) and (6) exists at `47953d0`.
- **Cites.**
  - E47 L2584-2590 and the PR 52 entry L5450-5455 and L5554-5557 quote
    their texts verbatim.
  - The fold's own cites hold: §4 L7602-7606, §5 L8294-8296, §6
    L13336-13358, §7 L14292-14293, §7 `create` L15032-15042 and §7
    `verify` L16798-16813.
  - The renumbering is right. The build's readings 10 and 12 are item
    (1), reading 8 is (2), reading 5 is (3), fold reading 19 is (5),
    and fold reading 20 with r2 M-5 is (6).
  - The bare "(*default*, item 1:" at §7 `verify` meant PRs 45 and 47,
    item 1 (L5224-5231: "the sitting checks …"), so the expansion is
    right and needed. It now follows a PRs 51 and 52 cite. "the same
    item" (L16809) refers to PRs 51 and 52, item 1.
- **Text lost.** Removed and added text were compared word by word. Only
  the deleted `--open-slot` gloss goes, with its cites (review r211 N-4,
  r212 N-6, PRs 48 and 49 item 7), which the erratum records. The §7
  coin-type reflow and the §6 paragraph keep every clause.
- **Style, over every added line** (Python).
  - No line is over 74 characters.
  - No gendered pronoun.
  - No line starts with a list marker.
  - Backticks, quotes and parentheses balance over the entry
    (L5766-5888), §6 L13320-13372, §7 `create` L15029-15046 and §7
    `verify` L16798-16813.
  - Each new *default* gives a reason.
  - The file ends with a newline.
  - Ragged lines: N-7.

## Important

**I-1. Item 5 says the open test always refuses the same row first. It
does not, and the deadline refusal then names no override.** §6
L13339-13343; status L5800-5811.

- The text reads: "its override reads "override: --open-slot" …,
  printed once, by the open test's refusal of the same row before it
  (the row is open, so that test refuses it too)".
- The open test compares the member with slot 0 at the same epoch (§6
  L12991-12997, `open_test`). Take an epoch where slot 0's deadline is
  already past, or within the short-delay threshold of the tip. Slot 0's
  path is then open too, so a member whose only locks are `open`'s is
  not open.
- An example: a `classic` card on an `after()`-only template (row 15
  opens the one lock-holding unit), handed out with `mr address --epoch
  0 --slot 15` once epoch 0's deadline has passed. `--min-lead 0` with a
  slot-0 deadline under two weeks away does the same. A marked row
  without the bit behaves the same way.
- Then the open test passes. The deadline guardrail refuses only the
  `open` lock, and the R2-24 branch fires (`handout.rs` L144-157). The
  refusal prints the note "… `--open-slot` lifts this **too**" and **no
  override line**, and no other refusal names one. This breaks §6
  L12710: "Every refusal below names its override flag."
- Funds are safe: the member is still refused. The text is false, and
  so is the refusal's shape.

*Fix:*
- In §6, read: "its override line reads "override: --open-slot" in
  place of "override: --accept-deadline", which still passes it. When
  the open test refuses the same member in this run, that test's
  refusal, printed before it, already names the flag, and this refusal
  prints no override line of its own."
- In status item (5), the same.
- Build impact (5): `handout.rs` drops the override line only when
  `open` refused. A test: an `after()`-only `classic` card, `address
  --epoch 0 --slot 15` past epoch 0's deadline, refused with the note
  and "override: --open-slot", exit 1.
- Better still, the note's "too" could be dropped when the open test
  passed.

## Minor

**M-1. Item 5's wording of the override is not exact for the case it
covers.** §6 L13339-13343; status L5803-5807.

- "its override reads "override: --open-slot" … printed once, by the
  open test's refusal" can be read as the deadline refusal printing that
  line itself. The build's `upgrade` copy did exactly that (`policy.rs`
  L193-194).
- The snapshot shows the deadline refusal prints none.
- "before its "why:" line" is true but not exact. The note sits before
  the spend line "to spend from this member rather than hand it out,
  …", which the spec does not give at all, and that line precedes
  "why:".

*Fix:* with I-1's text, say "adds … as the line before its last" or
"before the line naming `member --for-spend`". Give the spend line's
text, or record its absence as a gap.

**M-2. The E47 erratum amends one phrase of item (i), and leaves two
others that say `create` only.**

- E47 (i) opens "(i) at `create` a lock `open` set is left to the open
  test, and the open-consent bit is set only …" (L2584-2586). The
  erratum reads only "this relaxes, at `create` only, …" as "at
  `create` and `upgrade`".
- The E47 build-readings entry, item (7), reads "§6's consent condition
  relaxed for `create`, r65 I-2" (L2634-2637).
- §6 L13333 still calls the bit "the one-time consent at `create`". It
  is also set at `upgrade`, so "or `upgrade`" belongs there.

*Fix:* in the erratum, read "its item (i), "at `create` a lock `open`
set is left to the open test" and "this relaxes, at `create` only, the
sentence before it", left as written, is to be read "at `create` and
`upgrade`" in both places, as is item (7) of the build readings of E47
below it ("relaxed for `create`")". At L13333, read "the one-time
consent at `create` or `upgrade`".

**M-3. "every `upgrade --preset classic` of an md1 with any `after()`
needed `--open-slot`" is not exact.** Status L5822-5824.

- Under the old text the refusal was the deadline guardrail's, so
  `--accept-deadline` passed it too. r2 M-5 says "refused without
  `--open-slot` or `--accept-deadline`". The fold names only the
  narrower flag.
- `--accept-deadline` lifts every deadline of the row, which makes the
  case for the change stronger, not weaker.
- The "with any `after()`" condition is right, and narrower than r2's
  "every". Row 15 and row 16 + k open every lock-holding unit, and an
  `open` absolute lock is height 1 or time 0, always past at the first
  receivable epoch. An `older()`-only md1 gets no absolute `open` lock
  and was never refused.
- Some such md1s are refused by other rules first: a bare `sh()` with a
  lock row (§5a), and `classic`'s own bare-`sh()` refusal.

*Fix:* read "needed `--open-slot` or `--accept-deadline` (the guardrail
refusing row 15's opened `after()`, always past)". Optionally add
"unless another rule refused it first".

**M-4. Build impact (1), "none, as built", ratifies an untested branch.**
Status L5852-5853; §7 `verify` L16806-16809.

- The build's r2 carries r1 M-3: there are "no rows for … `--passphrase`
  with `--hot-parent-passphrase no`".
- Item (1) now makes that branch spec text: refused by the mismatch
  text, nothing asked. No row pins it, and none pins the once-more
  question's text.

*Fix:* Build impact (1) should read "the texts are the code's verbatim
(…); add rows: a `--passphrase` value for seed L with `no`, refused by
step (1)'s mismatch text with nothing read from stdin (a stdin line
left unread); and the once-more question's text on stderr".

## Nit

**N-1. An empty `--passphrase` value is not refused under `no`.** §7
`verify` L16806-16809; status L5778-5780.

- `parse_passphrases` takes `A=`, and `has_passphrase` is false for "".
  With `no` the run passes. With `yes` nothing is asked and the
  mismatch text refuses.
- The spec counts an empty answer as "a passphrase of none"
  (L16792-16793).

*Fix:* read "a `--passphrase` value for seed L that is not empty is
refused …". Also say the once-more question comes with `yes` and a
non-empty value only (the build's reading 12).

**N-2. The third and fourth typed-letter texts can both hold.** §7
`create` L15027-15039.

- `--word1 @j` may be given for a record's hot seat. Nothing refuses
  it, and `word1[u]` is then set (`seating.rs` L4203-4216).
- The build prints the `--word1` text. The spec's third condition,
  "`--word1 @j` alone confirms the seat", can be read as false when the
  record confirms it too. On that reading the record text would print.

*Fix:* in the fourth condition add "and no `--word1 @j` is given". Or
say in the third "`--word1 @j` confirms the seat (a record's hot seat
included)".

**N-3. The coin-type tag's place is ambiguous in §7.** §7 L14292-14293.

- §7's quoted text starts "warning: ". "(… after the card's tag, §4)"
  reads as the tag before "warning:".
- The build and §5a put it after: "warning: card 1 [", and §5a's "note:
  card <c> [<d8>]: …".

*Fix:* read "(in an `export` of several cards, the card's tag after
"warning: ", §4)".

**N-4. "for the same reason, below" points the wrong way.** §6
L13349-13350.

- The open test is §6 *Short locks are never handed out by accident*,
  above, at L12991-13018.
- The reason the sentence means does follow in the same sentence. But a
  reader looks below for the open test.

*Fix:* read "and the open test passes an unmarked row there (*Short
locks*, above) for the reason this sentence gives".

**N-5. §5 L8291-8293 still asks for `--open-slot` on a clamp at
`upgrade`.**

- The fold says §5 was checked. But "(and `--open-slot` where that lock
  clamps to its kind's minimum, which opens the path …)" holds at
  `upgrade` only for a marked row.
- For an unmarked row the open test does not refuse there (L13016-13017).
  The exclusion covers only `open` locks, not a `Shift` clamp.

*Fix:* read "(and, for a marked row, `--open-slot` where …)". Or, if
journeys r4 J5's row was unmarked, say what refused it.

**N-6. Three leftovers and cites.**

- The PR 52 entry's review summary still says "the `--open-slot` gloss
  sits under that flag and counts a row (N-6)" (L5489). The erratum
  does not name it.
- Build impact (5) cites `policy.rs` "L180 to L197". The block is
  L181-200: the comment at L181-183, the `if` at L184-200, and L180 is
  the closing brace of the guard above.
- Build impact (4) cites `export.rs` "L970 to L978". The loop and its
  comment are L969-980.

*Fix:* add L5489 to the PR 52 erratum ("its review r212 N-6 summary
likewise"). Cite L181 to L200 and L969 to L980.

**N-7. Ragged lines.**

- L5850 (46 characters) breaks mid-paragraph before "**Build impact**".
- L14297 (58) is where the §7 reflow stopped.
- L5872 (29) and L5876 (53) are short before long code tokens.

*Fix:* reflow L5846-5852 and L14293-14300.
