C=0 I=0 M=2 N=2

No Critical or Important findings. The refactor is safe to merge.

## Critical
None.

## Important
None.

## Minor

**M-1. The singular "is" and the once-named key go beyond the spec text, and the spec-thread list does not carry them.**
- Where: `crates/mr-codec/src/seating.rs`, in `round_lead_text`, the `if labels.len() == 1 { "is" } else { "are" }` branch and the dedup on `k.key`.
- What the spec says: `SPEC_refugium_mr1.md` L8356 ff and L6024 pin the plural only, "<keys> are round <x>'s". It says nothing about a key with notes at two seats. Its dedup rule covers only "a seat with two such keys counted once, both keys named".
- What the errata say: E56 "Review r1 fold" calls this "a build reading of the spec's '<keys> are'". But its **Spec-thread item** line lists only the §3 *Card length* separators.
- Fix: add a second spec-thread item. The spec should say that a key with notes at two seats is named once, and that one key reads "<key> is round <x>'s". This will matter for shared-origin-path (upgraded md1) cards.
- I agree with the build's behaviour: "plate 1 and plate 1 are" was clearly wrong.

**M-2. The other-network rewrite keeps the lead and the other seats' notes, but drops the first seat's own note.**
- Where: `crates/mr-cli/src/seat.rs:482-519`.
- What happens: the rewrite is now `{lead}seat @S…{remedy}{missing_too_text(also, also_notes)}`. It still discards `notes`, the first seat's own earlier-round note(s).
- Why it matters: the lead is printed only when *every* missing seat has a round note. So whenever a lead appears here, seat @S's note ("plate 1 is a plate of an earlier set …") is dropped, while @1's note in the tail is kept. Row `jf6_s55_r1_d_m2_other_network_refusal_keeps_the_lead` shows the result: the lead names plate 1, and no clause explains plate 1 for @0.
- This is not a regression (the note was dropped before the fold too), and the spec says "the notes are kept as they are".
- Fix: insert the seat's own notes after the remedy, for example `" ({notes joined by '; '})"` as `seat_missing_text` does. Or record the omission in E56 and the manual.

## Nit

**N-1. The lead and the remedy pull in different directions in the mixed-network case.**
- Example (the D M-2 row): the lead says "give this set's plates of those seats", while the sentence says rerun with `--network main`. On main, plate 3 fills @0, @1 is missing alone, and that run would have no lead.
- This is acceptable (D M-2 asked to keep the lead) and rare. One clause in E56 would cover it.

**N-2. The manual and the binary disagree on the seat prefix (pre-existing, outside the fold's lines).**
- The manual's Network row (`45-mr.md:32`) quotes the other-network refusal as `seat 0, letter A: no seed and no plate given; plate 1 at …`.
- The binary prints `seat @0, letter A: …` (`seat.rs:515`).
- Fix: correct the manual at the next manual touch.

## Verified
- **Byte-for-byte where no lead applies:**
  - `round_lead_text`'s format string matches the old one except for the inserted verb.
  - The kind logic now uses a `plate: bool` in place of a set of `kind()` strings. These are equivalent, because `KeyInput::kind()` returns only "plate" or "record" (`plates.rs:124`).
  - `missing_too_text` is a verbatim lift of the old tail, and `seat_missing_text` calls it in the same spot.
- **Targeted suites at head, captured once:**
  - Scope: mr-codec lib plus jf2_items, jf6_items, m10a_seating, m9_guard, pr37_seatkey; mr-cli jf2_items, jf6_items, all 15 m13a_* binaries, pr37_build_readings.
  - Result: 24 test binaries, 794 tests, 0 failed.
  - Every jf6_s55 TRACE name in the fold's TRACE diff ran and passed.
  - nextest is **not installed** on this box, so I used `cargo test --locked`. My first full-workspace run hit ENOSPC on the shared disk; this is an environment problem, not a test failure. I removed the r2b worktree and re-ran the scoped suites cleanly. The disk now has about 1.3 GB free, which the next reviewer should know.
- **Lead conditions match the spec:**
  - It needs 2 or more missing seats other than the hot seat.
  - Every seat needs at least one `RoundNote`. Notes with `r = None` are filtered out in `Seater::round_notes`.
  - There must be exactly one (key round, seat round) pair; a key at two seats with different seat rounds (`--round`) gives no lead.
  - Kinds: always plates when `!records_are_keys`, else plates, records or keys.
  - Order: keys follow the notes' order (by seat), seats follow seat order.
- **The missing set in `filled_descriptor` against the lead's set:**
  - It uses `seats[j].is_none()`, which includes candidate and undecided seats; the seating-time `missing()` excludes them.
  - Such seats have no `RoundNote`, so the lead is suppressed rather than wrong. This is conservative and spec-correct, since "every one" must have a note.
  - The hot seat is filtered out through `self.hot`.
  - Seats filled after seating (`apply_bindings`, or by hand) drop out of the lead.
  - `Enumerated::filled_descriptor` builds a Seating with empty `round_notes`, so it never has a lead (as before).
  - Both `export` callers (`export.rs:1260`, `:2719`) check `choice.seats.missing()`, the same `is_none` test, before calling `filled_descriptor`. So the E56 D N-1 build reading holds.
- **Other-network rewrite:** the whole message is replaced (lead, sentence, tail), so nothing is printed twice. The tail lists only the other seats.
- **E47:** the lead carries only key labels, round numbers and `@i`. The tail carries the existing note strings. No xpubs, seat-check values or secrets.
- **Lint and size:** `cargo clippy --locked -p mr-codec -p mr-cli --all-targets -- -D warnings` is clean, including `result_large_err` (the fold did not change the `SeatMissing` field types). `cargo fmt --check` is clean. The new CLI code (seat.rs, export.rs, common.rs) contains none of the m13a single-writer banned patterns, and `m13a_fold_r4_single_writer_source_scan` passes.
- **RED-ness (54b05b7 code with the fc9647d test files, own target under /home/claude):**
  - These failed at the base, as they should:
    - `jf6_s55_r1_lib_shared_path_lead_names_a_key_once` (got "plate 1 and plate 1 are …").
    - `jf6_s55_r1_lib_filled_descriptor_drops_a_lead_of_other_seats` and `jf6_s55_r1_lib_binding_after_seating_drops_a_stale_lead` (both got the stale "@0 and @1" lead in place of "").
    - `jf6_s55_r1_d_m2_other_network_refusal_keeps_the_lead` (no lead or tail).
    - `jf6_s55_r1_b_m2_export_card_refusal_names_the_card`.
    - The three `jf6_s55_i1_*` separator-count rows.
  - These passed at the base by design (C M-2, N-2 and A coverage rows): `verify_records_only_ask_for_records`, `verify_plate_and_record_ask_for_keys`, `for_spend_two_round_zero_plates_lead`, `mixed_seat_counts_its_round_key_only`, `upgrade_manual_example_length`, `lib_card_length_words_literals`.
  - The worktree and its target are removed.
- **Manual (toolkit 44693c6):**
  - The lead paragraph addition matches the binary and lib strings: named once; "plate 1 is round 1's, …"; counted after `@i=` bindings; kept along with the other missing seats in the other-network refusal.
  - The `--card` naming and the separator-free count also match.

The checkout is unchanged (HEAD fc9647d, no edits; the untracked agent-reports were there before me). The scratchpad probe dir is removed.
