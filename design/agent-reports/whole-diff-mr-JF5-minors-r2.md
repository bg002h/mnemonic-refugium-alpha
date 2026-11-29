C=0 I=0 M=2 N=3

# Whole-diff review r2: E55 Minors batch Q3 and review r1 fold (phase JF5)

Reviewer: independent adversarial review (Claude Sonnet 5.5), 2026-10-05. Worktree `/home/claude/review-r2` at f05f59f, not edited.
Scope: `8b62361..f05f59f`:
- `04bb361` (R5-1 row asserts).
- `40c9948` RED + `2a5c1a2` GREEN (Q3).
- `36f9a1c` RED + `f6bf5c9` GREEN (fold of `whole-diff-mr-JF5-minors-r1.md`).
- `f05f59f` docs.
- Toolkit manual `45-mr.md`, `39cb981..origin/claude/project-thread-o0042a`.

Verdict: no Critical or Important findings. Every finding in the three source reports is fixed on the routes it names. The hand-edited vectors regenerate byte-identically. Two Minors and three Nits follow.

## Findings

### Minor

**M1. The new `PRE_RELEASE_REMINT` text overclaims for `mr upgrade`: "so its funds stay".**
- Location: `crates/mr-codec/src/error.rs:3306`. Also the three `m6_pay_vec_purpose_*_refused` vectors, the manual `45-mr.md` L32 and the errata M3 (a) entry.
- Text: "`mr upgrade` of its (0, 0) md1 keeps that wallet's own paths and keys, so its funds stay".
- Problem: this holds only for coins at the (0, 0) md1's own addresses. A pre-release card's other members (later epochs and slots, a heir's `older` path) are different scripts. An `upgrade` card has the old (0, 0) md1 as its member (0, 0) only, so coins sitting at the old card's other members are not recoverable from the new card.
- Support in the spec: the errata cites spec L3654 for it, but that line is only a vector ("`upgrade` of an md1 at `m/84'/0'/0'` keeping its path"), not a statement about re-minting a pre-release card. The spec's own sentence for the same situation (L3655-3657, the M15 rehearsal) says "coins at the old addresses swept with the old build first".
- Why it matters: a user acts on "your funds stay" by not moving coins.
- Not run: I did not run `mr upgrade` on a 499' md1, so this is from reading the text and the spec.
- Fix: say "keeps that one wallet's own paths and keys, so coins at its (0, 0) addresses stay; move any coins at the card's other members with the old build first". Regenerate the three vectors with `mr vectors --out`, update the manual and the errata.

**M2. The R5-1 / Q3 M-1 clause names `export` but the line is run by `member`.**
- Location: `crates/mr-codec/src/export.rs:429-435` (both header constants).
- Text: "(a seed with a passphrase cannot be added: `export` takes no passphrase)".
- Problem: the heir adds her seed to the printed `mr member … --for-spend` command, and `member` takes no passphrase either (`common.rs:1474`: "`verify`, `member`, `address` and `export` take no passphrase"). The clause also gives no way out for the passphrased heir. `common.rs:1474` gives one: "leave a seed that has one out and give its seat's mk1 plate or device record with `--keys`".
- Fix: say "`member` and `export` take no passphrase: give the seat's mk1 plate instead". The manual, errata and the two row assertions follow.
- Severity: Minor, because the clause is true and no wrong result follows.

### Nit

- **N1.** `crates/mr-cli/src/export.rs:2019-2030` (r2 M-4 fix): it skips a seed seat by string prefix, `agrees_with.starts_with("seed ")`. Identity would be sturdier: skip a `SeedSeat` whose seed is a later position of an already-kept seed.
  - What I checked: in the `Key` / `PubkeysTlv` arm of the base seating, the `seed ` prefix comes only from the duplicate-position lines. `agree_text` of a `Key` is `plate N`, and of a TLV seat it is "the card's xpub".
  - Residual case, not reproduced: with `--try-seatings`, an alternative seating where the hot seat is filled by a plate, while the base seating filled it from the child's own words with the parent also given, would now drop the parent. Before, the parent was kept. The effect would be a recipe that reads "the devices of your plates" for that seat. I did not find a realistic run that triggers it.
- **N2.** `jf5_q3r1_m1_a_string_that_does_not_verify_still_takes_the_groups` passes at RED and does not bite the glue logic. The errata says so (it only pins the refusal wording; the `jf5_9_*` rows hold the glue).
  - The other three rows that pass at RED on purpose do test something:
    - `m1_the_next_plate_in_groups_of_one_starts_a_string` asserts a two-plate `verify` passes.
    - `m6_record_at_499_is_told_to_export_again` asserts the exact record sentence.
    - `m6_member_open_row_refusal_names_no_current_line` asserts the `member` refusal.
  - Fine as regression guards. Optional: tighten the first row or drop it from the "bites" claim.
- **N3.** `jf5_q3r1_m1_create_reads_a_bound_plate_in_groups_of_one_or_two` compares the exit code of the grouped run with the whole-plate run. If both fail for another reason, the comparison is vacuous. Only the `lacks(NOT_A_KEY)` assertion carries weight (it did fail at RED).

## Each finding, on every route named

- **JF5-minors r1 M1 (bound plates).** Fixed in `keys::spells_mk1_start` (strips the `@i=` binding, as `starts_next_string` and `is_plate_text` do). `create` and `upgrade` both read keys via `seat.rs:92 keys::read -> merged`, so one fix covers both; the row exercises `create`. A bound value followed by another bound value (`@1=…`) is not groups-only and starts a new key.
- **M2 (repair caveat).** The caveat stays when `fixed` and the card is refused at the purpose number, and goes when nothing was corrected. The row corrects one character (RED failure at `jf5_items.rs:1588`).
- **M3 (a).** The text is split by route. The three vectors regenerate identically. See M1 above for the overclaim.
- **M3 (b).** Only the fingerprint-only case is reworded: `a[1..] == b[1..]` keeps "its path … is seat @i's", otherwise "it carries seat @i's fingerprint at <path>". The row asserts the full sentence and `lacks("is seat @0's, but")`.
- **M6.** The record branch, the `member` open-row refusal and the groups cases now have rows.
- **N1 (tip order).** `rotate_left(1)` gives [disagreement, remedy, echo]. With two lines the result equals the old swap. It runs on the refuse path only.
- **N6 (coin remedy once).** The lead is built only when `coin_only == off_path.len()`, then the per-key suffix is stripped. A mix of causes keeps each coin key's own remedy; the row's second half asserts exactly one remedy and no lead there.
- **pr43 r1 M-1.** Both no-seed constants carry the clause. The spec prints no header text, so this is a build default (see M2 above for the wording).
- **pr43 r1 M-2.** In `build_kits`, `card.card_mode(r).or_else(…)` returns Open only when `r.role == Heir && heir_modes.is_none()`.
  - No double warn: one push per role in a `lists_hot()` loop, and the CLI always sets `heir_modes` to `Some`.
  - A non-heir role is not warned.
  - The two corpus vector JSONs gain exactly the one heir warning line.
- **pr43 r2 M-4.** Verified above (N1). The two plate-seat and keyed-seat routes both drop `GIVEN_SEED_2`.
- **JF5-importants r1 M-1 / N-2.** The recipe step (3) shows `the @1 path:` before `the @0 path:`, and DESTINATION reads "an address of a wallet of your own". The duplicated tokeniser and dead `card` variable are gone.

## Checked and fine

- **Vectors.** `mr vectors --out` into a scratch dir, then `diff -r` against `crates/mr-codec/tests/vectors`: no difference, 437 files each. This covers the three `m6_pay_vec_purpose_*_refused` and the two `m10a_kit_vec_*` hand edits.
- **RED-ness, Q3 (tree `40c9948`).** All three rows fail for their own reason:
  - `jf5_q3_hot_child_warning…`: the warnings list holds only the seed A note (0 vs 1).
  - `jf5_q3_no_seed_header…`: the old header text (`jf5_items.rs:1414`).
  - `jf5_q3_seed_given_twice…`: the line carries `--seeds "GIVEN_SEED_1,GIVEN_SEED_2"` (`:1478`).
- **RED-ness, fold (tree `36f9a1c`).** Six fail, each on the asserted behaviour: m1 create, m2, m3a, m3b, n1 and n6 (n6 with `left: 3 / right: 1`, three remedies where one is wanted). Seven pass: the three Q3 rows (their GREEN is earlier) and the four on-purpose rows (see N2 above).
- **Secrets (E47).** No seed words or passphrases in any new text. The new texts carry paths, fingerprints, labels and placeholders.
- **Fish-runnable commands.** No new heredocs, `$(…)` or `<placeholder>` in a printed command. `--seeds "THEIR_OWN_SEED"` is unchanged, and the new parenthesis is prose.
- **Manual in step.** I found no stale old text in the toolkit manual (`git grep` for "moving any funds with the old build" and the old "its path … is seat" form on the branch gives only the updated forms). It updates:
  - the Network row (re-mint sentence and the repair caveat);
  - the fingerprint-only note;
  - the repair paragraph;
  - the tip-refusal order;
  - bound groups in L70;
  - the coin remedy once;
  - the header parenthesis.
- **`#[ignore]`d rows.** `m14_regtest.rs` and `m15_offline.rs` contain none of the changed texts (grep for the header, re-mint, pre-release, tip, coin-remedy and repair phrases and for `scripts/`: no hits). The reorder reader at `m14_regtest.rs:1261` is unaffected.
- **Errata, TRACE, FOLLOWUPS.** The counts agree with the code: 3 + 10 `jf5_q3*` rows in TRACE (13 hits) against 13 `fn jf5_q3` in the test file. The "six failed / four pass on purpose" statement matches my RED runs. The only inaccuracy is the spec citation behind the M3 (a) "funds stay" claim (L3654), covered by M1 above.

## What I ran

All foreground, one target dir (`/home/claude/review-target-r2`), `CARGO_PROFILE_*_DEBUG=0`, `opt-level=2` kept, nothing under `/tmp`. No Bitcoin Core here, so the `#[ignore]`d rows were not run.

- HEAD `cargo build --locked -p mr-cli`, then `mr vectors --out` and `diff -r` (identical).
- HEAD, `cargo test --locked -p mr-cli --test jf5_items --test pr43_journeys_r5 --test m12_golden`: 57, 30 and 5 passed.
- RED trees via `git archive` into scratch dirs, with source mtimes touched so cargo recompiles. My first attempt reused a stale binary (it printed the HEAD rows as passing), so I discarded it and redid it:
  - `40c9948`, `jf5_items`: 3 failed, 44 passed.
  - `36f9a1c`, `jf5_q3`: 6 failed, 7 passed.
- Full HEAD (fresh archive of f05f59f, touched):
  - `cargo test --locked -p mr-cli`: 74 test binaries, 1,560 passed, 0 failed.
  - `cargo test --locked -p mr-codec`: all binaries ok, 0 failed.
  - `cargo nextest` is not installed here, so I used `cargo test`.
- Not run: clippy, fmt, `vendor-freshness.sh`, the doc test and Core rows.
- Cleanup: removed `/home/claude/rv-r2` and `/home/claude/review-target-r2`. Both the worktree and `/home/claude/mnemonic-refugium` are unmodified.
