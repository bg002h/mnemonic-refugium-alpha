# JF7 whole-round review r1 fold

Inputs: `whole-diff-mr-JF7-round-r1-A.md` (C0 I1 M1 N4) and
`whole-diff-mr-JF7-round-r1-B.md` (C0 I1 M5 N6), persisted at `8bed1b65`.
The coordinator's rulings are folded as given. Errata E57 "Whole-round review r1
fold" has the full table.

## Commits

Refugium (`jf7-importants`, on `8bed1b65`):

| sha | what |
|---|---|
| `f2ed8999` | RED: 13 `jf7_rr_` rows (`crates/mr-cli/tests/jf7_rr.rs`); `jf7_r7_r2_7` re-pointed at `--heir-card bob=open` |
| `65ea7852` | GREEN, with the gate output in its message |
| `b88cd617` | docs: TRACE rows and counts, E57 subsection, FOLLOWUPS |
| `c776f071` | FOLLOWUPS: the wrong-seed refusal's mint line (A M-1's twin, not ruled) |
| this report's commit | the report |

Toolkit (`jf7-importants`, on `23e90b9f`): `212d614d`, the manual
`45-mr.md` in lockstep. `make lint` with `MR_BIN` = this branch's build:
exit 0, `[lint] OK`.

## Gate and Core

- `mr-gate` at `c776f071` (the code is the same as at GREEN):
  - fmt 0, doctest 0, clippy 0, rustdoc 0, vendor 0;
  - nextest: 3130 run, 3130 passed, 31 skipped.
- Core rows, `scripts/regtest-spend/run.sh …bitcoind-31.1/bin`: exit 0;
  31 run, 31 passed, 0 skipped.
- TRACE rows by exact name (`-E 'test(=…) | …'`, the 13 `jf7_rr_` names):
  13 run, 13 passed. The 13 test fn names and the 13 TRACE names are
  identical (diffed).
- Counts table re-summed by script:
  - each row's columns sum to its Rows, and the columns sum to the Total;
  - JF7 100 to 113, the Total 2,441 to 2,454 (P 840 to 853).
- Vectors: `mr vectors --out` and `diff -r`. Only
  `m10a_refuse_record_supplies_no_key.json` differs (the A M-1 text), and
  it was copied in. No snapshot changed.
- No new `Error` variant, so `m9_guard` is unchanged.
- m13a bans: a grep of the added `crates/*/src` lines finds none.

## RED evidence

Run: `cargo nextest run --no-fail-fast -p mr-cli --test jf7_rr` at
`f2ed8999`. Result: 13 run, 0 passed, 13 failed. Each row failed at its
own assertion:

| Row | Failed at | Observed |
|---|---|---|
| `jf7_rr_a_i1_against_forged_md1_on_partly_keyed_card_is_qualified` | `assert_eq!(last_line, FP_ONLY_12)` | bare `verify: passed` |
| `jf7_rr_a_i1_against_honest_md1_on_partly_keyed_card_is_qualified` | the same | bare `verify: passed` |
| `jf7_rr_a_n3_parentage_form_warns_the_against_qualification` | the warning assert | no template-only warning |
| `jf7_rr_b_i1_sealed_heir_kit_never_sends_the_heir_into_the_bag` | `!notes.contains("MR1_CARD")` | the card-form check in the notes |
| `jf7_rr_b_i1_executor_heir_kit_names_no_plates_it_lacks` | `!contains("THEIR_KIT_MK1_PLATES")` | the card-form check |
| `jf7_rr_b_m1_swapped_ids_never_say_not_that_card` | the new-text assert | "this card is not that set; …" |
| `jf7_rr_b_m2_parentage_form_no_passphrase_warning_when_this_card_proves_the_parent` | `!contains("its passphrase is missing")` | the warning |
| `jf7_rr_b_m2_hot_record_no_passphrase_warning_when_this_card_proves_the_parent` | the same | the warning |
| `jf7_rr_b_m5_cut_line_text_names_no_fingerprints_cards` | the `--no-fingerprints` clause assert | the old `FAULT_CUT` |
| `jf7_rr_a_m1_missing_seat_mint_line_says_compare_first` | `!contains("or mint it from the record: \`mk encode")` | the bare mint line |
| `jf7_rr_a_n4_member_address_refuse_a_record_with_the_seeds_fingerprint_and_another_key` | `code(&o, 1)` | exit 0 (the record was ignored) |
| `jf7_rr_b_n1_missing_hot_seat_names_no_other_verb` | the new-text assert | "(`member` takes none)" |
| `jf7_rr_b_n4_bad_character_place_says_separators_are_not_counted` | the new-text assert | "(counting `mk1`)" |

`jf7_r7_r2_7_the_heirs_kit_carries_the_device_record_check` was re-pointed
at an open heir. It passes before and after the change; the defect is
pinned by the two `jf7_rr_b_i1_` rows.

## Findings and changes

### Importants

**A I-1.** `verify --against` on a partly keyed card passed a forged md1
with a bare "verify: passed".
- Change: `Compared::qualification` drops `self.by_xpub > 0 ||`, so the
  fingerprint-only seats are named whenever there are any.
- The honest md1 gets the same line. No existing row pinned it bare, so
  nothing was re-pinned; the new honest row pins it.
- This diverges from spec L18087-18096. Spec-thread item 1.

**B I1.** A sealed or executor-mode heir's kit sent the heir to the card
and plates it lacks.
- Change: on a `--no-fingerprints` card, the R7-16 notes print only for a
  holder with the card and plates loose: a co-signer and an open heir.
- A closed heir's kit gets one note instead, built by
  `closed_own_seat_note`. It names the cardless `--seat-lines` run, and
  for a seed with a passphrase it says to compare the xpub the signer
  shows with the line.
  - Sealed: "checked without opening the bag".
  - Executor: "checked without the card and the mk1 plates, which are with
    executor <x>".
  - Neither names MR1_CARD, THEIR_KIT_MK1_PLATES, THEIR_DEVICE_RECORD or
    "this kit's mk1 plates".
- Spec-thread item 2.

### Minors

**B M1.** The swapped-id branch called the user's own card "not that set".
- Change: the swapped branch names the value as this card's other id only.
- `jf7_n_j1n3_swapped_set_id_and_digest_are_named` re-pinned.

**B M2.** The R7-19 warnings fired when this card proves the parent.
- Reproduced first, in both forms:
  - template `wsh(or_d(pk(@0),and_v(v:multi(2,@1,@2),after(1260000))))`;
  - hot @0 is a child of seed A, and seed A also fills @1;
  - a given card's seat of letter A is seed A with a passphrase.
- Real. Fixed:
  - `parentage.rs` skips the warning when `fills(&parent)`;
  - `hotrun.rs` skips it when a seat of this card of letter L carries
    `--hot-parent-fp`.

**B M3.** Left with the spec thread, as ruled.

**B M4.** Manual: quotes the 8-hex `--keys` text, the lone-word text with
its stray-group tail, and the J7 N-1 note, all verbatim.

**B M5.** `FAULT_CUT` was false for a whole line of a `--no-fingerprints`
card.
- Change: the text keeps its lead and adds the `--no-fingerprints` case
  and both routes:
  - a run on that card (its `CutFp::Printed(00000000)`);
  - `create` or `upgrade` with `--no-fingerprints` (`read_no_fingerprints`).

**A M-1.** The missing-seat refusal printed a ready `mk encode` line built
from an unverified record.
- The line already uses the card's declared fingerprint (`mint_for_xpub`,
  `seat_fp`), so "print only with the card's declared fingerprint" would
  change nothing.
- The smaller true change was taken: the line now follows ", or, once its
  seat check matches the seat holder's (a plate minted from a record is
  only filled: nothing on this card ties its key to this wallet), mint it
  from the record: …".
- Vector regenerated.

### Nits

- **A N-1:** the `seat::card_fingerprints` doc comment reworded.
- **A N-2 / B N3:** the duplicate `#[allow]` removed.
- **A N-3:** `run_parentage` prints the `--against` qualification as a
  warning.
- **A N-4:** `member` and `address` now refuse a record that:
  - is at a seat a seed fills;
  - carries that seed's fingerprint;
  - holds another xpub;
  - confirms no seat.

  The refusal is `Error::SeedPlateDisagree` with `same_fp`, verify's text,
  raised in `Seater::finish` beside `fingerprint_differs`, which is the
  `jf7_n_c_a_*` machinery. The recovery verbs are excluded because they
  take no record.

  Scope: `Filler::Seed` only. The hot child's seat is filed as
  `mr-record-at-hot-seat-same-fp-other-key`.
- **B N1:** "(`mr` takes none here)". `jf4_13a_…` and `jf7_r7_20_…`
  re-pinned.
- **B N2:** the doc comments are back above their own functions.
- **B N4:** "(counting `mk1`, not counting spaces or hyphens)".
  `jf7_r7_10_…` re-pinned.
- **B N5:** the doc now says "decodes", and that a corrected string is
  refused later by `check_plate_strings`. No test change.
- **B N6:** spec-verbatim, so not changed. Spec-thread item 3.

## Spec reading: B I1

- §7 `verify` (L17880-17881) says a sealed or executor-mode heir's kit
  "names the cardless `--seat-lines` run instead".
- §5c *Heir card modes* and §6 say that run reads no card and is made
  "without opening the bag". For a passphrase seed, §5c says to compare
  the signer's xpub with the line.
- §6 assigns the card-form device-record check to "each co-signer, and
  each heir whose card is open".
- "Seat checks for all" (§5c) puts a sealed heir's `--seat-check` values
  on the bag sheet, which the build already does. It gives an
  executor-mode heir's kit none. So nothing was added to the sheet.
- The device-record check is not put on the sheet either. After opening,
  the heir's route is `verify --digest` and then `export`, which takes
  plates and no record.

## Spec-thread items (E57)

1. §7 `verify` L18087-18096: drop "When no seat was compared by xpub"
   (A I-1). The parentage form's warning (A N-3) is unspecified.
2. §7 `verify` L17880-17881 and §5c: the text of the closed heir's
   own-seat note on a `--no-fingerprints` card (B I1).
3. §5c L12271-12290: `HEIR_FALLBACK`'s and the untied refusal's command
   lacks `--network` (B N6).
4. A M-1's text and A N-4's refusal in `member`/`address` have no spec
   text; both are build readings.

## Not done

- **The twin of A M-1:** the wrong-seed refusal's ", or mint it: `mk encode
  …`" (`seating.rs` ~L3872, `error.rs` ~L3764) has the same shape. It was
  not in the ruling and is unchanged.
  - Filed as `mr-mint-line-after-fingerprint-mismatch-from-unverified-key`,
    owning phase JF7, so it is due before JF7 closes.
  - By reading, not run.
- **A N-4 at a hot child's seat:** not covered. Filed as
  `mr-record-at-hot-seat-same-fp-other-key` (owner none). By reading.
- **E57 does not cite the toolkit sha** (`212d614d`). This report and the
  toolkit commit carry it.
- **No independent re-check of this fold** has been run.
