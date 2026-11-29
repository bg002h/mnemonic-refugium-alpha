# Re-check (Sonnet): spec PR 25 to 28 build, Minors r1 fold (`d256776..b396413`)

Verdict: GREEN, 0C / 0I / 1M / 0N

**Minor**
- M-1 (crates/mr-cli/tests/m13a_fold_r5.rs:549-613, the BANNED list): a brace-grouped alias, `use std::process::{Command as C, Stdio}; C::new(..)`, would still slip through. Neither `process::Command` nor `Command::new` matches it. I did not probe that exact form. I inferred it from the squashed text `process::{CommandasC,Stdio}`. The doc comment at lines 541-544 already excludes "an alias that renames an import". This is not blocking and needs no fix.

**What I checked**
1. **Probes in member.rs**, each run against `m13a_fold_r5_single_writer_source_scan`, then reverted. Every probe FAILED the scan, so the hole is closed for real spawns:
   - `use std::process::{Command, Stdio}; Command::new` is flagged `member.rs: Command::new`. This is the M-1 case, and only the new ban catches it.
   - `use std::process::Command as C; C::new` is flagged `member.rs: process::Command`, from the old ban. That is the unbraced alias form. Only the brace-grouped alias slips (see the Minor).
   - `std::process::Command::new` is flagged by both bans.
   - `process::Command::new` is flagged by both bans.
2. **False positives.** `Command::new` appears in `crates/*/src` only in export.rs:2706 and :2850, both `std::process::Command::new`. Both are `EXPORT_ONLY` anchors. main.rs is clean (clap `CommandFactory`, `enum Command`, `use std::process::ExitCode`), and the scan passes.
   - The scan reads the source text of every file regardless of `cfg`. Windows-only code paths therefore get no special treatment and add no false positives. `crates/*/src` has no other `process::` use.
3. **export.rs anchors.** `std::process::Command::new("mkfifo")` and `std::process::Command::new("cat")` each occur once in the source. `scan_code` asserts exactly one match per anchor, and that assertion passes. Because the anchors are removed before the ban check, the new `Command::new` ban does not hit them.
4. **N-1 comment.** The `scan_bites` comment now says it "guards the ordinary spellings ... (a deliberate respelling is a review matter)". That matches the BANNED doc caveat, so it is honest.
5. **TRACE.** The row text and the Minors-build-log bullet match the diff. They name the `Command::new` ban, say `{Command`/`,Command` were dropped because of clap `CommandFactory` and main.rs's `Command` enum, and say the probe fails with `member.rs: Command::new`. The counts are unchanged. The diff touches only the existing row's text plus the bullet, so M13a 315 and Total 1,683 are not changed by this fold. I did not recount the totals independently. `MUST_FLAG` and `BANNED` both gain `Command::new`, and the new `scan_bites` assertions cover four import spellings.
6. **Gate**, captured once each to /home/claude/refugium-build/minors-r2-{m13a,fmt,clippy,full}.txt. The env settings were used, with no `--release` and nothing under /tmp.
   - m13a_fold_r5 binary: 22 passed, 0 failed.
   - `cargo fmt --check`: exit 0.
   - `cargo clippy --locked --all-targets -- -D warnings`: exit 0.
   - Full `cargo test --locked --workspace --no-fail-fast`: exit 0. Summed over all test binaries (doctests included): 2163 passed, 0 failed, 31 ignored, with no FAILED lines.
   - The tree is clean (`git status --short` is empty). member.rs was restored byte-for-byte from a saved copy. Nothing was committed or pushed.

Disposition (build thread): M-1 is left as is; the scan's doc comment already excludes an alias that renames an import (a review matter). Loop closed.
