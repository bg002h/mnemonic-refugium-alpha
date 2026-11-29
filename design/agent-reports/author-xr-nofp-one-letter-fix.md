**⚠ 1 Critical of my own (`upgrade --no-fingerprints` mints the C-A card from `00000000` records: FOLLOWUPS `xr-nofp-upgrade-zero-one-letter`), 1 Important (existing cards of this kind stay misread: FOLLOWUPS `xr-nofp-existing-cards-one-letter`), and STOP S-1 blocks the build (the remedy in an addendum or a carry-over).**

# Author report: FIX_xr_nofp_one_letter (mr-9, architect c3 C-A)

Base: origin/fix/xr-codec-refusals bcb69496ac1e325f770c5b4b6ac1a89720e3327f (mr#172). Worktree
/scratch/cache/wt-mr-fix-nofp-letter, branch fix/xr-nofp-one-letter. Logs under
/scratch/cache/nofp-letter-logs/.

## Progress (appended as I go)
- Base builds (cargo 1.85.0, --locked). Refusal sites read: seating.rs `create_letters`
  (LetterTwoSeeds at :5743 (seeds) and :5800 (seats); the pair loop skips `00000000` at :5762-5767
  and skips a `None` fingerprint at :5757).
- Scratch fix (a new `Error` variant raised in `create_letters`' seat-pair loop, before the
  `(Some, Some)` match) built; base and fix binaries kept as /scratch/cache/nofp-letter-logs/mr-base
  and mr-fix. First-card cells run by /scratch/cache/nofp-letter-logs/first.sh (48 cells, out
  first-base.txt, first-fix.txt). Keys without an origin are refused at parse ("an xpub without its
  `[fingerprint/path]` origin"), so a seat's fingerprint is always real or `00000000`.
- First-card cells (48, first-base.txt / first-fix.txt): on the base, every cell where a seat of
  letter B has a `00000000` record and no given seed derives its key mints (exit 0) once
  `--accept-typed-letter` covers it, two seeds or one; without that consent the base refuses with
  the typed-letter refusal (consent only). Under the fix all those cells refuse with the new
  refusal, before the typed-letter one (it sits in the seat-pair loop beside `LetterTwoSeeds`).
  Real/real cells, seed-given-at-both cells and the given-seeds-differ cells are unchanged.
- Chain cells (128, chain.sh, chain-base.txt / chain-fix.txt; parents PB = the base-minted C-A card,
  PC = one seed z at B@0 and B@3, `00000000` records, minted under the fix with `--seeds z`):
  addendum, carry-over and room-with-`--no-fingerprints` mint on the base and refuse under the fix
  wherever a B seat's record is `00000000` and no seed derives it; room without the flag (TLV on)
  mints on both (the remedy works there). A NEW seat taking a letter the chain already uses is
  refused on base and fix by the chain letter-reuse rule (64 addendum cells, add.sh), so in a
  chain run the two seats are always seats the card it follows already has.
- FINDING -> STOP S-1: an addendum and a carry-over of a card without the TLV write none whatever
  the flag (create.rs:1638-1644, chainrun.rs:1125-1133; my chain runs did not pass
  `--no-fingerprints` at all), so the ruled remedy "drop `--no-fingerprints`" is a dead end there.
  The rule decides the refusal; the remedy those two runs give is undecided.
- upgrade (scratch row, zz_explore.rs.keep): `upgrade --no-fingerprints` of an md1 without the TLV,
  seeds C1 and C2 at @1 and @2 under one letter C, `00000000` records, per-seat paths, with
  `--accept-typed-letter` and `--same-seed`: exit 0 on the base (the same hole; `create_letters`
  skips `00000000` and `UpgradeSharedLetterNoFingerprints` is reached only by two real, different
  fingerprints). Not widened: FOLLOWUPS entry.
- Side observation (not this item): the same-seed guardrail reads two `00000000` seats in one
  `multi` as "one seed (equal master fingerprints)" and asks for `--same-seed`; conservative, not
  a funds hole; reported for the coordinator only.
- Cell verdicts, classified by /scratch/cache/nofp-letter-logs/summ.py (tables first-table.md,
  chain-table.md; no unclassified outcome). First cards (48): mints->mints 9, mints->NEW 10,
  typed-letter consent->NEW 10, typed->typed 1, two-seeds (seats) unchanged 10, two-seeds (given
  seeds) unchanged 8. Chain (128): mints->mints 52 (16 of them room without the flag, the TLV on),
  mints->NEW 36, two-seeds unchanged 40. Every cell that mints under the fix is a one-seed cell
  whose seed is given or whose two records carry the same real fingerprint, or a room successor
  with the TLV: the rule holds in every cell run.
- Drafted: the refusal text (P-1), the variant name (P-2), 14 rows in a new
  `crates/mr-cli/tests/fj3_nofp_letter.rs`, 14 TRACE rows (phase `XRNL`; trace-quote-check and
  trace-runs-check: 0 new misses), the §5c spec item, three FOLLOWUPS entries, the manual delta
  (L2849 flag row; L3443-3445 letter check; the neighbour refusal is not in 45-mr.md at f42e686d),
  and `scripts/xr-nofp-one-letter-fix-gate.sh` (adapted from the xr-codec-refusals gate).
- Gate run 1 (66b6af95): apply ok; red: row 4 (`fj3_nofp_letter_one_seat_seed_given_refused`) failed
  on the base for another reason, the role-spelling refusal (seat @0 then carries its seed's real
  fingerprint and seat @3 `00000000`), not `left: Some(0)`; green: 14/14. Fixed in the row (alice's
  role spelled `B#<fp>,B#00000000`, as `create` asks); the row then fails on the base with
  `left: Some(0)` (it mints). Rows 1-3, 5-14 were as stated.
- Whole suite with A-code only: 4584 run, 4583 passed, 1 failed, `m9_guard_separators_error_display`
  ("no fixture for [\"LetterNotComparedNoFingerprints\"]"): block A-code carries its fixture. Clippy
  `-D warnings` and fmt clean with every block.

## Result

FIX document `design/FIX_xr_nofp_one_letter.md`; gate `scripts/xr-nofp-one-letter-fix-gate.sh`
(on 98564e27: `GATE: PASS (apply red green)`; `XR_GATE_BREAK=1 ... red`: row 8 FAIL, `GATE: FAIL`).
RED on the base: 8 rows FAIL for the stated text, 6 PASS; GREEN: 14/14.

## STOPs
- **S-1 (blocks the build):** an addendum and a carry-over of a card without the TLV write none
  whatever the flag (`app/create.rs:1638-1644`; `chainrun.rs:1125-1133`), so the ruled remedy
  "drop `--no-fingerprints`" is a dead end there; the rule decides the refusal, not its remedy.
  Options found by running: give both seats' seed with `--seeds` (mints when one seed; two seeds
  then meet "seed 1 and seed 2 are two different seeds …"), or a room successor without the flag
  (carries the TLV), or both. The FIX's code raises the first card's text there until answered;
  rows `fj3_nofp_letter_carry_over_refused` and `fj3_nofp_letter_addendum_refused` check the head.

## Open points for the reviewer
- P-1 the refusal's words: "seat @<a> and seat @<b> have letter <L>, but `create` cannot tell
  whether they are one seed: no given seed derives both keys, and a record's `00000000` is no
  fingerprint to compare; a card without fingerprints reads one letter as one seed, so drop
  `--no-fingerprints`" (neighbour quoted in FIX §1.1).
- P-2 the variant name `LetterNotComparedNoFingerprints` (a variant of the existing `Error`, read as
  no new type).
- P-3 the names: test file `fj3_nofp_letter.rs`, rows `fj3_nofp_letter_*`, TRACE phase `XRNL`, the
  three FOLLOWUPS slugs.
- P-4 the manual sentences (L2849 flag row, L3443-3445 letter check).

## Observations (not filed)
- The same-seed guardrail reads two `00000000` seats in one `multi` as "one seed (equal master
  fingerprints)" and asks for `--same-seed`: conservative, no funds hole.
- The neighbouring refusal prints stored seat numbers ("seat @{a}"), as the new one does.

Counts: Critical 1, Important 1, Minor 0, Nit 0, STOP 1, open points 4, observations 2.
