r2: 1C/1I/2M/1N

# Whole-diff adversarial review r2: mr PR #110 (TRACE runs-nothing lint)

Independent reviewer, read-only. Branch `tools/trace-runs-lint`, head `b4a3db42`, base `origin/master` 6b210222. Scope: the whole diff (`scripts/trace-runs-check.py`, its tests, its allowlist, `trace.yml`, `CLAUDE.md`, the FOLLOWUPS entries) and the builder report's claims. All three folds and the PR were authored by Opus at xhigh (fold r3 is the architect's patch).

Probe trees, patches and logs are in `/scratch/cache/review-trace-runs-r2-scratch/` (`probes/<name>/`, `patches/`, `logs/`). Analysis scripts are in `/scratch/cache/review-trace-runs-r2-tools/`. The worktree is untouched (`git status` is clean apart from this report). Each count below was measured once.

**Answer to the one question: yes, still.**
- **C-1:** definition 1 still misses printed-command rows written in other house phrasings. 14 verified rows on master pin a printed command and pass with no allowlist entry.
- **I-1:** RETTYPED does not see a typed base returned through a call the resolver drops (`Cr::new(…)….args()`, `c13::Cr::args(&c)`). No row on master passes this way today. A no-op refactor of L5299 does pass, though, and the lint then tells you to delete its entry.

**The second question.** Every CI claim holds (check 5).

**r1's findings.** Every row r1 named is fixed, and every r1 probe now fails as it should (below). C1 is closed only for its listed rows; the gap itself is still open (C-1).

## r1's C/I, re-checked at head

| r1 | status | evidence |
|---|---|---|
| C1 | closed for its rows; class open | All 13 listed rows are now selected and judged PIN: L1472, L3368, L3599, L3687, L3884, L5013, L5214, L5762, L9752, L10738, L11137, L4137, L4138. Probe d4 exits 1. The same class still lets other rows through: C-1 |
| C2 | closed (named-receiver form) | L5066, L5067, L5113, L5163, L7006 and L7052 are PIN. Probes a2 and f2 exit 1. Another form of the same shape gets through: I-1 |
| I1 | closed | L3362 is PIN; probe a3 exits 1 |
| I2 | closed | Probes d1' and d4 each make both rows UNPARSED, exit 1 |

Fold r3's only change in verdicts, measured as fold r2's `--list` against head's: L5299 goes from runs to PIN. Nothing else moves (head: 423 rows, 99 run, 323 PIN, 1 not found; 324 entries).

## Mandatory checks

### 1. Mutation probes (fresh copies of head; r1's patches ported)

| probe | mutation | exit | output |
|---|---|---|---|
| a1 | L11139's test runs a retyped `mr(&["current", &one, …])` | 1 | `NEW: TRACE L11139 m11_address_migrating_current_canonical_strings: runs nothing printed` |
| a2 | a1, the card text cut from the printed line | 1 | the same line |
| a3 | a1, the command written by the test in `format!("`mr current …`")`, then split | 1 | the same line |
| b1 | TRACE names `…_canonical_stringz` | 1 | `NEW: TRACE L11139 …_stringz: test not found: …_stringz` |
| b2 | the Rust test renamed | 1 | `NEW: TRACE L11139 …: test not found: m11_address_migrating_current_canonical_strings` |
| c1 | an entry for the running `m11_address_migrating_current_chunked` | 1 | `stale allowlist entry (…): ["m11_address_migrating_current_chunked", "runs nothing printed"]` |
| c2 | the allowlisted `…_no_rows_no_commands` made to run its printed line | 1 | `stale allowlist entry (…): ["m11_address_migrating_no_rows_no_commands", …]` |
| d3 | a new row quoting ``run `mr verify MR1_CARD …` ``, naming the pin test `m11_verify_wrong_network_hint` | 1 | `NEW: TRACE L11147 m11_verify_wrong_network_hint: runs nothing printed` |
| d1', d2 | a new row naming the allowlisted `…_no_rows_no_commands` | 1 | `UNPARSED: TRACE L11138 …` and `UNPARSED: TRACE L11147 …: its Test cell is another printed-command row's too`, plus the stale entry |
| d4 | a new house-phrased row naming `m12_export_seating_labels` | 1 | `UNPARSED` for L1472 and L11147 |
| e1 | `Sweep` added to `enum Command` | 2 | `…main.rs: mr's verbs are [… 'sweep' …]; VERBS in this script is […]` |
| e2 | `Repair` removed | 2 | the same form, without 'repair' |
| e3 | `#[command(name = "check")]` on `Verify` | 0 | r1's M1 (deferred, not re-graded: `check_verbs` is untouched) |
| f1, f2 | an unrelated `crate::fj1_common::words` use, and d3 | 1 | `NEW: TRACE L11147 m11_verify_wrong_network_hint: runs nothing printed` |
| f2b | f2, with L1281's entry dropped | 1 | also `NEW: TRACE L1281 m11_verify_vec_heir_kit_passes` |
| **a4** | L5299: `let mut remint = c13::Cr::new(OH2_TYPED).with(…).roles(…).args();` (was `c.args()`) | 1 | `stale allowlist entry (…): ["jf8_rp_b3_the_sheets_records_with_the_xpub_filled_in_remint_the_card", …]`; 100 run |
| **a4b** | a4, with that line dropped as the message says | **0** | `… 100 run … 0 new … 0 stale`: a false PASS (I-1) |
| **a5 / a5b** | L5299: `let mut remint = c13::Cr::args(&c);` (UFCS), without / with the entry | 1 / **0** | the same as a4 / a4b (I-1) |
| p_rt | L6317's genuine run with `("STUB", stubs_of(&a))` added to its fills | 1 | `NEW: TRACE L6317 fj1_create_checklist_verify_runs: runs nothing printed`, a false FAIL (M-1) |

### 2. Selection completeness

**Random sample.** I drew 16 of the 3,703 live, unselected Quote rows with seed 2710: L4224, L1430, L10640, L4393, L4028, L6335, L1805, L6061, L1535, L8862, L6604, L3914, L5117, L5162, L2149 and L5500. Fifteen pin no printed command. **L5162 does.** Its Quote is "the holder of that seed must run", and its Rule ends "followed so at each kit, both pass". Its test retypes: `follow_typed_line`, then `vec!["verify".into()]` at `jf8_c_r1.rs:318`. Its three siblings carry the same Quote, L5159-L5161, and are selected only by "followed literally"; all three are allowlisted.

**Targeted search.** 225 unselected rows name a command in their Rule or Quote. Reading them turned up 13 more rows like L5162 (C-1).

**Allowlist sample.** 10 entries drawn with seed 2713. Each one really runs nothing printed:
- **No run at all:** `jf9_unengraved_verify_lines_name_card`, `pr49_stub_remedy_counts_plates`, `jf4_call_batches_byte_cap`.
- **A typed `for_spend`:** `jf15_member_forspend_migrate_every_run`.
- **A typed base:**
  - `fj3_out_at42_root_rerun` (`los_args` with the printed `--destroyed root` appended, a fail-closed limit);
  - `jf8_d_r2_m2_…` (`args("verify", …)` in `follow_parentage_way`);
  - `jf10_wrong_network_plate_names_network` (`args`);
  - `fj1_add_sibling_exemption`;
  - `fj2_at24_help_text` (`s(&["create", flag])`);
  - `jf9_verify_card_after_seeds_then_keys` (`card_first_and_last("verify", …)`).

### 3. Run claims

At head 99 rows run, not 116: the brief's 116 is r1's count, before folds r1 and r3. A scripted dump covered all 99 (`logs/sinks.txt`): the FLOW sink of each, and the `let` lines that feed it. I read about 30 of them in the source.

**Genuine: the executed text comes from mr's output.** Twelve examples:
- L11139: `printed_command(&row_line(&o, 2), "30")`;
- L2478: `words(&step(&o, 1))`;
- L4135: `l.split("see what it holds with `")`;
- L5253: `parentage_step(&created)`;
- L6598: `fill_printed(&printed_create(&o, …))`;
- L6646 and L6647: `backticked_command(&procedure_page(…), …)`;
- L6965: `s_command(&o)`;
- L7018: `g_words_of(&g_line(&o, …), "mr procedure", 0)`;
- L7031: `backticked_command(when, "mr procedure ")`;
- L6617: `span_args(&t8, "mr child --check")`;
- L6651: `heir_check_command(&line, …)`.

**L7045 reads the command from the spec file** (`spec_file_text()`, then `backticked(line, "mr lost-or-stolen ")`). That is acceptable here: the row quotes a §7a recipe line that mr never prints (`MR1_CARD hot` is not in `crates/mr-cli/src`).

**L6370, L6314 and L7048 run a copy the test wrote** (M-2):
- L6370 and L6314: `mk_cmd_of(&want[0])`, where `want` holds lines that `chain_key_filled` builds from a `format!` closure;
- L7048: `h_run(&on_sa, …)`, where `on_sa` is a `format!` of the `cmd` closure.

Each first asserts that its copy equals the printed line byte for byte (`assert_eq!(&ls[…], &want[..])`, `h_at`).

### 4. Known limits and RETTYPED, against the real tests

| limit | real row passing wrongly? |
|---|---|
| any printed command counts | None found. A scripted verb comparison, Quote against FLOW patterns, flagged 11 rows. Each is helper noise or the row's own command, e.g. L7034, whose run note means the procedure page's `mr lost-or-stolen` line, which the test runs |
| typed words appended or put in place | L6602, L6605 and L6608 append `--hot-cold-seed`, and L6963 passes it in its fill. Each row's refusal says "pass `--hot-cold-seed` to accept", so the advised words are added. L5019 swaps in `--privacy-preserving`, which is the row's own case |
| a verb typed in a function that also runs | Mutation m2 (the EXEC exclusion dropped) flips 19 rows, as the architect said. The flipped rows I read (L6598, L6602, L6605, L6608, L6617, L6634, L6635, L6651, L6653, L6654, L6971, L6985, L7018, L7024) take printed output of a typed run, so all are genuine |
| helper given test-written text with no backticked span | L6370, L6314 and L7048 ("text built from parts"). Harmless, since byte equality is asserted first (M-2). An experiment that marks every binding holding a backticked literal as test-written flips exactly these 3, plus 2 artefacts (L7018 rebinds `line`; L7045's search literal) |
| verb typed by concatenation | None: no `"<verb> ".to_owned() +`, `String::from("<verb> ")` or `push_str("<verb>` in `crates/*/tests` |
| RETTYPED can fail a genuine run? | Yes, in principle (M-1): probe p_rt. On master, no: it flips only L5299 |

### 5. CI wiring: correct

- **The steps.** "Runs-checker tests" and "Printed-command rows run what they print" belong to job `trace-quotes` (name "TRACE quote check"). Each is a single-command `run:`. The check exits 1 or 2 on a miss, and `unittest.main()` exits 1 on a failure, so either fails the job.
- **The path filters.** Both the push and pull_request filters cover every file the check reads: TRACE, the script, the `trace-quote-check.py` it imports, the allowlist, the test file, `crates/*/tests/**` (the glob `crates/*/tests/**/*.rs`) and `crates/mr-cli/src/main.rs`.
- **Nothing else.** No crate other than `mr-cli` and `mr-codec` has tests.

## Critical

### C-1 [fold r1] Definition 1 still misses printed-command rows in other house phrasings

**Location.** `scripts/trace-runs-check.py`: `HINT`, `RUN_NOTE` and `select()` (L187-246). The header's claim at L10-11, "Definition 1 over-selects rather than miss", is false.

**Failure scenario.** A row names a printed command, but with none of HINT's words. It may say "line", "offer", "ready", "reruns", "run `…`", "check … with `mr …`", a command inside a printed line ("`spend from …: mr member …`"), or "followed so". Such a row is never selected, so its pin-only test passes with no entry.

**Verified on master.** Each row below is live and unselected. Its Rule describes a command that mr prints, its test is pin-only by the lint's own definition 2, and it has no entry:

| row | test | what the Rule says |
|---|---|---|
| L766 | `m13a_create_print_…` | "one `mr verify <mr1> --seeds … --keys …` line per seed" |
| L3616 | `jf2_s2_member_md1_prints_runnable_md_command` | prints one `md descriptor …` line; the test only compares it with `want` (`jf2_items.rs:2638`) |
| L3699, L3702 | `jf2_r1m3_…`, `jf2_r2m1_…` | "the printed `mr member` reruns carry …" (`re-?run` has no `s`) |
| L3856 | `jf3_mj_record_not_a_key_remedy_mints_plate` | "gets the ready `mk encode` line" |
| L3993 | `jf4_1_spend_line_on_stdout` | "`spend from [card D8]: mr member CANONICAL_CARD …`" |
| L4052 | `jf4_22_…` | "take its epoch from `mr current … --lead L --slot S`" |
| L4062 | `jf4_nit_j1h_…` | "to mint it, run `ms encode --phrase -`" |
| L4327 | `jf6_s50_13b_…` | the kit carries the seat's `mk encode` line |
| L4353 | `jf6_s50r1_r3_…` | one line each, with its own `mk encode` line |
| L4386 | `jf7_r7_16_…` | carries "the `mr verify … "THEIR_DEVICE_RECORD"` check line" |
| L4914 | `jf8_a_r2_remint_note_names_the_digest_check` | "check the re-minted card with `mr verify MR1_CARD --network testnet --digest D`" |
| L5162 | `jf8_c_r1_i1_one_line_for_two_kits_…` | "followed so" (see check 2) |
| L5216 | `jf8_d_r8_8_record_offer_…` | "the offered `mk encode` line ends `--privacy-preserving`" |

**Fix text** (measured; `probes/x_selE`). Add after `FLAG`:

```python
# House phrasings for a printed command line (review r2).
PRINTED_LINE = re.compile(
    r"\bre-?runs\b|\boffer(?:s|ed)?\b|\bready\b|\brunnable\b|`\s+(?:[\w-]+\s+){0,2}lines?\b"
    r"|\brun\s+`|\b(?:with|from)\s+`(?:mr|mk|md|ms)\s"
    r"|`[^`]*?\S:\s+(?:mr|mk|md|ms) [a-z][^`]*`",
    re.I,
)
```

In `select()`, directly after the hint `if`:

```python
    elif (named or COMMAND.search(tqc.norm(quote_raw))) and PRINTED_LINE.search(rule_raw + " " + quote_raw):
        why.append("hint")
```

`RUN_NOTE` gains `|followed (?:so|with|at)\b`.

**Measured.**
- Rows: 423 → 502, all 14 above selected.
- The 79 new rows: 6 run and 73 are new misses, so the allowlist goes 324 → 397.
- 0 stale, 0 unparsed; the 45 unit tests pass.
- The new rows over-select somewhat. In a sample of 12, about half are command offers and half are negatives or noise ("names no `mr current` line"). The owner may narrow the list, provided all 14 rows stay selected.

**Also:**
- Add one fixture row per new phrasing, each with a pin test that must FAIL.
- Correct the header's "over-selects rather than miss", or name selection by word list as a limit that can pass a row wrongly.

## Important

### I-1 [fold r3] RETTYPED misses a typed base returned through a call the resolver drops

**Location.** `Crate._typed_at` (L953-967). Its RETTYPED check consults only resolved `self.sites[f]`, and `_calls` drops two kinds of call:
- a method on a call's result (L675, "its type is unknown");
- `Type::f(…)`, which it filters by module (L664-667), not by type.

The header (L77-82) names `Cr::args` as covered.

**Failure scenario.** A test follows partial advice the honest way: the holder's own typed command, built in the house idiom, plus the printed words. `Cr::new(OH2_TYPED).with(…).roles(…).args()` or `c13::Cr::args(&c)` returns `create`'s typed argv (`m13a_common/mod.rs:204`). The lint then judges the run genuine.

- On L5299, a no-op refactor of `c.args()` makes the lint report the entry stale (probes a4 and a5). Dropping the entry, as the message says, gives exit 0 (a4b, a5b).
- A new row in this form passes with no entry at all.
- The idiom is common: `crates/mr-cli/tests` has 89 zero-argument `).args()` calls on a call's result (e.g. `oh().with(&[x]).args()`).
- No row on master passes this way today.

**Fix text** (measured; `fix/trace-runs-check.py`, `probes/fixhead`, `fixa4b`, `fixa5b`). Add after `MESSAGE`:

```python
# Calls `_calls` does not resolve: `Type::f(`, and a method on a call's
# result or an index (`).f(`, `].f(`).
UNRESOLVED = re.compile(r"\b[A-Z]\w*\s*::\s*([a-z_]\w*)\s*\(|[)\]]\s*\.\s*([a-z_]\w*)\s*\(")
```

In `_typed_at`, before the final `return False`:

```python
        # A call the resolver leaves out (`Type::f(…)`, or a method on a
        # call's result, `oh().with(…).args()`) types the verb when a
        # RETTYPED function has its name and its number of arguments.
        b = f.body
        for m in UNRESOLVED.finditer(b, lo, hi):
            if any(a < m.start() < z for a, z in skip):
                continue
            p = m.end() - 1
            n = len(split_top(b[p + 1 : close_of(b, p)]))
            if m.group(1):  # `Type::f(`: every parameter, `self` included
                if any(g.name == m.group(1) and len(g.params) == n for g in self.rettyped):
                    return True
            elif any(g.method and g.name == m.group(2) and len(g.params - {"self"}) == n for g in self.rettyped):
                return True
```

The argument-count match keeps std's `Command::args([…])` (one argument) from matching `Cr::args()` (none).

**Measured.**
- Head is unchanged: 423/99/323, 324 entries, 0 new, 0 stale.
- a4b and a5b exit 1 with `NEW: TRACE L5299 …: runs nothing printed`.
- The 45 unit tests pass.

**Also:**
- Add two fixtures to `PartialAdviceTests`'s RETTYPED test, both of which must FAIL: `Base::new().args()` plus a printed flag, and `Base::args(&b)` plus a printed flag.
- In the header, add after the RETTYPED sentence: "a call the resolver leaves out (`Type::f(…)`, a method on a call's result) counts when a RETTYPED function has its name and number of arguments".

## Minor

**M-1 [fold r3] RETTYPED can fail a genuine run.**
- **Cause.** A helper that runs mr through the `Cmd` builder (`Cmd::new("decode")….go()`, whose `.go()` is unresolved) is not EXEC. So `stubs_of` (`fj1_common/mod.rs:1477`) is RETTYPED, and its printed stubs count as a typed verb.
- **Probe p_rt.** Adding `("STUB", stubs_of(&a))` to L6317's fills fails that genuine run.
- **Likelihood test.** It fails closed: no row on master changes, and no printed command fails. The unusual conditions:
  1. a printed command's fill takes a value from a `Cmd…go()` runner;
  2. outside a SOURCE call's arguments, which are skipped.
- **Fix.** Exclude from RETTYPED any function holding an unresolved `.go(`/`.run(` chain, or treat that chain as EXEC.

**M-2 [fold r1] Test-written copies built through a closure or array pass, while their siblings are allowlisted.**
- **The rows.** L6370, L6314 and L7048 run their own `format!`-built line, which passes through the named limit "text built from parts". Fold r1 allowlisted 8 rows of the same shape: L6614, L6655, L7001-L7005 and L7047; L7047 is L7048's sibling.
- **Likelihood test.** No result is wrong in substance: each of the three asserts byte equality with the printed line before running it. The conditions:
  1. a closure- or array-built copy;
  2. an equality assertion, which makes the pass right in substance.
- **For the owner.** Choose one rule for both groups.

## Nit

**N-1 [PR]** The PR description gives the r1 numbers: "116 of them run", "163 … in `scripts/trace-runs-allowlist.txt`". At head the numbers are 423 rows, 99 run and 324 entries. Update the description before the PR leaves draft.

## Re-graded r1 M/N (only where a fold touched their text)

- **M2: stays Minor.** Fold r3 rewrote the Known-limits paragraph but still does not name the third blind spot ("a pattern whose backtick or command word is not its first character, or a line found by a prefix that is not a command"). `r5_1_export_spend_line_keeps_seed_beside_plate` is still allowlisted while it runs; that fails closed.
- **M1 and N1:** their text is untouched, so they are not re-graded.

Design concern (ungraded): selection by word list is open-ended (this is its second round of misses). A marker column in TRACE for printed-command rows would make definition 1 exact, and "only shrinks" is still not enforced by the tool.
