# Whole-diff review JF8 final, lens B (spec conformance, tests, TRACE, manual)

- Refugium `claude/project-thread-o0042a` at `d8d97828`, diff `origin/master...HEAD`. Spec `design/SPEC_refugium_mr1.md` is the same as master (`9e0f0f87`, spec PR 69 merged).
- Toolkit `claude/project-thread-o0042a` at `b850c76d`, `docs/manual/src/40-cli-reference/45-mr.md` against `origin/master`.
- Brian's rule: Critical and Important only.

## Result: C 0 / I 0

## What was checked

### 1. Build impact items (spec PRs 63, 64, 65, 67, 69), read against the spec text on master

- **PR 67** (§4 "the build's spec items", spec L7410ff), items (4), (8), and (10) to (15). Each was compared with the code at `50d8f5a9`:
  - (4): `seat.rs` `drop_tail` now applies to every verb that prints the rerun line. The tail is also stripped from the notes of a seating that succeeds.
  - (8): `remint_upgrade_keys` loses `unfingered`. `md1_no_fingerprint` is gone.
  - (10): `upgrade::admit` gives `Md1FingerprintsMixed`. Its text is §5c L13846-13866 word for word, before any line is printed. The changes (10) keeps are built in `seating::create_letters`:
    - the `00000000` unkeyed-seat rule, with `--word1` lifting nothing on a card with the TLV;
    - the consent texts, with the keyed `00000000` text added;
    - the `--no-fingerprints` own-seat check line, gated on `!card.fingerprints`, with the record printed only where the kit gives no values.
  - (11): `deadline_current_line` prints "`mr current` offers no epoch of slot".
  - (12): `within_scan_refusal` falls back to the next smaller unit (days, then hours) or "less than 1 hour/day". I traced every branch.
  - (13): the "has no key" KEY text, with the seat's path from the md1.
  - (14): `KitCard::stub` fills both bag-step commands, and no `STUB` is left.
  - (15): FP is filled in for each seat the creator covers, from `card_fingerprint.or(fingerprint)`, and the hot child's FP is used for the hot seat. "; or the plates copied …" is in place.
- **PR 69** (§4 "Parts C and D", spec L7759ff), items (1) to (6), (16) and (17):
  - (1): the `word1` field on both typed-letter errors.
  - (2): `zero_record_keys`, `closing_zero_seats` and `zero_seat_line`, and the passphrase step's "; for seat @i the record is …".
  - (3): the `00000000` "has no key" form; `check_satisfies_in(…, zero_remedy)`, which is `upgrade` only; and `create`'s warning skipped at a seat the md1 declares `00000000` for.
  - (4): the keyed-seat check in `uprun.rs`. It is skipped when C or F is absent or `00000000`, when C equals F, or when the key is not the md1's xpub. It prints the full md route and the copied-wrong branch, as §7 `upgrade` L19823-19864 says.
  - (5): `md_route`, with TEMPLATE double-quoted, XPUB_i filled in for the network, and no `--key` for an unkeyed seat.
  - (6): the parentage warning when a passphrase was given, "do not add it", and the kit note's parent line left out after the R8-15(a) lead.
  - (16) and (17): the pointer names the flags in words, and the hot-seat form names its mk1 plate.
- **PRs 63, 64 and 65** were built and reviewed earlier this round: Parts A to D, and the round-r1 A/B reviews and their folds. I spot-checked the R8-1 lead (`platelead.rs`) against PR 64 (1) and PR 67 (1) and (2), and the PR 65 bag-step FP rule against L7357ff. They conform.

### 2. FIXLIST-r8

- **R8-1, the only Important, is fixed.**
  - Holder-minted plates and kit plates both get the lead with two causes: re-mint first, then the kit-line rebind.
  - Seed-named lines carry both readings, and the closing check names `mr verify --digest` or the role table.
  - J2's case is covered by the `jf8_a_r1_*` and `jf8_a_r2_*` rows, including a row that follows each reading and asserts that a swapped card fails `--digest`.
- **Minors and Nits.** Each R8-n is either built (errata E58 item table: R8-4, R8-14, R8-19 and R8-22 built or covered by PR 64) or filed as deferred:
  - `mr-jf8-cd-deferred-minors`
  - `mr-r262-deferred-minors`
  - `mr-pr69-prescription-*`
  - `mr-jf8-round-r1-*`
  - `mr-journeys-rerun-fixlist-r8` (R8-28, R8-30 spec choices)

### 3. Tests

- **Full run:** `cargo test --locked --workspace` with `CARGO_TARGET_DIR=/home/claude/target-finalB`. nextest is not installed on this host, md, mk and ms are not installed, and the host has 4 CPUs. Result: rc 0, 3415 passed, 0 failed, 31 ignored. This run is the no-tools case, so every printed md or mk command ran in-process.
- **Mutation spot-checks.** Both mutations were made in a scratch worktree under `/home/claude` (now removed) and run against the `jf8_e_pr6*` rows:
  - (a) `--word1` lifting the `00000000` seat's refusal again (`by_word1 = word1[i]`);
  - (b) `create`'s `00000000` warning no longer skipped at an md1-declared seat.
  - 4 rows failed, each on its own assertion: `jf8_e_pr67_10_zero_seat_typed_letter_refused_with_or_without_word1`, `jf8_e_pr69_1_zero_seat_refusal_names_no_word1_and_its_consent_mints`, and `jf8_e_pr69_3_*` (two rows).
- **Run-what-you-print.**
  - The md route rows (`run_md_encode`) always run `md_encode_in_process` and unwrap its result. It parses the whole shell-split line and refuses unknown flags, other-network keys and malformed templates. Where md-cli is present, the rows also run it through each shell and assert that the two agree.
  - TEMPLATE comes from `md_codec` (`md_inspect_in_process`), never from `mr`'s own text. So the fallback cannot pass silently.
  - The routes are followed to an `upgrade` that issues, on both mainnet and testnet. The mutated-command row is refused in-process.

### 4. TRACE

- `python3 scripts/trace-quote-check.py`: 3353 rows, 0 new, 0 stale, 0 unparsed.
- Every `jf8_` test function (270) is named in TRACE.
- The JF8 section holds 261 rows, which equals the JF8 phase row.
- Each phase row's columns sum to its Rows, and the columns sum to the Total: 2733 / 99 / 1129 / 125 / 524 / 226 / 215 / 415.
- The 28 TRACE names with no function predate this branch (signet, M13a fold and P0 rows). None was added by this diff.

### 5. Manual

- Every `--flag` in each `mr <verb> --help` (binary built at `d8d97828`) appears in `45-mr.md`.
- The Part E texts in the manual match the code:
  - the mixed-md1 refusal and its route;
  - the keyed-seat refusal;
  - "has no key" and its `00000000` form;
  - the binding remedy;
  - the `00000000` typed-letter refusal, its check line, the §6 own line and the passphrase step;
  - the bag step's stub and FP;
  - the scan unit and the "`mr current` offers" prefix;
  - the parentage warning and the kit note;
  - the hot-seat plate and the pointer's flags.
- On the main paths, no printed advice I checked leads to a wrong card or an unrunnable command.

### 6. The collateral re-pins in `50d8f5a9`

The commit message counts 35: 21 + 4 + 1 + 9.

- **The 21 `--accept-typed-letter @j` additions.** In each, the row gives a `[00000000/…]` record for a seat whose seed is not given, on a card with fingerprints. That is the case spec PR 67 (10)'s kept change refuses (§5c L12248-12279 as cited there). The refusal is right, and adding the consent is the spec's remedy. Each row still asserts its original subject after the mint.
- **The 4 mixed-md1 rows** (`jf6_r2_m1`, `m13b_fold_r10_declared_fingerprints_partial_refused`, `pr45_sitting_upgrade_witness_only_refused`, `pr47_upgrade_warning_md1_no_fp`). Each now asserts the refusal, or moves to a full or TLV-free md1, as the Build impact names.
- **The text re-pins** follow PR 69 (16), (17) and PR 67 (4), (11).
- I found no hidden regression: the full suite is green, and the rows still assert their original behaviour on the cases the spec leaves unchanged.

## Critical

None.

## Important

None.
