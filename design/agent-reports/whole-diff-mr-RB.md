# Whole-diff adversarial review: phase RB

- Worktree: `/home/claude/wt/mr-rb-impl`, branch `rb-impl`
- Diff: `git diff 19c1306..feb4d2a`
- Spec: `e69c7f1` (the worktree spec is byte-identical)
- Plan: the RB section of `design/IMPLEMENTATION_PLAN_mr_v0_1.md` (line 766 on) and §15
- Errata: E37 to E42, `design/SPEC_ERRATA_mr_v0_1.md` lines 1717 to 1880
- Reviewer: independent reviewer (not the implementer), 2026-09-29

## Verdict

**AMBER: 0 Critical, 1 Important, 4 Minor, 4 Nit.**

The core of RB is correct against e69c7f1:
- the counting reading v(S) and the linear quorum test;
- the closed "under" test;
- chunk decode step (0) and the order of the set rules;
- versions 15 and 7;
- `verify` failing on a stub mismatch;
- the refusal and warning for a hash fragment;
- the repeated-placeholder decode rule;
- heir tests run per check.

I found no weakened tests and no vectors changed without cause. Every gate passes.

The one Important finding is the thousands-separator rule (I-1). The plan asked for an audit of every `mr-codec` message that prints a number. The shipped audit walks only the vector JSON files. As a result, several printed messages still show bare heights and Unix times, including the tip confirmation line that every `create` prints. One test pins a violating text. The fix is mechanical: route those values through `tip::fmt_int` and add an audit over `Display` output. Once I-1 is fixed, the verdict becomes GREEN.

## Gates

Each gate was run once and its output captured to a file. `cargo-nextest` is not installed, so the tests ran under the CLAUDE.md fallback, `cargo test --locked --workspace`. Every gate exited 0.

| Gate | Result |
|---|---|
| `cargo test --locked --workspace` | 737 passed, 0 failed, 2 ignored |
| `cargo test --locked --doc` | 1 passed |
| `cargo fmt --check` | clean |
| `cargo clippy --locked --all-targets -- -D warnings` | clean |
| `RUSTDOCFLAGS="-D warnings" cargo doc --locked --workspace --no-deps --document-private-items --all-features` | clean |
| `bash ci/repro/vendor-freshness.sh` | OK (md-codec 433 files, miniscript 98) |
| The 115 RB rows by exact name | 115 of 115; each name matched exactly once and passed |
| The 3 retired names (`m10a_hotcold_vec_time_older2016_tie_passes`, `m10a_signer_paths_thresh_multi_split`, `m10a_signer_paths_work_bound`) | 0 matches, as intended |

The implementer's split (37 new, 23 changed, 55 confirm, with `m8_chunk_vec_digest_single_eq_chunked` and `m10a_seat_a0_plate_fingerprint_differs` moved from confirm to changed) agrees with the test diff.

## Correctness against e69c7f1

The behaviour lives in `crates/mr-codec/src/paths.rs` (`Count`) unless another file is named.

- **v(S), the counting reading (§6 *Signer paths*).**
  - `Count::from_tree` and `count_node`:
    - a key is 0 if it is in S, otherwise ∞;
    - `1` is 0 and `0` is ∞;
    - `Hash256` and `Hash160` are ∞;
    - a lock is its wait at the chosen rate, or 0 once past;
    - `and` takes the max, alternatives the min, and `thresh(k)` the k-th smallest;
    - `multi` is 0 when S holds k of its keys and is never split into subsets;
    - `wsh` and `sh` pass through;
    - `andor(X,Y,Z)` becomes Or(And(X,Y), Z);
    - `tr` becomes Or(key or `Const(false)`, tree);
    - on a tie, the binding lock is the first in text order (`reading`).
  - Probes in the scratch copy gave `Key(0)` for wpkh, pkh, sh(wpkh), tr(@0) and sh(wsh(pk)). They gave `Or` for tr(@0,pk(@1)). Values and quorum verdicts for `andor`, `thresh` and `or_d` came out as hand-computed.
  - The enumerator is gone: `split_multi`, `signer_paths`, `binomial` and `k_subsets` are removed. `m9_paths_counting_multi_not_enumerated` pins that v(S) never enumerates.
- **The quorum linear test.**
  - `in_quorum(x)` tests each t in {0} ∪ the lock waits for v({x}) > t together with `relevant(x, t, ·)`.
  - The `and`, alternative and `thresh` conditions match the spec's `#{v_d(∅) ≤ t} ≤ k−1 ≤ #{v_d(A) ≤ t}`, and a multi fragment passes.
  - Probes agreed with a brute-force quorum definition (|S| ≥ 2 and v(S) < v(S∖{τ}) for every τ) on the probed templates.
- **Closed "under".**
  - `within_threshold(w, rate)` is `w ≤ 2016·rate`.
  - The template `older()` warning in `guard.rs` now uses `≤` for both blocks and time.
  - `Tie` keeps only `Closed`.
  - The vector `m10a_hotcold_vec_time_older2016_tie_refused` was renamed from `…_passes` and now refuses, as §6 requires.
- **Chunk decode step (0) and the set-rule order (`chunked.rs`).**
  - `check_set` first runs the string layer of every string.
  - It then checks each chunk in the order given: too short under 8 symbols (a 37-bit minimum), version, flag, and the symbol pad, which is checked only when the tail is non-zero.
  - Then come the set rules against the first string:
    - id and count;
    - index < count, distinct, and the lowest missing index named in `ChunkMissing{index,count}`;
    - count = max(2, ⌈len/45⌉);
    - the slices;
    - the recomputed id.
  - `ChunkHeader::read` no longer refuses count 1 or index ≥ count early, so those cases reach the set rules in spec order.
  - `LoneChunk` is given only when count ≥ 2 and index < count.
- **Versions 15 and 7.**
  - Chunk version 15 plus the flag bit make every chunk string start `mr1l`. All chunk vectors were regenerated.
  - `header.rs` `read_header` refuses version 7 with `Error::ReservedVersion` on a single string. Reassembled content gives `UnknownVersion` through `decode_form(…, Chunked)`. The `ReservedVersion` text matches the spec, including "chunk strings begin mr1l".
- **`verify` fails on a stub mismatch, with the surplus exception.**
  - `plates.rs` `check_stubs` returns `StubMismatchVerify` for Verify, with the spec text ending "re-mint that plate before engraving".
  - A surplus plate still passes, as the exception requires.
- **Hash fragments.**
  - `template.rs` `hash_fragment_in_text` refuses with `HashFragment` ("hashlocks are deferred in this release").
  - `card.rs` gives `Warning::HashFragment` on decode.
  - v(S) treats the fragment as ∞.
  - The implementer's note that kits cannot reach a hash fragment is right: `create`'s parse refuses it first.
- **The repeated placeholder as a decode rule.** `card.rs` calls `check_repeated_placeholder(&d.tree)` at step (4). `RepeatedPlaceholder{index,count}` carries the spec text.
- **Thousands separators.**
  - `tip::fmt_int` is used in the texts the plan named, and the nine drifted vectors take separators correctly.
  - Script text, command lines, flag values and indexes stay bare: `set-wait:0`, `--height 1250000`, and "child 24/0" are correct.
  - The coverage is incomplete (I-1).
- **Heir order per check (E37).**
  - `kits.rs` `heir_tests` runs the every-seat rule over every heir role, then the spend-today test over every heir role, then every `hot` rerun.
  - `m10a_kit_heir_tests_all_before_rerun` pins this with a role order that would invert the old per-role order.

## Departures, E38 to E42

| Departure | Judgement |
|---|---|
| E38: the empty `ChunkSizes` case is reachable, with its own text | Justified. A brute force over every content length from 2 to 2880 found a writer slicing for each one, so the `debug_assert!(want.is_some() \|\| total < 2)` in `check_set` holds. The empty case is reachable only for totals under 2, and the new text is accurate. |
| E39: the spend-today refusal names a minimal key set | Justified. `spending_keys` removes keys one at a time while v stays at 0, so the result is minimal, though not necessarily minimum. §5c asks for the keys that spend; naming a minimal set is a faithful reading and is marked *default*. |
| E40: the hot/cold single-key reading | Justified. `hot_cold_guard` requires v({σ}) < v(∅) within the threshold at both Slow and Fast, and takes the quorum from `in_quorum`. Preferring a sibling seat of the same seed as the hit, and falling back to σ itself, matches E40's text. The "after N days" figure is v at 540 s, as the spec requires. |
| E41: stored-seat vectors | Justified. The re-derived vectors change only the fields that `SeatSource`/`Seat.plate` add, and the render texts match E41. |
| E42: `fingerprint_disputes`, `check_bindings` in recovery verbs, and `seat_keys` | Justified. It is library support the plan omitted, needed by the candidate/binding row. In a recovery verb, a plate on a shared path whose fingerprint differs no longer decides a seat, and it is shown with the "fingerprint-disputed … offered for display only" warning. `create` and `verify` are unchanged. |
| `HotChildChoice` and `hot_child_choice()` added | Justified by the plan's §15 omission note. `hot_child_search` is unchanged. |
| `Tie` kept with only `Closed` | Acceptable. It is an unused one-variant enum kept for API stability; see Nit N-3. |
| The split-multi enumerator removed while `TooManyPaths` and `MAX_PATHS` stay | Acceptable. They still bound `member_leaf_paths`/`subset_paths`, and the refusal says "as a work limit, not a rule of the format". |
| Test literals changed outside the 115 | Checked. Each change follows a planned text change: "≈ 102.4 days" in `m9_guard_min_delta` and `m9_guard_dates_9min`, tip separators, the with-letters policy equality, and the two-letter seed text, which matches the spec at L4110 ("letters <K> and <L>"). |

## Weakened tests and changed vectors

- **No weakened tests.** Every removed assertion was either replaced by one at least as strong or belonged to a retired row:
  - the 2015/2016/2017 hot/cold guard is now asserted at the closed bound;
  - the policy equality now compares against `.with_letters`;
  - the retired enumerator tests went with their code.
- **Vectors.** The diff has 19 added, 47 modified and 1 renamed vector (older2016 tie, passes to refused), plus `manifest.json`. The modified set is:
  - every chunk set, now `mr1l`;
  - the M8 refusals that moved;
  - the six framed M6 sets, including `m6_pay_vec_f217_md1_chunked`;
  - `m7_id_vec_chunked_form`;
  - the nine text-drift vectors named in §15 (A to D).

  I spot-checked `m10a_refuse_words_letter_ambiguous`, `m5_row_vec_arg_wait_zero_refused` and `m10a_kit_vec_hot_branch_after1300000`. Each differs only in the planned text. No vector changed without cause.

## Findings

### Critical

None.

### Important

**I-1. The thousands-separator rule is not met in several printed messages, and the planned whole-crate audit was not delivered.**

The spec (§6 *Thousands separators*, r43 M-2, r45 N-4) says: "In every printed message … heights, block counts and amounts carry comma thousands separators … Unix times printed as numbers take them too (… a time lock's value printed outside script text)". The plan (RB stage C, around line 1027) says: "The separator audit walks every message of `mr-codec` with a number (heights, block counts, amounts, Unix times) and asserts `tip::fmt_int` grouping".

`m9_guard_readings_thousands_separators` (tests/m9_guard.rs:4002) walks only the JSON vectors under `tests/vectors`. Messages that no vector prints are never audited, and several of them are wrong:
- `src/tip.rs:77`, `tip_line`: "tip = {}, …; this must be the current tip" prints `tip.height` bare. Every `create` prints this line, and the spec's own example is "tip 1,250,000".
- `src/tip.rs:124-131`: "tip height {} and time {} disagree … (height {}, …)" prints the tip height, tip time and anchor height bare. `tests/m9_tip.rs:528` pins the violating text ("tip = 850000", "tip height 850000 and time 1739571767", "anchor (height 840000").
- `src/guard.rs:1481`, `deadline_verdict`: "deadline: time {}" prints `l.value` bare. The height branch at 1472 uses `fmt_int`.
- `src/guard.rs:2123`, `axis_value`: "time {v} (≈ …)" is bare, while the height arm on the line above uses `fmt_int`. This is the "opens for t > …" deposit-bound form the spec cites.
- `src/guard.rs:1661`, `:1678` and `:1734`: the slot-end and time-delta horizon lines print "time {d}" bare.
- `src/error.rs:1812`: "tip height {height} is below … anchor height {anchor_height}".
- `src/error.rs:1835`: "the {kind} tip {tip} plus the lead {lead} overflows".
- `src/error.rs:1677`: `ChunkCountUnusable` "{bytes} bytes", which can reach 2,880.
- `src/error.rs:1737`: "{epochs} epochs", which is above 100,000 by construction.
- `src/error.rs:1870-1885`: `chunk_sizes_text`'s `{total}`.

Why Important: the rule is spec text for every printed message; separators were an explicit RB deliverable and item 1 of this review; the most-printed line in the tool breaks it; and a test now locks in the wrong text.

Fix:
1. Route each value above through `tip::fmt_int`. Keep script text, flag values and indexes bare.
2. Update the `m9_tip` literals.
3. Extend the audit to the crate's own output:
   - add a unit test that formats a constructed instance of every `Error` variant, and the `Verdict.lines` of each guard on a fixture with height ≥ 1,000 and time ≥ 1,000,000,000;
   - run the existing `bare_runs` over those strings.

   Alternatively, add a `grep` lint in the test that flags `{}`/`{name}` placeholders bound to `height`, `time`, `tip`, `anchor`, `lead`, `bytes`, `epochs` or `total` outside `fmt_int`.

### Minor

**M-1. The separator audit cannot see messages that are not vectors (the structural side of I-1).**

The `PRINTED` key list in tests/m9_guard.rs:4017-4029 makes the audit only as complete as the corpus, and even there only for fields with those names.

Fix: as in I-1 step 3. Also assert that the audit found at least a stated number of strings, so that renaming a key cannot empty it silently.

**M-2. The deadline guardrail's tie rule is fixed as "at or before the tip is already past".**

`src/guard.rs:1489` uses `if v <= now`, and the doc comment on `m9_guard_readings_ranges_bounds` (tests/m9_guard.rs:3417) pins it. This is correct at e69c7f1.

Under `--min-lead 0` (spec PR 7, below), `try_first_receivable_epoch` (`src/eval.rs:654`) already admits a lock at the tip (`A + e·Δ ≥ tip + lead`). So the two guards disagree at lead 0 even today: the epoch is handed out, and its deadline is then called "already past".

Fix: none is needed for RB at e69c7f1. Record this in FOLLOWUPS so the PR 7 fold changes `<=` to `<` and adds the "at the tip, positive lead: closer than `--min-lead`" branch together with the test.

**M-3. `hash_fragment_in_text` (template.rs) is a text scan.**

It relies on the parser refusing whitespace and uppercase first; probes confirm those cases refuse as `TemplateShape`. It is correct today, but it is coupled to the parser's lexical rules.

Fix: after the parse, also walk the md1 tree for `Hash256`/`Hash160`, reusing `card.rs`'s `hash_fragment`. Keep the text scan only to produce the message.

**M-4. `spending_keys` (kits.rs) returns a minimal set, not a minimum one, and which minimal set depends on key order.**

The refusal text says "the keys … spend today" without saying the set is one of several. This is acceptable under E39's *default*.

Fix: document the removal order (seat order) in the doc comment, and add one vector where two disjoint minimal sets exist, so that the choice is pinned.

### Nit

- **N-1.** In `check_set`, an out-of-range index is refused in a pass over every string, before the duplicate check. This is an acceptable reading of the order "index < count, distinct". A one-line comment citing the spec order would prevent a later "fix".
- **N-2.** The doc comments in `paths.rs` around lines 431 and 470 say "0 when already past". Adding "(the lock does not bind)" would tie them to `reading`'s tie rule.
- **N-3.** `hot::Tie` now has one variant, `Closed`. Add a doc line saying it is kept for API stability, or remove it in a later API pass.
- **N-4.** `guard.rs:70` says "(default 30 days)". The hand-out print is not in the library yet, but when it lands, PR 7's N-3 wants the lead in force ("(≥ <lead>)"), not a constant.

## Secrets

None found. The diff adds no keys, seeds, mnemonics, tokens or credentials beyond the corpus's published test fixtures (the same BIP-32 test material as before). No `.env`, key files or absolute home paths were added.

## Spec PR 7 (90ce628) against RB's defaults (noted, not judged)

PR 7 (`origin/claude/project-thread-4lxmv5`, commits `772c035..90ce628`) folds E35 to E37, r50 and r51, and records the owner ruling on `--no-fingerprints`. Its own "Build impact" block lists where the build must change. Against RB:

1. **E35, E36 (1) and E37** match RB's defaults (`m10a_kitnote_hot_upgrade_00_today`, `m10a_kitnote_hot_empty_list_form`, `m10a_hot_vec_no_cold_owner_key`, `m10a_kitnote_seat_origin_paths`, `m3_walk_vec_remove_andor_z_in_or_d_x`, `m10a_kit_heir_tests_all_before_rerun`).
2. **E36 (2), r50 I-1:** `--min-lead 0` is admitted, and a lock exactly at the tip passes the deadline guardrail. RB refuses it as "already past" (`guard.rs:1489`, `v <= now`), and at a positive lead RB calls a lock at the tip "already past" where PR 7 says "closer than `--min-lead`". The library vectors (Δ_time 87,000,000, zero lead) already match.
3. **r50 I-2:** PR 7 restores a refused-removal vector, `wsh(or_d(or_i(pk(@0),and_v(v:pk(@1),pk(@2))),pk(@3)))` with `pk(@0)` off, refused by the member row check, with `mr units` marking the unit. RB has no such vector.
4. **r50 M-2:** the empty-list form picks its path at 660 s and prints that path's opening at 9 minutes. RB's `m10a_kitnote_hot_empty_list_form` picks at 660 s; PR 7 asks for confirmation that the printed date is that path's own.
5. **r50 M-3 and r51 M-2, kit-note placement.**
   - The order PR 7 specifies:
     - creator only: consent lines, then letters-distinct, the chosen-material cap and the §1a lines;
     - every kit: privacy, the origin-path lines and "read by `mr`";
     - then the parent-plate line;
     - then the `--sibling` letter-collision lines;
     - then the block table.
     
     No unordered line may sit between two ordered lines.
   - In RB's `kit_notes` (`kits.rs` around lines 1403-1428), the order runs: consents, privacy, origin paths, "read by `mr`", the parent-plate line, then the block table. That matches PR 7's order.
   - The letters-distinct, cap, §1a and sibling lines were not located in that function, so their placement is to be checked.
6. **r50 N-3 and r51 N-3:** "earliest epoch the tool will hand out (≥ <lead>)" prints the lead in force, in days. RB's library has no such print yet; see N-4.
7. **r51 M-1:** `upgrade`'s sweep message fires for a (0, 0) deadline before the tip or less than `--min-lead` after it, and reads "… now, or from <date> for a deadline not yet past". The RB library has no such message yet.
8. **Owner ruling (Q11):** `--no-fingerprints` is named as a lever in the `create`/`upgrade` capacity refusal. PR 7 says there is no build change.
9. **r51 N-2:** a time lock equal to `--time` is not final at the tip (BIP 113). PR 7 says no verdict or vector depends on this.

## Housekeeping

- Probes ran in a copy at `/home/claude/scratch-rb-review/copy`, using a scratch `tests/zz_probe.rs`. No worktree file was edited except this report.
- All builds used `opt-level = 2` from the workspace profiles, never `--release`, and nothing was built under `/tmp`.
- `target/` and `/home/claude/scratch-rb-review/` are deleted after this report is written.
- This report is uncommitted.
