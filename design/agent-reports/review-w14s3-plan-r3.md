**⚠ r3: 0C/5I/3M/0N**

# W-14 s3 plan review r3 FINAL (reviewer Opus, medium)

Head 5d1693aa, branch plan/w14-stage3, PR #159. Whole plan; every printed command run as printed.

## Findings (appended as found)

### I-1 [fold ff796ead, r1 I-4's prescribed text; Sonnet medium judgement fold] A partial-command advice row has two allowed labels, and the "printed" one is a certain STOP

Where: design/PLAN_w14s3.md:69 (step R, the TRACE bullet: "Add no line to `scripts/trace-runs-allowlist.txt`. A \"printed\" row whose test cannot run its printed command is a STOP.").

Failure. `w14s3_child_no_card_every_letter` runs advice that `mr` prints as a flag only. Spec section 10 says the no-card usage refusal "prints `--letters B,C,D,E,F,G,H,I,J,K,L,M,N,O,P` as a flag, not a whole command", so the test must type `child` itself. Under definition 2 of `scripts/trace-runs-check.py` that never counts as a run ("A printed value inside a typed command is not a run"). I ran this on a `git archive` copy of 5d1693aa (/scratch/cache/w14s3-r3-probe). I added a TRACE row of the plan's form, with Quote `(SPEC_w14_stage3_root.md 3.2 no-card usage refusal)` and a Rule cell saying the refusal's `--letters …` is "run as printed". I added a test that takes that flag from stderr with `split('`')` and runs `mr child --network signet <flag>`. Results:
- Without a rows entry: `UNLISTED: … w14s3_child_no_card_every_letter [run note]`, exit 1.
- Listed "printed": `NEW: TRACE L14753 w14s3_child_no_card_every_letter: runs nothing printed`, exit 1. Under the plan this is a STOP.
- Listed "not printed": exit 0, so the row is never judged. But CLAUDE.md "Process gates" keeps "not printed" for rows about no command mr prints.

So the implementer has to choose between a STOP and a label the repo's rule does not allow. CLAUDE.md already decides this case: a row of that kind is listed "printed", marked as partial-command advice in its FOLLOWUP, and gets a "runs nothing printed" allowlist line in the commit that writes it. Stage 1 did exactly that (`scripts/trace-runs-allowlist.txt` "W-14 stage 1's partial-command advice rows (FOLLOWUP w14s1-runs-owed, class (P))"). The plan's blanket "Add no line" rules that path out.

Fix, plan, exact. In design/PLAN_w14s3.md line 69, replace
`Add no line to `scripts/trace-runs-allowlist.txt`. A "printed" row whose test cannot run its printed command is a STOP.`
with
`List `w14s3_child_no_card_every_letter` "printed": it is partial-command advice (spec section 10: the refusal prints `--letters B,C,D,E,F,G,H,I,J,K,L,M,N,O,P` as a flag, so its test types `child` itself). In this commit, append to `scripts/trace-runs-allowlist.txt` the comment line `# W-14 stage 3's partial-command advice rows (FOLLOWUP w14s3-build-impact item (23), class (P)):` and the line `["w14s3_child_no_card_every_letter", "runs nothing printed"]`. Add no other line to `scripts/trace-runs-allowlist.txt`. Any other "printed" row whose test cannot run its printed command is a STOP.`

Fix, FOLLOWUPS, exact. In design/FOLLOWUPS.md, entry `w14s3-build-impact`, replace the line
`  - **(23)** spec section 8.1's new rows and 8.2's changed tests: `owed-to-build`.`
with
`  - **(23)** spec section 8.1's new rows and 8.2's changed tests; `w14s3_child_no_card_every_letter` is partial-command advice (P: its test runs the no-card refusal's printed `--letters B,…,P` in a `mr child` command it types; `runs nothing printed` in the allowlist): `owed-to-build`.`

Check run. With the rows entry "printed" plus those two allowlist lines, the probe's `python3 -I scripts/trace-runs-check.py` exits 0 ("0 new, 631 allowlisted"). The `followups` regex (`^  - \*\*\(23\)\*\*.*$`, owed = "`owed-to-build`" present and "`closed`" absent) still parses the new line.

### I-2 [pre-existing, plan commit b4590c2f] `red`, `green STEP` and `final` cannot pass: nextest prints each test twice, and `parse_log` counts both

Where: scripts/plan-w14s3-check.py:249-253 (`parse_log`), used by `passes` and `fails`. The gate calls them at scripts/plan-w14s3-gate.sh:111 (`red-all-fail`), 117-118 (`due-pass`, `later-fail`) and 141 (`new-all-pass`). The plan prints those modes at design/PLAN_w14s3.md:72, 41-42 and 127.

Failure. `nextest_set` and `final`'s `test` run nextest with `--status-level all --final-status-level all`. With those flags, nextest 0.9.140 (the installed one) prints every test's status line again in the final summary. I ran it on two mr-codec lib tests (log /scratch/cache/w14s3-r3-nx.log):
`PASS [   0.004s] (1/2) mr-codec unlock::w14s2s2_bound_tests::w14s2s2_bound_equal_after_dates` appears twice, and so does the other test. `parse_log` appends each match (`seen.setdefault(leaf, []).append(...)`), so it returns `{'w14s2s2_bound_equal_after_dates': ['PASS', 'PASS'], …}`. `cmd_passes` requires `res.get(n) == [want]`. So on a correct build, every row is reported "not PASS once" or "not FAIL once". The R step's printed check `bash scripts/plan-w14s3-gate.sh red` ("all 27 rows FAIL exactly once") prints FAIL on a correct RED commit. So does every `green G1..G8`, and `final`'s `new-all-pass`. The self-test misses this because its log writes one line per test (scripts/test_plan_w14s3_check.py:108). The W-14 s2 helper hit the same output and dedupes by (binary, test) (scripts/plan-w14s2-s2-check.py:244-253, "nextest prints a test in its status lines and again in the final summary, counted once").

Fix, exact (run on a `git archive` copy of 5d1693aa, /scratch/cache/w14s3-r3-probe).
1. In scripts/plan-w14s3-check.py `parse_log`, replace the three lines
`    seen = {}` / `    for m in re.finditer(…same regex…, txt, re.M):` / `        seen.setdefault(m.group(3).split("::")[-1], []).append("PASS" if m.group(1) == "PASS" else "FAIL")` / `    return seen`
so that the function body reads (the regex line itself is unchanged):
```
    seen = {}  # one status per distinct (binary, test): nextest prints each test again in its final summary
    for m in re.finditer(r"^\s+(PASS|FAIL|SIGABRT|SIGSEGV|TIMEOUT)\s+\[[^\]]*\]\s+(?:\(\s*\d+/\d+\)\s+)?(\S+)\s+(\S+)", txt, re.M):
        seen[(m.group(2), m.group(3))] = "PASS" if m.group(1) == "PASS" else "FAIL"
    res = {}
    for (_, full), st in seen.items():
        res.setdefault(full.split("::")[-1], []).append(st)
    return res
```
2. In scripts/test_plan_w14s3_check.py, right after the line `expect("passes upto:G1 on a log of passes", run(d, "passes", str(d / "ok.log"), "upto:G1"), 0)`, insert:
```
(d / "twice.log").write_text(log + log)
expect("passes upto:G1 when nextest's final summary repeats each line", run(d, "passes", str(d / "twice.log"), "upto:G1"), 0)
```
RED: the new self-test against the old helper prints `self-test: FAILED: ["passes upto:G1 when nextest's final summary repeats each line"]`. GREEN: with the fix it prints `self-test: all plants caught`, and the fixed `parse_log` on the real log returns `['PASS']` once per test. A name in two binaries still counts twice, so "exactly once" keeps its meaning.

### I-3 [pre-existing, plan commit b4590c2f] G8's "re-capture with the repo's capture command" cannot be run: on master one capture panics and the other bakes fold J's lines into the base

Where: design/PLAN_w14s3.md:113-115 (G8: "re-capture `fj1_base` and `fj2_base` `runs.json` with the repo's capture command and check that the diff holds only first lines, index lines and mask texts").

Failure. The repo's capture commands are the `#[ignore]`d tests `fj1_capture_base` (`FJ1_CAPTURE=1`) and `fj2_capture_base` (`FJ2_CAPTURE=1`). Their docs say each runs once, at its fold's RED step, "and never again" (fj2_guard.rs:13-17). I ran them on unmodified 5d1693aa in my own worktree (log /scratch/cache/w14s3-r3-capture.log):
`FJ1_CAPTURE=1 FJ2_CAPTURE=1 cargo nextest run --locked -p mr-cli --test cli_tests -j 8 --run-ignored only -E 'test(/(^|::)fj[12]_capture_base$/)'`
- `fj2_capture_base` FAILS: `assertion left == right failed: j1: the base run exits 0: mr: `--root` makes the first card of a new seed set, and only that card. Type `--root-first-card` …` (left 2, right 0). Its runs leave out `--root-first-card`, which `--root` now requires.
- `fj1_capture_base` passes but rewrites `fj1_base/runs.json` with 101 changed lines before any stage-3 change. The base is fold J's pre-J1 output, and the capture writes today's fold J lines ("this set may have addenda: …", "§5d)", the yearly line …) into it. The guards then add those lines a second time.
So at G8 one capture STOPs, and the other's diff cannot "hold only first lines, index lines and mask texts". The W-14 stage 2 plans hit the same bases: they edited them in place (design/PLAN_build_w14-stage2.md:154-158 D5; design/PLAN_w14s2_s2.md:106-108: "each captured once at its fold's step … so they do not change").

Fix, exact. In design/PLAN_w14s3.md, replace
`re-capture `fj1_base` and
    `fj2_base` `runs.json` with the repo's capture command and check that the diff holds only
    first lines, index lines and mask texts.`
with
`re-expect `fj1_base` and
    `fj2_base` `runs.json` (section 11 item 25) by editing them in place: each base line that a stage-3 text replaces takes its new text, as W-14 stage 2's goldens did (`design/PLAN_build_w14-stage2.md` D5). Never run `fj1_capture_base` or `fj2_capture_base` (on master the first rewrites 101 lines with fold J's own lines, and the second panics "j1: the base run exits 0"). `git diff` of the two files holds only first lines, index lines and mask texts.`
(The capture command above was run as printed. My worktree's runs.json was restored with `git checkout`.)

### I-4 [pre-existing, plan commit b4590c2f] `check-selftest` runs in every gate mode but its self-test copies the LIVE design files and expects the pre-P1 state, so from P1 on every gate mode prints GATE FAIL on a correct build

Where: scripts/plan-w14s3-gate.sh:87 (`run check-selftest python3 -I scripts/test_plan_w14s3_check.py`, top level, before `case "$mode"`); scripts/test_plan_w14s3_check.py `fresh()`, which copies the live design files and expects `edits pre` = 0, `followups P0` = 0, `edits post` red and `followups P1` red. Plan lines 55, 70, 129 and every `green STEP` run reach it.

Failure, run. I applied P1 exactly as the plan says (T1/T2 edits, followups-apply) to a copy of 5d1693aa (/scratch/cache/w14s3-r3-p1) and ran `bash scripts/plan-w14s3-gate.sh p1`:
`FAIL check-selftest` … `self-test: FAILED: ['clean copy: edits pre', 'clean copy: edits post is red', 'clean copy: followups P0', 'clean copy: followups P1 is red (owners not applied)', 'followups-apply']`, then `GATE p1: FAIL`, though `edits-post` and `followups-p1` PASS. The same check runs in `red`, `green STEP` and `final`, so the implementer cannot get a PASS at any step after P0 without changing the gate (a decision) or ignoring a printed GATE FAIL.

Fix, exact. In scripts/plan-w14s3-gate.sh delete the top-level line
`run check-selftest python3 -I scripts/test_plan_w14s3_check.py`
and insert it as the first line of the `plan)` case, directly above `    run edits-pre python3 -I $chk edits pre`:
`    run check-selftest python3 -I scripts/test_plan_w14s3_check.py`
(The self-test checks the checker against the pre-P1 files, so it belongs to the one mode run on them.)
Run: with the fix, the same P1 copy gives PASS for plan-no-code-blocks, rows, steps, coverage, trace-quote, trace-runs, build-mr, edits-post and followups-p1, and no check-selftest line. Its one FAIL, spec-gate-default, is my copy's missing git history ("design/SPEC_refugium_mr1.md not at e329ab29": the copy was `git init`ed), not the plan; in the real worktree that commit exists and the P0 spec gate passed. On 5d1693aa unchanged, `plan` mode still runs the self-test, which passes there (controller's P0 PASS).

### I-5 [pre-existing, plan commit b4590c2f; spec gap the plan inherits] G7 requires `oldtexts` green, but three `SPEC_refugium_mr1.md` places that hold old texts are on neither spec section 5's list nor a section 11 page, so the implementer must write their new wording

Where: design/PLAN_w14s3.md:102-108 (G7: "`design/SPEC_refugium_mr1.md` rewritten to the stage-3 texts at every place the old texts stood … `oldtexts` is green except `S_HINT_LIT`"); scripts/plan-w14s3-check.py `MR1_OLD` = ["this root makes letters", "mask does not list", "a root is made with letter A"]; spec section 5 cites only L14794-14795, 14799-14800, 14860-14861, 14936-14939, 27818-27836, 27868-27869, 27917-27920, 30302-30306, 30323-30326 plus the §5c pages.

Failure. `grep -n` of MR1_OLD in SPEC_refugium_mr1.md (unchanged since e329ab29) also hits three places no spec text covers:
- L23479-23487, the §5e paragraph "**`mr child --letters` outside the mask** (owner, walk J-B1; **AT20**). Today's usage refusal "this root's mask does not list <L>" … joined as a list." (AT20 is deleted, S3; the spec says nothing of this paragraph, nor of its new-person advice).
- L27997-27999, the parenthesis "(W-14 stage 1, errata E59 item 8: `mr child` refuses a letter its plate's mask does not list, AT20, so one command naming letters of two roots exits 2 with either plate)". After stage 3 that command exits 1 (4.2 item 4), so the reason has to be reworded, not just deleted.
- L30256, §7 `mr root` "**Prints**: the 24 words, … with "this root makes letters <list>"".
`oldtexts` (G7, `final`) stays red until each is rewritten, and no text says what it becomes: delete or reword the AT20 paragraph, keep or drop its new-person advice, and what reason the parenthesis now gives. Those are wording choices left to a Sonnet implementer, which the brief's one question forbids.

Fix, exact. In design/PLAN_w14s3.md G7, after "`design/SPEC_mr_codec_api.md`
   (`non_exhaustive`, `RootMaskEmpty` gone)." insert:
` Three places outside section 5's list also change (whitespace as the file wraps): (a) the §5e paragraph from "**`mr child --letters` outside the mask** (owner, walk J-B1; **AT20**). Today's" to "<list> the mask's letters, ascending, joined as a list." becomes "**`mr child --letters` outside the mask** (owner, walk J-B1; **AT20**): deleted by W-14 stage 3 (`design/SPEC_w14_stage3_root.md` 4.2). `mr child` takes any letter B to P; a letter of another root reads "letter <L> (seat @<i>): not a child of this root as read: no words printed", and the run exits 1."; (b) "(W-14 stage 1, errata E59 item 8: `mr child` refuses a letter its plate's mask does not list, AT20, so one command naming letters of two roots exits 2 with either plate)" becomes "(W-14 stage 1, errata E59 item 8; since W-14 stage 3 a letter of another root reads "not a child of this root", so one command naming letters of two roots exits 1 with either plate)"; (c) in §7 `mr root` **Prints**, `with "this root makes letters <list>",` becomes `with G14's line ("this plate names letters <list>: …" or "this plate names no letter: …", `design/SPEC_w14_stage3_root.md` 3.1),`.`
The (a) text is 4.2's table cell ("`--letters` names it" × "every seat fails") and item 4's exit rule; (b) is item 4 applied to two roots' letters; (c) is 3.1's G14. The new-person advice of AT20's way-out goes with AT20 (S3 deletes AT20 whole). If the controller judges dropping that advice a product point, it goes to the architect instead.
Run: I applied (a)-(c) with a whitespace-normalised, match-exactly-once replace to a copy of SPEC_refugium_mr1.md (/scratch/cache/w14s3-r3-i5, removed after). Each matched once. The remaining MR1_OLD hits are L14939, L20065, L20486, L20491, L30300, L30302: all at section 5's listed lines or the §5c pages of section 11 items 18-21, which the plan already rewrites.

### Minors (one line each; for FOLLOWUPS `deferred-minor`)

- M-1 [b4590c2f] scripts/plan-w14s3-gate.sh `final` claims full CI but omits the CI test job's "Required typed API tests are compiled and selected" step (`python3 -I scripts/test_w14s2_api_inventory.py` and `scripts/w14s2-api-inventory.py --nextest-json`). Fails closed: CI runs it.
- M-2 [b4590c2f] PLAN P1: T1's old text wraps across lines in the spec, so a literal find/replace misses it. It fails closed, because `edits post` stays red. The plan could say "match with whitespace normalised", as plan-w14s3-check.py `norm` does.
- M-3 [b4590c2f] PLAN:126, M step: "the `manual-mr` lint for `mr --help`" names no command. Only `final` runs it (gate:69-80), at B, after the toolkit PR has merged, so a lint failure then costs a second toolkit PR. It fails closed.

## Not covered

Windows/macOS CI, the regtest job, the manual PDF, mutants. I did not rebuild the toolkit for `make audit`/doc-flag-lint, and did not build the RED rows themselves (no test code exists before R). RED expectations were checked against master behaviour: `mr child --letters A` is accepted on master, and clap's requires text and exit 2 were confirmed.

## Fold accounting

1 of 5 I (I-1) comes from the previous fix commit ff796ead, a Sonnet medium judgement fold that applied r1 I-4's text. The r2 fold (d93fe7a2/5d1693aa) only filed Minors and contributes nothing. I-2 to I-5 and M-1 to M-3 were in the plan commit b4590c2f and missed by r1 and r2. 0 of 3 M come from a fold.

C / I / M / N: 0 / 5 / 3 / 0
