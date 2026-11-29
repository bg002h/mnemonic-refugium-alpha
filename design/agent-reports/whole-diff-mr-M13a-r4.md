# Whole-diff review r4: M13a (`mr create`), r3 fold

Reviewer: independent confirmation review (Claude Opus 5.5), 2026-09-30.
Branch `claude/project-thread-o0042a`, HEAD `e8b19e3`. Scope: `git diff a18deb1..e8b19e3`
(`67c0c2a` RED, `de413af` GREEN, `e8b19e3` docs; `9d007cf`'s `ci/self-hosted/README.md`
ignored) and the toolkit manual commit `0e1d842`
(`docs/manual/src/40-cli-reference/45-mr.md`). The prior review is
`agent-reports/whole-diff-mr-M13a-r3.md` (r3-i-1, r3-m-1, r3-m-2, r3-n-1, r3-n-2).

Probes were throwaway: `crates/mr-cli/tests/zz_probe.rs` (dumped the owner-heir test
arguments, `Cr::new(OH)` plus `--delta-blocks 52560`, then deleted before any gate), and
Python scripts that drove `target/debug/mr` with word lists read from
`vendor/bip39/src/language/*.rs`. About 7,000 runs in total. All probes are deleted, and
the tree is clean apart from this report.

## Verdict

**RED**: 0 Critical, 2 Important, 3 Minor, 2 Nit.

The r3 fold does what it says for `create`'s flag values. I fed a 12-word and a 24-word
phrase in all ten lists, in NFKD, NFC, upper case and accent-less form, through every
listed flag and several value shapes. No word came back, and no run was accepted.
`--slots` now quotes a mistyped row of operation names and still masks a phrase
(r3-m-1 fixed). The noecho ordering is right (r3-n-2 fixed).

The scrub has two other paths, though, and neither got the new rules. The first is the
scrub of clap's usage errors. The second is the redaction of template parse errors. Both
still echo a whole secret in forms that E47 and the manual now say are covered:
- a Chinese phrase typed without spaces (the usual way to write it);
- a phrase with one typo in every word, or with a stray token;
- an xprv, tprv, ms1, hex or WIF string with a trailing `.`, quotes or brackets.

The brief treats any secret on stdout or stderr as Important, so these are r4-i-1 and
r4-i-2. Neither was introduced by this fold: `scrub_clap_error` and `redact_secrets` are
unchanged apart from `secret_kind`'s normalisation. But the fold's new wording in E47 and
the manual makes them false claims.

## Critical

None.

## Important

### r4-i-1: clap's usage errors echo a whole run-together or typo'd phrase, and a secret key with punctuation around it

`crates/mr-cli/src/common.rs:761-830` (`scrub_clap_error`). A candidate is an argument,
or one of its `=`/`,` parts, that `seed_like` or `secret_kind` accepts. Neither of those
has the value rules from r2 and r3 (`value_secret`): tokens split on any
non-alphanumeric, near words, and words run together.

Probes: `mr create <OH> … <X>` as an extra positional argument (clap's "unexpected
argument"), `--<X>` (unknown flag) and `--min-lead <X>` (bad value). Each exits 2 and
prints the value whole:
- **A Chinese phrase with no spaces**, which is how Chinese is normally written, for
  example `魏稳王用亡旬偏拜浆里风坐`. This gives
  `error: unexpected argument '魏稳王用亡旬偏拜浆里风坐' found`. Forgetting `--seeds`
  in front of a phrase is a plausible slip, and this is the same class as r3-i-1: a
  whole phrase in its natural form. The same phrase is masked when it has spaces.
- An English, French or Korean phrase run together
  (`alwayswristspraycombine…kidney`, `nébuleuxraisin…tétine`, `분리최상소금…농촌`).
- A phrase with one typo in every word (`alwayq wrisq spraq …`, `분리q 최상q …`).
- `tprv8Zgx…UbK.`, `"tprv…"`, `(tprv…)`, `tprv…!x`, `x=tprv…;` and `--tprv…`, and the
  same shapes for an ms1 string, 64-digit hex and a WIF. The same key with nothing
  around it is masked. E47 says of the flag rule that "trailing punctuation hides
  nothing", but that is only true for `create`'s own refusals.

E47 ("as clap's errors show it") and the manual paragraph (`45-mr.md:411-424`: "A
refusal … never quotes a value … one typo in every word …, other punctuation, or no
spaces at all") therefore do not hold for clap's refusals.

Fix: in `scrub_clap_error`, add each argument as a candidate when `value_secret(arg)`
finds anything, and also each argument with its leading `-` characters removed, each
`=`/`,` part, and each run and token that `value_secret` returns. clap quotes the
argument whole, so the existing marker and edge test still anchors the match. Add RED
rows for three things:
- a Chinese phrase with no spaces as a positional argument;
- a typo in every word;
- `tprv….` and `--<hex>`.

`mr units` and the other verbs share this scrub, so they get the fix too.

### r4-i-2: a template's parse error echoes a phrase with a stray token or typo, and a key with punctuation

`crates/mr-cli/src/create.rs:441-450` (`template_failure`) and
`crates/mr-cli/src/common.rs:404-442` (`redact_secrets`). A template that contains `(`
has its library error passed through `redact_secrets`. That function masks a quoted
piece or a run only when `secret_kind` names it, which needs every token to be a list
word, or the whole piece to be a key. Probes, each exiting 1 with the text shown:
- `wsh(pk(@0 <12 words> x))` gives `at derivation index '* atom patient … mind x':
  invalid child number format`, with all 12 words shown. The same happens for a stray
  token in front, one mistyped word (`octoberq`), every other word mistyped, a stray
  letter after each word, and junk between each pair of words. It happens for each
  Latin list.
- `<12 words> wsh(pk(@0))` gives `unrecognized name 'atom patient … mind wsh'`, with
  all 12 words shown.
- `wsh(and_v(v:pk(@0),<phrase with one typo>))` gives `unrecognized name '…'`, with
  11 or 12 words shown.
- `wsh(pk(@0 tprv….))`, `wsh(and_v(v:pk(@0),x=<hex>;))`, `…,<WIF>!x`: the whole key is
  shown.
- A smaller leak in the same path: `wsh(pk(<phrase>))` in a CJK, Korean or accented
  list gives `invalid character '棋' (position 7)`. That is one whole word of a Chinese
  phrase, or one character of the others.

The brief lists the template among the inputs to check, and the manual's "A refusal …
never quotes a value" covers it. The same whole phrase given to `--role` is masked, so
the two paths disagree.

Fix: after `redact_secrets`, pass the text through
`scrub_values(&text, &[input])`, so the template itself is treated as one of the values
`value_secret` examines. Better still, use `value_secret` in place of `secret_kind`
inside `redact_secrets`, for the quoted pieces and the runs. For the
`invalid character` text, mask the character when the template holds a CJK or Hangul
run, or when `value_secret(input)` is `Some`. `units.rs:14-22` shares the pattern. Add
RED rows for a stray token, one typo, and `tprv….` inside a descriptor.

## Minor

### r4-m-1: `--role` accepts a name that looks like a secret and prints it on stdout

`crates/mr-codec/src/kits.rs:208` (name check: only whitespace and similar are refused),
printed by `create`'s kit lines.

`--role "tprv8Zgx…UbK=cosigner:A"` exits 0 and prints
`kit tprv8Zgx…UbK (co-signer):` on stdout. The same happens for an ms1 string, 64-digit
hex, a WIF, a hyphen-joined phrase (`niebla-eludir-…-talar`) and a phrase run together.
A name with spaces is refused and masked. This is not a refusal, so E47's rule does not
cover it, and a user has to put the secret where the name goes. It is still a secret on
stdout, reached by a transposition (`<secret>=role` for `role=<secret>`).

Fix: refuse a role name for which `value_secret(name)` is `Some`, naming it by kind
("the name looks like …; a name is a free label").

### r4-m-2: E47's residual understates what "up to 11 words" means, and misses Chinese with a letter on every other word

`design/SPEC_ERRATA_mr_v0_1.md:2672-2683`.

(a) Eleven of 12 words, in order, are the seed in effect. The twelfth word is one of
2,048, the checksum cuts that to about 128, and a card that declares fingerprints makes
it unique. The limit is still acceptable as a recorded limit, because reaching it needs
two unusual corruptions at once: a junk token that is not within one letter of a list
word between every pair, and a missing word or a word with two typos. The text should
say plainly that such a value can reveal the seed, not "up to 11 words".

(b) E47 says the rule covers "one typo in every word or every other word", and the
residual names only a Chinese phrase with "a letter glued to each character". A Chinese
phrase with a letter glued to every other character (`纵 瑞q 将 义q …`) is also shown
whole through `--role` and `--round`. The single characters are separated by glued
tokens, so there is no run of 3. `near_word` needs 4 characters, and the two-in-three
density is not met.

Fix: reword the residual to cover both points. For (b), the rule could instead count a
one-character token plus one ASCII letter as a near word in the Chinese lists.

### r4-m-3: the manual's new paragraph claims coverage the build does not have

`/home/claude/mnemonic-toolkit/docs/manual/src/40-cli-reference/45-mr.md:411-424`
(`0e1d842`). The paragraph says a refusal never quotes a value that looks like seed
words "… with a stray word, one typo in every word …, other punctuation, or no spaces at
all". That is false for clap's refusals (r4-i-1) and for the template (r4-i-2). Once
those are fixed, the paragraph is accurate apart from r4-m-2's residual, which it
describes fairly ("a phrase broken up by heavier mistakes … could show some of its
words"). Update it in lockstep with the fixes, or narrow it to "a flag's value" until
then.

## Nit

### r4-n-1: the run-together rule masks ordinary compound names and calls them "3 words"

`crates/mr-cli/src/common.rs:555-581` (`run_together`). These give
`` `--role <seed words (3 words, not echoed)>` ``:
- `--role basementsafe=wizard:A`
- `safedepositbox`
- `homeoffice`
- `officedesk`

A 3-word name with separators (`home-safe-box`) was already masked by the run rule, so
this is the known conservatism, now reaching single tokens. The reason (`unknown role
wizard`) is still printed. Of 91 common names and compound labels I tried, these were
the only ones masked; `jean-pierre`, `bank-box`, `home-safe`, `christopher` and
`carol_smith` are quoted. Acceptable. You could consider "3 or more whole words" (no
4-letter prefixes) for tokens under about 16 characters.

### r4-n-2: a `--slots` row of operation names in capitals is masked

`crates/mr-cli/src/create.rs:460-476` (`slots_secret`). `Op` parsing is case-sensitive,
so `Keep Keep Keep kepp` and `KEEP OFF OPEN OPNE` are not grammar tokens. They are list
words, so the line is masked (`<seed words (3 words, not echoed)>: not a row
operation`) and the reason is dropped. The lowercase forms are quoted with their reason
as E47 says. Lower-case the name before the `Op` parse in `grammar`.

## Confirmation of the r3 findings

- **r3-i-1: fixed for `create`'s flag values.**
  - What changed:
    - `list_word` now goes through `mr_codec::seeds::match_word`: NFKD on both sides,
      the stripped form, and a Latin list's 4-letter prefix.
    - `word_char` counts combining marks as part of a word.
    - `scrub_values` replaces each candidate in NFC and NFKD, and in upper and lower
      case.
  - Sweep: all ten lists × {12, 24} words × {NFKD, NFC, upper, accent-less; for
    Japanese also ASCII spaces}. Each went through:
    - `--role` (in 3 shapes), `--round` (3), `--bundle-account` (3), `--hot-child` (3),
      `--retire-child` (2), `--compromised`, `--first-hot-child`,
      `--accept-typed-letter` (2), `--slots` (3 line shapes);
    - `--sibling`, `--bundle-card`, `--hot-on`, `--seat-map` (2), `--sibling-keys`,
      `--word1` (2), `--template-preset`;
    - the template (3 shapes), `--delta-blocks`, `--min-lead`, `--own-wallet`, an
      extra positional argument and an unknown flag.
  - Result: 3,116 runs. No phrase word was shown except through the template
    (r4-i-2), and no run exited 0.
  - The only other word shown was `--word1 @0=<phrase>`'s "nearest: …" list. That is
    spec §5c's `--word1` nearest-words refusal (E29, r26 N7): the spec requires it, and
    it only suggests words to the person who typed word 1.
  - Evasion sweep (all lists × 17 shapes, 2,890 runs): stray token, one typo, every
    other word mistyped, every word mistyped, a stray letter after each word, hyphens,
    commas, run together, 4-letter prefixes (lower and upper case), trailing
    punctuation, quotes, junk after every second word, junk after every word, numbered
    words, newlines. All were masked through the flags, except the Chinese cases
    (r4-m-2(b)) and the clap and template paths (r4-i-1, r4-i-2).
  - `secret_hits` compares in NFKD and lower case, and counts combining marks as part
    of a word. `m11_golden_guard_self_test` plants a Korean phrase and a French phrase
    in NFC; without the NFKD pass neither would be found, since the lists are NFKD.
- **r3-m-1: fixed.**
  - These rows are quoted with their reason:
    - `keep keep keep kepp` ("kepp")
    - `keep off open opne`
    - `scale open off bogus:1`
    - `scale:-1 scale:+2 scale:3 scal`
    - `set-wait:5 add-wait:3 shift:1 keep kepp`
  - A phrase on its own line is masked, and so is one mixed with `keep` tokens.
  - `keep keep abandon ability` is masked (2 words once the grammar tokens are set
    aside), as E47's "wholly two or more list words" rule says.
  - Capitals: r4-n-2.
- **r3-m-2: fixed for flag values; the residual is recorded.**
  - `near_word` catches every word or every other word mistyped by one letter, and a
    stray letter after each word. `run_together` catches words with no separator.
  - Clap and template: r4-i-1, r4-i-2. Residual: r4-m-2.
- **r3-n-1: fixed.** E47 now says "wholly two or more list words" and "not wholly list
  words and has no run of three", which matches `secret_kind` and `value_secret`
  (`home-safe=wizard:A` is quoted: the value as a whole is not wholly words).
- **r3-n-2: fixed.**
  - `restore` clears `ACTIVE` before its `tcsetattr`.
  - `resume` and the end of `stop` re-apply the quiet settings only while `ACTIVE` is
    set, so a stop or continue landing after the store cannot turn the echo off again.
  - `restore_and_reraise` and `stop` restore unconditionally. That is sound because
    `SAVED` is valid whenever either handler can run:
    - `off` writes `SAVED` and `QUIET` before `ACTIVE` and before any `sigaction`
      installs a handler;
    - `restore` puts each replaced action back;
    - a failed install leaves `old[k] = None` and no handler;
    - `ask_secret` never nests an `EchoOff`;
    - nothing in `mr-cli` or `mr-codec` spawns a thread.
  - A stop inside `restore`, after the store, leaves SIGTSTP at `SIG_DFL` (it does not
    reinstall itself); `restore`'s loop then puts back the old action. Correct.
  - Every call in the handlers is async-signal-safe under POSIX.1-2017: `tcsetattr`,
    `signal`, `raise`, `sigaction`, `sigemptyset`, `sigaddset`, `pthread_sigmask`, and
    lock-free atomics.
  - Windows: `on_ctrl` (`noecho.rs:112-122`) restores unconditionally. It is registered
    after `HANDLE_SAVED`/`MODE_SAVED` are stored and removed after `restore`'s
    `SetConsoleMode`.
    - Checked against vendored `windows-sys` 0.61.2:
      - `PHANDLER_ROUTINE = Option<unsafe extern "system" fn(u32) -> BOOL>`
        (`Win32/System/Console/mod.rs:406`);
      - `SetConsoleCtrlHandler(PHANDLER_ROUTINE, BOOL) -> BOOL` (`:70`);
      - `SetConsoleMode(HANDLE, CONSOLE_MODE) -> BOOL` (`:75`);
      - `BOOL = i32` (`core/mod.rs:6`);
      - `HANDLE = *mut c_void`.
    - The unused `AtomicBool` import is gone.
    - A handler thread that races a later `off` would store the same console's handle
      and mode, which is harmless.
    - I did not compile or run this module. The toolchain here has no Windows std; the
      Windows CI job covers it.
- **The `unicode-normalization` dependency: consistent.**
  - `crates/mr-cli/Cargo.toml` adds `{ workspace = true }`. The workspace pins
    `0.1.22`, the lock resolves `0.1.25` (already used by `mr-codec`), and
    `vendor/unicode-normalization` is 0.1.25.
  - The only lock change is the new `mr-cli -> unicode-normalization` edge; no package
    is added.
  - `vendor-freshness` passes.

Manual `0e1d842`: prose only; no flag changed. Accurate for flag values, but see r4-m-3.

## Gates

Each gate was run once and its output captured under `/home/claude/scratch-m13a-r4/`,
then grepped. `cargo-nextest` is not installed, so `cargo test` was used. No run used
`--release`. `target/debug/incremental` was removed first to free disk space.

| Gate | Result |
|---|---|
| `cargo test --locked --workspace` | exit 0; 1,414 `... ok` lines; 0 failed; 1 ignored (`m2_port_bch_sweep_full_two_error`, on demand) |
| `cargo test --locked --doc` | exit 0; 0 failed |
| `cargo fmt --check` | exit 0 |
| `cargo clippy --locked --all-targets -- -D warnings` | exit 0; no warnings |
| `RUSTDOCFLAGS="-D warnings" cargo doc --locked --workspace --no-deps --document-private-items --all-features` | exit 0; no warnings |
| `bash ci/repro/vendor-freshness.sh` | exit 0 ("vendor/ satisfies Cargo.lock and both git sources are grounded") |
| M13a TRACE rows by exact name (`cargo test --locked --workspace -- --exact <names>`, one run with the M12 rows) | 228 rows in TRACE (`\| M13a \|`), 228 distinct; 228/228 `test <name> ... ok` |
| M12 TRACE rows, same run | 139 rows, 139 distinct; 139/139 ok; 367 `ok` lines in the run = 228 + 139 |
