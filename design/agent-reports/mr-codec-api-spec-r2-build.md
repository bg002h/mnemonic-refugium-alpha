r2-build: 0C/3I/2M/1N

# mr-codec API spec, review r2, slice `build` (sections 4 and 5)

Reviewer: independent adversarial review (Opus, medium), read-only, in
`/scratch/code/shibboleth/mr-spec-codec-api` at `7e9e9391` (base `f8f8b786`).
r1 fold authors: Opus medium (8516fbdb, 56ece33b).

**The answer for this slice:** yes, with three text fixes. Every step can be
built in order, each commit green, and no step changes `mr`'s output, exit
codes or stdin/tty behaviour. I measured the claims below; I did not take
them on trust. Three Importants remain. B2 quotes a site in a form the source
does not hold, and the spec's own rule makes that a STOP. The regtest gate
names a Core this machine does not have, though one printed command fetches
it. B4 deletes two rule references, against Brian's "rule refs kept".

## r1 build C/I: each really fixed?

| r1 | Fixed? | Evidence |
|---|---|---|
| I-1 gate toolchain | yes | §5.8 pins the PATH and gives the version check; `cargo +1.85.0` caveat; `--no-fail-fast`; CI on the head before draft |
| I-2 `clone_on_copy` | yes | §4.1 / `cli_stub.rs` use `*f`; pinned clippy is clean at fd21864f (below) |
| I-3 five doc links | yes | B1 step 4; pinned `cargo doc -D warnings` is clean at fd21864f |
| I-4 R-PATH reflow | yes | B1 step 5 plus R-FMT; my rerun of `api-move-apply.py` gives no reflow, and the move check is ok |
| I-5 `ScriptedIo` fields | yes | `said` / `terminal_out`; the P5 and P6 gates pass with `app/io.rs` scanned |
| I-6 P5 RED commit | yes | §5.6 makes P5 one commit, with the RED output in its message |
| I-7 line numbers | mostly | "Finding a site" was added, but see I-1 below, a quote it does not cover |

## Probes (machine checks, pinned 1.85.0, own target dir, all removed after)

- **C1 reproduced byte-for-byte.** I made a fresh worktree at the replay's
  B5 (`301d16b3`) and overlaid the spec branch's `design/` and `scripts/`
  (`7e9e9391`, standing in for the merge). From there I ran P0 step 2:
  `api-items` built, `moves.tsv: ok` and `provenance: ok`. Then I ran
  `python3 scripts/api-move-apply.py`, which exited 0 after 2m58s. It
  printed exactly §5.5's list: `moved 231 items of the split files and 15
  whole files; 8 R-VIS, 4 R-DOC, 1 R-LINT`, the same 8 R-VIS, 4 R-DOC and
  R-LINT lines, and 25 `R-USE … dropped` lines. Against the replay's C1
  `c6f5a94a`, `git diff --stat c6f5a94a HEAD -- crates` is empty.
  `api-move-check.py HEAD` printed `api-move-check: ok (23650 lines moved,
  in order)`.
- **The P5/P6 re-replay is green.** I tested my worktree with `crates/`
  equal to `fd21864f`, checked by `git diff --quiet`. `cargo fmt --all
  --check` gave 0. `cargo clippy --locked --workspace --all-targets
  --all-features -- -D warnings` gave 0. `RUSTDOCFLAGS="-D warnings" cargo doc
  … --document-private-items` gave 0. The doc tests of `-p mr-codec` gave 3
  passed (T12's `compile` and `compile fail`, plus `coin_type`). Nextest with
  `test(/^api::/) | test(/^api_parity::/)` gave `21 tests run: 21 passed`.
  The golden run, `run.sh <baseline f8f8b786> 'all()' 15525`, gave
  `4228 tests run: 4228 passed`, `mr runs: 15557; compared: 15534;
  differ: 0; not compared: 23`. All of these match §5.8's counts. The
  replay's own P5b/P6b gate logs, in the scratchpad, are green with the same
  counts.
- **Regtest, never run by the replay, passes at P6.**
  `bash ci/regtest/get-core.sh <dir>` fetched Core 31.1 on this machine, and
  the pin checked (`OK`). `scripts/regtest-spend/run.sh <that bin>` on
  `fd21864f` gave `31 tests run: 31 passed`.
- **Release build.** `RUSTFLAGS="-D warnings" cargo check --release
  --locked -p mr-cli -p mr-codec` at `fd21864f` is clean, so B5's
  `cfg(any(test, debug_assertions))` hooks leave the shipped
  `cargo install` build compiling.
- **The spec's printed text equals the replay's code.** §4.2's `TerminalIo`
  equals `terminal.rs` at B2 and at P6. §4.3's `impl ReportWrite` is in
  B4's `common.rs`. §4.1's wrapper text equals the replay's `wrappers.rs`.
  The stub's `api` module (dedented, `stub::`→`crate::`) equals P5's
  `api.rs` up to rustfmt reflow. P5's `run_args` equals §4.3.
- **B1's rename counts.** I counted words over the moving items' code lines
  at the base, strings and trailing comments excluded: CreateArgs 30,
  VerifyArgs 4, ExportArgs 1, AddressArgs 1, SeedArgs 4, KeyArgs 2,
  SeatCheckArgs, TipArgs and GuardArgs 1 each, all as B1 step 3 says. No twin
  name occurs inside a string or a trailing comment of a moving code line, so
  a naive word rename changes no printed text.
- **Quoted sites.** I checked every backticked quote of 18 characters or more
  in §4–§5 against the trees at the base, B1, B2, B3 and B4. Only one
  "before" text is absent literally and present once whitespace is ignored
  (I-1).
- **Behaviour.** `main`'s report is `Report::default()` immediately before
  `run`, so P5's `*r = o.report` drops nothing. The API's `drop_usage_quiet`
  takes `usage_quiet`, so `main`'s second call is a no-op. The in-process
  `pr41_*` tests still run the verb on their own thread, so the thread-local
  hooks still reach it. `TerminalIo` calls the same `common::ask*`,
  `out::Sink` and `out::stdout_is_terminal`. A per-line
  `Sink::stderr()` in place of rootrun's shared `e` differs only after a
  failed stderr write, and both versions write nothing then. There is one
  mint site (`create.rs` L3862), so chain runs also record the card. The heir
  code has a single definition of each of the four `pub(crate)` items, and
  no moved code is behind a `cfg(unix|windows)`.

## Important

### I-1 [fold] B2 step 3 quotes rootrun's fingerprint statement as one line; the source has it over ten, so "Finding a site" makes it a STOP

Location: §5.4 B2 step 3 (spec L887-L890); §5 *Finding a site* (L655-L659);
§12.

Failure: the step says the statement
`e.line(format_args!("{}", text::root_fingerprint_line(n, &fp.to_string(), &network.to_string(), base(coin(network)))));`
becomes `io.stderr_line(…)`. In `crates/mr-cli/src/create/rootrun.rs`, at
the base and at B1, rustfmt has that statement across L254-L262
(`e.line(format_args!(` / `"{}",` / `text::root_fingerprint_line(` / `n,` …).
The quoted text occurs 0 times. With whitespace ignored, it occurs once (my
scan of every quote in §4–§5 found no other such case). *Finding a site*
says "a quoted text that is not found exactly once where the step says is
the STOP", and §12 repeats it. A literal implementer stops at B2. One who
does not has had to decide how to match, which is the judgement the spec
exists to remove.

Fix text (§5 *Finding a site*, append): "A quoted text is matched with all
whitespace, line breaks included, removed from both it and the source
(rustfmt wraps long statements: B2 step 3's
`e.line(format_args!("{}", text::root_fingerprint_line(…)));` is ten lines
in `rootrun.rs`); found exactly once that way is found."

### I-2 [fold] The P4/P6 regtest gate names "Brian's machine with such a Core", which this machine is not, and does not print the command that fetches one

Location: §5.8 (L1068-L1071); §11 (L1525-L1526, "this machine has Core 25").

Failure: at P4's close the gate requires `scripts/regtest-spend/run.sh
<core-bin-dir>` "with a Core of version 26 or later (Brian's machine with
such a Core, or CI's regtest job)". The machine's `bitcoind` is "Bitcoin
Satellite v0.2.4" (Core 25), which §11 itself says fails 29 of 31 rows. So
the only working option as written is CI, and the spec allows a push only
"before the build leaves draft". The implementer has two choices the spec
leaves open: push mid-build to `ci/**` and wait, or STOP. Either way the
P4 gate cannot be run as printed. Yet the repo's own CI recipe works here.
`bin=$(bash ci/regtest/get-core.sh /scratch/code/shibboleth/review-api-r2-build-core)`
fetched Core 31.1, and `get-core.sh` checks its SHA-256 pin, which passed.
With it, `run.sh "$bin"` passed 31/31 on the P6 tree.

Fix text (§5.8, replace "with a Core of version 26 or later (Brian's
machine with such a Core, or CI's `regtest` job; a Core 25 fails 29 of its
31 rows on their version check, whatever the build)" with): "on the Core CI
pins, fetched and SHA-256-checked by CI's own script:
`bin=$(bash ci/regtest/get-core.sh /scratch/code/shibboleth/mr-build-core) && bash scripts/regtest-spend/run.sh "$bin"`,
which must print `31 tests run: 31 passed` (the machine's own `bitcoind` is
Core 25, which fails 29 of the 31 rows on their version check). A failed
fetch is a STOP." In §11, replace "Not run: the regtest rows on a Core of 26
or later (this machine has Core 25)" with the r2 result: 31/31 passed on
fd21864f with Core 31.1 from `get-core.sh`.

### I-3 [pre-existing] B4 deletes two rule references from `Report::write`'s doc comment, against Brian's "rule refs kept"

Location: §5.4 B4 ("`fn write` and its doc comment removed"); §4.3's
`ReportWrite` doc text (L615-L621); `scripts/api-stub/lib_stub.rs` L105-L107
(`Report::printed`'s doc, normative per §3).

Failure: the base doc of `Report::write` (`common.rs` L937-L944) carries
four references: "review M11 r2 N-n-2" (why the seed prints come first),
"n-5", "E45", and "review M13a r5" (every other line is the verb's own text,
printed as it is). B4 removes that comment. Its replacements keep n-5 and
E45 (in `ReportWrite::write`) but drop M11 r2 N-n-2 and M13a r5. `printed()`
now holds the order and says only "in its fixed order". So the code that
fixes the seed-prints-first order loses the rule reference that justifies
it, inside an item (`impl Report`) that then moves. That breaks a settled
ruling (Provenance: "rule refs kept"). The r1 fold record lists it as an
observation but did not fix it.

Fix text: in `lib_stub.rs`, `printed()`'s doc becomes
"/// B4: every line `Report::write` prints, in its fixed order whatever
order they were added in: the seed prints (so the \"seed n read as\" lines
always come first, review M11 r2 N-n-2), the notes, the warnings (each
`warning: …`), the stdout lines, the trailer." In §4.3, `ReportWrite::write`'s
doc gains, after its E45 sentence: "The seed prints go to the seed-print
channel; every other line is the verb's own text, printed as it is
(`crate::out`; review M13a r5)." Then rerun `api-stub-check.sh`.

## Minor

- M-1 [pre-existing] §5.8: the local gate omits two CI settings. One is the
  `test` job's env `RUSTFLAGS="-D warnings"` (ci.yml top-level `env`). The
  other is `MR_REQUIRE_SHELLS=fish,zsh` (the linux leg), without which a
  printed-call shell row skips when a shell is missing. This fails closed:
  CI green on the head is required before draft. Two conditions must both
  hold to reach it: a rustc warning that clippy does not report, or a shell
  missing on the build machine (both are present here).
- M-2 [pre-existing] B5 changes only the four `cfg` lines, so `export.rs`'s
  comment above `TEST_MEMBER_SKIPS` still says "`cfg(test)` only". That is
  false after B5 and moves into `app/export.rs` at C1. This is text only,
  with no behaviour change.

## Nit

- N-1 [pre-existing] The stubs' doc comments carry step labels that are not
  the spec's numbering ("B1-2: moves every field…", "B1-3", "B2-5"). B1/B2
  copy them verbatim into `mr-cli` and `request.rs`.

## Re-grade of r1 deferred minors whose text the fold changed

The touched build-slice items are build M-1 (§5.8 rewritten), build M-2
(§5.8), build M-3 (B2 now lists the dropped imports), and build M-4/api N-2
(parentage `min_lead`, B1 step 3's clause). Build M-5 is covered by R-VIS and
§5.5's printed list. None is now C or I. M-2's regtest cadence is still
Minor, and the rows now pass at P6 (probe above). The new runnability defect
is I-2. M-3's import list matches the replay's B2 diff exactly.

## Design concern (ungraded)

- `moves.tsv` and every site here are pinned to `f8f8b786`. Any `crates/`
  merge to master before this build (e.g. a fold J build) STOPs P0 step 1 and
  means regenerating the move table, which is a scheduling dependency to
  hold.
