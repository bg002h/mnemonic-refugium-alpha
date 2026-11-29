architect claude-opus-5-5: 4 answered; 0 prior rulings changed

Model: Claude Opus 5.5 (claude-opus-5-5). Architect (standing brief `coordinator/briefs/architect-standing.md`) for the W1 phases 1-3
plan, review r2 (`design/agent-reports/review-plan-w1-sitting-r2.md`, 0C/3I/7M/2N), head c7e0f2915. Brian asleep: ruled in his place.
Patch: `/scratch/cache/arch-w1-r2.patch` (134 lines; PLAN_w1_sitting.md +25/-10, FOLLOWUPS.md +14). Scratch: `/scratch/cache/arch-w1-r2/`
(`base` and `check` = `git archive c7e0f2915`; `stamp` = archive + scratch S4 stamp code under its own `git init`; `edit` = a
`--shared` clone at c7e0f2915 carrying the patch). cargo 1.85.0, own CARGO_TARGET_DIRs. r1 architect rulings (aaa28302a) all stand.

## Q1 (I-1): the `script -qec` leg's last line. CONFIRMED, reviewer's fix taken verbatim
Answer: "its last line ends with `mr: coins: give exactly 237 flips (H/T), you gave 0` (the coin prompt, which has no newline,
precedes it on that line), exit 2".
Run (the leg as printed, `mr` from `base` for `mr-sitting`, TMUX/STY unset, stdin one empty line):
`printf '\n' | env -u TMUX -u STY script -qec "unshare -rnm sh -c 'mount -t sysfs sysfs /sys && exec $MR root --network signet --letters B --from coins'" /dev/null`
-> rc 2; after removing `\r` and ST-HARD lines the last line is
`type your 237 coin flips (H or T), on as many lines as you like, then an empty line to end: mr: coins: give exactly 237 flips (H/T), you gave 0`.
With empty stdin (the EOF path `mr-sitting` meets, since ST-UI-01 takes the one line) the last line is the same, rc 2.
Why: the leg as it stands ("its last line is `mr: coins: ...`") is false for a correct build: the prompt has no newline. Fold: yes (PLAN :341-343).

## Q2 (I-2): where `mr-sitting`'s stamp comes from. RULED: from `mr_cli`, no second build script
Ruling: `crates/mr-sitting` has no `build.rs`. S4 adds `pub const GIT_COMMIT: &str = env!("MR_GIT_COMMIT");` to `crates/mr-cli/src/lib.rs`
(S3 creates it) and appends `"crates/mr-sitting/Cargo.toml"`, `"crates/mr-sitting/src"` to `crates/mr-cli/build.rs`'s watched paths
after L75 `"crates/mr-codec/src",` (new CHANGE line, so `--built`'s diff allow-list admits the file; no gate edit). S5 builds clap's
`version` as `<CARGO_PKG_VERSION> (<mr_cli::GIT_COMMIT>)` once in a `OnceLock<String>` (clap is vendored without `string`, so
`version` needs a `&'static str` and `concat!` cannot take a const) and passes `mr_cli::GIT_COMMIT` to `version::made_by_commit`.
Why: one stamp source makes `ms_cli_args_and_version`'s "equals `mr --version`'s" true by construction (a package's `rustc-env` reaches
every target of it, lib included; mr-cli has no features, so one build-script unit serves both). The reviewer's copied build.rs
cannot hold that equality: K23's watch list (build.rs :74-81) names only mr-cli/mr-codec paths, so either the copy keeps that list and
an edit to `mr-sitting/src` alone leaves its stamp clean, or it adds its own `src` and then `mr-sitting` says `-dirty` while `mr`
(not re-run) says clean, and the row fails in the dirty tree of every pre-commit GREEN run. The watch-line addition is still needed
here, shown below. Cost: an edit to `mr-sitting` re-runs mr-cli's build script (mr-cli rebuilds once when the stamp flips).
Stamps observed (`stamp-run.sh` builds both binaries, prints `git rev-parse` + `git status` + both `--version` lines):
- clean archive copy (no `.git`): `mr 0.1.0-alpha.1 (unknown)` / `mr-sitting 0.1.0-alpha.1 (unknown)`; `Cargo.lock` diff is the
  `mr-sitting` package entry only.
- `git init` + commit, clean: `mr 0.1.0-alpha.1 (6da10b33)` / `mr-sitting 0.1.0-alpha.1 (6da10b33)`.
- shipped watch list, edit `crates/mr-sitting/src/main.rs` only: both still `(6da10b33)` (stale: the defect the watch line fixes);
  then edit `crates/mr-cli/src/units.rs` too: both `(6da10b33-dirty)`.
- watch lines added, commit cdf76fe9, clean: both `(cdf76fe9)`; edit `crates/mr-sitting/src/main.rs` only: both `(cdf76fe9-dirty)`.
- mr-cli's existing `version_stamp::` rows, `stamp` tree with the watch lines (commit cdf76fe9, clean): `3 tests run: 3 passed, 3507 skipped`, rc 0.
Plan text (S4, appended after the vendor-freshness clause): "The stamp (K23): `crates/mr-sitting` has no `build.rs`;
`crates/mr-cli/src/lib.rs` gains `pub const GIT_COMMIT: &str = env!("MR_GIT_COMMIT");` (`crates/mr-cli/build.rs` sets `MR_GIT_COMMIT`
for every target of its package, the lib included, so the const is the stamp `mr --version` prints), and `crates/mr-cli/build.rs`'s
watched paths gain `"crates/mr-sitting/Cargo.toml"` and `"crates/mr-sitting/src"` after `"crates/mr-codec/src"` (the CHANGE line of
section 5), so an edit to `mr-sitting` alone re-runs it and both binaries print `-dirty`." S5: "`--version` (§3.1: clap's `version` is
`<CARGO_PKG_VERSION> (<mr_cli::GIT_COMMIT>)`, a `&'static str` built once in a `OnceLock<String>`) and
`version::made_by_commit(mr_cli::GIT_COMMIT)` (§5: I2's commit field)". Files S4 lists, added: `crates/mr-cli/src/lib.rs` (the const),
`crates/mr-cli/build.rs` (two paths); §5 gains the build.rs bullet and `CHANGE crates/mr-cli/build.rs 75 "crates/mr-codec/src",`.
Row `ms_cli_args_and_version` expected: "`mr-sitting --version` prints `mr-sitting <version> (<stamp>)`, exit 0: the test asserts its
stdout equals `mr --version`'s stdout (`common::mr_bin()`, the same tree) with the leading `mr ` replaced by `mr-sitting `
(`mr-sitting 0.1.0-alpha.1 (unknown)` in a `git archive` copy, `(<commit8>)` in a clean checkout, `(<commit8>-dirty)` in a dirty one)".
Rejected: a copied `crates/mr-sitting/build.rs` (the watch-set mismatch above, and 100 duplicated lines); `env!` without a build
script (does not compile). Fold: yes.

## Q3 (I-3): the plan-value field for ST-PLAN-W1. RULED: `key_a_line: Option<u32>`
Text (S1, inside "the plan value type"): "(it carries `key_a_line: Option<u32>`, the 1-based number of the `key A` block's first line,
`None` when the plan has no `key A` block (ST-PLAN-15 leaves at most one); set by `parse`, never written by `write`)". S2 adds
"`plan::parse` sets `key_a_line` (section 4 leg 18)"; S11 says "its `<n>` is the plan value's `key_a_line`, set by `plan::parse` since S2".
New leg 18 (`ms_plan_example_parses` leg 1, RED at S1 by the row's panic): `None` for `plan-full.txt`; `Some(<n>)` for `plan-c.txt` with
`key C` replaced by `key A`, `<n>` found by the test in the bytes; `write` returns those bytes. Mutants: left `None`; the block's last line.
Why: spec §4.3 item 3 (SPEC :271-272) makes key letters distinct, so a `Vec` (the reviewer's) states a case that cannot occur;
an `Option` is the smaller type. A leg, not a new row, so no count moves; the field rides S1's skeleton so S11 opens no published
`mr-codec` type (mr-gui pins mr-codec by rev). Not runnable before S1/S2 (no codec code exists): the build shows its RED and GREEN.
Fold: yes.

## Q4: drift across the three fixes and the rest of the plan
No row, FILTER, count or TSV line changes: I-1 and I-3 are text plus one leg (legs are not counted by the gate or §8; leg numbers
1-17 unchanged, 18 appended); I-2 changes S4/S5/row text, one §5 bullet, one CHANGE line and the §9 surface sentence. Checked: no
other plan sentence says "K23's stamp as is" for the binary (the two remaining "as is" are mutant cells, :224, :422), no "key A block's
first line" left (S11 rewritten), §8's 141/114/178 and the 17 FILTER lines untouched, TSV untouched (its owners do not cite steps that
moved). Gate on the patched tree (`edit`, which has git for checks 5 and 9), rc 0: `RESULT: PASS (0 misses; 859 coverage rows; 112 spec rows; 141 plan rows; 17 filters; mode plan)`, last line `GATE PASS`.
`git apply --check /scratch/cache/arch-w1-r2.patch` in a fresh `git archive c7e0f2915` copy (`check`): rc 0; applied cleanly.

## Minors and Nits
All 9 filed unfixed in `design/FOLLOWUPS.md` (new section "W1 phases 1-3 plan review r2: deferred minors") as `w1-plan-r2-m1..m7`,
`w1-plan-r2-n1..n2`, `deferred-minor`, owning phase W1 build, L-numbers of c7e0f2915 (m4's L506 corrected from the reviewer's text).

## FYI Brian
- No holder-visible wording ruled. `mr-sitting --version`'s line format is the spec's (§3.1); the stamp source is internal.
- The ruling edits `crates/mr-cli/build.rs` (two watched paths): `mr --version` now also turns `-dirty` on an edit to `mr-sitting`.

Essential files
- /scratch/cache/arch-w1-r2.patch (all)
- design/PLAN_w1_sitting.md (patched numbering): :64-76 S1-S2, :86-104 S4-S5, :115-116 S10-S11, :343-350 the leg, :366-370 the row, :461-463 leg 18, :485, :498
- crates/mr-cli/build.rs:30-82; crates/mr-cli/src/main.rs:45-49; crates/mr-cli/tests/version_stamp.rs:1-80
- design/SPEC_mr_sitting.md:92-93, :264-273
- design/agent-reports/review-plan-w1-sitting-r2.md:30-70

Counts: 4 questions answered (3 Importants ruled as fixes, 1 reconciliation); 0 prior rulings changed; 9 Minor/Nit filed; 0 new C/I found.
