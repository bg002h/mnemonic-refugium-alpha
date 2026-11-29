r2: 0C/1I/3M/4N

# mr-batch-3 slim build plan, review r2 (plan PR #120)

Reviewer: Opus, xhigh, 2026-10-29. Brief `coordinator/briefs/batch-3-plan-r2.md`.
Worktree `/scratch/code/shibboleth/mr-plan-batch-3`, branch `plan/batch-3`, head `af000650`; spec GREEN at `532a6354`.
Scope: `git diff 532a6354..HEAD` (the plan, its coverage map, `scripts/plan-gate-batch-3.sh`, the FOLLOWUPS it adds, the fold's `CLAUDE.md` and allowlist edits).

**The answer.** Yes, with one fix. A Sonnet builder can build items (1), (3a) and (4) to (7) from spec §13, TRACE and this plan with no product-point stop. I found no undecided text, refusal, exit code or order. r1 I-1 is closed. One plan sentence predicts the wrong gate exit after GREEN 6c, and §9 makes that a likely stop (I-1). The gate can fail, and the step 8 close blocks on a missing row.

**Fold accounting.** One finding of this round comes from the fold: N-2. Its author was Opus xhigh (`433ad0f9` and `3467870c`, transcribing architect batch3-plan-stop1). The fold produced 0 C, 0 I and 0 M. I-1 and M-1 to M-3 are [plan] (`3a5eed17`/`5b69cb31`, Opus xhigh). r1 did not report any of them.

## Two settled facts in the brief do not hold (neither changes the plan)

- **Core at `/usr/bin`.** `/usr/bin/bitcoind` and `/usr/local/bin/bitcoind` are one file (`cmp` identical), and both print "Bitcoin Satellite version v0.2.4". Gate step 15 does not use either. It fetches `ci/regtest/get-core.sh`'s pinned 31.1, as CI's regtest job does, which is right.
- **"The closing check prints exactly the four lines."** It does not, and the plan does not claim it does. `git diff <plan head> -- scripts/trace-runs-allowlist.txt | grep '^+\['` prints every added line:
  - each (P) item among (7) to (16) whose owed line becomes `runs nothing printed` (diff shows `-` old, `+` new);
  - each of (17) to (20) that the check flags.

  That is up to 14 lines. Each one is valid under the check's rule ("a (P) item's `runs nothing printed` line, (17) to (20) included"), and the check as written is correct.

## Important

### I-1 [plan] The gate exits 0 after GREEN 6c, not 3, and §9 then makes the builder stop

- **Location:** plan §4, L173-174: "The gate exits 3 ("only owed items outstanding") after every GREEN before step 8, and 0 after step 8."
- **Failure scenario:**
  - Only gate steps 3 and 10 can be OWED (script L143-157, L197-203).
  - Step 3 is OWED while a row is MISSING. RED 6c writes the last of the 25 rows.
  - Step 10 is OWED while a `"test not found: b3_` line or a B3 quote-allowlist entry is left. Each row's RED drops its line (D4), and REDs 2 and 5 drop the two quote entries.
  - So after GREEN 6c nothing is owed. If everything passes, the gate prints "RESULT: PASS" and exits 0. GREEN 6c is a GREEN before step 8, and the plan says 3 there.
  - The GREEN 6c commit message must carry that summary line. §9 bullet 1 says "A measured output differs from TRACE or this plan … Stop and ask (never choose)."
  - This happens on every build, not on an unusual path. Under the likelihood test it is not Minor: no unusual condition is needed, and the plan could have prevented the stop.
- **Fix text:** replace L173-174 with: "The gate exits 3 ("only owed items outstanding") after GREENs 1 to 6b, and 0 after GREEN 6c, after step 7's run and after step 8: once RED 6c has written the last rows and dropped the last owed lines, nothing is owed (gate steps 3 and 10 are its only OWED steps)."

## Minor

### M-1 [plan] `b3_upgrade_funded_unsearched_md1_keys_text`'s U5KS leg repeats U5K, so the `None if bindings` sub-arm without `from_keys` has no row

- **Location:** plan §5 Step 4, L521-537; coverage map line 40 ("Every seat's key the md1's or the hot child's: today's two texts" → this row).
- **Why the leg repeats:**
  - `upgrade.rs` `swappable` requires `md1.keyed_xpub(a).is_none() && md1.keyed_xpub(b).is_none()`, so on a fully keyed md1 `any_swappable` is false whatever the paths.
  - U5KS (U5K with `Paths::Shared`) therefore reaches the same `None` sub-arm as U5K. The plan's own measured line is identical for both ("check `--funded-address` and `--index`"), as r1 also measured.
  - `jf16_upgrade_unsearched_bindings_hint_gated`, the one test of the bindings sub-arm today, becomes a `from_keys` test at RED 4.
- **The wrong build no row catches:** one that adds <k> in the `None if bindings` sub-arm regardless of `from_keys`.
- **Why Minor (likelihood test):**
  1. It fails closed: an advice-only refusal, exit 1, with no wrong card.
  2. No printed command fails.
  3. It needs a per-arm slip in the build, plus a funded witness past 6 seats with two swappable seats whose keys come from neither `--keys`, the md1 nor the hot child (I did not confirm that `--seeds` yields such labels).
- **Fix text:**
  - Replace U5KS with a leg that reaches that sub-arm without `from_keys`, expected today's "check `--keys`' `@i=` bindings, `--funded-address` and `--index`" text.
  - If no fixture reaches it, say in the row and on map line 40: "the `None` sub-arm only; the bindings sub-arm without `from_keys` is unreachable".

### M-2 [plan] §5 does not say that the two (R) `_text` rows' tests also run the route

- **Location:** plan §5 `b3_at5_unchecked_text` (L407-416) and `b3_at4_kept_record_text` (L428-435).
- **Scenario:**
  - Both rows are listed "printed" and are runs-owed (3) and (5), class (R): "its test also runs the record route" / "the route".
  - §5 gives each only as text assertions. A builder who writes them from §5 alone gets "runs nothing printed" from `trace-runs-check.py` at RED 1 and RED 2, and §9 bullet 5 ("flags an (R) row …") stops it.
- **Why Minor:** the plan binds TRACE's Rule cell (L29-30, L403), and that cell says "Run what you print: the record route as this row's runs row follows it" (and the AT4 twin). A builder that reads it does not stop. The stop is fail-closed.
- **Fix text:** append to each row: "Its test also runs the route as `b3_at5_unchecked_runs` (resp. `b3_at4_kept_record_runs`) does (TRACE Rule cell; runs-owed (3) (resp. (5)), class (R)), so `trace-runs-check.py` finds a run."

### M-3 [plan] The runs-owed closing check is not in the gate

- **Location:** gate step 10 (`plan-gate-batch-3.sh` L197-203); plan step 8 L389-394; §11.
- **Scenario:**
  - Gate step 10 counts only `"test not found: b3_` lines. Gate step 9 passes any allowlisted miss.
  - So an (R) row allowlisted `runs nothing printed` passes the whole gate, against §9 bullet 5. That is a test that runs nothing printed under a row that promises a run.
  - Only step 8's hand-run `git diff … | grep '^+\['` and the whole-diff review would catch it. §11's "not covered" list does not name this check.
  - This is the one way the fold's `CLAUDE.md` exception could pass a row falsely in this build. The rule text itself gives no route for an (R) row (below).
- **Why Minor:** it needs three things together: the builder breaks §9 bullet 5, the builder skips or misreads step 8's check, and the whole-diff review misses the allowlist diff.
- **Fix text:** gate step 10 also FAILs on any line of `git diff <plan head> -- scripts/trace-runs-allowlist.txt | grep '^+\['` that is not `["<row>", "runs nothing printed"]` with `<row>` one of runs-owed's (P) items (7) to (20). Pin `<plan head>` in the script.

## Nits

- **N-1 [plan] Wrong Spec § cell.** `b3_extra_plate_later_card_for_spend_runs` gives its Spec § as §5d *`--seat-check` in a chain run*, but its quote is §13 item (1) (i)'s (spec L34951, its only occurrence). The TRACE row RED 3 writes should say §13 item (1) (i).
- **N-2 [fold] The items (17) to (20) texts disagree with D2 and §7.**
  - FOLLOWUPS runs-owed items (17) to (20) say "RED 6b/6c adds its line" without a condition. D2 and the Classes line add it only "where `trace-runs-check.py` reports such a row" or "may". An unflagged row's line would be stale (gate step 9 FAIL), which corrects itself.
  - GREEN 6c closes (17) and (18), which are rows of step 6b, against §7's "(1) to (20) at their rows' GREENs". (10) to (15) are already the same; the fold extended both lists.
- **N-3 [plan] Helper list incomplete.** §1's list of private helpers to make `pub(crate)` omits `p13s_items.rs`' `s2_hnq` (HNQ1, row `b3_at4_at5_hot_seat_text`), and the `s2_*` helpers the AT4 and AT5 rows reuse (`s2_verify_words`, `s2_mr_line`, …). TRACE *File*'s general rule covers them.
- **N-4 [plan] A chapter sentence goes stale.** In step 7's L6607 row, after the build the chapter paragraph's "AT5's last clause from "where that seed is the hot child's parent"" no longer names AT5's last clause. "Grep for each old text" will not find it, because it is not an old text.

## Mandatory checks

1. **Coverage.**
   - I read all 146 map lines against §13 and every hunk of `dd7cf5c7..532a6354`. The quotes are machine-checked (gate step 11 PASS, re-run here).
   - I checked 40 mappings against the spec and the rows: lines 8-51, 54-68, 76-85, 96-147. Every normative sentence has a line. Map line 40 overclaims (M-1); line 76 is r1 N-2.
   - The author's "uncovered by choice", graded against "run what you print". I agree with r1's grades, all deferred and none touched by the fold:
     - `create`/`upgrade` printing (d): nothing to run. Neither verb prints (d) (`create` reads chain cards through `read_card_any_network`; `upgrade` reads no mr1 through `read_card`).
     - `member --for-spend`'s (d): Minor. Its bare rerun runs, since `--for-spend` makes no tip check, so no printed command fails. It needs an explicit-path card at the other coin type, read on the wrong network, and a per-form slip.
     - (a) followed to a pass: Minor. By construction (a) prints only beside a key off its path for another reason, and the run fails closed.
     - (c)'s "for another network" form: Minor. It is a warning, and it needs keys at both swapped coin types.
2. **Step order and placement.**
   - Every row asserts only on texts that exist by its step. `verify` stays bare; pr54's `export` uses `--epochs 0..0`, so it stays bare at 6c; the 6b rows hold at 6c.
   - Every *Tests that change* entry is in its step's RED with the spec's value. The fj3 golden is in its own commit (D5).
   - `jf8_pr63_9a`'s count assertion (`matches(RERUN_TEST).count() == 1`) still holds with the tip form, and `jf8_e_pr67.rs`' substring uses of `RERUN_TEST` pass unchanged, as the plan says.
3. **RED rows.**
   - Each expected output is the spec's or TRACE's. Each named mutant fails its row, read against the code paths:
     - `chainrun.rs`' list;
     - `check_witness`'s sub-arms;
     - `hotrecord.rs:267`;
     - `coin_remedy`/`coin_rerun_alternative`/`network_note` at their sites (`seat.rs:616,780,786`, `seating.rs:3381,4624,4630`, `plates.rs:1651,2152`, `create.rs:1166,1240`);
     - `common.rs:211`'s `Warning::CoinType` for every verb.
   - A build that keys the tip form on "the run is given `--height`" fails `b3_rerun_tip_bare_verbs_text`'s `lost-or-stolen` leg.
   - A `without_rerun` that strips only the bare form fails `b3_rerun_tip_read_text`'s XM refusal and `jf8_pr63_9a`'s stderr line.
   - The one plausible false PASS I found is M-1.
4. **Gate.**
   - **It can fail** (re-run here, the inputs broken in scratch):
     - `GATE_STEPS=11,12` with a step "9" and an altered «…» quote: "FAIL 11 … names step 9, which the plan does not have" and "FAIL 12 … '`export` is UNCHANGED'", exit 1.
     - `GATE_STEPS=3` on a three-row table (`b3_at5_unchecked_text`, `fj1_add_at5_text`, `every_test_file_is_listed` at count 1): "FAIL 3 … every_test_file_is_listed (want 1 PASS, got 2 PASS, 0 FAIL)" and "OWED 3 … 1 MISSING: b3_at5_unchecked_text", "RESULT: FAIL", exit 1.
     - On the real inputs, steps 9-12 gave PASS 9, OWED 10 (16 + 2), PASS 11 (146), PASS 12 (17 rows, 87/87 quotes).
   - **Counts and MISSING.**
     - The row counts are read from the plan's own table: 51 = 25 new + 12 changes + 14 controls, and `every_test_file_is_listed` matches twice (cli and codec).
     - MISSING is OWED, never PASS, so a missing row blocks step 8's exit 0.
   - **What it runs.**
     - It runs CLAUDE.md's phase close and every Linux job of `ci.yml` and `trace.yml`: decide, test, clippy, fmt, doc, vendor-freshness, regtest, manual-mr, trace.
     - It sets `MR_REQUIRE_TOOLS` and `MR_REQUIRE_SHELLS`.
   - **Defects:** the wrong exit expectation is I-1; the closing check outside the gate is M-3.
5. **Undecided points.**
   - None. Every verb that reaches `read_card` (and so `Warning::CoinType`) or `seat::run`/`seating.rs` is decided by §7 `--network` and Build impact (6) ("today's text in every other verb"). That covers `child`, `decode` and `lost-or-stolen`, which are bare.
   - `export`'s `--height` requires `--time` (clap `requires`), so "given `--height`" and "given `--height` and `--time`" agree.
   - `decode` and `child` take no tip.
   - **D1, measured** in a scratch worktree at `af000650` with its own target (removed), probe test with `coin0` made `pub(crate)`:
     - `mr address <COIN0> --network signet … --seeds <m13b seeds> --height 323000 --time 1793000000`: exit 1, "mr: seat @0, letter A: no given seed has its fingerprint; seed 1 has this letter but fp 472e815c, not the card's 5bd0c5f2: …".
     - With `m11_common::TAG` seeds: `address`, `member` and `current` (`--lead 1000`) each exit 0.
     - On main with 972000/1793000000: "address (receive, index 0, shape 0 (id cb627467)): bc1qu3w0hrdanfqqxw76fy45rqhhzyp8vnq6uwf8e76hdp088e9lm9dqh6msc5", TRACE's.
     - pr54's `coin0` uses `m11_common::Fx`, whose owners are `m11` seeds.
     - The coin-type warning printed is byte-identical with both seed sets, so D1 changes no product text.
6. **Pre-answered minors.**
   - §3 lists every open `deferred-minor` entry that batch 3 owns, except the three r1 M-1 named (`mr-batch-2-spec-r1` N-1, `mr-batch-2-spec-r2` M-2 and N-2). That item is still deferred, and §3's lead sentence pre-answers them.
   - The fold added `mr-batch-3-plan-r1-deferred-minors` to the table, and that changes no grade.
   - r2 M-1 is pre-answered by rows that exist. r2 M-2 is secret handling, never gating.

## r1 I-1 and the `CLAUDE.md` change

**I-1 is closed.** D2, D4, §9 bullet 5, FOLLOWUPS runs-owed (Surfaced, Classes, items (17) to (20), closing check), the allowlist block comment and `CLAUDE.md`'s third exception now agree:
- At RED 6b the builder writes `b3_rerun_tip_test_network_forms_text` and `b3_rerun_tip_bare_verbs_text`, with their TRACE rows and "printed" list lines.
- When the check reports "runs nothing printed", the RED adds the sanctioned line.
- §9 bullet 5 now excludes a (P) row's line, so the builder does not stop.
- RED 6c works the same way.

**The `CLAUDE.md` change cannot pass a row falsely beyond the blind spot that already existed.**
- It extends exception 2's mechanism to a plan's own rows "of that kind" (partial-command advice), listed and marked in a reviewed FOLLOWUP, and keeps "The build adds no other line".
- It gives no route for an (R) row.
- What a (P) line leaves unjudged is definition 2's known limit, the same as for the ten spec (P) rows. The whole-diff review reads those tests.
- Enforcement in this build rests on §9 and step 8's hand check (M-3).

## Design concern (ungraded)

No machine judges the "run what you print" legs of the four (P) plan rows and the ten spec (P) rows. The whole-diff review should run each leg's advised flags against the printed line.
