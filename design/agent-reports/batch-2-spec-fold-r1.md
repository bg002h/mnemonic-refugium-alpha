fold r1: closed 4/4 I; 7 M/N deferred; 0 stops

# mr-batch-2 spec, fold r1 (Opus): mr PR #115

Fold commit `99510426` on `spec/batch-2` (from `5b9e1c55`). Brief: coordinator `briefs/batch-2-spec-fold-r1.md`. Inputs: review r1 (`batch-2-spec-r1.md`); architect batch2-r1 (I-1 to I-4, final texts); architect batch2-md (B2-MD3 (a), B2-MD4 (a) and its placements only). No code or test changed. Line numbers are the fold commit's.

## What changed

- **I-1 (AT53, B2-MD2).** SPEC AT53 R1 L21969-21977 and R2 L21981-21983; the page "For a co-signer" R1 L22083-22092 and R2 L22096-22098 (`\"` kept); the gloss after AT53 L21999-22010. §12 B2-MD2 decided L34457-34458. E60 item 5's last sentence. WORDING B2-W7, B2-W8. FOLLOWUPS `mr-fold-j1-at53-other-set-card` Status. TRACE: `p13s_at53_text` re-quoted; new rows `p13s_at53_move_marked_lines_runs` and `p13s_at53_after_successor_then_move_runs` (Gate B2-MD2).
- **I-2 (AT4 passphrase source).** SPEC AT4 L21624-21635; the gloss L21643-21649 and L21664-21666 (input 3's note: the clause's `mr verify` placeholders are filled as the same line's `mr address`, and its `--seeds` leave-out rule). E60 item 4. WORDING B2-W6. TRACE `p13s_at4_passphrase_runs`: re-quoted, the APP leg re-sourced, OH, EX and CO legs added.
- **I-3 (B2-MD1).** SPEC §5c (d) L18986-18999: both `create` forms; `<path′>` deleted; the decided marker. §12 B2-MD1 (a)'s quote and a decided line L34428-34440. E60 item 8. WORDING B2-W13, B2-W14. TRACE: `p13s_hot_key_coin_text` and `p13s_hot_key_coin_runs` rewritten; new rows `p13s_hot_key_coin1_text` and `p13s_hot_key_coin1_runs`.
- **I-4.**
  - (a) Build impact (8) L34624-34632 and *Tests that change* item 8 L34523-34532: `check_paths(…, create: bool)`, `plates::hot_key_coin_remedy`, and the four test call sites. Grep at `3b84e918`: 6 call sites, 2 in code and 4 in tests, as input 3 lists.
  - (b) *Tests that change* item 1 L34490-34502: the two tests and their new `has`. Both currently `has` the old step with `--network testnet` and `{digest}`.
  - (c) Build impact (10) L34638-34652: `row_path_words`, `literal_simplify` and `b2_row_paths.rs`. New TRACE row `p13s_row_path_words` (Kind A, Gate B2-MD3; derived values, as input 3 says). `p13s_row_paths_literal_one` drops its codec clause.
- **MD3, MD4 (batch2-md).** §12 L34464 and L34469-34470 are marked decided (a). FOLLOWUPS `mr-batch-2-spec-must-decides` is `closed`, citing both reports and the answer each MD took.
- **Step 2: other lines the changed rules touch.**
  - SPEC L22010-22011: the label forms' "<set id>" and "D" are printed as written. This was added so the build does not take them for placeholders, since `at53(net, helper)` has no set id.
  - SPEC L31153 (B2-MD3 marker); §12 Status L34360-34361; the Must-decide header L34414-34421.
  - SPEC §12 TRACE paragraph L34553-34565: the file of `p13s_row_path_words`; 24→28 printed rows; that row listed "not printed".
  - SPEC Build impact (14) L34682 and L34685: 26→31 rows, 24→28 owed lines.
  - E60 item 8 (B2-MD4 decided) and item 10 (B2-MD3 decided).
  - TRACE: the preamble L7303-7308 (decided; who measured); **File.** L7311-7316; `p13s_at4_text` L7450 (the clause's placeholders filled).
  - FOLLOWUPS: L3499 (stale AT53 and page line numbers); `mr-batch-2-build-impact` (8), (10) and (14); `mr-batch-2-runs-owed` (25)-(28).
  - The comment in `scripts/trace-runs-rows.txt`.
- **FOLLOWUPS added.**
  - `mr-batch-2-spec-r1-deferred-minors` (`deferred-minor`, owner: the mr-batch-2 build) holds M-1 to M-4 and N-1 to N-3, titles quoted. M-4 stays r4 M-9 and N-1 is designed behaviour, both per batch2-md's placements.
  - `mr-batch-3-extra-plate-value-later-card` (`open`, owner mr-batch-3, ungraded, "likely Important"). It quotes input 3 verbatim and gives the measurement.

## Measurements (at `3b84e918` code, spec fixtures, scratch test in a detached worktree; all removed)

Every value input 3 cites was re-run, and each agrees: **0 differences, 0 stops.**
- **I-1 (a).**
  - MR: digest 2e8975b93f4f049e. It prints no order of a move, only the "given on other origin paths" line and the "mark the old ones 'old set 90ecb16b70a1bf19'" line.
  - MRA: digest e6ab9ac8d2072940. At Carol's kit, `--card MR` gives exit 0 with the addendum line and "verify: passed".
  - RED: adding `--card N` gives exit 1, "mr: card f79525197a3787c2 names no card given: it is not a later card of this set; ask the sender".
- **I-1 (b).**
  - M2 305f91dd23c07f1f prints two orders of a move, from 90ecb16b… and from 39bfa5f7…. M2A is 6d344a8265c31bd1.
  - `--card M2` gives exit 0.
  - RED: adding `--card N` gives exit 1 (in either order). Adding N's plates @0 and @1 gives exit 1, "mr: the seating rule fails: plate 4 at seat @0's path m/270028'/1'/0' carries fingerprint 8d8cd58a, but the card declares 7a768ffc for seat @0: …".
- **I-1 (c).** Y 0c3e0cad758e808f (with `--sibling S` only) marks S's lines 'old set 39bfa5f7e710d3fb'. YA is f0abf9970d7d960f. `--card Y` gives exit 0; adding `--card N` gives exit 1.
- **I-3.**
  - HK: exit 1, today's line. HK with the records at coin 1: exit 0, b8fbd1a37af18f36. HK5: exit 1, the same line naming record 1.
  - Mainnet with every key at coin 0: exit 0, b8fbd1a37af18f36.
  - RED, HK with only `--network main` and the mainnet tip: exit 1, "every key is at its seat's path on a test network: …; seat @1: record 1 is at m/270028'/1'/33', not at … m/270028'/0'/33'".
  - HK1: exit 1, the line input 3 gives, with today's tail. It is the same with the records in tpub or xpub form.
  - HK1 RED: exit 1, "every key is at its seat's path on mainnet: …". This holds with HK1's own coin-1 records and with records at coin 0.
- **I-2.**
  - OH: a8d0b1af514afae4 / 7efe56fbbb11dd61. OHA: e10cd16a10e650a3 / 215dbd4dca37b663. OHA has an "if new to this set, mk1 plate for seat @0" line.
  - The OH fill, the EX fill (Dave's value) and the CO fill each give exit 0 and "address (receive, index 0, shape 0 (id 2b996327)): tb1qw3utdksz3pvczzrl68w3ewkyvx456cn2wqqkwghjzt7ayamqswls8jz9jw".
  - Each RED gives exit 1, "mr: seat @0: filled by plate 1, but nothing on this card ties this key to this wallet: …".
  - COA prints "0 kit mk1 plates + 0 extra plates". The CO label reads "extra plate, set a8d0b1af514afae4, seat @0, seed B, sc:1151-…". The CO `verify` gives exit 0 with "record 1 → seat @0, sc:8ecd-fa30-d158-b4e6-a101-c0ec-a25e-9213". `--seat-check @0=sc:…` without a set id is accepted.
  - The APP leg, re-sourced, gives exit 0 with the address TRACE gives (id 59d8c1ce).
- **Code citations.** `create.rs` L4452 and L4467 call `sibling::every_kit_move`. The handout functions are as I-4 (c) describes them.
- **Not differences.**
  - Input 3's OH fill gives Alice's @1 value without her @1 plate. It passes, with "warning: seat @1: nothing fills it, so `--seat-check` value 1 checks nothing". The fuller literal fill, which adds her OH @1 plate, also gives exit 0, with no warning.
  - I gave `--seeds` one value per seed, where input 3 writes `"<B>,<F>"`. TRACE writes the measured form.

## Allowlist delta

- `scripts/trace-quote-allowlist.txt`: unchanged. It has no B2 entry, and no pre-existing row was stranded: 0 new, 193 allowlisted, as at r1.
- `scripts/trace-runs-allowlist.txt`: 4 owed lines added: `p13s_at53_after_successor_then_move_runs`, `p13s_at53_move_marked_lines_runs`, `p13s_hot_key_coin1_runs` and `p13s_hot_key_coin1_text`.
- `trace-runs-rows.txt`: those 4 rows added as "printed", and `p13s_row_path_words` as "not printed".

## Red by design

Exactly the three known, none new:
- `fh_items::fh_1_help_prints_the_procedure_word_for_word`
- `fi10_pointer::fi_help_prints_the_thirteen_procedures_word_for_word`
- `fj1_proc::fj1_proc_page_cosigner`

## Gate (fold tree, each run once, captured)

- `trace-quote-check.py`: exit 0; 4253 rows; 0 new / 193 allowlisted / 0 stale / 0 unparsed. `test_trace_quote_check.py`: exit 0, 22 OK.
- `trace-runs-check.py`: exit 0; 795 printed rows; 629 misses: 0 new / 629 allowlisted / 0 stale; 0 not listed; 0 unparsed. `test_trace_runs_check.py`: exit 0, 65 OK.
- `cargo nextest run --locked --no-fail-fast` (target `/scratch/cache/batch-2-spec-target`, kept): 4304 run, 4301 passed, 3 failed (above), 34 skipped. §12's recorded count still holds.
- `bash ci/code-docs-check.sh`: exit 0 (411 files scanned).
- `fold-i-clean-procedures.py --fold-j`, regenerated into a scratch tree: only "For a co-signer" changes, in 2 hunks, as Build impact (5) says.

## For the coordinator

- Input 3 places r1's AT5 design note (AT4's gap, in `member`) with mr-batch-3. The brief named only the extra-plate FOLLOWUP, so it is not filed.
- TRACE already names the signet fixtures "Y" and "YA", so the new row defines its own Y and YA inline and says so.
