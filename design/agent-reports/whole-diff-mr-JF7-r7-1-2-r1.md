C=0 I=0 M=2 N=3

# Whole-diff review: JF7, spec PR 59 build (R7-2 and the R7-1 reconcile), r1

Range `f88e6050..2c678ccb` (merge `ac9a5584`, RED `139f4ef0`, GREEN `3a547181`, docs `4b7bebfa`, report `2c678ccb`). Toolkit `02f78448`. Spec authority: `design/SPEC_refugium_mr1.md` at `a18bc665`. Worktree `mnemonic-refugium-review-r72`, detached at `2c678ccb`. Read-only; the probes were deleted.

**Verdict.** No wrong key is accepted anywhere I probed. The construction matches the spec byte for byte. The findings are two Minors (one spec-text deviation with no funds effect, and the RED evidence quality) and three Nits.

## Critical

None.

## Important

None.

## Minor

**M-1. `export`'s candidate path ignores a value without the spec's warning when a candidate seating lacks a key.**
- Where: `crates/mr-cli/src/export.rs:2406`, with `crates/mr-codec/src/seating.rs:1687`.
- `value_check` returns `keyless`. `differs()` is then false, so the candidate is kept. The `--seat-check` values are never applied to it and no warning is printed. On the `several` path (an undecided group or candidates), `apply_seat_checks` is skipped as well, so neither the "seat @<i>: nothing fills it, so `--seat-check` value <p> checks nothing" warning nor the "checks nothing: seat @<j> has no key in this run" warning is emitted.
- The spec requires one (§7 `--seat-check`: a run that holds no key for some seat "ignores each with the warning …"; L15460-15464, L15528-15531).
- Errata E57 "R7-2" records the behaviour ("A candidate with a seat left empty is not checked", L12193) but not the deviation.
- Repro: a `--no-fingerprints` MULTI card on one shared path, with two of three plates:
  - command: `export --keys P0 P1 --try-seatings --seat-check <id>:@1=<another wallet's sc>`;
  - output: "rule: @0=undecided, …", then "nothing to export", exit 1;
  - no line says the value checked nothing.
- No funds effect: an incomplete seating emits nothing. A user who gives the value still gets no word that it was unused, while the same run without undecided seats warns.
- Fix: when every kept candidate is keyless, or when no candidate holds the value's seat, emit the spec's warning once per value.

**M-2. Eight of the 22 RED rows fail for one shared reason, not their own.**
- Where: `139f4ef0`, `crates/mr-cli/tests/jf7_spec59.rs`.
- At RED the parser still took only 20 hex digits. Every row that passes a 32-hex value therefore stops at the usage error (exit 2) before reaching its assertion. These are the failing lines, all `left: Some(2)`:

| Row | Failing line |
|---|---|
| `jf7_r72_wrong_family_value_refused_by_wallet_half` | `:200` |
| `jf7_r72_foreign_plate_refused_by_key_half_beside_correct_plate` | `:261` |
| `jf7_r72_keyed_seat_value_beside_wrong_key_not_called_wrong` | `:281` |
| `jf7_r72_export_try_seatings_drops_differing_candidates` | `:314` |
| `jf7_r72_export_all_dropped_forged_key_ending` | `:366` |
| `jf7_r72_export_single_candidate_refused_by_half` | `:410` |
| `jf7_r72_seat_check_value_is_32_hex` | `:559` (this one is its own reason) |
| `jf7_r71_disputed_seat_tied_by_value` | `:856` |

- So the RED proves "the parser rejects 32 hex", not "the per-half refusal, the drop count or the R7-3 tied line was missing". The brief's bar is "each row fails for its own reason". Seven rows (all but `_value_is_32_hex`) do not meet it.
- The GREEN behaviour is now covered: my probes reproduce each row's intended outcome. This is a gate-evidence defect, not a code defect.
- The implementer's report and TRACE describe these failures accurately ("a 32-hex value was the parser's usage error"), so nothing is misreported. The RED is simply weaker than required.
- Remedy for future REDs: stub the parser to accept 32 hex, or record per row that the own-reason failure is unobservable at RED.

## Nit

**N-1. A RED assertion was dropped in GREEN, unrecorded.**
- Where: `crates/mr-cli/tests/jf7_spec59.rs:224-226`.
- GREEN `3a547181` removed `has(&o, "seat @1: filled by plate 2, tied by `--seat-check`")` from `jf7_r72_wrong_family_value_refused_by_wallet_half`. `address` prints no per-seat report (probe: the "F4 own address" output has no such line), so the assertion could never pass.
- The row still pins exit 0 and the address line. `verify` prints the tied lines, checked by my probe.
- Not a weakening of behaviour, but a RED row edited between RED and GREEN that E57's re-pin list does not mention.

**N-2. `synopses.txt` still says `sc:<20 hex>`.**
- Where: `crates/mr-cli/tests/synopses.txt:19,24,25,28`.
- It still reads `--seat-check [<set-id>:]@<i>=sc:<20 hex>` for `verify`, `member`, `address` and `export`. The spec synopses (L17839, L18458, L18948, L19180) say `<32 hex>`.
- Only flag names are checked by `flag_coverage.rs`, so nothing fails. It is the one leftover of the 20-hex form outside the former-form handling and the must-not vectors.

**N-3. `export`'s undecided case tells the user to compare a seat check it did not print.**
- Where: `crates/mr-codec/src/seating.rs:1386-1395`.
- When the report has no seat checks (`checks` is None, as in `export` with an undecided group), the filled and disputed lines drop ", sc:…" but keep "(… compare this seat check with the seat holder's before any deposit)". On those runs the user is told to compare a value that is not on the line.
- The "no seat check printed: seats … are undecided" note follows. This is the implementer's spec-thread item 2; noted here only for the dangling referent.

## Verified

**Funds: J8 F4 (R7-2), rebuilt with fixtures.**
- Setup: family f's and family o's `--no-fingerprints` MULTI cards share set id `cce9c44d82493937` (asserted).
- Keys: f's plates at @0 and @2, o's at @1.
- Each case was refused (exit ≠ 0) in all ten verb forms. The forms are `verify`, `member`, `address`, `member --as policy`, `member --as md1`, `member --for-spend`, `export`, `export --try-seatings`, and, for the seed variant, `member`, `address` and `verify` again:
  - o's value at @1 only (the J8 repro);
  - o's values at every seat;
  - o's at @1 and f's at @0 and @2;
  - f's seed at @0 with o's values at @1 and @2.
- Wording by case:
  - wallet-half text for the mixed set;
  - key-half text at the foreign seat when f's values are given;
  - the candidate-free text plus "or leave the value out" in `export --try-seatings` when every candidate differs in a key half.
- The card's own plates and values still pass: `address` exit 0; `verify` gives "tied by `--seat-check`" ×3 and "verify: passed".

**Funds: R7-1 / F1.**
- W6 (another family's key stamped with the card's fingerprint):
  - `verify` exits 0 but ends "only filled"; no "confirmed by" anywhere;
  - `member`, `address` and `--as policy|md1` refuse;
  - with the card's own kit values, `member`, `address`, `verify`, `--for-spend` and `export` all refuse (key half);
  - with no value, `--for-spend` and `export` print the filled line, never "confirmed".
- W10 (record with the card's fingerprint and a foreign xpub): `verify` ends "only filled". `member`, `address`, `--for-spend` and `export` refuse records as keys.
- Laundered plate and fingerprint-less remedy:
  - no "re-mint" or "--origin-fingerprint" text survives;
  - the mismatch refusal's comparison and the needs-every-seat variant match spec §4 L9029-9055 verbatim.
- Forged-heir chain (J8 repro 2):
  - `create` exits 0, and the other kits' value for @3 is over the forged key;
  - dave's own kit values (@0-@2, printed over the forged @3) given to dave's own `verify --seeds D --keys P0 P1 P2` are refused with the wallet-half text at all three seats;
  - the existing row covers dave against the others' @3 value.

**Construction.**
- `render::seat_check_over` (render.rs L585-614): key half = SHA-256("mr1/sc-key" ‖ set id(8) ‖ i ‖ cc_i ‖ key_i)[:8]; wallet half = SHA-256("mr1/sc-wallet" ‖ set id ‖ i ‖ n ‖ each cc_j ‖ key_j)[:8].
- n is `keys.len()`, which is the card's seat count: `Seating.seats`, the card keys, and create's `seats` are all indexed by stored seat.
- Each key is read as chain code plus compressed key only, so depth and parent are ignored.
- I independently recomputed with Python `hashlib`, base58-decoding the tpubs:
  - the three spec vectors;
  - `m11_golden__member_oh_policy` (set id `decc250c…`, @0 `sc:429a-…-9f4d`, @1 `sc:6d3e-…-eae4`);
  - `m11_golden__verify_oh_seeds` and `m12_golden__export_oh_plates` (set id `646e3cdd…`, `sc:e284-…-3008`, `sc:5625-…-0896`).
  - All match, so the binary-regenerated snapshots are correct.
- The test helper `m11_common::sc_at` implements the construction apart from mr-codec. Every CLI re-pin and new row computes values with it from fixture keys.
- Ordering and seat kinds:
  - Out-of-order template (`OH_SWAPPED`, typed→stored {0:1, 1:0}): the kit notes' `:@0=` and `:@1=` values equal `sc_at` over the stored-order keys.
  - Hot seat (owner-heir, `--hot @0`, `--hot-child A:24`): bob's bag-sheet @0 value equals `verify --seeds A,B`'s "seed 1 → seat @0 (its child 24/0)" value, and alice's @1 value equals `verify`'s "plate 1 → seat @1" value.
  - A card-only seat equals the plate (existing row).
  - The no-fingerprint and `00000000` record seats are re-pinned in `jf6_items`.
- Computable where printed:
  - create's kit notes, bag sheet and upgrade sweep use every seat's xpub (`create.rs` builds `KitSeat.xpub = Some(..)` for every seat, the hot child included);
  - `KitCard::new`'s `None` is a codec-test constructor only;
  - runs missing a key print the "no seat check printed" line instead;
  - the `[0;8]` set ids are `Enumerated::filled_descriptor` (prints nothing) and the md1 sibling / M10a corpus.

**Former 20-hex values.**
- Probed `seatcheck::resolve` directly:
  - a former value with prefix `17df92c5` against two cards sharing it → `SeatCheckFormer`, not `SeatCheckSharedPrefix`;
  - the same prefix with a 32-hex value → `SeatCheckSharedPrefix`;
  - a former value naming no card → the spec's warning, run goes on;
  - a former value at a seat past the last → `SeatCheckFormer`.
- Usage errors and repeats come first.
- `leave_out` is true in `export` and `member --for-spend` only.
- Texts match §5c L12326-12345 verbatim.

**`export` endings.**
- "; or leave the value out…" only when every dropped candidate has a key-half difference (my probes: another wallet's values, and f's values with a foreign plate).
- Otherwise the forged-key ending (`jf7_r72_export_all_dropped_forged_key_ending`, both of the spec's configurations).
- Single candidate: §5c's per-half texts, with the key half adding leave-out.
- The drop count appears only when d > 0 and a candidate is left.

**Migration and other texts.**
These match the spec verbatim:
- the untied refusal (own-seed clause, re-print clause, HEIR_RECORD command);
- `verify`'s ending;
- the checklist step with `--seeds` and "given a key for every seat";
- the former-form refusal and warning;
- the §1a values note (a sealed heir's kit keeps the seat-key-lines note instead, probed).

**Leftover grep.**
- `crates/*/src`: no 20-hex form outside the former-form handling.
- Snapshots: every `sc:` is 8 groups.
- Manual: no old checklist step, no re-mint remedy.
- Only `synopses.txt` remains (N-2).

**RED (`139f4ef0`, built under `review-target-r72/red-target`).**
- 22 run: 0 passed, 22 failed.
- The 14 non-parser rows fail on their own assertion:
  - the one-key stub value;
  - the shared-prefix text;
  - the missing no-seat-check line;
  - the old untied, checklist, mismatch and fingerprint-less texts;
  - the old kit values;
  - the missing §1a note;
  - the bare "verify: passed";
  - the missing warning.
- The other 8 are M-2.

**Re-pins.**
- Asserts per changed test file (− removed / + added): `jf6_items` −31/+29, `jf7_importants` −17/+15, `m11_verify` −7/+12.
- Every removal was read:
  - each is a re-pin to the 32-hex value or to the spec's new text;
  - plus `jf7_importants`'s fingerprint-less device-record-route sub-case, whose spec text no longer has that route and which is now pinned by `jf7_r71_fingerprintless_plate_texts`;
  - plus N-1.
- `jf2_7`'s filter excludes the comparison step only.

**TRACE.**
- Script check: the Counts table's columns sum to each row and to the Total (2431 = 99 + 830 + 125 + 521 + 226 + 215 + 415); JF7 = 0 + 88 + 2 = 90.
- 22 names: each appears exactly once as `fn` and once as a row; no `jf7_r7[12]_` fn lacks a row.
- All 19 quoted spec lines (Lnnnn at `a18bc665`) contain their quote.
- E57's counts and descriptions agree with the binary and the tests.
- FOLLOWUPS status is updated consistently.

**Manual (toolkit `02f78448`).**
- Parsed with markdown-it over the paragraphs the commit touched: no double-backtick span ends in a backtick, and no bare `<x>`. Two hits were escaped `\<n\>` and a pre-existing line.
- Construction, vectors, refusal texts, drop/all-dropped texts, the former form, the checklist step and the §1a note match the binary.

**Gate, run once each.**
- `cargo nextest run --locked`: 3107 run, 3107 passed, 31 skipped.
- `cargo clippy --locked --all-targets -- -D warnings`: exit 0.
