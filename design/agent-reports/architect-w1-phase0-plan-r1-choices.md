architect claude-opus-5-5: 4 answered; 0 prior rulings changed

# Architect: W1 phase-0 plan r1, the four Importants that need a choice (I-1, I-5, I-9, I-11)

Claude Opus 5.5 (claude-opus-5-5), agent type analyst, 2026-11-16. Brief:
`coordinator/briefs/architect-w1-phase0-plan-r1-choices.md` and `architect-standing.md`. Head a75d08ce3
(crates = mr master 4e927cc7). All runs were in a `git archive` copy, `/scratch/cache/arch-w1p0-r1c` (outputs in its
`runs/`), with `CARGO_TARGET_DIR=/scratch/cache/arch-w1p0-r1c-target`, plus a scratch clone
`/scratch/cache/arch-w1p0-r1c-clone` for check 8. I also ran `scripts/spec-gate-mr-sitting.sh` read-only from the
worktree, on the real spec and on my patched copy. Every "old" text below was asserted to occur exactly once
(`str.count == 1`) by the script that applied it: `runs/apply_plan.py` for the plan, inline scripts for the spec, the
TSV and the gate. Nothing in the shared worktree was edited except this report.

## Q1 (I-1): the reviewer's recommended row (default walk, exit 0)
Why: the run is a default walk, and on J1pp nothing matches in the bare walk, so §14.9 item 2(b) asks both B and D.
B then matches (item 4, "exactly as one whose bare child matched") and D stays failed. The exit code is the shipped
scheme computed after the re-checks (item 5). Shipped `child.rs:286-290` prints K70 for an unnamed failing letter and
does not set `bad`; `:356-360` then exits `bad || !matched_any`, which is 0. I ran `w14s3_child_exit_rule` on
unmodified code: `PASS ... w14s3_cli::w14s3_child_exit_rule`. With the plant `bad = true; // PLANT` after child.rs:288
it gives `FAIL`, `left: Some(1) right: Some(0)`. So that test pins exit 0. The default walk is also the stronger row.
Under `--letters B,D`, D's named failure forces exit 1 whatever `matched_any` is, so only the missing T23 line would
catch a `matched_any` taken from the bare walk. In the default walk, both the exit code and T23 catch it. The plan
text also stays as it is, with no flag added. The row cannot run before C6: ST-C-03 does not exist at head (the
reviewer's grep, `0`).
Change: `design/PLAN_w1_phase0.md`
- old: `(ii) exit 1, ST-C-04 for D after D's letter line, no ST-C-04 for B, and no T23 "this root made no seat of this card"`⏎`  (B matched after its re-check).`
- new: ``(ii) exit 0 (the shipped default-walk rule: B matched after its re-check; D's failing letter leaves the exit code unchanged, as in ms_child_pass_default_walk (a) and w14s3_child_exit_rule); stdout holds D's K70 line `letter D: not grown from this plate (an independent seed, or one grown from another parent): no words printed`, then ST-C-04 for D and seat @1 as the next line; no ST-C-04 for B; `letter B: matched`; and no T23 "this root made no seat of this card" (B matched after its re-check).``
Fold: yes (plan only; no spec text affected, so no erratum).

## Q2 (I-5): a shared literal fixture file, `crates/mr-codec/tests/fixtures/j1.handback`
Why: a codec-side builder would make the bytes with the same `handback::write` the row tests, or with a second copy
of FX1, `keys_for` and `record` (`root_fixtures/mod.rs`). The first makes "the values written" circular. The second
is duplicated fixture logic that can drift. A literal is an oracle independent of the writer. C3's assertion that
the J1 builder writes exactly those bytes ties both crates to one source. Measured: `every_test_file_is_listed`
(`crates/mr-codec/tests/all.rs:190-215`) skips names that do not end in `.rs` and directories without `main.rs`. I
ran it in the clone with the fixtures directory added: `PASS`. A cross-directory `include_str!` already exists:
`w14s3_cli.rs:21`. Spec §18.1 (:1381-1383) says J1's hand-back is what `handback::write` writes for J1. C3's equality
assertion makes the literal exactly that, so no spec text is affected.
Change: `design/PLAN_w1_phase0.md`
- old: ``Nothing but `mod.rs`, `text.rs`, `handback.rs` is created under `sitting/`.``
  new: ``Nothing but `mod.rs`, `text.rs`, `handback.rs` is created under `sitting/`. J1's hand-back bytes are a literal file, `crates/mr-codec/tests/fixtures/j1.handback` (§18.1's J1 hand-back: the §5 lines in grammar order, FX1's walk 2b children B and D on coin 1 and J1's two signet records), its values written out once at C1 from a scratch run of `bip85::grown` on FX1's master and `root_fixtures`' J1 keys (that run's output in the build report); `sitting.rs` reads it with `include_str!("fixtures/j1.handback")`, and `ms_rr_handback_reader`'s expected values are literals in `sitting.rs`, never values `handback::write` made.``
- old: ``the 22 rows of section 3, `fj2_flag_root_first_card_needs_root` rewritten (section 5), TRACE rows appended.``
  new: ``the 22 rows of section 3, `fj2_flag_root_first_card_needs_root` rewritten (section 5), TRACE rows appended. `ms_rr_matches_root_run` first asserts `handback::write(<J1's built value>)` equals `include_str!("../../mr-codec/tests/fixtures/j1.handback")`, so the J1 builder and the codec row share one byte source.``
- old: ``  `w1p0_stop7_texts.rs`, each listed in its crate's `tests/all.rs` (`every_test_file_is_listed` passes).``
  new: ``  `w1p0_stop7_texts.rs`, each listed in its crate's `tests/all.rs` (`every_test_file_is_listed` passes); and the fixture``⏎``  `crates/mr-codec/tests/fixtures/j1.handback` (not a `.rs` file, so `every_test_file_is_listed` skips it).``
Gate, `scripts/plan-w1-phase0-gate.sh`:
- old: `    allowed = [r"^crates/mr-codec/src/", r"^crates/mr-codec/tests/(all|sitting)\.rs$", r"^crates/mr-cli/src/",`
- new: `    allowed = [r"^crates/mr-codec/src/", r"^crates/mr-codec/tests/(all|sitting)\.rs$", r"^crates/mr-codec/tests/fixtures/j1\.handback$", r"^crates/mr-cli/src/",`
Run (`--built`, BUILD = the clone with one commit adding `fixtures/j1.handback` and a decoy `fixtures/j2.handback`):
the original gate printed `MISS: the diff touches crates/mr-codec/tests/fixtures/j1.handback ...` and the same for
j2. The patched gate printed only the j2 line. Fold: yes (plan and gate).

## Q3 (I-9): `(resolved <step>)` plus `Closes:`/`Part-of:`, the reviewer's regex edits, and two more gate edits
Why: the one-line form already has a precedent, `- \`w1-spec-r1p-m9\` (closed-by-B51)` (FOLLOWUPS.md:8708). A
commit cannot name its own hash, so the step name plus the `Closes:` trailer (found with `git log --grep`) is the
form a GREEN commit can write about itself. The reviewer's form and the alternatives tied on soundness, so I took
the smaller, which is the reviewer's. I added two gate edits that the ruling needs:
- **`--built --full` requires `resolved`.** Without this the Final gate passes when no line was ever closed: a check
  that cannot fail on the plan's own rule. Intermediate `--built` runs (C10, plan :99) still accept both forms.
- **The MINOR set accepts `(resolved …)`.** C11 closes `w1-spec-r1p-m4`, and the old regex `\(deferred-minor\)` would
  then report `MINOR ids differ ... plan-only ['w1-spec-r1p-m4']` (run 2K0 below).
Plan changes, `design/PLAN_w1_phase0.md`:
- old: ``Owned by the build, closed by a named GREEN commit (the commit message carries `Closes: <id>`; where the lines live is``⏎``STOP-4):``
  new: ``Owned by the build, closed by a named GREEN commit on the build branch (STOP-4): the commit's message carries `Closes: <id>`⏎and the commit changes the line's `(owed-to-build)` to `(resolved <step>)`, e.g. `(resolved C2)`; a line closed in parts⏎(`w1-bi-16`, `-19`, `-20`) is changed by C11 only, each earlier commit of it carrying `Part-of: <id>`; `w1-spec-r1p-m4`⏎likewise reads `(resolved C11)` from C11. Plan mode passes only while every OWNED line is open (C0); `--built` accepts⏎either form; the Final `--built --full` requires every OWNED line `(resolved <step>)`:``
- old ``Closes `w1-bi-16` (code part) and `w1-bi-21`.`` -> new ``Closes `w1-bi-21`; `Part-of: w1-bi-16` (code part).``
- old ``Closes `w1-bi-19` (code part).`` -> new ```Part-of: w1-bi-19` (code part).``
- old ``Closes `w1-bi-20` (code part).`` -> new ```Part-of: w1-bi-20` (code part).``
- old ``Closes the manual parts of `w1-bi-16`, `-19`, `-20` and `w1-spec-r1p-m4`.`` -> new ``Closes `w1-bi-16`, `w1-bi-19`, `w1-bi-20` and `w1-spec-r1p-m4` (their manual and pin parts): one `Closes:` line each in its message, and the four FOLLOWUPS lines read `(resolved C11)`.``
(⏎ = a line break in the file; exact strings are in `/scratch/cache/arch-w1p0-r1c/runs/apply_plan.py`.)
Gate changes, `scripts/plan-w1-phase0-gate.sh` (full diff `/scratch/cache/arch-w1p0-r1c/runs/gate.diff`):
1. old `#  6. FOLLOWUPS: every OWNED id is \`owed-to-build\` and "Owning phase: W1 phase 0"; every NOTOWNED` -> new two lines `#  6. FOLLOWUPS: every OWNED id is \`owed-to-build\` (plan mode), \`owed-to-build\` or \`resolved <step>\`` ⏎ `#     (--built), \`resolved <step>\` (--built --full), and "Owning phase: W1 phase 0"; every NOTOWNED`
2. old `export MODE` -> new `export MODE FULL`
3. the reviewer's: old ``    mm = re.search(r"^- `%s` \(([a-z-]+)\).*$" % re.escape(i), fu, re.M)`` -> new ``    mm = re.search(r"^- `%s` \(([a-z-]+)[^)]*\).*$" % re.escape(i), fu, re.M)``
4. old `for i in re.findall(r"^OWNED (\S+)$", plan, re.M):` -> new `owned_ok = ("owed-to-build",) if mode == "plan" else ("resolved",) if env.get("FULL") == "1" else ("owed-to-build", "resolved")` ⏎ `for i in re.findall(r"^OWNED (\S+)$", plan, re.M):`
5. old `    if mm.group(1) != "owed-to-build" or "Owning phase: W1 phase 0." not in mm.group(0):` ⏎ `        miss(f"OWNED {i}: not an owed-to-build line of W1 phase 0")` -> new `    if mm.group(1) not in owned_ok or "Owning phase: W1 phase 0." not in mm.group(0):` ⏎ `        miss(f"OWNED {i}: not {' or '.join(owned_ok)} as a line of W1 phase 0")`
6. old ``` `(w1-spec-[a-z0-9-]+)` \(deferred-minor\).*Owning phase: W1 phase 0 build" ``` -> new ``` `(w1-spec-[a-z0-9-]+)` \((?:deferred-minor|resolved [^)]*)\).*Owning phase: W1 phase 0 build" ```

Runs, all with the patched gate unless marked orig, and BUILD = the worktree (read-only git reads). FR = FOLLOWUPS
with `w1-bi-01a (resolved C2)`; FC = all five OWNED lines `(resolved …)` plus `w1-spec-r1p-m4 (resolved C11)`. The
`--full` legs ran a copy whose cargo block is `if false` (the python part is the code under test):
- plan, real FOLLOWUPS: `RESULT: PASS (0 misses; 185 coverage rows; ...; mode plan)`
- plan, FR: `MISS: OWNED w1-bi-01a: not owed-to-build as a line of W1 phase 0`, `RESULT: FAIL (1 misses ...)`
- orig `--built`, FR: `MISS: OWNED w1-bi-01a: not in FOLLOWUPS` (the reviewer's RED, reproduced)
- `--built`, FR: no OWNED line (45 misses, all check 7 rows not yet built)
- `--built --full`, FR: `MISS: OWNED w1-bi-16/-19/-20/-21: not resolved ...` (4), with no 01a line
- `--built --full`, real FOLLOWUPS: 5 OWNED misses (the Final cannot pass with the lines left open)
- `--built --full`, FC: no OWNED and no MINOR line; orig `--built`, FC: 5 `not in FOLLOWUPS` and the `MINOR ids differ` miss
The python RESULT was PASS. The script's own `spec gate failed` miss exists only in the archive copy, which has no
git for `git show`. The same spec gate run in the worktree gives `RESULT: PASS (0 misses)`. Fold: yes (plan and gate).

## Q4 (I-11): a new text, ST-FILE-10, not the reviewer's ST-FILE-06
Why: under the reviewer's text, key B with `fingerprint` before `role` would print "this block has no role line" for
a block that has one. That is a false printed fact, and STOP-5's ruling (architect-w1-phase0-plan-stops.md:62-66)
treats a wrong printed fact as Brian's first priority. A reader sent to look for a missing line finds it present.
ST-FILE-10 names the line and the key it must precede, which is true and points straight at the fix. It costs one
§15 row and one range edit in ST-RR-02, so it is not a tie. Detection is deterministic for a parser that keeps its
grammar position. Precedence stays as written: a non-repeating key already given is ST-FILE-05; a repeating key out
of place (a `child` after `verified`) is ST-FILE-10. No erratum is needed: §4.1 and §15 are this spec's own I2
rules, and E84-E86 cover departures from the shipped mr spec. No erratum names ST-FILE
(`sed -n 15718,15804p ... | grep ST-FILE` gives nothing).
Change: `design/SPEC_mr_sitting.md`
- old: `ST-FILE-08, a bad value ST-FILE-09 with the value's rule. Strict`
  new: ``ST-FILE-08, a bad value ST-FILE-09 with the value's rule, a line the grammar puts before a line already given in its block ST-FILE-10 (line = that line; `<key'>` the key of the first such given line; a key already given that does not repeat is ST-FILE-05, not ST-FILE-10). Strict``
- append after the line ending ``hot-floor is none or 0 to 14`) |`` (the ST-FILE-09 row; occurs once):
  ``| ST-FILE-10 | E | `mr-sitting: <file> <path> line <n>: <key> must come before <key'> in this block` (§4.1: a line the grammar puts before a line already given in its block) |``
- old: `the text of ST-FILE-01 … ST-FILE-09 after` -> new: `the text of ST-FILE-01 … ST-FILE-10 after`
Plan, `design/PLAN_w1_phase0.md` (row `ms_rr_handback_strict`; J1's lines per §5 and §18.1: header 1-6, root 8-12,
key B 14-19, so `child B` is at 10 as the plan's ST-FILE-09 leg already says):
- old: ``block ST-FILE-08; `network mainnet` `` -> new: ``block ST-FILE-08; key B's `role` and `fingerprint` lines swapped (line 16 `fingerprint`, line 17 `role`): ST-FILE-10 at line 17, reason `role must come before fingerprint in this block`; `network mainnet` ``
- old: `a block out of order; ST-FILE-09 returning Ok |` -> new: `a block out of order, a line out of grammar order in its block; ST-FILE-09 returning Ok |` (the mutant cell)
Coverage TSV, `design/PLAN_w1_phase0-coverage.tsv`: append after the line
`an unknown key ST-FILE-04, a repeated one ST-FILE-05<TAB>§4.1<TAB>ms_rr_handback_strict` the line
`a line the grammar puts before a line already given in its block ST-FILE-10<TAB>§4.1<TAB>ms_rr_handback_strict`.
Runs: `spec-gate-mr-sitting.sh <patched spec>` gives `RESULT: PASS (0 misses)`. The same spec without the §15 row
gives `MISS: text id ST-FILE-10 used but not defined in §15`, so the gate catches a fold that drops the row. The plan
gate on the patched spec, plan and TSV gives python `RESULT: PASS (0 misses; 185 coverage rows; 32 spec rows; 40 plan
rows; 5 filters; mode plan)`, with all of Q1-Q4's plan texts applied together. The row is RED from C1 (`parse` is
`unimplemented!()`) and cannot be GREEN-run before C2. Fold: yes (spec transcription, plan, TSV).

## Open question (not decided here)
- None at product level. Not asked, so not ruled: a key valid only in another block type (say `network` inside a
  key block) reads as ST-FILE-04 "unknown line" under §4.1's current text. I leave it as written.

## Essential files
- /scratch/cache/wt-mr-refugium-os/design/PLAN_w1_phase0.md:47-57, 66-82, 102-106, 136, 178-187, 208-213, 287-292, 307-326
- /scratch/cache/wt-mr-refugium-os/scripts/plan-w1-phase0-gate.sh:28-37, 50-58, 174-189, 205-215, 258-270
- /scratch/cache/wt-mr-refugium-os/design/SPEC_mr_sitting.md:208-220, 332-356, 921-975, 1064-1073, 1182, 1381-1395
- /scratch/cache/wt-mr-refugium-os/crates/mr-cli/src/child.rs:256-360
- /scratch/cache/wt-mr-refugium-os/design/FOLLOWUPS.md:21-23, 8677-8708
- /scratch/cache/arch-w1p0-r1c/runs/apply_plan.py, /scratch/cache/arch-w1p0-r1c/runs/gate.diff

Counts: Critical 0, Important 0, Minor 0, answered 4, prior rulings changed 0
