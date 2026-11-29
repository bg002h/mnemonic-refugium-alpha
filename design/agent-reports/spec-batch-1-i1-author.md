# Spec batch 1 r1 I-1: author report

- **PR:** bg002h/mnemonic-refugium #88 (draft, assigned bg002h), "spec: batch 1 summary line never overstates (r1 I-1)".
- **Branch / head:** `spec/batch-1-i1-summary` at `2dc02b99` (base origin/master `3e2a9f13`).
- **Files changed:** `design/SPEC_refugium_mr1.md` (§7 `address` "Each path is simplified first" paragraph with worked examples; §4 status entry "Batch 1 build review r1 I-1" with Build impact (1), (2)); `design/PLAN_build_batch-1.md` (new §8, header pointer); `design/FOLLOWUPS.md` (`mr-batch-1-i1`, `mr-count-words-literal-one`).

## Gate output

This was run in a scratch worktree: origin/build/batch-1 `c749b94d` with this branch merged in. Toolchain 1.85.0 (clippy 0.1.85).

- I0: base `3732 tests run: 3732 passed, 31 skipped`; `--check` E 6, F 4, H 3, L 1 and K 1 (toolkit `8692e898`) all apply.
- I1 RED: `3 tests run: 0 passed, 3 failed`. Rows 1-8, 12 and 13 fail with exactly the advice's "Today" strings, and rows 9-11 pass. The CLI rows fail at slot 1 with `B and (D) now` and `2 of (B, D, (nobody)) now`.
- I2 GREEN: `17 tests run: 17 passed` (all B1 rows).
- I3: nextest `3735 tests run: 3735 passed, 31 skipped`. doc, fmt, clippy `-D warnings` and vendor-freshness are OK. trace-quote-check: `3673 rows … 0 new, 0 stale`, and its tests are OK. Regtest (Core v31.1): `31 passed`.
- K: the chapter scan, markdownlint, cspell and lychee are all clean.
- This branch alone: trace-quote-check `3656 rows … 0 new, 189 allowlisted; 0 stale`. No allowlist entry was needed.
- One spec edit came after the gate's merge (code spans around the hand-made examples). Re-checked: quote check clean, and the 288 spec-reading tests passed.

## Points decided that the advice did not cover

1. **"The two extra cases"** became codec rows 12 and 13. Row 12, `or[A, and[<open>, 0]]` reads "A now": a path that simplifies to a `0` is dropped by the existing filter. That follows from the advice's call placement, and the spec now says so. Row 13, `thresh(2, <open>, after height)` reads "anyone after height 1,260,000". Both CLI rows also assert slot 0, which is unchanged.
2. **One codec test that collects every mismatch.** RED therefore shows rows 1-8 failing individually, as the advice asks. One assert per row would stop at row 1.
3. **CLI fixture:** `hot_card(J4_SHAPE_1, …, "B,D,hot", &["--hot-cold-seed"])`. Two of the advice's assumptions do not hold: J1_TEMPLATE cannot host `--hot @2`, and without the flag `create` refuses. Letters are B and D. r1's "C" came from its own probe card. The before-fold reading is reproduced as `B and (D) now`.
4. **TRACE:** three O rows added to phase B1 (14 → 17, Total 3,048 → 3,051). No new phase row.
5. **Toolkit manual sentence (K1)** and an **SPEC_ERRATA entry (H3)** are included as edit blocks.
6. **Not acted on:** a simplified `and` can now hold a nested `and` (for example `and(lock, thresh(2, <open>, and(B, lock2)))`). It renders as nested `and`s do today, with locks ordered per level. This is presentation only, never a stronger condition.
