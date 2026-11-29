Verdict: C0 I1 M5 N6

# Whole-diff review, JF7 round 7, r1, lens B (spec conformance, printed text, test integrity)

Scope: `git diff origin/master...HEAD` in mnemonic-refugium (merge base
`a18bc665`, head `4a84b306`, 126 files), and the toolkit manual
`docs/manual/src/40-cli-reference/45-mr.md` (head `23e90b9f`) against
`origin/master`. Built with `CARGO_TARGET_DIR=/home/claude/target-revB`.
Probes ran from a copy of the tree at `/home/claude/revB-probe` with one
extra test file (`zz_probe.rs`, never in the repo). Before this report I
read the earlier JF7 reviews and re-checks. The findings below are new,
except M3, which re-raises a folded Nit because this lens names its case.

## Critical

None.

## Important

### I1. On a `--no-fingerprints` card, the new R7-16 notes in a sealed or executor-mode heir's kit send the heir to a card and plates the kit does not hold

- **Where:** `crates/mr-codec/src/kits.rs` L2178-2203 (`kit_notes`, the NOFP block, about L2190). The block's condition is `!card.fingerprints && holds_seed && Role::Cosigner | Role::Heir`, and it does not check the heir's card mode (`closed`, L2119).
- **Repro:** `create --template-preset owner-heir --delta-blocks 52560 --role alice=creator:A --role bob=heir:B --seeds A,B --no-fingerprints` on testnet, the test fixtures' seeds and records. Run it twice: once with `--heir-card bob=sealed` (the default) and once with `--heir-card bob=executor:carol --role carol=helper`.
  - **Sealed.** bob's kit reads "sealed in a tamper-evident bag: the card, the mk1 plates above …". The bag label says "open it only to recover this set's funds". Yet the kit's notes, outside the bag, say:
    - "your own seat is confirmed only by your device record: … give it to `mr verify` with `--keys`, beside this kit's mk1 plates";
    - "your check: `mr verify MR1_CARD --network testnet --seeds "THEIR_OWN_SEED" --keys THEIR_KIT_MK1_PLATES "THEIR_DEVICE_RECORD"`".

    That check can only be run by opening the bag.
  - **Executor.** bob's kit reads "mk1 plates: none", "card: none (the card and the mk1 plates are with executor carol)". The same two notes still name "this kit's mk1 plates" and a `mr verify MR1_CARD … THEIR_KIT_MK1_PLATES` check. The kit holds neither.
- **Why Important:**
  - The sealed heir is told to run a routine check that breaks the seal. The tamper evidence is the bag's whole point, and its own label forbids this.
  - The executor case asks for inputs that do not exist.
  - A sealed or executor heir's kit check is the `--seat-lines` run on its seat-key lines (spec §5c *Heir card modes*), and that run needs neither card nor plates.
- **Test integrity:** row `jf7_r7_r2_7_the_heirs_kit_carries_the_device_record_check` builds the default (sealed) heir and pins this text, so the row asserts the defect.
- **Expected:** print the R7-16 notes only in an open heir's kit and in a co-signer's kit (`!closed`, and not executor). In a closed kit, either say nothing or point to the `--seat-lines` check that kit already has.
- **Fix:**
  - Gate the push on `!closed` and on a mode that holds the card.
  - Re-point `jf7_r7_r2_7` at `--heir-card bob=open`, and add a row asserting that a sealed or executor heir's kit lacks both notes.

## Minor

### M1. The J1 N-3 fix keeps a false clause in the swapped-id branch

- **Where:** `crates/mr-cli/src/verify.rs` L578 and L591.
- **Repro:** `mr verify CARD --set-id <the card's digest>`. It prints "the set id is S, not D: this card is not that set; D is this card's digest, not its set id: give it with `--digest`". The digest form is the same: "… this is not that engraving; S is this card's set id, not its digest: give it with `--set-id`".
- **Expected vs actual:** in this branch the card *is* that set (and that engraving). The appended clause contradicts the head the run still prints. This lens's rule is that each printed text is true in every branch that prints it. The FIXLIST item is the user being told "not that set" of their own card.
- **Fix:** when `swapped` holds, drop ": this card is not that set" (and ": this is not that engraving"), e.g. "the set id is S, not D: D is this card's digest, not its set id: give it with `--digest`". Pin the absence in `jf7_n_j1n3_…`.

### M2. The R7-19 warnings fire when the card itself proves the passphrase-less parent is seed L

- **Where:** `crates/mr-cli/src/verify/parentage.rs` L365-380 and `crates/mr-cli/src/create/hotrun.rs` L740-757.
- **Evidence (code reading, not run):**
  - Seed-mode `create`'s twin, `create/sibling.rs` L1444-1484, warns only for a seed that "fills no seat of this card" (`if fills { continue; }`). Both new arms lack that gate.
  - In the parentage form, `seats_l` (L345-358) has already refused unless every seat of letter L on *this* card carries `pfp`. So when the parent fills a seat here, the card confirms seed L as given, with no passphrase.
  - In `hotrun`, `parent_fp_check` has likewise refused any seat of this card whose letter is L and whose fingerprint differs from `--hot-parent-fp`. Its own comment (`hotrecord.rs` L399-401) says a given card's seat of letter L "may be another seed of that letter (a co-signer's card)".
  - In exactly that case the new warning says "its passphrase is missing … give seed L with its passphrase" (and in `create`, "derive the child from seed L with its passphrase and mint again").
- **Expected vs actual:** the warning should not appear when this card holds a seat of letter L whose real fingerprint equals the parent's. As built, a user whose seed has no passphrase is told to add one.
- **Fix:**
  - Skip both arms when the parent fills, or equals by fingerprint, a seat of letter L on this card, as `sibling.rs` does.
  - Add a row: a co-signer's given card whose seat of letter L carries another seed's fingerprint, while the parent fills its own seat on this card. Expect no warning.

### M3. "compare this seat check" is printed where no seat check is printed (re-raise of whole-diff r1 N-3)

- **Where:** `crates/mr-codec/src/seating.rs` L1384-1397 (`confirmation_report`), both untied arms.
- **Evidence:** `sc_tail` gives "" when some seat has no key (an `export` with a missing seat, or an undecided group). The line then reads "seat @1: filled by plate 2 (fingerprint-disputed: compare this seat check with the seat holder's)", or the "… compare this seat check with the seat holder's before any deposit" form, with no value on it. The "no seat check printed" note goes to stderr only. `export` prints the line to stdout, which an heir saves with `> FILE` (cf. R7-15).
- **History:** E57 kept this as spec-verbatim (spec-thread item 4).
- **Why it still matters:** this lens names the case. In the heir file, the instruction points at a value that is nowhere in the file.
- **Fix, while the spec thread decides:** when `checks` is `None`, end the parenthesis "…: a seat check needs every seat's key; compare it with the seat holder's once every seat has one". Or push the spec thread to word the no-value variant.

### M4. The manual does not mirror two changed `--keys` texts (re-check r2 N-2) and paraphrases a third (J7 N-1)

- **Where:** `crates/mr-codec/src/plates.rs` L540-558, against `45-mr.md`.
- **The two unmirrored texts:**
  - "this value is 8 hex digits, a fingerprint on its own (not echoed): `--keys` takes mk1 plates or `[fingerprint/path]xpub` records, with the fingerprint inside the brackets";
  - the lone-word tail "…; if it is a stray group of an mk1 plate, give the whole plate, in quotes".

  Neither appears in the chapter (`grep "fingerprint on its own"` and `grep "stray group"` both give 0). L65 says only "refused by itself (as seed words, …)".
- **The paraphrase:** the J7 N-1 note ("`verify`'s card form takes no passphrase; its parentage form (`--hot-record`) takes …", `common.rs` L1843) appears only as "the note that the card form takes no passphrase" (manual L~2420).
- **Rule:** CLAUDE.md requires every changed printed text in lockstep.
- **Fix:** quote all three texts in the `--keys` and `verify` rows.

### M5. `FAULT_CUT` is false for a whole seat-key line of a `--no-fingerprints` card, given where no card supplies `00000000`

- **Where:** `crates/mr-codec/src/seatkey.rs` L185, and its reach through `crates/mr-cli/src/seat.rs` L250-252 (`read_typed`) and `keys::read_as` (`card_fps = None`).
- **Evidence:**
  - A `--no-fingerprints` card prints its seat-key lines without ", fingerprint …" (probe: "seat key: seat @1 (letter B): origin path m/270028'/1'/1', xpub tpub…").
  - Given whole to `create` or `upgrade` without `--no-fingerprints`, or to any run with no card, such a line is refused: "this line has no fingerprint: copy the whole line, which ends `, fingerprint` and 8 hex digits …".
  - The user already copied the whole line, and it has no such ending. The cause is the missing `--no-fingerprints` (or the line's card), and the text sends the user looking for characters that do not exist.
- **Fix:** add "; a card made with `--no-fingerprints` prints its lines without one: give `--no-fingerprints` to `create`/`upgrade`, or read it with that card" to `FAULT_CUT`, or give that branch its own text. Mirror the change in the manual (L2409).

## Nit

- **N1.** `crates/mr-codec/src/error.rs` L3635: the missing-hot-seat refusal ("its parent seed, if it has no passphrase (`member` takes none)") is also printed by `verify` and `address`. There the verb named is not the one that ran. "(`mr` takes none here)" would be true in each.
- **N2.** `crates/mr-codec/src/kits.rs` L923: `seat_checks` was inserted below `covered`'s doc comment ("The seats a role's seeds cover …"). Rustdoc now joins both comments on `seat_checks`, and `covered` has none. This is the same pattern as nits re-check r2 N1.
- **N3.** `crates/mr-cli/src/export.rs` L2314-2315: `#[allow(clippy::too_many_arguments)]` appears twice on `seatings`.
- **N4.** `crates/mr-codec/src/plates.rs` L658-672 (R7-10): the "character N (counting `mk1`)" place is counted after `split_mk1_strings` drops separators. A plate engraved in groups is counted without its spaces and hyphens, and the text does not say so, while the mr1 length texts do ("separators not counted"). Suggested addition: "(counting `mk1`, not counting spaces or hyphens)".
- **N5.** `crates/mr-cli/src/keys.rs` L482-488: `last_string_verifies` is documented as "already verifies", but `decode_string(p).is_ok()` is also true for a string mk-codec corrects. Harmless in practice (a cut string seldom corrects), but either the doc or the test (`corrections_applied == 0`) should change to match the other.
- **N6.** `HEIR_FALLBACK` (`verify.rs`) and `untied_refusal` (`seat.rs`) print `mr verify MR1_CARD --seeds KIT_SEEDS --keys KIT_PLATES "HEIR_RECORD"` with no `--network`. Every other printed command carries it, and on a test-network card the bare form runs as mainnet. This is spec-verbatim (§5c L12271-12290), so it is a spec-thread item rather than a code change.

## Verified (no finding)

- **FIXLIST-r7 coverage.**
  - R7-1 to R7-22 each have code that addresses the stated repro. The first three in E57's record:
    - R7-2 is built as spec PR 59's wallet-specific seat check.
    - R7-21 narrows the spec's clause, recorded as an owner choice and spec-thread item.
    - R7-22 refuses with exit 2.
  - Nits each have a fix or a recorded reason in E57's table.
  - Spot-read against code:
    - R7-6 `last_string_verifies`;
    - R7-8 `CutFp::{Printed, Keyed}`;
    - R7-12 `off_seat_note`;
    - R7-13 `off_path_bindings` before seating;
    - R7-14 `seed_plate_notes`;
    - R7-15 selection by `earlier_note_seats`;
    - R7-17 `unit_lines_numbered`;
    - R7-18 `typed_path_plates`;
    - R7-20 `hot_rederive`;
    - R7-22 `parse_index`.
- **Spec PR 58.**
  - `over_93_tail` and `under_13_tail` match spec L8564-8585 verbatim.
  - <N> comes from `strip_separators`; `mr1-` gives N = 3; a lone `mr1` keeps "is `mr1` alone" in both readers and `repair` (`lone_mr1`, exit 2 in `repair`).
  - `repair` keeps "`mr repair` cannot correct it".
  - The tails are added in `read_card_any_network` (every reader) and `repair.rs`.
  - Codec vector `m10a_kit_vec_card_length` exists with 3 cases, plus its manifest entry and TRACE row; it passes.
- **Seat-check construction.** `render::seat_check_over`'s key and wallet halves match the manual and E57 text (domain tags, set id, seat byte, seat count, keys in seat order). `seatcheck::key_half` = `[3..22]` is the first 16 hex digits with their hyphens. Values are lowercased before comparison.
- **Conventions.**
  - No heredoc, `$()` or `<…>` in any newly printed command (checked by grep of the added backticked `mr`/`mk`/`md` forms).
  - No secret is echoed: placeholders and values are "(not echoed)", and `PlateCharacter` never shows the character.
  - The m13a bans hold in new non-test code: the only hits were `expect` in `corpus_m3.rs`, corpus code.
  - Both new `Error` variants (`PlateCharacter`, `SeatCheckFormer`) are in `m9_guard` `every_error`.
- **TRACE.**
  - Every new test fn (100, plus 1 rename) has a TRACE row of the same name. No TRACE row in the JF7 section lacks a fn.
  - The renamed `jf6_s50_1_fingerprinted_card_has_no_seat_check_step` is gone from both test code and TRACE.
  - The counts table, re-summed by script, holds: each row's columns sum to its Rows, the columns sum to the Total 2,441, and JF7 is 100.
  - No `#[ignore]` was added.
- **Runs.**
  - `cargo test --locked -p mr-cli --test jf7_items --test jf7_importants --test jf7_nits --test jf7_s58 --test jf7_spec59`: 96 passed, 0 failed.
  - `-p mr-codec --test m10a_kits --test jf7_r72 --test m9_guard`: all passed.
  - nextest is not installed in this container, so these used `cargo test`.
- **Manual.** It mirrors: the PR 58 tails; the placeholder list and text; R7-10, R7-12, R7-13, R7-14, R7-16, R7-17, R7-18 and R7-20 texts; the 32-hex seat check, its halves and its vectors; the former-form refusal; the candidate-drop texts; the R7-5 qualifications; the J1 N-1 spend-line `--seat-check`; the J1 N-3 swap texts; the `--index` range.
