# Whole-diff adversarial review: spec PR 31 build (heir card modes, `verify --seat-lines`)

Reviewer: independent whole-diff reviewer (read-only). Worktree `/home/claude/refugium-pr31`, branch `pr31-build`.
Scope: `git diff 7b70fbfe3 e49abf6e8` (RED `bdea5db18`, GREEN `77de11c64`, log `e49abf6e8`), the merge `f2345987d` where it touches PR 31 code, the coordinator's post-merge fix `46bf73e38`, and the toolkit manual commit `e0d69fb` (`docs/manual/src/40-cli-reference/45-mr.md`).
Spec: `design/SPEC_refugium_mr1.md`. Line numbers are given as HEAD (post-merge) and, where the TRACE cites them, at `384a9a1`.

## What was run

- `cargo test --locked --workspace --no-fail-fast` at HEAD `46bf73e38` (target `/home/claude/refugium-review/target`, opt-level 2, no `--release`): **2,223 passed, 0 failed, 31 ignored**, 111 test binaries. (nextest is not installed on this box, so `cargo test` was used.)
- An earlier run at `f2345987d` (before `46bf73e38`) failed one test, `pe_create_height_table_output_unchanged`. The PE snapshot `pe__create_height8_out.txt` still had the old checklist line "each heir and co-signer runs …". `46bf73e38` changes that one line and documents the change in the `pe_items.rs` header. I checked that only that line differs and that the snapshot still guards the sweep output. **Resolved.**
- `cargo fmt --check`: clean. `cargo clippy --locked --all-targets -- -D warnings`: clean.
- The `mr` binary, probed by hand:
  - I computed real BIP-32 xpubs for the standard BIP-39 vectors with a scratch Python script (`/home/claude/refugium-review/scratch/bip32.py`).
  - `create` ran with sealed, executor and open heirs, and with a `00000000` record.
  - `verify --seat-lines` ran with these inputs:
    - the right seed, a seed of the wrong letter, and an extra seed;
    - a changed xpub, fingerprint or path;
    - a zero fingerprint and no fingerprint;
    - coin type and network mismatches;
    - CRLF line endings, tab indents, duplicate lines and a trailing dot;
    - the prefix with nothing after it;
    - an out-of-range seat, a letter Q and a lower-case letter;
    - the hot-seat and typed-numbering forms, and malformed hot and typed text;
    - a card, `--keys`, `--digest`, `--set-id` or `--against` given with it;
    - no `--seeds`, and no `--network`.
- The 22 TRACE quotes were checked against `384a9a1:design/SPEC_refugium_mr1.md` at their cited lines: all 22 match. Row counts were recounted: 24 rows (P 5, W 1, O 13, F 4, A 1), and the per-phase deltas M10a +2, M11 +8, M13a +13, M13b +1 agree. With PE the post-merge Total is 1,723, and that agrees too. Every row name is a real test.
- The single-writer scan (`m13a_fold_r5.rs`):
  - The diff adds no write path. The one new I/O is `std::fs::read_to_string` in `verify.rs` (a read).
  - No banned spelling is respelled.
  - The bag and sheet lines go through `Report::line`.
  - The secret-notes routing in `kitrun.rs` is unchanged. The re-mint sheet holds no secret.

## Build impact checklist (status entry, spec ~L3465 at HEAD)

1. `--heir-card` on `create` and `upgrade`: **built**.
   - It is checked right after the `--role` parse and before `sibling::read_all` and any stdin question. This matches §7 "Order of the run".
   - The five refusals fire in order, each check over every value before the next, naming the value by position and never quoting it.
2. Kit listing and notes per mode: **built**.
   - The bag line, its label and the sheet. The re-mint lines leave the notes of sealed and executor-mode heirs.
   - The privacy line per mode. The seat-key lines come after "read by `mr`".
   - The executor note in the heir's kit and the helper's per-heir line. The creator's bag-serial line.
   - The Kit plates listing and the total leave out the executor-mode heir. The hot-plate line leaves out a kit without the plate.
   - §1a's three wordings. One gap, M-1 below.
3. The hot-child warning: **built** (shared by `create` and `upgrade` through `build_kits`).
4. `verify --seat-lines`: **built** (`mr_codec::seatkey`, `verify::run_seat_lines`).
5. The checklist's heir lines, the passphrase clause, the digest parenthetical and the typed-letter print: **built**. Reading caveat in M-2.
6. The move and history line, and `upgrade`'s md1-copy line: **built**.
7. Tests: every item listed is present (`crates/mr-cli/tests/pr31_heir_cards.rs`, `crates/mr-codec/tests/pr31_seatkey.rs`).
8. Manual `45-mr.md`: **in lockstep**.
   - Synopsis `[mr1]...` and the seat-line synopsis line.
   - The `--seat-lines` and `--heir-card` rows match `mr verify --help` and `mr create --help` byte for byte.
   - The "Heir card modes" subsection and the `upgrade` md1-copy paragraph.
   - The rewrap of the triple-backtick span is correct inline-code Markdown.

Quoted prints I checked byte for byte against the spec:

- the bag label (DIGEST filled in, logged as a default);
- the creator's serial line;
- the executor's two lines, and the helper's line;
- the sealed and executor privacy lines;
- §1a's sealed and seat-key wordings;
- the seat-key line format;
- the hot warning;
- the `--no-fingerprints` heir clause;
- both checklist lines and the passphrase clause;
- the typed-letter command;
- the move line;
- the five refusal texts;
- "`--seat-lines` reads no card: give it with `--seeds` alone";
- "seat @<i>: seed <n> derives another xpub: …";
- "seat @<i>, letter <L>: no given seed has this letter";
- "no seat-key line given".

All match.

On secrets and privacy, I found no leak:

- No new Error variant or Debug derive carries a seed, words, entropy, an xpriv or a passphrase. `SeatKeyLine` holds only public data.
- A sealed or executor-mode heir's kit carries outside the bag only the every-kit lines (set id, digest, network, the first-receivable line, letters and origin paths, "read by `mr`"), the block table, row and hot notes, and the seat-key lines of its own seats. None of these carries another seat's xpub, the card or an md1.
- Typed words are echoed through the pre-existing seed-print channel ("seed n read as …"). That is not a regression.

On `verify --seat-lines` and false passes, I found none:

- A seed passes a line only if it derives the line's public key and chain code at the line's origin path.
- A fingerprint on a line narrows the candidates first. `00000000` is treated as no fingerprint.
- The xpub's network and the path's coin type are refused when they differ from `--network`.
- A missing seed of a line's letter fails. So does a given seed that matches no line.
- A line from another heir's kit fails on its letter.
- Malformed input is named by line number and never quoted.
- No input I tried caused a panic: indexing is on char boundaries, and `cands[0]` is guarded.

## Critical

None.

## Important

None.

The one gate failure found, `pe_create_height_table_output_unchanged` failing after merge `f2345987d`, is fixed by `46bf73e38` and verified green, as described above.

## Minor

**M-1. §1a's "card counts" test uses the card-wide fingerprint flag, not the fingerprint of the kit's own seats.**

- Where: `crates/mr-codec/src/kits.rs:1748` (`card_counts = !filled.is_empty() && (card.fingerprints || … keyed)`).
- Spec: §1a, HEAD L3845 (`384a9a1` L3806-L3807): "The card counts here only when it carries a fingerprint, or a Pubkeys TLV xpub, of a seat the kit's seeds fill (r113 M-4)". Status-entry test item: "no note in an open or creator kit whose card does not count".
- Failure scenario (reproduced):
  - Run `create` with fingerprints on, seat @2's key given as `[00000000/499'/1'/2']tpub…`, `--role bob=heir:I`.
  - The role table shows "@2 … fingerprint 00000000", and the card has no Pubkeys TLV entry for @2. The card therefore gives bob no offline test.
  - Yet bob's `--heir-card bob=open` kit prints "this kit's card lets a thief of this kit test passphrase guesses offline: …".
  - In sealed mode it prints "this kit's card (in the bag) and seat-key lines let …" where the spec wants the seat-key-only wording.
- The error is on the safe side (an extra warning), but it contradicts the spec's rule. `pr31_create_passphrase_note_card_not_counting` covers only `--no-fingerprints`.
- Fix: test `card.seats[i].fingerprint` for a nonzero value on the filled seats, and add that case to the row.

**M-2. The passphrase clause is all-or-nothing over a seed's holders.**

- Where: `crates/mr-cli/src/create.rs:2679` (`closed_holder: held_only_by_closed_heirs(…, true)`), used at `crates/mr-codec/src/guard.rs:2408`.
- Spec: §6, HEAD L9728 (`384a9a1` L9606-L9609): "(for a holder whose card is sealed or with an executor, 'its holder compares the xpub their signer shows at each seat-key line's origin path with that line')". The spec's condition is per holder.
- Failure scenario:
  - A passphrase seed C is listed by `bob=heir:C` (sealed by default) and by `dave=cosigner:C`.
  - `closed_holder` is false, so the one step ends "its holder runs `mr verify MR1_CARD … --keys THEIR_KIT_MK1_PLATES_AND_DEVICE_RECORD` at their kit".
  - bob holds no loose card and must not open the bag, so he is given a command he cannot run, and no seat-key instruction.
- FOLLOWUPS default (5) records the "held only by" reading. That reading is narrower than the spec's wording, and the mixed case is not logged as a choice.
- Fix: print both clauses when the holders are mixed, or log the mixed case explicitly for the spec thread.

**M-3. Spec gap, build faithful: an heir whose role lists a bundle-only seed cannot pass `verify --seat-lines`.**

- Where: `crates/mr-codec/src/seatkey.rs` `check` (the `SeatLineSeedUnused` refusal).
- Spec: §7 `verify`, HEAD L12045 ("…and on a given seed that agrees with no line"). The checklist tells each such heir to give `--seeds THEIR_OWN_SEED`.
- Failure scenario (reproduced): `--role bob=heir:I,P --bundle-account P:84:0`.
  - bob's sealed kit holds ms1 plates for I and P, and gets one seat-key line, for I.
  - `mr verify --network testnet --seeds "<I>,<P>" --seat-lines "<line>"` fails "seed 2 agrees with no seat-key line: a wrong seed or passphrase, or another kit's seed".
  - Seed P is right. It simply fills no seat.
  - The heir is told their kit is wrong. If they leave P out, P goes unchecked.
- The build follows the spec's text, so this should go to the spec thread (a FOLLOWUPS item): exempt bundle-list seeds, or have the checklist say to give only the seeds that fill seats.

**M-4. Spec gap, build faithful: an executor-mode heir's kit still says "this kit must hold the engraving with this digest".**

- Where: `crates/mr-codec/src/kits.rs:1731`.
- Spec: §3's digest kit line (HEAD ~L5040-L5043) was not amended by PR 31. §7's own note at `384a9a1` L13178 says an executor-mode heir's kit holds no card.
- Failure scenario: bob's executor-mode kit notes say it must hold the engraving with digest D, while the listing says "card: none (…with executor carol)". An heir checking the kit against its notes finds a "missing" card.
- This should go to the spec thread. A wording such as "…: the card with this digest is with executor <helper>" would fix it.

## Nit

**N-1.** `seatkey::parse_one` (`crates/mr-codec/src/seatkey.rs:80`) does not tie the seat number to anything.
- A line edited from `@2` to `@0` passes and prints "seed 1 → seat @0 (agrees with its seat-key line)".
- The free text of a hot line ("hot child … of seed …") is not validated either.
- The seed check stays sound. A cheap consistency check would be: on a convention path, last index mod 32 == seat.

**N-2.** The hot-child warning reads "without opening the bag" for an executor-mode heir too, who has no bag.
- Where: `crates/mr-codec/src/kits.rs:1290`.
- This is the spec's quoted text (§5c), so it is a spec wording nit.

**N-3.** The digest-line parenthetical prints a bare "§5c" (`crates/mr-codec/src/guard.rs:2332`). Other prints say "(spec §1a)" or "(spec §5c …)". The bare form is lifted from spec prose.

**N-4.** "sealed in a tamper-evident bag: the card, the mk1 plates above and …" (`crates/mr-cli/src/create/kitrun.rs:285`) prints even when the line above reads "mk1 plates: none", which happens when the heir's seeds fill every seat.

**N-5.** `--seat-lines` takes a file whenever the path exists and reads it with no size bound (`crates/mr-cli/src/verify.rs:268`). A device path such as `/dev/zero` never finishes reading.

**N-6.** The hot-child warning is tested through `create` only. `upgrade` shares `build_kits` but has no row.

**N-7.** In the TRACE, the "The spec PR 31 build" paragraph still says "Total 1,684 to 1,708". The PE paragraph adds "With the spec PR 31 build's 24 rows (merged after PE) the Total is 1,723", so the table is right. The PR 31 paragraph could say it predates the merge.

## On the existing tests the PR changed

Every change is spec-mandated:

- **The checklist line** ("each co-signer, and each heir whose card is open, runs …", §6) changes in `m9_guard`, both `jf_items` files, `m13a_create_close`, the 10 `m13a_fold_r5` snapshots and the PE snapshot. Each of these changes only that line, plus the added sealed-heir lines in `m13a_create_close`.
- **`m13a_create_print_nofp_consequences`** gains the r113 M-1 clause.
- **`m13a_create_no_heir_file`** exempts only the exact sealed privacy constant, which names "the heir file" by spec text.
- **`m13b_upgrade_vec_r21i3_hot_rerun`** looks at 12 lines and now 16, because the bag adds 3 listing lines and the note 1.
- **`m13b_fold_paths_agree_everywhere`** now also checks the seat-key lines' paths. This makes the test stronger.
- **`m15_offline` card-string parse** stops at non-indented lines, so the bag label's "mr1 card" is not read as a card string.
- **`flag_coverage`** handles the second `verify` synopsis line and dedups flags within a verb.

None of these changes is a weakening, and none passes for the wrong reason. I found no new row that is vacuous. The thinnest assertion is the last line of `pr31_create_default_heir_kit_sealed`, and the executor row covers the totals.

## Implementer defaults (`mr-spec-pr31-build-defaults`)

- **(1)-(4) and (6)-(12):** faithful readings of spec text that quotes nothing or leaves a choice. On (4): leaving the sealing clause out when there is no sealed heir is a sound reading, since there is no bag.
- **(5), passphrase half:** narrower than the spec's per-holder wording. See M-2.
- **(8):** leaving out the compromised history line is defensible. That print sends the reader to §7a's compromise recipe rather than describing an ordinary move.

## Verdict

**GREEN**: 0 Critical / 0 Important.

C / I / M / N = 0 / 0 / 4 / 7
