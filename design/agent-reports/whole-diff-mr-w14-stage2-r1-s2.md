r1-s2: 0C/2I/7M/5N

# W-14 stage 2 mr build, whole-diff review r1, slice S2 (Sonnet xhigh): tests can fail, run what you print, create-input table

Head `ba372114` (code `b163ce71`), base `d2c23a56`. Brief: `refugium-coordinator/coordinator/briefs/w14-stage2-whole-diff-r1.md`. Read-only worktree `/scratch/cache/w14s2-wd/wt` and its binary (read and run only); my own worktree `/scratch/cache/w14s2-wd/s2-mut` with target `/scratch/cache/w14s2-wd/s2-target` (removed at the end). Nothing tracked was edited or committed in any repo.

## 0. Result

**Two Important findings, both found by mutation: a mutant that mints a wrong card passes the whole suite.** I-1: no test pins that the owner's late-unlock rule measures at the shape's first receivable epoch. I-2: no test pins that W-REGROW needs every seat of a path in S(creator). Both are test and TRACE gaps (the code does the right thing: I ran the built `mr` on each scenario); each comes with the measured values and an exact fix text. Seven Minors (more unpinned clauses, two stale TRACE cells, a gate hole for the 8 late-unlock rows) and five Nits.

What I ran: 32 own mutants (16 behavioural, 16 date-band call sites), the 88 build rows by exact filter and the whole suite once per mutant that survived them; 21 fixture runs dumped and 152 distinct printed `mr` commands extracted and checked against clap (0 unknown verb or flag); the printed-command families of section 4 run by hand; two goldens recomputed outside the code; the toolkit chapter's flags, commands, texts and example numbers; 28 rows read against their TRACE cells (section 5). Mandatory checks 1, 4, 5 are sections 4, 3, 2; check 6 is section 9.

## 1. Findings

Counts: 0 C, 2 I, 7 M, 5 N. Every finding below is a test or ledger gap: the code was right in each case I could run (I ran the built binary on every scenario named). No finding fails on every run.

### I-1 [fold-F][build] No test pins that the late-unlock rule measures at the shape's FIRST RECEIVABLE epoch

Location: `crates/mr-codec/src/app/create/policy.rs` `guards` (both `guard::late_paths(ev, first, tip)` calls); rows `w14s2_late_unlock_{refused,accepted,after_2140_refused,order,rows,upgrade,remint}` in `crates/mr-cli/tests/w14s2_cli.rs`; TRACE section "W-14, stage 2: late unlocks (owner ruling)" (rows from the architect's F10 text).

Spec: §6 *Late unlocks are refused*: "`create` and `upgrade` measure every path of every row of each shape at that shape's first receivable epoch, for a deposit at the tip".

Failure scenario (mutant MA, my own): replace `first` by `0` in both `late_paths` calls. All 88 w14s2 rows pass and the whole suite passes (4451 run, 4451 passed, 34 skipped, full log `scratchpad/mut/MA_late_epoch0.full.log`). Every late-unlock row uses a template whose lock is above tip+lead, so the first receivable epoch is always 0 and "first" and "0" cannot differ. The mutant is not equivalent. Built binary, QL's argv with `after(900000)` and `--delta-blocks 20000000` (tip 973,352; D(0) = 900,000 is below tip + 30-day lead, so the first receivable epoch is 1):

- original: exit 1, stderr ends "mr: paths that open after the year 2140, by the earliest estimate (no flag accepts these):" / "slot 0: the @1 path is estimated to open between 2386-09-29 and 2424-08-18 (block 20,900,000)" / "why: nobody can plan for keys, signers and heirs to spend coins locked past 2140, so this refusal has no override" (with and without `--accept-late-unlock`);
- mutant MA: exit 0, a card whose @1 path opens in about 2400 is minted, no refusal.

Same for the soft tier (`--delta-blocks 1135418`, the @1 path at block 2,035,418): original exit 1 with the four soft lines; with `--accept-late-unlock` exit 0, set id 3fce416aa5810fa5, card digest 79bb216c75ab7e94; the mutant exits 0 without the flag.

Why I, not M: the clause is part of the owner's ruling (a guarantee that no card with a lock past 2140 is minted), the regression is silent (a wrong card), and a fixture where epoch 0 is already receivable can never exercise it. The TRACE rows were transcribed from the architect's F10 text, which has the same blind spot.

Exact fix (tests and TRACE only; no code change):
1. `crates/mr-cli/tests/w14s2_cli.rs`: after `fn ql`, add
   `fn qle(delta: &str, extra: &[&str]) -> std::process::Output { run(&ql_args(900_000, delta, extra)) }`
   (QLE: QL with `after(900000)` in place of `after(<n>)`; `ql_args` already writes `--delta-blocks <delta>`).
2. In `w14s2_late_unlock_refused`, append: `soft_refusal(&qle("1135418", &[]));` then `let o = qle("1135418", &["--accept-late-unlock"]); exit(&o, 0); has_line(&out(&o), "set id: 3fce416aa5810fa5"); has_line(&out(&o), "card digest: 79bb216c75ab7e94");`.
3. In `w14s2_late_unlock_after_2140_refused`, append `for flags in [&[][..], &["--accept-late-unlock"][..]] { let o = qle("20000000", flags); exit(&o, 1); stderr_ends_with(&o, &[LATE_HARD_HEAD, "slot 0: the @1 path is estimated to open between 2386-09-29 and 2424-08-18 (block 20,900,000)", LATE_HARD_WHY]); lacks(&err(&o), "override:"); }`.
4. TRACE: append to the Rule cell of `w14s2_late_unlock_refused`: " QLE(<Δ>) = QL with after(900000) in place of after(<n>), whose first receivable epoch is 1: QLE(1135418): exit 1, stderr ends with row 1's four lines (block 2,035,418); plus the flag: exit 0, set id 3fce416aa5810fa5, digest 79bb216c75ab7e94"; and to `w14s2_late_unlock_after_2140_refused`: " QLE(20000000), with and without the flag: exit 1, stderr ends with exactly the three hard-tier lines, the second \"slot 0: the @1 path is estimated to open between 2386-09-29 and 2424-08-18 (block 20,900,000)\"".
The values above were measured with the built `mr`; the Rust lines are unbuilt (I may not edit tracked files), so the fixer builds them. MA fails each new leg by construction (exit 0 where 1 is asserted).

### I-2 [plan][build] No test pins that W-REGROW needs EVERY seat of a spending path in S(creator)

Location: `crates/mr-codec/src/kits/refuges.rs` `creator_refuges` (`.position(|p| !p.keys.is_empty() && p.keys.is_subset(&s_creator))`); rows `w14s2_wregrow_one_root`, `_two_roots`, `_addendum`, `w14s2_wloud_refused`, `w14s2_wloud_wregrow_mixed_order`; plan coverage map line 62 (`design/PLAN_build_w14-stage2-coverage.tsv`): "has every seat in S(creator) (RF L239 (1): one path is enough), <j> the lowest such path" is mapped to `w14s2_wregrow_two_roots`.

Spec: §5c *A refuge the creator holds no seat of*: W-REGROW when "a spending path has every seat in S(creator)", else W-LOUD.

Failure scenario (mutant MC, my own): `p.keys.is_subset(&s_creator)` replaced by `p.keys.iter().any(|i| s_creator.contains(i))`. All 88 rows and the whole suite pass (4451/4451). Every refuge in those rows has single-seat paths, where "any" and "all" coincide, so the map's claim that `w14s2_wregrow_two_roots` covers "every seat" is false: that row only has a path whose seats are all root-made. The mutant is not equivalent. Built binary, RG3's argv (addendum of RN, roots B and D, `--root-letters B,D`, `alice=creator:B`, `bob=gift:D`, `gina=cosigner:G` with her key and `--word1 @2=…`) with the block `template wsh(and_v(v:pk(@1),and_v(v:pk(@2),after(1260000))))`, `slots none`, `delta-blocks 52560` (seat @1 is root-made, seat @2 is gina's own, so alice cannot satisfy the path):

- original: exit 1, no card, stderr's last three lines "mr: refuge 0 has no seat of creator alice's, and no spending path of it has only seeds alice can regrow from a plate in alice's kit: once it is funded, alice can never spend it or take it back" / "why: a refuge its creator can never spend is a gift that cannot be undone" / "override: --accept-creator-cannot-spend";
- mutant MC: exit 0, the card is minted without the flag and stderr says "warning: refuge 0 has no seat of creator alice's: alice cannot spend it with a seed of their own, but can by regrowing the seeds of its spending path 1 (D,G) on the offline computer: `mr child --network testnet --letters D MR1_CARD` …" (alice cannot regrow G).

Why I: this is the decision the whole creator-refuge feature exists to make; the wrong answer admits "a gift that cannot be undone" with a false reassurance and without the consent flag. The same mutant shape (`rposition`, MC2, the "lowest such path") is run in section 2 and is killed by `w14s2_wregrow_two_roots` and its `_runs` row.

Exact fix: in `crates/mr-cli/tests/w14s2_cli.rs`, `w14s2_wregrow_addendum`, after the existing "Without `--root-letters`" leg, add a leg built as `w14s2_wloud_wregrow_mixed_order` builds its `mk` closure (`rg3_args(&rn, &["template wsh(and_v(v:pk(@1),and_v(v:pk(@2),after(1260000))))\nslots none\ndelta-blocks 52560"], &[g_key.clone()], &["gina=cosigner:G"], &[])` plus `--word1 @2=<word1('G', 2)>`): `exit(&o, 1);` and stderr's last three lines equal `w_loud_head("0")`, `W_LOUD_WHY`, `W_LOUD_OVERRIDE`, and `lacks(&err(&o), "alice cannot spend it with a seed of their own")`. TRACE: add the leg to the Rule cell of `w14s2_wregrow_addendum` and re-point coverage-map line 62 to it ("every seat": `w14s2_wregrow_addendum` second leg). The values are measured; the Rust is unbuilt.

### M-1 [build] Refuges block: a relative TIME wait and the ", and " join of two lock kinds are pinned by no test (mutants MD, ME survive)

`crates/mr-codec/src/kits/refuges.rs` `when_text`. MD (`LockKind::Seconds => … * 512` -> `* 600`) and ME (`parts.join(", and ")` -> `parts.join("; ")`) each pass all 88 rows and the whole suite (4451/4451 and 4452/4452 tests). The plan's coverage map lists both as "(no row)" (lines 128 and 130), so this is a known gap; every row uses block waits (RN's 328 days) or a single lock kind. Real outputs to pin (built `mr`, Q's flags, `--role alice=creator:A --role bob=heir:H`, every kit's block):
- `wsh(or_d(pk(@0),and_v(v:pk(@1),and_v(v:older(4320),after(1260000)))))` `--delta-blocks 52560`: "  spending path 2: @1 (bob) alone, estimated to open between 2031-12-30 and 2032-07-16 (block 1,260,000), and 27 days after each deposit" (ME gives "…; 27 days…").
- `wsh(or_d(pk(@0),and_v(v:pk(@1),older(4199366))))` `--delta-seconds 31536000 --epochs --anchor-time 1956389360`: "  spending path 2: @1 (bob) alone, 29 days after each deposit" (4199366 − 4194304 = 5,062 units × 512 s; MD gives 35).
Fix: two legs in `w14s2_refuges_block_time_lock` (fixture QT's flags), TRACE Rule cell of that row extended with the two lines.

### M-2 [build] The gift preset's alone-spend table, the @i table's multi-path cell and G17's "all seats" condition are pinned by no row (mutants MH, MN5, MK survive)

MH (`held_by`: `r.role != Role::Executor && r.lists(&s)`, executors with letters hold no seat in S(p)), MN5 (`iat_table`: `on.join(", ")` -> `join(",")`) and MK (`revocable_gift`: `p.keys.is_subset(&s_creator)` -> `p.keys.iter().any(|i| s_creator.contains(i))`) pass everything. No row asserts the alone-spend table or the @i table of QGF/QGFH (an executor with letters, a gift recipient and a bare creator). The real table (kit erin, QGF): "    alice | signs nothing", "    dana | alone, estimated to open between 2031-12-30 and 2032-07-16 (block 1,260,000) | never", "    erin | never | alone, estimated to open between 2032-12-11 and 2033-08-03 (block 1,312,560)". Fix: assert those three lines (`every_block_holds`) in `w14s2_gift_preset_lag`; for MN5 add a run of `wsh(and_v(v:pk(@0),or_d(pk(@1),older(4320))))` with `--delta-blocks 52560 --epochs --anchor-height 1260000`, `alice=creator:A`, `bob=cosigner:H` (Q's flags): every kit's @i table holds "    alice | creator | A (own) | @0 | 1, 2" and "    bob | cosigner | H (own) | @1 | 2" (measured). For MK no verified leg (a lockless path with the creator's seat and a non-creator gift seat needs a third seed fixture); the spec text (§11.2 open point (c)) is "all in S(creator)", and a 2-of-3 lockless path is the case where "all" and "can spend alone" differ.

### M-3 [build] `mr current`'s slot-end refusal (date-band site 11) is pinned by no test

The plan's coverage map says so for sites 4, 11 and 14 ("no test pins it today", lines 326, 333, 336). I mutated each of the 16 call sites of the band (section 2b): 15 are killed by at least one test, including sites 4 and 14 (killed by 6 and 7 tests); only site 11 survives. `crates/mr-codec/src/current.rs` `answer`, the arm `Some((AbsKind::Height, v)) if v > q.tip.height` of the slot-end refusal, replaced by a constant band passes the whole suite (4452/4452). Real output (built `mr`): `mr current <QOH> --network regtest --height 973352 --time 1793000000 --lead 4000000d --min-lead 4000000d` exits 1 with "mr: slot 0: this slot ends at block 499,949,280 (estimated after the year 9999); move to a new set on new origin paths, §4" (spec site 11's text). Fix: that run as a leg of `w14s2_band_readers` (stderr's last line equals the quoted line), and its line in the Rule cell of `w14s2_band_readers`.

### M-4 [build] The closing checklist's "each executor with letters" opening for a run with only letterless executors (mutant MI survives)

`crates/mr-codec/src/app/create.rs` `new_roles`. Dropping `&& !r.listed.is_empty()` passes everything: no row has a run whose only new role is `executor` without letters. Spec §6 (errata E62 item 1): "when the run has an executor role with letters or a gift role". Fix: `w14s2_closing_checklist_new_roles` gains a QOH run with `--role dave=executor`: the open line begins "  - each co-signer, and each heir whose card is open, runs " (today's text).

### M-5 [build] Refuge-name checks: `char::is_control` pinned only with TAB, duplicate check pinned only on equal case (mutants MF, MG survive)

`crates/mr-codec/src/app/create/shapes.rs` `name_refusal`. MF (`c.is_ascii_control()`) accepts a name holding U+0085 or U+009B (a C1 control; spec: "Rust's `char::is_control`"); MG (`eq_ignore_ascii_case`) refuses `family` after `Family`, which the spec does not say. Fix: in `w14s2_shapes_name_refusals` add `name Fam\u{85}ily` -> "refuge name holds a control character: use letters, digits, spaces and punctuation" and block 1's `name family` accepted (exit 0).

### M-6 [plan][build] Two TRACE Rule cells no longer describe their tests

(a) `w14s2_at4_creator_other_refuge_runs` (TRACE L7760) says QOHA and "the same with `--seeds` left out: exit 1 … (the architect's M4, measured)"; the test runs QOHB (QOH's addendum with two blocks) because on QOHA seat @0 is an unused parent seat and the second leg exits 0 (the builder's CHOICE at RED 4, quoted in the build report). The row's claim is false on its own fixture and the cell was not corrected. (b) `m13a_create_preset_default_delta` (TRACE L1137): the Quote cell was re-quoted to "= 52,560" but the Rule cell still says "Δ = 65,536 blocks ≈ 410 days at 9 minutes per block, from the preset" (the test now asserts "Δ = 52,560 blocks ≈ 347 … 383 days at 9.5 to 10.5 minutes per block, from the preset"). Fix: (a) replace QOHA by QOHB in the cell and name QOHB (the build report's definition); (b) replace the quoted text in the Rule cell. Neither affects a gate.

### M-7 [fold-F][plan] The gate cannot fail if a late-unlock row is deleted

The 8 `w14s2_late_unlock_*` rows are in no gate list (section 7). Fix: add the 8 names to the plan's section 5 gate-rows table between its markers with Count 1 (plan PR #121 edit; the controller's `nextest.log` check is manual).

## Nits

- **N-1** `scripts/trace-runs-rows.txt` lists `jf4_r1_m3_extra_plate_placeholder_is_quoted_one_value_each` "not printed", but the row is about a printed command (section 7); list it "printed" with an allowlist line citing `w14s2_extra_plate_check_one_seed_runs`, or reword the reason.
- **N-2** `mr units --help` lists six presets for `--template-preset` while `mr units --template-preset gift` and `gift-solo` work (builder CHOICE, G5): the help is stale for two accepted values.
- **N-3** `crates/mr-codec/tests/vectors/m10a_refuse_role_letters_mandatory.json` now holds the "no kit holds seed A" refusal (a bare creator is legal), so its name no longer says what it pins.
- **N-4** The filed N-1 of `w14-stage2-fold-f-review-deferred-minors` ("its second line") is still in the row text.
- **N-5** `w14s2_late_unlock_remint` has no negative leg: nothing in the w14s2 rows fails if the item lists `--accept-late-unlock` on a run that was not given it (mutant MB: 88/88 rows pass, 16 older tests fail, so the suite does catch it).

## 2. Check 5: mutants of my own

Setup: detached worktree `/scratch/cache/w14s2-wd/s2-mut` at `ba372114`, target `/scratch/cache/w14s2-wd/s2-target`, Rust 1.85.0, no `--release`. Each mutant was applied alone by an exact-string patch (the script asserts the old text occurs once; `git diff --stat` printed before each run: 1 file, 1 line, or 2 lines for MA), then (a) the 88 w14s2 rows by `-E 'test(/w14s2_/)'` (the filter matches the test names including the module path; a count of 88 tests run was printed each time) and (b) if all passed, the WHOLE suite (`cargo nextest run --locked --workspace --no-fail-fast`, 4449 tests plus my 2 or 3 scratch tests, captured once per mutant in `scratchpad/mut/<id>.full.log`), then `git checkout` of the file. None of these mutants repeats the implementer's (report section 5). A mutant that survives is "not equivalent" only if I ran its scenario on a mutated binary or showed that the original differs on it; I did for MA, MC and site 11 (mutated binary), and for the M-1, M-4 and M-5 scenarios (original output measured).

### 2a. Behavioural mutants

| id | Mutation | w14s2 rows (88) | Whole suite | Result |
|---|---|---|---|---|
| MA | `policy.rs` `guards`: both `late_paths(ev, first, tip)` -> `late_paths(ev, 0, tip)` | 88 pass | 4451 pass | **SURVIVES** (I-1); mutant binary mints the QLE card, original refuses |
| MB | `create.rs` re-mint consent loop: `"--accept-late-unlock" => true` (always listed) | 88 pass | 16 fail (older tests) | killed, but only by older tests (N-5) |
| MC | `refuges.rs` `creator_refuges`: path regrowable when ANY seat in S(creator) | 88 pass | 4451 pass | **SURVIVES** (I-2); mutant binary admits the card with a false W-REGROW |
| MC2 | same, `rposition` (the highest such path, not "the lowest") | not run alone | 2 fail: `w14s2_wregrow_two_roots`, `_two_roots_runs` | killed |
| MD | `refuges.rs` `when_text`: relative time wait `* 512` -> `* 600` | 88 pass | 4451 pass | **SURVIVES** (M-1) |
| ME | `when_text`: `parts.join(", and ")` -> `join("; ")` | 88 pass | 4452 pass | **SURVIVES** (M-1) |
| MF | `shapes.rs` `name_refusal`: `char::is_control` -> `is_ascii_control` | 88 pass | 4452 pass | **SURVIVES** (M-5) |
| MG | `shapes.rs`: duplicate-name test case-insensitive | 88 pass | 4452 pass | **SURVIVES** (M-5) |
| MH | `refuges.rs` `held_by`: executors hold no seat in S(p) | 88 pass | 4452 pass | **SURVIVES** (M-2) |
| MK | `refuges.rs` `revocable_gift`: G17 when ANY path seat is in S(creator) | 88 pass | 4452 pass | **SURVIVES** (M-2) |
| MI | `create.rs`: `new_roles` also for an executor without letters | 88 pass | 4452 pass | **SURVIVES** (M-4) |
| MW2 | `guard.rs` `past_2140_refusal`: list every late path under the hard head when one is past 2140 | not run alone | 4452 pass | **SURVIVES**: no row has a soft and a hard path on one card (the filed M-5 of `w14-stage2-fold-f-review-deferred-minors`, section 9) |
| IMP-g17 | the implementer's GREEN 5 m18, reproduced: G17 on any lockless creator path, no gift clause | not run alone | 24 fail (first: `fj1_guard::fj1_first_card_outputs_gain_only_j1_lines`) | killed, as the GREEN message says |
| MN5 | `iat_table`: `on.join(", ")` -> `join(",")` | not run alone | 4452 pass | **SURVIVES** (M-2) |
| MN9 | `holders`: `join(" and ")` -> `join(", ")` | not run alone | 11 fail (first: `fj1_guard::fj1_first_card_outputs_gain_only_j1_lines`) | killed |
| MN6a | `refuges`: the refuges block at epoch 0 always (not the first receivable epoch) | not run alone | 4 fail (first: `fj1_guard::fj1_first_card_outputs_gain_only_j1_lines`) | killed |


### 2b. The 16 call sites of the date band (spec §11.2 *The date band, site by site*)

Each site's `band_text`/`band_phrase` call replaced by a constant "estimated between 2000-01-01 and 2000-01-02" (a throw-away module), the whole suite run once per site. "Killed (n)" is the number of failing tests, then the first.

| Site | Code | Result |
|---|---|---|
| 11 | `current.rs` slot-end refusal (height above tip) | SURVIVES (0 fail) |
| 6 | `handout.rs` `window_closes` ("deposit before block … or the window closes") | killed (1): fj1_guard::fj1_first_card_outputs_gain_only_j1_lines |
| 13 | `handout.rs` `path_opens_lines` (far-lock note) | killed (3): fj3_member::fj3_address_renumbered_member_lines |
| 14 | `handout.rs` `spend_path_lines` (a path's opening in the hand-out summary) | killed (7): fj1_guard::fj1_first_card_outputs_gain_only_j1_lines |
| 1 | `tip::height_when` (deadline lines, decode, export) | killed (26): api_parity::api_parity_export_restore |
| 7 | `guard.rs` `earliest_deadline_date` | killed (5): fj1_guard::fj1_first_card_outputs_gain_only_j1_lines |
| 2 | `guard.rs` `path_opening` (the per-slot opening line) | killed (34): fj1_guard::fj1_first_card_outputs_gain_only_j1_lines |
| 3 | `guard.rs` `far_lock_verdict` | killed (6): gs_items::gs_create_height31_output_unchanged |
| 8 | `guard.rs` `set_end_verdict` | killed (2): m9_guard::m9_guard_set_end |
| 8/9 | `guard.rs` `set_end_warning` | killed (10): fj1_guard::fj1_first_card_outputs_gain_only_j1_lines |
| 10 | `guard.rs` `anchor_range_verdict` | killed (1): m9_guard::m9_guard_anchor_range_vs_tip |
| 4 | `guard.rs` `axis_opening` (open and reorder lines) | killed (6): fj1_guard::fj1_first_card_outputs_gain_only_j1_lines |
| 5 | `guard.rs` `axis_before` ("deposit before block …") | killed (2): m9_guard::m9_guard_readings_prints |
| 18 | `kits.rs` `slot0_opening` (the hot child's kit note) | killed (6): m1_cli::corpus_drift_gate |
| 16 | `kits.rs` `run_lines` ("member (E, 0), the first receivable" line) | killed (8): fj1_guard::fj1_first_card_outputs_gain_only_j1_lines |
| 17 | `kits.rs` `opens_text` (the cold owner path's kit line) | killed (1): m10a_kits::m10a_hot_cold_path_locked_text |

Site 11 is M-3. The plan's coverage map said sites 4 and 14 had no pinning test; the build's rewritten tests do pin them.

## 3. Check 4: rows that pin a printed command's text without running it

Rows whose Rule cell quotes a command `mr` prints and whose body only compares text (I ran each printed command by hand with the built `mr` on the row's fixture; none failed as printed):

| Row | Printed command(s) not run by the row | My run |
|---|---|---|
| `w14s2_heir_card_executor_target` | frank's line "executor for gift recipient dana, whose kit holds seeds and no card: …`mr verify MR1_CARD --network regtest --digest D`, then `mr export … --keys EXECUTOR_KIT_PLATES EXECUTOR_KIT_SEAT_CHECKS …`" (row checks `starts_with` only) | QGF + `frank=executor` + `--heir-card dana=executor:frank`: verify exit 0 "verify: passed"; export with seed A, frank's 2 mk1 plates and 2 values: exit 0 |
| `w14s2_heir_card_executor_target` / closing checklist | "each executor runs `mr verify MR1_CARD --network regtest --keys THEIR_KIT_PLATES THEIR_KIT_SEAT_CHECKS`" | at frank's kit: exit 0 "verify: passed" |
| `w14s2_role_gift_kit` | dana's bag label with an mk1 plate (QGF): `mr verify …`, `mr export … --keys THEIR_KIT_MK1_PLATES …` (row checks the label's start) | filled with dana's 1 plate and value: both exit 0 |
| `w14s2_role_multi_bag_lines` | TS's two bag labels (`mr verify`, `mr export … --keys THEIR_KIT_MK1_PLATES`) (start only) | same template as the heir label that `jf8_rp_c2` runs; TS's two labels not run |
| `w14s2_delta_default` | every kit's re-mint item (names `--delta-blocks 52560`; `holds` only) | QOH's item with `--delta-blocks 52560 --seat-map A,H`: same set id 991a8997f190336a and digest 14a7d95cd151ff3e |
| `w14s2_wloud_flag`, `w14s2_wloud_flag_unneeded` | the re-mint items of QMSF, RG1 (list or omit `--accept-creator-cannot-spend`; `holds`/`lacks` only) | QGF's item = QGF's own command; QMSF (shapes file) not run |
| `jf4_r1_m3_extra_plate_placeholder_is_quoted_one_value_each` | the extra-plate `mr verify` item, on a synthetic `Unengraved`; listed "not printed" (N-1) | the same item is run by `w14s2_extra_plate_check_*_runs` |

Not a printed command (no run owed): G12/G16, W-LOUD text, T6 and the hot-wallet notes. All other rows that quote a command run it (the 20 rows listed "printed" in `scripts/trace-runs-rows.txt`; `scripts/trace-runs-check.py` judges them "runs" at the head).

## 4. Check 1: create-input table (every command the new or changed code prints)

Method: ran the built fixtures (QOH, QOHG, QGF, QGF with an executor target, QGF open, QSGF, QSGA, QSGA with `dana=gift:A,H`, TS, X, RG1, RG2, RG3, QOHB, QMSF, U1 `upgrade` with and without an executor target, QL soft) through a scratch test in my own worktree, dumped stdout and stderr, and extracted every backticked `mr ...` span (152 distinct). Every verb exists and every `--flag` is in the verb's `--help` (script: scratchpad `cmds.py`; 0 unknown verbs, 0 unknown flags). Required inputs and placeholders by family:

| Printed command family (placeholders) | Where printed | Run by | Result |
|---|---|---|---|
| `mr child --network <net> --letters <L> MR1_CARD` (root's plate on stdin) | W-REGROW (stderr, creator's block) | `w14s2_wregrow_one_root(_runs)`, `_two_roots(_runs)`, `_addendum`, `_wloud_wregrow_mixed_order` | exit 0 / refusals as printed |
| `mr verify MR1_CARD --network N --digest D`, `mr export MR1_CARD --network N --seeds "THEIR_OWN_SEED" [--keys THEIR_KIT_MK1_PLATES] THEIR_KIT_SEAT_CHECKS --height HEIGHT --time TIME` | gift/heir bag labels, open recovery line | `w14s2_gift_every_seat_recovery_runs` (no-plate form, open mode, passphrase tail); with-plates gift label (QGF dana) and the root-mode no-plate label (RG1 dana, ms1 plate as seed): run by me, exit 0 | OK |
| executor-target recovery line: `mr verify ... --digest D`, `mr export ... --keys EXECUTOR_KIT_PLATES EXECUTOR_KIT_SEAT_CHECKS ...` | frank's kit (QGF + `--heir-card dana=executor:frank`) | no row (row `w14s2_heir_card_executor_target` pins the line's start only); run by me with frank's 2 mk1 plates and 2 values: both exit 0 | OK, row gap (Check 4) |
| `mr verify MR1_CARD --network N --keys THEIR_KIT_PLATES THEIR_KIT_SEAT_CHECKS` ("each executor runs", closing checklist) | QGF + executor target | no w14s2 row; run by me at frank's kit: exit 0 "verify: passed" | OK |
| closing checklist: open line, sealed `--seat-lines` line, first line, seat-check step, extra-plate item | QGF, QSG typed, QSGA | `w14s2_closing_checklist_new_roles/_runs`, `w14s2_closing_first_line_bare_creator_runs`, `w14s2_extra_plate_check_*_runs` | exit 0 as printed |
| AT4 `mr address ...`, AT53 `mr verify NEW_CARD --card ...` for a bare creator | QSGA, QOHB, QSGF | `w14s2_at4_*`, `w14s2_at53_*` | OK; a later card's seat-check step with `--card` run by me (QSGA): "verify: passed, but seat @1 is only filled" |
| heir plate check `mr verify ... --set-id ID --seeds "DANA_PLATES" [--card ...]` and `... --keys "..._BAG_MK1_PLATE_1" ...` | RG1, QSGA, QSGA both | `w14s2_gift_root_plate_check_runs`, `_later_plate_check_runs`, `_later_no_plate_check_runs` | exit 0 |
| move step (2) `mr verify MR1_CARD --network signet --keys THEIR_KIT_PLATES ...` and the executor-with-letters checklist line | YE / YDE | `w14s2_move_step2_executor_runs` | exit 0 |
| re-mint item (`mr create ...` inputs, consent flags) | every kit | `w14s2_late_unlock_remint` (runs it with and without the consent flags); QOH item with explicit `--delta-blocks 52560 --seat-map A,H`: run by me, same set id 991a8997f190336a and digest 14a7d95cd151ff3e; QGF's and QMSF's items list `--accept-creator-cannot-spend` (not run: `w14s2_wloud_flag` only `holds` the flag) | OK |
| `mr procedure adding-a-person-addendum`, `mr current MR1_CARD --shape k ...`, `mk encode ...`, `ms encode --phrase -` | kit notes (unchanged shapes) | pre-existing rows | verb and flags exist |

No printed command in the new text fails as printed. clap `conflicts_with` / required-argument checks: the only new flags are `--accept-creator-cannot-spend` and `--accept-late-unlock` (both bool, repeat refused with exit 2, `w14s2_create_flag_accept_creator_cannot_spend` for the first; the second's repeat is clap's, checked by hand, unpinned) and the new values of `--role` and `--heir-card`.

## 5. Rows read against their TRACE Rule cells (28 rows, whole bodies)

Read each test body against its TRACE row (and, for the late-unlock rows, against the architect's F10 text in `architect-2026-10-29-w14s2-build-stop-1.md`). Result: every Rule-cell clause I checked has an assertion unless listed under a finding.

| Row (TRACE line) | Verdict |
|---|---|
| `w14s2_late_unlock_refused` (7818) | matches F10 row 1 (QL(2035418) four lines; QL(2035417) exit 0, line on stdout, no "2046 or later"). Missing: first-receivable-epoch leg (I-1) |
| `_accepted` (7819) | matches (set ids dad3de12463ec2a6 / c7faa932b89713a5, 1d0cd2717ca4b8e9 / ba042327de93353b recomputed by the binary) |
| `_after_2140_refused` (7820) | matches; "its second line" is the filed N-1 |
| `_order` (7821) | matches both legs (`--delta-blocks 1`) |
| `_rows` (7822) | matches the post-fold-F text ("`--slots` line 1 (slot 1): …", set id 59f520bdaeeeb50d); slot 0's @1 path absent |
| `_upgrade` (7823), `_help` (7824) | match |
| `_remint` (7825) | runs the item's inputs with and without the consent flags; no negative leg (item lacks the flag when not given): N-5 |
| `w14s2_gift_presets` (7782) | matches; G16 `<q>` only for block 0 |
| `w14s2_refuges_block_text` (7766), `_iat_table` (7769), `_alone_spend_table` (7770) | match; the table of the gift preset (QGF, erin an executor with letters) is asserted by no row (M-2) |
| `w14s2_role_multi_kits` (7735) | matches; "named >= 2" is weak but any plain "bob" in a plate line fails |
| `w14s2_help_lines` (7745), `_create_flag_…` (7746), `_upgrade_flag_…` (7747) | match (help texts copied verbatim from §11.2; `--accept-late-unlock` repeat is clap's, unpinned) |
| `w14s2_wloud_upgrade` (7756), `_wloud_order` (7757), `_wloud_wregrow_mixed_order` (7792) | match; single-seat paths only (I-2) |
| `w14s2_at4_creator_other_refuge_runs` (7760) | test runs QOHB, TRACE says QOHA (M-6) |
| `w14s2_extra_plate_check_one_seed_runs` (7731), `_addendum_keeps_seeds_runs` (7732), `w14s2_preset_delta_line_shapes_block` (7776) | match; commands taken from the output and run |
| `w14s2_height_band_codec`, `w14s2_delta_band`, `_band_create`, `_band_readers`, `_band_other_sites` | match; band values recomputed (section 6); `_band_readers` pins current's answer, not its slot-end refusal (M-3) |

Skip-on-missing: none (`grep` for `return;`, `#[ignore]`, env gates, `if let Some` in `w14s2_cli.rs` and `w14s2_codec.rs`: 0 hits; the mk1 plates and the md1 are minted in process, no external tool). Assertions on values the code never writes: none found (the asserted strings I compared with my fixture dumps are all strings the binary writes). Vacuous passes: none among the 8 late rows (each asserts the exit code and an exact stderr tail).

Tests that change (not weakened): a script over `git diff d2c23a56 ba372114` of every test file counts removed vs added assertion lines: no file loses assertions; `m13b_upgrade_guard.rs` replaces three oracles computed by the code (`tip::height_when(...)`, `height_date(...)`) with literal strings, which strengthens them. The six late-unlock fixes only add `--accept-late-unlock` (`jf7_s58.rs`, `m13a_create_guard.rs`).

## 6. Golden spot-checks (plan section 13), recomputed outside the code

1. **Golden 1 `d8ac5732`** (the date band, the default Δ; 5 corpus files): recomputed every new band with an independent Python implementation of §6 (tip time + (H − tip height) × 570 and × 630 s, UTC date): tip (1,242,000; 1,700,000,000): block 1,260,000 -> 2024-03-12 … 2024-03-25, 1,272,000 -> 2024-05-30 … 2024-06-20, 1,282,000 -> 2024-08-04 … 2024-09-01; tip (1,200,000; 1,700,000,000): block 1,201,008 -> 2023-11-21 … 2023-11-22; all equal the vectors. The hot-branch vector (block 1,300,000, "2031-06-06 … 2031-07-11", 50,000 blocks, 329.9 and 364.6 days) is consistent with 570/630 (the vector case carries no tip time; its test recomputes the band from `ctx().tip` with the same constants). Δ band: 16,384 -> 108 … 119, 52,560 -> 347 … 383, 65,536 -> 432 … 478, 1 -> 0 … 0 (round half up) equal the vectors and the rows. The same script recomputed `w14s2_height_band_codec`'s seven bands (including "9595-07-10 … after the year 9999", "after the year 9999" alone) and the late-unlock edges: 2,035,417 -> 2045-12-31 23:50:50, 2,035,418 -> 2046-01-01 00:00:20, 7,294,904 -> 2140-12-31 23:57:20, 7,294,905 -> 2141-01-01 00:06:50, 2,574,000 -> 2055-09-24 … 2058-10-09; 2046-01-01 = 2,398,377,600 and 2141-01-01 = 5,396,284,800 (the code's two constants).
2. **Golden 3 `b0accddf`** (the refuges block, `m10a_kit_vec_roles_basic.json`): derived by hand from §5c: template `wsh(multi(2,@0,@1,@2))`, alice = creator:A,B (seats @0 and @1), bob = heir:H (@2): spending path 1 "2 of @0 (alice), @1 (alice) and @2 (bob), any time"; alice alone (she holds two of three), bob "with alice"; "needs 2 keys, yet alice alone can spend it: alice holds seeds A and B". Equal to the vector. Golden 4 `0bf2107e`: both refusal strings are the spec's (`no role is the creator: add …, or `--role NAME=creator` when the creator holds no seed of this card` is in §5c verbatim; the other vector now holds the "no kit holds seed A: …" refusal because a bare `alice=creator` is legal: correct, though its file name still says "letters_mandatory": N-3).

Every golden commit's corpus change was also checked structurally: the 21 `STAGE2` files differ from the base at the leaf paths `…/notes/#`, `/refusal` and `…/lines/#` only (script over the JSON): no card string, header, set id or digest leaf changed.

## 7. The non-code commits

- **`d2c23a56` (merge and renumber): sound.** The sorted `+`/`-` line multiset of `git diff dd7cf5c7 9bf6d91a` equals that of `git diff a0866aa3 d2c23a56` except the renumbered lines (31 lines: 26 in the spec, 1 in `SPEC_ERRATA`, 4 in `FOLLOWUPS`, as its message says); the highest `## E` heading before it was E61 and after it E62 (`SPEC_ERRATA`, line 15079); the E61 occurrences left in the spec are batch 3's own (L10326, L13251, L19418, L22109, L22189, L27134, L36089-36106).
- **`c435d082` (stop 1): stays inside the architect's Q1 and still pins every other stage 1 file.** The final test (21 `STAGE2` names, count 414, BASE `c8789d3e…bedc`): `design/w14-tools/corpus_base.py` given EXCEPT's 8 names plus the 21 prints `414 c8789d3e5c5f209b8ef3009e1c15c108208c2248ca1beed078f17c8c6a14bedc`; `git diff --name-status 96fcc847 HEAD -- crates/mr-codec/tests/vectors` lists, besides the 3 added and 1 deleted horizon files, the changed manifest and `m4_hdr_vec_horizon_10_refused.json` (all EXCEPT), exactly the 21 `STAGE2` files as modified and nothing else; the 442 files in the directory are 414 + 21 + 7 EXCEPT files present. The guard (no `mr1` + 20 bech32 characters, no `"header_bits"` in a `STAGE2` file) passes by its own text and by an independent regex over the leaves.
- **`2918f05c` (the `trace-runs-rows.txt` line): the claim is half true.** `jf4_r1_m3_extra_plate_placeholder_is_quoted_one_value_each` runs no command (true: it pins text on a synthetic `Unengraved`), but the row (TRACE L4089) IS about a command `mr` prints (the `mr verify … --keys "EXTRA_PLATE_1" "EXTRA_PLATE_2"` item), and `scripts/trace-runs-check.py` defines "not printed" as "about no command mr prints". The compensating runs exist and use the same placeholder shape (`w14s2_extra_plate_check_one_seed_runs` runs that exact item on regtest; `_addendum_keeps_seeds_runs` the `--seeds` form), so nothing is unrun: N-1.
- **`b163ce71` (bookkeeping): correct.** Counts row W14S2: 88 = 25 P + 2 A + 53 O + 2 F + 6 W, equal to a recount of the 88 non-typed `W14S2` rows of TRACE by Kind; the Total 3,742 = 3,629 + 25 (B3) + 88 and equals the sum of the column; FOLLOWUPS `w14-stage2-build-impact` (1) to (10), (13), (15) and (16) each `closed (GREEN n, sha)` with the commit that does close it (checked against the commit subjects), (12) left `owed-to-build` with the toolkit PR named, (11) and (14) owe nothing here; `w14s2-runs-owed` closed with 0 `w14s2_` lines in `trace-runs-allowlist.txt` (the file holds only a comment line) and 20 `printed` entries (17 of the original ledger plus 3).
- **Fold F rows in the gate (the brief's question).** TRACE gained after the plan only the 8 late-unlock rows (the diff `9bf6d91a..ba372114` of TRACE adds 8 rows beyond the merged-in batch 3 rows; the 6 `w14s2_typed_*` rows are the typed-results PR's and have no test by design). The gate's row list (plan section 5 between its markers) holds none of the 8, and gate step 12 only checks the "W-14, stage 2" section above the Typed results sub-block, so a deleted, renamed or `#[ignore]`d late-unlock row passes every gate step; only `w14s2_late_unlock_remint` is protected (listed `printed` in `trace-runs-rows.txt`, so a missing test fails the runs check). The 8 exist once each and none can pass vacuously (section 5): M-7.

## 8. The toolkit chapter (PR #120, `4948653c`, `docs/manual/src/40-cli-reference/45-mr.md`)

Against the built `mr` (head `ba372114`):
- **Flag tables.** Every flag row of every verb section was compared with `mr <verb> --help` (whitespace-normalised): the seven stage-2 rows (`--template-preset`, `--shapes`, `--delta-blocks`, `--role`, `--heir-card`, `--accept-creator-cannot-spend`, `--accept-late-unlock`, in `create` and `upgrade`) are verbatim; the 16 rows that differ are older summaries of long help texts (`--seat-check`, `--hot`, `--bundle-account`, …), not touched by this PR.
- **Printed commands in the added text.** The six `mr …` spans the PR adds (`mr child --network <net> --letters <L> MR1_CARD`, `mr child … MR1_CARD`, `mr export MR1_CARD --network <net> --seeds "THEIR_OWN_SEED" THEIR_KIT_SEAT_CHECKS --height HEIGHT --time TIME`, the `mr verify …  --set-id <id> --seeds "<NAME>_PLATES"[ <chain cards>]` check, and the two `mr verify … --keys "KEY_1" "KEY_2"` forms) name existing verbs and flags and equal the texts the binary prints (QSGF, RG1, QGF, QSGA dumps).
- **Printed outputs.** The double-backtick spans of the added text without a placeholder were searched mechanically in the dumps of 21 fixture runs, the test sources and the snapshots; the spans the search could not match are texts built from format strings or split across a wrap in the chapter, and each is pinned by an exact assertion in a row. The role refusals, the six-token text, the G12, the heir-card refusals, the trailing-colon texts, the no-role refusal, the W-REGROW/W-LOUD/G16/privacy texts and the `--shapes` refusals are pinned by rows; the examples' invented numbers are self-consistent with the band formula (I solved each example's tip from the old 9-minute date and the band width and recomputed: `slot 0 at epoch 3` 2031-10-02 … 2032-08-05, `member (1, 0)` 2035-11-08 … 2036-06-12, the far-lock 2040-08-06 … 2041-09-10, shape 1's deadlines 2034-11-27 … 2035-05-26 and 2041-07-20 … 2042-09-29: each within the one-day rounding of my reconstruction).
- **Prose claims run:** a Δ that is not the suggestion draws the suggestion line (QOH with 26,280 and 65,536: yes; with 52,560: no, and no "Δ =" line either); a name of two roles is "bob (gift)" in kit names; the `executor` kit header; a letterless executor's closing checklist keeps today's wording; the re-mint item's consent order; `--accept-late-unlock` listed last.
- Found nothing wrong. Not checked: the chapter's PDF and HTML renderings.

## 9. Deferred minors in touched text (check 6)

Open `deferred-minor` items whose text this build changed: `w14-stage2-fold-f-review-deferred-minors` M-5 (a soft path in shape 0 and a hard path in shape 1: the first run names `--accept-late-unlock`, the second refuses with no override) and r1 M-1 (a late path in shape 1 or later prints "slot <s>: " with no `--slots` line). Both stay Minor under the likelihood test: the tool fails closed (exit 1, names the problem), no printed command fails as printed (the named flag is accepted, the next refusal is a refusal), and each path needs two unusual conditions (a card of two or more shapes with a late path in one of them, and for M-1 a later shape whose slots come from a file). M-5's "no row has soft and hard paths on one card" is confirmed (and my mutant MW2 tests it, section 2). The 25 older `deferred-minor` items that mention the touched strings (T6, AT53, extra-plate, re-mint, privacy, closing checklist) were read by heading: none concerns a text this build changed in a way that makes it wrong; I did not re-derive them.

## 10. Does the question's framing hide a C-class gap?

I found none. The question is framed on §11.2 and the owner's ruling, and it hides three things, none of them a C: (a) the tests' blind spots are about quantifiers (a single-seat fixture cannot tell "any" from "all", an epoch-0 fixture cannot tell "first receivable" from "0"): I-1 and I-2 are those, found by mutation, and both guard decisions that mint a card; (b) the stage changes the default Δ of every preset run (65,536 -> 52,560, a different card): an old kit's re-mint note followed with this release makes another wallet; the notes say "re-mint at that tip with that release", and I confirmed this release's own note reproduces the set id and digest, but whether that is enough for kits made before this stage is S1's threat-model question, not a test question; (c) the filed Critical `mr-verify-only-filled-unchecked-export` is out of scope by the brief, and I saw no stage 2 text make it reachable by a path it was not reachable by before (the bare creator's checks print "verify: passed, but seats … are only filled", which is the honest closing line).

## 11. Ungraded, outside W-14 stage 2

`refuge name` accepts format characters such as U+202E (bidi override: `is_control` is false for them), which can reorder the kit-note line a terminal shows; the spec chose `char::is_control`, so this is a spec-level observation for the GUI/typed-results work.
