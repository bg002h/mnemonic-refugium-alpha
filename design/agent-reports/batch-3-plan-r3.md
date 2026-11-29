r3: 0C/1I/1M/0N

# mr-batch-3 slim build plan, review r3 LAST (hybrid) (plan PR #120)

Reviewer: Opus, xhigh, 2026-10-29. Brief `coordinator/briefs/batch-3-plan-r3.md`.
Worktree `/scratch/code/shibboleth/mr-plan-batch-3`, branch `plan/batch-3`, head `97fa375d`; spec GREEN at `532a6354`.
Scope: (a) fold r2 (`git diff fdd5c3cb..97fa375d`, commit `e81cf457`) in full; (b) run what you print, over the whole plan.

**The answer.** Yes, with one addendum. r2 I-1 is closed: the plan's per-step gate exits match the script at every step. Every printed command takes the inputs its verb requires, and every one that can run before the build ran as printed. One expected output fails as printed: step 6c's control "no "--height"" (I-1). A builder who asserts it with the house helper stops at GREEN 6c. Step 7's local toolkit route fails on this machine for an environment reason, but the plan also names the green-CI route (M-1).

**Fold accounting.** No finding of this round comes from fold r2 (`e81cf457`, Opus xhigh). I-1 and M-1 are [plan], both in text from `3a5eed17` (Opus xhigh). r1 and r2 did not report either. r1 measured the I-1 runs ("exit 0 and the bare (d) each time"), but not stdout's `--height`.

## (a) Fold r2: r2 I-1 is closed

The script records OWED only at step 3 (L153-154, a row MISSING) and step 10 (L199-202, a `"test not found: b3_` line or a B3 quote entry left). It exits 1 on any FAIL, 3 on any OWED, else 0 (L369-371). The 16 owed lines close one per row's RED: 2 at RED 1, 2 at RED 2, 2 at RED 3, 1 at RED 4, 2 at RED 5, 2 at RED 6a, 4 at RED 6b and 1 at RED 6c. The quote entries close at RED 2 and RED 5.

| Point | Step 3 | Step 10 | Other steps | Exit | Plan text |
|---|---|---|---|---|---|
| Step 0 (base) | OWED: 26 PASS, 25 MISSING | OWED: 16 lines; 2 entries | PASS | 3 | L190-192: exit 3, steps 3 and 10 OWED. Matches; measured below |
| Each RED (1 to 6c) | FAIL on the step's red rows, OWED on later steps' rows | OWED until RED 6c | step 2 FAIL | 1 | §4 L166-169: the step's rows "fail for the reason given". No exit is stated; 1 follows |
| golden 1 (if run) | FAIL (`fj3_kit_outputs_gain_only_j3_lines`) | OWED | step 2 FAIL | 1 | the plan runs no gate there |
| GREEN 1 to 6b | OWED: later rows MISSING (3 after 6b) | OWED: 14, 12, 10, 9, 7, 5, 1 lines; entries 1 after RED 2, 0 after RED 5 | PASS | 3 | L174-175: "3 … after GREENs 1 to 6b". Matches |
| GREEN 6c | PASS (25 present) | PASS (0; 0) | PASS | 0 | L175: "0 after GREEN 6c". Matches |
| Step 7's run (`TOOLKIT_LINT_REV`) | PASS | PASS | step 14 lints the branch head | 0 | L175-176. Matches (step 14 in this form measured below) |
| Step 8 | PASS | PASS | step 14 lints the pin | 0 | L399 "The gate exits 0". Matches |

- Every other plan sentence that states a gate result agrees with the script: L399, L704, L813 ("OWED until steps 2, 5 and each row's RED") and L819 (grep for exit, OWED, MISSING, RESULT and summary).
- The fold's other change, the §3 row for `mr-batch-3-plan-r2-deferred-minors`, names the FOLLOWUPS entry the fold adds. That entry's slug and items match the r2 report.
- No regtest row (`m14_regtest.rs`, `m14_common`) pins a text batch 3 changes, so gate step 15 cannot turn a GREEN's exit 3 or 0 into 1.

## (b) Run what you print

### Create-input table (`mr <verb> --help`, `mr` built at `97fa375d`)

| Command the plan prints | Required inputs (clap) | Given | Ran here |
|---|---|---|---|
| D1 `mr address <COIN0> --network signet --epoch 0 --slot 0 --index 0 --height 323000 --time 1793000000` (+ `--seeds`) | `--epoch --slot --index --height --time <mr1>` | yes | not re-run (author, r1 and r2 each measured it on unchanged code) |
| for_spend: `mr member <COA> --network testnet --epoch 0 --slot 0 --for-spend --seeds "<C>" "<F>" --keys "<XP0>" --seat-check L --card <CO> --height 1000000 --time 1900000000` | `--epoch --slot --height --time <mr1>` | yes | exit 0; stderr line begins exactly "seat @0: filled by plate 1, sc:8ecd-fa30-d158-b4e6-a101-c0ec-a25e-9213 (nothing on this card ties this key to this wallet: "; no "tied by" (RED as printed); "nothing on this card ties this key" occurs once, so the GREEN "lacking" can hold |
| export_unchanged: `mr export <COA> … --card <CO> …` | `<mr1>` | yes | exit 0; the card 1 header (e10cd16a…, 215dbd4d…) is followed by the untied seat @0 line, and the card 2 header (a8d0b1af…, 7efe56fb…) by "seat @0: filled by plate 1, tied by `--seat-check`", exactly |
| U5K and U5KS (`Up::run`) | n/a | yes | each exits 1 with the plan's whole stderr line, byte for byte; no "that `--keys` holds" |
| (b) `mr address <MULTI> --network main --epoch 0 --slot 0 --index 0 --keys … --height 972000 --time 1793000000` | as D1 | yes | exit 1; the warning line, exactly as RED; "`--network regtest` and export" appears twice, in the warning and in the seat @0 refusal's two seat notes (both `coin_rerun_alternative` (b)), so GREEN 6b's "no …" checks every site |
| (d) `mr address <COIN1> --network main … --seeds <seeds> --height 972000 --time 1793000000`, then `--network signet --height 323000` | as D1 | yes | exit 0; the line's prefix exactly, and its RED end as printed; rerun: exit 0, "address (receive, index 0, shape 0 (id c8d90eed)): tb1qqsvv…d5kx9p" exactly |
| `mr lost-or-stolen <COIN0> @0 --held @1,@2 --network signet --height 323000 --time 1793000000`; rerun `--network main`, same tip | `--height --time`, ITEMs (`--held` reads up to the next flag) | yes | exit 0 both; the bare whole line; "--height" 0 times in stdout and stderr |
| `mr decode <COIN0> --network signet` | `<mr1>` | yes | exit 0; the bare whole line; no "--height" anywhere |
| `mr export <COIN0> --network signet --seeds <seeds> --height 323000 --time 1793000000`; `--epochs 0..0`; neither; rerun `--network main --height 972000 --time 1793000000` | `<mr1>` (`--height` with `--time`; `--epochs <a..b>`) | yes | all exit 0; the bare whole line on stderr in all three; **stdout holds "--height" once in each (I-1)**; rerun: stdout "network: main, coin type 0", no coin-type warning |
| `mr export <CO> --network testnet --keys "<M0>" "<M1>" "<XP2>" --height 1000000 --time 1900000000`; no tip; `--epochs 0..0`; rerun with M2 `--network main --height 972000 --time 1793000000` | `<mr1>` | yes | exit 1 in all three; the last line exactly; the bare (b) 7 times, 5 on stderr and 2 on stdout, at the plan's named lines; "--height" 0 times in either stream; rerun: exit 0, "member (0, 0) [card 7efe56fb]: chain 0, change chain 1; 2 of @0, @1, @2 any time; shape 0 (id 58417149)" exactly |
| HNQ1 (`s2_hnq(Some(&s2_hnq(None, rs)), rs)`) | n/a | yes | set id ed2581feca3fa839; fingerprints all `Some`; 2 AT4 and 4 AT5 lines; both AT4 lines hold the RED clause and "are @0, @1 and @2"; on shape-1 AT5 lines "exports at the hot seat's path" is followed by "; for another member", and on shape-0 lines «give the plate it prints in the record's place» is; the spec puts the new clause after the hot-parent clause |

The probe ran in a scratch worktree at `97fa375d` with its own target. It made `s2_pb`, `s2_add`, `s2_add_co`, `s2_rb` and `s2_hnq` `pub(crate)` and added one dump-only test file. It was reverted and removed.

### Process commands

- **Step 0.**
  - `/scratch/code/shibboleth/mr-b3-build` and `build/batch-3` do not exist.
  - Remote master is `dd7cf5c7` (`git ls-remote`), and `git merge-base --is-ancestor origin/master HEAD` exits 0.
  - `git diff 532a6354 HEAD -- design/SPEC_refugium_mr1.md` is empty.
  - The md-codec rev in `Cargo.lock` is `6cf6599a…`.
  - Toolkit master is `eddc20f7`.
- **Gate at `97fa375d`.** `GATE_STEPS=1,3,9,10,11,12,13` ran in a scratch worktree with its own target. It printed PASS 1; OWED 3 ("51 rows: 26 PASS at their counts; 25 MISSING"); PASS 9; OWED 10 ("16 owed … ; 2 B3 entries"); PASS 11 (146 entries); PASS 12 (17 TRACE B3 rows; 87 «…» quotes, 87 found); and PASS 13. "RESULT: OWED", rc 3. Steps 2, 4-8 and 15 are settled (coordinator, fresh target at `af000650`; no code changed since).
- **Row filters.**
  - `cargo nextest list --workspace --all-targets --all-features` lists 4336 tests.
  - Each of the 26 existing gate rows matches its Count; `every_test_file_is_listed` matches 2 (cli, codec). The 25 new names match nothing.
  - The workspace manifest is virtual and declares no features, so the bare mutant form covers both crates. `cargo nextest run --locked -E 'test(/(^|::)fj1_add_at5_text$/)'` runs 1 test, and the same form on `every_test_file_is_listed` runs 2.
- **The TRACE edits.**
  - RED 2's «take no address here with that seed» and RED 5's «in `create` the part after "this record's path" reads» are both found in the spec under `trace-quote-check.py`'s normalisation.
  - Gate step 10's regex matches both current entries.
  - D5: each of the four sha256 values is on its own line of `kits.json` (4 insertions, 4 deletions). Spec §13 says the kits' notes hold AT5 lines only, so AT4 moves no hash.
- **Step 8.**
  - `grep -c '"test not found: b3_' scripts/trace-runs-allowlist.txt` prints 16 today. Allowlist lines begin with `[`, so `git diff <plan head> -- … | grep '^+\['` finds every added line.
  - The counts: the Total row is 3,629 (P 1,434, W 144, O 930) today. TRACE's 17 B3 rows are O 11, P 5, W 1; the plan's 8 are O 3, P 1, W 4. So +25 (P 6, W 5, O 14) makes 3,654 (P 1,440, W 149, O 944), as printed.
  - B2's gated cell is "—" despite its B2-MD1 rows, so B3's "—" follows precedent.
- **Step 7.**
  - The chapter lines cited exist at `eddc20f7`: L40, L4129-4138, L4378-4392, L4899 and L6597-6607.
  - Gate step 14 with `TOOLKIT_LINT_REV=eddc20f7…`: "PASS 14 … (TOOLKIT_LINT_REV)", rc 0.
  - The toolkit's `manual.yml` runs on every pull request, drafts included, and `changelog-check.yml` runs on tags only.
  - The local `make audit` and the mutation test: see M-1.
- **§10.** `coordinator/briefs/w14-stage1-landing.md` exists. §10 prints no literal command.

## Important

### I-1 [plan] Step 6c's control "no "--height"" fails as printed: COIN0's `export` stdout holds `--height` in every run

- **Location:** plan §5 Step 6c, `b3_rerun_tip_export_coin_warning_text`, L662-664: "(ii) Controls, today and after: the same run with `--epochs 0..0` in place of the tip, and with neither: exit 0, the bare whole line, no "--height"."
- **Measured at `97fa375d`.** `mr export <COIN0> --network signet --seeds <the three m11 seeds>` was run three ways: with `--height 323000 --time 1793000000`, with `--epochs 0..0`, and with neither.
  - Each exits 0, and stderr holds the bare whole line with no "--height".
  - stdout holds "--height" once in each run, in the heir file's line `mr member <COIN0> --network signet --for-spend --epoch EPOCH --slot SLOT --height HEIGHT --time TIME --seeds "GIVEN_SEED_1,GIVEN_SEED_2,GIVEN_SEED_3"`.
  - Batch 3 does not change that line, so it holds after the build too.
- **Failure scenario:**
  - The plan does not say which output "no "--height"" is about. The house helper for this card, `m11_common::lacks(&o, …)`, checks stdout and stderr together. COIN0 is an `m11` fixture, and the neighbouring `pr54_export_coin_type_warning_tagged_per_card` asserts absence that way.
  - The plan's sibling row `b3_rerun_tip_export_mixed_text` uses the same words, "no "--height"", for a whole-output absence that holds there (0 in both streams). So a builder who writes one assertion for the three "no --height" rows gets `lacks(&o, "--height")` here.
  - That leg fails at GREEN 6c with "unexpected "--height" in: … --height HEIGHT …". If the builder puts (ii) before (i), it fails at RED 6c instead, "for another reason than the one given".
  - The plan says the control passes "today and after". So §9 bullets 1 and 2 ("A measured output differs from … this plan"; "one of §5's fails for another reason") make the builder stop at the last GREEN.
- **Why not Minor:** the build fails closed, but the failing reading needs no unusual choice: it is the house helper's default, and nothing else in the plan or TRACE scopes the absence. It is an expected output that fails as printed and a stop the plan could have prevented.
- **Fix text (build addendum, for the transcriber):** "Plan §5 Step 6c, `b3_rerun_tip_export_coin_warning_text` (ii): assert "no "--height"" on stderr only. stdout holds "--height" once in each of the three COIN0 `export` runs, today and after, in the heir file's line `mr member <COIN0> --network signet --for-spend --epoch EPOCH --slot SLOT --height HEIGHT --time TIME --seeds "GIVEN_SEED_1,GIVEN_SEED_2,GIVEN_SEED_3"` (measured at `97fa375d`). The same scope holds for TRACE `b3_rerun_tip_coin_warning_text`'s pr54 `export` leg ("today's warning, …, lacking "--height""): the absence is the warning line's, not stdout's. In `b3_rerun_tip_bare_verbs_text` and `b3_rerun_tip_export_mixed_text`, "no "--height"" holds in both streams (measured), so either assertion passes there."

## Minor

### M-1 [plan] Step 7's local toolkit route fails on this machine before batch 3 touches anything

- **Location:** plan step 7, L374-376: "run the toolkit's `manual` workflow as CI does: `make -C docs/manual audit …` and `bash ci/doc-flag-lint.test.sh` (its mutation test), or green CI on the toolkit PR head".
- **Measured at `eddc20f7`** (scratch toolkit worktree, `mnemonic` built from it):
  - **`make audit` with CI's values `MD_BIN=md MS_BIN=ms MK_BIN=mk`:** these resolve to `~/.cargo/bin`, and the run exits 2 with 10 "[lint] FAIL: stale marker in 44-mk-cli.md (mk …): --in is defined by the pinned mk-cli 0.13.0", in a chapter batch 3 does not touch.
  - **The mutation test with those binaries:** "12 passed, 3 failed", rc 1.
  - **The mutation test bare, as printed:** rc 1, "MNEMONIC_BIN: parameter null or not set".
  - **Why:** `~/.cargo/bin/mk` reports 0.13.0 but is newer than CI's tag `mk-cli-v0.13.0`. It defines `--in`, which the tag lacks (git grep on the tag).
  - **With `/scratch/cache/ci-tools/bin/{md,ms,mk}`** (tag builds): `make audit` rc 0 and the mutation test "15 passed, 0 failed".
  - This is papercuts 2026-10-06, 2026-10-11 and 2026-10-15.
- **Why Minor:** it fails closed and names the cause. The plan's own alternative, green CI on the toolkit PR head, works: `manual.yml` runs on every pull request, drafts included. The papercuts rule also points to the fix. A stop needs the builder to run locally with the PATH tools, then take neither the plan's "or" nor the papercut's fix.
- **Fix text:** append to step 7: "Locally, use the tag-built CLIs: `make -C docs/manual audit MNEMONIC_BIN=<toolkit target>/debug/mnemonic MD_BIN=/scratch/cache/ci-tools/bin/md MS_BIN=/scratch/cache/ci-tools/bin/ms MK_BIN=/scratch/cache/ci-tools/bin/mk FIXTURES_DIR=<toolkit worktree>/crates/mnemonic-toolkit/tests/fixtures/wallet_import`, and the same four `*_BIN` values before `bash ci/doc-flag-lint.test.sh`. `~/.cargo/bin/mk` reports 0.13.0 but is newer than the pin (papercuts 2026-10-15)."

## Settled facts in the brief

- Every settled fact I could touch held: fold r2's diff is the plan and FOLLOWUPS only, and steps 9, 11 and 12 report 0 new and 0 stale at `97fa375d`.

## Scratch

- The scratch worktrees (`/scratch/cache/batch3-plan-r3/wt` in this repository, `…/tkwt` in the toolkit), their targets and logs were removed (`git worktree remove --force`, `rm -r --`).
- I also removed two things my runs left: a `scripts/__pycache__/` (ignored, untracked) from my importlib check of `trace-quote-check.py`, and two list files in `/scratch/cache/batch-3-plan-target`.
- Nothing tracked was edited. This report is uncommitted.
