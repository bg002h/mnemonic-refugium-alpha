# Re-check of the spec PR 48/49 review r1 Minors/Nits fold

Scope: refugium `c0be24f` and `46527d0` (read with `git show`; spec at
`46527d0`, `design/SPEC_refugium_mr1.md`); toolkit `e922fa1`, `145ee77`,
`8350087` (`docs/manual/src/40-cli-reference/45-mr.md`). Reviews:
`whole-diff-mr-pr48-r1.md` (M-1..M-5, N-1..N-5) and
`whole-diff-mr-pr45-minors-recheck.md` (Minor 1-2, Nit 1-3). Read-only: no
cargo, no tree reads; tests were read, not run. Spec PR 52 (on master) may
supersede readings 15/16; conflicts are noted, not counted as fold errors.

## Critical
None.

## Important
None.

## Minor

1. **Q7 as finally built: `--open-slot` is "needed" at `upgrade` for a flag
   whose absence changes nothing** (`crates/mr-cli/src/create/policy.rs`
   guards loop, `ctx.verb == Upgrade && guard::open_lock_refused(...)` then
   `deadline_verdict(..., true)`; `crates/mr-codec/src/guard.rs`
   `open_lock_refused`; M).
   The code is correct for what it does: `open_lock_refused` mirrors
   `deadline_verdict`'s own test exactly (absolute lock, `LockOrigin::Open`,
   `v < now || v - now < need`, the same height/time pairing, same
   `member_paths` error path, same epoch `first`), so `need_open` is true
   exactly when the guardrail without its exclusion would refuse, and the
   unneeded-warning is then suppressed. `46527d0` rightly backed out the
   `!upgrade || c.open_slot` refusal (it broke three preset rows) and logged
   it as reading 16 with a spec gap. Residual: the user-visible rule is now
   "the flag is not called unneeded, yet the run passes without it", which
   reads against spec §6 L12038-12046 ("At `create` ... replaces the consent
   condition above for `create`'s own check", i.e. at `upgrade` the open
   lock meets the guardrail unless `--open-slot`) and against §7 create
   L13581-13584's own definition ("when the run without it would refuse no
   row": the run without it refuses none here). Logged honestly in reading 16
   and the manual (45-mr.md says "the run itself passes with or without it");
   it is a spec-thread ruling (and may be moved by PR 52). The row
   `pr49_upgrade_open_slot_needed_for_open_lock_deadline` does test the rule
   as built: pre-fold code gave the guardrail the exclusion and left
   `need_open` false, so `lacks("`--open-slot`: no row ...")` fails on it; the
   `keep shift:1` control and the `create` control keep the warning.
   No fix here; keep the spec-gap record open.

2. **M-4's precedence puts `--word1`/record ahead of the fingerprint text**
   (`crates/mr-codec/src/seating.rs` accept-typed loop: by_seed, then
   `word1[u]`, then `by_record[u]`, then `inputs.fingerprints`; M).
   Spec §7 L13575-13580 words two texts: given seed, "or, when no given seed
   checks it", the fingerprint text. A card WITH fingerprints plus
   `--word1 @j=...` plus `--accept-typed-letter @j` now gets the `--word1`
   text (and a record run on a fingerprinted card gets the `--hot-record`
   text) where a literal reading gives the fingerprint text. The order is
   stated in the TRACE handling ("a given seed, then `--word1`, then a
   record, then the card's fingerprints") and reading 18 covers seed vs
   `--word1`, but reading 18 does not say `--word1` beats fingerprints, and
   `pr45_record_unneeded_accept_typed_letter_warned` (a fingerprinted card:
   `FP_A` is checked elsewhere in that file) pins the record text over the
   fingerprint one. Both texts are true; fails safe. Add one clause to
   reading 18 (or 15) naming the `--word1`/record over fingerprints order.

## Nit

1. **Manual's missing-record text omits a third variant**
   (toolkit `45-mr.md` verify step 1 and online-checks paragraph, `e922fa1`
   and `145ee77`; N). The two texts now match the code word for word
   (`hotrecord.rs:253` and `:278-283` `_` arm). There is a third,
   `PathNeed::HotOn` ("`--hot-key` has no record at <p>, set <id>'s hot seat
   path: that card carries no fingerprint there, ... give the hot child's
   record at <p>"), which the manual's "a path with none" sentence also
   covers without saying so. Say "among others" or name it.

2. **No post-fold gate count recorded for the PR 48/49 fold**
   (`design/TRACE_mr_v0_1.md`, review r1 Minors fold note; N). The PR 45/47
   fold now records 2,705 (Nit 3 of the earlier re-check done), but this
   fold's note, which changes five source files and adds 7 rows, gives
   only the table delta (2,082 to 2,089). The `46527d0` commit message says
   it fixed three broken rows, so a final nextest count belongs in the note.

3. **N-2's size helper parses a `Debug` string**
   (`crates/mr-codec/tests/pr48_build.rs` `script_bytes`; N). It splits
   `{c:?}` at "got: " and trims " }" (vendor `context.rs:50`: fields are
   `{ max, got }`, so the string is `MaxRedeemScriptSizeExceeded { max: 520,
   got: 521 }` and the parse works). It breaks silently if the field order
   in the vendored enum changes; the assertion on the `starts_with` prefix
   and the `panic!` on parse make that loud, not silent. Acceptable.
   The pinned values 519/520/520/521 are unchanged.

## Per-finding verdicts

PR 48 r1:
- **M-1**: correct. `current.rs` untouched (`last > hi`, spec thread
  confirmed a slot ending AT e_hi refuses); the row is renamed
  `pr49_current_slot_ending_at_ehi_refuses` (its TRACE row at L5041 cites
  the new name), and `pr49_current_slot_ending_strictly_before_ehi_refuses`
  is new, a real `E_s < e_hi` test (slot 1 `shift:+3`, `--slot 1`, ends 9,
  set and e_hi 12, refusal and `lacks` cap line) with the boundary slot 0
  as a control. Quote L15787 verified.
- **M-2**: correct and complete for the stated scope. `export.rs` moves
  `card_tag` above the loop and tags `HashFragment` and `SharedOriginPath`
  (the two warnings of `Warning`, `card.rs:668`) as `{card_tag}{w}`; the tag
  is empty in a one-card run (`runs.len() > 1`), so one-card output is
  unchanged and the no-tag texts are byte-equal. `Report::warn` is
  unchanged (`common.rs:327`, "each distinct text once"): the tag makes the
  same text of two cards two texts, so cross-card repeats print once per
  card, and a repeat within one card (same tag) is still dropped, as spec §4
  L6621 reads. `CoinType` stays untagged (names the network, reading 17,
  logged). Rows: two-card shared-path run (two digests asserted different,
  one tagged line per card, none untagged, tails equal, one-card untagged),
  and a hash-fragment card beside `sh()` (tagged; alone untagged). They test
  the rule. Not covered: a within-card repeat (relies on unchanged code).
  Other untagged `r.warn` sites (`seating.warnings`, `export.rs`
  ~2251) are seating texts, not card.warnings; out of M-2's scope.
- **M-3**: correct. Manual units clause gives both marks word for word
  (`describe.rs:234,237`; `describe.rs:153` the "refused by the member row
  check (...)" frame) and `decode`'s clause says it prints the same marks
  (pinned by `pr48_units_decode_size_marks`).
- **M-4**: correct. The spec thread's default text is exact: "`--accept-typed-letter
  @j`: seat @j's letter is given by `--word1 @j`; the flag changes nothing"
  (`seating.rs`, `j = seats[u].typed`). The record text is a flagged build
  reading (15) in the same form. Row `pr49_typed_letter_unneeded_by_word1_warned`
  uses `--no-fingerprints` so no other text can fire, asserts the exact
  line, `lacks` the seed and fingerprint texts and `@1`. See Minor 2.
- **M-5**: kept, reading 14; the argument (monotone validity, an
  `--epochs` start past the set's end is refused first, so the line is
  false only on a card every slot of which is refused) holds and fails safe.
- **N-1, N-3**: done (comment; quotes L16750 and L16766 verified, and each
  quote has one hit on its line). **N-2**: done and then corrected in
  `46527d0` (the Legacy context refuses over 520 at parse, so the helper
  reads `got`; Nit 3). **N-4**: kept. **N-5**: heading says 13 readings,
  14 to 18 added.

PR 45 re-check:
- **Minor 1**: manual split into the two texts, word for word (see Nit 1).
- **Minor 2**: TRACE spec-gaps line now says `--sibling-keys` is missing from
  §7 L12505-12511 (verified against the earlier report's lines).
- **Nit 1**: `pr45_record_whitespace_refused` is real: the three padded
  `--hot-record` values (trailing space, inside, after `=`) each hit
  `split_value`'s `w.is_empty() || w.contains(char::is_whitespace)` or
  `ChildRef::parse` (exit 2), a control `--hot-parent-fp FP_A` passes and
  three padded forms fail `parse_parent_fp` (no trim: `s.len() != 8`). The
  alias `let t = s;` is gone. Weak spot only: the extra
  `!contains("name of the device")` assertion is a coarse negative; `code(2)`
  carries the test.
- **Nit 2**: reads "9, 10, 17 (including check (g)'s "by key") and 18".
- **Nit 3**: 2,705 recorded at `a662558` (the merge's 2,704 plus one row).

## Spec texts word for word
Checked against the spec at `46527d0`: the `--word1` typed-letter text
(exact); §7 export L16750/L16766 quotes; the four new-row quotes L15787,
L6621, L13575, L10999 and L12038 each hit that line once. Manual texts
mirror the code: "its P2WSH script would be over 3,600 bytes, which is not
standard", "its P2SH script would be over 520 bytes, the most a spend may
push", both typed-letter warnings, the tagged hash-fragment and
shared-origin warnings, the `upgrade` open-slot paragraph as finally edited
in `8350087` (matches the `46527d0` behaviour, "the run itself passes with
or without it").
Possible PR 52 interplay: reading 16 (spec gap on whether `upgrade` refuses
an unmarked open row's past lock without `--open-slot`) and reading 15's
record text (no spec text) are the ones a later spec pass may settle.

## TRACE counts (recomputed by script over the table at `46527d0`)
Every phase row's D+P+W+O+F+V+A equals its Rows (no BAD row); column totals
D 99, P 533, W 118, O 498, F 221, V 207, A 413, sum **2,089** = Total. The
fold's deltas from 2,082 match the 7 rows: M11 +1 P, M12 +2 W, M13a +1 P +2 W
(whitespace; word1 and record warnings), M13b +1 W (kind corrected from P to
W in `46527d0`, in both the table and the Q7 log row), so P 531 to 533, W 113
to 118. The 7 row names equal the 7 new `#[test]` fns of the diff (3 in
`pr49_build.rs`, 2 in `pr48_build.rs`, 2 in `pr45_build.rs`); the renamed row
is not double-counted.

## Tally
C / I / M / N: **0 / 0 / 2 / 3**. GREEN: both Minors are spec-reading
records (reading 16's no-op flag and the word1/record-over-fingerprints
order), no behaviour or funds issue; tests were not run here.
