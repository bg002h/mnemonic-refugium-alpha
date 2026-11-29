C=0 I=1 M=2 N=2

## Findings

**I1 (Important, pre-existing text; the r3 fold's errata rationale for leaving it is wrong): the `--passphrase` note in `common.rs` still tells `export` and `member --for-spend` users to give a "device record", and the errata justifies this incorrectly.**
- Text: "leave a seed that has one out and give its seat's mk1 plate or device record with `--keys`".
  - It lives at `crates/mr-cli/src/common.rs:1474`.
  - It is pinned at `crates/mr-cli/tests/jf3_items.rs:3032`.
- The note fires for every verb that rejects `--passphrase`. I ran the built binary:
  - `mr export mr1x --network testnet --passphrase 1=a` prints this note, exit 2.
  - `mr member mr1x ... --for-spend --passphrase 1=a` prints the same note, exit 2.
- Those two verbs are exactly the ones where a record is refused.
  - `crates/mr-codec/src/plates.rs:70-82`: `records_are_keys` is true only for Create, Upgrade, Decode and Verify.
  - `plates.rs:1886-1902`: `keys_for_card` returns `Error::RecordNotAKey` for `export` and `--for-spend`.
  - Plain `member` and `address` take a record only to confirm a seat.
  - So of the four verbs the note addresses, only `verify` takes a record as a key.
- This is the same false advice that r3 rated Important in the spend header, now one surface away.
- The new errata entry (`design/SPEC_ERRATA_mr_v0_1.md`, "E55 Review r3 fold", I1 paragraph) explains the note as: "That note also covers `create` and `upgrade`, which read records as keys".
  - That is wrong. The note's "leave a seed out and give …" advice is aimed at the four verbs that take no passphrase.
  - It is not aimed at `create` or `upgrade`, which take `--passphrase` and need no workaround.
  - r3's "Checked and fine" item made the same mistake.
- Fix options:
  - say "mk1 plate (in `verify`, also a device record)", as the manual already does at `45-mr.md:260`; or
  - make the note depend on the verb.
- Either way, re-pin `jf3_nit_passphrase_flag_in_read_verbs_is_explained` and correct the errata sentence.

**M1 (Minor): on a line that already carries plates (`NO_SEED_ON_LINE`), the clause is redundant at best. Read literally, following it is refused.**
- The constant is at `crates/mr-codec/src/export.rs:434`.
- I ran a probe on the `export_plates` OH fixture, whose spend line carries `--keys "@0=…" "@1=…"`:
  - The line as printed exits 0.
  - Appending `--keys "<plate 1>"` exits 1: "plate 2 and plate 3 carry the same key: the same key is given twice; drop one".
  - Appending `--keys "@1=<plate 1>"` exits 2: "`@1=` is given twice: bind each seat once".
- The heir's seat plate is already on that line, so "leave such a seed out" (that is, run the line as printed) is the whole of the correct action.
- The refusal text is clear and nothing unsafe happens, so this is Minor.
- Possible wording: "leave such a seed out: its seat's mk1 plate (on this line, or given with `--keys`) stands for it". The clause is still true for a seat the card keys (see "Checked and fine").

**M2 (Minor): the errata entry is accurate about the diff but not about the note it calls fine.**
- The "E55 Review r3 fold" I1 paragraph accurately lists the constants, rows, snapshots, the manual, and RED/GREEN.
- Its rationale sentence about `common.rs` is the false claim in I1 above.
- The M1 qualification of the r2 entry ("narrowed to 'mk1 plate' by the 'Review r3 fold' below") is accurate.

**N1 (Nit): manual reflow.** In toolkit `53f253b`, `docs/manual/src/40-cli-reference/45-mr.md:2151` now runs to about 95 columns ("`--keys`), or the recipe counts every plate as a signer``, or, on a line that gives no plate either, every seat"). The paragraph is otherwise wrapped at about 72 columns. It renders the same; it is cosmetic only.

**N2 (Nit): the narrowed assertion is slightly weaker than before.**
- In `crates/mr-cli/tests/pr43_journeys_r5.rs:1079`, `!h.replace("mk1 plate", "").contains("plate")` strips every "mk1 plate".
- A stray second clause that also said "mk1 plate" would now pass. The old strip phrase was specific enough to rule that out.
- It still catches the real regression it guards (the `NO_SEED_ON_LINE` "every plate" wording, or any other plate wording, leaking into the no-plate header). The exact `contains()` on the full clause above it pins the text anyway.

## Checked and fine
- **The clause is true for the line that has no plates (`NO_SEED_NO_PLATE_ON_LINE`).** I probed the `Fx::new(OH).fully_keyed()` export spend line, run as printed with the capitals filled in:
  - `+ --keys "<seat 1 mk1 plate>"` exits 0. The recipe changes `path @1` from "nothing you gave signs it" to "the devices of your plates sign it".
  - `+ --keys "@1=<plate>"` exits 0, with "seat @1: confirmed by the Pubkeys TLV, plate 1".
  - So an mk1 plate for the passphrased seed's seat is accepted by `member --for-spend` and lets the line run.
  - `export` accepts plates too (`export_plates`; `keys_for_card` passes `is_plate()` in every verb).
  - The passphrase only changes which xpub the plate carries, and `member` sees only the plate.
- **Every pinned copy of the old header text is updated.**
  - `git grep "or device record" 2c31e26` outside `design/` and `vendor/` finds only:
    - the unrelated `common.rs` note (I1) and its `jf3` pin;
    - the "unconfirmed: give their plates or device records" texts (`jf_items.rs:3945,3952`, vector `m10a_refuse_seat_unconfirmed.json:24`), which are a different message.
  - No vector under `crates/mr-codec/tests/vectors` carries the header.
  - The `#[ignore]`d rows in `m14_regtest.rs` and `m15_offline.rs` carry no pinned copy; the `m15` "device record" hits are fixture comments.
  - The new text is in both constants (`export.rs:429,434`, used at `:404,406`), the 4 test pins, the 3 snapshots and manual `45-mr.md:2150`.
- **RED is genuine.**
  - At `645d673`, `jf5_q3_no_seed_header_does_not_advise_a_passphrased_seed`, `r5_1_export_spend_line_no_seed_says_add_seeds` and `r5_1_export_no_seed_header_without_plates` fail.
  - `m12_golden` passes there (its snapshots move in GREEN). This matches "3 rows re-pinned, failing on the record clause".
- **Spec agreement.** `design/SPEC_refugium_mr1.md:9211-9218` is plate-only ("leave it out and give its seat's mk1 plate with `--keys`"), so the new header agrees with it. The header clause itself is still a *default*, not normative; FOLLOWUPS records that the spec thread is open.
- **TRACE and FOLLOWUPS.**
  - The new TRACE paragraph has 0 new rows and 3 re-pinned, which matches.
  - The FOLLOWUPS "Review r3 fold" bullet's RED and GREEN SHAs and its tallies match the r3 report header (0/1/1/0).

## What I ran
- Read `CLAUDE.md`, the r3 report, `git diff 3480ef7 2c31e26` and toolkit `git show 53f253b` in full.
- Greps across `crates/`, the vectors, the snapshots, the `m14`/`m15` rows, the spec and the manual for the old and new texts.
- Read `plates.rs` `records_are_keys` and `keys_for_card`, and `common.rs:1468-1476`.
- In a scratch clone at `/home/claude/review-r4-src` (not the repo), with `CARGO_TARGET_DIR=/home/claude/review-target-r4`, debug info off:
  - Two temporary probe tests on top of `2c31e26`, covering the fully keyed card plus a plate and the plates line plus a plate. Results as above.
  - `cargo test --locked -p mr-cli` at `2c31e26` for `jf3_items` (111), `jf5_items` (57), `jf_wrong_seed` (19), `m12_golden` (5) and `pr43_journeys_r5` (30): all passed, 0 failed.
  - The same binaries at `645d673`: `jf5_items` 56 passed / 1 failed; `pr43_journeys_r5` 28 passed / 2 failed; `m12_golden` 5 passed.
  - The built `mr` binary: `export … --passphrase` and `member … --for-spend --passphrase` (output quoted in I1).
- Afterwards I deleted the clone, the target dir and the logs. The repo tree was not edited (`git status` clean).
