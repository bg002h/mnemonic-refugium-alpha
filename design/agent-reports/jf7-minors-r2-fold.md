# JF7 Minors, re-check r2 fold

Input: `agent-reports/recheck-mr-JF7-minors-r2.md` (C=0 I=0 M=4 N=3), persisted in `121ff986`. Branch jf7. Nothing pushed.

## Shas

| Repo | Commit | sha |
|---|---|---|
| mnemonic-refugium | RED rows | `a8b8250e` |
| mnemonic-refugium | GREEN (gate output in the message) | `26a8ec6e` |
| mnemonic-refugium | E57 subsection, TRACE rows and counts, FOLLOWUPS entry | `5499f776` |
| mnemonic-refugium | this report | the commit that adds this file (the head of jf7) |
| mnemonic-toolkit (`tk-worktrees/o0042a`) | manual `45-mr.md` | `48f09443` |

## Gate

`mr-gate` at GREEN, first run: fmt 0; nextest 0 (3049 run, 3049 passed, 31 skipped); doctest 0; clippy 0; rustdoc 0; vendor 0. No test needed a re-pin. Vectors: `mr vectors --out` plus `diff -r` against `crates/mr-codec/tests/vectors`: identical (437 files). Code-ban grep over the src diff: no hit. Manual `make lint`: exit 0. TRACE by script: 22 phase rows each sum to their Rows; columns sum to the Total (2373, 99, 774, 125, 521, 226, 213, 415); all 32 `fn jf7_r7_` names appear once as a row.

## RED evidence (`a8b8250e`, 7 new rows: 5 FAIL, 2 PASS)

| Row | Result at RED |
|---|---|
| `jf7_r7_r2_2_…_counts_a_repeated_seed` (M-2, P5d) | FAIL: "plate 1 is seat @0's, which seed 1 fills too" and the same for plate 2 |
| `jf7_r7_r2_2_…_counts_the_cards_xpub` (M-2, P5f) | FAIL: "plate 1 is seat @1's, which seed 2 fills too" |
| `jf7_r7_r2_3_…` (M-3) | FAIL at the capitals assertion: "`ADDRESS` is a placeholder …" (the lower-case split-words assertion before it passed) |
| `jf7_r7_r2_4_…` (M-4) | FAIL: "looks like seed words (1 word, not echoed)" instead of "seat-key line" |
| `jf7_r7_r2_6_…` (N-2) | FAIL at `deadbeef`: "looks like seed words … seeds go in `--seeds`" (the `qpzr` and `59ead534` assertions are behind it and show no separate RED) |
| `jf7_r7_r2_5_…` (N-1) | PASS: pins the existing `--sibling CARD` text |
| `jf7_r7_r2_7_…` (N-3) | PASS: the heir's kit already carries the line; the claim was unpinned |

## Findings to changes

- **M-1**: dropped "or a sign" and "or signed" in E57 (R7-11 bullet, r1 M-4 bullet) and the `number` doc comment (`common.rs`); they now say a signed number is read as an integer (range text) and only whitespace keeps "invalid digit". No row (the r1 row `jf7_r7_r1_22_…` and `m13a_fold_r7_not_echoed_signed_padded` already pin the code).
- **M-2**: `seating::seed_plate_notes`: `given` is `agrees_with.is_some()`. Two rows (P5d, P5f). The positive row `m11_verify_vec_extra_plate_rehearsal` and `jf7_r7_14_…` pass unchanged.
- **M-3**: `seat.rs` seed guard: a placeholder is named when it holds a `_`, or when it is the lone input (`inputs.len() == 1`); a bare listed word among several inputs is not. I took "lone only" over dropping the bare-word test, so `--seeds ADDRESS` alone is still named and a `_` word stays named anywhere (no seed word holds a `_`). The row asserts capitals unquoted get the same split-words text as lower case, and that lone `ADDRESS` and `THEIR_OWN_SEED ADDRESS` are still named. E57 Choice 2 amended; manual placeholder row amended. FOLLOWUPS `mr-placeholder-text-echoes-a-seed-word` filed with the reproduction.
- **M-4**: `keys::read_with`: `seat` followed by `key:` or by `@<digits>` is the start of a seat-key line (same text). Row `jf7_r7_r2_4_…`.
- **N-1**: `guard.rs` comment and the E57 R7-11 bullet say `--sibling CARD` is refused first by the card parser. Row `jf7_r7_r2_5_…` pins that text.
- **N-2**: `plates::read_key_text`: a lone value of 8 hex digits says "this value is 8 hex digits, a fingerprint on its own (not echoed): … with the fingerprint inside the brackets"; a lone word's seed-words text gains "; if it is a stray group of an mk1 plate, give the whole plate, in quotes". Row `jf7_r7_r2_6_…`.
- **N-3**: row `jf7_r7_r2_7_…` asserts the heir's kit (`owner-heir`, `--no-fingerprints`) carries the check line.

## Judgment calls

1. **M-3 lone test.** "Lone" is one input after comma-splitting and one argv value (`inputs.len() == 1`), which covers `--seeds ADDRESS` and `--seeds "ADDRESS"`.
2. **N-2 codex32 group.** A stray group such as `qpzr` cannot be told from a word (`dave` is also in the codex32 alphabet), so the lone-word text carries both readings rather than adding a second text for groups. The one new text is the fingerprint one. `59ead534` (digits) previously reached "neither an mk1 plate nor a record"; it now gets the fingerprint text too.
3. **M-2 on E57's R7-14 bullet and r1 M-1 report text.** The R7-14 bullet in E57 was updated to the new predicate; the persisted r1 fold report is not edited (it is a record of that round).
4. **FOLLOWUPS residual echo.** The follow-up's list of other echo sites (`keys.rs:87`, `common.rs`, `current.rs`) is by reading the source; I could not reach them with a quick CLI run (the card is parsed first) and did not add rows for them.
5. **Manual.** Three sentences changed in `45-mr.md` (placeholder row, extra-plate note condition, seat-key line unquoted start). The N-2 texts are not in the manual (it never described those forms), as with r1 N-2.

## Not done

- No snapshot re-pinned: none changed.
- The persisted-report commits and the FOLLOWUPS R6-9 line were not touched.
