r1-build: 0C/7I/5M/1N

# mr-codec API spec, review r1, slice `build` (sections 4 and 5)

Reviewer: independent adversarial review (Opus, medium), read-only, in
`/scratch/code/shibboleth/mr-spec-codec-api` at `f912ead3` (spec text). The
branch head moved to `4f5972be` during the review, but only other slices'
reports were added; the spec is unchanged. Base `f8f8b786`. All findings
are [pre-existing] (r0 author: Opus medium).

The one question, for this slice: can each step of section 5 be built as
written, in order, with each commit green? **No.** Seven steps stop
deterministically: the gate as printed is red at P0 on this machine; B1
fails clippy and rustdoc; C1 fails fmt or its own move check; P5 fails a
source-scan test. Each failure below is measured, not inferred. Nothing
found changes `mr`'s output, exit codes or stdin/tty behaviour: `TerminalIo`
calls the same `common::ask*`, `out::Sink` and `out::stdout_is_terminal`,
and the P5 `run_args` path ends with the same report and result.

## How the probes were run (machine checks)

- Gate toolchain: `which cargo` gives `/usr/bin/cargo` 1.98.1 (Arch), which
  ignores `rust-toolchain.toml`. With it,
  `cargo clippy --locked --workspace --all-targets --all-features -- -D warnings`
  at the base fails with 11 errors (`manual_contains` x4,
  `result_large_err` x3, `large_enum_variant`, `unnecessary_unwrap`, …).
  `~/.cargo/bin/cargo +1.85.0 clippy --version` and
  `rustup run 1.85.0 cargo clippy --version` both print **clippy 0.1.98**,
  because cargo finds `/usr/bin/cargo-clippy` on PATH first. Only
  `PATH=~/.rustup/toolchains/1.85.0-x86_64-unknown-linux-gnu/bin:$PATH cargo clippy`
  gives clippy 0.1.85. `cargo fmt --all --check` is clean at the base with
  both toolchains.
- New text under clippy 0.1.85: in a scratch worktree I mounted the stubs
  as `api-stub-check.sh` does, removed only `clippy::all` from their
  `#![allow]`, and ran pinned clippy with `-D warnings`. Result: 11
  `clone_on_copy` errors, all in `cli_stub.rs`'s `TipArgs::request` and
  `GuardArgs::request` (lines 274-276, 302-309). With those 11 changed to
  `*f`, `cargo clippy --all-targets` and pinned
  `RUSTDOCFLAGS=-D warnings cargo doc --document-private-items` pass. (I
  also dropped the stub's outer doc on `pub mod api {`, which is only a
  stub artefact: `mixed_attributes_style`.)
- Rustdoc: a one-file experiment under pinned 1.85.0
  (`--document-private-items -D warnings`, a bin crate) shows that
  `` [`A::write`] `` resolves to a trait method `A` implements, and that
  `` [`A::read`] `` with no such item is `error: unresolved link`.
- R-PATH and rustfmt: on a scratch copy, I applied R-PATH
  (`crate::X` to `crate::app::X` for the 13 modules) only inside the
  `moves.tsv` ranges marked `app/` (104 lines changed), then ran pinned
  `rustfmt --edition 2024 --check`. It found two reflows (I-4).
- Source scan: I ported `m13a_fold_r5.rs`'s `BANNED`, `squash` and
  `scan_code` to Python and ran them on the stub's new text. `TerminalIo`,
  `app::request`, `app::common`'s B4 items and B2/B3's `app::io` are clean.
  P5's `ScriptedIo` block hits `,stderr` and `,stdout` (I-5).
- Cleanup: the scratch worktree is removed (`git worktree remove`), and
  `review-api-r1-build-target` is removed with `cargo clean`.

## Important

### I-1. The gate is not CI's: no toolchain is named, and on this machine the printed commands run 1.98.1 and are red at P0

Location: §5.8 (and §5.1 step 3 and step 4, §5.2's golden run).

Failure: the implementer runs the gate exactly as printed. `cargo` is
`/usr/bin/cargo` 1.98.1, so clippy fails at the base with 11 errors, and
P0 step 4 ("the gate on the branch's first commit") STOPs before any work.
An implementer who reaches for `cargo +1.85.0` (a reasonable guess) still
gets clippy 0.1.98 (see the probes), so that fails too. If the newer
toolchain happened to pass, fmt and clippy would still be judged by a
different toolchain from CI's (`dtolnay/rust-toolchain@1.85.0` in every
job), so a commit could be "green" here and red in CI. The gate also leaves
out CI's `test (windows)` leg (and macOS when `MAC_RUNNER` is set), and
RULES.md's build gate is every CI job, locally or as green CI on the head.

Fix text (§5.8, first paragraph, new): "Every cargo command in this spec
(the gate, P0 step 3's baseline build, `scripts/golden/run.sh`) runs on the
pinned toolchain, CI's: run each in a shell where
`PATH=$HOME/.rustup/toolchains/1.85.0-x86_64-unknown-linux-gnu/bin:$PATH`,
and check once per session that `cargo --version`,
`cargo clippy --version` and `cargo fmt --version` print 1.85.0 / 0.1.85
(`cargo +1.85.0` is not enough: cargo finds `/usr/bin/cargo-clippy`
first). Before the build leaves draft, also: CI green on the head for every
job of `.github/workflows/ci.yml` and `trace.yml` (push the head to a
`ci/**` branch), the Windows `test` leg included." Add `--no-fail-fast`
to the nextest line, as CI has it.

### I-2. B1 fails `clippy -D warnings`: 11 `clone_on_copy` errors in the `request()` text that section 4.1 says to copy verbatim

Location: §4.1 second bullet ("`request(&self)` … Text: `cli_stub.rs`");
§5.4 B1 step 2.

Failure: `TipArgs`'s fields (`height: u32`, `time: u32`,
`accept_tip: bool`) and `GuardArgs`'s eight (seven `bool`, `min_lead: u32`)
are all `Copy`. The stub's `height: height.clone()` and the rest are
`clippy::clone_on_copy` (in `clippy::all`, which the workspace sets to warn),
so with `-D warnings` the gate fails with 11 errors at B1 (measured, pinned
clippy 0.1.85). The stub check cannot see this: it runs `cargo check`, and
the stub allows `clippy::all`.

Fix text (§4.1, second bullet, append): "In `TipArgs::request` and
`GuardArgs::request` each field is copied, `f: *f`, not `f.clone()` (all
their fields are `Copy`; `clone_on_copy`); `KeyArgs::request` and
`SeatCheckArgs::request` keep `.clone()`." Make the same change in
`cli_stub.rs`, and drop `clippy::all` from both stubs' `#![allow]` lines.
Then extend `api-stub-check.sh` to run `cargo clippy -- -D warnings` and
`RUSTDOCFLAGS=-D warnings cargo doc --document-private-items` (both pass
with this fix, measured), so the next fold is checked by a tool rather than
by a reviewer.

### I-3. B1 fails `cargo doc -D warnings`: five intra-doc links break when the impls are renamed

Location: §5.4 B1 step 3 (the rename is "comments excluded"); §4.1's
wrapper list.

Failure: B1 moves the methods of `impl SeatCheckArgs`, `impl KeyArgs` and
`impl SeedArgs` onto the request types. It gives the twins wrappers only
for `for_chain`, `for_card`, `read_for`, `read` and `count`. Five doc
links in `crates/mr-cli/src/seat.rs` then name a method that no longer
exists on the type they name: L122 `` [`SeatCheckArgs::resolve`] ``; L243,
L258 and L273 `` [`KeyArgs::read`] ``; L317 `` [`SeedArgs::read_mapped`] ``.
Rustdoc reports each one as `error: unresolved link` under the gate's
`RUSTDOCFLAGS="-D warnings" … --document-private-items` (measured on a
1.85.0 experiment, a bin crate). B1 is a change commit, and R-DOC is a C1
rule only, so the spec gives no rule for this edit, and §12 makes it a
STOP. (L307 `SeedArgs::read` and L400 `SeatCheckArgs::for_card` still
resolve through the wrappers. common.rs L911 and L931
`` [`Report::write`] `` still resolve after B4, through the trait impl.)

Fix text (§5.4 B1 step 3, append): "and five doc links follow their
methods: `seat.rs` L122 `` [`SeatCheckArgs::resolve`] `` becomes
`` [`SeatCheckRequest::resolve`] ``; L243, L258 and L273
`` [`KeyArgs::read`] `` become `` [`KeyRequest::read`] ``; L317
`` [`SeedArgs::read_mapped`] `` becomes `` [`SeedView::read_mapped`] ``.
No other comment changes." (Those targets move with their links at C1, so
the links still resolve in `mr-codec` without R-DOC. If one does not, R-DOC
applies.)

### I-4. C1 cannot pass both `cargo fmt --check` and `api-move-check.py`: R-PATH pushes two lines past rustfmt's limits

Location: §6.3 R-PATH; §5.5; `scripts/api-move-check.py` (compares
lines as multisets, after `norm`).

Failure: R-PATH adds `app::` (5 characters) inside moved text. Pinned
rustfmt then reflows two of the 104 lines it changes:
- `export.rs` L2028
  `let hot = crate::app::common::seating_card(&c.card, network).hot.is_some();`
  splits into a three-line chain;
- `seat.rs` L149
  `Err(Refusal::Usage { p, reason }) => Err(crate::app::common::seat_check_usage(p, reason)),`
  becomes a block arm.

If the implementer leaves them as they are, `cargo fmt --all --check`
fails. If the implementer runs `cargo fmt`, the reflowed lines have no
match in the removed lines, and `api-move-check.py` fails. Either way C1 is
a STOP. R-VIS (`fn` to `pub fn`, +4 characters) may reflow further
signatures; I could not enumerate those without the compiler.

Fix text: add to B1 (a change commit, before the move): "`export.rs`
L2028 and `seat.rs` L149 name `seating_card` and `seat_check_usage`
through their files' `use crate::common::{…}` lines (L24 and L17), not by
inline path: `let hot = seating_card(&c.card, network).hot.is_some();` and
`Err(Refusal::Usage { p, reason }) => Err(seat_check_usage(p, reason)),`."
And add to §6.3: "R-FMT: after the rules, C1 runs `cargo fmt --all`; a
line that rustfmt splits or joins is compared with its whitespace removed,
the pieces joined (`api-move-check.py` joins each run of added lines that
rustfmt produced from one removed line)." Or make that case an explicit
STOP that names the two known lines as fixed in B1, so that any other line
is a real finding.

### I-5. P5 turns `m13a_fold_r5_single_writer_source_scan` red: `ScriptedIo`'s field names hit `BANNED`

Location: §5.6 step 2 ("`ScriptedIo` and `NO_HEIR_FILE` (stub text)
appended to `app/io.rs`"); §3.3's `stdout_terminal`; §5.3's claim that
after the moves "their pinned counts hold".

Failure: P2 makes the scan read `crates/mr-codec/src/app` as the CLI file
of the same name, so `app/io.rs` is scanned as `io.rs`, with no exemption.
`scan_code` removes whitespace and drops `//` lines. `ScriptedIo`'s
constructor `at: 0, stderr: String::new(), stdout_terminal: false,`
squashes to `…,stderr:String::new(),stdout_terminal…`, which contains
`BANNED`'s `",stderr"` and `",stdout"`. The test fails with
`a write outside out.rs: ["io.rs: ,stdout", "io.rs: ,stderr"]`. This is
measured: I ported `scan_hits` and ran it on stub lines 934-1035; B2/B3's
`io.rs` part, lines 867-933, is clean. The P5 gate is red. The fix cannot
be "allow `io.rs`": that weakens a guard, which MD-2 (a) forbids (every
assertion kept).

Fix text (§3.3 and the stub's `ScriptedIo`): "`ScriptedIo`'s private field
is `said: String` (was `stderr`), and its public field is
`terminal_out: bool` (was `stdout_terminal`); the method `stderr()` keeps
its name (`fnstderr(&self)` hits nothing)." Update §3.3's table cell
("`terminal_out` (default `false`)") to match, and also §8's tests if they
set the field. Then rerun the ported scan on the new text: it must print
no hit.

### I-6. P5's RED step cannot be a green commit, and the spec does not say whether it is a commit

Location: §5 intro ("Every step below is its own commit … each builds and
passes the gate … before the next starts"); §5.6 step 1 ("RED: T1 to T12
(they do not compile until step 2)").

Failure: if P5 step 1 is its own commit, that commit does not compile, so
the gate is red and §12 makes it a STOP. If it is not a commit, the spec
does not say so, nor how RED is recorded. T12 lives in `api.rs`, which
step 2 creates. P6 has the same shape ("RED then GREEN"), but its RED
compiles. The implementer has to choose.

Fix text (§5.6, new first line): "P5 is one commit (`P5: the API`): step
1's tests are written first and seen to fail to compile (that output goes
in the commit message as the RED record); steps 2 and 3 follow in the same
commit, which passes the gate. P6 is one commit too, its RED run's output
in its message."

### I-7. Base line numbers name sites in a tree that earlier B steps have already edited, and §12 makes a differing line number a STOP

Location: §5.4 B2 (export.rs L773, L1957, L1984-L1990, L3629), B3
("right after L3862", "right before L1947", "right before L323") and B5
(common.rs L372, L380; export.rs L2176, L2190); §12 ("a count, line
number or name here differs from the checkout").

Failure: line numbers are at `f8f8b786` (header), but each B step applies
to the tree the earlier steps edited. Two examples, measured: B2 adds
`, io: &mut dyn Io` to `export.rs`'s `run` (L763, 85 characters, 104
after B1 and B2), so rustfmt splits the signature and every later line
moves within B2 itself. B2 also replaces L1984-L1990 (7 lines) with one
line, so B5's L2176 and L2190 no longer hold `#[cfg(test)]`. An implementer
who reads §12 literally STOPs at B2. One who does not must decide how to
find each site (by its text, which is given for most of them).

Fix text (§5.4, new first paragraph): "Line numbers in P3 and P4 are at
`f8f8b786`, and earlier steps move them. Find each site by its quoted
text, or by its enclosing item as `moves.tsv` names it. A quoted text
found other than exactly once in that item is the STOP, not a moved line
number." Give B5's four sites as text: "the `#[cfg(test)]` before
`let card = match TEST_LOWERING` in `read_card_any_network`; the one before
`thread_local!` holding `TEST_LOWERING`; the one before
`TEST_MEMBER_SKIPS.with(` in `member_skips`; the one before `thread_local!`
holding `TEST_MEMBER_SKIPS`".

## Minor (one line each)

- M-1 §5.8: the golden run is a second full `cargo nextest run` of the
  workspace, on top of the gate's own nextest line, so every commit runs
  the suite twice (CLAUDE.md: never run a suite twice). Let `run.sh`'s run
  be the nextest gate (it already fails on a failing test), with
  `--all-targets --all-features` added to it.
- M-2 §5.8: the regtest rows run only at P4 and P6, though the heading says
  "every commit; full CI". B2 and B3 change create's and export's paths
  that M14 drives, so a break is found up to four commits late. It fails
  closed (found before review; bisectable). Unusual conditions: a B commit
  that breaks only Core-driven paths, and that no other test sees.
- M-3 §5.4 B2: removing the prompts and `Sink` from moved files leaves
  now-unused `use` lines (`hotrun.rs`'s `ask`/`ask_secret`, `rootrun.rs`'s
  `ask_until_empty` and `Sink`, `root.rs`'s `ask_secret`). B2 does not say
  "the `use` lines follow, as the compiler's unused-import diagnostics
  say" (B1 does). It fails closed (`-D warnings`).
- M-4 §3.6/§5.4 B1 step 3: `verify/parentage.rs` L161 `CreateArgs::default()`
  (derived: `min_lead` 0) becomes `CreateRequest::default()` (`min_lead`
  30). Today nothing on that path reads `min_lead` (`sibling::read_all`,
  `hotrun::history`), so the output is the same, but the spec should say so
  in one sentence, so that a later reader of `min_lead` on that path is not
  a silent change.
- M-5 §5.5 (C1): `create.rs`'s `pub(crate) mod chainrun;` … lines and
  `verify.rs`'s `mod parentage;` move to `app/create.rs` and
  `app/verify.rs`. R-MOD lets their visibility change, but the spec does
  not say to what (keep `pub(crate)`/private, since no staying file names
  a submodule: `git grep` finds none). It fails closed (the compiler
  decides).

## Nit

- N-1 §4.3: "No other line of `main.rs` changes" is said for the final
  state; B1 step 3 also edits `main.rs`'s four arms (to `run(&a.take_request(), …)`)
  before B2 replaces them. This is consistent, but worth one clause.

## Checked and found sound (no finding)

- `take_request`, `request`, `view` and the wrapper set: every method that
  staying code calls on a twin (`member.rs`, `current.rs`, `upgrade.rs`,
  `main.rs` tests) is in §4.1's list. B1's counts (30/4/1/1) and the
  `SeedArgs`/`KeyArgs`/`SeatCheckArgs`/`TipArgs`/`GuardArgs` positions
  match a scan of the moving ranges.
- B2's call-site list against the call graph: every function that reaches
  a prompt (`plan`, `own_card_questions`, `finish`, `plan_from_record`,
  `read_roots`, `parentage::run`, `run_numbered`, `run_mapped`,
  `run_upgrade`, verify's `run`/`run_parentage`, export's `run`) gets `io`.
  No prompt sits inside a closure.
- `heir_target` is used only at L773 and L1984, so B2's two replacements
  cover it. `exhaustive_size_warning` has one caller (L1957).
- `ReportWrite` prints in the same order, on the same `Sink`s, and the
  seed prints go through `secret_line` (r4 and r5's `secret_line(` counts
  stay `common.rs:1`). P5's `run_args`, with `*r = o.report`, and the
  API's `drop_usage_quiet` (idempotent) leave `main`'s path unchanged.
  `pr41_run`'s in-process tests still go through `main`'s `run`.
- No moved doc comment holds a fenced or indented code block, so C1 adds
  no doctest. Moved code reads stdin nowhere but through the staying
  `common::ask*`. The other workspace-wide source scans (m3_render,
  m6_payload, m9_tip, m1_layout, fi2_scan, fi10_pointer, jf3_items) are
  neutral to the move. `m12_fold_usage_error_closed_list`'s per-file order
  is preserved: every `Failure::usage` site of a split file is on the moving
  side.
- B5/MD-3: no CI job or script builds `--release` tests, so the hooks
  being absent in release breaks nothing that runs.

## Design concern (ungraded)

- Moved code reads the filesystem itself (`--slots`, `--seat-lines`,
  `--keys-file`, the shapes file: `std::fs::read_to_string` in `create.rs`,
  `verify.rs`, `keys.rs` and `create/shapes.rs`), so `Io` covers prompts
  but not file inputs. The GUI gets path-taking request fields with no
  `Io` hook.
