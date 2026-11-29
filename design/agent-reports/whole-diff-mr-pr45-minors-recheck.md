# Re-check of the spec PR 45/47 Minors/Nits fold

Scope: refugium `a662558` (verify.rs, hotrecord.rs, pr45_build.rs, TRACE) and
toolkit `c6f99fb` (45-mr.md). Read-only: no cargo run (target dir in use), no
tree reads except `git show`; spec read at `a662558`. Tests were therefore
read, not run.

## Critical
None.

## Important
None.

## Minor

1. **Manual step 1 conflates two refusals under one text**
   (toolkit `docs/manual/src/40-cli-reference/45-mr.md:475-477`, `c6f99fb`).
   It says "a record at a path the record does not use, or a path with no
   record, is refused, ``...: give the hot child's records at <paths> only``".
   The build gives that tail only to the first case
   (`crates/mr-codec/src/hotrecord.rs:253`). A path with no record gets
   "`--hot-key` has no record at <path>: give the hot child's record at each of
   <paths>" (`hotrecord.rs:278-283`; pinned at `pr45_build.rs:638`). Spec
   L14624 says only "checks the `--hot-key` paths (above; r176 N-7)", so the
   manual claims a text the build does not print for half the sentence. Fix:
   split the sentence, or quote the manual's own create text at line 1730
   (which is likewise the one-text form, so fix both or say "among others").
   Also the inserted text breaks the paragraph's line wrapping (a ~140-column
   line at 475-477); cosmetic.

2. **TRACE's N-2 rationale misreads the spec**
   (`design/TRACE_mr_v0_1.md`, fold note, N-2 bullet: "§7's list names the
   flags without `--hot-record`"). Spec §7 *Input and output*
   (L12505-12511) lists `--hot-key`, `--hot-parent-passphrase`,
   `--hot-parent-fp`, `--sibling`, `--bundle-card`, `--retire-child`,
   `--compromised`, `--first-hot-child`, `--hot-on`; **`--sibling-keys` is
   not named**. The code is still right (see N-2 below: parser errors are in
   the closed list, and the result matches pre-diff behaviour, exit 2), but
   the note should say so and the gap belongs on the spec-gaps list for the
   spec thread (add `--sibling-keys` to L12505-12511). The manual (45-mr.md
   line 465) already lists it.

## Nit

1. **No test for the N-4 behaviour change.** `hotrecord.rs:84-85,94` now
   refuse `A/24/0= word`, `A/24/0=wor d`, and ` f422b5bc `; nothing in
   `pr45_build.rs`, `pr45_create_usage_errors` or `mr-codec` tests feeds a
   whitespace-padded value (I grepped for padded values and `trim`: none
   before or after). A one-line row (record word with a space, padded
   `--hot-parent-fp`, exit 2) would pin it; the fold added 1 row and this is
   not it. Also `let t = s;` at `hotrecord.rs:94` is a leftover alias; use
   `s` directly.

2. **TRACE "Spec gaps" line reads "build readings 9, 10 and 17, and readings
   17 (...) and 18"** (`TRACE_mr_v0_1.md` ~5198-5200): 17 appears twice.
   Say "9, 10, 17 (including check (g)'s "by key") and 18".

3. **Fold note records no gate for the fold itself** (only the merge's 2,704
   at `caea188`). The commit adds a test, rewrites three, and changes two
   source files; a post-fold `nextest` count should be in the note (or the
   commit message). I could not run it here.

## Per-finding verdicts (all folds judged)

- **M-1** (check (g) "by key"): correct as a record, not a code change.
  Build reading 17 and the spec-gaps line now name it, with the reason. The
  r1 alternative (add to readings) is the one taken. OK.
- **M-2** (vector V): correct. `pr45_build.rs:359-382` builds V on the
  owner-heir preset with `--hot @1`, hot_seat(1), seat @0 seed B (tag 1),
  rounds 1, `--hot-on S --sibling S`, record at `vc.path(1)`, `Some(1)` the
  hot seat in the sitting. Spec L10758-10761: "V, minted from the same record
  values with `--hot @1 --hot-on S --sibling S`". Matches (the preset's @1 is
  the heir seat, per the test comment and TRACE). `--first-hot-child` is not
  given for V, correct since V names S. Build reading 13 retired in the TRACE;
  the vector row text updated. Not run; the sitting's `seeds_of_letters(&[0,1])`
  and `assert child_entry(&v).index == 0` are the unchanged assertions.
- **M-3** (usage rows): correct and stronger. Positive control asserted `ok`;
  each flag well formed (record built by `record_of`, `sibling_of(&o)` for
  `--sibling`/`--bundle-card`) so only `requires` can refuse it; asserts exit 2
  plus clap's "required arguments were not provided" and `--hot-record`.
  Added `--hot-parent-fp`, `--sibling`, `--bundle-card`, `--sibling-keys`.
  `pr45_upgrade_hot_on_without_hot_usage` now asserts "required arguments were
  not provided" and `--hot`. Residual risk only that the control line
  (`--first-hot-child A` on the sitting) passes, which I could not run; a
  mint without `--first-hot-child` and a verify with it is the only odd pair
  (floor 0 either way).
- **M-4** (full text): correct. The asserted string equals spec L14693-14698
  word for word ("first check seed A and its passphrase as typed here; if they
  are right, the child was made from another seed, at another index or with
  another passphrase: before any deposit, make child 24/{i} again on seed A's
  signer, mint again and engrave again"), `<part>` computed in the spec's
  order (letter first, then master fingerprint; a child of another parent
  always differs in master fingerprint, so those two are exhaustive).
- **N-1, N-3**: recorded as build reading 18 with the spec's "seat @<j>" texts
  kept as written; fine.
- **N-2**: correct, complete. `verify.rs:70-71` `requires = "hot_record"`;
  the unreachable plain-form refusal (old `verify.rs:448-452`) is removed. The
  spec allows no plain `verify --sibling-keys` (it is bound to a
  `--sibling`/`--bundle-card`, which themselves require `--hot-record`; §5c
  parentage form only). The same refusal text still exists for `create`
  (`create/sibling.rs:846`, tests `m13a_create_sibling.rs:223`,
  `pr45_build.rs:2517`), untouched, and the parentage form's order refusal
  still uses it. No test, synopsis (`synopses.txt:20` shows the flag only
  inside the parentage form) or manual text relied on the removed refusal
  (grepped the tree at `a662558` and the manual). Exit code 2 equals the
  pre-diff exit (unknown flag), so no regression. Spec silence: Minor 2.
- **N-4**: correct. Both functions are reached only through clap
  value_parsers and `hotrun`/`parentage` over CLI argument strings
  (`create.rs:296,315`, `verify.rs:115`, `upgrade.rs:215`), never over file
  lines, so there is no CRLF input path (no `--hot-record` or
  `--hot-parent-fp` file/line form exists; `--keys-file` is unrelated and
  keeps its own trimming). Spec §5c (a) L10529-10535 ("eight hex digits",
  `<L>/<12|24>/<i>=<word>`) read strictly. No existing test depended on
  trimming. Untested: Nit 1.
- **N-5**: manual step 1 now starts with the `--hot-key` paths check as spec
  L14624 does; the "by <fingerprint|key>" stays, consistent with reading 17.
  Defect: Minor 1.
- **r2 N-1**: new row `pr45_record_accept_typed_unknown_seat_before_question`
  has the control (without the flag the run asks the question), the flag
  `@9` refused with the build's text and `lacks` the question. Pins
  spec §7 L12771 "before any question on stdin". Correct.

## TRACE counts (re-added by script over the table at `a662558`)

Every phase row's seven columns D P W O F V A sum to its Rows (P0 3 ... PE
16), including M13a 422 = 0+149+31+156+59+7+20. Columns: D 99, P 518, W 103,
O 484, F 221, V 207, A 411; Rows sum **2,043** = Total. Delta from 2,042 is
M13a P+1 only, matching the new log row (Phase M13a, Kind P).

## Tally

C / I / M / N: **0 / 0 / 2 / 3** -- GREEN (the two Minors are text/records,
none affects behaviour or funds).
