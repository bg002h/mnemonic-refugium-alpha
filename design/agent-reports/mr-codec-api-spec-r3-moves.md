r3-moves: 0C/0I/2M/2N

# mr-codec API spec, review r3 (LAST), slice `moves` (§6, §9, Appendix P, moves.tsv, api-moves.py, api-move-check.py, api-provenance.py)

Reviewer: independent adversarial review (Opus, medium), 2026-10-19. Spec
head `3212bb83` (fold `534e0599`), base `f8f8b786`. Scope: the r2 fold's
diff `507c232f..534e0599` in this slice, plus every command the slice
prints. Read-only: mutations ran in a `git clone --shared` of the replay
worktree under `/scratch/code/shibboleth/review-api-r3-moves-target/`
(since removed). The spec branch's scripts were used throughout.

## r2 Importants: are they fixed?

- **moves I-1** (`use` lines unchecked): fixed. `api-move-check.py 4562e504`
  (the redone C1) prints `api-move-check: ok (23686 lines moved, in order)`,
  the count §5.5 step 3 prints. My own mutations of that C1, beyond the fold's
  eleven, each FAIL:
  - a deleted top-level `use std::collections::BTreeSet;` in whole-moved
    `app/create/hotrun.rs`: `use path dropped from both …`.
  - the first function-local `use` deleted in `app/common.rs`:
    `removed from … not added in order …: use mr_codec::Error as E;`.
  - `use crate::app::common::Failure;` aliased to `as F2`: FAIL, 2 problems.
  - one name edited inside the multi-line group `use mr_codec::history::{…}`
    in `app/create/hotrun.rs`: FAIL, 3 problems.

  The self-test has 15 fail cases (counted in the script). They match §6.3's
  list and §11's count.
- **moves I-2** (provenance ranges): fixed. `api-provenance.py --base
  f8f8b786 --check` prints `provenance: ok`. In `provenance.tsv`:
  - 501 rows, 0 of them with no report.
  - 72 rows list a fold I final review (A 71, B 71, r2 2), which matches §9.
  - Against `507c232f`, 215 rows gain a report and none loses one.
  - All 39 rows that had no report now list `whole-diff-mr-fold-I-final-A.md`
    and `-B.md`, which are genuine reviews of that code.
- **moves I-3 = build I-3** (B4 rule refs): fixed. At B4 `a755717d` and on
  to C1 `4562e504` and P6 `f764dcfe`, all four base references survive:
  - "review M11 r2 N-n-2" is in `app/common.rs` L817 (`printed`'s doc, moved).
  - "n-5", "E45" and "review M13a r5" are in mr-cli `common.rs` L166-L169
    (`ReportWrite::write`).

## Case table: rule 4 of `api-move-check.py` (the fold's new `use` checks)

| C1 edited by | decided | checked |
|---|---|---|
| top-level `use` path added to `app/<f>`, not in the origin | FAIL | fold + self-test |
| top-level `use` edited or aliased in `app/<f>` | FAIL | fold + mine |
| name edited inside a multi-line grouped `use` in `app/<f>` | FAIL | mine |
| top-level `use` deleted, no side keeps the path | FAIL | fold + mine |
| top-level `use` deleted from one side, the other keeps it | PASS (stated: the compiler's part) | §6.3 says so |
| `use` path added to a mr-cli file, not removed there | FAIL; the remnant's own glob passes | fold mutation (no self-test case, N1) |
| function-local `use` added, edited or deleted | FAIL (compared under rule 1) | fold + mine |
| `use` turned into `pub use` / `pub(crate) use`, either crate | **PASS** | mine (M1) |

## Run what you print (this slice)

- `python3 scripts/api-move-check.py HEAD` at C1 (§5.5 step 3) gives
  `ok (23686 lines moved, in order)`, as printed.
- `python3 scripts/api-provenance.py --base f8f8b786 --check` gives
  `provenance: ok`. §9's `--write` was not run (it writes files); `--check`
  regenerates the same output.
- `api-moves.py --check` and `--self-test` were not re-run: the author
  checked them, and the fold did not touch `moves.tsv` or `api-moves.py`.
- §6 and §9 print no `mr` command, so this slice has no create-input table.

## Critical

None.

## Important

None.

## Minor

- **M1 [pre-existing; same class as r1 moves M2].** `api-move-check.py`
  ignores whether a `use` line is `pub`. `both_sides` and `use_paths` treat
  `use x` and `pub use x` / `pub(crate) use x` alike.
  - Measured on C1: `use std::collections::BTreeSet;` changed to
    `pub use …` in `app/create/hotrun.rs` prints `ok (23686 …)`. The same
    holds for `pub(crate) use` in mr-cli `create.rs`.
  - R-USE allows only "a copy". This edit adds a re-export, which changes
    the API surface but not `mr`'s output.
  - Conditions: a hand edit beyond `api-move-apply.py`'s scripted output,
    and that edit makes a `use` public.
- **M2 [fold].** The new `git diff A B` regex in `api-provenance.py` ignores
  a following `-- <path>`. Path-limited diffs of the errata therefore count
  as covering every commit in their range:
  - `REVIEW-mr1-r73.md` is credited to 61 rows and `FOLD-e48.md` to 44, both
    through `git diff bfd0721 e808d37 -- design/SPEC_ERRATA_mr_v0_1.md`.
  - The table follows its stated rule. The extra entries do not hide any
    history.
  - None of the 39 formerly empty rows relies on these two reports.

## Nit

- **N1 [fold].** No self-test case covers the "`use` path added in mr-cli"
  branch; only the fold's one-off mutation run (`main.rs`) exercised it. A
  regression there would still pass `--self-test`.
- **N2 [pre-existing].** The module docstring of `api-provenance.py`
  (L10-L13) still says reports are matched "by its 7- or 8-digit prefix".
  It omits the ranges and the 7- to 40-digit prefixes that §9 and the
  generated header now state.

## Deferred minors re-graded (their text the fold touched)

None is now C or I:
- r2 moves M1 (`#[allow(unused_imports)]` / `#[doc(hidden)]` admitted).
- r2 moves M2 (the self-test needs `target/`).
- r2 moves N1 (endpoint A credit: 0 rows, as the fold measured).
- r1 moves M2 (visibility normalised both ways).
- r1 moves M6 (decimal prefixes: every pair from the base heuristic is a
  real commit).
