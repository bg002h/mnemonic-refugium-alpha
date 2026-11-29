r2-moves: 0C/3I/2M/2N

# mr-codec API spec, review r2, slice `moves` (§6, §9, Appendix P, moves.tsv, api-moves.py, api-move-check.py)

Reviewer: independent adversarial review (Opus, medium), 2026-10-19. Spec head
`7e9e9391`, base `f8f8b786`. Read-only. All probes ran in a `git clone --shared`
of the replay worktree under `/scratch/code/shibboleth/review-api-r2-moves-target/`,
which has since been removed. The spec branch's scripts were used throughout.

## r1 C/I: are they fixed?

- **moves I-1** (`hunks()` on `+++ /dev/null`): fixed. `api-move-check.py HEAD`
  on the real C1 `c6f5a94a` prints `ok (23650 lines moved, in order)`. The
  self-test's pure move deletes `create/shapes.rs` and passes
  (`ok (1 pass case, 12 fail cases)`, run in a clone with `target/` made).
- **moves I-2** (order, `//!`, `lib.rs`): fixed for what it named. The new
  defect in the same checker is I-1 below.
- **moves I-3** (provenance ranges): only partly fixed. See I-2 below.
- **moves I-4** (`RENAMED` keyed on kind): fixed. `moves.tsv` has "becomes" only
  on the six impl rows and cites "B1 step 3" and "B2 step 4".
- **moves I-5** (`api-items` unbuilt): fixed. §5.1 step 2 builds it first.
  Without the binary, `api-moves.py` prints the build command and exits 2.

## What holds (checked, not graded)

- **C1 is a pure move.** My own checker went over C1 and covered what
  `api-move-check.py` does not: `use` lines, visibility and doc links. On C1:
  - Every path of every top-level `use` added to `app/<f>` is, once R-PATH is
    applied, a path of the origin's top-level `use` lines.
  - Every `use` path added to a mr-cli file was removed from that same file.
  - The function-local `use` lines of moved items are identical, in order.
  - The line-by-line pairs differ only by R-PATH (105 lines), R-VIS (7 lines,
    plus `pub mod uprun;`, which makes §5.5's 8) and R-DOC (the 4 lines §5.5
    lists).
  - `c1-apply.log` is §5.5's list exactly: 25 R-USE drops in the stated
    per-path counts, 8 R-VIS, 4 R-DOC and 1 R-LINT.
- **History is reachable.** `git log --follow` on every whole-moved
  `app/` file reaches the origin's full history plus C1 (keys 33/32, hotrun
  40/39, parentage 13/12, shapes 4/3, vocab 2/1, request 2/1, io 3/2).
  `git blame -C -C` on C1 blames only R-PATH, `use` and blank lines to C1:
  create.rs 40 of 4957, export.rs 30 of 3248, common.rs 6 of 1581, verify.rs
  26 of 1147, seat.rs 15 of 1082, and similar for the rest.
- No top-level `//` comment is left orphaned in a remnant. No moved code has a
  platform `cfg`. The remnant's `not(unix)` heir code names only staying items.
  The five moved unit tests are exactly §6.5's.
- `moves.tsv` counts match §2.1 and §6.2 per file. Export's 35 stay = 5 + the
  30 heir items.
- Appendix P's `commits` column matches `git log -L` on 5 of 5 random rows. The
  `A..B` range credit has no row that a range's A endpoint alone creates
  (measured: 0).
- Deferred r1 minors whose text the fold touched (moves M1, M2, M4, M6) were
  re-graded. All stay Minor; none is now C or I.

## Important

### I-1 [pre-existing] `api-move-check.py` cannot fail on an added, edited or deleted `use` line, function-local ones included

**Location.** `scripts/api-move-check.py`:
- `both_sides()` admits every line that starts `use ` (after `strip()`), on
  either side, in any file.
- `fold_uses()` drops the indentation.

§6.3 says R-USE allows only "a copy of every top-level `use` line" of the
origin, pruned by the compiler, "nothing else". It also says the script
"checks all of it but the compiler's part (which items R-USE … touch)".

**Failure.** Each of these mutated copies of the real C1 prints
`api-move-check: ok (23650 lines moved, in order)`:
1. `use std::collections::BTreeSet;` becomes
   `use std::collections::HashSet as BTreeSet;` in `app/create/kitrun.rs`,
   `app/create/seedrun.rs` and `app/verify/parentage.rs`.
   - `cargo check --locked -p mr-cli` (1.85.0) compiles it clean.
   - kitrun's `secret_notes` now returns a `HashSet`, so the order of printed
     notes is no longer fixed.
   - This is a behaviour change that compiles, and the purity check passes it.
2. `app/verify.rs`'s function-local `use std::io::Read;` (in `read_capped`) is
   deleted, and `use std::fmt::Write as _;` is appended to `main.rs`.
3. That same local `use` is edited to `use std::io::BufRead as Read;`.

Only the gate's tests and golden run would catch case 1, and only on paths they
exercise. The one tool that claims purity cannot see it.

**Fix text.** In `scripts/api-move-check.py`:

- `fold_uses`: when a `use` starts on line `l`, keep its indentation: replace
  `buf = s` with `buf = l`.
- `both_sides`: admit only a top-level `use`, matched on the raw line:
  `return t == "" or bool(USE.match(raw)) or bool(MOD_DECL.match(t))`.
  An indented `use` (inside an item) is then compared under rule 1, like any
  moved line.
- Add `flatten` (copied from `scripts/api-move-apply.py`) and:

```python
def use_paths(lines):
    """Paths of the top-level `use` statements among `lines`, `crate::app::` read as `crate::`."""
    out = []
    for l in fold_uses(lines):
        if USE.match(l):
            tree = " ".join(re.match(r"(?:pub(?:\([a-z]+\))? )?use (.*);$", l.strip(), re.S).group(1).split())
            out += [p.replace("crate::app::", "crate::") for p in flatten(tree)]
    return out
```

  In `check()`, after the loops:

```python
    for f, ls in added.items():
        if f.startswith(APP):
            rel = f[len(APP):]
            try:
                origin = git(repo, "show", f"{commit}^:{CLI}{rel}").split("\n")
            except subprocess.CalledProcessError:
                origin = []
            ok = set(use_paths(origin))
            problems += [f"use path not in the origin: {f}: {p}" for p in use_paths(ls) if p not in ok]
        elif f.startswith(CLI):
            ok = set(use_paths(removed.get(f, [])))
            m = module_of(f[len(CLI):])
            problems += [f"use path added in mr-cli: {f}: {p}" for p in use_paths(ls)
                         if p not in ok and p != f"mr_codec::app::{m}::*"]
```

- In the self-test:
  - Add the case `("an added use line in the library", lambda: sub(APP + "seat.rs", "use crate", "use std::collections::HashSet as BTreeSet;\nuse crate"), "use path not in the origin")`.
  - Add the case `("an added function-local use", lambda: sub(APP + "keys.rs", "    crate::app::common::x()", "    use std::io::Read;\n    crate::app::common::x()"), "not removed in order")`.
  - Change the printed line to `(1 pass case, 14 fail cases)`.
- In the spec:
  - §6.3, end of R-USE: add "`api-move-check.py` checks that every path of a
    top-level `use` line added to `app/<f>` is a path of a top-level `use`
    line of `crates/mr-cli/src/<f>` at the parent (R-PATH read back), that
    every `use` path added to a mr-cli file was removed from that file (the
    re-export aside), and compares a `use` line inside an item like any moved
    line."
  - §6.3's self-test list: add "an added `use` line" and "an added
    function-local `use`".
  - §11: change the self-test count to 14.

**Checked against the real C1 with that logic.** Both new checks report 0
problems, and the local `use` sequences are equal. So C1 still passes.

### I-2 [fold] Appendix P still misses the reviews that state their scope as `git diff A B` or "base `A`", and so 39 rows wrongly show no review

**Location.** `scripts/api-provenance.py`, `ranges` (only `A..B` / `A...B`).
This affects Appendix P.2, `provenance.tsv` and §9, which says "39 of the 501
rows name no report". The r1 I-3 fix covered only the `..` syntax.

**Failure.** All 39 zero-report rows are code from the fold I build (PR #75,
`claude/fold-i-build`), in 10 commits such as `002ed11e`, `e0cfe475` and
`d15766e5`.
- That build had whole-diff reviews. `whole-diff-mr-fold-I-final-A.md` and
  `-final-B.md` state their scope as "diff `origin/master...HEAD` (base
  `11b3cdde`)" at HEAD `214ea649`. `-final-r2.md` states it as
  "`git diff 33c4f4c8 bc9270b3`".
- `git merge-base --is-ancestor` puts 9 of the 10 commits inside
  `11b3cdde`..`214ea649`.
- 72 rows hold PR #75 code. 71 of them list no fold I whole-diff review.
- Separately, 176 `git diff A B` scopes in `design/agent-reports/` are not
  read, so 161 rows under-list reports.

The build reviewers get Appendix P as the review history (§6.4). It tells them
that, for example, `create.rs:Deferred` and `no_key_text` were never reviewed.
They were reviewed.

**Fix text.** In `api-provenance.py`, in the loop over reports, after the
`A..B` regex:

```python
        for a, b in set(re.findall(r"git diff `?([0-9a-f]{7,40})`?\s+`?([0-9a-f]{7,40})(?![0-9a-f])",
                                   text)):
            ranges.setdefault((a, b), set()).add(n)
        head = "\n".join(text.splitlines()[:15])
        for a in set(re.findall(r"\bbase `([0-9a-f]{7,40})`", head)):
            for b in set(re.findall(r"`([0-9a-f]{7,40})`", head)) - {a}:
                ranges.setdefault((a, b), set()).add(n)
```

Pairs that are not ancestor and descendant give an empty `--ancestry-path` and
are already skipped. Then run `--write` and update §9's sentence: after
"(`A..B` or `A...B`" add ", `git diff A B`, or a `base \`A\`` in the report's
first 15 lines with another commit B named there", and replace the counts with
the regenerated ones.

**Simulated.** The rows that name no report go from 39 to 0. All 72 PR #75
rows gain a fold I final review, and 215 rows gain at least one report.

### I-3 [pre-existing] B4 drops two rule references, against Brian's "rule refs kept"

**Location.** §5.4 B4 removes `fn write` and its doc comment from `impl Report`
(`common.rs` L937-L944 at the base). That doc comment carries "review M11 r2
N-n-2" (seed prints first) and "review M13a r5" (every other line is the verb's
own text). Neither §4.3's `ReportWrite::write` doc nor the stub's
`Report::printed` doc (`scripts/api-stub/lib_stub.rs` L105-L107) carries them.

**Failure.** In the replay, `git diff 06854066 301d16b3 -- crates/mr-cli/src`
removes those two references, and no B, C1 or P commit re-adds them. This is
the only reference loss in P2 to B5. Code that moves in C1 (`printed` holds the
order now, §3.2) loses the review that fixed that order.

**Fix text.** In `scripts/api-stub/lib_stub.rs`, `Report::printed`'s doc
becomes:

```rust
            /// B4: every line `Report::write` prints, in its fixed order: the seed
            /// prints (first, review M11 r2 N-n-2), the notes, the warnings (each
            /// `warning: …`), the stdout lines, the trailer. Every line but a seed
            /// print is the verb's own text, printed as it is (review M13a r5).
```

Re-run `bash scripts/api-stub-check.sh`.

## Minor

- **M1 [pre-existing].** `api-move-check.py` admits `#[allow(unused_imports)]`
  in any mr-cli file, any number of times, including `main.rs`. It also admits
  `#[doc(hidden)]` anywhere in `lib.rs`, for example before `pub mod bch;`.
  Both are lint- or doc-only. Conditions: a hand edit beyond the script, and
  one that `cargo doc` or a later reviewer does not notice.
- **M2 [pre-existing, r1 M4 re-graded].** `--self-test` still raises
  `FileNotFoundError` when `<repo>/target` does not exist (re-confirmed in a
  fresh clone). It fails loudly, and §5 never prints it. Conditions: a fresh
  worktree, plus `CARGO_TARGET_DIR` set elsewhere.

## Nit

- **N1 [fold].** `api-provenance.py` credits a range's endpoint A (`cs + [ra]`),
  but `A..B` excludes A. No row is affected today (measured 0). Drop `+ [ra]`.
- **N2 [pre-existing].** B1 step 4 renames five `seat.rs` doc links but not L304's
  `` [`SeatCheckArgs::for_card`] ``. R-DOC then unlinks it, so `app/seat.rs`
  names the twin that stays in mr-cli. Renaming it to
  `` [`SeatCheckRequest::for_card`] `` in B1 step 4 would leave R-DOC 3 edits.

## Design concern (ungraded)

- C1's purity in history depends on the build PR being merged with a merge
  commit (repo practice) and not squashed. §6.4 could say so.
