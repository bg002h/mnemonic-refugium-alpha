# Author report: FIX document for mr's read-only stdout gap

Branch `fix/mr-output-sink-read-only`, base e11223395d9302a7e0d79ddd10da53360b10ac3b. Head of the
document and gate commit: 7ce84883 (this report is the commit after it).
Files: `design/FIX_mr_output_sink_read_only.md`, `scripts/mr-output-sink-ro-fix-gate.sh`, and its
entry in `ci/code-docs-exempt.txt`. No production code is committed (the code, rows and TRACE row
are `diff` blocks inside the document).

## Gate result (one run of every stage, logged under /scratch/cache/mr-ro-gate-logs)

Last lines of `scripts/mr-output-sink-ro-fix-gate.sh text red green plants suite lints self-test`:

```
   plant P1: read_only_stdout_exits_1_with_the_line FAILS ( left: Some(0)  right: Some(1) )
   plant P2: no_access_mode_stdout_exits_1_with_the_line FAILS ( left: Some(0)  right: Some(1) )
   plant P3: read_write_stdout_keeps_the_output_and_exits_0 FAILS ( left: Some(1)  right: Some(0) )
plants: PASS
   suite (a): exactly the listed rows fail: m13a_fold_r5::m13a_fold_r5_single_writer_source_scan
   suite (m): after the first changed block alone only m13a_fold_r5_single_writer_scan_bites fails
     Summary [ 157.606s] 3430 tests run: 3430 passed, 33 skipped
suite: PASS
code-docs check: ok (478 files scanned, 2875 docs files)
   cargo doc (-D warnings): ok
   cargo fmt --all --check: ok
   cargo clippy -D warnings: ok
lints: PASS
self-test: PASS (the gate went red on the broken row)
exit 0
```

RED rows on the base (as printed): `read_only_stdout_exits_1_with_the_line` and
`no_access_mode_stdout_exits_1_with_the_line` each `1 test run: 0 passed, 1 failed`, `left:
Some(0)`, `right: Some(1)`; `read_write_stdout_keeps_the_output_and_exits_0` passes on the base
(guard) and with the fix. Green: all three `1 passed`.

## Case table (run on both builds by the gate; the document holds the exact output)

| case | base | fixed |
|---|---|---|
| closed reader | 0 | 0 |
| `>/dev/full` | 1, os error 28 line | same |
| `1</dev/null` (procedure, `--help`, `--version`) | 0, nothing | 1, `mr: cannot write the output: Bad file descriptor (os error 9)` |
| access mode 3 | 0, nothing | 1, same line |
| `1<>file` | 0, output kept | same |
| failing verb on read-only stdout | 2, no line | same |
| `vectors --out DIR` on read-only stdout | 0 | 0 |
| `>&-` | 0 | 0 |

## Found while building

- Tests that change (found by the whole-suite RED run): one row, `m13a_fold_r5::
  m13a_fold_r5_single_writer_source_scan`, fails under the code alone (the scan bans `libc` in
  `out.rs`). Fixing the scan makes `m13a_fold_r5_single_writer_scan_bites` fail until its `libc::`
  entry is changed; both are in the document as `changed` blocks and the gate checks the order.
- Plant P4 (`fl >= 0 &&` dropped) SURVIVES: the three rows pass and `mr procedure >&-` still exits
  0, because std reopens a closed fd 1 as `/dev/null` before `main`. Run by hand in the gate
  worktree, recorded in the document; it is not in the gate (which requires each plant to fail).
- The probe lives in `Sink::raw`; no separate clap branch is needed in mr (`--help` and
  `--version` already write through `Sink::stdout`), unlike ms.
- TRACE row added (spec L27391-27393 already states the rule; no spec delta). `trace-quote-check`
  and `trace-runs-check` show 0 new.

## STOPs and proposals (all in section 14 of the document)

No STOP on a word or exit code. P-1 (proposed): CHANGELOG sentence, not applied (mr's last fix
touched neither CHANGELOG nor version). P-2: the code adds `fl >= 0 &&` to the brief's "exactly
`!matches!(...)`" test, as ms's landed probe has it; P4 shows no row distinguishes it on Linux;
coordinator may drop it. P-3: a test-only exception letting `out.rs` name `libc` and `libc::` in
the single-writer scan is my choice, not in the ruling; confirm.

## Not run

macOS, Windows, musl legs, the other CI jobs (doc-flag lint, mutation self-tests, regtest, vendor
freshness), `cargo test --doc`, the toolkit manual job (no delta). Document section 13 lists what
CI on the PR must show. FOLLOWUPS entry not on master: the document prints it verbatim and says the
build adds it (or flips its Status) in its design commit. The `fl >= 0` P-2 and the scan exception
P-3 are open for the reviewer. `git rev-parse origin/master` checked after the push (below).

0 Critical, 0 Important, 3 Minor (P-1, P-2, P-3)
