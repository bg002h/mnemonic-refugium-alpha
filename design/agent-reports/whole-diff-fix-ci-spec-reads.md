# Whole-diff review: PR #105 fix/ci-spec-reads

Scope: `git diff origin/master...HEAD` (bf2f5bad ci.yml, 95ccab13 build report). One question: after this PR, can a change confined to `design/agent-reports/**` or `design/FOLLOWUPS.md` alter the result of any ci.yml job?

**Answer: No.** 0 Critical / 0 Important / 0 Minor / 2 Nit.

## What each ci.yml job executes, and what it reads

| Job | Executes | Reads of agent-reports / FOLLOWUPS |
| --- | --- | --- |
| test (linux, windows), test-macos | `cargo nextest run --all-targets --all-features`, `cargo test --doc` | none (below) |
| clippy, doc | compile all targets / rustdoc | none: no `include_str!`/`include_bytes!` of any design or .md file (the only `include_str!`s are `tests/all.rs` reading itself) |
| fmt | `cargo fmt --check` | `.rs` only |
| vendor-freshness | `ci/repro/vendor-freshness.sh` (+ inline python on vendor/upstream dirs) | none (grep for design/.md/agent/FOLLOW: no hits) |
| regtest | `ci/regtest/get-core.sh`, `scripts/regtest-spend/run.sh` (nextest on m14) | none |

Test-code reads, checked by `git grep` over `crates/` for path literals, `read_dir` walks, `CARGO_MANIFEST_DIR/../..` roots and `git` invocations:
- Fixed design reads: `design/SPEC_refugium_mr1.md` (fh_items.rs:521, fi10_pointer.rs:57, fi2_scan.rs:324, fj1_proc.rs:61, fj2_common/mod.rs:1624) and `design/TRACE_mr_v0_1.md` (fi2_scan.rs:325). Both still trigger CI.
- Directory walks from the repo root (fi2_scan.rs, fi10_pointer.rs, m9_tip.rs, m3_render.rs, m6_payload.rs, m1_scaffold.rs) descend only into `crates/*/{src,tests}`, `vendor/`, `Cargo.toml`/`Cargo.lock`. None walks `design/`.
- All `agent-reports`/`FOLLOWUPS` hits in `crates/` are comments.
- `git`: `crates/mr-cli/build.rs` (`rev-parse HEAD`, `status --porcelain --untracked-files=no`) and `version_stamp.rs` (`rev-parse HEAD`). A report-only commit changes HEAD, but the test compares the stamp with the same HEAD, and a CI checkout is clean, so the result is unchanged.
- insta snapshots live in `crates/mr-cli/tests/snapshots`; none references design paths.
- `scripts/api-provenance.py` (the only code reader of `design/agent-reports`) is run by no workflow; confirmed: no ci.yml step names it or any `scripts/*.py`.
- `scripts/trace-quote-check.py` is not run by ci.yml (only trace.yml), and reads TRACE and SPEC only.

## Filters

- push and pull_request carry the identical list `['design/agent-reports/**', 'design/FOLLOWUPS.md']`. `**` covers nested dirs (`journeys-r7/`, `journeys-r8/`).
- A docs-only PR touching any other design file (e.g. the spec, TRACE, a PLAN) or any other `.md` now triggers CI: paths-ignore skips only when every changed file matches, and those files match neither pattern. Yes, as intended.
- trace.yml: not in the diff; its `paths:` trigger is independent of ci.yml, and ci.yml still does not run the quote check, so trace.yml is still needed and unaffected.

## Comment accuracy (ci.yml:18-19)

Accurate in substance: the ignored paths are read by no CI-executed code, and tests do read design/ files at run time.

## Nits

- N-1: ci.yml:19 "other design/ and *.md files": the only files tests read are `design/SPEC_refugium_mr1.md` and `design/TRACE_mr_v0_1.md`; no non-design `.md` is read. Harmless as the reason for dropping `**/*.md`, but slightly overstated.
- N-2: trace.yml:7-8 still says it is "Its own workflow because ci.yml ignores `design/**` and `**/*.md`", stale after this PR (the separate workflow is still needed, as ci.yml does not run the quote check).
