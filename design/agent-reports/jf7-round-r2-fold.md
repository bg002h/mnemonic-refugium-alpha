# JF7 whole-round review r2 fold

Review: `whole-diff-mr-JF7-round-r2.md` (C=0 I=0 M=1 N=1). Branch `jf7-importants`.

## Shas

| Repo | Commit | Sha |
|---|---|---|
| mnemonic-refugium | RED | `223922b2` |
| mnemonic-refugium | GREEN | `9396ba42` |
| mnemonic-refugium | docs | `7279ea31` |
| mnemonic-refugium | this report | (the commit that adds this file) |
| toolkit (`tk-worktrees/jf7i`) | manual `45-mr.md` | `b5cb03e7` |

## Counts

- Gate (`mr-gate`, at GREEN): fmt 0, nextest 3131 run / 3131 passed / 31 skipped, doctest 0, clippy 0, rustdoc 0, vendor 0.
- Core rows (`scripts/regtest-spend/run.sh`, bitcoind 31.1): 31 run / 31 passed / 0 skipped, exit 0.
- Manual lint (`make lint`, from `docs/manual`): exit 0.
- Vectors: `mr vectors --out` then `diff -r`: only `m10a_seat_vec_a0_keyed_card.json` and `m10a_refuse_seat_keyed_needs_fingerprint.json` differed; both regenerated, `diff -r` then clean.
- TRACE counts re-summed by script: JF7 113 to 114, Total 2,454 to 2,455 (P 853 to 854); every row's columns sum to its Rows and the columns sum to the Total.

## RED evidence

`jf7_rr2_m1_wrong_seed_refusal_offers_the_mint_line_only_after_the_comparison` (`crates/mr-cli/tests/jf7_rr.rs`) at `223922b2`: FAIL at its "no bare `, or mint it: `mk encode`" assertion (`jf7_rr.rs:525`), `member` first. The refusal text was "seat @1, letter B: no given seed has its fingerprint; seed 2 has this letter but fp ce2c74e7, not the card's 59ead534: … , or mint it: `mk encode --xpub tpubDD6K…". Repro: `Fx::new(MULTI)`, `--seeds` owner 0 and another seed of letter B (`other(1, OTHER)`), a record at seat @1's path with the card's fingerprint and the xpub of a third seed (`other(2, OTHER)`), plate 2 and its seat check. The first draft used the wrong seed's own xpub, which hits the "fingerprint was mistyped" branch instead; the attacker xpub must be another seed's.

At GREEN the first gate run failed 4 tests (the two regenerated vectors' replay, `corpus_drift_gate`, `m10a_corpus_committed`); the second, after regenerating the vectors, failed `m10a_seat_vec_a0_keyed_card` on a prefix assertion in `m10a_seating.rs:2279`, re-pinned to the new clause. The third run is green.

## Findings to changes

- **M-1** (FOLLOWUP `mr-mint-line-after-fingerprint-mismatch-from-unverified-key`): `Error::SeatNoFingerprintSeed`'s text (`crates/mr-codec/src/error.rs`) now reads ", or, once its seat check matches the seat holder's (a plate minted from a record is only filled: nothing on this card ties its key to this wallet), mint it: `mk encode …`", the same clause as r1 A M-1, so the two refusals agree on R7-1(c). `seating.rs` is unchanged (the mint is built the same way; only the text changes). Row `jf7_rr2_m1_…` (`member` and `address`); the `m10a_seating.rs` prefix re-pinned; two vectors regenerated. Toolkit manual: the ", or mint it: …" sentence of the `--keys` text list carries the clause. FOLLOWUP closed `resolved 9396ba42`.
- **N-1** (bare `<helper>`): `design/SPEC_ERRATA_mr_v0_1.md` E57 B I1 reading now has `<helper>` in a code span. `agent-reports/jf7-round-r1-fold.md:91` left as a verbatim record.

## Docs

TRACE row (`jf7_rr2_…`), JF7 row and Total, errata E57 "Whole-round review r2 fold (`agent-reports/whole-diff-mr-JF7-round-r2.md`, C=0 I=0 M=1 N=1)", FOLLOWUPS (item closed; JF7 entry lists r2). The R6-9 line in FOLLOWUPS is untouched.
