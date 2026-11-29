# W1p0 survivor hardening, batch 1 (Claude Sonnet 5.5, claude-sonnet-5-5)

Tree: mr `1ffccb993` (build/w1-phase0). Tests only, no production code. Mutants were applied by
`/scratch/cache/w1p0-harden1-logs/mut.sh` (one-line scratch edit, `cargo nextest run --locked -p mr-codec`, `git checkout` of the file).
The gate (cargo-mutants) tests the mutated package only, so the existing `mr-cli` tests (which pin these texts through the
binary) never ran against these mutants: every kill below is an `mr-codec` test.
Placement: a leg (a non-`#[test]` helper fn) inside an existing TRACE-named fn of `crates/mr-codec/tests/sitting.rs`
(lesson 48); no new `#[test]` fn.

## handback.rs (7): all killed by `value_rule_legs`, called at the end of `ms_rr_handback_strict`

Spec sentences pinned: ST-FILE-09 value rules RULE_CHILD "an index (0 to 2147483647, no leading zero)", "a letter B to P",
RULE_HOT_KEY "an 8-digit lowercase hex fingerprint", RULE_PERSON "a name of 1 to 64 bytes with no space, comma, colon, # or =".
Clean tree: `2 tests run: 2 passed`. Each mutant (current line numbers; 29183b0f4 lines in brackets), result line of
`ms_rr_handback_strict`:

| mutant | result with the mutant |
|---|---|
| INDEX_MAX `- 1` -> `+ 1` (160:34) | FAIL, `1 failed` (index 2147483648 parsed) |
| INDEX_MAX `- 1` -> `/ 1` (160:34) | FAIL, `1 failed` |
| `letter`: `&&` -> `\|\|` (210:26) | FAIL, `1 failed` (`A`, `Q`, `BB` accepted) |
| `bracket_record`: `\|\|` -> `&&` (222:32) | FAIL, `1 failed` (hot-key fp `FEF1645D` accepted) |
| `person_ok` first `&&` -> `\|\|` (235:19) | FAIL, `1 failed` (empty person) |
| `person_ok` second `&&` -> `\|\|` (235:36) | FAIL, `1 failed` (65 bytes, forbidden chars) |
| `person_ok` -> `true` (235:5) | FAIL, `1 failed` |

## error.rs (42) and chain_text.rs (6): all killed by `rr_text_legs`, called at the end of `ms_rr_handback_reader`

Each ST-RR-01 .. ST-RR-19, ST-C-03, ST-C-04 text is pinned at one example (`error::rr_*`, `child_pass_prompt`,
`child_pass_still_no_match`); AT28 (both forms), AT29 and `successor_rehearsal_line` likewise. Spec rows pinned:
`design/SPEC_mr_sitting.md` §15 ST-RR-01 .. ST-RR-13, ST-RR-15 .. ST-RR-19, ST-C-03, ST-C-04 (the table at
L1186-1221); `design/SPEC_refugium_mr1.md` §5e AT28, AT29 and the successor's rehearsal line. ST-RR-08, -15, -16, -17,
-18 are the shipped K42/K63/K66/K68/K67 text (`t20_line`, `root_rehearsal_line`, `j11_line`, `remint_mismatch_line`,
`remint_child_source`, which no survivor names) with the spec's literal spans replaced, the spans written out in the test.
`span` (error.rs 1032) is killed through every one of them; `rr_t20_line`'s `+` mutants (1102:18, 1102:75) through the
exact text of ST-RR-08. Clean run of the row: `1 test run: 1 passed`.

| file:line:col (29183b0f4) | mutant | result with the mutant |
|---|---|---|
| chain_text.rs:1628:5 | replace at29 -> String with String::new() | KILLED: [   0.016s] 1 test run: 0 passed, 1 failed, 1284 skipped |
| chain_text.rs:2113:5 | replace at28 -> String with String::new() | KILLED: [   0.011s] 1 test run: 0 passed, 1 failed, 1284 skipped |
| chain_text.rs:1628:5 | replace at29 -> String with "xyzzy".into() | KILLED: [   0.012s] 1 test run: 0 passed, 1 failed, 1284 skipped |
| chain_text.rs:2113:5 | replace at28 -> String with "xyzzy".into() | KILLED: [   0.011s] 1 test run: 0 passed, 1 failed, 1284 skipped |
| chain_text.rs:2125:5 | replace successor_rehearsal_line -> String with String::new() | KILLED: [   0.011s] 1 test run: 0 passed, 1 failed, 1284 skipped |
| chain_text.rs:2125:5 | replace successor_rehearsal_line -> String with "xyzzy".into() | KILLED: [   0.013s] 1 test run: 0 passed, 1 failed, 1284 skipped |
| error.rs:361:5 | replace child_pass_prompt -> String with "xyzzy".into() | KILLED: [   0.013s] 1 test run: 0 passed, 1 failed, 1284 skipped |
| error.rs:368:5 | replace child_pass_still_no_match -> String with String::new() | KILLED: [   0.011s] 1 test run: 0 passed, 1 failed, 1284 skipped |
| error.rs:361:5 | replace child_pass_prompt -> String with String::new() | KILLED: [   0.009s] 1 test run: 0 passed, 1 failed, 1284 skipped |
| error.rs:368:5 | replace child_pass_still_no_match -> String with "xyzzy".into() | KILLED: [   0.011s] 1 test run: 0 passed, 1 failed, 1284 skipped |
| error.rs:1032:5 | replace span -> String with String::new() | KILLED: [   0.010s] 1 test run: 0 passed, 1 failed, 1284 skipped |
| error.rs:1049:5 | replace rr_does_not_parse -> String with String::new() | KILLED: [   0.008s] 1 test run: 0 passed, 1 failed, 1284 skipped |
| error.rs:1044:5 | replace rr_cannot_read -> String with String::new() | KILLED: [   0.016s] 1 test run: 0 passed, 1 failed, 1284 skipped |
| error.rs:1044:5 | replace rr_cannot_read -> String with "xyzzy".into() | KILLED: [   0.012s] 1 test run: 0 passed, 1 failed, 1284 skipped |
| error.rs:1032:5 | replace span -> String with "xyzzy".into() | KILLED: [   0.014s] 1 test run: 0 passed, 1 failed, 1284 skipped |
| error.rs:1054:5 | replace rr_wrong_network -> String with "xyzzy".into() | KILLED: [   0.024s] 1 test run: 0 passed, 1 failed, 1284 skipped |
| error.rs:1049:5 | replace rr_does_not_parse -> String with "xyzzy".into() | KILLED: [   0.011s] 1 test run: 0 passed, 1 failed, 1284 skipped |
| error.rs:1054:5 | replace rr_wrong_network -> String with String::new() | KILLED: [   0.012s] 1 test run: 0 passed, 1 failed, 1284 skipped |
| error.rs:1061:5 | replace rr_no_root -> String with String::new() | KILLED: [   0.009s] 1 test run: 0 passed, 1 failed, 1284 skipped |
| error.rs:1068:5 | replace rr_not_together -> String with String::new() | KILLED: [   0.025s] 1 test run: 0 passed, 1 failed, 1284 skipped |
| error.rs:1073:5 | replace rr_record_check -> String with "xyzzy".into() | KILLED: [   0.008s] 1 test run: 0 passed, 1 failed, 1284 skipped |
| error.rs:1068:5 | replace rr_not_together -> String with "xyzzy".into() | KILLED: [   0.010s] 1 test run: 0 passed, 1 failed, 1284 skipped |
| error.rs:1073:5 | replace rr_record_check -> String with String::new() | KILLED: [   0.009s] 1 test run: 0 passed, 1 failed, 1284 skipped |
| error.rs:1061:5 | replace rr_no_root -> String with "xyzzy".into() | KILLED: [   0.012s] 1 test run: 0 passed, 1 failed, 1284 skipped |
| error.rs:1080:5 | replace rr_not_verified -> String with String::new() | KILLED: [   0.008s] 1 test run: 0 passed, 1 failed, 1284 skipped |
| error.rs:1080:5 | replace rr_not_verified -> String with "xyzzy".into() | KILLED: [   0.012s] 1 test run: 0 passed, 1 failed, 1284 skipped |
| error.rs:1102:75 | replace + with * in rr_t20_line | KILLED: [   0.019s] 1 test run: 0 passed, 1 failed, 1284 skipped |
| error.rs:1088:5 | replace rr_t20_line -> String with String::new() | KILLED: [   0.016s] 1 test run: 0 passed, 1 failed, 1284 skipped |
| error.rs:1088:5 | replace rr_t20_line -> String with "xyzzy".into() | KILLED: [   0.013s] 1 test run: 0 passed, 1 failed, 1284 skipped |
| error.rs:1102:75 | replace + with - in rr_t20_line | KILLED: [   0.019s] 1 test run: 0 passed, 1 failed, 1284 skipped |
| error.rs:1102:18 | replace + with - in rr_t20_line | KILLED: [   0.018s] 1 test run: 0 passed, 1 failed, 1284 skipped |
| error.rs:1102:18 | replace + with * in rr_t20_line | KILLED: [   0.010s] 1 test run: 0 passed, 1 failed, 1284 skipped |
| error.rs:1112:5 | replace rr_kit_letter_line -> String with "xyzzy".into() | KILLED: [   0.020s] 1 test run: 0 passed, 1 failed, 1284 skipped |
| error.rs:1112:5 | replace rr_kit_letter_line -> String with String::new() | KILLED: [   0.010s] 1 test run: 0 passed, 1 failed, 1284 skipped |
| error.rs:1120:5 | replace rr_has_no_key_tail -> String with String::new() | KILLED: [   0.016s] 1 test run: 0 passed, 1 failed, 1284 skipped |
| error.rs:1133:5 | replace rr_destroy_line -> String with String::new() | KILLED: [   0.022s] 1 test run: 0 passed, 1 failed, 1284 skipped |
| error.rs:1120:5 | replace rr_has_no_key_tail -> String with "xyzzy".into() | KILLED: [   0.007s] 1 test run: 0 passed, 1 failed, 1284 skipped |
| error.rs:1133:5 | replace rr_destroy_line -> String with "xyzzy".into() | KILLED: [   0.008s] 1 test run: 0 passed, 1 failed, 1284 skipped |
| error.rs:1141:5 | replace rr_root_rehearsal_line -> String with String::new() | KILLED: [   0.022s] 1 test run: 0 passed, 1 failed, 1284 skipped |
| error.rs:1141:5 | replace rr_root_rehearsal_line -> String with "xyzzy".into() | KILLED: [   0.009s] 1 test run: 0 passed, 1 failed, 1284 skipped |
| error.rs:1154:5 | replace rr_j11_line -> String with String::new() | KILLED: [   0.012s] 1 test run: 0 passed, 1 failed, 1284 skipped |
| error.rs:1163:5 | replace rr_remint_mismatch_line -> String with "xyzzy".into() | KILLED: [   0.009s] 1 test run: 0 passed, 1 failed, 1284 skipped |
| error.rs:1154:5 | replace rr_j11_line -> String with "xyzzy".into() | KILLED: [   0.005s] 1 test run: 0 passed, 1 failed, 1284 skipped |
| error.rs:1172:5 | replace rr_remint_child_source -> String with String::new() | KILLED: [   0.012s] 1 test run: 0 passed, 1 failed, 1284 skipped |
| error.rs:1163:5 | replace rr_remint_mismatch_line -> String with String::new() | KILLED: [   0.022s] 1 test run: 0 passed, 1 failed, 1284 skipped |
| error.rs:1172:5 | replace rr_remint_child_source -> String with "xyzzy".into() | KILLED: [   0.023s] 1 test run: 0 passed, 1 failed, 1284 skipped |
| error.rs:1186:5 | replace rr_hot_search_refused -> String with String::new() | KILLED: [   0.010s] 1 test run: 0 passed, 1 failed, 1284 skipped |
| error.rs:1186:5 | replace rr_hot_search_refused -> String with "xyzzy".into() | KILLED: [   0.009s] 1 test run: 0 passed, 1 failed, 1284 skipped |

## kits.rs (15) and create.rs (7): 21 killed, 1 equivalent; `record_run_legs`, `upgrade_leg`, `hot_record_leg`

In-process `mr_codec::api::create` runs (on a `par::STACK_BYTES` thread) of J1 (`design/PLAN_w1_phase0.md` §6; FX1's root
words, the keys derived in the test), once as `--root -` and once as `--root-record` on `fixtures/j1.handback`, called at the
end of `ms_rr_handback_reader`. Pinned: SPEC_mr_sitting §14.6 (the record run's report is the root run's with ST-RR-07,
-08, -09, -10, -13, -15 .. -18 in the places of K41, K42, K44, K46, K45, K63, K66, K68, K67, and no ms1 plate line),
§14.4 (ST-RR-11, the has-no-key tail: the record form for a record run, the shipped root form for `--root -`; ST-RR-07
printed twice for `verified no`, never T8), §14.3 (a `--root -` run is unchanged); SPEC_refugium_mr1 §7 `upgrade`
(`create` over the md1 card's descriptor: exit 0, the card printed). The `||` mutant of kits.rs 2236 needs a root-made
seed on a co-signer's seat: `--accept-grown-cosigner` (a co-signer's kit gets no K46 line). Clean run of the row:
`1 test run: 1 passed`.

| file:line:col (29183b0f4) | mutant | result with the mutant |
|---|---|---|
| kits.rs:2236:30 | replace && with \|\| in build_kits | KILLED: [   1.013s] 1 test run: 0 passed, 1 failed, 1284 skipped |
| kits.rs:3433:5 | replace root_head_notes -> Vec<String> with vec![] | KILLED: [   0.453s] 1 test run: 0 passed, 1 failed, 1284 skipped |
| kits.rs:3433:5 | replace root_head_notes -> Vec<String> with vec![String::new()] | KILLED: [   0.466s] 1 test run: 0 passed, 1 failed, 1284 skipped |
| kits.rs:3458:20 | delete ! in root_head_notes | KILLED: [   0.428s] 1 test run: 0 passed, 1 failed, 1284 skipped |
| kits.rs:3433:5 | replace root_head_notes -> Vec<String> with vec!["xyzzy".into()] | KILLED: [   0.422s] 1 test run: 0 passed, 1 failed, 1284 skipped |
| kits.rs:3458:31 | replace - with + in root_head_notes | KILLED: [   0.467s] 1 test run: 0 passed, 1 failed, 1284 skipped |
| kits.rs:3458:31 | replace - with / in root_head_notes | KILLED: [   0.417s] 1 test run: 0 passed, 1 failed, 1284 skipped |
| kits.rs:3510:5 | replace root_tail_notes -> Vec<String> with vec![] | KILLED: [   0.416s] 1 test run: 0 passed, 1 failed, 1284 skipped |
| kits.rs:3510:5 | replace root_tail_notes -> Vec<String> with vec![String::new()] | KILLED: [   0.398s] 1 test run: 0 passed, 1 failed, 1284 skipped |
| kits.rs:3510:5 | replace root_tail_notes -> Vec<String> with vec!["xyzzy".into()] | KILLED: [   0.403s] 1 test run: 0 passed, 1 failed, 1284 skipped |
| kits.rs:3553:61 | replace == with != in root_tail_notes | KILLED: [   0.691s] 1 test run: 0 passed, 1 failed, 1284 skipped |
| kits.rs:3555:58 | replace == with != in root_tail_notes | KILLED: [   0.254s] 1 test run: 0 passed, 1 failed, 1284 skipped |
| kits.rs:4680:5 | replace seat_sources -> Result<Vec<String>, Error> with Ok(vec![String::new()]) | KILLED: [   0.435s] 1 test run: 0 passed, 1 failed, 1284 skipped |
| kits.rs:4680:5 | replace seat_sources -> Result<Vec<String>, Error> with Ok(vec!["xyzzy".into()]) | KILLED: [   0.494s] 1 test run: 0 passed, 1 failed, 1284 skipped |
| kits.rs:4680:5 | replace seat_sources -> Result<Vec<String>, Error> with Ok(vec![]) | KILLED: [   0.506s] 1 test run: 0 passed, 1 failed, 1284 skipped |
| app/create.rs:1547:5 | replace run_upgrade -> Result<u8, Failure> with Ok(0) | KILLED: [   1.023s] 1 test run: 0 passed, 1 failed, 1284 skipped |
| app/create.rs:1547:5 | replace run_upgrade -> Result<u8, Failure> with Ok(1) | KILLED: [   1.106s] 1 test run: 0 passed, 1 failed, 1284 skipped |
| app/create.rs:5041:18 | replace && with \|\| in run_numbered | KILLED: [   0.465s] 1 test run: 0 passed, 1 failed, 1284 skipped |
| app/create.rs:4680:18 | replace && with \|\| in run_numbered | SURVIVED: [   1.094s] 1 test run: 1 passed, 1284 skipped |
| app/create.rs:2313:28 | replace match guard record_tail.is_some() with true in run_numbered | KILLED: [   0.620s] 1 test run: 0 passed, 1 failed, 1284 skipped |
| app/create.rs:2313:28 | replace match guard record_tail.is_some() with false in run_numbered | KILLED: [   0.562s] 1 test run: 0 passed, 1 failed, 1284 skipped |
| app/create.rs:4973:50 | replace == with != in run_numbered | KILLED: [   0.396s] 1 test run: 0 passed, 1 failed, 1284 skipped |

### Equivalent (1): create.rs:4680:18 `&&` -> `||` in `run_numbered` (the `plate_lines` guard)

`if root_mode && record.is_none() { r.secret_lines(rootrun::plate_lines(..)?) }`. The mutant `root_mode || record.is_none()`
differs from the original only (a) in a record run, where `plate_lines` prints nothing: a record root's children are built
with `seed: None` (rootrun.rs:1377) so `let Some(seed) = &c.seed else { continue }` (rootrun.rs:1112) skips them, and the
hot child of a record run has no seed (`HotRun::seed()` is `None` from a record, hotrun.rs:1004; `let Some(h) = hot_child
else { continue }`, rootrun.rs:1120; the search route is refused for a root-made parent by ST-RR-19); (b) in a run with no
root source, where `roots` is empty so neither `find_map` nor `any` in `plate_lines` matches. `hot_record_leg` runs (a) with
a hot child anyway (record run, hot block, `--hot-record`: exit 0, no `engrave this ms1 string` line); the mutant survives
it, as the reading above says. The sibling guard create.rs:5041:18 (`root_plate_lines`, the root's own plate line, which
needs no seed) is killed.

## Notes

- Only `crates/mr-codec/tests/sitting.rs` changed (an allowed path of the plan gate's check 8). No production code, no
  new `#[test]` fn: every leg is a helper called from `ms_rr_handback_strict` (value rules) or `ms_rr_handback_reader`
  (texts and in-process runs). `ms_rr_handback_reader` now runs about 1.4 s (three `create` runs, a refusal pair,
  an upgrade run and a hot-record run).
- The mutants ran in a second worktree of the same commit (`/scratch/cache/wt-mr-w1p0-harden1-mut`, own target dir) so
  that editing the tests never raced a scratch edit; each was one edit by `mut2.py` and reverted by `git checkout`. The
  text mutants ran on the file as it stood before `upgrade_leg` and `hot_record_leg` were added and before `run_j1`
  gained a `stdin` parameter; the legs only grew, and the 4680/5041/`delete !` mutants were rerun on the file with
  `hot_record_leg`. The controller's `--missed-from` rerun is the final check on the committed file.
- Equivalent-mutant check of 4680 is a reading of the code, not a run that can show it.

## Gates (Claude Sonnet 5.5, claude-sonnet-5-5; cargo 1.85.0, `--locked`, CARGO_TARGET_DIR=/scratch/cache/target-w1p0-harden1)

- `cargo fmt --check`: exit 0. `cargo clippy --locked --workspace --all-targets -- -D warnings`: exit 0.
- `cargo nextest run --locked --workspace -j 8` (once, `/scratch/cache/w1p0-harden1-logs/nextest.txt`): `4752 tests run: 4752 passed (1 slow), 34 skipped`, exit 0.
- `bash scripts/plan-w1-phase0-gate.sh --built` on the committed head: `RESULT: PASS (0 misses; 188 coverage rows; 32 spec rows; 40 plan rows; 5 filters; mode built)`, exit 0.
- No mutation-gate.sh and no cargo-mutants run (scratch edits by `mut2.py` only). Logs: `/scratch/cache/w1p0-harden1-logs/`.

Counts: 77 survivors; 76 killed, 1 equivalent, 0 STOP; 0 Critical, 0 Important.
