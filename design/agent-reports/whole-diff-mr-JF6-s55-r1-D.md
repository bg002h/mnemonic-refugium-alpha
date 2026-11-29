C=0 I=0 M=3 N=2

Scope: I narrowed to the coordinator's assignment: build and run, RED-ness, vectors, TRACE/errata/FOLLOWUPS, m9_guard, the bans and Windows/cfg rules, clippy. The three Minors are about round_lead. I found them before the scope changed, so they overlap reviewer C.

**Process warning: shared `target/` was briefly stale. I caused it and fixed it.**
- To check RED-ness I ran the RED commit 016c685 from a temporary worktree (`/home/claude/rev-red-wt`, now removed) with `CARGO_TARGET_DIR` set to the main tree's `target/`.
- That build overwrote the main tree's mr-cli and mr-codec build outputs. Cargo then still treated them as up to date, because their timestamps were newer than HEAD's source files.
- From about **03:35:21 to 03:40 UTC**, any `cargo run`, `cargo test` or `target/debug/mr` in `/home/claude/mnemonic-refugium` ran **RED code** (the old texts) without rebuilding. My first `mr vectors` run in that window showed the old truncated-purpose text.
- I ran `cargo clean -p mr-cli -p mr-codec` and rebuilt. Every result below comes after that clean, except the first HEAD jf6 runs, which finished before the window.
- **If another reviewer (A/B/C) ran tests or `mr` in that window, those results may be stale and should be re-run.**

## Critical
None.

## Important
None.

## Minor

**M-1. The round lead can go stale after `--for-spend` bindings.**
- Where: `crates/mr-codec/src/seating.rs` ~L3977 (`self.out.round_lead = lead`) and L1275 (`lead: self.round_lead.as_str().into()`). Bindings are applied afterwards at `crates/mr-cli/src/seat.rs:521`.
- How it happens: for verbs that are not hands-out (`ForSpend`), the lead is computed once from the seating's missing set and stored. `apply_bindings` can then fill a seat. `Seating::filled_descriptor` recomputes `missing` from the current seats, and filters notes per seat with `notes_of`, but prints the stored lead unchanged.
- Scenario: `mr member --for-spend` on a round-1 card.
  - Seats @0 and @1 are missing, each with a round-0 plate. @0 also has a record at its own path, which in for-spend only confirms.
  - The user binds `@0=<that record>`, so @0 is filled. @1 is refused alone.
  - The refusal still reads "plate 1 and plate 2 are round 0's, and this card's seats @0 and @1 are at round 1 …". It names a seat that is no longer missing, where the spec wants no lead for a single seat.
- Fix: either clear or recompute `round_lead` in `apply_bindings` when it fills a seat, or compute the lead in `filled_descriptor` from that call's own missing set. The second option needs per-note `(seat, key, rounds)` kept in `Seating` rather than the finished string.

**M-2. The other-coin rewrite drops the lead.**
- Where: `crates/mr-cli/src/seat.rs:482-505`.
- How it happens: when a missing seat has a key at its path under the other coin type, the CLI replaces the SeatMissing error with its own text, "seat @{seat}, letter {letter}: no seed and no plate given; …". The library's `lead` is lost, along with its notes and "missing too" list (the notes loss predates this build).
- Scenario: seat @0 has both a round-0 plate and an other-coin key at its own path; seat @1 has a round-0 plate. The lead conditions hold, but the printed refusal has no lead.
- This is rare, since it needs a mixed-network input. Fix: prefix the `lead` from the `SeatMissing` destructure onto the rewritten text, or document the exception.

**M-3. Coverage gap in the item 4 rows.**
- What is untested:
  - Every lead row runs `member` and `address` only (`jf6_items.rs`, the `refusals` helper), so the `kind` branches "records" and "keys" have no row. Those apply in `verify`, where `records_are_keys()` is true.
  - The stored-lead path through `Seating::filled_descriptor` (the not-hands-out verbs) has no row either.
- Why it matters: the spec's kind rule ("records" when every key is a record, else "keys") is new behaviour with no test. The stored-lead path is exactly where M-1 lives.
- Fix: add one `verify` row with two round-0 records (expect "records") and one with a mix (expect "keys"). Add one `member --for-spend` row for the stored lead.

## Nit

**N-1. `export` never builds a lead (worth confirming with reviewer C).**
- Where: `crates/mr-cli/src/export.rs:1267` and `:2723`.
- `export` fills seats through `Enumerated::filled_descriptor`, which builds a `Seating` with `round_lead: String::new()`. If `export` can refuse with SeatMissing, it never carries a lead.
- If that is intended, because `export` warns rather than refuses here, say so in E56's build reading.

**N-2. The errata's "No row tests a seat with both kinds of note" is accurate but understated.**
- `jf6_s55_4_another_kind_of_note_or_none_gets_no_lead` covers a seat with *only* another kind of note.
- The open spec-thread reading is correctly filed as a spec-thread item.

## Verified
- **Tests at HEAD (54b05b7; the code equals 73aa7ba8, the later merge touches only design docs):**
  - `cargo test --locked -p mr-cli --test jf6_items`: 159 passed, including all 14 `jf6_s55_` CLI rows and `jf6_r6_9_malformed_hot_family_values_exit_one` with `--bundle-account C:85:0` (exit 1, per its assertion).
  - `-p mr-codec --test jf6_items`: 16 passed, including the 3 `jf6_s55_` library rows.
  - Re-run after the clean: mr-cli m13a_create_guard 33, m13a_fold_r5 22 (the 11 re-pinned snapshots), pe_items 1, pr37_build_readings 8; mr-codec jf2_items 26, m10a_seating 86, m9_guard 87, pr35_purpose_number 12. All ok.
- **Gates:** `cargo clippy --locked --all-targets -- -D warnings` clean; `cargo fmt --check` clean; `cargo test --locked --doc` ok.
- **RED-ness:** run on 016c685, with source checked as RED, so the stale target above does not affect it.
  - 12 of 14 CLI rows fail. Each failure quotes the old text or shows the missing lead (e.g. "decode: mr: the card header ends inside its purpose number field"; repair's refusal without the length; refusals without a lead).
  - The two guards pass by design: `jf6_s55_4_one_seat_of_round_zero_gets_no_lead` and `jf6_s55_4_another_kind_of_note_or_none_gets_no_lead`.
  - The 3 library rows use `card_length_words` and `SeatMissing { lead }`, which did not exist at RED, so they cannot compile there.
  - This matches the TRACE and E56 claims.
- **Names:** the 17 `jf6_s55_` TRACE row names exactly equal the 17 test function names (sorted diff empty).
- **TRACE counts:** every phase row's columns sum to its Rows, and the columns sum to the Total: 2,312 (D 99, P 713, W 125, O 521, F 226, V 213, A 415). JF6 152 = 148 + 4. The deltas of +17 rows and +17 P are consistent.
- **Errata and FOLLOWUPS:** E56 "Spec PR 55 build" and the FOLLOWUPS entry cite the right commits (016c685, 6d20290). They state 14 CLI + 3 library rows and the re-pinned set, consistent with the diff.
- **Vectors:** `mr vectors --out /home/claude/rev_vectors` from a clean HEAD build, then `diff -r` against `crates/mr-codec/tests/vectors`: identical (437 files). `m6_pay_vec_purpose_truncated_refused` carries the "…field; " + PRE_RELEASE_REMINT text on both networks.
- **m9_guard:** `every_error` has no new variant to add. SeatMissing appears twice, once with a non-empty `lead` and once with a `hot`.
- **Bans and Windows rules:** the added lines contain no `/proc/`, BorrowedFd/OwnedFd/borrow_raw/`fd::`/`::dup`, `print!`/`dbg!`, `Command::new`, libc, `include!`, `extern "C"`, or STD*_HANDLE/FILENO/WriteFile/WriteConsole. No new cfg(unix) helpers. Every new `.lines()` in the tests follows `.replace("\r\n", "\n")`.
- **Printed texts:** the new text contains no commands, placeholders, `$(`, heredocs or mainnet.
- **Manual (light check; reviewer B owns it):** toolkit f692e18f's added lines have no double-backtick span that starts or ends with a backtick. The card length, round lead, truncated-purpose and checksum-pointer texts appear in it.
- I made no edits to either repo. The RED worktree was created and removed with `git worktree add`/`remove` + `prune`; `git worktree list` shows only the main tree. `design/agent-reports/whole-diff-mr-JF6-s55-r1-A.md` is untracked and not mine; presumably reviewer A's.
