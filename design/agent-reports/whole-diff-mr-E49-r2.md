**E49 review r2 (Sonnet, Minor/Nit re-check): GREEN (0C, 0I, 0M, 0N)**

(Persisted verbatim by the build thread.)

Fold `936a015..a071984` at HEAD a071984. I made no edits and no commits.

**Findings**
- **M1: resolved.**
  - SPEC_ERRATA E49 now has "Status at `200b209`: folded", and the file has a header note.
  - The status text is accurate: spec PR 22 at head `94d3854`, merged at `24472a5` and into the build branch at `ff4d1e7`. The build was RED `0f9402d` then GREEN `117d03e`, and `200b209` is the r1 fold.
  - Every SHA it cites resolves to a commit (`git cat-file -t`): 200b209, 94d3854, ff4d1e7, 117d03e, 0f9402d, 24472a5, bb1c05b and 936a015. The cited reports `FOLD-e49.md` and `whole-diff-mr-E49-r1.md` exist in `design/agent-reports/`.
- **M2: resolved.**
  - `m11_address_open_refusal_slot0_paths` now uses a new `has_line` helper that asserts one whole trimmed output line. It covers the middle "(a marked row qualifies only if it does), or to a card on which @0 fills no seat;" clause that was unpinned.
  - The new row `m11_address_open_refusal_slot0_paths_several_keys` uses the 2-of-2 template `wsh(or_d(multi(2,@0,@1),and_v(v:pkh(@2),after(1260000))))`. It asserts "@0, @1" in all three `<keys>` positions, plus "rows that qualify: 2".
  - The spec quote is at `94d3854` L10226. Line 10226 starts "if you are migrating: this row locked or switched off the path of" and `<keys>` sits on the next line, so the TRACE quote is verbatim modulo line wrap. The existing row already quoted it this way.
  - The asserted line matches `handout.rs::migrating_lines` word for word: `{k}` appears three times, the "(a marked row qualifies only if it does)" clause and the "`mr current --slot <it>`" tail are present, and a path's keys render via `keys_text`.
  - The template is admitted: the new row passed, with exit code 1 and the line present, so the refusal fired.
- **N2: resolved.**
  - The FOLLOWUPS `mr-spec-errata-e49` Status now has the `ff4d1e7` merge, "(5) (spec (e))", and the `200b209` fold.
- **TRACE count: confirmed.**
  - I parsed 8-column rows with `\|` escapes handled and RETIRED rows excluded. HEAD gives M11 = 230 and Total = 1,613, with Kind counts P 376, A 367, O 321, V 192, W 66, D 95, F 196.
  - At `936a015` the same parse gives M11 = 229 and Total = 1,612 (O 320), so the delta is exactly +1 O row in M11.
  - The M11 row (P 43, A 9, O 73) and the Total row (O 321) in the table are consistent with that.
  - The new row name appears twice in TRACE, once in the table row and once in the build-log text. I did not see a duplicated row name.

**New findings:** none. The fold changed only test code and docs; the status text and cross-references are consistent.

**Commands and counts** (logs in `/home/claude/scratch-e49-r2/`)
- `CARGO_INCREMENTAL=0 cargo test --locked --workspace --no-fail-fast`, run once: 98 `test result:` lines, **1,680 passed, 0 failed, 29 ignored**.
- By exact name in the captured log: **2 of 2**.
  - `m11_address_open_refusal_slot0_paths ... ok`
  - `m11_address_open_refusal_slot0_paths_several_keys ... ok`
- `cargo fmt --check`: ok.
- `CARGO_INCREMENTAL=0 cargo clippy --locked --all-targets -- -D warnings`: exit 0.
- No `--release`, nothing under /tmp.
