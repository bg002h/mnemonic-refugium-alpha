C=0 I=0 M=2 N=2

# Whole-diff review JF8-C r2: the review r1 fold

Reviewer: independent, adversarial, read-only. Range `64981ae6..2251067a` (RED `6a09f564`, GREEN `8a3b40c9`,
docs `ce58acd3`, report `2251067a`) and toolkit `95959157`. It folds `whole-diff-mr-JF8-C-r1.md` (C=0 I=1
M=5 N=3).

Method:
- `2251067a` was built fresh (`CARGO_TARGET_DIR` off `/tmp`, lld).
- The RED tree (`git archive 6a09f564`) and a mutation copy were built in their own target dirs.
- Fixtures (seed ms1 strings, device records) came from a throwaway probe test in a scratch copy.
- Plates were minted with the `mk encode` lines `create` printed (`/scratch/cache/ci-tools/bin/mk`).
- Every advice command was built by textual placeholder substitution in the printed text, then run with
  `bash -c`, `zsh -c` and `fish -c`. The harness asserts that the three shells give identical exit code and
  output. No divergence occurred in any of the 326 follow runs or the M-3/N-1 runs.
- All scratch is deleted: target dirs, probe, RED and mutation copies, logs and scripts.

The gate (3306/3306) and Core (31/31) were taken as settled.

## Critical

None.

## Important

None. I-1 is fixed as the report says. Every non-closed holder's literal follow of the "seat map unverified"
line now exits 0, or ends in a refusal that names its remedy (the singular THEIR_SEED, ST-C8). No follow reaches
clap's exit 2, except where a kit with no plate ignores the clause that tells it to leave `--keys` out.

## Minor

### M-1. Closed-mode heirs count as holders of the seat-map check: they add the record and the clause to other holders' lines, and the executor heir is addressed by a command her kit cannot run

`crates/mr-codec/src/kits.rs:2696-2726` (`unverified_keys`)

`holders` takes every role whose kit `held` the seat. That includes sealed and executor-mode heirs.
`kit_gives_values` is false for a closed heir by construction (`kits.rs:2733`, written for §6's closing
checklist, where closed heirs run no such line). Here it therefore always reads "needs the record". This is new
with the fold. The base's line did not depend on kits, and its letter heuristic counted those heirs as giving
values. Reproduced with base (`6a09f564`) and fold binaries side by side, MULTI 2-of-3, seat 0 (seed A):

- **(a) No fingerprints, `alice=creator:A,C bob=cosigner:B carol=heir:A`, carol sealed or `executor:dave`.**
  - Base: `--keys THEIR_KIT_MK1_PLATES THEIR_KIT_SEAT_CHECKS`.
  - Fold: `--keys THEIR_KIT_MK1_PLATES "THEIR_DEVICE_RECORD" THEIR_KIT_SEAT_CHECKS`.
  - alice's kit notes give a value (seat @1), so §5c L11505 ("only where the holder's kit notes give no
    value") does not call for the record from her. She is still told to produce it from a device. Her run passes
    with it and without it.
- **(b) With fingerprints, the same roles, carol `executor:dave`.**
  - The line gains ", leaving `--keys` out when their kit holds no plate and no value,".
  - Only carol's kit triggers the clause, and it holds `card: none (the card and the mk1 plates are with
    executor dave)`.
  - Followed at carol's kit, MR1_CARD is something her kit lacks. Even given a card, the run is refused: "seat
    @1, letter B: no seed and no plate given …" (exit 1, with the remedy).
  - Her own kit note already checks her seat by seat-key lines (`closed_own_seat_note`).

No wrong card is accepted, and alice's and bob's literal follows exit 0, so this is Minor. Fix direction: leave
closed-mode heirs (`card_mode(r).is_some_and(|m| m.closed())`) out of `holders`. A seed held only by them
already takes the seat-line form.

### M-2. The seat-check placeholder pasted into the new no-`--keys` form gets the seed remedy

`crates/mr-cli/src/keys.rs:88-101` (M-3's fix is in the key parser only), reached through I-1's new form.

In the form `mr verify MR1_CARD --network NET --seeds "THEIR_SEED" THEIR_KIT_SEAT_CHECKS`, which now appears on
every snapshot card, THEIR_KIT_SEAT_CHECKS follows `--seeds`. That position used to be `--keys`. Pasted unchanged
(alice, fp, `creator:A,B,C`), the run gives, in all three shells:

``mr: `--seeds` value 4: `THEIR_KIT_SEAT_CHECKS` is a placeholder from `mr`'s printed text: put your seed's
words or its ms1 plate, in quotes there`` (exit 1)

That is the M-3 defect class (a remedy for the wrong argument) in a new position. The right action there is
"nothing", since the kit gives no value. Followed literally (a seed's ms1 added there), the run passes with all
seeds, or meets the ST-C8 seed refusal with one, so nothing is lost. The manual's "Printed placeholders" row
scopes the new text to "in place of a key", so the manual matches the binary. Fix: give a `*_SEAT_CHECKS`
placeholder the seat-check remedy in `--seeds` (and in the card position) too.

## Nit

- **N-1 (pre-existing, spec-thread with ST-C8).** The shared clause covers `--keys` but not the record. On
  `--no-fingerprints` with `alice=creator:A,B,C bob=cosigner:A`, seat 0's line asks bob, whose kit gives two
  values, for `"THEIR_DEVICE_RECORD"`, and there is no clause. He passes with it and without it. The base prints
  the same line.
- **N-2.** Toolkit `95959157` `45-mr.md` L1908 says `--seeds "THEIR_SEED" THEIR_KIT_SEAT_CHECKS` alone "for a kit
  that holds every seed". On a `--no-fingerprints` card that kit gets `--keys THEIR_KIT_MK1_PLATES
  "THEIR_DEVICE_RECORD" …`. On a fingerprinted card an executor heir holding one seed gets the no-`--keys`
  form. The preceding clause ("only where … holds an mk1 plate or needs its device record") is the accurate
  rule; the example is loose.

## Advice table

"that" means THEIR_SEED = that seed only. "all" means every seed the kit holds, with the device records of the
seats they fill. Plates are the kit's bare as minted, and values are the kit notes' `--seat-check` lines. Every
row ran in bash, zsh and fish with identical results.

| # | Text | Holder / case | Result |
|---|---|---|---|
| 1 | Seat-map line, Scenario A | fp and nofp, `alice=creator:A,B,C`, each seat | fp: no `--keys`. nofp: `--keys THEIR_KIT_MK1_PLATES "THEIR_DEVICE_RECORD"`. all: exit 0 "verify: passed". that: exit 1 "no seed and no plate given" with remedy (ST-C8) |
| 2 | same, Scenario B | hot owner-heir, `--hot @0 --hot-child A:24`, `alice=creator:A,B`, nofp and fp | nofp: record printed (M-1 fixed); all with child 24/0 record at @0's path and B's at @1's: exit 0. fp: no `--keys`, exit 0. that: exit 1, hot-seat remedy |
| 3 | same | co-signer (`alice=creator:A,C bob=cosigner:B`; `bob=cosigner:B,C`), fp and nofp | `--keys` kept; plates and values: exit 0 at every kit; a multi-seed kit with one seed: exit 1 with remedy |
| 4 | same, shared form | `alice=creator:A,B,C bob=cosigner:A` fp | clause printed; alice leaving `--keys` out: exit 0; bob with plates and values: exit 0 |
| 5 | same | open heir alone (`carol=heir:C`, open) and shared with creator, fp and nofp | carol plates and values: exit 0; shared fp: clause, alice leaves `--keys` out: exit 0 |
| 6 | same | sealed heir alone | seat-line form (unchanged by the fold); the creator's lines: exit 0 |
| 7 | same | sealed heir sharing a seed, fp and nofp | fp: clause, alice exit 0, carol (bag plates) exit 0; nofp: record added for alice although her kit gives a value (M-1a), exit 0 |
| 8 | same | executor heir sharing seed A with alice, fp and nofp | fp: clause only because of carol (M-1b); alice exit 0; carol's kit has no card, and given one is refused exit 1 with remedy; nofp: record added for alice (M-1a), alice exit 0 with and without it |
| 9 | same | executor heir alone (seed A) | seat-line form; alice's lines exit 0 |
| 10 | same | helper (`dave=helper`) | holds no seed: never addressed by the line |
| 11 | same | template typed out of order (`or_d(pk(@1),…pkh(@0)…)`), fp and nofp | clause lands on stored seat 1 (B), the right line; alice and bob exit 0 |
| 12 | same, `upgrade` path (probe via `m13b_common::Up`) | OH, MULTI, MULTI with co-signer | the same forms as `create` |
| 13 | M-3 remedy | THEIR_KIT_SEAT_CHECKS / EXECUTOR_KIT_SEAT_CHECKS pasted after bob's plates, `verify` and `export` | the new text; following it (values with flags): exit 0 |
| 14 | same placeholder in the no-`--keys` form | alice, creator of every seed | the seed remedy (M-2); followed, exit 0 |
| 15 | N-1 manual spans | wrong-seat value; unconfirmed seed in `address` | binary ends "give it as `@0=`" and "or pass `--accept-unconfirmed-seeds`", as the manual now says |
| 16 | M-5 FOLLOWUPS | text only | Status `open`; the sentence scopes "Closed." to item (16) |

## Snapshots (Q3)

A script paired every `-`/`+` line in `64981ae6..2251067a -- crates/mr-cli/tests/snapshots/`. Undoing
` --keys THEIR_KIT_PLATES` before ` THEIR_KIT_SEAT_CHECKS` must give equality, and each `-` line must be a "not
checked against a seed" line. Result: 12 files, 91 lines, 0 mismatched.

| File | Lines |
|---|---|
| gs, pe | 16 each |
| 3of5 | 7 |
| decaying | 14 |
| older12 | 12 |
| stress | 16 |
| nums, oh, oh_tr, word1_abandon | 2 each |
| block_table_seeds, role_vault | 1 each |

All 91 are text only. Each card's kit for that seed holds every seed. The second seat line of
block_table_seeds and role_vault is a seed-checked seat, so it has no such line. No vector moved; the fold report
says `diff -r` matched, and that was not re-run here.

## Verified

- **RED (Q2).** `6a09f564` built separately; `jf8_c_r1_` rows: 5 run, 4 fail, 1 pass. Each fails for its own
  reason:
  - Scenario A: L134, `assert_ne!(exit, 2)`, clap "a value is required for '--keys …'".
  - Scenario B: L186, the same exit 2, from the dropped record.
  - Shared form: L300, no clause.
  - M-3: L251, the old "put the mk1 plates" text.
  - The guard row `jf8_c_r1_i1_a_kit_with_plates_keeps_keys` passes, by design.
- **M-4 mutation.** In a copy of `2251067a`, `seating.rs:1582` was changed to `matches!(f.filler,
  Filler::Seed(_))`. `jf8_pr64_4_` rows: 7 pass, and `jf8_pr64_4_a_value_confirms_a_hot_child_filler_too`
  fails at L950 `code(&o, 0)` with "warning: seat 0: unconfirmed …". The row's value now comes from alice's
  kit notes (`kit_values(&o, "alice")`, seat @1), not from the refusal's `sc:`. The proof holds.
- **Re-pins.** `jf9_printed_mr_commands_name_network` and `jf3_mi_no_fingerprints_check_names_record`
  tighten, and neither is weakened. `jf3_mi` adds `!contains("THEIR_DEVICE_RECORD")` on the fingerprinted card.
- **Indexing.** `unverified` records the stored seat, and `kits.held` is stored seats. The out-of-order template
  places the clause on the right line (row 11). `letter_prints[*at]` re-runs `nb.line` as at `create.rs:2406`.
- **TRACE (Q4), by script.**
  - Counts table: 26 rows; every row's columns sum to its Rows; the columns sum to the Total, 2628 (D 99, P
    1024, W 125, O 524, F 226, V 215, A 415).
  - JF8's 156 equals the 156 rows under the JF8 headings (12+8+17+1+25+13+75+5), with no duplicates and no
    non-`jf8_` names.
  - 165 `jf8_` fns repo-wide and 165 `jf8_` TRACE names, with no difference either way.
  - All 5 new quotes were found in their cited lines of the spec at `64981ae6`, which is unchanged at HEAD.
- **E58, FOLLOWUPS, manual.**
  - E58 "Part C: review r1 fold" matches the binary: the forms, the clause text, the M-3 text, the M-4 location,
    the 91 lines, and the N-1 spans.
  - FOLLOWUPS ST-C8 to ST-C12 match the binary and the review.
  - Manual `95959157`: the placeholder row's new text is byte-equal to the binary's. N-1's two spans match the
    message endings. N-2 is the one loose sentence.
- **Bare `<x>`.** None outside code spans in the added lines of `design/` (E58, TRACE, FOLLOWUPS, fold report)
  or the manual diff.
- **Not verified.** Vectors `diff -r` was not re-run. dash was not run: it is not installed, as in r1.
