C=0 I=0 M=6 N=6

# Whole-diff review: journeys round 5 Minors, batches Q1 and Q2 (phase JF5, errata E55)

Reviewer: independent adversarial review. Worktree `/home/claude/review-q12` at 8b62361, not edited.
Scope: Q1 (`b00e5ac` RED, `2c6e1cb` GREEN), Q2 (`f68871e` RED, `57c2a4a` GREEN), docs `836a60b` and `5953484`. The PR 43 text of R5-6 is judged where it interacts.

Verdict: no Critical or Important findings. Every item does what the fix list asks on the routes the journeys showed, with the exceptions in M1 and M5. The "Not done" lists are honest. Six Minors and six Nits follow.

## Findings

### Minor

**M1. R5-9 does not hold for the bound `@i=` form, so `create` and `upgrade` still refuse small-group plates.**
- Location: `crates/mr-cli/src/keys.rs:367` (`spells_mk1_start`) and `:394` (its caller in `merged`).
- Repro: `mr create --template-preset owner-heir … --keys @0=mk 1q px … @1=…` (groups of 2, each group its own value; groups of 1 behave the same). Result: exit 1, "`--keys` value 1: key 1: neither an mk1 plate nor a `[fingerprint/path]xpub` record". The same plate in groups of 3, 4 or 5 reads (exit 0).
- Cause: `spells_mk1_start(last)` receives `last = "@0=mk"`, which is longer than 2 characters and does not match. `starts_next_string` already strips the binding, so the two helpers disagree.
- Why it matters: `create` only takes bound keys. Manual L60/L70 says plates in groups of 1 or 2 "are read", with no bound/unbound qualifier. The journey repros used `verify`, and that route is fixed.
- Fix: strip the binding in `spells_mk1_start` with `binding(last,"")`, as `is_plate_text` does. Add a `create` row for groups of 1 and 2. Also add rows for "a string that does not verify still takes the groups" and for the "m"/"mk" boundary between two complete strings.

**M2. `mr repair` drops the miscorrection caveat on a corrected string that is refused at the purpose number.**
- Location: `crates/mr-cli/src/repair.rs:107-125`.
- The `check` text is emptied whenever the refusal is `PurposeNumber` or a non-minimal purpose varint. That also applies when `fixed` is true (repair changed characters). The dropped sentence is "`mr repair` corrects up to 4 substitutions per string, and a string with more errors can be corrected to another valid string". The user then sees "pre-release … or is damaged: re-mint it" for what may be a miscorrected, badly damaged real card.
- Fix: drop only the "check … against the engraving" clause. Keep the caveat when `fixed`. Add a row with one substituted character.
- The repair row (`jf5_3_repair_does_not_blame_the_engraving`) uses undamaged cards only.

**M3. The R5-3 re-mint advice and the pre-release plate note are loose in two places.**
- (a) `PRE_RELEASE_REMINT` (`crates/mr-codec/src/error.rs:3306`) ends "(`mr create`, or `mr upgrade` of its (0, 0) md1), moving any funds with the old build first". That reads as one instruction for both routes. `create` makes a new wallet on 270028 paths, so funds must move. `upgrade` of the md1 keeps the md1's own paths and keys, so no move is needed.
- (b) The plate note (`crates/mr-codec/src/seating.rs:3286-3314`) also fires when only the fingerprint matches (`same_fp`). Then it says "its path m/499'/1'/5' is seat @0's" although the path is not the seat's. I saw this with a plate at `m/499'/1'/5'` against seat @0.
- Fix: reword (b) for the fingerprint-only case, for example "carries seat @0's fingerprint at a 499' path". Say in (a) which route needs the move.

**M4. One RED row failed at RED for a fixture reason, not for its own behaviour.**
- Row: `jf5_4b_seat_line_path_names_the_path`.
- At `b00e5ac`, `line_of` printed the path without `m/` (`&fx.path(i).to_string()`), so `.replace("m/270028'/1'/1'", …)` changed nothing. On old code the run exited 0 and the row failed at `code(&o, 1)`.
- GREEN changed the helper to `format!("m/{}", …)`. The row is correct at HEAD. Behaviour-wise it was not demonstrated RED.
- I ran 30 of the 44 rows against old code; the rest follow below. This is the only fixture-reason failure I found.

**M5. R5-7 mints with exit 0 after a message that says "stop".**
- Fix-list heading: "A forgotten passphrase that a given card proves **is minted with exit 0**, and the warning leads with the letter collision".
- Errata E55 keeps exit 0 ("a warning, as the fix list's expected text"). It is not in the "Choices for the owner" list.
- On the J6 route (`--retire-child A/24/1` with the cold sibling) and on `--first-hot-child`, I confirmed the new warning leads and `create` prints the wrong hot child's words, exit 0.
- Suggested fix: record it as an owner choice (refuse unless `--accept-…`, versus warn), or say in the errata why a warning suffices.

**M6. Branches the fix touches have no row.**
- R5-3's record branch ("export the key again at <path> and give that record") and its fingerprint-only branch.
- R5-13 on `member` (only `address` is tested).
- R5-9's "does not verify → groups appended" and "m/mk after a complete string" cases.
- I ran the first, second and third by hand; all behave as the code reads.

### Nit

- **N1.** After the J5 N6 swap (`crates/mr-codec/src/tip.rs:273`) the order is disagreement, tip echo, remedy. A "check `--time`" or "use a current release" line now follows the echo, not the disagreement it explains. Move the echo to the end, or swap lines 0 and 1 only when there are exactly two.
- **N2.** The R5-4 (c) texts say "the line's origin path" where J7 asked for the path. `SeatLineFingerprint` and `SeatLineXpub` carry no path, but the check site (`seatkey::check`) has `l.path`, so it could be added. The errata discloses this as owner choice 4.
- **N3.** Stale documentation:
  - Errata Q2 owner choice 5 says the only `m14`/`m15` hits are comments. `m15_offline.rs:158-162` also matches `--policy-id-stub`, in code. That pins the kit plate line, which did not change, so nothing breaks.
  - FOLLOWUPS R5-3 still lists "the generic 'no seat of this card' warning still follows the new note" as open. Q2 J7 N-1 fixed that for member, address, `--for-spend` and export.
  - FOLLOWUPS R5-6 text predates PR 43 (it does not mention the child route always).
- **N4.** A stray 499' plate or record, when every seat is already filled by a seed, gets only the generic "no seat of this card". It does not say "pre-release, re-mint". The Not-done list names only the `seat key:` line and the generic line beside the new note, not this case.
- **N5.** The toolkit manual chapter `45-mr.md` documents most of Q1/Q2 (R5-3 and R5-4 texts, R5-5, the reorder tail, role names, network note, record line). It does not mention the `(checked to epoch C)` suffix on reorder refusals, J7 N-2 and N-5 next steps, J6 F5 text, singular "confirmation", or the tip-refusal order. No flag changed, so the flag-coverage lint is unaffected.
- **N6.** R5-5's refusal repeats the coin-type remedy in the lead and again after every key. This is correct but long.

## Checked and fine

- **RED-ness.** All 24 Q1 rows failed on the pre-fix code (`2c6e1cb^` + RED file) and all 20 new Q2 rows failed on `57c2a4a^` + RED file. Failures I read:
  - Q1: `jf5_3_purpose_value_refusal_says_pre_release_remint`, `jf5_3_non_minimal_purpose_refusal_is_not_called_unwritten`, `jf5_3_plate_at_499_is_a_pre_release_plate` (old text "perhaps a plate of an earlier set"), `jf5_4b_xpub_typo`, `jf5_4c_fingerprint_refusal` and `jf5_4c_wrong_kit_seed` (old text lacks the passphrase and ms1-plate steps), `jf5_6a_member_given_the_child` (old `SEED_A` line), `jf5_6c_two_compromised_sets` (wallet named twice), `jf5_7_forgotten_hot_parent_passphrase` (no hot-child warning), `jf5_8b` (`--accept-12-word` in the note), `jf5_9_groups_of_one` and `jf5_9_groups_of_two` (refused).
  - Q2: `jf5_10`, `jf5_11`, `jf5_13` (names `mr current`), `jf5_14` (the seating text), `jf5_15a` (the collision text), `jf5_15b` ("old set md1"), `jf5_n_*` ×14.
  - Each fails for its own reason, except M4.
- **Item coverage.** Each of R5-3, R5-4 (b)-(e), R5-5, R5-7, R5-8 (b), R5-9 (unbound), R5-10, R5-11, R5-13, R5-14, R5-15 and the done Nits does what the fix list asks on the routes I ran: member, address, export and create for the 499 plate, other-coin keys and record-at-no-seat. For R5-13 I ran address and member; `export` exits 0 and prints no refusal.
- **TRACE rows.** The 44 `jf5_*` test functions all appear in TRACE (the extra TRACE names come from other files and PR 43).
- **Errata vs code.** Accurate against the code on every claim I checked. The Not-done lists are complete against FIXLIST-r5: J1 N-6, J2 N7, the far-slot line, J4 N2, J4 N7, J5 N3, J7 N-3, J7 N-7 (second half), the ms1 `<language>`, the re-mint note, and R5-4 (a), R5-8 (a) and (c), R5-12.
- **Runnability.** No new heredoc, `$(…)`, `<…>`, or unquoted-capital command was added by Q1/Q2. The only new printed command is the R5-6 scan line, now PR 43's. Its filled form was run by the existing `jf5_6a` row (exit 0, "entry A/24/0:86:0"). The `--passphrase 1=…` in the R5-7 warning is prose.
- **Secrets (E47).**
  - Seat-line faults are `&'static str` constants.
  - The file-name text echoes no name.
  - Word-list refusals give only word numbers.
  - `FlagGivenCardDigest` echoes the user's own public flag value and a set id.
  - Pre-release notes carry paths, fingerprints and labels.
- **Regressions.**
  - I grepped `m14_regtest.rs`, `m15_offline.rs` and `scripts/` for the changed texts. The only hit is `m14_regtest.rs:1274`, whose reader cuts at ", checked to epoch " and is unaffected by the dropped clause.
  - The manual (toolkit `origin/claude/project-thread-o0042a`) agrees with the code on R5-3, R5-4 (b)-(e), R5-5, R5-9, R5-11, R5-15 (b) and the reorder tail.
  - The re-pinned suites pass (listed under "What I ran").
- **Importants interplay.** The `stem_inputs` seed sort (J3 N1) holds with R5-1's merged seed list (positions in `--seeds`).

## What I ran

All foreground, one target at a time, on a shared 4-core machine, with debug info off, `opt-level=2` kept, and nothing under `/tmp`.

- HEAD, `cargo test --locked -p mr-cli --test jf5_items`: 44 passed.
- RED check on `2c6e1cb^` + `b00e5ac` `jf5_items.rs`: 0 passed, 24 failed. Failure messages read as listed above.
- RED check on `57c2a4a^` + `f68871e` `jf5_items.rs`: 24 passed, 20 failed (the 20 new Q2 rows).
- A scratch copy of HEAD, with an extra test file that I added there only (HEAD itself unchanged), printing outputs for:
  - 499 and non-minimal cards through decode, verify, units, repair, export, member, address, current, `create --sibling` and `verify --against`;
  - 499 plates and records with a seat missing and with all seats seeded;
  - the 499 fingerprint-only variant;
  - `create` with other-coin plates and records in both directions;
  - the bound and unbound small-group plates;
  - the R5-7 J6 route versus `--first-hot-child` versus none;
  - record-at-no-seat counts across verify, member, address and export;
  - the open-row refusal across address, member, export and current.
- HEAD regression runs, all green:
  - `mr-cli`: `jf3_items` 111, `jf4_items` 96, `jf_items` 137, `m11_golden` 8, `m11_decode` 16, `m13a_create_core` 53, `m13a_fold_r5` 22, `m13b_fold_r9` 4, `m13b_upgrade_guard` 33, `pr32_guard_horizon` 12.
  - `mr-codec`: `pr35_purpose_number` 87, `pr37_seatkey` 8, `pr31_seatkey` 3, `m9_guard` 9, `m9_tip` 12, `pr32_guard_horizon` 4.
- `cargo fmt --check`: clean.
- Not run: the full workspace suite, clippy, the vendor-freshness script, and the `#[ignore]`d Core rows (no Core here).

Mid-review the root filesystem filled up (the implementer's repo is about 27 GB). I removed my own targets and extracts to continue.

I removed `/home/claude/rv-q12` and `/home/claude/review-target-q12`. The worktree `/home/claude/review-q12` is clean and unmodified.
