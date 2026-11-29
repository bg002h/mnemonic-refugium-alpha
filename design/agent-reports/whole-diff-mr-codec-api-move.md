wd-move: 0C/0I/3M/0N

# Whole-diff review, mr-codec API build, slice "move"

Reviewer: Opus, medium effort. Scope: P2 (14baad8b), B4 (b7aef4c6), B5 (a8f39a97), C1 (32ecf6bd), with
`scripts/api-move-check.py` and `design/mr-codec-api/moves.tsv`, plus Appendix P reachability. Head
ba1d2bf0, base 030b2747. Read-only. Mutations ran on a scratch clone at
`/scratch/code/shibboleth/review-apibuild-move-copy` with target
`/scratch/code/shibboleth/review-apibuild-move-target`; both have since been removed.

## Verdict

The move is pure, every item is where `moves.tsv` puts it, and every sampled item's review history is
reachable. P2, B4 and B5 are exactly what the spec specifies. I found no C and no I.

## Checks run

1. **P2 vs spec 5.3.** All three helpers match the spec text exactly. The join puts CLI text first,
   because `src` is walked before `app` and `push_str` keeps that order. m12's `dir.join("../../mr-codec/src/app")`
   resolves correctly from `crates/mr-cli/src`. Every assertion is unchanged.
2. **B4 vs stub.** `Stream`, `Printed` and `Report::printed` differ from `lib_stub.rs` (L84 on) only by
   rustfmt. `ReportWrite::write` prints in the old order (seed prints through `secret_line`, then notes,
   warnings, stdout, trailer) through the same `Sink` calls. Building `Sink::stdout()` first has no side
   effect (`out.rs` L40). The `main.rs` `use` line matches spec 4.3.
3. **B5 vs spec 5.4.** It changes exactly the four `#[cfg(test)]` lines the spec names, and nothing else.
4. **C1, the checker.** `api-move-check.py 32ecf6bd` prints `ok (23686 lines moved, in order)`.
   `--self-test` prints `ok (1 pass case, 15 fail cases)`. The R-VIS (8), R-DOC (4) and R-LINT (1) lines
   in the commit message match spec 5.5. `app/mod.rs` and the three `lib.rs` lines match spec 5.5, and
   the remnant headers match R-MOD.
5. **C1, placement vs moves.tsv (not checked by api-move-check).** I ran the `refugium-api-items` tool
   over every origin file at C1 and compared each file's items with `moves.tsv`: 501 rows move and 102
   stay. Every difference is expected: the items B1 to B4 added (twin `impl`s, `run_args`, `Stream`,
   `Printed`, `impl Report`, `ReportWrite`), the submodule `mod` lines, the B1 renames, and the
   `@335`/`@351` labels. No item is misplaced.
6. **R-PATH hazards.** At C1 no `crate::<moved-module>::` path in `app/` is left unrewritten, and no
   string literal contains `crate::app::`. No name used as `crate::app::{export,handout,root}::X` also
   exists in `mr_codec::{export,handout,root}`.
7. **Crate-dependent macros in moved code.** The only one is `env!("CARGO_PKG_VERSION")` at
   `app/create.rs:4924` (see M2). There are no `file!`, `module_path!`, `include_*` or `option_env!`.
8. **Randomness.** There is no RNG, salt, nonce or clock read in `app/` or `lib.rs`. The `HashSet`s in
   `app/common.rs` are moved, unchanged lookup sets.
9. **Moved unit tests (P.3).** All five are present under `crates/mr-codec/src/app/...`.

## False PASS: mutations run

- **api-move-check, M1:** one word changed in a moved doc line of `app/common.rs` ("warning: " to
  "warn: "), squashed into C1. Result: `FAIL (2 problems)`, naming the line. Caught.
- **api-move-check, M2:** R-PATH not applied to one line
  (`crate::app::common::public_text` to `crate::common::public_text` in `app/keys.rs`). Result:
  `ok`. The checker cannot see this (M1 below). Here the compiler would refuse it.
- **P2 helpers:** the `app` root removed from all three `sources()` helpers at head. Result:
  `m12_fold_usage_error_closed_list`, `m13a_fold_r4_single_writer_source_scan` and
  `m13a_fold_r5_single_writer_source_scan` all FAIL (4 tests run: 1 passed, 3 failed; the passing one
  is `scan_bites`, as expected). The scans do read the moved code.

## Appendix P reachability

I picked 10 of the 501 P.2 rows with `shuf -n 10 --random-source=<(yes 20261019)` (seed 20261019):
#39 `run_mapped`, #53 `impl Compared`, #47 `remint_inputs`, #17 `template_after`, #332 `order_tree`,
#371 `letter_reuse`, #43 `seat_check_step`, #41 `MoreBuilt`, #133 `impl KeyArgs`, #12 `slots_lines`.

- **`git log -L`.** For all 10 rows, `git log -L` over the row's range at f8f8b786 gives exactly the
  row's commit list.
- **Reports exist.** All 10 rows' reports (118 in all) exist under `design/agent-reports/`. Most name
  one of the row's commits directly.
- **Range-only rows.** Three rows reach their reports only by commit range. I checked each range by
  ancestry:
  - #17: `whole-diff-mr-M13a.md` covers `2f793a1..30767ad`, which holds 3f8d8421.
  - #332 and #41: `whole-diff-mr-fold-I-final-A/B.md` give base `11b3cdde` and head `214ea649`, which
    hold d15766e5 and 412b596c.
- **`git blame -C -C` at head (spec 6.4).** For all 10 items, blame names pre-move commits. The only
  lines blamed to C1 are R-PATH-rewritten lines in `impl KeyRequest` (`crate::app::keys::read*`), plus
  three short argument lines next to them that blame's `-C` heuristic attributes to the same commit.

## Findings

- **M1 [build]** `scripts/api-move-check.py` `norm()` maps `crate::app::` to `crate::` on both sides,
  so it cannot tell whether R-PATH was applied. A missed rewrite of `crate::export::X`, `crate::handout::X`
  or `crate::root::X` would pass the checker and could compile against `mr_codec::{export,handout,root}`.
  No such miss or name collision exists at C1 (checks 6 and M2), but the docstring's "checks all of it
  but the compiler's part" overstates its coverage.
- **M2 [build]** `app/create.rs:4924` `release: env!("CARGO_PKG_VERSION")` now reads mr-codec's
  version rather than mr-cli's. The output is identical today, because both use `version.workspace = true`.
  If the crate versions are ever split, the kit notes' "`mr` {release}" line would change silently.
- **M3 [build]** `api-move-check.py` `hunks()` treats any `---`/`+++` line as a file header, so a
  moved line beginning `-- ` or `++ ` at column 0 would send the rest of that file's hunks to a bogus
  file and skip checking them. C1 has no such line (grepped).

No C or I.
