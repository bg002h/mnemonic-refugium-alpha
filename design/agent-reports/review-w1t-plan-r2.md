**⚠** r2: 0C/2I/2M/0N

# Review r2: W1T slim plan at c5b81e6d5 (fold c5eddac4a)

Reviewer: Claude Opus 5.5 (claude-opus-5-5), 2026-11-18. Read-only on the plan worktree; scratch clone and own CARGO_TARGET_DIR (/scratch/cache/r2-target-w1t).
Fold author under review: c5eddac4a, Sonnet 5.5 (claude-sonnet-5-5, medium), folding the r1 fix texts nearly verbatim. Findings from the fold: 2 I, 1 M (the other M is pre-existing).

## Per r1 Important
- I-1 fixed. Skeleton leaves `Hot.word1` (handback.rs:72, parse :463, write :613) and the row `ms_w1t_hot_line_letter` runs a whole session (spec row: plan-full to the end), so the writer writes word 1 and the row fails for the stated reason; `bad_letter` fails because the parser takes `orbit` as word1. But see I-B below (the added field).
- I-2 fixed. The new paragraph covers S15/S25/S27/S29/S33; `ClosingIn` at closing.rs has the fields it adds; S31 reuses S29's rename function. Placement (before S0) is fine. `practice::tags` row reason now a skeleton panic.
- I-3 mostly fixed: bootstrap by empty files works for `include_bytes!`; but the post-S34 pass list is wrong for one row (I-A below). The generator regex form is runnable (see I-6).
- I-4 fixed. Harness run on a clone of the head: built mode with the three fns present gives 3 `MISS: ... withdrawn (§T17) but still a fn`; built mode with them renamed away gives 0 misses; plan mode with them present 0 misses, plan mode with them gone 3 misses (as it should). 121 = 124 - 3 is consistent in §1 and §8.
- I-5 fixed. plan-c.txt has no `hot` (grep -c ^hot = 0); sit.rs:185-197 refuses closing flags for a plan without hot; ST-START-09 withdrawn only by the S25/S26 spec change; ST-W-L1 absent before S26. RED-MUT text is true. No gate keys on the kind word (grep REG in gate: no hit).
- I-6 fixed. `cargo nextest list --locked -p mr-sitting -E 'test(/(^|::)ms_closing_i8_parse$/)'` lists 1 (a `closing::tests::` unit test); the same form lists `ms_start_closing_flags` (integration) once and not `_first`; for the not-yet-existing library row it lists 0 now and will list `w1t_tests::practice::ms_w1t_practice_library_current` after S33. Spec text, TSV row and PLAN S35 agree.
- I-7 fixed. Regex extracts the 38-line block (lines 858-895) from the spec; the compare is byte-exact with one trailing newline; TSV owner added.
- I-8 (b) fixed and consistent: §1, §9 (both sentences), gate header 37-39 and gate code :287-290 (TUI crate names only) say the same thing. `git diff BB...HEAD` is three-dot, so a master merge (STOP-P1 is already satisfied: origin/master is an ancestor of head) cannot add false misses.
- I-9 fixed (REG row with planted-fault demand, definition updated).
- I-10 fixed. `BUILD_BASE=<S0's recorded head> bash scripts/plan-w1t-tui-gate.sh --built` is a valid env-prefix form (r1 ran the same with `$(git rev-parse HEAD)`); S0 records it; the line wrap at S36 is inside backticks and harmless.
- I-11 fixed. SPEC:1373, TSV row (section 5 unchanged group), PLAN:378 (Tests (2)) agree; `ms_exit_codes_pinned` exists at crates/mr-codec/tests/sitting.rs:1954; no stale S34 group remains (grep).

Fold placement calls: I-2 insert point ok; I-3 `cases.in` move to S34 ok (S35 list reduced, no contradiction); PLAN:547-548 wording ok; `w1t-i4-line-skip-red` left as is: acceptable (Minor M-B).

## Findings

### I-A [fold c5eddac4a] S34 claims `ms_w1t_exit_codes` passes on the empty library; it cannot (implementer must decide)
- Where: design/PLAN_w1t_tui.md:151 ("After S34 `ms_w1t_practice_unknown`, `ms_w1t_practice_mainnet_refused` and `ms_w1t_exit_codes` pass; every other S33 row still fails"), against spec row SPEC:1302 (`ms_w1t_exit_codes`: "ST-PR-04 ... ST-PR-07 and ST-G-02 exit 2; quitting exit 1") and SPEC:729-733 (order: case name ST-PR-06, then the case's plan `network` ST-PR-04, then the folder checks ST-PR-07/ST-PR-05). S34 commits every case's `plan.txt` as an empty file.
- Failure: the row needs `practice one-seed --dir <missing>` to print ST-PR-07 and `--dir <folder with the hand-back>` to print ST-PR-05, and "quitting exit 1" is a practice session quit. With an empty `plan.txt` the loader never gets past the network check (an empty plan has no `network signet`), so ST-PR-05/ST-PR-07 never print and no session starts; the row fails after S34. The builder follows "Every GREEN commit makes exactly its RED set pass", sees a listed row fail, and must decide between STOP and editing the plan's list. (Only `ms_w1t_practice_unknown`, whose ST-PR-06 comes before any file read, and the unit row given its plan text by the test are certain.)
- Fix text (replace the PLAN:151 sentence): "After S34 `ms_w1t_practice_unknown` and `ms_w1t_practice_mainnet_refused` (its plan text is given by the test, not read from the empty file) pass; every other S33 row, `ms_w1t_exit_codes` included (it needs the library's plans to get past ST-PR-04), still fails, on the empty library (shown in the build report)."

### I-B [fold c5eddac4a, field forced by the r1 fix text; the STOP rule is pre-existing] S1's skeleton adds a field to `HandBack` and breaks three literals, two of them tests outside §T17, which section 5 calls a STOP
- Where: PLAN:66 ("a `practice: bool` field is added to `HandBack`"), with PLAN section 5 intro ("A test outside §T17's list that must change is a STOP") and gate :283-285 (the diff may touch only allowed paths; a test edit outside §T17 is a STOP).
- Code at head: `HandBack { ... }` struct literals (no `..`) at crates/mr-codec/src/sitting/handback.rs:299 (production), crates/mr-sitting/src/session.rs:1959 (production), crates/mr-codec/tests/sitting.rs:40 (`ms_rr_handback_reader`) and crates/mr-cli/tests/root_fixtures/mod.rs:831 (a shared fixture helper of the whole mr-cli test crate; named nowhere in the spec's §T17 or the plan). I added the field in a scratch clone: `cargo check --locked -p mr-cli -p mr-codec --tests` fails with E0063 `missing field practice in initializer of HandBack` (first at handback.rs:300).
- Failure: at the S1 RED commit the mr-codec and mr-cli test crates do not build until the helper literals gain `practice: false`; the plan's own rule says editing a test outside §T17 is a STOP, and the S1 text names no such edit. The builder must choose between a STOP and an unlisted edit, and the RED row would otherwise fail on a compile error, not behaviour.
- Fix text (append to the S1 skeleton sentence, PLAN:66): "Every `HandBack { .. }` literal gains `practice: false` in the same commit (`crates/mr-codec/src/sitting/handback.rs:299`, `crates/mr-sitting/src/session.rs:1959`, `crates/mr-codec/tests/sitting.rs:40` and `crates/mr-cli/tests/root_fixtures/mod.rs:831`); that mechanical edit is not a STOP." and add `crates/mr-cli/tests/root_fixtures/mod.rs` to section 5's S1 group as a one-line change (no gate change needed: the gate checks only §T17 names).

## Minor
- M-A [fold c5eddac4a] PLAN:151 last sentence "runs both RED commands of S33 after each of S34 and S35": S33 has one printed command (PLAN:198; "one per step and package"); no second exists. Fails closed (the builder runs the one). Fix: "runs S33's RED command".
- M-B [pre-existing, left by the fold] FOLLOWUPS.md:8881 `w1t-i4-line-skip-red` still says the row "passes on today's spec", contradicting PLAN's RED-MUT row (fails at S25). Fails closed; one reader of FOLLOWUPS only.

## Design concern (ungraded)
`ms_w1t_exit_codes` lists ST-PR-04 among binary-run refusals, but the library holds no mainnet case, so ST-PR-04 is reachable only by the unit row; the builder will have to split that row's legs (no spec text says how).

Gate blind spots honoured: no CI, mutation or toolkit-manual checks run. Sampled per r1 mandatory checks: filters I-6 and S33 regex listed; gate harness I-4.

r2: 0C / 2I / 2M / 0N (Claude Opus 5.5, claude-opus-5-5)
