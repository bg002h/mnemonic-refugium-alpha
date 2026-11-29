C=0 I=0 M=0 N=1

# Whole-diff review JF8-C r3: the r2 fold

Reviewer: independent, adversarial, read-only. Range `1aa5aef3..2f87d18c` (RED `69490605`, GREEN `5617a61e`, docs `526ec479`, report `2f87d18c`) and toolkit `96ecb74f`. It folds `whole-diff-mr-JF8-C-r2.md` (C=0 I=0 M=2 N=2).

Method:
- `2f87d18c` was built fresh in its own target dir, off `/tmp`, with lld.
- A throwaway probe test (added to `all.rs`, then removed and `all.rs` restored) minted 20 cards.
- Each printed "seat map unverified" command was built by textual substitution in the printed text, then run with `bash -c`, `zsh -c` and `fish -c` against the real binary. The harness asserted identical exit code and output across the three shells.
- The RED tree (`git archive 69490605`) was built in its own target dir.
- All scratch is deleted: both target dirs, the probe, the RED copy, logs and fixtures. `git status` in the worktree is clean.

The gate (3310/3310) and Core (31/31) were taken as settled.

## Critical

None.

## Important

None.

## Minor

None. M-1 and M-2 of r2 are fixed as the report says; see the table.

## Nit

### N-1. An executor-mode heir who shares a seed with an open holder, followed literally, ends in clap's exit 2

Scenario: `alice=creator:A,C bob=cosigner:B carol=heir:A dave=helper`, `--heir-card carol=executor:dave`. This applies with and without fingerprints.

- Seat 0's line is `… --seeds "THEIR_SEED" --keys THEIR_KIT_PLATES THEIR_KIT_SEAT_CHECKS` and opens "the holder of that seed must run". Carol literally holds seed A.
- Her kit has no card, no plate and no value.
- Followed with what she has, the run is `error: a value is required for '--keys …'`, exit 2, identical in the three shells.
- This is the M-1(b) kit. Before the fold the clause ", leaving `--keys` out …" was printed, which was the only thing in the line she could act on, though she still lacked the card.

This is by design and not a defect to fix now:
- The fold makes closed heirs no holders of this line.
- Her own seat check is spelled out twice, in her kit notes ("your own seat is checked without the card … `--seat-lines`") and in the creator's checklist ("each heir whose card is sealed or with an executor runs …").
- That check passes, exit 0, in all three shells for every shared and alone scenario below.

The wrong outcome is not worse than silence, so no change is earned. If the spec text for ST-C8 is folded, "the holder of that seed" could say "an open-mode holder". Not filed separately: it is the same thread as ST-C13.

## Advice table

"Follow" means the printed command with every placeholder replaced by what that kit holds (its ms1 seeds; its mk1 plates, bare; its notes' `--seat-check` values with their flags; a device record only where printed; the card), and the tool's `--keys` clause obeyed. Every row below gave identical exit code and output in bash, zsh and fish. "passed" means `verify: passed` is in the output.

MULTI 2-of-3, seat map `A,B,C`. Shared = `alice=creator:A,C bob=cosigner:B carol=heir:A`; Alone = `alice=creator:A,B carol=heir:C`; All = `alice=creator:A,B,C carol=heir:A`.

| # | Case (fp = fingerprints, nofp = `--no-fingerprints`) | Printed form of the line | Holder, followed literally | Result |
|---|---|---|---|---|
| 1 | Shared, nofp, carol sealed, seat 0 | `--keys THEIR_KIT_MK1_PLATES THEIR_KIT_SEAT_CHECKS`, no record, no clause | alice | exit 0, passed |
| 1b | same | same | carol (closed; bag has the card and plates) | exit 0, passed |
| 2 | Shared, nofp, carol `executor:dave`, seat 0 | same as 1 | alice | exit 0, passed |
| 2b | same | same | carol (closed, cardless; kit gives nothing) | exit 2, clap (N-1) |
| 3 | Shared, fp, carol `executor:dave`, seat 0 | `--keys THEIR_KIT_PLATES THEIR_KIT_SEAT_CHECKS`, no clause | alice | exit 0, passed |
| 3b | same | same | carol (closed, cardless) | exit 2, clap (N-1) |
| 4 | Shared, fp, carol sealed, seat 0 | same as 3 | alice; carol (bag) | exit 0, passed; exit 0, passed |
| 5 | Shared, fp and nofp, seat 1 and seat 2 | `--keys …` | bob (seat 1); alice (seat 2) | exit 0, passed, in all four combinations of the roles above |
| 6 | Open heir shared (`carol=open`), fp and nofp, seat 0 | `--keys …` | alice; carol | exit 0, passed; exit 0, passed |
| 7 | Open heir alone (seed C), fp and nofp, seat 2 | `--keys …` | carol | exit 0, passed |
| 8 | Sealed or executor heir alone (seed C), fp and nofp, seat 2 | `--seeds "THEIR_OWN_SEED" --seat-lines "THEIR_KIT_SEAT_LINES"` | carol, with her kit's `seat key:` lines in a file | exit 0, `verify: passed for the seeds these lines name` |
| 9 | Alone, seats 0 and 1 | `--keys …` | alice | exit 0, passed |
| 10 | All, fp, carol sealed or executor, seat 0 | no `--keys`: `--seeds "THEIR_SEED" THEIR_KIT_SEAT_CHECKS` | alice (holds every seed) | exit 0, passed |
| 10b | same | same | carol sealed: exit 1, the refusal "seat @1, letter B: no seed and no plate given" with its remedy; carol executor: the same refusal, exit 1 | determination |
| 11 | All, nofp, carol sealed or executor, seat 0 | `--keys THEIR_KIT_MK1_PLATES "THEIR_DEVICE_RECORD" THEIR_KIT_SEAT_CHECKS`, no clause | alice (device records of her three seats) | exit 0, passed |
| 11b | same | same | carol sealed: exit 0; carol executor: exit 1, a refusal with remedy | determination |
| 12 | Two closed heirs on seed A (`carol=sealed`, `erin=executor:dave`) with `alice=creator:B,C`, fp and nofp | seat 0 takes the `--seat-lines` form | carol, erin | exit 0, passed |
| 13 | One closed and one open heir on seed A (`carol=sealed`, `erin=open`), fp and nofp | `--keys …`, no clause | erin; carol (bag) | exit 0; exit 0 |
| 14 | Helper (`dave=helper`) in every case above | never addressed: dave holds no seed | none | not applicable |

The only exit-2 runs are rows 2b and 3b, which is N-1; rows 10b and 11b are exit 1 with a remedy; every other holder run was exit 0 with `verify: passed` in all three shells.

M-2's remedy, pasted unchanged as printed in bash, zsh and fish (alice, fp, `creator:A,B,C`, the form `mr verify MR1_CARD --network testnet --seeds "THEIR_SEED" THEIR_KIT_SEAT_CHECKS`):

| Pasted | Position | Output (all three shells, exit 1) |
|---|---|---|
| the whole printed line | card, first | `MR1_CARD` is a placeholder: put the card's mr1 strings … (the card's own remedy, correct, since the card is the first unread input) |
| card and seed real, `THEIR_KIT_SEAT_CHECKS` unchanged | after `--seeds` (value 4) | "in its place put the `--seat-check` arguments the kit notes or bag sheet give, each with its flag, or nothing when they give none" |
| same, `EXECUTOR_KIT_SEAT_CHECKS` | after `--seeds` | the same text |
| the placeholder as the lone `--seeds` value | `--seeds` (value 1) | the same text |
| the placeholder as the first positional | card position, and after the card's first string | the same text |
| `--keys THEIR_KIT_SEAT_CHECKS` | `--keys` (key 1) | the same text |
| a second seat-check placeholder after the first | tail | the same text |

The text is right in every position: the kit in the no-`--keys` form gives no value, so "nothing" is the correct advice, and none of these says "your seed's words" or "the card's mr1 strings".

## Verified

- **Q1, standing advice lens.** See the tables. No holder is told to give a plate, value or record that its kit lacks, except the closed executor heir of N-1, who is not a holder of the line by design and has her own seat-lines instruction. A closed sealed heir's literal follow ends in exit 0 or a refusal with its remedy.
- **Q2, closed heirs dropped from holders.** The seed held only by a closed heir (rows 8 and 12) takes the `--seat-lines` form (a different branch than `unverified_keys`, which is reached with an empty holder list only from other paths); its seat ties to the key and passes in the three shells. When a closed heir shares a seed with an open holder, her own copy is checked by her `--seat-lines` run, which both the creator's checklist ("each heir whose card is sealed or with an executor runs …") and her kit notes print in all 16 closed-heir cards checked (checked by script). That run passed, exit 0, for the sealed and executor carol in `Shared`, `All`, fp and nofp (6 cases). The record and the clause no longer appear in any of those lines. Nothing needed by a closed heir's seat is lost.
- **Q3, RED rows.** At `69490605`, 4 run, 4 fail, each for its own reason:
  - `m1_a_sealed` (L74) and `m1_a_executor` (L85): `!l.contains("THEIR_DEVICE_RECORD")` fails; the printed line carries `"THEIR_DEVICE_RECORD"`.
  - `m1_b` (L96): the clause is present, ", leaving `--keys` out when their kit holds no plate and no value,".
  - `m2` (L132): "put your seed's words or its ms1 plate, in quotes there" where the seat-check text is wanted.
  - The `m2` row's card-position half is unreached at RED, since the first half panics. The pre-fold binary gives the card's remedy ("put the card's mr1 strings … there") for `THEIR_KIT_SEAT_CHECKS` in the card position, run by hand, so the GREEN text there is a real change.
- **GREEN test-side change, nothing weakened.** `git diff 69490605 5617a61e -- jf8_c_r2.rs` is one new helper `values_of` (drops `@I=`) and 6 call-site swaps. The generic `@I=sc:X` is the re-mint sheet's placeholder inside a sealed heir's bag lines, which `kit_values` picks up from alice's kit block in the sealed row (`fp_sealed` and `nofp_sealed` alice values contain it). Feeding it as a value was a test-harness defect, not behaviour. No assertion changed, and `!values_of(..).is_empty()` is no weaker than before: the real value is still required. The follow is still asserted to exit 0 and not 2.
- **Q4, TRACE.** By script: the JF8 phase row 160 = 12 + 8 + 17 + 1 + 25 + 13 + 75 + 5 + 4 section rows; the Total row 2,632 is the sum of the phase rows, and each row's columns sum to its Rows; the column totals are D 99, P 1,028, W 125, O 524, F 226, V 215, A 415, and sum to 2,632. All 169 `jf8_` fns in `crates/*/tests/` are named in TRACE (9 of them, in the two `jf_items.rs`, under the JF phase). The 3 spec quotes in the new section were located by script in `64981ae6` at the cited lines (L11505, L11494, L17037-17039). The four new rows' test names match the four fns.
- **Manual (toolkit `96ecb74f`).** The "Printed placeholders" row ("wherever it is pasted (in place of a key, after `--seeds`, or in the card position)") matches the binary in all seven pasted positions above. The no-keys-form sentence ("where the holder's kit holds no mk1 plate and needs no device record (on a card with fingerprints, a kit that holds every seed) … a sealed or executor-mode heir's kit is not counted") matches `kits.rs::unverified_keys` and rows 10 and 11. Lint was not re-run (taken as settled by the commit).
- **No bare `<x>` in prose.** No added line in the range or in the toolkit diff matches `<[A-Za-z/]`, including the errata, TRACE, FOLLOWUPS and manual text.
- **Mixed md1.** No new mixed-md1 behaviour: `kits.rs` and `guard.rs` carry no per-seat fingerprint logic. ST-B8 is restated as unchanged in the errata and in ST-C13.
- **Code.** `unverified_keys` filters on `card.card_mode(r).is_some_and(|m| m.closed())`, which is the same predicate `kit_gives_values` uses. `guard::placeholder_text` is now the single source of the seat-check remedy, and `keys.rs` calls it. The `what` argument is unused for `*_SEAT_CHECKS`, as the comment says.
