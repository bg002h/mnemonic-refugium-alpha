**Journeys Critical fix review r1: RED (0C, 3I, 5M, 3N)**

(Persisted verbatim by the build thread.)

Scope: refugium `9af7aab..24202c3` (RED `b07dac8`, GREEN `8ee5c19`, docs `24202c3`) and toolkit `8e65756..9d272c4` (`45-mr.md`). The reported shapes are closed: J4 F1, J2 F1a-c, J7 F8, J6 F1/F3, a wrong seed beside a plate or record, an unrelated seed, a wrong passphrase, and a swapped map over plated seats. The fix works on cards with and without fingerprints, in every verb. The verdict is RED for three reasons. Two narrower shapes still pass `verify`, `member` and `address` with exit 0. And reading 2 refuses seeds in real multi-card and `held` flows with the wrong diagnosis, which the owner needs to rule on.

To find these I ran throwaway probes against the built `mr` (P1 to P10 and Q1 to Q5). I deleted them afterwards, along with their `target/debug/deps` artifacts. The tree is clean and `target/debug/mr` is unchanged.

## Critical

None.

## Important

**I1. A wrong hot parent (or the right one with a wrong passphrase) passes when the bundle list also names the parent's letter.**
- **Where:** `crates/mr-codec/src/seating.rs`, `Seater::extra_seeds`, the branch `if !seat_letter && self.card.named.contains(&l)`. `named` is built in `SeatingCard::of` and gets letter A from any non-hot letter entry, for example `A:84:0`, the parent's own single-sig account.
- **What:** Probe Q1 used the OH card (hot `@0` = child 24/0 of A, letter K) with bundle `[A:84:0, A/24/0→K:84:0]`. With `--seeds <wrong A>,B --keys <@0's plate or device record>`:
  - `verify` exits 0 and prints `verify: passed`.
  - `member` hands out the descriptor.
  - `address` prints an address.

  The only signs are two warnings: (d)'s "seed 1 … is not this card's parent, or its passphrase is wrong" and the reading-2 line "fills no seat: the bundle list names letter A; nothing on this card checks this seed". The second line is false, because the hot entry does check this seed. This is the J6 shape (a forgotten passphrase on the hot parent), and it is what the creator's closing-checklist `verify` exists to catch. Without the extra bundle entry the run is correctly refused (P3).
- **Fix:** do not exempt a seed whose letter is `card.hot`'s parent letter. Spec L7355 says "the parent's letter must name one seed on the card", so an unused seed of that letter is a wrong parent: refuse it in `verify`/`member`/`address` and warn in the recovery verbs. Add a JF row for it.
- **Owner decision?** No. This is a build gap inside E50's own intent.

**I2. A swapped seat map on a seat the Pubkeys TLV keys passes silently on a card with fingerprints.**
- **Where:** `seating.rs`, `Seater::a0`. On a card with fingerprints `would` filters by fingerprint only and never compares the letter. E50 reading 3 added the letter-over-fingerprint check only to plate- or record-filled seats in `a()`, and `e()` skips seats that are already filled.
- **What:**
  - P1: a fully keyed `wsh(multi(2,@0,@1,@2))` with letters `[B,A,C]`, run as `verify --set-id … --seeds A,B,C`. It exits 0 with "seed 1 → seat @0 (agrees with the card's xpub)" and `verify: passed`, with nothing on stderr.
  - P1b: only `@0` keyed and swapped with plated `@1`, seed A plus plates 1 and 2. `verify`, `member`, `address`, `member --for-spend` and `export` all exit 0 with no warning.

  Spec §7 `verify` L9913ff fails "on a seat whose fingerprint a given seed of another letter has" with no exception for filled seats. (a0) itself (L6181) admits a seed "(b), (c), (d) or (e) would seat there", and (e) is refused in the hand-out verbs. FIXLIST item 1 names "a card whose seat map swaps two letters".
- **Fix:** in `a0`, on a card with fingerprints, when a matching seed's letter is not the seat's: refuse in `verify`/`member`/`address` with `FingerprintOverLetter` (`verify_text` maps it already), and warn in `export`/`--for-spend` with the (e) text. Add a row.
- **Owner decision?** No. This is spec text.

**I3. Reading 2 refuses legitimate seeds in multi-card and `held` flows, with a misleading diagnosis.** (Owner decision.)
- **Where:** `extra_seeds` (the `_ => SeedFillsNoSeat` arm), and `plate_checked` for seat-letter seeds that belong to other cards.
- **What:** each of these runs exits 1 with "seed n … derives no seat's key: a wrong seed or a wrong passphrase? drop it or fix it":
  - P4: `verify` of one card given all the creator's seeds, one of them a sibling card's seed D. This is exactly what the printed checklist says to do: `guard.rs:2009`, "`--seeds <the seeds you hold>`".
  - P4h: the same seed D on a card whose bundle has a `held` entry ("every seed the heir holds").
  - The changed `m10a_seat_prec_b_fp` and `m10a_seat_extra_seeds_shared_letter_ok`: a second seed of a used letter, or two unused-letter seeds. These contradict L6355 ("nothing is refused on that account") and L6405 ("Two extra seeds that share a letter the seat map does not use are not refused") read literally.

  This fails closed, so no funds are at risk. But the text points a legitimate user at "wrong seed or passphrase", and the checklist leads them straight into it.
- **Fix:** see the E50 readings below. At minimum:
  - say "a wrong seed, a wrong passphrase, or another card's seed?";
  - reword the checklist line to "the seeds of this card's seats";
  - record the departure from L6355 and L6405 in the spec.

## Minor

**M1. `create` still silently ignores an unrelated seed of a letter no seat takes.**
- **Where:** `create_letters` (the new loop checks seat letters only).
- **What:** Q3: `create --seeds D` (no bundle entry names D) mints with exit 0 and never mentions seed 1. The seats print "typed, not checked" lines, but the seed itself is unmentioned. This is the remaining half of J7 F8.
- **Fix:** print "seed n (letter D, fp F) fills no seat and no bundle entry names it". Refuse unless a role or bundle entry names it.

**M2. Wrong diagnosis for a hot parent that shares a seat's letter.**
- **Where:** `create_letters` (E50 reading 6).
- **What:** Q4 re-ran the pre-GREEN `m13b_fold_r10` fixture: hot `@1` whose parent is a second A seed while `@0` is another A seed. `upgrade` now refuses "seed 1 (letter A, fp …) derives no seat's key: a wrong seed or a wrong passphrase?", with and without fingerprints. The refusal itself is justified by L7355, and the fixture change is sound. The text is not: the seed is not wrong, it shares a letter.
- **Fix:** when the seed is the hot parent (its child derives a seat's key), use the "two seeds of letter A / choose a parent whose letter no other seed has" text.

**M3. `member --for-spend` suggests seating a wrong seed.**
- **Where:** `seating.rs` `a()`, the `SeatVerb::ForSpend` branch.
- **What:** Q2: a wrong B with a fingerprint that is no seat's, on a card with fingerprints. Besides the disagreement warning it prints "seat 1: the seed's seating is `@1=seed 1`". Before E50 that hint only reached a seed (b) or (c) would seat. A seed that matches no fingerprint is not that seat's.
- **Fix:** skip the hint when `unmatched`.

**M4. The manual doesn't match the code in two places.**
- **Where:** `45-mr.md` "Keys and seeds".
- **What:**
  - It says `export` and `--for-spend` "warn … and keep the seed". `export` warns only of a seed whose letter is a seat's. A seed of an unused letter gets no warning (P4 export).
  - It gives the swapped-map refusal as "`… the card's seat map is wrong for this seat; re-engrave …`". `verify`'s text is "card letter B for seat 0 is wrong: seed 1, letter A, has its fingerprint; re-engrave …".
- **Fix:** reword both.

**M5. A wrong seed passes beside the right one on a keyed seat of a card without fingerprints.** (Owner decision, low priority.)
- **What:** P9: `--seeds A,A′,B,C` with `@0` keyed. `verify` passes with only the set-aside line "seed 2: seed 1 derives seat 0's xpub and is letter A's seed: set aside". This matches spec L6201. It is inconsistent with E50's "verify never passes a seed it did not check": on a card with fingerprints, A′ would be refused.
- **Fix:** either refuse a set-aside seed in `verify`/`member`/`address`, or keep the current behaviour and note it in E50.

## Nit

- **N1.** The seed lines print in the order seating found them, not by seat. P6 (one seed at two seats) prints "seed 1 → seat @1 (agrees with plate 1)" before "seed 1 → seat @0". Sort by (seed, seat).
- **N2.** In the read verbs, the refusal prints the master fingerprint of the bare seed. That is a 32-bit offline check of the words. It is allowlisted, `export` candidate labels already print it, and no secrets leak (Q5 grep: no passphrase and no words in `verify`/`member`/`--for-spend`/`export`/`create` output). Noting it only.
- **N3.** `SeedPlateDisagree` still says "plate k" when a device record filled the seat. This is the known J4 F11, acknowledged in E50.

## E50 readings: owner decisions

1. **(a) also checks seeds of the seat's letter whose fingerprint is no seat's.** Consistent with (a) L6219 and §7 L9913. "Left to a plate" (L6355, L9902) is about filling the seat, not exemption from the check. The L5560 shared-letter vector passes for Alice, Bob and the creator, including `export` (P5). **Recommend: accept**, with the spec text E50 proposes. Side effect: a seed of the same letter from another card, beside a plated seat, is refused in the hand-out verbs. Fold that into decision 2.
2. **Refusing an extra seed in `verify`/`member`/`address`.** This departs from L6355 and L6405 read literally, and it causes the false refusals in I3 (sibling-card seeds, `held`, other cards' seeds of the same letter). It is the only thing that closes J2's unrelated-seed and co-signer-plus-record shapes. **Recommend: keep it fail-closed**, but:
   - (a) change the text to name "another card's seed" and the remedy ("verify each card with its own seats' seeds");
   - (b) change the closing checklist from "<the seeds you hold>" to "<the seeds of this card's seats>";
   - (c) have the owner amend L6355 and L6405 to say these seeds are not refused for sharing a letter but are refused in the hand-out verbs as unchecked.

   A softer alternative: refuse an unused-letter extra seed only when no given seed was checked by any seat. That keeps the co-signer case closed and lets the creator's all-seeds run through. It is the owner's pick.
3. **Swapped map over a filled seat refused with (e)'s text.** Matches §7 `verify`. **Recommend: accept, and extend it to (a0) keyed seats (I2).**
4. **Per-seed `verify` lines.** Additive and mirrors the "plate k → seat @i" line. **Accept.**
5. **Warnings before the refusal.** **Accept.**
6. **`create`/`upgrade` refuse a seat-letter seed that fills no seat.** Consistent with L5523 and L7355. **Accept**, with the M2 text and M1's unused-letter case.
7. **Letter-reuse lines visit seeds that fill no seat.** Spec text, L9385 "for each seed of this card". **Accept.**
8. **The bundle-named exemption** (inside reading 2). **Accept, but exclude the hot parent's letter (I1).** `held` correctly exempts nothing.

## Old tests changed by GREEN

- **Justified, and the original assertions are kept in `export`:** `m10a_seat_prec_b_fp`, `m10a_seat_by_letter_no_search`, `m10a_seat_extra_seeds_shared_letter_ok`, `m10a_seat_a0_keyed_needs_fingerprint`, `m11_verify_fp_unmatched_no_plate`.
  - The new `verify` refusals in these encode decision 2. `_shared_letter_ok` now pins a refusal that L6405 read literally forbids.
- **`m13a_create_flag_passphrase`:** sound, and it asserts the passphrase is never printed.
- **`m13b_fold_r10` fixture:** sound per L7355 (see M2 for the text).
- **Snapshot:** two added seed lines only.
- **`m9_guard`:** the two new variants are added to the fixtures.
- **RED-to-GREEN edits to the JF tests:** additive only (two sub-cases).

None of these changes hides a regression.

## Exit codes and secrets

- Every new refusal exits 1 in `verify`, `member`, `address`, `create` and `upgrade`. The recovery verbs exit 0 with warnings. Consistent.
- Refusal and warning texts name only position, letter, 8-hex fingerprint, seat and plate. The letter-reuse hint names `--passphrase <n>=…` and never the value. Q5 confirmed nothing secret is echoed.

## Suite

- `CARGO_INCREMENTAL=0 cargo test --locked --workspace --no-fail-fast`, captured to `/home/claude/scratch-crit-review/suite.log`: **1,698 passed, 0 failed, 29 ignored**, 100 result lines, exit 0. This matches the implementer's figures.
- JF rows by exact name (`--exact`): mr-codec `jf_seating` 5 of 5, mr-cli `jf_wrong_seed` 13 of 13.
- `cargo fmt --check`: clean.
- `CARGO_INCREMENTAL=0 cargo clippy --locked --all-targets -- -D warnings`: exit 0.
- TRACE recount (8-column rows, escaped `\|` kept inside a cell, RETIRED rows excluded):
  - Total **1,631**: P 388, W 70, O 323, D 95, F 196, V 192, A 367.
  - JF **18**: P 12, W 4, O 2.
  - All 18 quotes are verbatim on their cited lines at `94d3854`.
  - All 18 test names exist exactly once and pass.
- One inaccuracy in the brief: the TRACE "Journeys fix log" rows landed in RED `b07dac8`, not in docs `24202c3`. That is fine.
- Probe logs: `/home/claude/scratch-crit-review/probe1.log`, `/home/claude/scratch-crit-review/probe2.log`. Spec extract used for quoting: `/home/claude/scratch-crit-review/spec.md`.

Files cited:
- `/home/claude/refugium-build/crates/mr-codec/src/seating.rs`
- `/home/claude/refugium-build/crates/mr-codec/src/guard.rs`
- `/home/claude/refugium-build/crates/mr-cli/src/seat.rs`
- `/home/claude/refugium-build/design/SPEC_ERRATA_mr_v0_1.md`
- `/home/claude/mnemonic-toolkit/docs/manual/src/40-cli-reference/45-mr.md`
