# Whole-diff review: process audit Part 2 (items A-D), r4

Reviewer: Opus, r4

Scope:
- mnemonic-refugium `ee69202..861f84d` (whole diff, with master c7be00c merged in), focusing
  on the r3 fold 861f84d.
- refugium-wallet `origin/main..f92a9ed`, read only. Not built.

C/I/M/N: 0 Critical / 0 Important / 0 Minor / 0 Nit (new). r3's M1, N1 and N2 still stand
as written and were not to be folded.

## r3 findings: status

| r3 | Status at r4 |
|---|---|
| I1 the first-phrase second reading hides stale tails | **Fixed.** `MIN_FIRST_PHRASE` and the second reading are gone. `cell_quotes` returns the one whole quote, and `check` tests only that quote. The test for the unused shape is replaced by `test_text_after_an_inner_quote_mark_is_checked`, which fails a row when only the text after an inner quote mark changes. No docstring, plan or CLAUDE.md text still describes a second reading. |
| M1, N1, N2 | Unchanged, as the owner asked. |

### r3's demonstration, re-run

On a copy of the spec, with these two edits:
- L21929 `"skipped: slot <s> of` → `"dropped: slot <s> from`
- L12284 `"<m> mk1 plates and the (0, 0) md1` → `"<m> plates with no md1`

`trace-quote-check.py --spec <copy>` now reports:

```
NEW: TRACE L7093 pr44_export_skip_line_stdout_stderr: not in the spec: "epochs, on stdout and as a warning on stderr: \"skipped: slot <s> of"
NEW: TRACE L7328 pr43_upgrade_bag_label_names_md1: not in the spec: "one, and, on an upgrade run, \"<m> mk1 plates and the (0, 0) md1"
... (190 pieces: 2 new, 188 allowlisted); 0 stale allowlist entries; 0 unparsed
```

It exits 1. At r3 the same edits gave 0 new and exit 0.

## Regression check: removing the second reading

- Against the real spec, the counts match r3 exactly: 3,092 rows, 2,579 quoted, 513
  uncited, 186 rows / 188 pieces missing, all allowlisted, 0 new, 0 stale, 0 unparsed. So
  no row now misses that passed before. That agrees with r3's finding that no row relied
  on the first phrase alone.
- **No new crash path.** `check` reads `row.quotes[0]` only after the guard
  `any(piece(q) for q in row.quotes)`. That guard needs a non-empty list. A quote whose
  normalised form is empty still goes to unparsed or uncited, as before.
- The miss reporting splits the same single quote, so the reported piece and the tested
  quote can't disagree.

## Sweep of the rest of the diff

- **`trace.yml`**
  - Its path filters cover the TRACE, the spec, all three script files and the workflow
    itself.
  - Running Python without `-B` in CI is harmless, because `__pycache__/` is ignored.
- **`mr-cli/build.rs`**, `main.rs` version string: unchanged since r3. Its fallbacks lead
  to `unknown`, and it watches only paths that exist.
- **refugium-wallet `mr-gui/build.rs` and `args.rs`**
  - These are unchanged since r3.
  - The build script now prints its own `rerun-if-changed` lines, which turns off Cargo's
    default of re-running on any change in the package. The `.slint` inputs still trigger
    a rebuild, because `slint_build::compile` prints its own `rerun-if-changed` for the
    files it reads.
  - The comment in the build script states that sources are not watched for `-dirty`.

Nothing Critical or Important found.

## What I ran

- `python3 -B scripts/test_trace_quote_check.py`: 22 tests, OK.
- `python3 -B scripts/trace-quote-check.py`: exit 0, with the counts above.
- The r3 demonstration on a scratch copy of the spec: 2 NEW (L7093, L7328), exit 1.
- `cargo test --locked -p mr-cli --test cli_tests -- version_stamp`: 3/3 pass.
- `git status` is clean after every run, and no `__pycache__` was left.
