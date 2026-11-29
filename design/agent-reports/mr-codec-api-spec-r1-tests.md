r1-tests: 1C/1I/3M/3N

# mr-codec API spec, review r1, slice `tests` (sections 7, 8, 11, 12)

Reviewer: independent adversarial reviewer (Opus, medium). Worktree
`/scratch/code/shibboleth/mr-spec-codec-api`, head `f912ead3`, base
`f8f8b786` (`git diff f8f8b786 HEAD -- crates Cargo.* vendor` is empty, so
a build of the head is the base binary). All findings are [pre-existing]
(r0 author: Opus medium; the only fold is f912ead3, the rulings header).

## What was run (targeted, no corpus replay)

- Built `mr` from the head (`CARGO_TARGET_DIR=/scratch/code/shibboleth/review-api-r1-tests-target`)
  and ran every section 8.2 argv (PAR-1 to PAR-9) and section 8.3's values
  as printed. All match the spec: PAR-1 exit 0, `set id: 2137a84b584e5429`,
  `card digest: 688c769b7ed82cee`, the card string of T8, SC0 and SC1 in
  its kit notes; PAR-2 exit 0, last stdout line `verify: passed`; PAR-3 exit
  0, 34 `wsh(` lines, the first descriptor and its label as section 8.3 and
  T9 give them, the second unlabelled (change); PAR-4 exit 0 and the
  `address (receive, index 0, shape 0 (id bba93cf8)): tb1qpa9t…tfsw2n` line;
  PAR-5 exit 0, set id `530887a2d19dbcfb`, digest `8540d23559e6ee6a`, the
  device-name prompt as the first stderr bytes; PAR-6 exit 1 with the
  quoted head; PAR-7 exit 2, stderr ends `mr: --against needs an md1 card`;
  PAR-8 exit 1 with the quoted head; PAR-9 exit 1 with the quoted line.
- The two `kit mk1 plate for seat` commands of PAR-1's output, run with
  `/scratch/cache/ci-tools/bin/mk` (0.13.0), give PLATE0 and PLATE1 (after
  removing mk's 5-character group spaces).
- Entropy: every value in sections 8.1 to 8.3 comes from bacon and zebra
  only (REC0/REC1 = `m15_offline::record`, BACON24/ZEBRA24, plates and seat
  checks derived from them). No RNG, salt or nonce in sections 7, 8, 11, 12.
- T1 to T7's expected strings checked against the stub's `ScriptedIo`,
  `Report::printed` and `Outcome::{stdout,stderr}` and against the base's
  `common::ask`, `ask_until_empty`, `ask_secret`, `Report::write` and
  `main::run_main`: all consistent.
- Golden corpus probes, in a scratch `git clone --shared` of the head
  (removed afterwards), filter `test(/m12_fold_current_refusals_before_run_end$/)`:
  (a) baseline = a script that runs the real `mr` and appends `x` to
  stdout: `mr runs: 2; compared: 2; differ: 2`, exit 1 (the comparison
  bites); (b) the same always-different baseline with `CARGO_TARGET_DIR`
  set and the checkout's own `target/debug/mr` present: `mr runs: 0;
  compared: 0; differ: 0`, exit 0 (finding I-1).

## Critical

### C-1 T12 cannot fail (section 8.1)

Location: section 8.1, T12: "a `compile_fail` doc test in `api.rs`'s
module doc: `mr_codec::api::create(&req, &mut io)` (no network) does not
compile." The stub (`scripts/api-stub/lib_stub.rs`, module `api`) has no
such doctest, so this line is the whole text the implementer has.

Failure scenario: written as given, the doctest names `req` and `io`,
which nothing defines. It fails to compile with E0425 (unresolved name)
whatever `create`'s signature is, so it passes even if `create` lost its
`network` parameter or gained an `Option<Network>` one. The guarantee it
is meant to pin (section 3.1: "there is no network-less call") is then
held by nothing that can fail. A Sonnet implementer copying the line
produces exactly this.

Fix text (replace the T12 bullet):

> - **T12** two doc tests in `api.rs`'s module doc, the same setup in both.
>   The first, fenced `` ```no_run ``, must compile:
>   ```rust
>   use mr_codec::api::{self, CreateRequest, Network, ScriptedIo};
>   let req = CreateRequest::default();
>   let mut io = ScriptedIo::new("");
>   let _ = api::create(&req, Network::Signet, &mut io);
>   ```
>   The second, fenced `` ```compile_fail ``, is the same four lines with the
>   last one `let _ = api::create(&req, &mut io);` (no network) and must not
>   compile. The first shows the second fails only for the missing
>   argument.

## Important

### I-1 The golden gate passes vacuously when the wrapper is not the binary the tests run (sections 5.8, 7; `scripts/golden/run.sh`)

Location: `scripts/golden/run.sh` hard-codes the binary as
`bin="$root/target/debug/mr"` and its artefact under
`$root/target/debug/deps`, while `cargo nextest run` builds and runs the
tests from `CARGO_TARGET_DIR` when it is set. Section 5.8's gate accepts
the run when it prints `differ: 0`; nothing compares `mr runs` or
`compared` with P1's committed record (`golden-P1.txt`).

Failure scenario (reproduced, probe (b) above): with `CARGO_TARGET_DIR`
set (as every reviewer brief of this project requires, this one
included) and a `target/debug/mr` left in the checkout by any earlier
plain build, `run.sh` installs the wrapper over the stale checkout binary,
the tests run the real candidate from `CARGO_TARGET_DIR`, no run is
logged, and the script prints `mr runs: 0; compared: 0; differ: 0` and
exits 0 against a baseline that differs on every run. A build reviewer
re-running the gate on the final head gets a green golden that compared
nothing. A second route to the same result: `crates/mr-cli/build.rs`
re-runs when the common git directory's `refs/heads` or `packed-refs`
changes (any commit on any branch in any of this repo's worktrees); a
change between `run.sh`'s `--no-run` build and its test run rebuilds
`mr` over the wrapper, again with 0 logged runs (window of seconds; not
reproduced). Both are a gate that reports PASS while checking nothing.

Fix text:
1. `run.sh`: after `cd "$root"`, set the target dir from cargo, not the
   checkout:
   `tgt=$(cargo metadata --format-version 1 --no-deps | python3 -c 'import json,sys; print(json.load(sys.stdin)["target_directory"])')`,
   and use `work="$tgt/golden"`, `bin="$tgt/debug/mr"`,
   `art=$(find "$tgt/debug/deps" …)`.
2. `run.sh`'s Python summary: take an optional third argument, the
   minimum compared count, and exit 1, printing
   `golden: compared N, fewer than the minimum M`, when
   `len(comp) < M`; with no third argument, exit 1 when `len(comp) == 0`.
3. Section 5.8: "and from P1 on
   `bash scripts/golden/run.sh <baseline> all() <P1 compared>` (the
   `compared` count `golden-P1.txt` records, 15,525 at the base) printing
   `differ: 0`; a compared count below it is a STOP". Section 12: add "the
   golden run compares fewer runs than `golden-P1.txt` records".

## Minor

- M-1 (sections 8.1, 8.2) `ScriptedIo::stderr_line` and `stdout_terminal`
  are reached by no test: T1 to T5 cover `ask`, `ask_until_empty`,
  `ask_secret` and the heir methods; no PAR run prints a `stderr_line`
  line (PAR-1's table is 17 rows x 2 operations = 34, under the 100 that
  prints "checking the slot table"; no root mode, MD-10). A `ScriptedIo`
  that dropped the line end would pass everything. Fix: add
  T13 `api_scripted_stderr_line`: `ScriptedIo::new("a\n")`;
  `stderr_line("l1")`; `ask("q:")` gives `Some("a")`; `stderr()` is
  `"l1\nq: \n"`; `stdout_is_terminal()` is false.
- M-2 (section 12) STOP list lacks: a test or example that needs a seed or
  root other than the seven signet test wallets (hard rule 3; MD-10 shows
  the pull toward `root_fixtures`); a new dependency of `mr-codec` or any
  change under `vendor/` (section 2.2 says it gains none); the golden
  compare count below P1's (I-1).
- M-3 (section 8.1) T7's expected stderr starts `<the seed print>` and
  T6's seed print has no text: the implementer picks it (any fixed text,
  e.g. `"seed 1 read as English: s"`, works; name one). T6 also does not
  say whether `"n"`/`"w"` go in through the fields or `Report::note`/`warn`.

## Nit

- N-1 (section 8.2) "stdin: none" should say `Stdio::null()` (under
  `cargo test` an inherited stdin is the terminal).
- N-2 (section 8.1) T8's `strings: vec!["mr1q…"]` is a `Vec<&str>`; the
  field is `Vec<String>` (`vec!["mr1q…".to_owned()]`).
- N-3 (section 8.3) PLATE0/PLATE1 are `mk encode`'s output with its
  5-character group spaces removed; the text says only "two strings joined
  by one space".

## Design concerns (ungraded, outside this slice)

- `#[arg(skip)] shape_flag_order` records which carry-over flags were
  typed; an API caller who sets `template_preset`/`template` on a
  successor create but leaves `shape_flag_order` empty gets past the
  refusal `mr` gives for that typed flag (`create/chainrun.rs` L1094-L1112),
  so "an empty one means what it means today" (section 3.6) does not hold
  for it, and no parity test reaches it (for the api slice).
- The gate runs the whole suite twice per commit (section 5.8's plain
  nextest and `run.sh`'s); the golden run already reports test failures.
