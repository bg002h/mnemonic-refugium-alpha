C=0 I=1 M=2 N=3

Re-check of 73d87f3f..3958b9af (a4e761ad RED, 76df2b4c GREEN, 3958b9af test speed). Tree: detached 3958b9af. No code was edited. Probe files and extra build dirs were removed.

## Critical

None.

## Important

**I-1. E56 says the speedup is part of GREEN. It is a separate commit.**
- Where: design/SPEC_ERRATA_mr_v0_1.md:11274, "RED `a4e761a`, GREEN the commit after it (with the speedup below)".
- Evidence: `git show --stat 76df2b4c` touches only common.rs, sibling.rs, export.rs, seat.rs, jf6_items.rs and E56. The corpus cache and the jf4 split are in 3958b9af.
- Scenario: a reader uses `git diff a4e761a..<GREEN>` to see the fold's own change, and expects the speedup to be in it. It is not, and the "Test speed" section below is committed separately.
- Fix: say "GREEN `76df2b4`" and that the speedup is a third commit.

## Minor

**M-1. The other-network refusal now prints the same sentence twice.**
- Where: crates/mr-cli/src/seat.rs:538-545, the new `own` text.
- Cause: when the odd key sits at the first seat's own path, mr-codec's seating.rs:~3780 already adds "plate 3 at ... is this seat's path ..." as one of that seat's notes. The CLI rewrite prints the same sentence as its head, then appends all the notes, which include it again.
- Reproduced output, from the new test's fixture (`refusals(&card, &[&p0,&p1,&odd])`):
  `seat @0, letter A: no seed and no plate given; plate 3 at m/270028'/0'/32' is this seat's path on mainnet: rerun with `--network main` (plate 1 is a plate of an earlier set: ...; give this set's plate; plate 3 at m/270028'/0'/32' is this seat's path on mainnet: rerun with `--network main`) (seat @1 (letter B) is missing too; ...)`
- Why the test does not see it: jf6_s55_r2_b_m2 only checks that the head contains "is this seat's path" and "(plate 1 is a plate of an earlier set".
- Fix: drop from `notes` the entry that equals the rewrite's own sentence, and assert the sentence occurs once.

**M-2. `mr1-` now gets a wrong refusal text.**
- Where: common.rs:339 (`card_value_strings` strips hyphens) feeding the check at common.rs:243.
- Probe, `export --card 'mr1-'` and `create --sibling 'mr1-'`:
  - 73d87f3f: "the string has 0 symbols after mr1; it needs at least the 13-symbol checksum".
  - 3958b9af: "string 0 is `mr1` alone: a space after mr1 splits the string; give the string without that space, or quote it whole".
- Cause: the user typed no space, so the new text is wrong, and the old text was better. The positional `mr1-` still gets the old text, so flag values and positional cards now differ.
- Fix: run the `mr1`-alone test on the unstripped string, or word the text for the hyphen.

## Nit

**N-1. Stale timing claim.**
- Where: crates/mr-cli/tests/jf_items.rs:463, "(each about 14 s)".
- Measured on this box, `jf4_export_exhaustive_calls_1000` PASS 0.41 s and `jf4_export_exhaustive_history_imports_1000` PASS 6.68 s (one nextest run).
- The comment and the E56 "26 to 29 s" figure were not measured here. They may come from a loaded run.

**N-2. The notes change the lead wording only in the library path.**
- Library: seat_missing_text prints "no seed and no plate **of this set** given" when notes exist.
- CLI rewrite: seat.rs:~544 always prints "no seed and no plate given", then a note saying plate 1 belongs to an earlier set.
- The two texts differ for the same case.

**N-3. A valid card typed in groups can be mis-split.**
- Where: `card_strings`, now also used by `--card` and `--sibling` through `card_value_strings`.
- Cause: it splits at any whitespace token whose first 3 characters are `mr1`. A group of the data part that happens to start `mr1` (about 1 in 32,768 per group) splits the string, so the refusal is wrong.
- The positional card already behaves this way. It is newly reachable through flag values, because grouped flag values were refused before.
- Not demonstrated, since there is no fixture with "mr1" in its data; this is from reading the code.

## Verified

1. `card_value_strings`, differential against a binary built from 73d87f3f, in a separate target dir (about 70 cases, `export --card` and `create --sibling`):
   - **Cases that gave identical output at both commits:** plain, hyphen groups, upper case, leading and trailing whitespace, a non-breaking-space tail, mixed case, "mr1 mr1", `card-card`, `card card`, md1 `--sibling` (single and chunked, upper, leading space, newline-separated, hyphen-joined), empty and blank values (clap refuses them, exit 2, both builds), garbage (exit 2 at both), "mr 1...", md1 alone.
   - **Cases newly accepted that were refused before:** space groups, hyphen and space mixed, upper-case space groups, tab-separated and newline-separated groups, and "mr1 <rest>" (a space after `mr1`). All give output byte-identical to the plain run (same outhash), including the printed spend command.
   - **Chunked `--card`:** 2-string 3-of-5 card. Plain, hyphen groups, space groups, reversed order and upper case all read, with the same output hash as the plain value. One chunk alone and the hyphen-joined pair (`s1-s2`) are refused, as before.
   - **`junk_tail` (`card junk`):** was "groups split by the shell". Now the checksum refusal with the string's character count (74). That is more useful.
   - **"mr1 alone" check:** still fires for "mr1" and "mr1 mr1". Its text got worse for "mr1-" (M-2).
   - **Accepting "mr1 <rest>" in a flag value:** this matches how a quoted positional card is read, and the card still has to verify. It is not a wrong result.
   - **Stripping cannot join two strings wrongly:** the split at `mr1` starts happens before the strip. `A-B` joined by a hyphen is one string and fails the alphabet check, as before.
   - **Spend line:** `spend_command` uses `canonical_card_strings` (stripped and lower-cased, joined by single spaces). The line is identical to a plain run's, so its sh, bash, zsh and fish behaviour is unchanged. I did not re-run the shells.
2. N-2: the "card <n>: " prefix is added only when `more` is non-empty. Probe at both commits:
   - Single card: text identical to 73d87f3f.
   - With `--card`, the TLV-keyed card as the positional one: "card 1: ...".
   - With `--card`, the TLV-keyed card as the flag value: "card 2: ...".
3. r2-B M-2: notes follow the remedy, before the "missing too" tail. The lead is kept. They are not duplicated against the lead. They do duplicate the seat's own other-network note (M-1).
4. Test speed:
   - **Cache is sound.** `generated()` returns `&'static` data with no interior mutability, and `corpus::generate` has no env, time or RNG input. Direct `corpus::generate()` callers in other test files are untouched. m3_render.rs:759's regeneration-determinism check calls `generate()` directly, so it is not weakened. `corpus_vector` re-parses the JSON per call.
   - **Old vs new jf4:**
     - The old test's assertions are all present. Each is in exactly one half.
     - The only change to an old assertion is `n > 1000` becoming `n == EXHAUSTIVE_DESCS` (1476, tighter).
     - The history half uses the pinned constant where the old test reused `n` from the first run.
   - **41*36 is asserted against the real "this run:" count in the first half.** The second half independently requires the import sum to equal the constant, so it cannot pass on a wrong count.
   - **Mutation probe**, in a copy:
     - `call_batches(&all, CORE_RANGE[1])` (the import window one smaller): history half FAIL, scan half PASS.
     - `QUICK_WINDOW - 1` (the scan window): scan half FAIL, history half PASS.
5. RED-ness: at a4e761ad all 4 jf6_s55_r2 rows fail, each for its stated reason: the "split by the shell" refusal (export and sibling), no "card 1: " prefix, and the first seat's notes missing from the refusal. The `--sibling` fixture's round bump at GREEN is disclosed in E56 ("Review r2 fold" paragraph). TRACE only says "each failed for its own reason" and does not mention the fixture change.
6. TRACE, by script:
   - Every phase row's D+P+W+O+F+V+A equals its Rows.
   - The columns sum to Total 2,339 / 99 / 740 / 125 / 521 / 226 / 213 / 415 and match the Total row.
   - Each of the 5 new names appears once as a `fn` and once as a TRACE row Test cell. `jf4_export_exhaustive_history_imports_1000` also appears in two prose notes.
7. Manual (companion 7c9976ff) and E56:
   - The texts match the binary: "seat @0, letter A: ..." as printed, `--card` named by place, hyphens and spaces in groups.
   - No double-backtick span in the added lines ends in a backtick: 27 spans checked.
   - No `$(`, heredoc or `<placeholder>` in printed command text.
   - Not checked: I did not read every sentence of the 45-mr.md Network row beyond the changed spans.
8. m13a bans: no hit in the added src lines (`/proc/`, BorrowedFd, OwnedFd, borrow_raw, fd::, ::dup, print!, dbg!, Command::new, libc, include!, extern "C", STD*_HANDLE, WriteFile, WriteConsole).
9. Windows: the new tests add no output split on "\n". The only splits are `split_once("(seat @1 (letter B) is missing too")` on single-line text and the existing helpers, so no `.replace("\r\n", "\n")` is needed.
