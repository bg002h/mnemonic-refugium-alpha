r1: 0C/1I/6M/3N

# mr-batch-3 slim build plan, review r1 (plan PR #120)

Reviewer: Opus, xhigh, 2026-10-29. Brief `coordinator/briefs/batch-3-plan-r1.md`.
Worktree `/scratch/code/shibboleth/mr-plan-batch-3`, branch `plan/batch-3`, head `0b879fbf`; spec GREEN at `532a6354`.
Scope: `git diff 532a6354..HEAD` (the plan, its coverage map, `scripts/plan-gate-batch-3.sh`, FOLLOWUPS `mr-batch-3-spec-r2-deferred-minors`). All plan commits (`3dfd2970`..`0b879fbf`) are Opus xhigh. This is r1, so there is no fold accounting.

**The answer.** Mostly yes. A Sonnet builder can build items (1), (3a) and (4) to (7) from spec §13, TRACE and this plan without a product-point stop, and the gate fails when it should. One process defect would stop the builder at the first step-6 RED: the four "printed" plan rows that follow a rerun cannot pass `trace-runs-check.py` as D2 promises, and §9 then says stop (I-1). Everything else is Minor or Nit.

## What I checked by running it (scratch worktree at `0b879fbf`, removed afterwards)

- **D1 holds, and it changes no product text.** COIN0 (`pr54_build::coin0("wsh(multi(2,@0,@1,@2))")`) with the `m13b` seeds: `mr address … --network signet` exits 1 with "mr: seat @0, letter A: no given seed has its fingerprint; seed 1 has this letter but fp 472e815c, not the card's 5bd0c5f2: …". With the `m11` seeds it exits 0. On `--network main` with 972000/1793000000 it prints TRACE's "address (receive, index 0, shape 0 (id cb627467)): bc1qu3w0hrdanfqqxw76fy45rqhhzyp8vnq6uwf8e76hdp088e9lm9dqh6msc5". The warning text does not depend on the seeds, so only the fixture changes.
- **Golden 1 hashes.** I simulated GREEN 1: `at5` gained `fp_seats` and §5d AT5's clause, placed after `{hot_parent}`; `chainrun.rs` passed at4's list; the two fj1 calls got `&[0, 3]`, `&[0, 1, 2, 3]` and `&[0, 1, 2]`; `kits.json` took the four §13 hashes (4 insertions, 4 deletions). Full suite: "4341 tests run: 4341 passed" (4,336 plus 5 probe tests). So `fj3_kit_outputs_gain_only_j3_lines` passes with the spec's hashes, and the AT5 change breaks nothing else.
- **The plan rows' RED and control states, re-measured. Every one matches the plan:**
  - COA `member --for-spend`: exit 0, with the untied "seat @0: filled by plate 1, sc:8ecd-…" line.
  - COA `export --card CO`: card 1's seat @0 is untied and card 2's reads "tied by `--seat-check`".
  - U5K and U5KS: exactly the plan's line, which lacks "that `--keys` holds".
  - MULTI on main: the bare (b) test-network form.
  - COIN1 on main: the bare (d). Followed on signet it gives `tb1qqsvv…d5kx9p`.
  - COIN0 `lost-or-stolen` and `decode`: the bare (d), exit 0.
  - COIN0 `export` with the tip, with `--epochs 0..0` and with neither: exit 0 and the bare (d) each time. Followed on main: "network: main, coin type 0" and no warning.
  - CO's odd form in `export` with the fj1 tip: exit 1, with "mr: nothing to export: …" last. The bare (b) appears 7 times, in the 5 + 2 places the plan names. Followed on main with M2, stdout holds "member (0, 0) [card 7efe56fb]: … shape 0 (id 58417149)".
  - HNQ1: set id ed2581feca3fa839, fingerprints [Some, Some, Some]. It has two AT4 lines and four AT5 lines: shapes 0 and 1, seats @0 and @1.
- **The gate can fail.** It ran from the plan worktree with `GATE_PLAN` and `GATE_COVERAGE` pointed at broken copies in scratch:
  - `GATE_STEPS=11,12` gives "FAIL 11: … quote not in the spec: …POSITIONAL…" and "FAIL 12: … quote in neither the spec nor TRACE: '`export` is UNCHANGED'", exit 1.
  - `GATE_STEPS=3` with `every_test_file_is_listed` set to count 3 gives "FAIL 3: … (want 3 PASS, got 2 PASS, 0 FAIL)", exit 1.
  - On the real inputs, steps 10 to 12 give OWED 10, PASS 11 and PASS 12, exit 3.
  - A MISSING row is OWED, so it is exit 3, never 0; the step 8 close requires exit 0.
  - The gate's 15 steps cover every Linux CI job (decide, test, clippy, fmt, doc, vendor-freshness, regtest, manual-mr, trace) and CLAUDE.md's phase close.
- **Regtest Core (correcting a settled fact in the brief).** `/usr/bin/bitcoind` and `/usr/local/bin/bitcoind` are the same file (`cmp` identical), and both print "Bitcoin Satellite version v0.2.4". There is no Core at `/usr/bin`. Gate step 15 does the right thing: it fetches `ci/regtest/get-core.sh`'s pinned 31.1, as CI's regtest job does, and passes that directory to `run.sh`, so it never relies on PATH. The coordinator's log shows "PASS 15: regtest: … 31 passed".
- **Counts.**
  - The gate list has 51 names: 25 new rows, 12 tests that change, and 14 controls including `every_test_file_is_listed`.
  - Step 8's TRACE arithmetic is right. The 25 B3 rows split P 6, W 5, O 14. Totals: P 1,434 → 1,440, W 144 → 149, O 930 → 944, overall 3,629 → 3,654.

## Important

### I-1 [plan] The four "printed" plan rows that follow a rerun fail `trace-runs-check.py`, and D2 plus §9 then force a builder stop

- **Location:** plan §2 D2 (L93-102: "a "printed" one runs its printed command (definition 2 of `trace-runs-check.py`), so no plan row adds a `scripts/trace-runs-allowlist.txt` line"); §9 bullet 5 (L814-816); §5's four rows marked "printed": `b3_rerun_tip_test_network_forms_text`, `b3_rerun_tip_bare_verbs_text`, `b3_rerun_tip_export_coin_warning_text` and `b3_rerun_tip_export_mixed_text`.
- **Failure scenario:**
  - Each of the four follows partial-command advice. The test takes the rerun's flags (`--network main`, `--height`, `--time`) out of a printed warning and puts them into a command it typed itself.
  - `trace-runs-check.py`'s own "Known limits of definition 2" say this shape "is a printed value inside a typed command, so its row stays allowlisted". `mr-batch-3-runs-owed` classes every TRACE row of the same shape (P) for exactly that reason, items (7) and (10) to (16).
  - I measured it. In scratch I wrote `b3_rerun_tip_bare_verbs_text` the natural way: run `mr lost-or-stolen <COIN0> …`, split the warning on backticks, rerun with the span's flag. I added its TRACE row and its `["b3_rerun_tip_bare_verbs_text", "printed"]` line. The check printed "NEW: TRACE L7576 b3_rerun_tip_bare_verbs_text: runs nothing printed" and exited 1, so gate step 9 FAILs.
  - D2 forbids the allowlist line that would clear it. D4 allows `runs nothing printed` only for `mr-batch-3-runs-owed`'s (P) rows. §9 says stop when the check "flags … a plan row as running nothing printed, or asks for an allowlist line this plan does not give".
  - So the builder stops at RED 6b, and again at RED 6c. The batch-2 rows that pass (`p13s_hot_key_coin_runs`) pass only through a resolver gap the script itself lists ("These can pass a row wrongly"). The plan must not depend on that gap.
- **Fix text:**
  - **D2:** replace its last sentence with: "Each gets its `scripts/trace-runs-rows.txt` line with the class §5 gives. The four "printed" plan rows (`b3_rerun_tip_test_network_forms_text`, `b3_rerun_tip_bare_verbs_text`, `b3_rerun_tip_export_coin_warning_text`, `b3_rerun_tip_export_mixed_text`) follow partial-command advice, class (P) as `mr-batch-3-runs-owed` defines it: where `trace-runs-check.py` reports such a row "runs nothing printed", its RED commit adds `["<row>", "runs nothing printed"]` to `scripts/trace-runs-allowlist.txt`. No plan row adds any other allowlist line."
  - **§9 bullet 5:** replace it with: "`trace-runs-check.py` flags an (R) row as running nothing printed, or asks for an allowlist line other than a (P) row's `runs nothing printed` line (`mr-batch-3-runs-owed`'s (P) items and D2's four plan rows)."
  - **Step 8, FOLLOWUPS bullet:** add: "`mr-batch-3-runs-owed`'s closing check counts D2's four plan rows among the (P) rows whose `runs nothing printed` lines the build may add."

## Minor

### M-1 [plan] The §3 table omits three open deferred minors that batch 3 owns

- **The missing items:**
  - `mr-batch-2-spec-r1-deferred-minors` N-1, re-parked to mr-batch-3: "your seed" for a plate.
  - `mr-batch-2-spec-r2-deferred-minors` M-2, re-parked to mr-batch-3: AT53's text after a move whose `--sibling` names only the base card.
  - `mr-batch-2-spec-r2-deferred-minors` N-2: AT53's gloss.
- **Why Minor:** §3's lead sentence ("Each open `deferred-minor` item batch 3 carries is **not this build**") pre-answers them, so the builder will not stop. Only the enumeration is incomplete. Spec §13 builds none of them, and AT53 is untouched.
- **Process note:** under the constellation rule an item owned by this phase becomes overdue when the phase closes. Re-park these three, as the listed ones need too.

### M-2 [plan] D3's signature list omits one test

- **The test:** `pr35_card_network_not_given_reads_mainnet` (`crates/mr-codec/tests/pr35_purpose_number.rs:308`) calls `network::check_card_network(&c, Network::Main, false)`.
- **When it matters:** if the build gives `check_card_network` a tip parameter, a test outside D3's three fails to compile.
- **Why Minor:** D3's first sentence ("A test that changes only by a signature moves with the signature") covers it.
- **Fix:** add it beside `jf10_check_card_network_cases`.

### M-3 [plan] `member --for-spend`'s (d): no row (the author's uncovered item, graded)

- **Coverage today:** `b3_rerun_tip_coin_warning_text` runs `member` without `--for-spend`, and `b3_rerun_tip_read_text` covers `--for-spend` for (c) only.
- **Likelihood test:**
  1. The tool fails closed: the bare (d) rerun with the run's own tip runs, exit 0, since `--for-spend` runs no tip check (spec B3-MD1 (a), measured). Its lines would be dated by that tip, but there is no wrong key or card.
  2. No printed command fails.
  3. The path needs an explicit-path card at the other coin type read on the wrong network, plus a build that keys (d)'s form on the hand-out path. The latter is unlikely, because (c)'s `--for-spend` leg forces per-form plumbing.

### M-4 [plan] (c)'s "for another network" form: no row (the author's uncovered item, graded)

- **Conditions:**
  - It prints only when the set-aside keys carry both coin types, which needs a card whose seat paths carry both. That is an explicit-path card with mixed coin types, and keys exported at both swapped paths.
  - "rerun with its `--network`" names no single flag, as today.
- **Why Minor:** it is a warning, so the run fails closed.

### M-5 [plan] (a) followed to a pass: no row (the author's uncovered item, graded; spec r1 M-2, still deferred)

- **Where (a) appears alone:** only beside another key that is off path for another reason.
  - XK: @1 and @2 are at `m/48'/1'/…`.
  - Read verbs: when every stray key is at the other coin type, the run prints (c) and the seats drop (a); with seated keys, the odd remedy replaces it.
  - So following (a) alone cannot pass by construction. The same line names the other keys' own fixes.
- **Why Minor:** the run fails closed (a tip refusal, or a path refusal that names the cause).

### M-6 [plan] Some test-network forms are never followed, and (a)'s tip form in `address`/`member` is never pinned (found here, not in the author's list)

- **What no row follows to a pass in a tip verb:**
  - (b)'s test-network form, which `b3_rerun_tip_test_network_forms_text` pins as text only.
  - (c)'s test-network form, which `jf8_pr63_9a` pins in `export` and does not follow.
- **What no row pins:** (a)'s tip form in `address` and `member` when it is not dropped.
- **Conditions:**
  - A mainnet run with test-network keys that outnumber the seated ones, for (b).
  - A stray key at the other coin type beside a key at no seat's path, for (a) to print undropped.
- **Why Minor:** both fail closed. (d)'s test-network rerun, which uses the same flags and a signet tip, is followed to exit 0 in `address` (measured). Any wrong (b) or (c) string is caught by the text rows.

## Nits

- **N-1 [plan] §11:** it lists "`create` and `upgrade` printing text (d)" as uncovered, but neither verb prints (d) at all.
  - `create` reads its chain cards through `sibling::read_one` → `read_card_any_network` and never calls `check_card_network`.
  - `upgrade`'s md1 coin-type warning (`app/create.rs:1643`) carries no rerun.
  - Say "neither prints (d)" instead of "no row".
- **N-2 [plan] Coverage map overclaims:**
  - Line 76 maps "`f != Fingerprint::default()`" to `b3_at5_unchecked_text`, but COnA and COA have no `00000000` entry. `mr-batch-2-build-r1` S1 M-2's gap stands, as §3 says.
  - Line 22's "not reachable on one chain" is unmeasured but correct: under the path convention a changed seat takes a new round, `m/Pr'/coin'/(32·r + i)'`, so a new letter never shares a path.
- **N-3 [plan] Step 7 table:**
  - "L4899 … if extended" leaves an editorial choice. The chapter quotes that warning only up to "…", so nothing needs changing there.
  - "`make -C docs/manual audit …`" elides its arguments; they are in `manual.yml` L185-192.

## Mandatory checks, briefly

1. **Coverage.** I read all 146 map lines against §13 and every hunk of `dd7cf5c7..532a6354`. Every normative sentence maps somewhere. The author's four uncovered items are graded above (N-1, M-3, M-5, M-4), plus M-6.
2. **Step order and placement.** Every step's rows assert only on what exists by then. Every *Tests that change* entry sits in its step's RED with its new value. D3 is conditional and placed in step 6, which is fine. The one gap is M-2's missing test.
3. **RED rows can fail.** Every row's RED state is the plan's (measured above). Each named mutant would fail its row. I found no plausible false PASS that the text rows miss. The likeliest mutant, tip form keyed on "given `--height`", is caught by `b3_rerun_tip_bare_verbs_text`'s `lost-or-stolen` leg.
4. **Gate.** It can fail (demo reproduced). Its row counts are the plan's own table. MISSING blocks the step 8 exit 0. Regtest runs on the pinned Core.
5. **Undecided points.** No product point is left undecided. D1 is right and changes no text. Step 6's "how the form reaches each text" is code, and every verb's form is decided by §7 `--network` and B3-MD1 (c). I grepped every "rerun with" a `--network` flag in `crates/*/src`: only (a) to (d), the already-tipped create texts and the excluded TLV refusal.
6. **Pre-answered minors.** Covered by §3's lead sentence. The table misses three items (M-1). Re-graded in touched text:
   - r2 M-1 stays pre-answered (its rows exist; I-1 only changes their allowlist handling).
   - r2 M-2 is secret handling, never gating.
   - r2 N-1 stands.
   - spec r1 M-1 to M-3 stay Minor. M-1 still fails safe with the row as TRACE gives it.

## Design concern (ungraded)

The toolkit chapter's new prose is left to the builder, which is right for a slim plan. That covers step 7's L40 Network row and the L4384 sentence. No gate reads printed text in the chapter, so the whole-diff review should read those passages against §13 word for word.
