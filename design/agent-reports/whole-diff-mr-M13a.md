# Whole-diff review: M13a (`mr create`) and the E46 export build

Reviewer: independent adversarial whole-diff review (Claude Opus 5.5), 2026-09-30.
Branch `claude/project-thread-o0042a`, HEAD `30767ad`. Scope: `git diff 2f793a1..30767ad`
less the merges' incoming content (`a443a42` design docs, `54b5d58` CI files): the M13a
commits `5c67171` … `be67df7` and phase close `215744d`; the E46 build commits `316823e`,
`2c94bbb`, `30767ad`; and the toolkit manual commit `ca7d28d`
(`docs/manual/src/40-cli-reference/45-mr.md`).
Normative sources: `SPEC_refugium_mr1.md` §1a, §3, §4, §5c, §6, §7 `create` (L7943 …
L8560); `SPEC_ERRATA_mr_v0_1.md` E46, E47; the plan's M13 section; TRACE.

Every finding below was reproduced with a throwaway probe (an integration test using
`m13a_common::Cr`, since deleted) or a direct `target/debug/mr` call; the command or
input is given with each one.

## Verdict

**RED**: 0 Critical, 4 Important, 4 Minor, 2 Nit.

`create` mints correct cards on every path I tried. An owner-heir hot-seat card
round-trips through `decode`, `verify --seeds`, `member`, `address` and `export`. The hot
seat's key, the cheap-wallet descriptor and the key a record gives are the same key
(compared byte for byte), and the seat map, bundle entry, kits and C1 extra plates match
the spec. E46's `group_seeds`/`group_count` agree with the enumeration, and the spec
vector gives 8 seatings. The four Important findings are all on the refusal and output
paths:
- refusal texts garbled by the typed-numbering mapper, with wrong fix instructions;
- a refusal that fires after the card, kits and hot-child words are already printed;
- secret material echoed in post-parse refusals;
- the stdin passphrase echoed on a terminal.

## Critical

None.

## Important

### I-1: typed-numbering mapper garbles every refusal that already names typed numbering, and applies twice

`crates/mr-cli/src/create.rs:815-823` (`run` maps every failure and warning through
`Numbering::line`), `create.rs:353` (`Numbering::line`), and every text that already
carries typed numbering: `create.rs:724`, `create.rs:731`, `create.rs:1010`,
`create.rs:1058` (`create_letters` errors mapped once here and again in `run`), and
`create/policy.rs:50` (warnings mapped here and again by `r.map_warnings`).

`Numbering::line` reads every `@N` and `seat N` as a **stored** seat. The texts above
already say `typed @j (stored @i)`, `` `--keys @j=` ``, `` `--word1 @j` `` or
`` `--accept-typed-letter @j` `` in **typed** numbering, and the mapper rewrites them.
The errata E47 guard ("a seat already followed by '(typed' is left alone") does not
catch this. Texts mapped twice nest the mapping.

Proof. Run the swapped template `wsh(or_d(pk(@1),and_v(v:pkh(@0),after(1260000))))` with
`--delta-blocks 52560`, the default `Cr` arguments, and:
- **typed @1's key left out** prints
  `mr: typed @1 (typed @0) (stored @0 (typed @1)) has no key: give it as ` + "`--keys @1 (typed @0)=<key>`".
  That instruction cannot be followed, and it contradicts itself about which placeholder
  is missing.
- **typed @0's key at `m/84'/1'/0'`** prints
  `mr: typed @0 (typed @1) (stored @1 (typed @0)): record 1 is at m/84'/1'/0', not at this seat's path …`.
- **`--word1 @0=zoo`** prints `mr: ` + "`--word1 @0 (typed @1 (typed @0))`" + ` gives letter P, but ` + "`--seat-map`" + ` gives letter A`.
- **`--no-fingerprints`** prints `seat 0 (typed @1 (typed @0)): letter B typed … pass ` +
  "`--accept-typed-letter @1 (typed @0 (typed @1))`". The library already wrote the
  typed `@1`; the mapper then reads it as stored @1 and appends "typed @0". The
  user-facing instruction is wrong.
- **A wrong `--keys @1=` for the hot seat** prints
  `typed @1 (typed @0) (stored @0 (typed @1)), the hot seat: …`.

Tests miss this because `m13a_create_flag_keys`-style rows (`m13a_create_core.rs:346`,
`:372`) run on identity numbering, and `m13a_create_seat_prints_typed_beside` checks
only library texts that carry stored numbering.

Fix:
- Map only texts the library wrote in stored numbering, once. Either map at the call
  sites that need it and drop the blanket map in `run`, or tag create's own
  typed-numbering texts so the mapper skips them.
- Never map a text twice: drop one of the `policy.rs:50`/`map_warnings` pair and one of
  the `create.rs:1058`/`run` pair.
- Add RED rows on a non-identity numbering for:
  - the missing key, the wrong path and the hot-key refusals;
  - `--word1`;
  - `--accept-typed-letter`;
  - a policy warning.

### I-2: a late refusal prints the whole card, kits, extra-plate commands and the hot child's words, then exits 1

`crates/mr-cli/src/create.rs:1522` (`policy::cost_lines(...)?` runs after the card, the
kits, the `mk encode` lines and `r.secret_lines(h.words()?)` at `create.rs:1459`), with
`main.rs:275-280`, which prints the report on failure too.

§7 "Spending cost" makes a path with no non-malleable satisfaction a refusal ("`mr`
refuses the member and names that path"). E47's "order of the run" puts every refusal
before "the kits … then the report". The cost refusal fires after the report is built.

Proof: `Cr::new("wsh(thresh(2,pk(@0),s:pk(@1),s:pk(@2),sln:older(144),sln:older(52560)))")`
with `--hot-child A:24 --first-hot-child A --hot-cold-seed`, seeds of @0 … @2, and
`Alice's phone` on stdin. The run exits 1 with
`mr: the @0 with older(144) path has no non-malleable satisfaction …`. By then:
- **stdout** has the set id, the card `mr1qpdpqq…`, the md1 card, the bundle list, the
  cheap hot wallet and addresses, every kit, and three `mk encode` extra-plate commands;
- **stderr** has the hot child's 24 words (child 24/1 of A).

An owner who reads the output rather than the exit code has a card and a hot child for
a set the tool refused.

Fix: compute `cost_lines` (and anything else fallible in the report tail, such as
`signer_prints`, `md1_00`, `cheap_wallet` and `words`) before the first `r.line` of the
report, with the other refusals. Add a RED row asserting that this template, refused,
prints no `card:` and no child words. Correct E47's order-of-the-run text to name the
cost refusal.

### I-3: post-parse refusals of 8 `create` flags echo seed words or an xprv verbatim on stderr

The flags and their sites:
- `--bundle-account`: `create/kitrun.rs:38`
- `--role`: `mr-codec/src/kits.rs:200`
- `--hot-child`: `create/hotrun.rs:34`
- `--retire-child`: the library parse
- `--round`: `create.rs:427`
- `--compromised`: `mr-codec/src/error.rs:395`
- `--first-hot-child`: the library text
- `--accept-typed-letter` (and `--hot`/`--word1` digits): `create.rs:401`

Clap's errors are scrubbed (`--delta-blocks '<seed words (24 words, not echoed)>'`), and
so are the template, `--sibling`, `--bundle-card` and `--passphrase`. Every other
post-parse refusal quotes the value.

Proof: `mr create … --role "legal winner thank … worth title"` gives exit 1 with
`` mr: `--role legal winner thank year wave sausage worth useful … title`: no `=` after the name … ``.
The same holds for each flag above. `--bundle-account tprv8ZgxMBicQKsPd7Uf…` and
`--role tprv8Zgx…` print the full tprv. A mis-pasted seed or key reaches terminal
scrollback and logs. Spec §7 allows quoting a refused argument in a usage error, but
this build redacts everywhere else and the brief's secret rule covers errors. The run is
inconsistent: `units`/`create`'s template path already use `secret_kind`.

Fix: in `run` (or in each parse helper), when `common::secret_kind(value)` is `Some`,
name the flag and its kind instead of the value, as `template_failure` does. Add one
RED row over these flags with a 24-word phrase and a tprv.

### I-4: the stdin passphrase is echoed on a terminal (challenging E47's "the terminal's echo is outside `mr`")

`crates/mr-cli/src/common.rs:563` (`ask`), used for the no-seat parent's second
passphrase at `create/hotrun.rs:229`.

`ask` reads a line with echo on. On a TTY, the parent's BIP-39 passphrase appears in
clear on screen and in scrollback, `script`/tmux logs and screen recordings. The spec
gives the prompt as the way to keep a passphrase out of recorded places (§7 L7940:
"the passphrase prompt (§5c), read from the terminal, keeps a passphrase out of it").
§1a lists passphrases among the "secrets on no plate". Errata E47 (L2673) waves this off.

Proof, by reading: `ask` never touches terminal modes. The pipe test
(`m13a_create_noseat_parent_passphrase_twice`) cannot see echo because a pipe has none.

Fix: when stdin is a terminal, read the passphrase with echo off. `libc` (termios) and
`windows-sys` (console mode) are already vendored. Keep `ask` as it is for the
yes/no and device-name questions. Amend E47. At minimum, raise it on the spec thread as
an open reading, since this is a secret-display choice and not a text.

## Minor

### m-1: a `[00000000/…]` record puts fingerprint `00000000` into the Fingerprints TLV with no warning

`create.rs:1221-1231` (the TLV comes from `letters.fingerprints`, and a record's
`00000000` counts as a fingerprint per errata E29 L1217).

Proof: `Cr::new(OH)` with typed @0's record rewritten to `[00000000/499'/1'/0']tpub…`
exits 0. The role table shows `fingerprint 00000000`. On the minted card:
- `mr verify --seeds A,B` then fails with `seat 0, letter A: no given seed has its fingerprint`;
- `export --seeds A,B` leaves seat @0 undecided (tried as a candidate).

This is spec-conformant (E29 default), and the closing checklist's `verify --seeds`
catches it before a deposit. Still, `create` refuses a seat with no fingerprint
(r21 I4) yet silently writes the conventional "unknown" value.

Fix: warn at `create` ("seat @i's record gives fingerprint 00000000, the usual 'unknown'
marker: the card will carry it; give the seed or a record with its real fingerprint"),
or raise refusing it on the spec thread.

### m-2: the manual says every unanswered question refuses

`mnemonic-toolkit/docs/manual/src/40-cli-reference/45-mr.md:419` says "With no answer
on stdin it refuses." That holds only for the passphrase and the device name. An
unanswered "is set <id> your own card …?" is a **no** (E47; `hotrun.rs:265-267`). The
line also says "passphrases are never printed" (L408), which I-4 contradicts on a
terminal.

Fix: "With no answer to the passphrase or the device name it refuses; no answer to the
own-card question counts as no."

### m-3: TRACE rows with refusal checks that assert only the exit code

Found by a scan for `code(&o, 1|2)` with no `has`/`lacks` before the next run. Each
passes whatever refusal fires:
- `m13a_create_flag_sibling_keys` (`m13a_create_sibling.rs:194`: "without the keys the
  letters collide" is not asserted);
- `m13a_create_flag_epochs` (`m13a_create_core.rs:550`);
- `m13a_create_flag_hot_child` (`m13a_create_hot.rs:153`: parent not given);
- `m13a_create_flag_first_hot_child` (`m13a_create_hot.rs:248`: another letter; the
  right text `` `--first-hot-child B` names seed B, but the hot child's parent is seed A ``
  does fire, as probed, but is not asserted);
- `m13a_create_print_one_device` (`:552`: blank name);
- `m13a_create_flag_role` (`m13a_create_kits.rs:58`);
- `m13a_create_flag_bundle_account` (`:240`);
- `m13a_create_flag_template_preset`, `m13a_create_slot_table_mandatory`,
  `m13a_create_removed_flags_rejected`, `m13a_create_flag_hot` and
  `m13a_create_flag_hot_on`, the exit-2 cases.

E47's "two letters are refused" for `--first-hot-child` has no assertion at all (it
fires, as probed: `` `--first-hot-child` names two letters … ``).

Fix: assert each refusal's text.

### m-4: `m13a_create_flag_small_delta`'s first assertion tests clap's duplicate-flag error, not the rule

`m13a_create_guard.rs:233-236`: `oh().with(&["--delta-blocks", "10000"])` gives the flag
twice, so `code(&o, 2)` checks clap and says nothing about `--small-delta`. The real
check follows on `Cr::new(OH)`.

Fix: drop the first run, or make it a clean `--small-delta` acceptance.

## Nit

### n-1: set-end warning epoch without a thousands separator

`mr-codec/src/guard.rs:1768-1771` (pre-existing library text, now on every `create`
run). The warning reads `slot 0 ends at epoch 9488 (height 499,949,280, ≈ 10568-03-09)`:
the epoch is printed without `fmt_int` while the height beside it has one.

Fix: `fmt_int(last)`.

### n-2: `--first-hot-child` refusal rows could name the texts E47 pins

The texts E47 pins for `--first-hot-child` (another letter, two letters) are good and
already exist (probed). Pinning them in `m13a_create_flag_first_hot_child` closes m-3
for that row.

## What was checked and holds

- **Minting and round trip.** Checked on the owner-heir preset with `--hot @0 --hot-child
  A:24 --first-hot-child A --seeds A,B --role alice=creator:A --role bob=heir:B`:
  - the seat map is `C,B` (the child's letter C on the hot seat) and the child is 24/0;
  - the bundle entry is `A/24/0:86:0`;
  - `decode`, `verify --seeds` (both seats confirmed by the TLV), `member` and `address`
    (with the tip) pass;
  - `export` emits the wallet;
  - create's hot key `tpubDC79…` and export's `tpubDC2Q…` carry the same public key and
    chain code (base58-decoded); only the parent fingerprint is zeroed;
  - the cheap-wallet descriptor is identical in `create` and `export`;
  - the kits are right: bob gets the hot seat's mk1 plate and his note drops the "list
    the hot child" clause, since `hot`+B holds every seat (§7, r39 M-3); alice has no ms1
    plate for X because her parent plate restores it;
  - the seed count is 3.
- **C1 extra plates.** Checked on a creator-lists-every-seed 2-of-3 run: 3 extra plates,
  per-seed `verify` lines, `mk encode … --origin-fingerprint` lines, and "your kit gains
  no mk1 plate".
- **E46.**
  - `GroupSeed::rest` drops equal plates, and it yields no seating when the seed's
    seatings duplicate plate seatings (equal ≥ seats), matching §5c's "count once".
  - `group_count` equals the sum over `plate_picks`.
  - The enumerate-mismatch refusal and the property row
    (`m12_export_seatings_property_seed_in_group`: sorted and unsorted, both letter
    layouts, with and without the TLV, bindings) pin emitted = count.
  - The spec vector gives 8 = 2 × (2 + 2), with the wallet among them.
  - The label change (`export.rs:880`) unlabels a single decided seating only.
- **Secrets.**
  - The hot child's words go to stderr only (the seed-print channel), as §7/E47 say.
  - Word 1 appears only on stderr.
  - `HotChildPlan`'s `Debug` uses `Seed`'s redacted `Debug`.
  - `CreateArgs` has no `Debug`/`Clone` and zeroizes `--passphrase`/`--word1`.
  - A malformed `--passphrase` is named by position, and a wrong second passphrase is
    not echoed.
  - Clap errors are scrubbed, and so are the template, `--sibling` and `--bundle-card`.
- **Exit codes.** `m12_fold_usage_error_closed_list` still pins the closed exit-2 list
  (its source walk recurses into `create/`). `create`'s refusals are exit 1; the parser
  relations (`--hot` requires `--hot-child`) are exit 2.
- **Manual.** `mr create --help` compared row by row against the `45-mr.md` table: 53
  flags plus `[template]`, descriptions verbatim, value names differing only by
  markdown's `\|` escape.
- **CRLF.** `ask` trims `\r`, rows files normalise CRLF, and the tests normalise output.

## Gates (each captured once under `/home/claude/scratch-m13a-r1/` and grepped)

`cargo-nextest` is not installed on this box, so the workspace ran under `cargo test`.

| Gate | Result |
|---|---|
| `cargo test --locked --workspace` | exit 0; 1,366 passed, 0 failed, 1 ignored (`m2_port_bch_sweep_full_two_error`, on-demand by design) |
| `cargo test --locked --doc` | exit 0; 1 passed |
| `cargo fmt --check` | exit 0 |
| `cargo clippy --locked --all-targets -- -D warnings` | exit 0 |
| `RUSTDOCFLAGS="-D warnings" cargo doc --locked --workspace --no-deps --document-private-items --all-features` | exit 0 |
| `bash ci/repro/vendor-freshness.sh` | exit 0 (md-codec 433 files and miniscript 98 files grounded) |
| M13a TRACE rows by exact name (`-- --exact` over the 180 names) | 180 of 180 ok; the matched set equals TRACE's set; each `fn` defined once |
| M12 TRACE rows by exact name (139 names) | 139 of 139 ok; the matched set equals TRACE's set; each `fn` defined once |
| toolkit `docs/manual/tests/lint.sh` with `MR_BIN=target/debug/mr` | exit 0, `[lint] OK` (markdownlint, cspell and lychee are not on PATH and were skipped with a WARN; flag-coverage passes) |

The probe file (`crates/mr-cli/tests/zz_probe.rs`) was deleted and the tree is clean
apart from this report.
