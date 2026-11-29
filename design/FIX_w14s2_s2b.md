# FIX: W14S2 S2b epoch-move boundary errata (E1-E6)

Decision source: `/scratch/code/shibboleth/refugium-coordinator/coordinator/agent-reports/architect-s2b-reminder.md` (Opus architect, S2b, answers Q1-Q6 and M1). The 50% reminder is a wallet behaviour (wallet staging S3), not an mr behaviour. mr's boundary B_s(e) is unchanged. This fix renames the boundary "epoch-move boundary" in the spec, the codec API spec, rustdoc and the toolkit manual, and corrects the heir-path sentence on V (M1). No behaviour change; no RED rows.

Item 2 note: block time: no mr change (every default lock is height-based; author report).

## Errata

Each old text is replaced by the new text exactly. Line numbers are in the file as it stands at head 2ca9442e.

- **E1** `design/SPEC_refugium_mr1.md` L37089-37091. Replace "The reminder boundary of these values is" with "The epoch-move boundary of these values is". After "item 4 defines it and reports it." add " It is not the holder's refresh reminder: the wallet raises that per coin at half the wait to the coin's first path no creator key is needed for (S2b; Brian 2026-11-05), and `mr` prints none."
- **E2** `design/SPEC_refugium_mr1.md` L37212. Old: `4. **The reminder boundary** (S6, S11, S12, S15, S21; W95, W96, W97; U11, U13).` New: `4. **The epoch-move boundary** (S6, S11, S12, S15, S21, S2b; W95, W96, W97; U11, U13).`
- **E3** (architect M1) `design/SPEC_refugium_mr1.md` L37174-37176. Replace "On V only path 4 (carol) is an heir path; the emergency key's path 2 is the creator's." with "On V paths 3 (bob) and 4 (carol) are heir paths; the emergency key's path 2 is the creator's. Items 3 and 4 read only heir paths with an `after()`, so on V only path 4 takes part."
- **E4** `design/SPEC_mr_codec_api.md` L556 heading. Replace "The reminder boundary" with "The epoch-move boundary".
- **E5** rustdoc only. `crates/mr-codec/src/current.rs` L159 and L164, `crates/mr-codec/src/unlock.rs` L109. Replace "reminder boundary" with "epoch-move boundary".
- **E6** toolkit manual `docs/manual/src/40-cli-reference/45-mr.md` (origin/master), prose L2639 and L3696. Replace "a reminder boundary" with "an epoch-move boundary". Prose, not printed output; kept in lockstep.

## Follow-ons (coordinator answer, 2026-11-05)

The TRACE and coverage rows quote E1's spec sentence, so they follow it:

- `design/TRACE_mr_v0_1.md` L7875: replace "The reminder boundary of these values is" with "The epoch-move boundary of these values is".
- `design/PLAN_w14s2_s2-coverage.tsv` L5: replace "The reminder boundary of these values is" with "The epoch-move boundary of these values is".

`design/SPEC_ERRATA_mr_v0_1.md` and `design/FOLLOWUPS.md` are historical records and keep the old wording.

## Gate

(a) `cargo nextest run --locked` full suite green.
(b) `grep -rn -i 'reminder boundary' design/ crates/` empty, excluding `design/agent-reports/`, `design/FIX_w14s2_s2b.md`, `design/SPEC_ERRATA_mr_v0_1.md` and `design/FOLLOWUPS.md` (historical; they quote the old text).
(c) the 24 `w14s2s2_(boundary|current)` rows (21 mr-cli + 3 mr-codec) unchanged and green.

Coverage: the gate does not cover the wallet reminder (S3's rows).
