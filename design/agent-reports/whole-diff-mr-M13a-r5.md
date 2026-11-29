# Whole-diff review r5: M13a (`mr create`), r4 fold (one output writer)

Reviewer: independent adversarial review (Claude Opus 5.5), 2026-09-30.
Branch `claude/project-thread-o0042a`, HEAD `ce218c2`. Scope: `git diff 8f00416..ce218c2`
(`2f7dfb5` RED, `873b75e` GREEN, `ce218c2` docs) and toolkit manual commit `b2f9fa0`
(`docs/manual/src/40-cli-reference/45-mr.md`). The prior review is
`agent-reports/whole-diff-mr-M13a-r4.md` (RED: r4-i-1, r4-i-2, r4-m-1 … r4-m-3,
r4-n-1, r4-n-2). The fold routes every stdout and stderr write of every verb through
`crates/mr-cli/src/out.rs` (`Sink`), which scrubs by input and by content, so this is a
full review.

Method:
- **Before/after comparison.** I built `8f00416` in a temporary worktree
  (`/home/claude/wt/r5-base`, its own `target/`; both removed afterwards). I put a
  logging wrapper in place of `target/debug/mr` and ran 21 test binaries covering every
  verb:
  - `m11_{address,current,decode,member,units_repair,verify,golden}`;
  - `m12_export_{bundle,heir,history,keyed,seating}`, `m12_golden`;
  - `m13a_create_{close,core,guard,hot,kits,seeds,sibling}`, `m1_cli`.

  They made 1,042 invocations, which I replayed, with the same argv and stdin, against
  both binaries. I then restored the real binary and checked it by `cmp`.
- **Probes.** Python probes drove the HEAD binary with shapes built from
  `vendor/bip39/src/language/*.rs` and random keys.

All probes, logs, the copied binaries and the worktree have been deleted. The tree is
clean apart from this report.

## Verdict

**RED**: 0 Critical, 4 Important, 3 Minor, 2 Nit.

The structure is sound:
- one writer;
- the three exceptions are where the spec puts them;
- no write bypasses `Sink` today;
- exit codes, broken pipe, `/dev/full` and `bin_name` are unchanged;
- the r4 minors and nits are folded.

But moving every line of every verb behind one content scrubber brought two new
classes of defect:
- **Over-masking with disclosure.** Normal output is masked where it happens to share
  a word or a shape with an input, and a mask at a predictable place shows which list
  words the seed holds (r5-i-2, r5-i-3).
- **A clap-path regression.** Dropping the old looser clap scrub made clap's usage
  errors show secrets that `8f00416` masked (r5-i-1).

Some key shapes were never covered and are still shown (r5-i-4).

## Critical

None.

## Important

### r5-i-1: clap's usage errors now show secrets that `8f00416` masked (a regression)

`crates/mr-cli/src/main.rs:271-276` now writes clap's error through `out::Sink`. That
scrub decides by `common::value_secret` alone (`out.rs:234-270`). The old
`common::scrub_clap_error` (`8f00416:crates/mr-cli/src/common.rs:761`), which this fold
deleted, masked any argument that `seed_like` named: one list word or an `ms1` token was
enough. That looser rule was right for clap's errors, since clap only ever quotes the
user's own argument.

Probes, same argv at both commits (`mr create x <V>`, `mr create x --min-lead <V>`,
`mr verify <card> --set-id <V>`, `mr --<V>`):
- **11 words of a phrase**, each followed by a junk token (E47's recorded residual):
  - HEAD: `error: unexpected argument '<w1> zq0 <w2> zq1 … <w11> zq10' found`, 11 of 12
    words shown;
  - `8f00416`: `'<seed words (22 words, not echoed)>'`.
- **Every other word mistyped twice**: HEAD shows 6 of 12 words; `8f00416` shows 0.
- **An ms1 string in its engraved groups of 4 with a label or bracket in front**
  (`plate ms10 entr sskp …`, `(ms10 entr …)`):
  - HEAD shows all 12 groups;
  - `8f00416`: `'<an ms1 string (not echoed)>'`.

  Grouped ms1 is how a user copies a plate.
- **A tprv in groups of 4**: HEAD shows all 27 groups; `8f00416` masked it.

So E47's residual, recorded as "reaching it needs two unusual corruptions", is new
exposure on the clap path, where `8f00416` had none.

Fix: in `run_main`'s clap `Err` branch, before the text reaches `Sink`, also mask each
argv element (as typed, without leading dashes, and after `=`) that
`seed_like(arg).is_some() || value_secret(arg).is_some()` names. This restores the old
rule for clap's own quotes, and those quotes are always the user's input. Add RED rows
for the diluted 11-word phrase and for grouped ms1 behind a label, as a positional and
as `--set-id`.

### r5-i-2: a public template is taken for a secret, and `create`/`units` output becomes unreadable

`out.rs:234-270` (`State::value` runs every argv element through `value_secret`),
`out.rs:477-507` (`examine`: a quoted piece drawn from a secret-looking input is masked
when a token is `near_word`), and `common.rs:349-373` / `465-492`.

A template is an argv element like any other, so it is judged by the phrase rules:
- `older` and `after` are within one letter of `order`;
- `multi`, `andor` and `hash` also count loosely.

A template with 12 or more of them is "seed words (N words)". Every loose word of it is
then registered as a whole-token mask for all output.

Seen in the replay (the test suite's own runs):
- **Stress templates.** Four `create` runs of the 16-unit `tr(UNSPENDABLE(liana),…)`
  stress templates in `m13a_create_core`/`guard`. One of them has 2,086 stdout lines
  changed:
  - `template, in the stored numbering: <seed words (225 words, not echoed)>`;
  - `locks at epoch 0: <seed words (225 words, not echoed)>(60013), …`;
  - `unit 0 set-wait:1001: every <seed words …>() is set to 1,001`;
  - `slot N: set-wait:N: unit N = \`<seed words …>\``;
  - the closing checklist's prose: `when you spend from an <seed words …> epoch`;
  - `the \`<part of a secret-looking value (not echoed)>\` internal key`.
- **A NUMS internal key.** `create tr(50929b74c1a04954b78b4b6035e97a5e078a5a0f28ec96d547bfee9ace803ac0,{pk(@0),and_v(v:pk(@1),older(52560))})`
  (BIP 341's NUMS point, a public constant) prints
  `template, in the stored numbering: <hex of 64 chars (not echoed)>` and
  `alone after \`<part of a secret-looking value (not echoed)>\`` in place of
  `` `older(52560)` ``.
- **A realistic probe.** A 7-unit, 14-key decaying-multisig template:
  - `wsh(or_d(multi(2,@0/**,@1/**),or_i(and_v(v:multi(2,@2/**,@3/**),older(1000)),…)))`
    with 6 recovery paths;
  - `mr units` then prints ``unit 0 (branch): `<part of a secret-looking value (not echoed)>`;``
    and `locks <seed words (13 words, not echoed)>(1000)` for every unit;
  - with 5 paths it is correct.

The user cannot read the template, units, locks or checklist that they must check
before engraving and depositing. This contradicts E47's own text ("a descriptor … is
quoted as given") and its claim that `mr`'s own output is never examined.

Fix:
- Treat a template argument as public input: the `create` positional or
  `--template-preset`, and `units`' input when it contains `(`.
- Register only the key-shaped tokens inside it (`key_kind` per token; a 64-hex token
  that is a valid x-only point, or at least the NUMS constant, stays public), plus
  word runs of 3 or more that are not miniscript fragment names.
- Keep r4-i-2's protection by leaving the (b) examine pass to catch the pieces that a
  parser quotes.
- Exclude the miniscript fragment and wrapper names from `near_word` and
  `run_together`, as the row grammar's names are excluded for `--slots`.

Add a row that runs `create` and `units` with the NUMS template and with a
12-`older()` template, and asserts that the template print and the unit lines are
unchanged.

### r5-i-3: whole-token masking of a phrase's words corrupts ordinary output and shows which words the seed holds

`out.rs:264-268` registers each loose word of a seed-words input (`loose_words`). The
pass at `out.rs:325-356` then replaces that word as a whole token in every line of
stdout and stderr. `mr`'s output is mostly fixed, public text, so a mask at a known
place tells any reader of the output that the seed holds that word.

Seen in the replay:
- `create --seeds "above priority proud adjust bacon come whisper pigeon draft mosquito
  useful ozone"` prints the public block table on stdout as
  `J: <seed words (12 words, not echoed)> … paper` and
  `O: theme … <seed words (12 words, not echoed)>`. `8f00416` printed `mosquito` and
  `useful`. Anyone who knows the fixed block table (every run prints it) now reads two
  of the seed's words from stdout, which is the output a user saves or pastes.
- `create --word1 @0=abandon` prints `(block \`<part of a secret-looking value (not
  echoed)>\` … \`avocado\`)`. Block A always starts with `abandon`, so the mask shows
  word 1, which the spec allows only on the stderr seed-print channel.
- A valid phrase `seat card key keep drift runway verify canoe allow usual luggage
  abandon`, given to `verify`/`member`, turns `mr: seat 0, letter A: no seed and no
  plate given` into `mr: <seed words (12 words, not echoed)> 0, letter A: …`.

How often: over the replay's successful runs, `create`'s stdout holds a median of about
118 distinct English list words, among them `seat`, `key`, `plate`, `path`, `seed`,
`slot`, `kit`, `card`, `deposit`, `first` and `record`. `export` holds about 76. A random
12-word phrase shares at least one of `create`'s ~118 words about half the time (≈51%;
24 words ≈76%). Such a run both garbles the kit and checklist text and discloses that
word. This is secret-derived information on stdout, so under the brief's rule it is
Important.

Fix:
- Do not apply the per-word pass (`State::words`) to the report's own lines. Restrict
  it to failure text (`Failure` messages, clap errors, warnings built from input), or
  apply it only inside a quoted piece that (b) finds drawn from the input.
- Never mask a word inside a line that `mr` builds from fixed public tables: the block
  table, letter blocks, and the kit and checklist prose.
- Mask whole candidates only, not single common words. A single list word in a
  refusal is at most one word, which the rest of the scrub already accepts (a name of
  one or two list words is quoted).
- Add a guard row with a phrase that shares a word with the block table and one with
  prose (`seat`), asserting that stdout matches the no-seed run apart from the
  seed-dependent lines.

### r5-i-4: an ms1, hex, WIF or xprv secret with a `0x` prefix or split into groups is shown (not new, but E47 and the manual claim coverage)

`common.rs:349-373` (`key_kind`) and `common.rs:561-630`: a key is recognised only as
one unbroken alphanumeric token of 32 or more hex digits, or 50 or more base58
characters. Probes, each exiting 2 or 1 with the whole value shown:
- `0x<64 hex>` and `0X<64 HEX>`: the `x` breaks the hex test, which is the most common
  written form of hex entropy or a private key;
- hex in groups of 8, or of 4 (`xxd`/hexdump style);
- hex as `48:2a:90:…`;
- a WIF in groups of 4;
- a tprv in groups of 4.

They go through:
- `mr create x <V>` ("unexpected argument");
- `mr verify <card> --set-id <V>` and `mr create x --min-lead <V>` ("invalid value");
- `mr --<V>`;
- a template `wsh(pk(@0 <V>))` or `wsh(and_v(v:pk(@0),<V>))` (`md1 cannot carry this
  template: … '* 482a90a2 9b9fa5ff …'`).

`8f00416` shows the 0x and grouped-hex/WIF cases too, so these are not regressions. But
E47 ("hex of 32 digits or more (so punctuation, quotes, brackets or a leading `--` hide
nothing)") and the manual (`45-mr.md:426`, "Punctuation, quotes, brackets or a leading
`--` around a key hide nothing") claim they are covered. The engraved ms1 form is
r5-i-1.

Fix:
- In `value_secret`, strip a leading `0x`/`0X` from a token before `key_kind`.
- Join maximal runs of short tokens separated only by spaces, `:` or `-` when every
  token is hex (4 or more joined hex groups totalling 32 or more digits) or base58
  (totalling 50 or more characters, beginning `?prv`, `ms1` or a WIF version
  character), and test the joined form.
- Add RED rows for the five shapes above.

## Minor

### r5-m-1: E47 and the manual describe coverage the build does not have

`design/SPEC_ERRATA_mr_v0_1.md` (E47 "One output scrub for every verb", the residual at
`:2709ff`) and `45-mr.md:411-440` (`b2f9fa0`):
- "clap's own usage error … never shown", but see r5-i-1 and r5-i-4.
- "punctuation … hide nothing", but see r5-i-4.
- "a descriptor … is quoted as given" and "`mr`'s own output … is never one": see r5-i-2.
- The residual is stated as "11 words … two unusual corruptions". The general rule
  E47 states is accurate. But the manual's example ("a missing word or two typos in
  one word, and a junk word between each pair") misses a single corruption pattern
  that shows half the phrase: every other word mistyped twice shows 6 of 12 words.
- Neither text says that a mask can disclose a word (r5-i-3).

Fix: update both in lockstep with r5-i-1 … r5-i-4. The residual sentence should give
the general rule ("any phrase of which fewer than 12 words count loosely and no three
stand together, e.g. every other word mistyped twice (6 words) or a junk word after
each of 11"), and should say whether it applies to clap errors after r5-i-1.

### r5-m-2: the exceptions are pinned at only one of their entry points, and the source scan can be dodged

`crates/mr-cli/tests/m13a_fold_r4.rs:703-747`
(`m13a_fold_r4_single_writer_source_scan`).

The scan pins `secret_line(` (in `common.rs` and `out.rs`) and the literal
`keep: Some(`. It does not pin the three routes into those exceptions:
- `Report::secret_lines(` (callers today: `create.rs:1503`, `create.rs:1556`,
  `create/kitrun.rs:237`);
- `take_seed_prints(` (`seat.rs:135`);
- `crate::out::public(` (`create.rs:955`, `create/hotrun.rs:331`).

Any file can push arbitrary text into the unscrubbed channel through them, or unmask
a candidate by calling `public`, and the test stays green. `keep: <non-literal>` also
passes.

The banned-substring list also misses:
- `use std::io::{stdout, Write}; stdout()`;
- `io::stdout ()` (with a space);
- `File::from_raw_fd(1)` or `File::create("/dev/stdout")`;
- `libc::write`.

No such write exists today; I grepped `mr-cli` and `mr-codec` for all of them.

Fix: pin the call sites of `secret_lines(`, `take_seed_prints(` and `out::public(` as
exact `file:count` lists, as is done for `secret_line(`. Match `keep:` in any form.
Add `from_raw_fd`, `/dev/std`, `libc::`, `{stdout` and `{stderr` to the banned list,
and normalise whitespace before matching.

### r5-m-3: a user label equal to a phrase word is masked on the kits

`out.rs:202-213` (`State::word` checks `public` only when the word is registered,
which happens at `init`, before `create` registers role names) and `out.rs:148-154`
(`public` removes matching `cands` but not `words`).

`--role wallet=creator:A` together with a `--seeds` phrase that holds `wallet` prints
`kit <seed words (12 words, not echoed)> (creator):`. The kit name is the user's own
public label, and the mask again discloses the word (r5-i-3). Fix: in `public()`,
remove matching entries from `words` too. This is subsumed if r5-i-3 drops the
per-word pass on report lines.

## Nit

### r5-n-1: a panic's message bypasses the writer

`main.rs:307-309`. A panic in the 64 MiB worker is printed by Rust's default hook
directly on stderr: `thread 'mr' panicked at …: <message>`. The `join` error itself is
not printed.

Every `expect`/`panic!` in `mr-cli` has a static message, so no input reaches one
today. But a future `panic!("{input}")`, or a library `str` slicing panic (which quotes
up to 256 bytes of the string), would bypass the scrub. Fix: install
`std::panic::set_hook` in `main` that writes `mr: internal error (a bug): <location>`
through `out::Sink::stderr()` without the payload. Alternatively, write the payload
through `scrub`.

### r5-n-2: clap's help is scrubbed against argv

`out.rs:593-602`. `mr create --help --seeds "<phrase>"` masks every list word of the
phrase in the help text, for example `account` or `order`. This is harmless and rare,
but help holds no input, so it could be written raw.

## Remaining r4 findings and E47

- **r4-i-1, r4-i-2: fixed for the shapes r4 listed.**
  - `m13a_fold_r4_clap_*`, `m13a_fold_r4_template_*` and
    `m13a_fold_r4_guard_every_verb` pass: 38 invocations × 9 planted shapes plus the
    baselines.
  - My probes add the shapes in r5-i-1 and r5-i-4.
  - `invalid character` for a CJK phrase in a template is masked.
- **r4-m-1: folded.**
  - `label_secret` refuses a `--role` or device name that looks like a secret, naming
    its kind (`create.rs:947-956`, `hotrun.rs:324-331`).
  - `home-safe`, `jean-pierre` and `Alice's phone` are kept.
- **r4-m-2: folded.**
  - E47's residual now says that 11 words in order are the seed in effect.
  - `near_word` and `run_together` handle a Chinese word with a glued ASCII letter,
    and `m13a_fold_r4_chinese_glued_letters` passes.
  - The text is still too narrow (r5-m-1).
- **r4-m-3: folded but inaccurate.** The manual paragraph was rewritten in `b2f9fa0`
  (prose only, no flag change), but see r5-m-1.
- **r4-n-1: folded.** `basementsafe`, `safedepositbox`, `homeoffice` and `officedesk`
  are quoted: run-together words now count only toward 12.
- **r4-n-2: folded.** `--slots` operation names are set aside in any case
  (`m13a_fold_r4_slots_capital_ops_quoted`).
- **E47's residual.** As a statement of the value rule it is accurate. As a recorded
  limit it is not acceptable as it stands, for two reasons:
  - it now also covers clap's errors, where `8f00416` had no such gap (r5-i-1);
  - it omits the disclosure that the scrubber itself causes (r5-i-3).

  Once r5-i-1 restores the clap rule, the residual (for flag values and template
  pieces only) is acceptable as a recorded limit, with r5-m-1's wording.
- **The exceptions.** They are what the spec requires and no more:
  - The seed-print channel is written only by `Report::write` (`common.rs:146-149`),
    fed by the library's "seed n read as" lines (`seat.rs:135`), the letter lines
    (`create.rs:1503`), the hot child's words (`create.rs:1556`) and the kit notes
    naming a non-English word 1 (`kitrun.rs:237`). All are §5c prints, on stderr, and
    `debug_assert!` guards the stream.
  - `Failure::keep` is set only for `Word1NotInList`'s `nearest: …` (public list words,
    E29).
  - `public` is called only after `label_secret` has passed.
  - Widening is possible only through the unpinned routes in r5-m-2.

## Other checks

- **Normal output, before and after.** The same 1,042 invocations were replayed at
  `8f00416` and `ce218c2`:
  - 12 differ and none changes its exit code;
  - 3 are improvements, all clap errors that no longer over-mask `a year` or `soon`;
  - the other 9 are r5-i-2 (5) and r5-i-3 (4), which also covers the `--word1`
    block line.
  - No other stdout or stderr line changed. Card strings, descriptors, addresses,
    xpubs, fingerprints, `mk encode` commands, kit lines and warnings are
    byte-identical everywhere else.
- **The "(b) by content" pass.** The implementer's admitted risk shows up in practice
  as r5-i-2: a quoted fragment of the template, such as `` `older(52560)` `` or
  `` `multi(2,@0,@1)` ``, is masked once the template counts as secret-bearing. With
  ms1 or words seeds as the only secret input, the replay found no (b) mask of
  program text beyond r5-i-3's per-word pass.
- **Exit codes.** They are unchanged (0 of 1,042 differ). The closed exit-2 list
  holds: the new label refusals are exit 1, and clap's own codes are passed through.
- **Broken pipe and `/dev/full`.** Checked for three large `create`/`export` runs and
  for `--help` and `create --help`:
  - `> /dev/full`: both commits print `mr: cannot write the output: No space left on
    device (os error 28)` and exit 1;
  - `| head -c 10`: both exit 0 with no error text.

  So the M11 write-error rules hold (`out.rs:510-563`, `main.rs:259-305`).
- **`bin_name`.** It is still `mr` (`main.rs:38`), and usage lines read `Usage: mr …`.

## Gates

Each gate was run once. Output was captured under `/home/claude/scratch-m13a-r5/` and
grepped. `cargo-nextest` is not installed, so `cargo test` was used. No run used
`--release`.

| Gate | Result |
|---|---|
| `cargo test --locked --workspace` | exit 0; 1,429 passed, 0 failed, 1 ignored (`m2_port_bch_sweep_full_two_error`, on demand) |
| `cargo test --locked --doc` | exit 0; 0 failed |
| `cargo fmt --check` | exit 0 |
| `cargo clippy --locked --all-targets -- -D warnings` | exit 0; no warnings |
| `RUSTDOCFLAGS="-D warnings" cargo doc --locked --workspace --no-deps --document-private-items --all-features` | exit 0; no warnings |
| `bash ci/repro/vendor-freshness.sh` | exit 0 ("vendor/ satisfies Cargo.lock and both git sources are grounded") |
| TRACE rows by exact name (`cargo test --locked --workspace -- --exact <609 names>`, one run) | M13a **243/243** ok; M12 **139/139** ok; M11 **226/226** live ok (227 names; `m11_member_forspend_network_warn` is retired and has no fn); 608 `ok` lines = 243 + 139 + 226 |
