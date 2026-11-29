# Whole-diff review r3: M13a (`mr create`) r2 fold

Reviewer: independent confirmation review (Claude Opus 5.5), 2026-09-30.
Branch `claude/project-thread-o0042a`, HEAD `1d6acca`. Scope: `git diff bed21aa..1d6acca`
(`af1c4b9` RED, `87c6abd` GREEN, `1d6acca` docs) and the toolkit manual commit `f97b10e`
(`docs/manual/src/40-cli-reference/45-mr.md`). The prior review is
`agent-reports/whole-diff-mr-M13a-r2.md` (r2-m-1 ... r2-m-4, r2-n-1 ... r2-n-3).
Probes were throwaway (`crates/mr-cli/tests/zz_probe.rs`, and Python driving
`target/debug/mr`); all are deleted and the tree is clean apart from this report.

## Verdict

**RED**: 0 Critical, 1 Important, 2 Minor, 2 Nit.

Each r2 finding is fixed and has a test that fails without the fix, except that the
r2-m-1 scrub still leaks a whole seed phrase typed in the natural (precomposed) Korean
form (r3-i-1). That is a secret in an error, so it is Important by the brief. The fix
also introduced one over-redaction (r3-m-1): a mistyped `--slots` row is masked.

## Critical

None.

## Important

### r3-i-1: a precomposed Korean phrase (and some Japanese and French words) is not recognised, so it is echoed whole

`crates/mr-cli/src/common.rs:447` (`list_word`), used by `value_secret` (`:470`) and by
`secret_kind` (`:387-396`), which has the same raw `contains` test.

`list_word` lowercases the token and looks it up as typed. The word lists are stored in
one Unicode form, and BIP-39 input is NFKD-normalised elsewhere (`mr_codec::seeds`
normalises before lookup, `seeds.rs:198`, `:357`, `:1194`). A phrase typed in NFC, which
is what a keyboard produces, therefore does not match.

Probe (12 words per language, NFC as typed; run
`mr create <OH> ... --role "carol=cosigner:<phrase>"`, exit 1):
- Korean NFC: **all 12 words are printed** twice in the refusal
  (`` `--role carol=cosigner:가르침 계단 국민 … 앞날` `` and again as the bad letter list).
  The NFKD form is scrubbed.
- Japanese NFC: the count is 9 of 12 (`<seed words (9 words, not echoed)>`), so 3 words
  are not recognised as list words (voiced kana); the run rule masks the recognised runs
  but a word between two unrecognised ones stays visible. French NFC and NFKD: 11 of 12,
  the same effect for a word with an accent.
- English, Spanish, Italian, Chinese: covered.

So E47's "No refusal echoes a secret" and the manual's "never repeats a value ... that
looks like seed words" do not hold for a Korean phrase. The value was typed on this
terminal as argv, so the impact is bounded as in r2-m-1, but the brief treats any secret
in output as Important, and r2-m-1 was filed for exactly this class.

Fix: compare NFKD-normalised, lowercased forms on both sides (build the set of list words
once, normalised, through the `mr_codec::seeds` helper that already does this). Apply it
in `secret_kind` too, since `redact_secrets` and the clap scrub share it. Add a RED row
per language with an NFC and an NFKD phrase, asserting no word appears.

## Minor

### r3-m-1: a mistyped `--slots` row made of BIP-39 operation names is masked, hiding the line the user must fix

`crates/mr-cli/src/create.rs:534` (`secret_line`), via `value_secret`'s 3-word run rule
(`common.rs:470-506`).

Row operations `keep`, `off`, `open` and `scale` are BIP-39 words, so a row of three or
more of them is "seed words". Probe with `--slots` files:
- `keep keep keep kepp` gives `--slots …: <seed words (3 words, not echoed)>: not a row
  operation`;
- `keep off open opne` gives the same;
- `scale open off bogus:1` gives the same.

The user gets no line and no reason (`{e}` is dropped) for an ordinary typo on a
3-or-more-unit template. Before the fold, `secret_kind` needed every token to be a list
word, so these lines were quoted. The new test `m13a_fold_r2_slots_file_not_echoed`
covers only `kepp` (one unit).

Fix: for `--slots`, keep the secret test but name the line number and the reason
(`{e}` carries the bad operation only when it is not itself a secret), or exempt lines
whose every token is a row-operation name or `name:digits`.

### r3-m-2: the scrub misses phrases whose list words are never three in a row

`crates/mr-cli/src/common.rs:487-506` (`value_secret`).

The run and density rules need 3 adjacent list words, or 12 tokens two in three of
which are words. Probed with a 24-word test phrase, in `--role carol=cosigner:<value>`
(each exits 1 with the phrase text shown):
- every second word mistyped (`…q` appended): the 12 intact words are printed;
- a stray single letter after each word (`once a name a able a …`): all 24 words printed;
- the words run together with no separator: printed (unrecognisable as tokens).

These are deliberate evasions or heavy corruption, not the one-typo case that r2-m-1
named (which is fixed: hyphen, `;`, tab, digit-prefixed, stray token, one typo, 12-word
prefix all masked). E47 states the rule precisely, so the claim is honest for the
written rule, but the manual's "never repeats a value that looks like ..." is wider. Fix
or accept: count list words anywhere in a value of 12 or more tokens (drop the 2/3
density), or file it.

## Nit

### r3-n-1: E47 says a value with two list words is quoted as given; it is not

`design/SPEC_ERRATA_mr_v0_1.md` (E47, "A value with at most two list words in a row (a
name such as "uncle bob") is quoted as given") against `common.rs:397`
(`secret_kind`: 2 or more alphabetic tokens, all list words).

`--round "@0=old man"` and `--round "@0=keep off"` print
`` `--round <seed words (2 words, not echoed)>` ``. "uncle bob" is quoted only because
"bob" is not a list word. The behaviour (mask whole values of 2+ list words) is old and
reasonable; the sentence is wrong. Reword it to "a value that is not made wholly of list
words and has no run of three".

### r3-n-2: a window between `tcsetattr` and `ACTIVE.store(false)` in `sys::restore`

`crates/mr-cli/src/noecho.rs` (`restore`): `tcsetattr(saved)` then `ACTIVE.store(false)`.
A SIGCONT landing between the two runs `resume`, which re-applies the quiet settings
after the restore; the echo then stays off. A SIGINT landing after the store but before
the `tcsetattr` skips the handler's restore. Both windows are a few instructions wide
and need a signal at exactly that point (one is a `kill -CONT` sent as the run ends).
Fix if wanted: block the four signals with `pthread_sigmask` around `restore`.

## Confirmation of the r2 findings

- **r2-m-1 (fixed except r3-i-1, r3-m-2).** `value_secret` finds base58, hex and ms1
  tokens split on any non-alphanumeric, and runs of 3 or more list words. The 8
  `m13a_fold_r2_scrub_*` rows would fail without it. Plain values are still quoted
  (`carol=wizard:A`, `@0=abc`, `uncle bob=wizard:A`, `/home/scratch/tunnel=wizard:A`).
  Names of 3 list words (`sun sea day`) are masked: a deliberate conservatism.
- **r2-m-2 (fixed; see r3-m-1).** The `--slots` line is masked by `secret_line`; a plain
  `kepp` is quoted. `m13a_fold_r2_slots_file_not_echoed` fails without the fix.
- **r2-m-3 (fixed).** `sys::off` reads the old disposition and leaves `SIG_IGN` alone;
  `m13a_fold_r2_ignored_signal_stays_ignored` drives a pty with SIGHUP and SIGINT ignored
  and asserts the run lives, then SIGTERM still ends it with the echo restored.
- **r2-n-1 (fixed).** `stop` (SIGTSTP) restores, resets to the default action, unblocks,
  `raise`s, and on return reinstalls itself and re-applies the quiet settings; `resume`
  (SIGCONT) re-applies them for a SIGSTOP. Only `tcsetattr`, `sigaction`,
  `sigemptyset`, `sigaddset`, `pthread_sigmask`, `signal`, `raise` and lock-free atomics
  are called in handlers: all async-signal-safe. `SAVED` and `QUIET` are written before
  `ACTIVE` is set. `restore_and_reraise` leaves the signal blocked during the handler, so
  the `raise` is delivered on return with the default action. `m13a_fold_r2_stop_continue_keeps_echo_off`
  fails without `resume`. The terminal is restored on the normal path (Drop), the panic
  unwind (Drop), each ending signal, and a stop. Only SIGKILL and the r3-n-2 window leave
  it off.
- **r2-m-4 (fixed).** Read against vendored `windows-sys` 0.61.2:
  `PHANDLER_ROUTINE = Option<unsafe extern "system" fn(u32) -> BOOL>`,
  `SetConsoleCtrlHandler(PHANDLER_ROUTINE, BOOL)` (`Win32_System_Console`), `BOOL = i32`
  in `windows_sys::core`. `on_ctrl` matches, restores once and returns 0 (FALSE) so the
  default handler ends the run; `off` stores handle and mode before `ACTIVE`, and a failed
  `SetConsoleMode` restores and returns `None`, which becomes `Echo::Shown` with the
  warning. The `win` module was compiled verbatim in a scratch crate against the vendored
  crates (`cargo check` and `cargo clippy -D warnings` clean); it is deleted. Linking and
  behaviour are CI's Windows job (the toolchain has no Windows std). The warning text is
  pinned by `m13a_fold_r2_echo_shown_warning`; the `Shown` path itself is not run on a
  terminal in any test.
- **r2-n-2 (fixed).** `kitrun::merge` returns the notes; `run_numbered` prints them just
  before `bundle list`. `m13a_fold_r2_bundle_merge_note_with_list` checks a refused run has
  no note and a minted run has it once, immediately before the list. E47 is amended.
- **r2-n-3 (fixed).** The axis, horizon, table, guardrails and spending cost move above
  `hotrun::history`/`plan`. `guards` and `cost_lines` take no report and take the same
  inputs as before, so no output changes on a minted run (the golden and M13a rows pass).
  `m13a_fold_r2_questions_after_template_refusals` shows the device question absent on the
  cost and the minimum-delta refusals and present on a clean run. The order now puts a
  template refusal before a hot-child parent or role refusal when both apply; E47 states
  the new order.

Manual `f97b10e`: prose only, no flag changed; it matches the behaviour except the
"never repeats a value" wording (r3-i-1, r3-m-2).

## Gates

Each captured once under `/home/claude/scratch-m13a-r3/` and grepped. `cargo-nextest` is
not installed, so `cargo test`; no `--release`.

| Gate | Result |
|---|---|
| `cargo test --locked --workspace` | exit 0; 1,396 `... ok` lines, 0 failed |
| `cargo fmt --check` | exit 0 |
| `cargo clippy --locked --all-targets -- -D warnings` | exit 0 |
| M13a TRACE rows | 210 rows in TRACE (`\| M13a \|`), 210 distinct names; each appears as exactly one `test <name> ... ok` in the captured workspace run (0 missing, 0 duplicated) |
| Windows `win` module vs vendored `windows-sys` 0.61.2 | type-checks and clippy-clean in a scratch crate (deleted); not linked or run |
