# Fold of review r3: build plan for spec PR 76 (fold I readings), with a steps 4-5 sweep

- **Report folded:** `design/agent-reports/plan-fold-i-readings-r3.md`, C/I/M/N = 0/3/2/2 (reviewed `8994716f`, persisted at `76ca1fee`).
- **Fold commit:** `4775a9b7` on `plan/fold-i-readings` (draft PR #79). `git diff 76ca1fee..4775a9b7` is the fold alone. Normal push.
- **Author:** Opus 5.5, the plan's author. Effort is whatever the dispatch set; it is not stated here as fact.
- **Scope:** the three Importants, then one pass over all of steps 4-5, at the coordinator's direction. This flow had produced an Important in every round (r1 I-2, r2 I-1, r3 I-1 to I-3), so the pass closes the whole class: actions with no runnable command, no working directory, or a value copied by hand.

## Findings and actions

| r3 id | Verified at `8994716f`? | Action |
|---|---|---|
| I-1 | Yes. Step 4 opens the toolkit PR "after the mr PR (step 5) exists", but 5.1's body needs the toolkit link. Neither the toolkit PR nor either body edit had a command. | The toolkit PR moves to 5.2, after the mr PR. 5.1's body holds the placeholder line `Toolkit manual PR: (added in step 5.2)`. 5.2 writes the toolkit body: the fixed text plus the mr URL from `target/gate/mr-pr-url.txt`. It opens the toolkit PR from the toolkit worktree with `gh pr create --repo bg002h/mnemonic-toolkit --draft --base master --head build/mr-fold-i-readings-manual …`. It then swaps the placeholder for the toolkit URL and runs `gh pr edit <mr URL> --repo bg002h/mnemonic-refugium --body-file …`. |
| I-2 | Yes. 5.3's FOLLOWUPS commit had no push, and 5.4 offered the PR next. | 5.6 is now a block that commits, runs `git push origin build/fold-i-readings`, checks that `HEAD` equals `origin/build/fold-i-readings`, and prints `pushed`. 5.8 is an offer-check block: it confirms with `gh pr view` that each PR is still a draft and that its `headRefOid` is the local HEAD, then prints `offer-ok`. The offer comes only after that line. |
| I-3 | Yes. The re-review brief was the first brief with only the report path changed. | 5.3 now prints the brief from the plan. From round 2 on it adds a paragraph naming the previous report by absolute path and the fold commit (HEAD). The reviewer is asked to check that each earlier Critical and Important is closed, to tag each finding `from fold <hash>` or `pre-existing`, and to put the fold-caused count on line 2. 5.4 tells the implementer to pass that count on as written, never to derive one. |
| M-1, M-2, N-2 | Not checked (not folded). | `deferred-minor` FOLLOWUPS entries. |
| N-1 | (Closed by the sweep.) | The round-naming rule names every round's report: `N`, with round 1 `whole-diff-mr-fold-i-readings.md` and round N `-r<N>.md`. Its entry is filed as `resolved` by the fold commit. |

## Fixed by the sweep beyond the three

- **Chained blocks.** Every block of steps 4-5 is one `&&` chain from an explicit `cd`, ending in a line that proves success (`manual-pushed`, `pushed`, `offer-ok`, or a URL). Step 4 used to be unchained, so a failed linter still committed and pushed.
- **Step 4's commit message.** It was given after the block that reads it, with `<GREEN>` to fill by hand. A block now writes it first and takes GREEN from `git log --grep '^GREEN: build readings of fold I'`. The three `--grep` patterns match nothing on master `69014623` (measured: 0 each).
- **`gh` calls.** Every one names `--repo`, so none depends on the cwd's remote.
- **Nothing copied by hand.** The fixed texts (both PR bodies and the review brief) sit between marker lines in "The fixed texts of step 5", and the blocks extract them with `awk`. Hashes come from git. URLs come from `target/gate/{mr,manual}-pr-url.txt`. Counts come from the report's required first line, `C/I/M/N = c/i/m/n`.
- **5.5 fold.** The message file is named and its contents given. A block commits with `git add -u`, pushes, and checks the push.
- **5.7 verdict.** A block refuses unless the last round's counts are 0/0/…. It then writes the `Review:` line and runs `gh pr edit`.
- **Earlier deferred entries now partly moot.** `mr-plan-fir-r1-m1` (message files and pushes) no longer applies to step 4, and `mr-plan-fir-r2-m2` (unchained blocks) no longer applies to steps 4-5. Both stay open for steps 0-3. `mr-plan-fir-r1-m4` (no template for the deferred-minor line) is unchanged.

## Gate

No code edit changed, so there was no nextest run. All 12 blocks of steps 4-5 were extracted from the plan and run as written with zsh, each from a fresh Bash call. They ran against stand-ins at the plan's paths:

- local bare remotes for mnemonic-refugium (master `69014623`) and the toolkit (master `4d703bb4`);
- a build clone at `/scratch/code/shibboleth/mr-fold-i-readings-build` on `build/fold-i-readings`, with stand-in RED, GREEN and close commits;
- in step 4, the toolkit repo path replaced by a stand-in clone (the only substitution).

`gh pr create` ran for real with `--dry-run` appended and returned a stub URL. `gh pr edit` and `gh pr view` were stubbed, and the `--jq` expression was run for real on PR 79.

| Run | Result |
|---|---|
| step 4 | message `(refugium GREEN 0bab184e)`; T applied; markdownlint 0 errors, cspell 0 issues, lychee 0 errors; pushed; `manual-pushed` |
| 5.1 | body with RED `98ef0124`, GREEN `0bab184e`, close `6aefb63c` and the gate lines; real dry run: title, draft true, base master, head build/fold-i-readings, assignee bg002h |
| 5.2 | toolkit body with the mr URL; real dry run on bg002h/mnemonic-toolkit (head build/mr-fold-i-readings-manual); placeholder swapped; `gh pr edit` with the mr URL |
| round 1 (5.3, 5.4, 5.5) | brief with the round-1 report path; `pushed 0/1/1/0`; fold `pushed` |
| round 2 (`N=2`, the only edit) | brief plus the re-review paragraph (previous report path, fold `809d6763`); `pushed 0/0/1/1`; 5.6 `pushed`; 5.7 `Review: whole-diff review round 2, … C/I/M/N = 0/0/1/1; …`; 5.8 `offer-ok` and both URLs |
| round 3 naming | brief names `…-r2.md` as the previous report |
| negatives (each exit 1; nothing written, committed or pushed) | persist at N=3 with no report; brief at N=4 with the previous report missing (prints nothing); 5.7 on round 1 with an Important open; 5.8 with an unpushed commit |
| `gh pr view --jq '"\(.isDraft) \(.headRefOid)"'` on PR 79 (real) | `true 76ca1fee…` (= origin head) |
| `python3 scripts/trace-quote-check.py` | exit 0, 192 pieces: 0 new, 192 allowlisted; 0 stale; 0 unparsed |
| `python3 scripts/test_plan_edits.py` | `Ran 3 tests`, `OK` |
| `plan-edits.py --check` | R 15, G 6, B 11 (stand-in hashes) apply; T applied 5 in the stand-in toolkit |

**Left for the controller:** the hook blocks recursive deletes, so the stand-ins are still in `/scratch/code/shibboleth/zz-standin-r3-DELETE-ME`. They hold no state on GitHub. The plan's two worktree paths are free.

## FOLLOWUPS entries added

| Entry | r3 id | Status |
|---|---|---|
| `mr-plan-fir-r3-m1` | M-1 brief paths for the spec, RULES.md and the manual text | `open` (tag `deferred-minor`) |
| `mr-plan-fir-r3-m2` | M-2 `mr --help` names no binary | `open` (tag `deferred-minor`) |
| `mr-plan-fir-r3-n1` | N-1 later rounds' report names | `resolved` by the fold commit's sweep |
| `mr-plan-fir-r3-n2` | N-2 the round is missing from the persist message | `open` (tag `deferred-minor`) |
