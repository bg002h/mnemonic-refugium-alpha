r3: 1C/1I/0M/1N

# Whole-diff adversarial review r3: mr PR #110 (TRACE runs-nothing lint)

Independent reviewer, read-only. Branch `tools/trace-runs-lint`, head `af505507`, base `origin/master` 6b210222. Scope: the whole diff (`scripts/trace-runs-check.py`, its tests, its allowlist, `trace.yml`, `CLAUDE.md`, the FOLLOWUPS entries) and the builder report's claims. Every author is Opus xhigh; fold r3 is the architect's patch.

Probes, logs and tools are in `/scratch/cache/review-trace-runs-r3-scratch/`:
- `probes/<name>/`: a copy of head's `scripts/`, `design/TRACE_mr_v0_1.md`, `crates/*/tests` and `main.rs`. This base gives byte-identical `--list` output to the worktree.
- `logs/`, `tools/`.

The worktree is untouched apart from this report. Head reproduces the controller's numbers: rc 0; 502 rows, 105 run, 396 run nothing printed, 1 not found; 397 entries, 0 new, 0 stale, 0 unparsed; 49 unit tests OK.

**Answer to the one question: yes, still.**
- **C-1:** definition 1 still leaves out real printed-command rows. At least 17 rows on master print a command, have a pin-only test, and pass with no allowlist entry. That is the documented "word lists" limit, and real rows pass through it wrongly.
- **I-1:** a call of a `let` closure is also resolved to an imported function of the same name. The resulting second sink ignores the verb the closure types, so a retyped command passes. Only a constructed probe passes today; the shape occurs in 26 real tests.

**Second question: every CI claim holds** (check 5).

## r1's and r2's C/I, re-checked at head

| finding | status | evidence |
|---|---|---|
| r1 C1 | closed for its 13 rows; the class is still open (C-1) | all 13 rows still selected and PIN; probe d4 exits 1 |
| r1 C2 | closed | L5066, L5067, L5113, L5163, L7006 and L7052 are PIN; probes a2 and f2 exit 1 |
| r1 I1 | closed | L3362 is PIN; probe a3 exits 1 |
| r1 I2 | closed | probes d1' and d4 each make both rows UNPARSED, exit 1 |
| r2 C-1 | closed for its 14 rows; the class is still open (C-1) | all 14 rows selected and PIN |
| r2 I-1 | closed | probes a4b and a5b exit 1 (NEW L5299); a4 and a5 exit 0 with the entry kept (settled) |

## Mandatory checks

### 1. Mutation probes

**Ported.** r1's 16 probes and r2's 22 were ported onto fresh copies (`tools/port.sh`, `logs/ported-runs.txt`). Every result matches fold r4's table:
- a1-a3, b1-b2, c1-c2, d1'/d2/d3/d4, f1, f2, f2b, a4b, a5b and p_rt exit 1;
- e1 and e2 exit 2;
- e3 exits 0 (r1 M1, deferred);
- a4 and a5 exit 0 (settled).

**Fresh probes, aimed at fold r4's code and rows** (`logs/p3-runs.txt`):

| probe | mutation | exit | output |
|---|---|---|---|
| a1 | L5944's test (selected by fold r4) swaps both `run_t20` calls for `mr(&[vec!["create"…], card, vec![line]].concat())` | 1 | `NEW: TRACE L5944 fi_checklist_t20_zero_record_written_and_left: runs nothing printed` (through the untainted path) |
| a2 | a1, with the printed span cut by ``line.split('`').nth(1)``; the sink is tainted and retyped | 1 | the same line |
| b1 | TRACE L5944 names `…_left` + `s` | 1 | `NEW: TRACE L5944 …_lefts: test not found: …_lefts` |
| b2 | the Rust test renamed | 1 | `NEW: TRACE L5944 …: test not found: fi_checklist_t20_zero_record_written_and_left` |
| c1 | an entry for the running L5944 | 1 | `stale allowlist entry (…): ["fi_checklist_t20_zero_record_written_and_left", "runs nothing printed"]` |
| c2 | allowlisted L4062 (a fold r4 entry) made to run its printed `ms encode` line through `jf8_b_advice::follow` | 1 | `stale allowlist entry (…): ["jf4_nit_j1h_kits_print_an_ms_encode_line_for_the_ms1_plates", …]` |
| d1 | a new row: "the kit carries the ready `mk encode` line", test `m11_verify_wrong_network_hint` | 1 | `NEW: TRACE L11147 m11_verify_wrong_network_hint: runs nothing printed` |
| d2 | a new row: "check the card with `mr verify MR1_CARD --digest D`" | 1 | the same line |
| **dgap1** | a new row: "its holder runs `mr verify MR1_CARD --network <net> --keys THEIR_KIT_MK1_PLATES`" (L9903's phrasing) | **0** | `502 … 0 new`: not selected (C-1) |
| **dgap2** | a new row: "the refusal names `mr verify MR1_CARD --network testnet` with the card" (L4469's phrasing) | **0** | the same (C-1) |
| e1 | `Units(` renamed `Unit(` in `enum Command` | 2 | `…main.rs: mr's verbs are [… 'unit', …]; VERBS in this script is […]` |
| e2 | `#[command(hide = true)] Sweep { all: bool },` added | 2 | the same form, with 'sweep' |
| **sh1** | L11139: a typed `current` inside `let mr = \|rest\| { … m11_common::mr(&a) }`, called with the card cut from the printed line (`logs/p3_sh1.diff`) | **0** | `502 … 105 run … 0 new`: a false PASS (I-1) |
| sh_ctl | sh1 with the closure named `go` | 1 | `NEW: TRACE L11139 …: runs nothing printed` |
| sh_fix2 | sh1 under I-1's fix | 1 | the same NEW line |

The five shapes the brief names, (a) to (e), each exit non-zero with the miss named. The dgap and sh1 probes pass when they should fail.

### 2. Selection completeness

**Random sample.** 16 of the 3,624 live, unselected Quote rows, seed 27103: L4389, L10053, L329, L379, L4268, L938, L888, L4711, L7028, L3289, L3838, L824, L6968, L7025, L2612 and L5070.
- Fifteen pin no printed command. L4268's "filled line" is a seat-check value. L7028 and L7025 are `mr procedure` pages, run with a typed verb.
- **L6968 does.** It pins "then run this: `mr create --supersedes …`" (`fj3_at47_hn_text`). Its sibling `fj3_at47_hn_runs` runs that command, but the lint judges per row, so L6968 is a C-1 row.

**Targeted.**
- 913 unselected rows name a command, and the lint judges 891 of their tests PIN.
- Filtering for print-like words and placeholders gave two lists, of 131 and 41 rows (`logs/unsel-full.txt`, `logs/cand2.txt`). I read both: the C-1 rows are among them.

**Allowlist sample.** 10 entries, seed 31027. Nine run nothing printed: they pin text or run a typed command:
- `m9_guard_far_lock_tstar`, `jf6_m_ab_n1_…` (`c.args()`), `fj1_add_conflicts_usage`;
- `m11_address_migrating_no_rows_no_commands`, `jf5_q3r1_m6_…`, `fi_mr_root_words_…`;
- `fj1_proc_list`, `jf3_r2_remaining_remedies_…`, `fj1_hot_room_keeps_unconfirmed_child_then_runs` (typed `create` plus the advised `--replace @2`).

The tenth, `jf4_regtest_printed_scan_call_runs`, does run printed calls, through `sh`'s stdin. That is the documented fail-closed limit r1 named, so it is not a finding.

### 3. Run claims (12 of 105 opened)

**The 6 rows fold r4 newly selected and judged running:**
- L5435: the printed `your check:` line, split by `sh_words` and filled, run by `mr(&v)`.
- L5439: `follow_route` runs the bag step's printed `mk encode --xpub XPUB …`.
- L5447 and L5449: `follow_verify(&verify_words(&line), …)`.
- L5944: `run_t20` → `run_printed`, the checklist's printed line.
- L5465: reaches `kit_plate`, the printed `mk encode` line. The row's own advice, the plate with `--keys`, is followed on a typed `member`. That passes under the "any printed command" ruling, and the advice is followed in substance. Its own closure call is also misresolved (I-1), but `kit_plate` gives the same verdict.

**Six more, seed 3103:**
- L6628: `at28_command(&rsp)` from the printed response.
- L6602: `fill_printed(&words, …)`.
- L5019: `follow(&bare, &stub)`.
- L6963: `s_fill(&s_command(&o), …)`.
- L5098: `run_md(&md_line(&o))`.
- L6377: `fill(&span_args(&at53s[0], "mr verify "), …)`.

All twelve run text taken from the binary's output.

### 4. Known limits and RETTYPED, against the real tests

| limit | real row passing wrongly? |
|---|---|
| any printed command counts | L5465 passes on `kit_plate` (see check 3); in substance right. No other new instance |
| typed words appended or swapped | none new; r2's rows unchanged |
| a verb typed in a function that also runs | none new |
| a helper given test-written text with no backticked span | r2 M-2's L6370, L6314 and L7048, unchanged (deferred) |
| a verb typed by concatenation | none: no `"<verb> ".to_owned() +`, `String::from("<verb> ")`, `push_str("<verb>` or `"<verb> " +` in `crates/*/tests` |
| a method on a `?` result | none: the `?.f(` calls in tests are `as_str`, `digest`, `parse`, `split` and `to_bits`; the only RETTYPED methods are `args`/0 and `create_args`/2 |
| a row in none of definition 1's phrasings | **yes: 17+ rows (C-1)** |

**RETTYPED cannot fail a genuine run on master.** With RETTYPED empty (`probes/x_noret`), only L5299 flips (PIN → runs), and that row is a true retype.

**UNRESOLVED changes no verdict on master.** With it disabled (`probes/x_nounres`), the `--list` output is identical. It only adds "typed", so it cannot cause a false PASS.

**Fold r4's fixtures can fail.** Removing `PRINTED_LINE`'s `elif` fails the 12 phrasing subtests. Removing `UNRESOLVED` fails the 3 resolver subtests.

### 5. CI wiring: correct

- **The steps.** "Runs-checker tests" and "Printed-command rows run what they print" are single-command `run:` steps in job `trace-quotes` ("TRACE quote check"), with no `continue-on-error`. Exits 1 and 2, and `unittest`'s failure exit, all fail the job.
- **The path filters.** Both cover every file the check reads: TRACE, the script, the imported `trace-quote-check.py`, the allowlist, the test file, `crates/*/tests/**` and `crates/mr-cli/src/main.rs`.
- **Nothing else.** Only `crates/mr-cli/tests` and `crates/mr-codec/tests` exist.
- **Tables the lint skips** (third column not "Quote") hold no printed-command row. The 4-row Errata table at L4099 holds refusals only.

## Critical

### C-1 [fold r4; class from PR] Definition 1 still passes real printed-command rows with no entry

**Location.** `scripts/trace-runs-check.py`: `PRINTED_LINE` (L217-222), with `select()` (L256-272). The header names the limit (L132-133), so it is not misstated. But real rows on master pass through it.

**Failure scenario.** A row whose Rule quotes a command mr prints is never selected when its phrasing is "runs `mr …`", "run this: `mr …`", "names `mr …`", "see `mr procedure …`", "check its first `mr …`", or a printed placeholder in the span (`MR1_CARD`, `THEIR_…`). Its pin-only test then passes with no entry. Probes dgap1 and dgap2 exit 0.

**Real rows on master.** Each is unselected, its test is PIN by the lint's own definition 2, and it has no entry. I read the test of every row in the first group.

| row | test | printed command the test only pins |
|---|---|---|
| L4048 | `jf4_18_create_compromised_names_the_cheap_hot_wallet` | `mr export MR1_CARD … --next 0:A/24/0:86:0` (`jf4_items.rs:1754`) |
| L4303 | `jf6_s50_1_checklist_step_heir_line_signer_last` | "check its first `mr address --shape 0` on the screen" |
| L4320 | `jf6_s50_7_open_heir_kit_names_verify_then_export` | `mr verify MR1_CARD … --digest D`, then `mr export MR1_CARD …` |
| L4469 | `jf6_n_j4_n2_seat_lines_file_without_a_line_says_why` | `mr verify MR1_CARD --network testnet --seeds "THEIR_SEEDS" --keys "KEY_1" "KEY_2"` |
| L5255 | `jf8_d_r1_m1_…_both_followed` | `mr decode MR1_CARD`, "followed" with a typed `args("decode", …)` |
| L6968 | `fj3_at47_hn_text` | "then run this: `mr create --supersedes …`" (the random-sample hit) |
| L9744 | `pr43_bag_label_export_step` | the bag label's `mr verify MR1_CARD … --digest …` and `mr export …` |
| L9903 | `pr41_placeholder_passphrase_holder` (mr-codec) | `mr verify MR1_CARD --network signet --keys THEIR_KIT_MK1_PLATES "THEIR_DEVICE_RECORD" …` |
| L10736 | `pr31_create_checklist_heir_lines` | `mr verify --network testnet --seeds "THEIR_OWN_SEED" --seat-lines "THEIR_KIT_SEAT_LINES"` |

**Also selected and PIN under the fix below:**
- L3377: the refusal names `mr member` with `--for-spend`;
- L6629: `mr child --check --network testnet MR1_CARD`;
- L6936, L6937, L6942, L6953 and L6959: "see `mr procedure …`";
- L6964: "then run this: `mr create …`".

**Not caught even by the fix:** L1053, `m13a_create_print_closing_checklist`, which pins the checklist's `mr verify MR1_CARD …` lines; its Rule says only "verify --keys".

**Fix text** (measured on `probes/x_fix`). Extend `PRINTED_LINE`'s last alternative:

```python
    r"|`[^`]*?\S:\s+(?:mr|mk|md|ms) [a-z][^`]*`"
    r"|\bruns?\s+(?:this:?\s+)?`(?:mr|mk|md|ms)\s"
    r"|\b(?:names?|see|check\s+its\s+first)\s+`(?:mr|mk|md|ms)\s"
    r"|`(?:mr|mk|md|ms)\s[^`]*\b(?:MR1_CARD|THEIR_[A-Z0-9_]+)",
    re.I,
)
```

**Header.** Add these phrasings to the PRINTED_LINE list (L37-43): "runs `mr …`" or "run this: `mr …`"; "names", "see" or "check its first" then `` `mr …` ``; a backticked command holding MR1_CARD or a THEIR_ placeholder.

**Fixtures.** Add one pin-only `PrintedLineTests` row per new alternative, each of which must FAIL.

**Measured.**
- Rows: 502 → 521 (+19). L6636 runs; 18 are PIN: the 17 above and L6386, which is noise (`mr --help` / "name `mr procedure`").
- Allowlist: 397 → 415 by `--write-allowlist`.
- 0 stale, 0 unparsed; 49 unit tests OK. `row_limit_unphrased_printed_line` stays unselected.

**Real row passing wrongly today: yes.** The nine rows in the table above.

## Important

### I-1 [fold r1] A closure call is also resolved to an imported function of its name, which defeats the retype

**Location.** `Crate._calls` (L686-700) resolves every unqualified `name(` against the crate's free functions. It never checks whether `name` is a `let` closure of the same function.
- `_sinks` (L948-966) adds the closure's call with its body, and `_retype` sees the closure's typed verb.
- `_calls` also yields a `Site` for the shadowed module function, e.g. `m11_common::mr` or `jf8_pr64::run`. When that function is EXEC, `_sinks` adds a second sink with no closure body, and `_retype` finds no typed verb in it.

The header (L80-86) says the verb typed "in the closure it calls" retypes the call.

**Failure scenario.** Take a typed verb inside `let mr = |rest| { … vec!["current".to_owned()] … m11_common::mr(&a) }`, called with a value cut from the printed line. The lint judges it a genuine run. Probe sh1 exits 0 with no entry. The same code with the closure named `go` exits 1. The same shape also lets a closure that runs nothing, but is named after an imported EXEC function, count as a run.

**Prevalence.**
- 85 closure calls in 27 functions (26 tests) on master are misresolved this way, 28 of them to EXEC functions: `run` 19, `member` 5, …
- The live case is L5465's `let run = |extra| { args("member", …) … mr(&a) }`, misresolved to `jf8_pr64::run`. `kit_plate` gives that row the same verdict.

**Fix text** (measured: `logs/fix2-trace-runs-check.py`, `probes/x_shadow2`, `probes/p3_sh_fix2`). In `_calls`, replace the opening of the free-call loop with:

```python
        res = []
        # A `let` closure shadows a function of its name from its `let` on.
        local: dict[str, int] = {}
        for c in re.finditer(r"\blet\s+(?:mut\s+)?([a-z_]\w*)\s*(?::[^=]*)?=\s*(?:move\s*)?\|", f.body):
            local.setdefault(c.group(1), c.start())
        for m in FREE_CALL.finditer(f.body):
            qual, name = m.group(1), m.group(2)
            if name in KEYWORDS or name not in self.free:
                continue
            if not qual and m.start() > local.get(name, len(f.body)):
                continue  # the closure's call: `_sinks` takes it (review r3)
```

**Measured.**
- Head's `--list` is unchanged: 502/105/396/1, 0 new, 0 stale.
- 49 unit tests OK.
- sh1 exits 1: `NEW: TRACE L11139 m11_address_migrating_current_canonical_strings: runs nothing printed`.

**Also:**
- Add a fixture: a typed verb in a closure named like an imported EXEC helper, called with a printed value. It must FAIL.
- Add to the header after "in the closure it calls": "(a closure's call is never taken for a function of its name)".

**Real row passing wrongly today: no.** Only the constructed probe does.

## Nit

**N-1 [fold r4]** The two limits fold r4 named, a method on a `?` result and a row in none of definition 1's phrasings, have no FOLLOWUP line. The fold report left them for the coordinator. Add both to `trace-runs-lint-known-limit-shapes`. If C-1's fix lands, the second one is narrowed rather than closed.

## Re-graded M/N (only where a fold touched their text)

- **r2 M-1 (RETTYPED can fail a genuine run): stays Minor.** Fold r4's `UNRESOLVED` in `_typed_at` widens the class.
  - **How.** The `Type::f(` form matches any of the 87 RETTYPED functions by name and arity, including generic names such as `card`, `child`, `index`, `header` and `refusal`.
  - **Measured.** No verdict on master changes (`x_nounres`), and it fails closed.
  - **Unusual conditions:** (1) a genuine run's argv holds an unresolved `Type::f(…)` or `).f(…)` call; (2) its name and arity equal a RETTYPED function's.
- **r1 M2 (an unnamed fail-closed blind spot): stays Minor.** Fold r4 rewrote the Known-limits paragraph, which still does not name "a pattern whose backtick or command word is not its first character, or a line found by a prefix that is not a command".
- **r1 M1, r1 N1, r2 M-2, r2 N-1:** their text is untouched, so they are not re-graded. N-1's numbers are now 502/105/397.

Design concern (ungraded): this is the third round in which word-list selection misses real rows, and L1053 escapes even C-1's fix. A marker column in TRACE for printed-command rows would make definition 1 exact.
