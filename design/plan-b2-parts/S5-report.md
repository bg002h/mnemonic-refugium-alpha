# S5 report: items 8 and 12 (coin lead, `--hot-key` record text, NOFP note)

Branch `sec/b2-s5` on `b37ba612`. Tests in `crates/mr-cli/tests/p13s_items.rs`
between `// ---- section S5 begin ----` and `// ---- section S5 end ----`
(helpers prefixed `s5_`, no top-level `use`). Commits: `95305e0c` s5: tests;
`c6f7c63f` s5: TRACE and lint lists; this report the third.

## (a) Rows and changed tests

RED: run on D's src (`git checkout 53b68195 -- crates/mr-codec/src crates/mr-cli/src`),
then restored (`git status --short crates/*/src` empty). Mutations: measured on
C's src, each applied alone, the 12 rows and changed tests run, reverted.

| row | file | new/changed | (R)/(P) | RED at D (first failing assertion) | mutation | runs lint verdict |
|---|---|---|---|---|---|---|
| `p13s_create_coin_lead_text` | p13s_items.rs | new | (P) | CL0's line `starts_with("mr: " + §4 mainnet lead + "seat @0: …")`: D prints "…on mainnet: rerun with `--network main`; seat @0 …" | S5.M1, M2, M3, M8 | runs nothing printed (allowlisted) |
| `p13s_create_coin_lead_runs` | p13s_items.rs | new | (P) | CL0's line `starts_with("mr: " + S5_LEAD_MAIN)` (the advised flags are taken from that line) | S5.M1, M2, M3, M8 | runs nothing printed |
| `p13s_hot_key_coin_text` | p13s_items.rs | new | (P) | `assert_eq!(line, S5_HK_LINE)`: D ends "…on mainnet: rerun with `--network main`" | S5.M4, M6, M7 | runs nothing printed |
| `p13s_hot_key_coin_runs` | p13s_items.rs | new | (P) | the same `assert_eq!` on HK's line, before the paths are taken from it | S5.M4, M6, M7 | runs nothing printed |
| `p13s_hot_key_coin1_text` | p13s_items.rs | new | (P) | `assert_eq!(line, S5_HK1_LINE)`: D ends "…on a test network: rerun with `--network signet`, `--network testnet` or `--network regtest`" | S5.M5, M6 | runs nothing printed |
| `p13s_hot_key_coin1_runs` | p13s_items.rs | new | (P) | the same `assert_eq!` on HK1's line | S5.M5, M6 (also M1, M8 through its RED pin's lead) | runs nothing printed |
| `p13s_nofp_note_text` | p13s_items.rs | new | (P) | NPW's Carol notes: count of lines == §6's note is 0, not 1 | S5.M9 | runs nothing printed |
| `p13s_nofp_note_remint_chain_runs` | p13s_items.rs | new | (P) | `expect("the re-mint in order")`: APW's Carol note holds no "who mints this set's cards again in order from its first card, …" (the flags are taken from it) | S5.M9 | runs nothing printed |
| `jf5_5_create_other_coin_keys_say_rerun_with_network` | jf5_items.rs | changed (both leads to §4's text) | — | `has(…, new test-network lead)` | S5.M1, M2, M3, M8 | not a TRACE runs row |
| `jf6_r6_3_create_every_key_off_keeps_the_lead` | jf6_items.rs | changed (lead to §4's text) | — | `has(…, new test-network lead)` | S5.M3 | not listed |
| `jf8_pr64_14_a_record_at_the_other_coin_types_path_is_named_so` | jf8_pr64.rs | changed (line = `p13s_hot_key_coin_text`'s, "mr: " included) | — | `has(…, the new line)` | S5.M4, M6, M7 | not listed |
| `jf6_s50_14_nofp_kit_note_on_a_wrong_letter` | jf6_items.rs | changed (note literal to §6's text) | — | `assert!(kit_block(&o, "bob")….contains(note))` | S5.M9 | not listed |
| `jf5_q3r1_n6_create_other_coin_remedy_is_said_once_when_the_lead_has_it` | jf5_items.rs | **unchanged** | — | passes at D and C, by design (below) | — | — |
| `jf6_r6_3_create_mixed_networks_names_the_odd_key` | jf6_items.rs | unchanged (control) | — | passes at D and C; per-key hint kept | — | — |

`jf5_q3r1_n6` stays unedited: it does not pin the old lead text. Its strings
are `REMEDY` ("rerun with `--network signet`, `--network testnet` or
`--network regtest`", counted once in stderr) and the prefix "every key is at
its seat's path on a test network: ". Both are substrings of the new lead, and
the new lead still says the remedy once, so its claim (the remedy appears once,
not once per key; the mixed case keeps the per-key hint) still holds as
written. Rewriting it would add nothing that `jf5_5` and
`p13s_create_coin_lead_text` (which also counts "rerun with" once) do not pin.
`jf8_pr64_codec`'s three rows and `pr51_check_d_two_records_one_path_refused`
are left untouched, as the brief says.

Mutations (each a one-line change on C's src):
- S5.M1: `crates/mr-codec/src/plates.rs:1989`: `Some(0) =>` -> `Some(7) =>` (create_coin_lead). Kills `p13s_create_coin_lead_text`, `_runs`, `jf5_5`, `p13s_hot_key_coin1_runs`.
- S5.M2: `plates.rs:1991`: `and a mainnet tip in` -> `and a tip in`. Kills `p13s_create_coin_lead_text`, `_runs`, `jf5_5`.
- S5.M3: `plates.rs:1996`: `and that \` -> `\`. Kills `p13s_create_coin_lead_text`, `_runs`, `jf5_5`, `jf6_r6_3_create_every_key_off_keeps_the_lead`.
- S5.M4: `plates.rs:2010`: `Some(0) =>` -> `Some(7) =>` (hot_key_coin_remedy). Kills `p13s_hot_key_coin_text`, `_runs`, `jf8_pr64_14_a_record…`.
- S5.M5: `plates.rs:2019`: `again on it and rerun` -> `again and rerun`. Kills `p13s_hot_key_coin1_text`, `_runs`.
- S5.M6: `crates/mr-codec/src/app/create/hotrun.rs:830`: `true)?` -> `false)?`. Kills `p13s_hot_key_coin_text`, `_runs`, `p13s_hot_key_coin1_text`, `_runs`, `jf8_pr64_14_a_record…`.
- S5.M7: `crates/mr-codec/src/hotrecord.rs:262`: `crate::plates::coin_of(&r.path)` -> `Some(1)`. Kills `p13s_hot_key_coin_text`, `_runs`, `jf8_pr64_14_a_record…`.
- S5.M8: `crates/mr-codec/src/app/create.rs:1262`: `create_coin_lead(coin_lead)` -> `create_coin_lead(Some(1))` (review r2 N-1's argument). Kills `p13s_create_coin_lead_text`, `_runs`, `jf5_5`, `p13s_hot_key_coin1_runs`.
- S5.M9: `crates/mr-codec/src/kits.rs:60`: ` and in its holder's `--role`` -> `` (removed). Kills `p13s_nofp_note_text`, `p13s_nofp_note_remint_chain_runs`, `jf6_s50_14`.

How the (P) rows take their advice from printed text: each `_runs` test asserts
the printed line is the spec's text. It then takes the backticked flags
(`--network main`, `--network signet`, `--network testnet`, `--height`,
`--time`; the note's `--seat-map` and `--role`) and the named paths ("not at
this seat's path <p>", "give the hot child's records at <paths> only") out of
that line, and fills the row's own command with them. The runs lint cannot
judge partial advice (its known limit), so each row holds
`["<row>", "runs nothing printed"]`. None is an (R) row.

## (b) STOPs

None. Every program text at C equals the spec's (the expected texts are literals copied from §4 *Admission*, §5c (d) and §6), and every measured value TRACE gives held: set ids 228fcfb56eafb25c, b8fbd1a37af18f36, 81424ee4d48435b5 and a7b8e6ef825766bb, and every refusal text.

## (c) TRACE cell changes

- `p13s_create_coin_lead_runs`, Rule cell. "… CL0's command with each record exported again at the seat's path its line names (`m/270028'/1'/i'`, the "if not" branch): exit 0; CL1's command with `--network signet` and the signet tip 323000/1793000000: exit 0. RED: …" became "… (`m/270028'/1'/i'`, in the signet form, the "if not" branch): exit 0, set id 228fcfb56eafb25c; CL1's command with `--network signet` and the signet tip 323000/1793000000: exit 0, set id 228fcfb56eafb25c; CL1's command with each record exported again at the seat's path its line names (`m/270028'/0'/i'`, in the mainnet form, CL1's "if not" branch): exit 0, set id 228fcfb56eafb25c; each run takes its flags (`--network …`, `--height`, `--time`) and paths out of the printed line. RED: …". Why: rule 8. CL1's lead has an "if not" branch too, and no leg ran it. The set ids are measured.

## (d) Added rows

None. The only uncovered input (CL1's "if not" branch) went into the existing row as a leg (c). The orders in scope are covered: the key-path check before the `--hot-key` path check (the RED pins of `p13s_hot_key_coin_runs` and `_coin1_runs`), and only the first record named (HK5).

## (e) Candidate B2-PLAN-OPENs

None. One probe settled a possible question. CL0's "if not" branch, with records exported at `m/270028'/1'/i'` in the **mainnet** xpub form (a device still set to mainnet), on `--network signet`, gives exit 0. So the advice works whatever form the device exports. The row keeps the signet form.

## (f) FOLLOWUPS deferred minors naming these rows or texts

- `mr-batch-2-spec-r2-deferred-minors` N-1 ("`create_coin_lead(coin)`'s argument has no named source"): built with `p13s_create_coin_lead_text` / `_runs`. CL0 (coin 0) and CL1 (coin 1) cover both coins, and S5.M8 (the argument fixed at `Some(1)`) kills both rows. Propose: closed by GREEN C.
- `mr-r262-deferred-minors` M-4 (re-graded Important, moved to `mr-pre1013-sweep-importants` item (8)): built with `p13s_hot_key_coin_*` and `p13s_hot_key_coin1_*` (B2-MD1). Propose: closed by GREEN C.

## (g) Commands and results

Environment: `PATH=~/.rustup/toolchains/1.85.0-…/bin:~/.cargo/bin:$PATH CARGO_TARGET_DIR=/scratch/cache/batch2-sec-5-target MR_REQUIRE_TOOLS=1`. Logs are in `/scratch/cache/batch2-sec-5-gate/`.

- At C (`c1.txt`, and `c2.txt` after `cargo fmt`): `cargo nextest run --locked -p mr-cli -E 'test(/(^|::)(<the 8 rows>|<the 6 existing tests above>)$/)'` → `14 tests run: 14 passed, 3125 skipped`.
- At D (`d1.txt`), the same filter → `14 tests run: 2 passed, 12 failed`. The 8 rows and the 4 changed tests fail; `jf5_q3r1_n6` and `jf6_r6_3_create_mixed_networks_names_the_odd_key` pass, as intended.
- Mutations (`mut-all.txt`, `mut-M*.txt`): as listed in (a). After each, `git status --short crates/*/src` was empty.
- `python3 -I scripts/trace-runs-check.py` → exit 0: "796 printed-command rows …: 166 run a printed command, 608 run nothing printed, 22 name a test not found; 630 misses: 0 new, 630 allowlisted; 0 stale allowlist entries; … 0 unparsed". The 22 not found are the other sections' rows.
- `python3 -I scripts/trace-quote-check.py` → "4254 rows with a Quote column: …; 191 rows with a quote the spec does not hold (193 pieces: 0 new, 193 allowlisted); 0 stale allowlist entries; 0 unparsed".
- `cargo fmt --check` → exit 0 (after `cargo fmt` reflowed one line of the block); `cargo clippy --locked --all-targets -- -D warnings` → exit 0.
