C=0 I=2 M=5 N=3

# Whole-diff review: JF8-D, round 1

Reviewer: independent adversarial whole-diff review. Tree: worktree
`mnemonic-refugium-review-jf8d`, detached at `ef4817ea`. Range `9b0460ca..ef4817ea`
(RED `c61e3fa5`, GREEN `ae3288e9`, docs `a6c79d32`, report `ef4817ea`), plus the
toolkit commit `b950216a` (`45-mr.md`). Binary: this tree's `mr`, debug profile
(opt-level 2). Sibling tools: mk 0.13.0, md 0.20.3, ms 0.20.1 from
`/scratch/cache/ci-tools/bin`. Shells: bash, zsh, fish (no dash on this box).
Fixtures: the repo's own test fixtures (`m11_common::Fx`, `m13a_common::Cr`),
dumped by a throwaway probe test in a scratch copy, then driven by hand through
the CLI. Every probe has since been deleted.

## Critical

None. No advice text this diff adds or changes led to a wrong card, seat
binding, plate or address that `mr` accepted. Every changed refusal still
refuses (see the soundness notes under Verified).

## Important

**I-1. R8-15(a) was dropped without notice: it is triaged "covered, PR 64 (14)", but PR 64 (14) covers only R8-15(b).**
- Where:
  - `design/SPEC_ERRATA_mr_v0_1.md:13428` (E58 Part D item table: "R8-14, R8-15 | covered, PR 64 (14)");
  - `design/agent-reports/jf8-D-build.md:47` (same row);
  - the code that is still unchanged, `crates/mr-cli/src/create/sibling.rs:1476` (`if *parent == x.letter() && !x.has_passphrase()`).
- Evidence:
  - The spec's PR 64 (14) text (`SPEC_refugium_mr1.md` L7193-L7198) and the build impact (14) name "J6 r7 N2 with R8-15(b) (the parentage refusal …)" and "tests: J6's R8-14 and R8-15(b) repros". There is no part (a).
  - `grep -n "R8-15"` over the spec finds only L7196, L7327 and L19589, all three (b).
  - FIXLIST-r8 R8-15 has two halves:
    - (a) seed-mode `create` with a mistyped parent passphrase mints with exit 0 and gives no hot-child warning. The R5-7 lead fires only when no passphrase is given.
    - (b) is the parentage refusal.
  - (a)'s code site is `sibling.rs:1476`, which is identical at `9b0460ca` and `ef4817ea`.
- Scenario: J6's repro (a), `create … --hot-child C:24 --first-hot-child C --seeds … --passphrase 1=tr0ub4doR` against a sibling card whose seat @0 declares seed C's true fingerprint.
  - It still mints exit 0 with the typo-child as the hot seat.
  - The only warning is the generic letter-collision line.
  - The item is neither built, nor listed as a spec choice, nor in FOLLOWUPS, so as triaged nobody will build it.
- Fix: list R8-15(a) in the item table as built (an `x.has_passphrase()` branch beside the R5-7 lead) or as a spec choice. The no-passphrase lead's text is pinned at spec L18241-L18251, so a with-passphrase twin is probably a spec-thread text. Then record it in FOLLOWUPS with an owning phase.

**I-2. R8-10's remedy dead-ends under the third cause its own text lists ("a card minted from another child's record").**
- Where:
  - `crates/mr-codec/src/error.rs:3715-3721` (the new `hot_parent.is_some()` branch of `seat_missing_text`: "give the hot child's own words with `--seeds`; no kit holds an mk1 plate for it");
  - `crates/mr-codec/src/seating.rs:2042` (`hot_parent_note_text`).
- Scenario: J8 N3's HOTR_wrong, rebuilt here.
  - `create --template-preset owner-heir … --hot @0 --hot-child A:24 --first-hot-child A --hot-record A/24/0=<child 24/0's word 1> --hot-key <child 24/1's five records> --hot-parent-passphrase no --hot-parent-fp f422b5bc --seeds <seed B>` mints with exit 0.
  - `mr member CARD … --for-spend --seeds "<seed A>,<seed B>"` gives exit 1 with the new lead: "seed 1 (letter A) was given, but its child 24/0 has fingerprint 10f7771b, not the card's 75285ee0: a passphrase on seed 1, another child index, or a card minted from another child's record: the hot seat is child 24/0 of seed A, which the given parent does not derive: give the hot child's own words with `--seeds`; …".
  - Following the advice literally, with the hot child's own words (child 24/0, the device's), in `member` and in `verify`, exits 1: "seat @0, letter C: no given seed has its fingerprint; seed 1 has this letter but fp 10f7771b, not the card's 75285ee0: a wrong seed or a wrong passphrase? (… give seat @0's mk1 plate with `--keys` (kits that do not hold seat @0's seed hold its mk1 plate; …))".
  - That points to an mk1 plate of the hot seat, which the previous refusal just said no kit holds.
- Result: a loop with no exit. The card itself is wrong, and only the checklist comparison or a re-mint resolves it.
  - FIXLIST-r8 R8-10 asks for exactly that ("For the last, send the user to the checklist comparison").
  - That clause was not built. Neither E58 nor the build report lists it as not done.
- Fix: in the third-cause clause, name the closing checklist's parentage comparison (or `mr verify` with the creator's records). Don't offer the child's words as the only way out.

## Minor

**M-1. R8-9 asserts a fact about the card from a line alone. The row's own fixture is the case where that fact is false, and its "advice followed" leg re-mints nothing.**
- Where:
  - `crates/mr-codec/src/error.rs:1701` ("the card gives seat @{seat} the wrong letter {letter} … the creator mints the card again with `--seat-map` …");
  - `crates/mr-codec/src/seatkey.rs:396-417`;
  - `crates/mr-cli/tests/jf8_d_items.rs:509-520`.
- `verify --seat-lines` runs with no card. A line whose letter was mis-copied into the kit (the card is right) gets: "the card gives seat @2 the wrong letter D … the creator mints the card again with `--seat-map` giving that seat letter C".
  - The row builds exactly this case: it edits "letter C" to "letter D" in a correct line.
  - Following the advice, the creator re-mints with C, which the card already has. That gives the same set id, and the holder's mis-copied line still fails the same way.
  - The row's "advice followed" comment ("the card minted again with the seat's right letter gives the line as it was") runs the unedited line and does not re-mint.
- I ran the real J3-shaped case:
  - `create` with `--seat-map A,B,D --role bob=heir:D --accept-typed-letter @2`, bob's seed being C.
  - The new text fires.
  - Re-minting with `--seat-map A,B,C` alone is refused by `create`, which names the `--role` change ("role bob lists seed D, which no seat of this card uses").
  - With the role fixed too, the new kit's line passes `verify --seat-lines` (exit 0).
  - So the advice works for a card that really is wrong. It omits the `--role` change, which `create` then names.
- Fix:
  - Say "the card, or this copy of its line, gives …".
  - Point to `mr verify MR1_CARD --seeds …`, which reads the card's letter.
  - Make the row's follow-up leg a real re-mint, or drop the "advice followed" claim.

**M-2. `RecordSeedFills` says "record k is seat @i's key, which seed n already fills" for a seed that fills no seat.**
- Where: `crates/mr-codec/src/seating.rs:2099-2117` (seat = the first path equal to the record's; the seed = any given seed that derives the record's key there, whatever its letter); text at `error.rs:1052`.
- Scenario: OH card (seat @1 letter B). `export CARD … --seeds <a letter-C seed> --keys <plate 0> "<that C seed's record at m/270028'/1'/1'>"`.
  - Output: "record 2 is seat @1's key, which seed 1 already fills: drop record 2 (… `export` needs none)". Record 2 is not seat @1's key, and seed 1 fills nothing.
  - Following "drop record 2": `export` warns "seed 1 (letter C …) fills no seat" and refuses "nothing to export". `member --for-spend` refuses "seat @1 … no seed and no plate given".
- No wrong key passes, and the next run's refusal is accurate. The new text asserts a seat binding the run never established, though.
- The same lookup names seat @0 for every record on a shared-path card (every seat at `m/48'/1'/0'/2'`).
- Fix: require the seed to fill or agree with that seat: its letter is the seat's, or, on a card with fingerprints, its fingerprint is the seat's.

**M-3. R8-29's clause maps "string i as given" to "chunk i", but `mr` accepts a card's strings in any order.**
- Where: `crates/mr-cli/src/common.rs:237-257` (`chunk_tail`).
- Swapping strings 0 and 1 of a six-chunk card gives "verify: passed". With chunk 1 typed first and one character cut, the refusal says "string 0 is the first string given: compare it with chunk 0's length".
  - That is the wrong entry of the list, which is R8-29's own confusion in another order.
  - On "1 of 65 and 1 of 64", chunk 1 typed first with a character added reads 65 against chunk 0's 65, so the user concludes the length is right.
- The spec's twin item made the opposite choice for this reason. PR 64 (10), R8-19 (spec L8824-L8827) uses "one text for every <j>, … since <j> counts the strings as typed, which may be in any order (review r245 M-6)".
- Fix: say "string i as typed; if typed in the card's order, chunk i's length …", or name the run of lengths without an index.

**M-4. R8-27 refuses a real, existing file whose name looks like a placeholder, and says it is one of `mr`'s own.**
- Where: `crates/mr-cli/src/keys.rs:653-663` and `crates/mr-cli/src/verify.rs:453-460`. Both test `printed_placeholder` before the path lookup. Any capitals-digits-`_` word holding a `_` matches.
- Scenario: `cp plate BOB_PLATES; mr verify CARD … --keys-file BOB_PLATES` exits 1 with "`BOB_PLATES` is a placeholder from `mr`'s printed text: put the name of a file holding the mk1 plates or records there". `--keys-file ./BOB_PLATES` passes. `--seat-lines MY_LINES` behaves the same.
- The fix list said to test before the lookup, but the claim is false for a file that exists.
- Fix: refuse as a placeholder only when no such file exists. Or keep the order and add "(if it is your file's name, write `./NAME`)".

**M-5. R8-20 inserts a clause into the middle of a refusal the spec pins verbatim, yet is triaged "built" under E58's own criterion that "no spec text pins verbatim what the fix replaces".**
- Where: `crates/mr-codec/src/error.rs:3797-3809`.
- Spec L13170-L13174 pins "seat <i>: seed <n> and plate <k> give different keys: a wrong plate, a wrong seed or a wrong passphrase; drop one or fix it".
- The build now prints "… a wrong passphrase (seed 2 has fingerprint X, not the card's Y for seat @1; plate 2 carries Y); drop one or fix it". That breaks the pinned string apart. It does not append to it.
- E58 does list "R8-20's parenthesis (§5c pins the generic text)" under spec-thread items, so the divergence is disclosed. The item-table category is wrong, though. The implementer flagged R8-9, R8-23 and R8-8. R8-20 is the one built item that changes pinned text.
- Fix: re-class R8-20 as a spec choice built ahead of the spec thread (E58 table), or append the clause after "drop one or fix it" so the pinned string stays whole.

## Nit

**N-1.** R8-17 is half done.
- A file line that still reads as a stray group gets plates.rs:555's "give the whole plate, in quotes". The fix list asked file lines to drop "in quotes" ("join its groups on one line").
- A file whose plate lacks its second string reads "its strings belong to 2 plates: give each plate as its own quoted value", where the same input as `--keys` values gets the "string 1 of a 2-string mk1 plate, given without the plate's other strings" text.
- So the file and the values still differ in the damaged case.

**N-2.** Toolkit `45-mr.md` (b950216a, the `--hot-on` sentence near L2036) says a card with no hot seat is refused early "with `--hot`". The binary (`history.rs:691`) also refuses early, without `--hot`, a card that has no child entry at all (the sharing form).

**N-3.** R8-10's cause list ("a passphrase on seed 1, another child index, or a card minted from another child's record") leaves out "another seed of letter A". That is the row's own fixture: a wrong parent whose child has the card's letter. `verify`'s and `address`'s `SeedNotHotParent` text names it ("a wrong parent, a wrong passphrase, or another card's seed of letter A?").

## Advice table

Each advice text the diff adds or changes, followed literally. "3 shells" means the printed command ran byte-identical under bash, zsh and fish (dash is not installed). The result was then fed back to `mr`.

| Item | Text followed | How | Result |
|---|---|---|---|
| R8-3 | recipe steps (1) and (4), `mr member … --seat-check SETID:@1=sc:…` | `GIVEN_SEED_1` filled, `> import.json` kept for (1), 3 shells | exit 0 each; "seat @1: filled by plate 1, tied by `--seat-check`" at both steps; outputs identical across shells |
| R8-8 | `mk encode … --privacy-preserving --origin-path "m/270028'/1'/1'" --policy-id-stub 0aeaa2ea` (no-fingerprints card) | mk 0.13.0, 3 shells | identical plate; `verify` passes "only filled"; with both values `verify` gives "passed", and `address`, `member` and `export` each exit 0, seats tied; `address` without the seat's value refused (untied) |
| R8-8 | the same offer on a card with fingerprints (`--origin-fingerprint 59ead534`) | mk 0.13.0, 3 shells | same as above |
| R8-8 | "once its seat check matches the seat holder's" | compared: `verify` prints the minted plate's sc equal to the kit value | the clause holds |
| R8-8 | "drop record k" (`RecordSeedFills`), seed of the seat's letter | `export` and `member --for-spend` without the record, no-fingerprints card, with and without values | exit 0 ("seat @1: unconfirmed", as `export` reads a seed-only seat); `member`/`address` still take the record as confirmation |
| R8-8 | "drop record k", seed of another letter | as above | exit 1, refused truthfully on the next run; the drop text's claim is false (M-2) |
| R8-9 | "the creator mints the card again with `--seat-map` giving that seat letter C" | real J3-shaped card (`--seat-map A,B,D --accept-typed-letter @2`, seed C), re-minted | `--seat-map` alone: `create` refuses, naming `--role`; with `--role bob=heir:C`: new kit line passes `verify --seat-lines` (exit 0). A mis-copied line: advice misdiagnoses (M-1) |
| R8-10 | "give the hot child's own words with `--seeds`" | cause "wrong parent seed" (row fixture): child's words | exit 0 (row) |
| R8-10 | same | cause "card minted from another child's record" (J8 N3 rebuilt) | exit 1, loop to a hot-seat mk1 plate that does not exist (I-2) |
| R8-16 | "set … has no hot seat … `--hot-on` names a card whose hot seat this device's child fills" | dropped `--hot-on` | history refusal names `--first-hot-child A`; with it, exit 0 |
| R8-16 | "set … is compromised" (`never pass --hot-on`) | row | refused before the prompt (row asserts no "type it again") |
| R8-18 | "write the flag before each (`--seat-check VALUE_1 --seat-check VALUE_2`)" | `verify`, `address`, `member`, `export`; values before the card; values without set id | refusal names the flag in every verb; the flag before each runs (row, exit 0) |
| R8-18 | "`--bundle-account` takes one value: repeat the flag for each" | row | exit 2 with the text; repeated flag is the grammar |
| R8-23 | "this run with `--as policy` prints the map of policy keys" | `member --for-spend … --as policy` at a spend-time tip (height 1,260,001), 3 shells | exit 0, 3 `policy key @` lines each; the hand-out `--as policy` at that tip refuses the deadline, so the pointer was needed |
| R8-24 | "add `--open-slot` (its consent covers a spend)" | 3 shells | exit 0 each |
| R8-25 | "export seat @1's key again at that path and mint its plate from that, the `mk encode` line …" | re-exported at m/270028'/1'/1', then the `RecordNotAKey` offer run under mk | the chain ends in a plate that `verify`, `address`, `member` and `export` take (rows above) |
| R8-26 | sheet record `"@3=[994b64df/270028'/1'/4']XPUB"`, typed number | out-of-order template with dave and erin as heirs, XPUB from the kit's seat-key line | same set id 65b479749eae3256; bound by the line's leading stored number, refused |
| R8-27 | "put the name of a file … there" | `--keys-file`, `--seat-lines` | a file named so reads; a caps-and-underscore real file is refused (M-4) |
| R8-29 | "compare it with chunk i's length …" | 6-chunk card, swapped strings | right in card order, wrong in any other (M-3) |
| R8-20, R8-21, R8-22, R8-17 | no command | n/a | texts checked against output |

## Triage table

| Item | Claim | Check | Verdict |
|---|---|---|---|
| R8-1 | Part A | not in this diff's scope; Part A rows `jf8_r8_1_*` in TRACE | true |
| R8-2 | PR 64 (2), (11) | build impact (2): bag label, open note, executor lines, untied line, `nothing_found_lines`; (11): checklist lines | true |
| R8-3 | built | `member.rs` tail; row; 3-shell run | true |
| R8-4 | PR 64 (3) | `value_check` L1715, tests J4 repros 1-2, J8 N5, J1 | true |
| R8-5 | PR 64 (4) | `apply_seat_checks`, `SeatsUnconfirmed` | true |
| R8-6 | PR 64 (5) | `ExtraPlate::label`, `placement` | true |
| R8-7 | PR 64 (6) | `check_against` | true |
| R8-8 | built (refusal) | spec L20763: `export` and `member --for-spend` refuse records; the refusal is the spec's reading, not a decision | true; text fault M-2 |
| R8-9 | built; `NOFP_LETTER_NOTE` left | the seat-lines text is not spec-pinned (no hit for "give this kit's own seed"); `NOFP_LETTER_NOTE` is (spec L13156-L13165) | true; text fault M-1 |
| R8-10 | built | built, but the fix list's "send … to the checklist comparison" clause is unbuilt and unlisted | partial (I-2) |
| R8-11 | Part A, PR 64 (7), (16) | build impact (7), (16) | true |
| R8-12 | PR 64 (8) | `md_command`, `partial_md_note` | true |
| R8-13 | PR 64 (9) | `bag_step` | true |
| R8-14 | PR 64 (14) | parentage pass line | true |
| R8-15 | PR 64 (14) | (14) names R8-15(b) only; (a) unbuilt at `sibling.rs:1476` | **false for (a)** (I-1) |
| R8-16 | built; PR 64 (12)(b) differs | (12)(b) is `history.rs` `confirm`'s own-card question, a different item. The early checks contradict nothing pinned verbatim. The spec's "Order of the run" (L18291ff) lists the history plan after the second passphrase prompt, but E56's earlier early checks set the precedent, and E58 lists R8-16 for the spec thread | true |
| R8-17 | built | built; the "in quotes" clause for file lines is not | mostly (N-1) |
| R8-18 | built (message, not `num_args`) | fix list offers both; the message changes no grammar | true |
| R8-19 | PR 64 (10) | `plate_checksum_tail`, `key_reason` | true |
| R8-20 | built | modifies spec-pinned verbatim text (L13170-L13174) | category wrong (M-5) |
| R8-21 | built | the spec pins no "confirmed by plate <k>" form for a seed-confirmed seat; L13017 forbids it only for an untied seat | true |
| R8-22 | built | `seat_keys` doc: duplicates refused first; now on every card | true |
| R8-23 | built | no spec text pins the pointer | true |
| R8-24 | built | spec L14619-L14620 refusal kept; the line is refusal-only | true |
| R8-25 | built; PR 64 (15) is the set-aside tail | `off_seat_note` carried "(§3)" at `9b0460ca`; PR 64 (15) is `pre_release_tail` (spec L9592-L9606), a different line | true |
| R8-26 | built; `00000000` was Part B | spec-pr63 build impact (3): "a `--no-fingerprints` card's sheet with the `00000000` parenthesis"; `kits.rs:804` | true |
| R8-27 | built; new placeholders are PR 64 | PR 64 (2), (11) tests name the placeholders | true |
| R8-28 | spec choice | §7 grammar pinned ("exactly 32 hex digits …") | true |
| R8-29 | built | built; any-order fault M-3 | true |
| R8-30 | spec choice | §5c/§6 per-slot lines | true |

Nothing else in FIXLIST-r8 R8-1 to R8-30 is unaccounted for. The fix list's "Manual items" for R8-3, R8-8, R8-16, R8-17 and R8-18 are in `b950216a`.

## Verified

- **Full suite**, once, on `ef4817ea`: `cargo nextest run --locked --workspace`: 3,247 run, 3,247 passed, 31 skipped. `cargo clippy --locked --all-targets -- -D warnings`: exit 0. `cargo fmt --check`: exit 0. This matches the implementer's gate. Core rows: settled (31/31), not re-run.
- **RED**, `c61e3fa5` built in its own source and target dirs: `-E 'test(/(^|::)jf8_d_r8_/)'` gave 21 run, 0 passed, 21 failed. Each failed on its own item's first assertion: R8-27 L241, R8-24 L317, R8-8 L424/L384/L405, R8-18 L788/L751, R8-29 L811, R8-23 L284, R8-25 L353, R8-21 L164, R8-22 L181 (exit), R8-20 L139, R8-17 L708/L676, R8-9 L461, R8-3 L116, R8-26 L216, R8-16 L612/L641, R8-10 L570.
  - The R8-16 compromised row fails at RED on the missing "set … is compromised". The base prompted first, then gave the history refusal.
  - Its fixture's `--passphrase 1=jf8d-pw` differs from the hot card's mint, which had none. The row still fails without the fix: with a matching passphrase the base prompts ("type it again"), which the row also forbids.
- **Mutation at GREEN** (a scratch copy of `ef4817ea`; each fix disabled):
  - R8-16: `check_flag_ids`'s new loop.
  - R8-9: the `seatkey.rs` block.
  - R8-22: the duplicate loop in `Seater::a`.
  - R8-8: `RecordSeedFills`.
  - R8-3: the recipe's value push.
  - Exactly their rows failed (R8-3, R8-9, both R8-16 rows, R8-8 drop-it, R8-22), and all 15 other rows passed. So both the R8-16 compromised row and R8-9's simulated wrong-letter row fail when their fix is reverted.
- **Vectors**: `mr vectors --out DIR` gives a corpus identical to `crates/mr-codec/tests/vectors`. The re-pin of `m10a_refuse_record_in_export.json` changes only its `refusal`, to the new `RecordNotAKey` text.
- **TRACE**, by script:
  - Every phase row's columns sum to its Rows.
  - The column sums are D 99, P 965, W 125, O 524, F 226, V 215, A 415, which equal the Total row. The Rows sum is 2,569, also equal to the Total.
  - JF8 97 = `jf8_items` 35 + `jf8_pr63` 25 + `jf8_d_items` 21 + `jf8_b_advice` 13 + `jf8_codec` 3.
  - All 106 `jf8_` test fns in the tree are TRACE rows.
  - The 21 `jf8_d_r8_` fns are exactly the 21 Part D rows. The R8-26 row was renamed at GREEN, and TRACE carries the GREEN name.
- **Manual**:
  - Toolkit `make lint` logic (`tests/lint.sh`), run on a `git archive` of `b950216a`'s `docs/` with this tree's `mr` as `MR_BIN`, mk/md/ms 0.13.0/0.20.3/0.20.1, and the toolkit's built `mnemonic`: exit 0.
  - The quoted texts (R8-8, R8-9, R8-10, R8-20, R8-21, R8-22, R8-23, R8-24, R8-26, R8-27, R8-29) match the binary's output.
  - The R8-18 texts are described, not quoted. N-2 is the one inexactness.
  - A script over the changed lines found no double-backtick span ending in a backtick. Its angle-bracket hits (L213, L697, L2037) are all inside multi-line double-backtick spans on inspection, so there is no bare `<x>` in prose.
- **E58 / FOLLOWUPS**:
  - E58 Part D's quoted texts match the binary.
  - The FOLLOWUPS Part D entry matches the build and the parked items.
  - The one gap is I-1, carried into both.
- **Wrong-key soundness, each changed refusal probed on its guarded input:**
  - R8-22 widens a refusal. A plate and a record of one key are now refused on a keyed card as on the others; the base accepted them on a fully keyed card.
  - `RecordSeedFills` replaces a refusal with another refusal (M-2 is text only).
  - `SeatLineWrongLetter` stays exit 1 and fires only when a given seed derives the line's xpub; hot lines are excluded.
  - R8-16 adds earlier refusals and admits nothing new. With several ids the order differs from `hot_on_plan`'s, but every path still refuses.
  - R8-17's file reader only joins characters, and BCH checks every string. A damaged plate gets the same exit as the values.
  - R8-20, R8-21, R8-23, R8-24, R8-25, R8-26, R8-27 and R8-29 change text only.
  - The R8-8 `--privacy-preserving` mint gives a plate that is "only filled" until a value ties it, and an untied `address` is still refused.
  - R8-3 re-emits only the values the run was given, under the same `@i`.
