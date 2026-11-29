C=0 I=0 M=0 N=1

Re-check r3 of the JF7 Minors re-check r2 fold: 121ff986..9d79d527 (RED a8b8250e, GREEN 26a8ec6e, docs 5499f776, report 9d79d527) and toolkit 48f09443. Reviewer: independent, adversarial, read-only. Built at 9d79d527 in `/scratch/code/shibboleth/review-target-jf7-r3`. RED was built from `git archive a8b8250e` in a separate directory under that target dir, now deleted. Probes were a throwaway test appended to `jf7_items.rs`, restored (worktree `git status` clean).

## Critical

None.

## Important

None.

## Minor

None. All four r2 Minors and all three Nits are folded as required (see Verified).

## Nit

**N-1. A bare listed word beside other `--seeds` values now gets no placeholder text.**
- File: `crates/mr-cli/src/seat.rs:312-314` (`lone || v.trim().contains('_')`).
- Probe on the built `mr`: `--seeds SEEDS "abandon abandon"`, `--seeds SEEDS ADDRESS` and `--seeds SEEDS,ADDRESS` give `seed 1: these words are not a valid BIP-39 phrase in any wordlist: 1 word, and a BIP-39 phrase has 12, 15, 18, 21 or 24`. Before the fold they named `SEEDS` as a placeholder.
- This is the cost of the M-3 ruling and is still a refusal, with nothing echoed. `mr` itself prints `--seeds SEEDS` only as the lone value (`address.rs:70`, `member.rs:97`, `export.rs:798`, `uprun.rs:627`), so no printed command hits this. It is noted only because E57 Choice 2 does not say that a placeholder beside other seeds gets the generic text. No action required.

## Verified

- **Suite:** `cargo nextest run --locked --workspace` at 9d79d527, run once: 3049 run, 3049 passed, 31 skipped. Matches the implementer's count.
- **RED (a8b8250e = 121ff986 plus tests only; 162 lines in `jf7_items.rs`):** `jf7_items`, 32 run, 27 passed, 5 failed. Each failed at its own assertion:
  - `r2_2_..._counts_a_repeated_seed` at `:1115` (`!contains("fills too")`); the output accuses plates 1 and 2.
  - `r2_2_..._counts_the_cards_xpub` at `:1136` (the same assertion).
  - `r2_3_capital_seed_words_...` at `:1158` (`!contains("placeholder")`); the output is "`--seeds` value 1: `ADDRESS` is a placeholder".
  - `r2_4_an_unquoted_seat_at_line_...` at `:1189` (`seat-key line`).
  - `r2_6_a_lone_fingerprint_...` at `:1218` (the "8 hex digits" text).
  - `r2_5` (N-1) and `r2_7` (N-3) pass at RED. They pin existing behaviour and the fold report says so. They would fail if that behaviour changed.
- **M-1:** `rg "or a sign"` in the specs and sources finds only the fold's own description. E57 now reads "a signed one is read as an integer, so `-5` and `+4294967296` say the range and `+5` is accepted". The `number` doc comment (`common.rs:373-376`) and the M-4 bullet agree.
- **M-2:** `seed_plate_notes` now has `given = agrees_with.is_some()`.
  - `agrees_with` is `None` only where a seed fills a seat with nothing agreeing (`seating.rs:3009`, `:3173`). Every `Some` is a plate, a record, the card's xpub (`:2455`, `:2464`, `:2538`) or a repeated seed (`:2147`).
  - The note therefore still fires whenever some seed-filled seat has no agreeing key.
  - Traced a seed-repeated shape with another seat's plate only: the first position fills with `None`, so the note stays.
  - `m11_verify_vec_extra_plate_rehearsal` (called `jf6_s50_1_extra_plate_rehearsal_passes_but` in `jf6_items`), `jf7_r7_14_a_plate_of_a_seed_filled_seat_is_named` and `m11_verify_vec_extra_plate_rehearsal` all PASS in the full run. The positive rows still fire.
  - The new rows P5d and P5f pass.
- **M-3:** probes on the built binary.
  - `--seeds SEEDS` and `--seeds ADDRESS` as a lone value give the placeholder text.
  - Any value holding a `_` (`THEIR_OWN_SEED` beside `ADDRESS`) still gets it.
  - `MR1_CARD` as a card argument is still named.
  - Capital seed words get the split-words text (the row asserts this).
  - Two-value `SEEDS …` refusals are the generic invalid-phrase text, not echoed (see N-1).
  - E57 Choice 2 is amended, and the FOLLOWUPS entry `mr-placeholder-text-echoes-a-seed-word` exists, with reproduction, owning phase, `open` and `v0.1-nice-to-have`.
- **M-4:** probes.
  - `seat`, `@1` after plate 0 and after both plates 0 and 1 give "start of a seat-key line … quote it whole".
  - `@1=seat`, `@2` gives the same.
  - A quoted whole line still gives the full seat-key text with the record offered.
  - `seat`, `@1x` and `seat`, `@` stay "seed words".
  - The test needs a bare value `seat` (or `@n=seat`) followed by a value that is `@` and digits only; no valid key is either. In `merged()` a quoted line stays one value, and `--keys-file` does not go through this loop. So `seat @1` text cannot refuse a valid input, and a lone `@<n>` is not a valid value.
- **N-1, N-2, N-3 (r2):**
  - The `PRINTED_PLACEHOLDERS` comment and the E57 R7-11 bullet now say `--sibling CARD` is refused by the card parser first.
  - Row `r2_5` pins "a card argument looks like seed words".
  - A lone 8-hex value says "8 hex digits, a fingerprint on its own (not echoed)".
  - A lone word adds "if it is a stray group of an mk1 plate, give the whole plate, in quotes".
  - Row `r2_7` asserts the heir's kit carries `--keys THEIR_KIT_MK1_PLATES "THEIR_DEVICE_RECORD"`.
- **TRACE:**
  - `grep -c '^fn jf7_r7_'` is 32 (25 + 7).
  - Every one of the 32 names appears exactly once as a table row (`| name |`).
  - By script: all phase rows sum to their Rows; the columns sum to 2373 / 99 / 774 / 125 / 521 / 226 / 213 / 415 / new 14, equal to the Total row. JF7 is 32 with P 32.
  - The fold's report and TRACE prose say "25 to 32, 2,366 to 2,373, P 767 to 774", which match.
- **Manual (toolkit 48f09443):**
  - The Printed placeholders row, the note-condition text ("nothing given that agrees with it (a plate, a record, the card's xpub or another seed)") and the unquoted-line text ("`seat key:` or `seat @<n>` at the start is named a seat-key line to quote whole") each match the probed behaviour above.
  - The added lines contain no new double-backtick span, and the existing quoted-text spans are unchanged.
  - Not independently re-run: `make lint`. The implementer reports exit 0, and the diff touches only prose.
- **Cleanup:** the worktree is clean. The RED source and target, the log files and the probe copy are deleted.
