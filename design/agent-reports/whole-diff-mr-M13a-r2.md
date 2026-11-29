# Whole-diff review r2: M13a (`mr create`) review fold

Reviewer: independent adversarial confirmation review (Claude Opus 5.5), 2026-09-30.
Branch `claude/project-thread-o0042a`, HEAD `4a75dd5`. Scope: the fold,
`git diff fa22615..4a75dd5` (`5db905c` RED, `fc68d74` and `c6ce3bd` GREEN, `4a75dd5`
docs), and the toolkit manual commit `2268181`
(`docs/manual/src/40-cli-reference/45-mr.md`). The prior review is
`agent-reports/whole-diff-mr-M13a.md` (RED: I-1 … I-4, m-1 … m-4, n-1, n-2).
Normative sources: `SPEC_refugium_mr1.md` §1a, §4, §5c, §7 `create`; errata E47 as amended;
TRACE.

Each finding was reproduced with a throwaway probe (`crates/mr-cli/tests/zz_probe.rs`,
using `m13a_common::Cr` and, for the signals, the pty helper of `m13a_fold_review.rs`)
unless it says "by reading". The probe has been deleted.

## Verdict

**GREEN**: 0 Critical, 0 Important, 4 Minor, 3 Nit.

All four Important findings of r1 are fixed, and so are m-1 … m-4, n-1 and n-2.
- **I-1.** Typed numbering is mapped once and idempotently, and create's own typed
  texts are left alone. Checked on a 4-seat non-identity numbering, below.
- **I-2.** Every refusal now comes before the report; nothing fallible is left after
  its first line.
- **I-3.** The scrub covers the listed flags on every clean input.
- **I-4.** The echo is off on a terminal and comes back on every path I could drive.

The Minor findings are residual edges:
- scrub bypasses on malformed phrases;
- the `--slots` file text echoed;
- an ignored signal disposition overridden;
- the Windows Ctrl-C path.

None blocks the phase. Fold them or file them in FOLLOWUPS.

## Critical

None.

## Important

None.

## Minor

### r2-m-1: `scrub_values` misses a phrase with a stray token, another separator or one mistyped word

`crates/mr-cli/src/common.rs:451` (`scrub_values`), which relies on `secret_kind`
(`common.rs:369`) per part.

`secret_kind` names seed words only when *every* alphabetic run of the part is a list
word. Parts are split only on `= : , / @`. Probed with a public 24-word test phrase W
and a public tprv T. Each of these exits 1 with the whole value in the refusal:
- `--role "carol=cosigner:A W"`: the part `A W` has the non-word `a`;
- `--role "carol=cosigner;W"`: `;` is not a separator;
- `--role "carol=cosigner:W'"` with one word misspelt (`thnk`): 23 real words echoed;
- `--role "carol=cosigner:T."` and `--round "@0=T!"`: the trailing punctuation fails
  the base58 test;
- `--compromised "T;x"`: echoed lowercased.

A 11-word partial phrase, doubled spaces, an uppercase `MS1…`, hex entropy and the
clean forms are all scrubbed.

Impact is bounded: the value was typed on this terminal as argv, and create's stderr
already carries seed prints by design. E47 ("No refusal echoes a secret") overstates
the fix, though.

Fix: pick one of these.
- For these 15 flags, whose legitimate values are short and have no spaces, never quote
  a value over about 40 characters, or one with whitespace. Name the flag and its
  length instead: `` `--role <value of 214 chars, not echoed>` ``.
- Or, in `scrub_values`, also replace every maximal run of six or more consecutive list
  words, and every base58 run of 50 or more characters, wherever it sits in the value.

Add one RED row with the stray-token and typo forms.

### r2-m-2: a `--slots` file's text is echoed in its refusal

`crates/mr-cli/src/create.rs:532`
(`` format!("--slots {}: `{l}`: {e}", …) ``).

`create` is not in the 15-flag list, and the line is not scrubbed. Probe:
`--slots seed.txt`, where the file holds a 24-word phrase, gives exit 1 with
`` mr: --slots …/seed.txt: `once name able … armed`: not a row operation ``.
`--keys-file` on the same file does not echo it (`key 3: neither an mk1 plate nor …`).

A mis-pointed path (tab completion in a backup folder) is plausible. Unlike an argv
value, the file text was never on screen. E47's "No refusal echoes a secret" does not
hold for this flag.

Fix: pass `l` through `common::redact_secrets` (or name it by `secret_kind`) before
quoting it. The same rows reader in other verbs may share this; check `units` and
`upgrade`. Add a row.

### r2-m-3: the echo-off prompt overrides an ignored SIGHUP/SIGINT

`crates/mr-cli/src/noecho.rs:129-135` (`sys::off` installs `restore_and_reraise` for
all four signals unconditionally) and `:103-115` (the handler resets to `SIG_DFL` and
re-raises).

When the parent left a signal ignored (`nohup mr create …` with a terminal stdin, or a
job started with SIGINT ignored), that signal now kills `mr` while the passphrase
prompt is up. Before the fold it did nothing.

Probe (pty stdin, `pre_exec` `signal(SIGHUP, SIG_IGN)`, then `kill -HUP` at the
prompt): the process died by signal 1. The same holds for SIGINT. The echo was restored
in every case.

Fix: read the old disposition first (`sigaction(sig, NULL, &old)`). Install the handler
only where the old handler is not `SIG_IGN`, and restore only those.

Checked and sound:
- the handler uses only async-signal-safe calls (`tcsetattr`, `signal`, `raise`, a
  lock-free atomic);
- `SAVED` is written before `ACTIVE` is set;
- a signal between `restore`'s `ACTIVE.store(false)` and its `sigaction` loop falls
  through to the default action, which is what it would have been anyway;
- SIGINT, SIGTERM, SIGHUP and SIGQUIT at the prompt each end the run by that signal
  with the echo back on (probed);
- the release profile unwinds, so Drop runs on a panic.

### r2-m-4: Windows restores the console mode only when the read ends

`crates/mr-cli/src/noecho.rs:36-57` and `:69-76`.

**Ctrl+C.** Ctrl+C at the prompt runs the default console control handler, which calls
`ExitProcess`, so `Drop` never runs. `cmd.exe` then keeps the input mode without
`ENABLE_ECHO_INPUT`, and the next commands are typed blind. E47 says only "restored
when the read ends", which is accurate but leaves this path unstated.

**mintty (Git Bash).** `IsTerminal` is true for mintty's msys pty pipe, but
`GetConsoleMode` fails on it. `off` then returns `None`, and the passphrase is read
with the echo on, silently.

Fix:
- register a `SetConsoleCtrlHandler` routine while the echo is off. It restores the
  saved mode and returns FALSE so the default handler still ends the run. This needs
  `Win32_System_Console` only, which is already enabled.
- When stdin is a terminal but the echo cannot be turned off, print a warning before
  the question ("the passphrase will be shown as it is typed").

The API use itself is correct (see Gates: type-checked against the vendored
`windows-sys` 0.61.2).

## Nit

### r2-n-1: Ctrl-Z during the prompt

`noecho.rs` handles no SIGTSTP or SIGCONT. Probe: SIGSTOP at the prompt leaves the
terminal with the echo off while stopped. A shell that restores its own tty state on
job stop and does not re-apply the job's state on `fg` (bash) resumes `mr` with the echo
on, so the passphrase is then shown. SIGKILL leaves the echo off, which cannot be
avoided.

Fix, optional: on SIGCONT, re-apply the quiet settings while `ACTIVE` is true. This is
common practice, though `getpass` and `rpassword` skip it too.

### r2-n-2: E47's "Its stdout holds only … the template line and … the tip line" is not exact

`crates/mr-cli/src/create/kitrun.rs:89`. A merged duplicate bundle entry prints
`` `--bundle-account A:84:0` is given twice: listed once `` on stdout before later
refusals. Probe: two equal `--bundle-account` values with `--horizon 5` give exit 1,
with that line between the template and tip lines. The preset notes and the
`numbering:` line also precede, though they belong to the template print.

This reading is otherwise consistent with the spec: §7 L7973 (the preset template
"before anything else") and L7893 (the tip line "before any deadline verdict").

Fix: collect the merge note and print it with the report's bundle list, or amend E47
to list it.

### r2-n-3: questions asked before refusals that do not depend on them

`create.rs:1048` (`hotrun::plan` asks the passphrase, the own-card questions and the
device name) runs before the guardrails and the spending-cost refusal (`create.rs:1412`).

Probe: the reviewer's r1 `thresh` template asks for the device name, then refuses on
its spending cost. No secret is involved. The user types answers for a run that is
already doomed.

Fix, optional: compute the template-only refusals (cost, guardrails) before the hot
plan's questions.

## Confirmation of r1 findings

**I-1 (fixed).** `Numbering::line` (`create.rs:348-417`) skips four kinds of seat:
- text in backticks;
- a seat after `typed ` or `stored `;
- a seat already followed by ` (typed`;
- another card's seat (`X's seat @j`, except `this card's`, and `… uses for seat @j`).

Every text is mapped once, in `run`. The per-site maps in `policy.rs`, `kitrun.rs` and
`sibling.rs` and at `create_letters` are gone. Repeated maps are idempotent: a mapped
`@i (typed @j)` is left alone by both the ` (typed` rule and the `typed ` rule.

Probed on `wsh(or_d(multi(2,@2,@0,@3),and_v(v:pkh(@1),after(1260000))))` (stored @0…@3
= typed @2, @0, @3, @1). Every text named each seat once and correctly:
- missing key;
- wrong path;
- `--word1` disagreement and not-a-word;
- `--word1`/`--round` given twice;
- the no-fingerprint letter refusals, with the typed `--accept-typed-letter @2` then
  `@0`;
- `--round @7`, `--hot @9` (now `` `@7` `` in backticks);
- the duplicate-letter refusal (`seat @0 (typed @2) and seat @3 (typed @1)`);
- the hot-seat test (`seat @0 (typed @2) fails the hot-seat test (rule 3)`);
- the heir-spends-today refusal;
- a successful hot-seat run's role table, kits, extra plates, `mk encode` lines, cost
  lines and checklist.

I grepped the library for stored texts that the new skip rules could misread:
- `typed @` / `stored @`: none outside the corpus;
- `'s seat` for this card: only `TakenBy::Seat`'s `seat @j's`, which is mapped
  correctly;
- backticked stored seats: `seating.rs:1658` (ForSpend only) and `error.rs:301`
  (unreachable from `create`, which checks `--hot` first).

The fold's 8 I-1 rows are sound.

**I-2 (fixed).** Between the report's first line (`create.rs:1414`) and `Ok(SUCCESS)`
(`:1656`) there is no `?`, no `unwrap` and no `expect`. The role table, stub, md1, the hot
child's words, beside-words and cheap wallet, `--compromised` and `cost_lines` all
move above it (`:1392-1412`).

The r1 probe template now prints only the template and tip lines on stdout and the
device question plus the refusal on stderr, with no seed prints or child words. §7's
"before anything else" and "before any deadline verdict" support the reading (but see
r2-n-2).

**I-3 (fixed for clean inputs).** `run` scrubs every failure and every warning
(`map_warnings`) through `scrub_values` over the values of the 15 flags. Every flag and
case that could reach a create refusal was probed with W, T, hex, `ms1` and `MS1`
values.

No leak in these cases:
- the 15 flags (8 rows plus my probes of `--hot-on`, `--seat-map`, `--word1`);
- `--keys` and `--keys-file`;
- `--seeds` (a phrase plus a typo'd phrase);
- `--passphrase` in both forms;
- the clap-parsed integer flags (`--horizon`, `--anchor-height`, `--min-deposit`,
  `--accept-12-word`, `--accept-seed-language`, `--own-wallet`, `--seed-language`),
  whose errors are scrubbed by clap's path.

Gaps: r2-m-1 and r2-m-2.

**I-4 (fixed on unix; see r2-m-3, r2-m-4).** `ask_secret` is used only for the no-seat
parent's passphrase (`hotrun.rs:229`). A pipe or file stdin is untouched
(`IsTerminal`), and the existing pipe rows still pass.

`m13a_fold_passphrase_prompt_echo_off` drives a real pty and checks three things:
- the echo is off at the question and the passphrase is not on screen;
- the device name is echoed;
- the echo is back after both success and a refusal.

The passphrase buffer is `Zeroizing`. The stdin `BufReader`'s internal buffer is not;
that predates the fold.

**m-1 … n-2 (fixed).**
- **m-1.** The `00000000` warning fires only with fingerprints on. It is mapped (typed
  beside stored) and pinned by `m13a_fold_zero_fingerprint_warned`.
- **m-2.** The manual now reads: "With no answer to the passphrase or the device name
  it refuses; no answer to the own-card question counts as no". It also names the
  echo-off read.
- **m-3.** The 13 named rows now assert the specific text after every exit-code check.
  I scanned each function for a `code(&o, 1|2)` or `code(&mr(…))` not followed by a
  `has`/`refused`/`assert` before the next run, and found none. I also read
  `…_flag_template_preset` and `…_flag_hot_on` in full.
- **m-4.** `m13a_create_flag_small_delta` no longer checks clap's duplicate-flag error.
- **n-1.** `guard.rs` prints `epoch 9,488` in both set-end texts. `m9_guard` and
  `m11_decode` are updated, and so is the `decode_oh_shift` snapshot.
- **n-2.** `…_flag_first_hot_child` pins both E47 texts (another letter, two letters).

**Secrets in new output.**
- `EchoOff` has no `Debug`, and `scrub_values` returns only redacted text.
- The m-1 warning carries a fingerprint, not a key.
- No new `Debug` derive touches `CreateArgs`.

**Cargo.lock and vendor.** `mr-cli` gains `libc` (lock 0.2.189, unix) and `windows-sys`
(lock 0.61.2, the single version already in the lock, windows). Both are vendored, and
`vendor-freshness.sh` passes.

## Gates

Each was captured once under `/home/claude/scratch-m13a-r2/` and grepped.
`cargo-nextest` is not on this box, so the workspace ran under `cargo test`.

| Gate | Result |
|---|---|
| `cargo test --locked --workspace` | exit 0: 1,386 passed, 0 failed, 1 ignored (`m2_port_bch_sweep_full_two_error`, on demand by design) |
| `cargo test --locked --doc` | exit 0: 1 passed |
| `cargo fmt --check` | exit 0 |
| `cargo clippy --locked --all-targets -- -D warnings` | exit 0 |
| `RUSTDOCFLAGS="-D warnings" cargo doc --locked --workspace --no-deps --document-private-items --all-features` | exit 0 |
| `bash ci/repro/vendor-freshness.sh` | exit 0 (md-codec 433 files, miniscript 98 files grounded) |
| M13a TRACE rows by exact name (`-- --exact` over TRACE's 200 `\| M13a \|` names) | 200 of 200 ok, 0 failed; the set that ran equals TRACE's set; each `fn` is defined once |
| M12 TRACE rows by exact name (139 names) | 139 of 139 ok, 0 failed; the set that ran equals TRACE's set; each `fn` is defined once |
| `cargo check --target x86_64-pc-windows-gnu -p mr-cli` | **not run**: toolchain 1.85.0 has only the `x86_64-unknown-linux-gnu` std, and the target cannot be installed offline. In its place, the Windows `off`/`Drop` code was compiled verbatim in a scratch crate against the vendored `windows-sys` 0.61.2 (`Win32_Foundation`, `Win32_System_Console`) and `windows-link` 0.2.1. `cargo check` and `cargo clippy -D warnings` were clean. This checks the signatures and types (`HANDLE = *mut c_void`, `CONSOLE_MODE = u32`, `STD_INPUT_HANDLE`, `ENABLE_ECHO_INPUT`, `INVALID_HANDLE_VALUE`, `BOOL` compared to 0), not linking. The scratch crate is deleted. CI's Windows job remains the real gate. |
| toolkit `make -C docs/manual lint MR_BIN=target/debug/mr` | exit 2. All 145 FAIL lines concern `ms`/`mk`/`md`/`mnemonic`, whose pinned binaries are not on this box. None concerns `mr` or `45-mr.md`. The manual commit changes prose only; no flag changed. |

The tree is clean apart from this report.
