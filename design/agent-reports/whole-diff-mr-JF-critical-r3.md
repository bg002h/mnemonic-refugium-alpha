**Journeys Critical fix review r3 (Sonnet, Minor/Nit re-check): GREEN (0C, 0I, 0M, 1N)**

(Persisted verbatim by the build thread. N1 is folded in the same commit as this report.)

Scope: refugium `ceeb45b` + `93f069e` (the merge `b5eb486` only brought in 872c2af); toolkit `ee16bd7..a63a077`. I edited, committed and pushed nothing. `git pull` said "Already up to date" (HEAD 93f069e, toolkit a63a077). Logs are in `/home/claude/scratch-crit-r3/`.

## Status of each r2 finding

| r2 | Status |
|---|---|
| m1 | Resolved. `SeedFillsNoSeat` gained `sibling: bool`. `Seater::extra_seeds` sets `sibling: true`, which gives the longer text in verify/member/address. `create_letters` sets `false`, so create and upgrade keep "a wrong seed or a wrong passphrase? drop it or fix it". `SeedNotHotParent` has the new text. The `export` and `--for-spend` warnings are rebuilt without "drop it or fix it", with no sibling clause. The new texts name only position, letter, fp, `<len>/<i>`; I found no secret. The manual and E50 carry the same texts. `jf_verify_sibling_same_letter_seed_text` passes. |
| m2 | Resolved. E50 says r1 recommended B, the build thread recommended A on the decision card, and the owner chose A on 2026-10-01 10:28. "Owner ruling" gives A's residual (probe Na: `verify --seeds A,<wrong seed of letter D>,C --keys <plates>` exits 0 and prints "verify: passed"; `member` hands out the descriptor and `address` prints an address; only the warning marks it) and the odds. The odds are 13/16 on a 3-letter card, and about 0.4% (1/12 × 13/16 × 1/16) for a mis-engraved 12-word first word. A single-seed run stays closed by `NoSeedChecked`. |
| m3 | Resolved. All three manual sentences now match the code: (1) a run given only seeds the bundle list names, beside the plates, is not refused, and the refusal needs at least one seed that is not bundle-named; (2) "other than the hot entry's parent letter"; (3) `export` prints no bundle-named line, while verify/member/address/--for-spend do. |
| n1 | Resolved. `unnamed_seeds_early` runs before `hotrun::history` and `hotrun::plan`, so before any stdin question. `jf_create_unnamed_seed_refused_before_questions` passes with both empty stdin and "Alice's phone\n". I checked by reading that it cannot refuse anything the later check accepts. The later check accepts a seed when its letter is in `create_letters`' letters or named by the bundle/roles, or when it fills a seat key. The early check skips a seed when: (a) its fingerprint is any known seat's (a cold key's, or an md1 fingerprint under `upgrade`); (b) it is a conventional BIP-85 child of another given seed; (c) its letter is in the cold letters (derived from seeds, word1, `--seat-map`), the map letters, the hot parent letter, or named by bundle/roles; or (d) it derives a given key (cold or hot) at its path. That covers every route by which `create_letters` assigns a letter: key derivation, fingerprint match, word1, `--seat-map`, and the hot seat taking the parent letter. The hot child itself and any `child_of` seed are skipped in both checks. The early skip set is a superset of the later accept set, so it is never stricter. The later check is kept, so nothing is weakened. The only behavioural change is the order of refusals: a run with an unnamed seed and some other refusal now gets the unnamed-seed text first. It still exits 1, and the suite found no test that relied on the old order. |
| n2 | Resolved. Reading 1 now says "record <k>" and "a wrong record" for a device record. FOLLOWUPS now reads `resolved ceeb45b`, with the owner ruling and the r2 fold recorded. |
| n3 | Resolved. A keyed seat swapped with a plated seat, given only the other letter's seed, now gets `FingerprintOverLetter` at the other seat. The path is guarded by `self.fps && self.hands_out()`, so only the refusing verbs reach it. It swaps one error for another and cannot turn a refusal into a pass. `jf_seat_a0_keyed_swap_other_seed_names_map` passes for all three hand-out verbs. |
| n4 | Resolved. The (a0) comment and E50 reading 3 both say it is refused outside the recovery verbs, and that no CLI path reaches create/upgrade/decode. |

## New findings
- **N1 (Nit).** Where: `design/SPEC_ERRATA_mr_v0_1.md` ~L3933, in the "Option B" paragraph. What: "so the owner's choice is a small change" still reads as if the choice were open, though the owner has ruled. Fix: reword to "so reversing the ruling is a small change". No behavioural impact.

I found no new wrong seed that passes and no secret in any text. The fold changes error variants and texts and adds one stricter-but-subset early refusal. It adds no new accept path.

## TRACE recount
I parsed 8-column rows, handled escaped `\|`, and excluded RETIRED rows.
- **Parse with all rows:** Total 1,654 (P 404, W 73, O 327, D 95, F 196, V 192, A 367). JF is 41 rows, and no JF name is duplicated.
- **Without the other thread's 9 E51 rows:** Total 1,645 (P 397, W 72, O 326) and JF 32. This matches the table total and the implementer's figure.
- **The note is accurate.** The 9 `jf3_`/`jf4_`/`jf5_` rows are P 7, W 1, O 1, giving 1,654 and JF 41.
- The 32 JF rows are the non-`jf[0-9]` names, and each is defined once in `jf_wrong_seed.rs` or `jf_seating.rs`.

## Runs
- **Full suite** (`CARGO_INCREMENTAL=0 cargo test --locked --workspace --no-fail-fast`, captured once to `suite.log`): **1,712 passed, 9 failed, 29 ignored** over 102 result lines. All 9 failures are the other thread's RED-only `jf_items`, and they are out of scope and not counted against this fold:
  - `mr-cli --test jf_items`, 8 failed: `jf3_export_missing_seat_named`, `jf3_export_unscanned_card_warns`, `jf3_export_wrong_network_plates_exit_1`, `jf3_export_zero_descriptors_exit_1`, `jf4_export_scan_call_arg_capped`, `jf4_export_exhaustive_call_arg_capped`, `jf5_export_cheap_wallet_wrong_child_omitted`, `jf5_export_cheap_wallet_fingerprint_mismatch_omitted`.
  - `mr-codec --test jf_items`, 1 failed: `jf4_call_batches_byte_cap`.
  - Everything else is green.
- **This thread's 32 JF rows by name:** `jf_wrong_seed` 19 of 19 passed and `jf_seating` 13 of 13 passed, which is 32 of 32. I ran each test binary whole.
- **`cargo fmt --check`:** clean (exit 0).
- **Clippy** (`--all-targets -D warnings`, rerun with `--keep-going`): the only errors are in the other thread's `crates/mr-codec/tests/jf_items.rs` (L11, L23, L31: `absurd_extreme_comparisons`, plus an `assert!(false)` lint). I found no clippy errors in this fold's code.

Files: `/home/claude/refugium-build/crates/mr-cli/src/create.rs`, `/home/claude/refugium-build/crates/mr-codec/src/seating.rs`, `/home/claude/refugium-build/crates/mr-codec/src/error.rs`, `/home/claude/refugium-build/design/SPEC_ERRATA_mr_v0_1.md`, `/home/claude/refugium-build/design/FOLLOWUPS.md`, `/home/claude/refugium-build/design/TRACE_mr_v0_1.md`, `/home/claude/mnemonic-toolkit/docs/manual/src/40-cli-reference/45-mr.md`.
