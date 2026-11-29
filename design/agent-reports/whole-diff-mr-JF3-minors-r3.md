# Whole-diff adversarial review: JF3 Minors review fold r2 (round 3)

Scope: d53d990 (RED), 06da005 (GREEN), f407627 (docs) on 640a9aa; toolkit manual 12ed8bf.

## VERDICT: C=0 I=0 M=0 N=4

## Gates (foreground, CARGO_PROFILE_*_DEBUG=0; nextest absent on this box, so cargo test)
- mr-codec: 907 passed, 0 failed. mr-cli: 1,276 passed, 0 failed. All 7 jf3_r2_ rows pass. fmt and clippy -D warnings clean.
- jf3_mz_large_table_says_it_is_checking on the height axis: 8.4 s here (opt-level 2); no nextest slow-timeout config in the repo, so Windows CI at 2-4x is acceptable.

## Findings resolved
- M-1: real bug fixed, though the r2 report's stated cause was wrong. In upgrade (the only path where fps_added can be true) the `None` input is exactly the hot seat (uprun::seat_keys pushes None only for `Some(i) == hot`; a seed gives no key to upgrade). Now `!is_empty() && all(is_some_and(plate && fingerprint))`. Cases: md1 only (empty or Record seats) prints; records prints; plates all with fingerprint suppress; a plate without fingerprint prints; mixed plate and record prints; hot seat plus plates prints (new row; fails on old is_none_or: it printed the "those plates verify" text); seeds-only prints; create never has fps_added.
- M-2, N1: manual matches source (later/earlier-set text and example round arithmetic, needs-the-keys texts, create refusal, 1-based `key k, string i of n`).
- M-3: spec L10786-10788 verified (re-mint text); consents L10422-10428 and the two plain forms at L10425-10426 verified.
- N2 comment and row, N3 wording, N4 rows (O by design), N5 manual Debug (omits only the memo; `Evaluator {` prefix; fails on the old derive since the memo prints): resolved.
- Capital placeholders: member, --first-hot-child, --next grammar and prefix remedy, LETTER#FINGERPRINT are consistent across source, 5 re-pinned tests, E53, TRACE and the manual; no old remedy text remains in src/tests/scripts/ci; m14_regtest kit_consents unaffected (it keys on ": a hand-out needs " and backticks; "no consent at present" is not == "no consent", same as the old "no consent; ..." path). Fish-safe, no secrets, no mainnet.
- Scan bans: none of the listed tokens in the fold's added lines.

## Nits
- N-1. Manual (45-mr.md, new sentence near L1047): "`address`, `export` and `member` run without keys or seeds with ..." omits that a fully keyed card needs none (source: seat::fully_keyed gates all three).
- N-2. Manual L162-173: the edited paragraph now has one very long line ("... printed with the refusal. A record given beside the seat's seed ..."); cosmetic reflow.
- N-3. TRACE r2 M-1 row wording "when a seed supplies a seat (the hot seat ...)" is muddled; say "the hot seat (a seed's child, no plate)".
- N-4. Help doc comments keep `<letter>:<12|24>` (create.rs:198, upgrade.rs:179, hotrun.rs:30) and `[<digest prefix>:]<e>/<s>` (export.rs:60) while the remedies use WORDS/PREFIX; declared as synopsis grammar in E53, mirrored by the manual. Informational. The spec has no third form "needs no consent at present" (recorded as owner choice 1).
