# Author report: FIX_xr_codec_refusals (FIX-xr-1, FIX-xr-2, FIX-xr-3)

Brief: coordinator `briefs/xr-fix-mr-123-author.md` (+ `briefs/xr-fix-mr-common.md`).
Base: mr origin/master fe4e09b8fb08da7f902b0bb88944c34a12882e0b. Worktree
/scratch/cache/wt-mr-fix-codec-refusals, branch `fix/xr-codec-refusals`.
Toolchain: cargo 1.85.0 (pin 1.85.0). Logs: /scratch/cache/xr-codec-refusals-logs/.
Toolkit manual read at origin/master 3982c148842dc6be3a48be9f6be1e7d6bc432865.

## Summary

`design/FIX_xr_codec_refusals.md` holds the three items in document order, each with its spec
delta, code delta, tests, TRACE rows and what the holder sees, as executed `git apply` blocks: A
(Critical s3 C-1, `RoleDecl::lists`), B (Critical s3 I-1 + Important s3-O1, `SeedKey::fills` /
`seed_key` and the hot/cold guardrail's call), C (Important s1 I-1, `check_tlv_handout`). 19 RED
rows: 12 fail on the base for the stated text, 7 controls or guard rows pass; all 19 pass with the
blocks. Whole suite with every block: 4568 passed, 0 failed (no test changes). Gate
`scripts/xr-codec-refusals-fix-gate.sh` committed: `apply red green` PASS, `each` PASS, and it goes
red on a broken row (`XR_GATE_BREAK=1`). No production code is on the branch.

Brief-specific checks:
- `hot::child_on_cold_seat` with `00000000`: row 12 (`fj3_zero_fp_child_on_cold_seat`) shows the
  right result (refused, by the key), so no STOP there.
- The manual's `lost-or-stolen` section restates §5f's seat test (45-mr.md L5425-5428): it takes
  clause (a); the FIX's section 8 item 3 gives the edit, wording [P].
- s3 M-1's recommended row is in (row 10), on an `upgrade`-made card; it catches plant P5.
- The verifier's wrong-fingerprint row is in (row 5), its text measured.

## Findings

- **Minor (STOP P5).** A hot-child parent that fills no seat, written `L#<8 hex>` with any
  fingerprint, is accepted (base and fix): the `used` check (`kits.rs:2557-2563`) passes any
  `L#fp` whose letter is the hot parent. Item A's new clause "(a fingerprint no seat of that letter
  has is refused as a seed no seat uses)" read literally covers that letter, so the clause and the
  code disagree there. Not changed by the FIX; the coordinator routes it (narrow the clause, or
  refuse/check the seatless parent's `L#fp`). Grade Minor: the plate the kit holds is the right
  seed's; only the label the role gives is unchecked.
- **Nit.** The report's quote of the s3 I-1 base verdict ("Whoever holds @0 cannot spend any shape
  alone") is not what the base prints ("Not an emergency today. Whoever holds seed B cannot spend
  any shape alone."); the FIX uses the measured text.
- **Observation (extends s1 I-1, no new grade).** On the base, `address --shape 0`, `member`,
  `member --for-spend` and `export` on item C's card with no `--network` also exit 0 (mainnet
  output from a signet card); rows 16-19 pin each.

## STOP / points for the coordinator (FIX section 10)

- P1. Manual wording: 45-mr.md L4507's `--role` row and L5428's `lost-or-stolen` parenthesis.
- P2. B-spec's comma in the ruling's scope list.
- P3. No errata entry (precedent `FIX_w14s2_s2b.md`).
- P4. TRACE Phase label `XRCR`; row 14 listed "not printed" in `scripts/trace-runs-rows.txt`.
- P5. The seatless hot parent's `L#fp` (Findings).
- Bookkeeping: the coordinator's script catalog row for the new gate (text below); the report's
  §7 FOLLOWUPS entries are not in mr's FOLLOWUPS at the base, so the FIX states the M-1 entry's
  closure conditionally, with exact text.

## Working notes (appended as I go)

- Manual check (brief, item B): `45-mr.md` L5425-5429 (the `lost-or-stolen` section)
  restates §5f's seat test ("(and, where both cards give fingerprints, the same
  fingerprint)"), so it takes clause (a). Its wording inside a parenthesis is mine: [P].
- Spec: the role grammar sentence "a shared letter `L#<8 hex>`" occurs once (L16883).
- s3 M-1 row (`fj3_zero_fp_lost_two_seeds_one_letter`): `create` refuses two seeds of one
  letter ("seat @1 and seat @3 are two different seeds with letter C: …"), so the row uses
  `upgrade`'s shared-letter vector card (`m13b_upgrade_vec_shared_letter_bip48`'s `shared()`).
  PASS on base; FAILS under plant P5 (`/scratch/cache/xr-s3/plants/P5-lost-fills-fp-compare.diff`):
  log `m1-plant-p5.log`. So the clause is now pinned; the planted fault prints a wrong verdict.
- `child_on_cold_seat` check (brief item B): row `fj3_zero_fp_child_on_cold_seat` (seat @2's key
  child 24/0 of seed B, record fingerprint real vs `00000000`, `--seeds` B): both refused,
  exit 1, "seat @2 is child 24/0 of seed B: a BIP-85 child may fill only the hot seat", on
  base. Reading: `hot.rs:617` compares the seat's fingerprint with each child's master
  fingerprint (a `00000000` matches no child but with probability 2^-32), and the xpub test
  (`hot.rs:618-624`) still runs. No wrong result: no STOP here. The row is kept as a guard row.
- GREEN probe, all four patches applied: the 16 new rows `16 tests run: 16 passed`
  (`green-probe1.log`). The patches are rustfmt-clean (`cargo fmt` left src unchanged).
- FINDING (edge case of item A's new clause, pre-existing code): a hot-child parent that fills
  no seat, written with a wrong fingerprint, is accepted. Probe on `m10a_kits`' `oh_hot` card
  (`K,H`, hot @0 = child 24/1 of A; A fills no seat): `alice=creator:A#deadbeef,H` with
  `bob=heir:H` gives `Ok`, alice's kit holding {0, 1}, on the base AND with the fix (also with
  a Fingerprints TLV on the card). Cause: the `used` check (`kits.rs:2557-2563`) passes any
  `L#fp` whose letter is the hot entry's parent (`card.hot.is_some_and(|h| h.parent ==
  s.letter)`), with no fingerprint test. The new clause says "a fingerprint no seat of that
  letter has is refused as a seed no seat uses"; read literally it covers this letter (it has
  no seat, so every fingerprint is one no seat has), and the code accepts. The FIX does not
  decide whether the clause reaches a seatless hot parent (refuse `A#<any>`? accept only the
  parent's own fingerprint, which the card may not carry?). STOP, routed to the coordinator;
  the FIX keeps the report's clause text unchanged and lists this under "Not in this FIX".
- Whole suite with every block applied (all three items' code, tests, spec, TRACE):
  `cargo nextest run --locked --workspace -j 8 --no-fail-fast` ->
  `Summary [ 659.403s] 4564 tests run: 4564 passed (2 slow), 34 skipped` (`green-full.log`).
  No existing test changes (the FIX's "Tests that change" is empty, found by this run).
- TRACE: 15 new rows, Phase `XRCR`; `trace-quote-check.py` 0 new misses (`tqc1.log`);
  `trace-runs-check.py` flagged `pr35_tlv_handout_later_shape_address_refused` (hint: the
  refusal's "rerun with … `--network …`"); listed "not printed" in
  `scripts/trace-runs-rows.txt` (the refusal names flag values, no command; the existing
  `pr35_tlv_handout_vec_*` rows quoting the same refusal are unlisted). Then exit 0 (`trc2.log`). [P]
- Item C, four rows of mine (the per-card ruling and the spec sentence's other verbs):
  `address --shape 0`, `member`, `member --for-spend`, `export` on the two-shape signet card
  with no `--network`: each exit 0 on the base (a mainnet address / member / spending member /
  export from a signet card), each refused with the TLV text with C-code (`c-red2.log`,
  `c-probe2.log`). So s1 I-1 reached every hand-out verb, not only `address --shape 1`.
- Applied state (every block): `cargo fmt --all --check` 0, `cargo clippy --locked --workspace
  --all-targets --all-features -- -D warnings` 0, `RUSTDOCFLAGS="-D warnings" cargo doc --locked
  --workspace --no-deps --document-private-items --all-features` 0, `bash ci/code-docs-check.sh` 0,
  trace-quote-check 0, trace-runs-check 0.
- Doc structure: one section per item, so the blocks run in document order A, B, C, then
  Z-followups (the brief's "in document order A, B, C"); every block also applies alone on the
  base (gate `apply`).
- Base text correction: the report quotes the base verdict of s3 I-1 as "Not an emergency today.
  Whoever holds @0 cannot spend any shape alone"; the base prints "Not an emergency today. Whoever
  holds seed B cannot spend any shape alone." (`red-probe1.log`). The FIX quotes the measured text.
- Gate script `scripts/xr-codec-refusals-fix-gate.sh` exempted in `ci/code-docs-exempt.txt` (it
  names the FIX document, a docs file), as `creator-warn-fix-gate.sh` and `s2b-fix-gate.sh` are.
  The coordinator's script catalog (`scripts/catalog/mnemonic-refugium.tsv`) has no row for it;
  it lives in the coordinator repo, outside this branch, so the row is the coordinator's to add:
  `mnemonic-refugium	xr-codec-refusals-fix-gate.sh	scripts/xr-codec-refusals-fix-gate.sh	Gate for design/FIX_xr_codec_refusals.md: extracts its blocks and RED table; apply, red, green, each (and built on the build branch); env XR_GATE_LOG, XR_GATE_BREAK=1 self-test.	bash scripts/xr-codec-refusals-fix-gate.sh [apply|red|green|each|built ...]`
- Gate at commit (FIX restructured per item): `bash scripts/xr-codec-refusals-fix-gate.sh`
  (apply, red, green) -> `GATE: PASS (apply red green)`: every block applies alone and in order;
  trace-quote-check, trace-runs-check, fmt ok; red 19/19 as the table states (12 FAIL for the
  stated text, 7 PASS); green 19/19 PASS (`gate2.log`).
- Gate self-test: `XR_GATE_BREAK=1 … red` (the A-tests block's wrong-fingerprint text broken) ->
  `FAIL red row  5 A m10a_kit_fp_spelling_wrong_fp_refused: FAIL (want PASS) -- failed`,
  `GATE: FAIL`, exit 1 (`gate-break.log`).
- Per-item independence: `bash scripts/xr-codec-refusals-fix-gate.sh each` -> each item's code and
  tests blocks alone make its own rows pass, `GATE: PASS (each)` (`gate-each.log`).
- Whole suite, every block applied: `cargo nextest run --locked --workspace --all-targets
  --all-features --no-fail-fast -j 8` -> `Summary [ 597.323s] 4568 tests run: 4568 passed (1 slow),
  34 skipped` (`green-full2.log`); tree reverted clean after.
- Gate `apply` re-run after the doc's last prose edit: `GATE: PASS (apply)`; the extracted blocks
  are byte-identical to the ones run above.

Counts: Critical 0, Important 0, Minor 1, Nit 1; STOP points 5 (P1-P5).
