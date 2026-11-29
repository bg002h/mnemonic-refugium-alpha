# Whole-diff review r6: M13a (`mr create`), r5 fold (the allowlist)

Reviewer: independent adversarial review (Claude Opus 5.5), 2026-09-30.
Branch `claude/project-thread-o0042a`, HEAD `6c28f07`. Scope: `git diff af6e1ae..6c28f07`
(`e5f238a` RED, `a9e5726` GREEN, `6c28f07` docs) and the toolkit manual commit `ddd1afc`
(`docs/manual/src/40-cli-reference/45-mr.md`). The prior review is
`agent-reports/whole-diff-mr-M13a-r5.md` (RED: r5-i-1 … r5-i-4, r5-m-1 … r5-m-3, r5-n-1,
r5-n-2). The fold replaces the output scrub with an allowlist in every verb, so this is a
full review.

Method:
- **Before/after replay.**
  - I built `8f00416` (the snapshot baseline) in a temporary worktree
    (`/home/claude/wt/r6-base`, with its own `target/`).
  - I replaced `target/debug/mr` with a logging wrapper and ran 33 CLI test binaries
    (`m1_cli`, every `m11_*`, `m12_*` and `m13a_*` except `m13a_fold_r5`). This logged
    2,340 invocations, 1,787 of them distinct (argv and stdin).
  - I replayed each distinct invocation against both binaries, then restored the real
    binary and checked it by `cmp`.
- **Probes.** Scripted probes drove the HEAD binary:
  - every r3–r5 secret shape (phrases in several lists and joins, ms1 in all its
    corruptions, xprv/tprv, WIF, hex with and without `0x`, decimal digits);
  - 36 template shapes × 8 secrets, through `units` and `create`;
  - a phrase made only of words that are both BIP-39 and `vocab.rs` words;
  - `mr1`/`md1`/`mk1`-prefixed secrets in every card and key slot;
  - near-ms1 `--seeds` values through `verify`, `export` and `member`;
  - labels at the label-test thresholds;
  - `/dev/full`, `| head`, `>&-`, `--help` and `--version`.

The worktree, its `target/`, the wrapper, the logs and all probes have been deleted. The
gate captures remain under `/home/claude/scratch-m13a-r6/`. The tree is clean apart from
this report.

## Verdict

**RED**: 0 Critical, 1 Important, 2 Minor, 5 Nit.

The allowlist works almost everywhere. The r5 Importants are all closed:
- clap's errors no longer carry any value;
- templates and the report print as they did at `8f00416`;
- no word is masked in ordinary output;
- `0x` and grouped keys are caught by the label test.

In the replay, the only stdout lines that differ from `8f00416` on a successful run are
the two path lines the fold chose to hide. Successful runs have identical stderr and
identical exit codes; the only exit-code changes are the r4 label refusals. The 36 × 8
template grid showed nothing outside the exceptions.

One parser accepts an unbounded hex string as a "public typed value" and quotes it back
(r6-i-1). That breaks the guarantee E47 states for exactly the shape a private key or hex
entropy takes.

## Critical

None.

## Important

### r6-i-1: `export --next <k>:<prefix>:<e>/<s>` quotes a digest "prefix" of any length, a 64-hex key included

`crates/mr-codec/src/export.rs:419` (`parse_member`: `p.len() >= 8`, lower-case hex, no
upper bound) and `export.rs:482` (`resolve_prefix`: `` "`{p}` is the start of no given
card's digest" ``). The CLI reaches it at `crates/mr-cli/src/export.rs:286`, and
`Failure::from` prints the text as it is: `public_text` falls through to `quiet_chars`,
which only strips a quoted character.

Scenario (reproduced on the HEAD binary, a successful two-`--card` `export` run from
`m12_*`, with `--next` added):

```
--next 1:482a90a29b9fa5ff0c11e2d34a5b6c7d8e9f00112233445566778899aabbccdd:0/0
mr: `482a90a29b9fa5ff0c11e2d34a5b6c7d8e9f00112233445566778899aabbccdd` is the start of no given card's digest
```

A user pasting the wrong clipboard entry, or hex entropy, into the target slot gets it
back whole on stderr, exit 1.
- A card digest has 16 hex digits (`card digest: 01a0adbdf3d19c6e`), so a prefix longer
  than 16 can never match. Quoting it serves no purpose.
- E47's list of public typed values names "an 8-hex-digit fingerprint, a 16-hex-digit set
  id". It does not name an unbounded hex run. `key_kind` itself calls hex of 32 digits or
  more a key.
- The r5 guard (`m13a_fold_r5_guard_every_verb`, case "export --next target") plants its
  value as the whole target (`1:{x}`). That value fails to parse and is never quoted, so
  the `1:{x}:0/0` shape is not covered.

Fix:
- In `parse_member`, accept a prefix of 8 to 16 lower-case hex digits only. Change the
  refusal to "the prefix is 8 to 16 lower-case hex digits". The clap path already names
  the value by position, so nothing is echoed.
- Or, in `resolve_prefix`, quote `p` only when `p.len() <= 16`, and otherwise say "the
  prefix given (N hex digits; a digest has 16)".
- Add a guard case `export --next 1:<x>:0/0` with two cards, and a case with one card
  (the `Some(p)` branch is reached there too), planting the r4 key shapes and a 64-hex
  value.

## Minor

### r6-m-1: E47's "byte for byte, except the slot table's line" misses the `--heir-file` line

`design/SPEC_ERRATA_mr_v0_1.md:2701-2702` says an ordinary run prints what `8f00416`
printed, "except the slot table's line". The replay shows a second stdout change on
successful runs, in `export` with `--heir-file` (9 invocations,
`crates/mr-cli/src/export.rs:520`):

```
-heir file written: /home/claude/refugium-build/target/tmp/m12-heir/history.txt
+heir file written (the `--heir-file` path)
```

The same bullet does list "heir file written (the `--heir-file` path)" among its examples,
so this is a wording error, not a hidden change. But the statement is wrong as written,
and no `*_unchanged` row covers `export`. The spec (§7 `--heir-file`, L9467-9496) does
not fix this text, so hiding the path is allowed; it only costs the user a confirmation
of where the file went.

Fix: "except two lines that named a file by its path: the slot table's (`create
--slots`) and `export`'s heir-file line". Optionally add an `export --heir-file`
`*_unchanged` row. FOLLOWUPS `mr-m13a-allowlist-refusal-texts` already lists it.

### r6-m-2: the label residual is still described by one example; the manual misses the one-corruption case r5-m-1 named

Locations:
- `design/SPEC_ERRATA_mr_v0_1.md:2733` ("11 words of 12, each separated by a token that
  counts for nothing");
- `45-mr.md` (`ddd1afc`, "a missing word or two typos in one word, and a junk word between
  each pair").

r5-m-1 asked for the general rule, and for the single pattern that shows half a phrase.
Probe: `--role abandon-abiltyy-able-abuot-above-absnet-absorb-abstrcat-absurd-abuze-access-acident=creator:A`
(every other word mistyped twice) passes `label_secret`, so the name would be printed on
the kits with 6 exact words.

The residual is now confined to two labels, which is acceptable as a recorded limit. It
also reaches stderr: a refusal that names the participant quotes the name
(`m13a_fold_r5_role_name_in_refusal`), while E47 says "can reach the kits".

Fix, in both texts:
- "a phrase of which fewer than 12 words count loosely and no three stand together, for
  example every other word mistyped twice (6 words shown) or a junk word after each of
  11 (11 shown)";
- "printed on the kits and in a refusal that names the participant".

## Nit

### r6-n-1: "(not echoed)" followed by the value

`crates/mr-cli/src/common.rs:1043` together with the source text. When a value parser's
own reason quotes a number, the line contradicts itself:
- `invalid value for '--time <T>' at position 12 (not echoed): 4294967296 is not in
  0..=4294967295` (clap's ranged parser);
- `invalid value for '--epochs <a..b>' at position 9 (not echoed): 3..2: a must not
  exceed b` (`parse_epochs`).

Both are numbers, so they are public under E47. Fix: drop "(not echoed)" when the reason
quotes the parsed number. Alternatively, reword `parse_epochs` to "the first epoch must
not exceed the second" and map clap's range reason to "not in 0 … 4,294,967,295".

### r6-n-2: an out-of-range placeholder quotes its digits, however many

`crates/mr-codec/src/template.rs:100` (`@{digits} is out of range`, `digits` unbounded;
`PlaceholderSyntax` is passed through with `words = false`). For example,
`units 'wsh(pk(@12345678901234567890123456789012345678901234567890))'` prints all 50
digits, and `@482a90…` prints `@482`.

A number is on the allowlist and decimal is no usual secret form, so this is a nit. But
the value did not parse as a number (it overflows `u32`). Fix: quote `@{digits}` only
when it parses as a `u32`, and otherwise say "a placeholder number above @31".

### r6-n-3: one flag, two ways to count

`crates/mr-cli/src/create/sibling.rs:86` (`` `--sibling` number 1 ``,
`` `--bundle-card` number 1 ``) against `common::nth` everywhere else
(`` `--keys` value 1 ``, `` `--role` value 2 ``). Use `nth` for both.

### r6-n-4: two positions in one template refusal

A non-ASCII character in a template prints `template: at character 45: … invalid
character (position 182)`: `mr`'s 1-based character count in the typed text beside
miniscript's byte offset in the text after key substitution. `locate` also reports the
first occurrence of the quoted piece, which may not be where the parser failed.

Fix: drop the parser's `(position N)` when a character is named, or name only one of the
two.

### r6-n-5: `role_why` restates the library's role grammar

`crates/mr-cli/src/create.rs:442`. It restates `mr_codec::kits::parse_role`'s checks
(`kits.rs`) to rebuild the reason without the value. If the library grows a rule, the CLI
falls through to "not a role". Fix: give `Error::RoleGrammar` a value-free `why` (an enum
or position-only text) and print it. Otherwise add a row that feeds every `RoleGrammar`
branch through `create` and asserts none reaches "not a role".

## The r5 findings and E47

- **r5-i-1: fixed.** `clap_message` (`common.rs:1021-1191`) builds every clap error from
  its kind, the argument's name and the grammar's names, and gives a position for the
  value.
  - Probes used diluted phrases, grouped ms1 behind a label, tprv and 0x/grouped hex.
  - They went in as a positional, `--<x>`, `-<x>`, `--x=<v>` for another verb's flag,
    `--prese=<v>` (suggestion), a subcommand typo and `-- <x>`.
  - None echoed the value. The tips quote grammar names only.
- **r5-i-2: fixed.** Templates are parsed, not scrubbed. The NUMS, `older()`-12, decaying
  and stress templates match their `8f00416` snapshots (the `*_unchanged` rows pass, and
  the replay agrees).
- **r5-i-3 and r5-m-3: fixed.** No per-word masking exists any more. Block table, kits,
  `seat` prose and `--word1` lines are identical to `8f00416` in the replay.
- **r5-i-4: fixed for labels.** `label_secret` catches `0x`, `:`/`-`/space-grouped hex, a
  grouped WIF and grouped tprv. Elsewhere such a value is never quoted at all.
- **r5-m-1: partly done.** The general statements are right apart from r6-m-1 and r6-m-2.
- **r5-m-2: fixed.**
  - The scan squashes whitespace and bans `from_raw_fd`, `/dev/std`, `/dev/fd`, `libc::`,
    `{stdout` and `AsRawFd`.
  - It pins `secret_line(`, `.secret_lines(`, `take_seed_prints(`, `keep:` in every form,
    `.keep`, `label_secret(` and `panic::set_hook(`, and asserts that `out::public(` is
    gone.
  - Evasions I could still construct need a raw fd type the scan does not name
    (`BorrowedFd::borrow_raw(1)`), or a spawned child with inherited stdio. No such code
    exists, and a grep of `mr-cli`/`mr-codec` finds none.
  - Vendored `println!`s are in test code (`miniscript/src/policy/mod.rs:526`) or bins.
- **r5-n-1: fixed.** `main` installs `out::panic`, which prints `mr: internal error (a
  bug) at <file>:<line>; please report it` through `Sink`, without the payload.
- **r5-n-2: fixed.** `--help` and `--version` go through `out::help` unexamined.
- **Library texts.**
  - `public_text`, `key_reason`, `quiet_chars` and `quiet_quotes` were probed with:
    - `mr1`/`md1`/`mk1`/`MR1`-prefixed phrases, xprv and ms1 as cards, `--sibling`,
      `--bundle-card`, `--against` and `--keys`;
    - 20 near-ms1 `--seeds` values (bad case, bad checksum, bad hrp, wrong length, `o`
      characters, separators).
  - No output held a 6-character piece of the input.
  - mk-codec's `invalid character x at position n` is caught by `quiet_chars`; its other
    variants are cut at `: `.
- **`vocab.rs`.**
  - A word of 3 letters or more is accepted only when it is in the vocabulary and not a
    substring of the template, or is a fragment name. No fragment name is a BIP-39 word
    in any list, and no BIP-39 word is 2 ASCII letters or shorter.
  - So a template of vocab words that are also BIP-39 words cannot be echoed outside a
    quote. The probe grid (12 such words, 8 joins, 36 shapes) showed none.
  - The two ways through are runs of 1–2 letters and runs of 10 digits or fewer. The only
    reachable case is r6-n-2 (`words = false` for `PlaceholderSyntax`). The parser texts
    I could reach never print hex or base58 outside a quote.
- **Strictness of the typed values.**
  - Fingerprints are exactly 8 hex digits (`role_why`, `parse_record`).
  - `--compromised`/`--hot-on` take 8 or 16 hex digits, and `verify --set-id`/`--digest`
    are quoted only at 16.
  - Numbers go through `u32`/`u64` parses.
  - `--seat-map` is re-rendered from its parsed letters, and `--bundle-account` from its
    parsed entry.
  - The exception is r6-i-1.
  - An 8-hex fingerprint or a ≤16-hex id could carry at most 64 bits of a secret, and
    only if the user typed that fragment into a fingerprint/id slot. That is the design
    E47 chose, and it is acceptable.
- **Repair's `'was' -> 'now'`.**
  - `repair_one` refuses any character outside the codex32 alphabet before correcting.
  - It corrects at most 4 per string, and prints the corrected strings only when they
    verify.
  - So `was` is one codex32 character and the strings printed are valid `mr1` cards.
  - An ms1 string relabelled `mr1…` fails with "more than 4 substitutions".
- **The residual.** Role and device names that pass `label_secret` are printed as given
  (r6-m-2).
  - Device names can hold spaces (`d.trim()`), so the separator-diluted phrase is
    reachable there too.
  - Both are free labels, and the label test is the only barrier. This is acceptable as a
    recorded limit once r6-m-2's wording is in.

## Public output, before and after (`8f00416` against `6c28f07`)

Of the 1,787 distinct invocations, 1,167 are byte-identical in exit code, stdout and
stderr.

- **Exit codes.** 9 differ, all 0 → 1. Each is an r4 `label_secret` refusal, of a `--role`
  or device name that is a phrase, ms1 or tprv (intended). No other code changed.
- **Stdout.** 40 differ, and every one is a path line:
  - the slot table (31);
  - `heir file written` (9, r6-m-1).
  - No card, descriptor, address, xpub, fingerprint, `mk encode` command, kit line, block
    table or checklist line changed.
- **Stderr on successful runs.** No run that exits 0 at both commits differs on stderr.
- **Stderr on refusals.** All the differences are refusal texts moving from a quoted (or
  masked) value to flag-and-position. That includes 69 raw card-argument refusals that now
  end with clap's "For more information" line, and the loss of clap's `-- <arg>` tip.
- **Over-hiding (FOLLOWUPS `mr-m13a-allowlist-refusal-texts`).** I found no spec text that
  requires quoting a value the build now hides: I grepped the spec for the refusal texts,
  `rows file`, `invalid value` and `is out of range`.
  - Nothing hidden is needed to recover funds. Cards, descriptors, keys, fingerprints and
    the seed-print channel are untouched.
  - To fix an input, the flag, value index, file line and operation index are enough to
    find the typo.
  - The one real loss is a template's unknown fragment name, now located by character
    only. That is recoverable.
  - The trade-off recorded in FOLLOWUPS is sound. Quoting "a value of one ASCII word on no
    BIP-39 list" again, as the entry suggests, would be safe.

## Unchanged behaviour

- **Exit codes.** See above. The closed exit-2 list is unchanged: the only
  `Failure::usage` edits are the two in `keys.rs:binding`, whose text changed but not
  their kind. clap's own codes are passed through (`main.rs:274`).
- **Broken pipe and `/dev/full`.** `decode > /dev/full` and `--help > /dev/full` print
  `mr: cannot write the output: No space left on device (os error 28)` and exit 1.
  `decode | head -c 10` and `create --help | head -1` exit 0 with no text. `decode >&-`
  exits 0.
- **`bin_name`.** Still `mr` (`main.rs:38`). Usage lines read `Usage: mr …`, and a bare
  `mr` prints the static help.

## Records

- **Retired rows.** The 6 retired rows (`m13a_fold_r2_scrub_keeps_plain_values`,
  `m13a_fold_r3_{scrub_keeps_plain_values,slots_keyword_typo_quoted,two_list_words_masked}`,
  `m13a_fold_r4_{compound_names_quoted,slots_capital_ops_quoted}`) are properly
  superseded:
  - each is marked **RETIRED at `a9e5726`** with its phase and prefix columns set to `—`;
  - each names its replacement (`m13a_fold_r5_flag_value_positional_form` or
    `m13a_fold_r5_no_echo_marker`, both present);
  - none has a function left in the tree.
- **The live counts.** 259 M13a, 139 M12 and 226 M11, as TRACE's log says.
- **E47 and the manual.** They state the guarantee accurately, apart from:
  - r6-i-1: a digest prefix is quoted, though it is not on the list;
  - r6-m-1: the "except the slot table's line" sentence;
  - r6-m-2: the residual's wording.

  E45 points to E47 correctly (`SPEC_ERRATA_mr_v0_1.md:2230`). The manual's Secrets row
  and its paragraph match the build.

## Gates

Each gate was run once. Output was captured under `/home/claude/scratch-m13a-r6/` and
grepped. `cargo-nextest` is not installed, so `cargo test` was used. No run used
`--release`.

| Gate | Result |
|---|---|
| `cargo test --locked --workspace` | exit 0; 1,445 passed, 0 failed, 1 ignored (`m2_port_bch_sweep_full_two_error`, on demand) |
| `cargo test --locked --doc` | exit 0; 1 passed |
| `cargo fmt --check` | exit 0 |
| `cargo clippy --locked --all-targets -- -D warnings` | exit 0; no warnings |
| `RUSTDOCFLAGS="-D warnings" cargo doc --locked --workspace --no-deps --document-private-items --all-features` | exit 0; no warnings |
| `bash ci/repro/vendor-freshness.sh` | exit 0 ("vendor/ satisfies Cargo.lock and both git sources are grounded") |
| TRACE rows by exact name (`cargo test --locked --workspace -- --exact <624 names>`, one run) | exit 0; M13a **259/259** ok; M12 **139/139** ok; M11 **226/226** live ok; 624 `ok` lines, 0 failed |
