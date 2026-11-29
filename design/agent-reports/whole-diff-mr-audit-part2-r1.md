# Whole-diff review: process audit Part 2 (items A-D), r1

Reviewer: Opus, r1

Scope: `git -C mnemonic-refugium diff ee69202..HEAD` (5 commits, 222240d..8b622cf) and
`git -C refugium-wallet diff origin/main` (commit a46c297 RED, plus uncommitted
`crates/mr-gui/build.rs` and `crates/mr-gui/src/args.rs`).

Verdict: 0 Critical / 3 Important / 6 Minor / 5 Nit (C/I/M/N counts: 0/3/6/5)

## What I checked and found sound

- `cargo test --locked -p mr-cli --test cli_tests -- audit_a`: 3/3 pass; `mr --version`
  prints `mr 0.1.0-dev (8b622cf9)`, HEAD's short hash. `cargo clippy --locked -p mr-cli
  --all-targets -- -D warnings` is clean on 1.85.0. `cargo fmt --all --check` is clean in both
  repos. refugium-wallet `scripts/check-unwrap-deny.sh --static-only` passes.
- A scratch harness using the exact mr-cli `build.rs` showed these cases are correct:
  - `cargo install --git file://… --locked --force --config net.git-fetch-with-cli=true mr-cli`
    stamps the clean hash. Cargo's checkout has `.git`, and `.cargo-ok` is untracked, so
    `--untracked-files=no` ignores it.
  - A `--depth 1` clone stamps correctly.
  - A linked worktree stamps correctly, including after a commit in the worktree.
  - `~/.cargo/git/checkouts/descriptor-mnemonic-*/6cf6599` on this box has `.git` and a
    clean status.
- Checker numbers reproduce at HEAD: 3,092 rows; 2,571 quote spec text; 521 cite none;
  183 rows (185 pieces) missing; 0 new; 0 stale. `python3 scripts/test_trace_quote_check.py`:
  12 tests OK. Every allowlist key has a test name (none empty).
- Fix-list branch (`claude/project-thread-o0042a` @ 4ce6874), with `--trace`: exactly 5
  NEW. They are L5013 (the `mk encode … filled in from the md1 it holds` row), L5015 and
  L5019 ("where the md1 declares no fingerprint for the seat"), and L5016 and L5017 ("filled
  in from the md1 it holds"). The result is the same against that branch's own spec. New
  rows that copy an allowlisted stale quote under a new test name are caught.
- The diff makes no edits to FOLLOWUPS, TRACE, errata, `.github/` or `ci/`, and adds no
  dependency. The scripts are stdlib only. `version_stamp.rs` is listed in `tests/all.rs`.
- `launcher::VERSION` (crash and start-failure texts) is unchanged. Only the `--version`
  line gains the stamp. `create.rs`'s `release:` still uses bare `CARGO_PKG_VERSION`. No
  test or snapshot pins the old `mr --version` / `mr-gui --version` line. The toolkit manual
  (`21-install.md`, `45-mr.md`) does not quote `mr --version`, so no lockstep edit is owed.
- G-13: the Nix source is `lib.fileset.toSource` with no `.git`, and the builder's PATH
  has no `git`. Even with git, `/build` and `G13_BUILD_DIR` are not repositories. Both A
  and B therefore stamp `unknown`, and the outputs stay byte-identical by construction.
  This is reasoned, not run: g13-repro.sh needs two clean stores.
- README install lines: crate names are right (`mr-cli` → `mr`, `mr-gui` → `mr-gui`, one
  `[[bin]]` each). `--config net.git-fetch-with-cli=true` is a valid global flag after
  `install`, and fish needs no quoting. Both repos are private
  (`gh api repos/bg002h/<r> -q .visibility`), so the README's statement is true.

## Important

**I1. The checker skips rows with malformed quotes without reporting them. A stale quote
passes today.**
`cell_quotes()` returns `[]` in three cases, and `check()` then counts the row as "cites
none":
- an opening `"` with no closing one;
- a doubled `""…""`;
- a cell whose code span holds an unescaped `|`, so the cell is cut in two.

None of these rows ever reaches the miss list. At HEAD, 8 quoted rows land in "uncited"
this way:
- unterminated: L3312, L3313, L3347;
- bar-split: L3613;
- doubled: L6059, L6079, L6786, L7099.

Concrete false negative: L3613 `jf2_29_units_template_preset` quotes
"`mr units <template|mr1>`". The spec (L20456) now reads `mr units (<template|mr1|md1> | …)`.
That quote is stale, and the checker does not report it. A future row written in any of these
shapes will pass CI unchecked once the CI step lands.

Fix:
- A cell that opens with a quote mark but yields no non-empty piece should be reported as
  "unparsed quote" and fail like a miss.
- Unwrap one layer of `""…""`.
- Add test rows for all three shapes.

**I2. Watching `.git/index` (and, in mr-gui, the source dirs) causes full rebuilds that
nothing else would trigger.**
Any `git status`, `git add` or IDE poll that rewrites the index re-runs the build script.
`rustc-env` then recompiles every target of the package. In the harness, a plain
`git status` right after a build was enough:
`Dirty mr-cli: the file .git/index has changed` → `Compiling mr-cli`. In practice it fires
after any edit to any tracked file, docs included.

- In mnemonic-refugium this relinks the whole `cli_tests` binary (2,000+ tests) after
  doc-only edits.
- In mr-gui it also re-runs `slint_build` on the whole UI and recompiles mr-gui. Watching
  `crates/mr-gui/src` and `crates/refugium-view/src` also re-runs the Slint compile on every
  `.rs` edit; before, only `.slint` changes triggered it.

The repo's CLAUDE.md makes build speed a standing directive.

Fix:
- Drop `index`. Commits and checkouts are already caught by HEAD and the ref, or by
  `logs/HEAD` (see M1).
- Keep the source dirs for mr-cli, since its build script is cheap.
- For mr-gui, weigh the Slint re-run against a stale `-dirty` flag. Alternatively, isolate
  the stamp in a tiny workspace crate with its own build.rs, so the Slint compile is not
  re-run.

**I3. The new plan header and CLAUDE.md state as fact a record that mostly does not exist.**
Both say that since spec PR 36 a spec change "reaches the build through, and is recorded
by" four things:
- a `handoffs/<round>/spec-prNN-build-impact.md` note per merged spec PR;
- errata;
- TRACE;
- one FOLLOWUPS `owed-to-build` line per item.

In fact:
- `handoffs/` holds notes only for PRs 58, 63, 64, 65 and 67.
- `design/FOLLOWUPS.md` has **zero** `owed-to-build` lines, on master and on the fix-list
  branch. That convention is the audit's item 4, a new process.
- Build impact for PRs 36-57 lives in the spec's own status entries (86 "Build impact"
  mentions in SPEC_refugium_mr1.md) and in build-thread messages.

The wording follows the handoff's item D text. Still, a reader looking for
`spec-pr45-build-impact.md` or an `owed-to-build` line will conclude the impact was never
tracked. Item D exists to stop the header claiming a record that isn't there.

Fix: name where each record lives over time. Before PR 58, build impact is in the spec's
status entries and errata. From PR 58/63 on, there are note files. From 2026-10-06 on,
there are `owed-to-build` lines.

## Minor

**M1. Moving a packed branch ref leaves a stale stamp, and the version test then fails on a
dev box.**
After `git pack-refs` (which `git gc --auto` runs), the loose `refs/heads/<b>` does not
exist, so it is not watched. `git reset --soft HEAD~1` or `git update-ref` then moves the
branch without touching `HEAD`, `index` or `packed-refs`.

Demonstrated: the stamp stayed `46617fc5` while HEAD was `2826b91e`. It should have been
`2826b91e-dirty`. `audit_a_version_line_matches_this_checkout` would then fail until
something else triggers a rebuild.

Fix: watch `<git_dir>/logs/HEAD`, which every HEAD move appends to, and/or the
`<common>/refs/heads` directory (cargo scans directories recursively).

**M2. The claim "a vendored copy inside another repository → unknown" is false for cargo's
vendor layout.**
`root = CARGO_MANIFEST_DIR/../..`. For `R/vendor/mr-cli` that is `R`, which equals R's
toplevel. Demonstrated: the build stamped the outer repo's commit (`c2523b3b`). The same
wording is in both build.rs files and in the GREEN commit message.

Fix: require `CARGO_MANIFEST_DIR` to canonicalize to `<toplevel>/crates/mr-cli` (or
`/crates/mr-gui`). Alternatively, require `git ls-files --error-unmatch crates/mr-cli/build.rs`
to succeed.

**M3. The plan header still has a present-tense baseline claim that is stale.**
"**Baseline (staleness anchor):** descriptor-mnemonic `18b4a76` (md-codec 0.48.3…). **A
GREEN EXPIRES:** before each phase is dispatched, re-check…" sits below the new FROZEN
block. Cargo.toml pins `6cf6599` (0.48.4). The FROZEN text disclaims only "the status below,
and the spec heads and anchors it names". It should cover this paragraph too, or the
paragraph should be marked history.

**M4. Nothing runs the checker yet, and "only shrinks" is not enforced.**
The CI step correctly awaits Brian's go-ahead. Meanwhile, CLAUDE.md's Phase-close list does
not include `python3 scripts/trace-quote-check.py`, so "A new miss fails it" holds only when
someone thinks to run it. Stale allowlist entries are printed but exit 0. If a row is fixed
and later re-broken with the same quote under the same test name, it passes while its stale
entry lingers.

Fix:
- Add the script to the phase-close list now.
- Consider making stale entries fail, or fail under `--strict`.

**M5. Splitting on `…` / `...` also cuts the literal ellipses in the spec's text, leaving
pieces that always match.**
Rows like L334 (`mr1…`), L1087, L1111 and L1125 (`<s,…>]`, `…]]`) leave pieces such as `)`,
`]` and `>]`. At HEAD, 138 pieces are shorter than 8 characters. Each trivially "occurs".

Example: if the spec changed `[--own-wallet <s,…>]` to `[--own-wallet <s>]`, both
`[--own-wallet <s` and `>]` still match.

Fix: look for the whole normalised quote first, and split on elisions only when it misses.
Optionally, flag pieces under N characters.

**M6. Every shipped mr-gui binary prints `(unknown)`.**
All of them are Nix builds without `.git`, so the README's advice (compare `--version` with
master's head) can never work for a release binary. G-13 is safe as written.

A deterministic option would be for the flake to export `self.shortRev or "unknown"`, with
build.rs preferring `option_env!`/`env::var("MR_GUI_GIT_COMMIT")`. Two clones of the same
rev give the same value. That is a flake edit, so it is the owner's call; record it as a
follow-up.

## Nit

- **N1.** The README and the test comments say `(unknown)` means "built without a git
  checkout". It also appears when `git` is not on PATH, or when git refuses the checkout
  (`safe.directory`, dubious ownership).
- **N2.** `rev-parse --short=8` returns 9+ characters when 8 are ambiguous. build.rs then
  reports `unknown` for a real checkout. `rev-parse HEAD` truncated to 8 characters avoids
  this.
- **N3.** A malformed allowlist line raises `SystemExit("<msg>")`, which exits 1, the same
  as "new miss". The docstring says file problems exit 2.
- **N4.** The mr-gui install line needs rustc ≥ 1.92 (slint 1.18.1) plus Slint's system
  libraries. `cargo install --git` does not apply the repo's `rust-toolchain.toml` (rustup
  resolves it from the cwd), so an older default toolchain fails. A one-line note, or
  `cargo +1.92.0 install …`, would help.
- **N5.** `crates/mr-gui/tests/version.rs`'s `#![allow(clippy::unwrap_used,
  clippy::expect_used)]` is redundant: `clippy.toml` already allows both in tests.
