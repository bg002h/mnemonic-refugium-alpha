# FIX: the two-kits theft line reads the spec's same-seed rule (`B` and `B#<fp>` on an unshared letter are one seed)

Author: Claude Opus 5.5 (claude-opus-5-5), 2026-11-22. Track: small-fix (one Opus review round). Class: other
(not a funds path). No new flag, type, command, refusal or exit code; the printed line is the spec's own
("seed {s} is in two kits: each copy is a theft target", spec §5c L16972). One spelling choice is
**PROPOSED (architect confirms)**, section 2.

Base: mr origin/master `3b35275f0d3592e53bff2fef03b6528b56a8beda` (Rust 1.85.0). Line numbers are in the files as
they stand there.

Closes: coordinator `status/secret-criticals.md` row `mr-two-kits-theft-warning-fp-spelling` (I; sources B008
mr-two-kits-theft-warning-fp-spelling, R002 l-fp-unshared-kit-notes-compare-seedref) and mr FOLLOWUPS
`xr-s12-m1-two-kits-fp-spelling` (`design/FOLLOWUPS.md:8021-8027`) and `l-fp-unshared-kit-notes-compare-seedref`
(`design/FOLLOWUPS.md:7840-7845`, both halves: the two-kits line and the extra-plate verify line).

## 1. The defect

Spec §5c L16970-16972: "A letter may appear in two roles' lists (a seed the creator made and gave to an heir while
keeping a copy); `create` prints each such letter ("seed H is in two kits: each copy is a theft target")". Spec §5c
L17024-17025: "Two lists name the same seed when they give the same letter, or, for a shared letter, the same
`letter#fingerprint` (above)." On a seated unshared letter the role grammar admits `L#<fp>` only when that seat has
that fingerprint (`crates/mr-codec/src/kits.rs:2639-2690`, `ListedLetterUnused` otherwise), so on an unshared letter
`B` and `B#<fp>` always name the one seed B.

`build_kits` (`crates/mr-codec/src/kits.rs:2369-2385`) compares `SeedRef`s by their derived `PartialEq`/`Ord`
(`kits.rs:141-150`: letter and fingerprint), both in the `rb.seeds().any(|t| t == s)` test and in the `seen`
`BTreeSet`. So:

- `alice=creator:A,B,H` with `carol=cosigner:B#bb000002` (seat B's own fingerprint, B unshared) prints no two-kits
  line: the holder is not told that seed B has two copies, each a theft target (the secret row).
- `alice=creator:A,B,H`, `carol=cosigner:B#bb000002`, `dave=cosigner:B#bb000002` prints the line once, but spelled
  from carol's and dave's lists (`seed B#bb000002 …`) as if alice's copy were not a third.

What the holder sees after the fix: the line prints for every seed two or more roles list, under the same-seed rule,
once per seed.

## 2. Code delta (`crates/mr-codec/src/kits.rs`, `build_kits`, the loop at L2369-2385)

- One closure `same_seed(x, y)` over `card.shared_letters()`, taken once in `build_kits`, carries the rule below; every
  site uses it, so the sites cannot drift.
- Before the loop, take `card.shared_letters()` (`kits.rs:1410`; the letters two non-hot seats carry with different
  fingerprints, the same set `check_roles` uses at `kits.rs:2581`).
- Two `SeedRef`s `x`, `y` name the same seed when `x.letter == y.letter` and (`x.letter` is not in that set, or
  `x.fingerprint == y.fingerprint`). Use this rule in place of `t == s` in the later-roles test.
- `seen` holds the seeds already printed and is tested with the same rule (a `Vec<SeedRef>` with `any`, or an
  equivalent keyed by the seed's canonical form); a seed is skipped when `seen` holds one that names the same seed.
  A `BTreeSet` keyed by the exact `SeedRef` is the defect and must go.
- The extra-plate verify line's seed list (`kits.rs:2422-2427`) uses the same rule: `.filter(|s| !same_seed(s, l))` in
  place of `.filter(|s| *s != l)`, so on an unshared letter the plate's own seed is left out however the creator's list
  spells it (R002 (b)).
- The line's `{s}` is the spelling of the first role (in `--role` order) whose list holds the seed, as that list
  writes it (`B` for `alice=creator:A,B,H`; `B#bb000002` for `alice=creator:A,B#bb000002,H` with `carol=cosigner:B`).
  **PROPOSED (architect confirms)**: this follows the FOLLOWUPS fix text ("print the first list's spelling"); the
  alternative is the seat's canonical spelling (`KitCard::seat_seed`: bare on an unshared letter). The spec's example
  spells a bare letter and says "prints each such letter", and gives no rule for the case where the first list writes
  `L#<fp>` on an unshared letter. The two FOLLOWUPS fix texts disagree here: `xr-s12-m1-two-kits-fp-spelling` says
  "print the first list's spelling"; R002's `l-fp-unshared-kit-notes-compare-seedref` says to rewrite each role's
  `Listed::Seed` on an unshared letter to the bare `SeedRef::letter(l)` (always the bare letter). This FIX takes the
  first; the architect decides.
- `check_roles` (`kits.rs`, inside `for r in roles`, after that role's per-item loop, so every existing refusal wins)
  refuses a role whose list holds two seed items that name one seed by the same rule (same letter and, when the letter
  is in `shared`, the same fingerprint; `hot` items are skipped), at the later item. The refusal is the existing
  `Error::RoleGrammar` with `token` rebuilt as `NAME=ROLE:` plus the role's listed items joined by `,` (each seed as
  `SeedRef` displays it, `hot` as `hot`) and `why` = "`<later item as written>` is listed twice". Printed:
  "`--role alice=creator:A,B,B#bb000002,H`: `B#bb000002` is listed twice; write `--role NAME=ROLE[:LETTERS]`".
  Coordinator ruling (option a); no new error text. Closes `xr-s12-m3-same-seed-twice-in-role`.
- Nothing else changes (outside the two-kits loop, the extra-plate filter and this refusal): no error, no other printed text, no JSON field. The prototype of exactly this change was run
  (section 4); it touches only the loop and leaves `BTreeSet` used elsewhere in the file.

## 3. RED rows (new, in `crates/mr-codec/tests/m10a_kits.rs`, right after `m10a_kitnote_seed_in_two_kits`, L2259-2267)

A local helper `two_kits(&Kits) -> Vec<&str>` returns the `prints` lines that contain "two kits", in order. the two-kits rows
assert that list exactly (`assert_eq!`), so a doubled or missing line fails. `t3fp` (L408: `KIT3`, letters A,B,H,
fingerprints aa000001, bb000002, 77000003, no letter shared) and `shared_card` (L102: letters A,C,C, fingerprints
aa000001, cc000001, cc000002, C shared) are the file's own helpers.

| Row | Roles | Expected `two_kits` | On master |
|---|---|---|---|
| `xr_s12_kits_two_kits_fp_spelling` | t3fp: `alice=creator:A,B,H`, `carol=cosigner:B#bb000002` | `["seed B is in two kits: each copy is a theft target"]` | FAIL: `left: []` |
| `sec_twokits_first_list_spelling` | t3fp: `alice=creator:A,B#bb000002,H`, `carol=cosigner:B` | `["seed B#bb000002 is in two kits: each copy is a theft target"]` (PROPOSED spelling) | FAIL: `left: []` |
| `sec_twokits_one_line_per_seed` | t3fp: `alice=creator:A,B,H`, `carol=cosigner:B#bb000002`, `dave=cosigner:B#bb000002` | `["seed B is in two kits: each copy is a theft target"]` | FAIL: `left: ["seed B#bb000002 is in two kits: each copy is a theft target"]` |
| `sec_twokits_extra_plate_prompt_fp_spelling` | t3fp: `alice=creator:A,B#bb000002,H`, `carol=cosigner:B` | the one `for seed B: ` line contains `(at its seeds prompt, SEED_A,SEED_H)` | FAIL: holds `SEED_A,SEED_B#bb000002,SEED_H` |
| `xr_s12_kits_same_seed_twice_in_one_role` | t3fp: `alice=creator:A,B,B#bb000002,H`, `bob=heir:A` (helper `refusal`) | the refusal text is "`--role alice=creator:A,B,B#bb000002,H`: `B#bb000002` is listed twice; write `--role NAME=ROLE[:LETTERS]`" | FAIL: accepted (the run returns kits, alice with two ms1 plates of seed B) |
| `xr_s12_kits_same_seed_twice_control_shared` (control) | shared_card: `alice=creator:A,C#cc000001,C#cc000002` | accepted, alice holds seats {0, 1, 2} | PASS |
| `sec_twokits_shared_letter_two_seeds_no_line` (control) | shared_card: `alice=creator:A,C#cc000001`, `bob=cosigner:C#cc000002` | `[]` (C1 and C2 are two seeds) | PASS |
| `sec_twokits_shared_letter_same_seed_line` (control) | shared_card: `alice=creator:A,C#cc000001,C#cc000002`, `bob=cosigner:C#cc000002` | `["seed C#cc000002 is in two kits: each copy is a theft target"]` | PASS |

The two controls guard against a fix that compares by letter alone. The first row is FOLLOWUPS' RED (reviewer
scratch `/scratch/cache/xr-s12/red/xr_s12_codec_red.rs`), moved here with an exact-list assertion; its scratch
control `xr_s12_kits_two_kits_control_bare` is `m10a_kitnote_seed_in_two_kits`' first half and is not copied.

Printed command (run on master with the rows added, uncommitted):

    cargo nextest run --locked --no-fail-fast -p mr-codec --test codec_tests -E 'test(/(^|::)(xr_s12_kits_two_kits_fp_spelling|sec_twokits_first_list_spelling|sec_twokits_one_line_per_seed|sec_twokits_extra_plate_prompt_fp_spelling|xr_s12_kits_same_seed_twice_in_one_role|xr_s12_kits_same_seed_twice_control_shared|sec_twokits_shared_letter_two_seeds_no_line|sec_twokits_shared_letter_same_seed_line|m10a_kitnote_seed_in_two_kits)$/)'

Seen on master: `9 tests run: 4 passed, 5 failed` (the five FAILs as in the table, with those `left:` values and panic text).

## 4. GREEN evidence (prototype, not committed)

The section 2 change applied: the section 3 command gives `9 tests run: 9 passed` (one run, 8 new rows plus `m10a_kitnote_seed_in_two_kits`). The whole workspace with the prototype and the 8 new rows (`cargo nextest run --locked --no-fail-fast -j 2 --build-jobs 2 --workspace`): `5265 tests run: 5265 passed, 35 skipped` (r2 reviewer's run); the build re-runs the full gate.

## 5. Tests that change

None. `m10a_kitnote_seed_in_two_kits` keeps passing (it lists only bare letters). No other test changes: section 4's full
workspace run passes with the prototype.

## 6. TRACE

New section at the end of the FIX sections of `design/TRACE_mr_v0_1.md` (after "## FIX sweep-1122c (errata E100)"):

    ## FIX sec-mr-twokits-fp-spelling

    Spec §5c, the two-kits line read under the same-seed rule. Rows in `crates/mr-codec/tests/m10a_kits.rs`.

    | Spec § | Line | Quote | Rule (short) | Kind | Phase | Test-row prefix | Gate |
    |---|---|---|---|---|---|---|---|
    | §5c | L17024 | "Two lists name the same seed when they give the same letter" | t3fp, `alice=creator:A,B,H`, `carol=cosigner:B#bb000002`: the two-kits lines are exactly "seed B is in two kits: each copy is a theft target" | O | FIX | xr_s12_kits_two_kits_fp_spelling | GREEN |
    | §5c | L16971 | "`create` prints each such letter" | t3fp, `alice=creator:A,B#bb000002,H`, `carol=cosigner:B`: exactly "seed B#bb000002 is in two kits: each copy is a theft target" (the first list's spelling) | O | FIX | sec_twokits_first_list_spelling | GREEN |
    | §5c | L16971 | "`create` prints each such letter" | t3fp, alice `B`, carol and dave `B#bb000002`: exactly one line, "seed B is in two kits: each copy is a theft target" | O | FIX | sec_twokits_one_line_per_seed | GREEN |
    | §5c | L17024 | "Two lists name the same seed when they give the same letter" | t3fp, `alice=creator:A,B#bb000002,H`, `carol=cosigner:B`: the `for seed B: ` line reads "(at its seeds prompt, SEED_A,SEED_H)" | O | FIX | sec_twokits_extra_plate_prompt_fp_spelling | GREEN |
    | §5c | L17024 | "Two lists name the same seed when they give the same letter" | t3fp, `alice=creator:A,B,B#bb000002,H`: refused, "`B#bb000002` is listed twice" | O | FIX | xr_s12_kits_same_seed_twice_in_one_role | GREEN |
    | §5c | L17025 | "or, for a shared letter, the same `letter#fingerprint`" | shared_card, alice `C#cc000001,C#cc000002`: accepted | O | FIX | xr_s12_kits_same_seed_twice_control_shared | GREEN |
    | §5c | L17025 | "or, for a shared letter, the same `letter#fingerprint`" | shared_card, alice `C#cc000001`, bob `C#cc000002`: no two-kits line | O | FIX | sec_twokits_shared_letter_two_seeds_no_line | GREEN |
    | §5c | L17025 | "or, for a shared letter, the same `letter#fingerprint`" | shared_card, alice `C#cc000001,C#cc000002`, bob `C#cc000002`: exactly "seed C#cc000002 is in two kits: each copy is a theft target" | O | FIX | sec_twokits_shared_letter_same_seed_line | GREEN |

Run with this section added before `## Phase close notes` (reverted after): `python3 scripts/trace-quote-check.py`
exit 0, "0 new"; `python3 scripts/trace-runs-check.py` exit 0, "0 new". None of these rows is a
printed-command row (`scripts/trace-runs-rows.txt` unchanged).

## 7. Toolkit manual, spec, errata

None. The spec already states the rule; no `mr` flag or printed text changes, so `45-mr.md` and
`ci/toolkit-manual.rev` are untouched.

## 8. Gate (the build runs it once to a file)

    cargo nextest run --locked --build-jobs 2 -j 2 --workspace
    cargo test --locked --doc
    cargo fmt --check
    cargo clippy --locked --all-targets -- -D warnings
    RUSTDOCFLAGS="-D warnings" cargo doc --locked --workspace --no-deps --document-private-items --all-features
    bash ci/repro/vendor-freshness.sh
    python3 scripts/trace-quote-check.py
    python3 scripts/trace-runs-check.py

plus section 3's command, matched count 9.

## 9. FOLLOWUPS (not appended in the repo; for the coordinator after merge)

The build's GREEN commit closes `xr-s12-m1-two-kits-fp-spelling`, `l-fp-unshared-kit-notes-compare-seedref` and `xr-s12-m3-same-seed-twice-in-role` (old-format lines; its closing line in the new
format is given in the author report).

## 10. Not in this FIX

Nothing named. (`xr-s12-m3-same-seed-twice-in-role` is folded in, section 2, by the coordinator's r1 M-2 ruling.)
