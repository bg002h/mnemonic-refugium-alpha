# Whole-diff review: process audit Part 2 (items A-D), r2

Reviewer: Opus, r2

Scope:
- mnemonic-refugium `ee69202..f38be59`: the r1 fold commits bd0fb27, 82afabe, 52de87e and
  e7e1a88; the merge of origin/master at c7be00c (spec PR 67) as c8abc01; and the
  allowlist re-take f38be59.
- refugium-wallet `origin/main..9246286`: the fold commit 9246286.

Verdict: 0 Critical / 2 Important / 4 Minor / 5 Nit (C/I/M/N counts: 0/2/4/5)

## r1 findings: status

| r1 | Status at r2 |
|---|---|
| I1 malformed quotes skipped | **Partly fixed.** All three named shapes are now read: the open quote (L3312, L3313, L3347), the bar in a code span (L3613) and the doubled quote (L6059, L6079, L6786, L7099). 8 more rows are now checked (2,571 → 2,579). L3613's stale quote is now reported and allowlisted. Two neighbouring holes remain, see I1 and M1 below. |
| I2 `.git/index` watch rebuilds | **Fixed** in both build.rs files. In the harness, `git status` followed by a build gives `Fresh mr-cli`. mr-gui watches no sources. |
| I3 header claims a record that is not there | **Mostly fixed.** The plan header names each period and lists "PRs 58, 63, 64, 65 and 67 … so far". There is a residual on `owed-to-build`, see M3. |
| M1 packed-ref move leaves a stale stamp | **Fixed.** `logs/HEAD` and the `refs/heads` directory are now watched. Harness: after `pack-refs` + `reset --soft`, after `pack-refs` + `update-ref`, and after `git gc`, the stamp equals HEAD in every case. |
| M2 vendored copy takes the outer commit | **Fixed.** `<outer>/vendor/mr-cli` gives `unknown`. A copy at `<outer>/crates/mr-cli` still takes the outer commit, which is acceptable and matches the comment. |
| M3 baseline paragraph | **Fixed.** It is now marked "history" and names `6cf6599`. |
| M4 nothing runs the checker | **Fixed.** The checker is in the phase-close list and in CI (`trace.yml`), and stale entries now fail. |
| M5 ellipsis pieces | **Fixed.** The whole quote is matched first. |
| M6 Nix mr-gui prints `(unknown)` | Declined as an owner note. Reasonable: the README states it. |
| N1 | Fixed in the README. The test doc comments still give the short list (N4 below). |
| N2 `--short=8` | Fixed in both build.rs files. The tests still use it (N1 below). |
| N3 exit 2 | Fixed (`AllowlistError` → 2), and tested. |
| N4 1.92 note | Fixed. The README names it. |
| N5 redundant allow | Fixed. |

## What I ran and found sound

- `cargo test --locked -p mr-cli --test cli_tests -- version_stamp`: 3/3 pass, at both
  e7e1a88 and f38be59. `mr --version` prints `mr 0.1.0-dev (f38be59f)`, which is HEAD.
- `python3 scripts/test_trace_quote_check.py`: 18 tests OK.
- `python3 scripts/trace-quote-check.py` at f38be59: 3,092 rows, of which 2,579 quote spec
  text and 513 cite none. 186 rows (188 pieces) miss, all allowlisted, with 0 stale and
  0 unparsed. Exit 0.
- `--write-allowlist` on a copy reproduces the committed allowlist byte for byte (188
  entries; f38be59's commit message says 187).
- **Scratch harness** (`scratchpad/r2`, exact current mr-cli build.rs):
  - A fresh build stamps HEAD.
  - `git status`: no re-run.
  - An edit to `README` (unwatched): no re-run. The stamp stays clean, as documented.
  - An edit to `src`: `-dirty`. Then `git checkout -- file`: clean again.
  - A commit re-runs via `logs/HEAD`.
  - A linked worktree stamps its own HEAD, and does not re-run on its own `git status`.
  - `cargo install --git file://… --locked --force --config net.git-fetch-with-cli=true
    mr-cli` stamps the clean HEAD hash.
  - Vendored at `outer/vendor/mr-cli` → `unknown`.
- **Windows (reasoned, not run).**
  - `git rev-parse --show-toplevel` prints `C:/…`. `canonicalize()` of both sides gives
    `\\?\C:\…`. `.join("crates").join("mr-cli")` adds `\` components, so the
    `PathBuf` equality holds.
  - The watch paths are then joined onto git's non-verbatim `C:/…` form, where mixed
    separators are legal.
- **trace.yml.**
  - The triggers cover TRACE, the spec, all three script files and the workflow itself on
    `pull_request` and on pushes to `main`/`master`/`ci/**`.
  - The job runs on `["self-hosted","Linux"]`. The runner README installs `python3`, and
    the tests need only the stdlib and tempfiles.
  - Confirmed live:
    - "TRACE quotes" ran on PR 68 and **failed at e7e1a88**, on the merge ref with spec
      PR 67.
    - It **passed at f38be59**.
- The merge c8abc01 brings in only spec, FOLLOWUPS and agent-report content. Nothing in
  the audit diff was touched.
- Whole-then-split matching cannot let a stale quote pass. A whole-form hit means the
  normalised text is literally in the spec, which is a stronger test than the pieces.

## Important

**I1. A quote that holds unescaped quote marks is reduced to fragments that always match.
About 33 rows are effectively unchecked, and a stale quote passes. This is r1-I1's class,
only partly closed.**

`cell_quotes` falls back to the outer-stripped cell only when `QUOTED.findall` yields
*nothing*. When the quoted spec text itself contains `"`, findall instead yields the bits
between quote marks. Those bits are the only things checked. Examples at HEAD:

| Row | Pieces actually checked |
|---|---|
| L7081 | `one` |
| L7095 | `funds` |
| L6466 | ` in` |
| L6794 | `(` and ` for a given card's` |
| L7322 | ` --seat-lines ` and `` ` at their kit, `` (`THEIR_OWN_SEED` and `THEIR_KIT_SEAT_LINES` are never checked) |
| L7331 | `executor-mode heir, ` (the rest, `each executor runs `mr verify MR1_CARD`, is dropped) |
| others | L6077 `warned `, L7080 `other's`, L6458/6459 `to use it`, … |

A coverage scan finds about 33 such rows, mostly pr43–pr52. Every one passes today, but
none would catch a change.

Demonstrated: spec L11057 was edited `as built, for a row with no spending path` → `as
minted, for a row lacking a spending path`. The checker still exits 0 with 0 new, because
L7081 checks only `one`.

Now that CI enforces the checker, the docs' claim ("every TRACE row's spec quote must
still be in the spec") overstates what is checked.

Fix (either):
- Treat a quote-opening cell whose matched phrases leave unexplained text (anything but
  whitespace, `;`/`,` separators, or a trailing `(…)` note) as one quote. That quote is the
  cell from its first to its last quote mark, with the outer marks dropped. Look it up
  whole, then split.
- Or report such cells UNPARSED and escape their inner marks as `\"`. L7491 and L7547
  already use that convention.

Add test rows for `"one", as built…"` and `""X" --flag "Y"…"` shapes.

**I2. Stale entries now fail, and the docs say the allowlist "only shrinks" and "never add
one to silence a new miss". As a result, every spec PR that rewrites quoted text goes red,
and the only way to turn it green breaks the written rule. The branch has already done
this.**

The coordinator asked about this consequence. Here is how it plays out:

1. A spec-only PR that rewrites a sentence some TRACE row quotes now fails `trace` with
   NEW misses. This happened on PR 68's merge ref with PR 67: 3 new and 1 stale.
2. A spec PR that *restores* allowlisted text (an improvement) fails too, as STALE.
3. The spec thread does not own TRACE rows. Its only way to green is to add the new misses
   to the allowlist, which is exactly what f38be59 does (+3 entries). The rule text in
   CLAUDE.md, the plan §6 item 2 and the allowlist header forbids this. The allowlist also
   grew in 82afabe (+1, L3613). So "only shrinks" has been false twice on this branch.
4. Nothing tells the spec thread. `handoffs/spec-thread.md`, `build-thread.md` and
   `merging-prs.md` do not mention the checker or the allowlist.
5. **PR 66 (fix-list, `claude/project-thread-o0042a` @ 4ce6874) will go red** once this
   PR lands. Against the current master spec and this allowlist, its TRACE gives 8 NEW:
   - L5013, L5015, L5016, L5017, L5019: wrong against its own spec, the same as at r1;
   - L4974, L5021, L5022: stranded by spec PR 67.

   It shows 0 stale and 0 unparsed. Its existing green run predates the workflow, and
   GitHub re-runs `trace` on PR 66 only on a new push that touches the listed paths. If it
   is merged without one, master goes red after the merge.
6. The allowlist is one sorted file. Two PRs that each re-take it can conflict textually,
   or merge cleanly into a list right for neither. Each branch then passes while master
   fails after the merge. I could not read branch protection (403), so I cannot say
   whether a "branch up to date" rule guards this.

Fix (owner's call, but pick one and write it down before merge):
- **(a)** Say plainly that a spec PR that strands quotes adds them with `--write-allowlist`,
  each carried by its build-impact note or an `owed-to-build` line, and the build removes
  them. Reword "only shrinks / never add" to "never add one for a row you wrote or
  changed".
- **(b)** Make STALE a warning, or fail on it only under `--strict` on build PRs, and keep
  NEW fatal.
- **(c)** Keep `trace` advisory (not a required check) for spec-thread PRs.

Under any choice, tell the spec thread and the fix-list thread. The latter must fix or
allowlist its 8 rows before PR 66 merges.

## Minor

**M1. When neither split gives the header's column count, the row silently falls back to
the plain split. A stale bar-in-code quote then passes as a prefix, under the wrong test
name.**

`trace_rows` uses the code-span split only if its count equals the header's, and otherwise
keeps the plain split. If a row's Quote cell has `` `…|…` `` and any later cell has an odd
backtick, then:
- the plain split has one cell too many;
- the code split has one too few;
- so the plain split is used.

The Quote cell becomes `` "`mr units <template ``. The open-quote fallback turns that into
`mr units <template`, which is a prefix of the current spec text, so it "occurs". Every
later column shifts by one, so the test name read is the Phase column.

Demonstrated with two otherwise identical rows, which differ only in a description holding
`` `units table, see `mr help` ``. The plain row reports NEW. The other row passes
silently, under the test name `JF2`.

At HEAD, every fallback row (48 at HEAD, 59 on PR 66's TRACE) has a plain count equal to
the header's. So a row is safe to report as UNPARSED whenever it matches neither count, and
that rule costs nothing today.

Fix: report such a row UNPARSED ("its cells do not match the header"), and add a test.

**M2. A stale compiled file was committed: `scripts/__pycache__/trace-quote-check.cpython-313.pyc`
(82afabe), with no `.gitignore` rule.**

It is compiled from the pre-fold script (its header records source size 10,292; the
script is now 13,112). The test sets `dont_write_bytecode`. Any other import does rewrite
it, though, and leaves a tracked file modified: during this review, a `python3 -I`
importlib load did exactly that, and I restored it.

A modified tracked file then:
- makes the next build-script re-run stamp `-dirty`;
- gets swept into `git commit -a`.

Fix: `git rm --cached` it, and add `__pycache__/` to `.gitignore`.

**M3. The `owed-to-build` record is described as existing, but no such line exists yet.**

The plan header says "from 2026-10-06 on (… starting with spec PR 64's items): one
`design/FOLLOWUPS.md` line per numbered build-impact item, with status `owed-to-build`".
CLAUDE.md says the same.

At f38be59, which includes PR 67's FOLLOWUPS additions, and on PR 66, `owed-to-build`
occurs **0** times. PR 67's items are one `Status: open` entry
(`mr-jf8-build-spec-items`). Meanwhile `spec-pr67-build-impact.md` L46 says "Each
numbered item is tracked by the fix-list thread as an `owed-to-build` FOLLOWUPS line".

Separately, CLAUDE.md's "from spec PR 58 on, the spec thread's numbered build-impact note
for that PR" omits the plan's "so far" list. Spec PR 59 ("journeys round 7 wrong keys")
has no note.

Fix:
- Say "is to carry (none yet; the fix-list thread adds them)", or land the lines.
- Copy the "PRs 58, 63, 64, 65 and 67 so far" qualifier into CLAUDE.md.

**M4. The README's `-dirty` gloss promises more than mr-gui gives, and slightly more than
mr-cli gives.**

"`-dirty` after the hash means it was built from a tree with uncommitted changes …
`mr-gui --version` does the same." mr-gui watches no sources, by design. So after a clean
build, an edit to `crates/mr-gui/src` or `crates/refugium-view/src` followed by a rebuild
or a `cargo install --path` prints the clean hash.

mr-cli watches only `Cargo.*` and `src` of mr-cli and mr-codec. `vendor/` and
`.cargo/config.toml` edits likewise stay clean.

Absence of `-dirty` does not mean clean. For release binaries (Nix, `(unknown)`) and
`cargo install --git` (always clean) this does not matter.

Fix: one clause in the README, for example: "mr-gui's `-dirty` is as of the last commit
or checkout".

## Nit

- **N1.** Both `audit_a_version_line_matches_this_checkout` tests still compare against
  `git rev-parse --short=8 HEAD`. Where 8 digits are ambiguous, git prints 9 or more, and
  the test fails against a correct 8-digit stamp. Use `rev-parse HEAD` and take `[..8]`,
  as build.rs now does.
- **N2.** When the first build's `stamp()` returns `None` (git missing for a moment,
  `safe.directory`, or the crate first built before its repo existed), it emits no git
  `rerun-if-changed`. The stamp then stays `unknown` until build.rs changes or a
  `cargo clean`, and the matches-this-checkout test then fails.

  Seen in the harness: after the vendored copy was moved to `crates/mr-cli` and committed,
  the same target dir still printed `unknown`; a fresh target dir stamped the commit. This
  is rare, so a comment suffices.
- **N3.** Watching the `refs/heads` directory re-runs the build script on any branch create
  or delete, on `git gc`/`pack-refs`, and on a commit in a *sibling worktree on another
  branch* (all seen in the harness). For mr-gui that means a Slint recompile plus an mr-gui
  recompile. The trade is acceptable for the M1 fix. Watching only the current branch's
  loose ref plus `packed-refs` and `logs/HEAD` would cover the same moves; the
  `update-ref` of a packed branch is logged in HEAD's reflog.
- **N4.** The test doc comments (`version_stamp.rs`, mr-gui `tests/version.rs`) still gloss
  `(unknown)` as "no git checkout … or no `git` on the PATH". The README now adds "or git
  refused it".
- **N5.**
  - No test covers the unbalanced-backtick fallback (M1) or nested quote marks (I1).
  - `--write-allowlist` exits 0 without printing UNPARSED rows. A re-take can therefore
    hide an unreadable row until the next plain run.
  - f38be59's message says "187 entries"; the file has 188.
