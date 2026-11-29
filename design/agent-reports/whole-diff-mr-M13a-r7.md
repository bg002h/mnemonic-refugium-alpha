# Whole-diff review r7: M13a (`mr create`), r6 fold (every quoted value bounded)

Reviewer: independent adversarial review (Claude Opus 5.5), 2026-09-30.
Branch `claude/project-thread-o0042a`, HEAD `aca2225`. Scope: `git diff 33bf8b2..aca2225`
(`8fe0296` RED, `6b4e8c9` GREEN, `aca2225` docs) and the toolkit manual commit `a84a834`
(`docs/manual/src/40-cli-reference/45-mr.md`). The prior review is
`agent-reports/whole-diff-mr-M13a-r6.md` (RED: r6-i-1; r6-m-1, r6-m-2; r6-n-1 … r6-n-5).

Method:
- Read the whole source diff, E47 as amended, the TRACE/FOLLOWUPS additions and the manual
  diff.
- **Probes.** I ran a throwaway integration test file against the HEAD binary. It used the
  guard's own helpers (`next_prefix`, `oh()`, `Fx`).
  - The r6-i-1 repro (the reviewer's 64-hex value) with one card and with two. Beside it:
    17-hex, 16-hex and 8-hex values; upper-case 64 and 16; the real digest and the digest
    plus one digit; a 16-hex value with a leading space and one with a trailing U+200B.
  - Entry and member targets with oversized numbers (`held:84:<23 digits>`,
    `A/24/<11 digits>:86:0`, `<20 digits>/0`, `0/<u64::MAX>`), a 64-hex as the `e/s` part,
    as k, and as the whole target.
  - clap-ranged values written with a leading `+` or leading zeros (`--time`, `--index`);
    bare integers of 2 and 23 digits as card arguments; `--epochs +1..0`.
  - 36 realistic role and device names (digits, hyphens, apostrophes, accents, CJK,
    Vietnamese, Spanish, French, Italian, Portuguese, Czech, German), and 5 residual
    shapes.
- **Before/after for the label change.** I built `33bf8b2` in a detached worktree
  (`/home/claude/wt-r7-old`, its own `target/`). I ran 17 long descriptive device/role
  names through `create --role <name>=creator:A` on both binaries.
- **Guard refactor.** I compared the r5 file at `33bf8b2` against `m13a_fold_r5.rs` plus
  `m13a_guard/mod.rs` at HEAD: the test-function lists, the `case(…)` labels and the
  `planted(…)` labels, and a line-set diff with `pub` stripped.
- An audit of every backtick-quoted interpolation in `mr-cli/src` and `mr-codec/src`, and
  of the `#[error]` fields of `mr-codec/src/error.rs`, against E47's list.

The worktree, its `target/`, the probe file and its test binaries have been deleted. The
gate captures remain under `/home/claude/scratch-m13a-r7/`. The tree is clean apart from
this report.

## Verdict

**GREEN**: 0 Critical, 0 Important, 3 Minor, 3 Nit.

**r6-i-1 is closed.** No `--next` form in any verb echoes more than a bounded public value.
The exit-code change is sound. The guard refactor is a faithful superset. No secret
reached either stream in any probe.

The Minors are:
- the label residual is still misstated;
- the tightened label test now refuses ordinary long descriptive names;
- one TRACE row cannot be run by the exact name TRACE records.

## Critical

None.

## Important

None.

## Minor

### r7-m-1: the restated label residual is wrong: an 11-word label with no junk passes, and it shows the most

Locations:
- `design/SPEC_ERRATA_mr_v0_1.md:2783-2799` ("What stays open": "one of which fewer than 12
  words count loosely, fewer than half its word tokens count and no three list words
  stand together");
- the manual, `45-mr.md:450-456` (a84a834; "a typo in every word" is listed as caught, and
  the residual is "fewer than half the words count");
- the rule itself, `crates/mr-cli/src/common.rs:781`.

The half rule applies only when `toks.len() >= 12`. A label of 11 word tokens, every one
of which counts, is caught by none of the rules:
- not `loose >= 12`;
- not the half rule (11 tokens);
- not a run of 3, when every other word is mistyped outside its 4-letter prefix.

Probes on HEAD (`--role <name>=creator:A`, exit 0, the name printed on the kits):
- `axandon-axility-axle-axout-axove-axsent-axsorb-axstract-axsurd-axuse-axcess`: 11 words,
  a typo in every word;
- `abandon-axility-able-axout-above-axsent-absorb-axstract-absurd-axuse-access`: 6 exact
  words and 5 with a single typo.

Each is a 12-word phrase missing one word, with trivially correctable typos. That is in
effect the whole seed: the last word is brute-forced from about 128 checksum-valid
candidates. This is the largest residual. The r6 texts replace the r5 manual's "a missing
word" with a condition ("fewer than half count") that these labels do not meet. They also
state that "a typo in every word" is refused, which holds only from 12 words.

The limit itself is still acceptable as recorded (a free label, and the user must type the
phrase as a name). The statement of it is not accurate.

Fix: either
- (a) restate it in both texts: "a label of fewer than 12 word tokens with no three exact
  list words together passes however many of them count, e.g. 11 words of a phrase with
  a typo in every other word (11 shown); a longer one passes when fewer than half its
  tokens count, e.g. …"; and drop "a typo in every word" from the manual's caught list,
  or qualify it "(12 words)";
- or (b) close it: count a label as a phrase when `loose >= 11`, or when `toks.len() < 12
  && loose == toks.len() && loose >= 9`. Add both probes above as rows. See r7-m-2 before
  lowering thresholds further.

### r7-m-2: the half rule now refuses ordinary long descriptive names

`crates/mr-cli/src/common.rs:781` (`2 * loose >= toks.len()`, was `4 * loose >= 3 *
toks.len()`). A token counts loosely when it is within one letter of any word of any of
the ten lists, or matches a 4-letter prefix of one. Many ordinary words of 4 or more
letters in English and Romance languages do. So a 12-token sentence often has half of them
counting.

Old binary (`33bf8b2`) against new, same argv, 17 long names:

| Name | `33bf8b2` | `aca2225` |
|---|---|---|
| `the blue ledger nano in the fire safe at the lake house` | taken | refused |
| `Papa's Trezor Model T kept in the basement safe near the boiler` | taken | refused |
| `grandmother Rosa's tablet at the farm house near the river in the north valley` | taken | refused |
| `o celular antigo da minha mae que fica na casa de praia em Santos no litoral` | taken | refused |
| `iPhone 12 mini of Dr. Hans-Peter Mueller at the clinic in Zurich room 204 cabinet B` | taken | refused |
| `work laptop dell latitude 7440 serial 5CD1234XYZ asset tag 00481 it department floor three` | taken | refused |
| `backup phone stored with the lawyer Smith and Partners LLP 12 Main Street Springfield` | taken | refused |
| `Aunt Mary Jane Watson Parker's Samsung Galaxy S21 Ultra in the blue case at home` | taken | refused |

That is 8 of 17 refused at HEAD against 5 of 17 at `33bf8b2`. The other 5 were already
refused by the run-of-3 rule, e.g. `old work phone`.

No short name changed: the half rule needs 12 tokens. None of these was refused:
- the r6 row's names;
- `grandma-pixel-7`, `office-laptop-2024`, `uncle-bob-cabin`, `José`, `Müller-Haus`,
  `Tante-Erika`, `zia-maria`, `hermana-mayor`, `Kowalski-rodzina`;
- `李明`, `김민준`, `山田太郎`, `张伟的手机`, `おばあちゃんのiPhone`;
- `trezor-1`, `ledger-nano-x`, `coldcard-mk4-basement`, `bitbox02`, `heir-2-of-3`, and the
  French, Italian, Spanish and Czech sentences.

This is safe, since a refusal names only its kind. But the text is wrong for these names:
it says "the name looks like seed words (N words, not echoed)". For the hot device's name
the refusal comes after the stdin questions (the passphrase asked twice, the own-card
questions), so the whole run must be repeated. Neither E47 nor the manual says that a
long descriptive name can be refused. The spec (§5c) calls the device name "a free label
such as "Alice's phone"".

Fix: say so in E47's label-test paragraph and in the manual ("a name of 12 or more words
may be refused; keep it short"). Or narrow the half rule so that ordinary prose rarely
meets it: count only tokens of 4 or more letters, or require at least 4 exact list words
among the counted ones. Pin a row of long descriptive names that stay names, beside the
two probes that must stay refused.

### r7-m-3: TRACE row `m13a_fold_r6_role_why_matches_library` cannot be run by the name TRACE records

`design/TRACE_mr_v0_1.md:2361` records the row as `m13a_fold_r6_role_why_matches_library`.
The test lives in `crates/mr-cli/src/create.rs:1825`, a `#[cfg(test)]` function inside
the `create` module of the `mr` binary. Its test name is therefore
`create::m13a_fold_r6_role_why_matches_library`. It is the only TRACE row, of 635 live
M11/M12/M13a rows, whose test sits under a module path.

This review's gate ran the live names as TRACE lists them (`cargo test --locked
--workspace -- --exact <635 names>`, one run). It matched **269** M13a names, not 270. So
the gate as defined is short by one, and CLAUDE.md counts a short count as a FAIL. The
nextest form (`-E 'test(=<row>)'`) misses it the same way.

The test exists and passes: `test create::m13a_fold_r6_role_why_matches_library ... ok` in
the workspace run. The fold reached 270 because its captured list
(`scratch-m13a-f6/live.txt`) passed the qualified name. But the build log (TRACE:2947-2952)
says "270 matched" for `--exact <names>` without saying so.

Fix: either
- record the row as `create::m13a_fold_r6_role_why_matches_library`;
- or move the test to the crate root (for example a `#[cfg(test)]` block in `main.rs` over
  `pub(crate) fn role_why`), so its test name is the row name;
- and note the form in the r6 build log.

## Nit

### r7-n-1: "(not echoed)" still prints the number when the value has a leading `+` or zeros

`crates/mr-cli/src/common.rs:1056` (`value_reason`). clap's ranged parser
(`vendor/clap_builder/src/builder/value_parser.rs:1417-1436`) parses to `i64` and formats
the *parsed* value ("{value} is not in {bounds}"). `value_reason` strips the *raw* value as
a prefix. With `+4294967296`, `04294967296` or `+99999999999999`, the prefix does not
match and the reason passes through whole:

```
error: invalid value for '--time <T>' at position 4 (not echoed): 4294967296 is not in 0..=4294967295
```

The same happens for `--index`. The value is a bounded `i64`, so it is public under E47.
But E47 ("So no line that says "(not echoed)" prints the value") and the manual ("A line
that says "not echoed" never holds the value") state a property that does not hold here.

Fix: strip any run of digits and sign before " is not in ", rather than the raw value:
`reason.split_once(" is not in ")` whose head is all `[-+0-9]`. Add `+4294967296` and
`04294967296` to `m13a_fold_r6_not_echoed_holds_no_value`.

### r7-n-2: the RED expectation edited in GREEN is not recorded

The GREEN commit (`6b4e8c9`) changed a RED-commit assertion in
`crates/mr-cli/tests/m13a_fold_r6.rs:261`, from "`` `--passphrase` value 1: expected ``" to
"`` `--passphrase` value 1 (not echoed): expected ``".

The edit is legitimate:
- it keeps the marker the pre-fold text had ("(the value is not echoed)");
- it matches E47's listed text;
- it does not weaken the row: `!t.contains("` number ")` is kept, and
  `m13a_create_flag_passphrase` still asserts the value is absent.

But the r6 build log (`design/TRACE_mr_v0_1.md:2930-2932`) records the resulting text, not
that a RED expectation was changed during GREEN. Fix: add one line to the log.

### r7-n-3: FOLLOWUPS says "two more values" and lists three

`design/FOLLOWUPS.md:592` (`mr-m13a-allowlist-refusal-texts`) reads: "The r6 fold hides two
more values beyond their bound: a `--next` digest prefix longer than 16 digits, a bare
integer longer than 20 digits or a placeholder beyond 32 bits". Fix: "three".

## The r6 findings

- **r6-i-1: fixed.**
  - `parse_member` (`crates/mr-codec/src/export.rs:425-443`) takes 8 to 16 lower-case
    hex digits. `resolve_prefix` names a longer prefix by its count, for any library
    caller. The CLI's `parse_next` keeps only the reason after the last "`` `: ``", which
    no reason text contains.
  - With one and with two cards, the reviewer's 64-hex, 17-hex, 19-hex (space or U+200B
    padded), upper-case 16/64 and digest-plus-one values all exit 2 with the grammar text
    and position, unquoted. 8-hex and 16-hex values that match no card exit 1, quoted at
    most 16. The real digest and its 8-hex prefix exit 0.
  - 64-hex values planted as k, as the `e/s` part, after an 8-hex prefix, or as the whole
    target are all refused by the grammar, unquoted.
  - Entry and member numbers are bounded before they are quoted:
    - `held:84:4294967295` is quoted re-rendered from its parse;
    - `0/<u64::MAX>` is quoted as a number;
    - numbers beyond `u64` fail the grammar.
  - The guard (`m13a_fold_r6_next_prefix_one_card` and `_two_cards`) plants every r5
    shape plus bare 64-hex and 17-hex, through a run that reaches the prefix (plates and
    tip given).
- **Audit for other unbounded quotes.** I found none outside what the fold covered. The
  backtick-quoted interpolations are one of:
  - flag or grammar names;
  - parsed numbers (`typed_j`/`@{j}` as `u32`, epochs and slots as `u64`/`usize`);
  - set-id prefixes of exactly 8 or 16 hex (`sibling.rs:resolve_id`);
  - entries re-rendered from their parse (`export.rs:478`);
  - single characters (`the name holds `{c}``);
  - label-checked names (`role_why`'s `{name}=helper` and the `Role*` errors, all after
    `label_secret` at `create.rs:1005`).

  The library's `{token}` and `{other}` texts are mapped where the CLI receives them
  (`role_why`, the language mapping), and the no-echo marker row plants a marker in every
  slot. The path bound (255 components) is loose in information terms: a path could carry
  a long decimal string. But a path is a public type, and no secret takes a path's shape.
  Acceptable as E47 states it.
- **Exit code: sound.** A prefix over 16 digits is now refused inside the `--next` value
  parser, the same clap `ValueValidation` path that already refused a 7-digit or
  upper-case prefix (exit 2). It is not a `Failure::usage` site, so
  `m12_fold_usage_error_closed_list` is unchanged and passes. E45 makes parser errors
  exit 2.

  Spec §7 (L9443-9444) gives "at least 8" and calls a too-large k a usage error. §3 (L3748)
  prints the digest as 16 hex digits, so a 17-digit or longer prefix can match no card.
  An upper bound of 16 is a sound build reading, and E47 records the change from exit 1
  to exit 2.
- **r6-m-1: fixed.** E47 names both path lines.
- **r6-m-2: partly.** Both review probes are refused, and ordinary short names are
  admitted: no false refusal of a name under 12 tokens, with digits, hyphens or non-Latin
  scripts. The texts now say a name also reaches a refusal naming the participant. The
  residual statement is still inaccurate (r7-m-1), and long names are newly refused
  (r7-m-2).
- **r6-n-1: fixed** for plain values: `--time`, `--anchor-time`, `--horizon`, `--index` and
  `--epochs` probes print no value. The signed and zero-padded forms remain (r7-n-1).
- **r6-n-2: fixed.** `@<digits>` is bare only when it fits `u32`. Beyond that, the parser
  quotes it and `mr` names it by character. A leading zero is rejected earlier.
- **r6-n-3: fixed.** `sibling.rs:86` and `seedrun.rs:60` use `common::nth`.
- **r6-n-4: fixed.** `without_offsets` strips "(position N)" only when a character is
  named. Three templates in `units` and `create` are pinned.
- **r6-n-5: pinned, and that is enough.** The grid (1,203 values, 500 or more
  `RoleGrammar`s) requires the same kind of reason from `role_why` as from the library for
  every branch today. A future library rule that the grid does not reach would fall
  through to `role_why`'s "not a role". That text is still value-free, so the failure mode
  is a vaguer refusal, never a leak. Moving to a single source would be cleaner but would
  touch M10a rows. The row is misplaced for exact-name runs (r7-m-3).

## Refactor and edits

- **Guard refactor: faithful superset.**
  - `m13a_fold_r5.rs` keeps the same 21 `#[test]` functions as at `33bf8b2`.
  - All 87 `case(…)` labels and all `planted(…)` labels of the old file are present in
    `m13a_fold_r5.rs` + `m13a_guard/mod.rs`. Added: two `case`s (`export --next prefix,
    one/two cards`) and one planted shape (`bare hex`).
  - A line-set diff with `pub` stripped shows only these additions, the `next_prefix`
    helper, imports and doc text.
  - The every-verb guard therefore runs every case it ran before, plus the two `--next`
    cases (81 invocations).
- **The RED expectation edit (`--passphrase`)** is legitimate (r7-n-2 asks only that it be
  logged). The two `m13a_create_*` edits (`number` → `value`) follow r6-n-3's intended
  wording and keep their value-absence assertions.

## Secrets

- The 1,456-test workspace run includes:
  - the r5 guard rows over 81 invocations (r4's 9 shapes, ms1, diluted phrases, key
    shapes with bare/0x/grouped hex, WIF, tprv, glued CJK, ten languages in NFC and NFKD);
  - the r6 `--next` guard rows;
  - the no-echo marker row.

  All pass.
- None of my probes printed a piece of a planted value on either stream. The exceptions
  are the bounded public values listed above: a ≤16-hex prefix, a `u64`, and an `i64`
  after `(not echoed)` (r7-n-1).
- The label residual (r7-m-1) is the one recorded place where a secret-shaped user text
  can be printed.

## Gates

Each gate was run once. Output was captured under `/home/claude/scratch-m13a-r7/` and
grepped. `cargo-nextest` is not installed, so `cargo test` was used. No run used
`--release`.

| Gate | Result |
|---|---|
| `cargo test --locked --workspace` | exit 0; 1,456 passed, 0 failed, 1 ignored (`m2_port_bch_sweep_full_two_error`, on demand) |
| `cargo test --locked --doc` | exit 0; 1 passed |
| `cargo fmt --check` | exit 0 |
| `cargo clippy --locked --all-targets -- -D warnings` | exit 0; no warnings |
| `RUSTDOCFLAGS="-D warnings" cargo doc --locked --workspace --no-deps --document-private-items --all-features` | exit 0; no warnings |
| `bash ci/repro/vendor-freshness.sh` | exit 0 ("vendor/ satisfies Cargo.lock and both git sources are grounded") |
| TRACE rows by exact name as TRACE records them (`cargo test --locked --workspace -- --exact <635 live names>`, one run) | exit 0, 0 failed. M13a **269/270** matched and ok: `m13a_fold_r6_role_why_matches_library` runs as `create::m13a_fold_r6_role_why_matches_library` and passes in the workspace run (r7-m-3). M12 **139/139**. M11 **226/226** live (the 227th row, `m11_member_forspend_network_warn`, is retired). 634 `ok` lines. |
