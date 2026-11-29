r3: 0C/1I/0M/2N

# PR130 scoped re-review r3: folds r2 and r3 (Sonnet 5.5 xhigh, one slice)

Head `18ef8a57`, diff `adecdff9..18ef8a57` (fold r2 `c4a9a89a`, r3 `da7a0f77`, r3b `b83315a2`, report commits).
Own detached worktree (removed afterwards), Rust 1.85.0, `cargo nextest run --locked`, never `--release`.
Baseline reproduced: the 24 plan/jf13 tests pass on the head; full workspace 4500 passed.

Answer to the one question: the folds apply every r2-s1 and r2-s2 fix text faithfully and the sampled checks fail
for the behaviour they name, but the new §5 paragraph states two wrong-root kinds that no test pins (I-1).

## Findings

### I-1 [fold-r3] The §5 paragraph's "RootChild whose root is an Independent or HotChild group" clauses are pinned by no test
The architect paragraph (inserted in the spec, mapped by TRACE coverage row C047 to `w14s2_plan_root_hot;w14s2_plan_invalid`) says
a RootChild whose root "is an Independent, RootChild or HotChild group (itself included), is InvalidRoot ... at that child's
groups.origin and group-list index". F-2 as applied (`w14s2_plan.rs:1080`, loop over `[PlanId(999), group(0)]`) pins only an
undeclared root (999) and a RootChild root (group(0)). Two hand-built mutants, which cargo-mutants cannot express (they add a
variant to a `matches!` list), survive:

| Mutant (graph.rs, the RootChild `matches!(o, Root | Unsupported)` list) | Result |
|---|---|
| G5: add `PlanSeedOrigin::Independent` | `cargo nextest run --locked -p mr-codec`: 1245 passed, 0 failed |
| G6: add `PlanSeedOrigin::HotChild { .. }` | same: 1245 passed, 0 failed |
| G5 + G6 together | whole workspace: 4500 passed, 0 failed |

Measured effect of G5 (RootChild 1 names an Independent group 900 as its root): head gives `Invalid InvalidRoot
groups.origin[1]`; the mutant gives `creator = KnownUnderPlan(NoHeldSeatOrRegrowPath)` and known alone rows
(`With([301])`, `Alone`): a negative W-LOUD verdict and Alone cells on a graph that §2 and the §5 paragraph call Invalid.
G6 gives the same known creator verdict. The likelihood test cannot lower the grade: the mutant does not fail closed.
A survivor that removes a spec rule behaviour is at least Important (RULES). Not a production defect: the head conforms
(architect probe table, and the probes below pass on the head).

Fix (exact text; append to `w14s2_plan_invalid` after the F-2 loop, inside the function). Run: passes on the head,
fails with G5 alone and with G6 alone (both at the `invalid_at` helper, `w14s2_plan.rs:147`):
```rust
    // §5: a RootChild whose root is an Independent or a HotChild group is InvalidRoot.
    let mut ind_root = root_request("wsh(multi(2,@0,@1))", 2);
    entered(&mut ind_root.groups).push(PlanGroup {
        id: PlanId(900),
        letter: PlanInput::Declared(Some('F')),
        origin: PlanInput::Declared(PlanSeedOrigin::Independent),
    });
    if let PlanSeedOrigin::RootChild { root, .. } =
        entered(&mut entered(&mut ind_root.groups)[1].origin)
    {
        *root = PlanId(900);
    }
    invalid_at(
        &analyze(&ind_root).refuges[0].creator,
        PlanIssueCode::InvalidRoot,
        "groups.origin",
        1,
    );
    let mut hot_root = root_hot_request();
    if let PlanSeedOrigin::RootChild { root, .. } =
        entered(&mut entered(&mut hot_root.groups)[1].origin)
    {
        *root = group(2);
    }
    invalid_at(
        &analyze(&hot_root).refuges[0].creator,
        PlanIssueCode::InvalidRoot,
        "groups.origin",
        1,
    );
```
After the fold: re-run `scripts/w14s2-plan/test_inventory.py` (no count changes expected: the fix adds no test function),
`cargo fmt --check`, clippy.

### M: none.

### N-1 [fold-r2/r3] FOLLOWUPS block says "Every Important was folded (fold r1, fold r2)"
r2-s2 I-3/I-4 and the escalation's G-1/G-2 tightening were folded in fold r3 (`da7a0f77`); the "Surfaced" line omits it.
Wording only.

### N-2 [fold-r3] Fold r3 report arithmetic
The r3 report says old `C047..C105` were renumbered `C048..C106`; the file has 104 rows before and 105 after
(`C001..C105`). The TSV and `test_inventory.py` (`'paragraphs':105`) are right; only the report text is off.

## Mandatory checks

### (1) Transcription (script: whitespace-normalised, plus trailing commas before `)`/`]`/`}`, which rustfmt adds when it re-wraps)
Each fix text extracted from its source report by script and searched in the head's test file; placement checked against
the diff's hunk function headers. Each occurs exactly once. With whitespace-only normalisation F-1, F-2, F-3, F-8,
r2-s2 I-1 and I-2 differ only by rustfmt's added trailing commas; F-5, F-6a, F-6b, F-6c, F-10, r2-s2 I-3 and I-4 are exact.

| Fix | Source | Placed in | Result |
|---|---|---|---|
| F-1 | r2-s1 Fix texts | `w14s2_plan_root_hot` | PASS (rustfmt commas) |
| F-2 | r2-s1 | `w14s2_plan_invalid` | PASS (rustfmt commas) |
| F-3 | r2-s1 | `w14s2_plan_root_hot` | PASS (rustfmt commas) |
| F-5 | r2-s1 | `w14s2_plan_partial` | PASS |
| F-6a | r2-s1 | `w14s2_plan_partial` | PASS |
| F-6b | r2-s1 (after the `unavailable(paths)` line) | `w14s2_plan_no_epoch` | PASS |
| F-6c | r2-s1 (the `Unavailable` arm replaced) | `w14s2_plan_collaborators` | PASS |
| F-8 | r2-s1 | `w14s2_plan_policy` | PASS (rustfmt commas) |
| F-10 | r2-s1 | `w14s2_plan_catalogue` | PASS |
| r2-s2 I-1 | r2-s2 "Fix:" (after the first fixture block) | `w14s2_plan_limits` | PASS (rustfmt commas) |
| r2-s2 I-2 | r2-s2 "Fix:" (with `use mr_codec::api::typed::Who;`) | `w14s2_plan_limits` | PASS (rustfmt commas) |
| r2-s2 I-3 | r2-s2 "Fix:" | new `#[test] jf13_min_signers_within_path_restriction_and_andor` (`jf_items.rs`) | PASS (exact); the preserved `jf13_min_signers_within_past_cap` body is untouched (diff is pure addition) |
| r2-s2 I-4 | r2-s2 "Fix:" | same new test | PASS (exact) |
| §5 paragraph | architect Q3 "Spec text" | spec after line 265 and its blank, before "Count all uniquely declared group IDs" | PASS: byte-identical (`src in spec`, count 1; preceded by "public structural check.\n\n", followed by "\n" + "Count all ...") |

Fold r2's `root_issue`/`hot_issue` closures and "r2-esc" comments are gone from the head (grep: 0). The fix texts the briefs
excluded (F-4, F-7, F-9, F-11, F-12; r2-s2 M-1, N-1) are not applied. Production diff: empty (`crates/mr-codec/src` absent from
the diffstat). Coverage TSV: row C047 inserted (section 5, targets `w14s2_plan_root_hot;w14s2_plan_invalid`, quote equals the
spec paragraph after whitespace normalisation); the other 104 rows are equal to the old rows sans id, order preserved, ids
sequential C001..C105. `test_inventory.py`, `inventory.py`, `inventory.py --require-legs` and `trace-quote-check.py` (0 new,
189 allowlisted, 0 stale) all pass on the head.

### (2) FOLLOWUPS block
25 quotes parsed from the block's Items lines (4 + 6 + 6 + 2 + 7); each is a substring of its named report
(whitespace-normalised), 0 missing: r1-s1 M-1..M-4; r1-s2 M-1..M-4, N-1, N-2; r2-s1 M-1..M-4, N-1, N-2; r2-s2 M-1, N-1;
static read items 3..9 (against `coordinator/agent-reports/w14-stage2-plan-build-claude-codereview-r1-handback3.md`).
Item ids match their quoted headings (spot-checked r1). Counts in the "Surfaced" line (0/3/4/0, 0/8/4/2, 0/7/4/2, 0/4/1/1) match each report's first line.

### (3) Tests can fail: 11 targeted substitutions on the head (full `-p mr-codec`, `--no-fail-fast`), each applied then reverted
| Sub | Behaviour broken | Result | Killing site |
|---|---|---|---|
| P1 | `Signs::Groups` threshold `count() + 1 >= k` (r2-s2 I-1) | killed | fold-added `w14s2_plan.rs:2411` (`cell(2)`, mand + 7 of 16) |
| P2 | empty-groups return `keys.len() < 3` (r2-s2 I-2) | killed | fold-added `:2470` (`Who::Together`) |
| P3 | row-error line off by one slot, `checked_sub(0)` (F-8) | killed | fold-added `:3306` (slot-2 line 4); also `no_epoch:2364` |
| P4 | `NoQualifyingEpoch` field `"refuges.id"` (F-6b) | killed | fold-added `:2327` |
| P5 | absent custom delta `CatalogueDefault`, `&& true` (F-10) | killed | fold-added `:232` |
| G1 | drop "root child must fill a non-hot seat" (§5 para: unseated RootChild parent) | killed | pre-existing `w14s2_plan_invalid:1008`, `root_hot` |
| G2 | undeclared seat group code InvalidGroups -> InvalidRoot (§5 para last sentence) | killed | pre-existing `w14s2_plan_invalid`, `partial:675` |
| G3 | undeclared held group code -> InvalidPeople (§5 para last sentence) | killed | pre-existing `w14s2_plan_invalid` |
| G4 | hot parent may be a HotChild | survives, equivalent | any HotChild-of-HotChild graph has two HotChild groups, so `hot_groups.len() > 1` ("only one active hot child") already reports InvalidHot at the same `groups.origin` and index; probes (seated and unseated grandchild) give the same code/field/index on the head and need no extra pin |
| G5 | RootChild root may be an Independent | SURVIVES | I-1 |
| G6 | RootChild root may be a HotChild | SURVIVES | I-1 |

The proposed I-1 fix was applied to the head: passes; with G5 alone it fails; with G6 alone it fails.

## Not re-reported
The 21 missed mutants and the r1/r2/static-read Minors and Nits (Settled). The gate's evidence step failing by design.
Fold r2's STOP is resolved by fold r3 part B (checked: the new test sits outside the preserved bodies and `inventory.py` passes).
Scratch (logs, probe scripts): `/scratch/cache/rev-pr130-r3/`.
