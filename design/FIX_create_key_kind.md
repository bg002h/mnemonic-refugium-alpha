# FIX: `create` refuses a key of the other network's kind (xr item U; small-fix track)

Author: Claude Opus 5.5 (claude-opus-5-5), 2026-11-16, as the brief
`briefs/fix-doc-mr-create-key-kind.md` (coordinator dir) asks. Brian 2026-11-16: item U approved
for the small-fix track. Source: the Opus architect's "New finding" and Q1 3-5 in
`agent-reports/architect-w1p0-record-network.md` (coordinator dir), row U of
`status/xr-open-findings.md`.

Base: mr `origin/master` f1373d39 (W1 phase 0 merged; Rust 1.85.0). Line numbers are in the files as
they stand there. Texts are matched ignoring line breaks and runs of white space (the gate does the
same). Toolkit manual: mnemonic-toolkit `origin/master` 2e0e3748.

Small-fix track: no flag, type, `FailureKind` variant or command is added; two refusals are added to
`create`; `upgrade`, `verify` and every other verb are unchanged. The product points this document
decides (section 9 lists them) are confirmed by the architect (review r1).

## 0. What the holder sees

Today (measured at f1373d39, section 4): `mr --network signet create … --keys "@0=<tpub record>"
"@1=<the same key as @1's tpub record, written as an xpub>"` exits 0 and prints the xpub into three
commands and lines the holder later runs: the `--keys "…"` line for `mr verify`, the seat-key line
`seat key: seat @1 (letter P): … xpub xpub6C1F…`, and `` `mk encode --xpub xpub6C1F… …` ``. Two of
them then fail as printed: `mr verify --network signet --seeds … --seat-lines "<that line>"` exits 1
("seat @1: the line's xpub is for mainnet, but `--network` is signet: …"), and `mr verify <card>
--network signet --keys <the printed --keys values>` exits 1 ("seat @1, letter P: no seed and no
plate given: …", the xpub record being set aside by `plates::xpub_gap`, plates.rs L1933). The card
strings are equal to the tpub run's (the card holds no network), so no address is wrong: Important,
not Critical (a printed command fails). The same holds for `--keys-file`, for an mk1 plate made from
the xpub (mk-codec keeps the version: vendor/mk-codec/src/bytecode/xpub_compact.rs L46, L56-66), and
for `--hot-key` records (the hot seat's record goes into `mk encode --xpub`, an account record into
the parentage check's printed `--hot-key "…"`).

After this FIX `create` refuses each such run, exit 1, before it prints any card:

1. **T-KEY** (a `--keys` or `--keys-file` key, plate or record):

   ~~~text
   mr: <part>[; <part>…], but `--network` is <net>: export each key named again with its signer set to <target>, then rerun
   ~~~

   - `<part>` is `<who>: <label>'s xpub is for <theirs>`, one per such key, in stored seat order,
     the hot seat's key (when `--keys` gives one) in its place;
   - `<who>` is `seat @<i>` on a template typed in order, `typed @<j> (stored @<i>)` on one typed
     out of order: the off-path refusal's own rule (`app/create.rs` L1220-1224);
   - `<label>` is `record <k>` or `plate <k>`, `<k>` the key's position among the run's keys from 1
     (`KeyInput::label`, plates.rs L118-120; the off-path refusal's label);
   - `<theirs>` is `mainnet` for a key of main's kind (an xpub), `signet, testnet and regtest` for a
     key of the test networks' kind (a tpub): `seatkey::check`'s two strings (seatkey.rs L374-378);
   - `<net>` is `--network`'s value as printed elsewhere (`main`, `signet`, `testnet`, `regtest`);
   - `<target>` is `a test network (a tpub, at the same path)` on signet, testnet and regtest, and
     `mainnet (an xpub, at the same path)` on main.

   Measured on the prototype (section 4): `mr: seat @1: record 2's xpub is for mainnet, but
   `--network` is signet: export each key named again with its signer set to a test network (a
   tpub, at the same path), then rerun`.

2. **T-HOT** (a `--hot-key` record):

   ~~~text
   mr: `--hot-key` record <k>'s xpub is for <theirs>[; `--hot-key` record <m>'s xpub is for <theirs>…], but `--network` is <net>: export the hot child's records again with its signer set to <target>, then rerun
   ~~~

   `<k>`, `<m>` count the `--hot-key` values from 1 (check (d)'s own counting, spec L19411-19412),
   in value order; `<theirs>` and `<net>` as T-KEY; `<target>` is `a test network (tpubs, at the
   same paths)` on signet, testnet and regtest, `mainnet (xpubs, at the same paths)` on main.

Both exit 1 (create's refusal code, §7 *Exit codes*; no new code). Neither ends with the seat-key
pointer: the key is at its seat's path and is the seat's key, only its version is the other
network's.

## 1. Decisions

### 1.1 Which keys, on which network

| input | signet, testnet, regtest: key of main's kind | main: key of the test kind |
|---|---|---|
| `--keys` record | T-KEY | T-KEY |
| `--keys` mk1 plate | T-KEY (label `plate <k>`) | T-KEY |
| `--keys` seat-key line given as a key (read as a record, `app/keys.rs`) | T-KEY (label `record <k>`) | T-KEY |
| `--keys-file` line (the same `Keys`, `app/keys.rs` `read_with`) | T-KEY | T-KEY |
| `--keys` value bound to the hot seat (optional, §7 L27694-27697) | T-KEY, in the hot seat's place | T-KEY |
| `--hot-key` record, any path (account or seat) | T-HOT | T-HOT |
| a chain run's keyed seat with no key given | not checked: the key is the given card's Pubkeys entry, re-kinded to the run's network (`chainrun.rs` L789-796) | same |
| a chain run's keyed seat with a key given | T-KEY (the given key is the one seated, `app/create.rs` L1114-1125) | T-KEY |

The kind test is `seatkey::check`'s: a key fails when `xpub.network !=
bitcoin::NetworkKind::from(network.to_bitcoin())` (seatkey.rs L367-371; `plates::xpub_gap` L1933 is
the same test). Signet, testnet and regtest share the test kind (`NetworkKind::Test`), so a tpub
passes on each of them, as `seatkey::check` and `xpub_gap` already read it.

### 1.2 The refusal's position (order matters)

- **T-KEY** runs in `create`'s step "rounds and keys" (spec §7 *Order of the run*, L29367), at the
  end of `seat_keys` (`app/create.rs` L908-1310), **after** every refusal `seat_keys` already makes
  and only when it would otherwise return `Ok((out, hot_key, None))` (L1309):
  - the off-path refusal (L1246-1308) comes first. A key both off its seat's path and of the other
    kind gets only the off-path text (with its coin-type lead or hint where it applies), so a
    forgotten `--network` keeps its present "rerun with `--network …`" advice (section 4, R5);
  - when every off-path key is at its own typed number's path (`platelead`, L1287-1299, the refusal
    said once the seeds are read), T-KEY does not run in that run: the deferred off-path refusal
    stands and refuses later;
  - the chain run's in-loop refusals (AT89 kept fingerprint, privacy replacement, Pubkeys mismatch,
    the chain no-key texts, L1061-1166) come first, as today;
  - in a root-mode run (`--root -` or `--root-record`), T-KEY comes where the off-path refusal does:
    before the seeds, before the deferred "has no key" refusal and before the record check
    (ST-RR-06, `rootrun::record_check`, `app/create.rs` L2333). A wrong-kind key in a
    `--root-record` run therefore gets T-KEY, not ST-RR-06: ST-RR-06's xpub test compares the key and
    chain code only (rootrun.rs L1463-1465), so it would pass such a key.
- **T-HOT** runs in `create`'s hot child checks, at the end of check (d) (spec §5c L19374-19413):
  after the parse ("a record not at the path it names refused first") and after `hr::check_paths`
  (two records at one path; a record at a path not required, with its coin-type advice; a required
  path with no record), before (e) one fingerprint (`app/create/hotrun.rs` L830-833). So a record at
  the other coin type's path keeps check (d)'s present text.
- Several keys of the other kind are named in one refusal (as the off-path refusal names every
  off-path key), not one per run.

### 1.3 Key records and hand-backs (§14.1, ruling (b))

`--root-record` reads its records from a hand-back. Since ruling (b) of the architect report
(applied on master: `sitting/handback.rs` L156, L159, L231-232, L525, `RULE_RECORD` and
`RULE_HOT_KEY`), the reader refuses a `record` or `hot-key` line whose xpub is not of the header's
network's kind (ST-FILE-09 in `mr-sitting`, ST-RR-02 in `create`), and ST-RR-03 refuses a header
`network` other than the run's. A hand-back can therefore no longer carry a wrong-kind key into
`create`. `create` still needs its own check there: in a `--root-record` run the seats' keys come
from `--keys` (ST-RR-04: "give its keys with `--keys-file`"; ST-RR-06), not from the hand-back's
records, and the record check (ST-RR-06) compares only the key and chain code (above), so a
holder-typed wrong-kind key passes it. T-KEY covers it (row R9). `create` never reads the hand-back's
`hot` block (`SPEC_mr_sitting.md` §14.2 L770-773; mr-gui gives it by `--hot-key`), so T-HOT covers a
hand-typed `--hot-key`. §14.1 ("nothing about a run without `--root-record` changes") is why this is
a separate FIX and not phase 0's; this FIX changes every `create` run, with or without
`--root-record`, and no `SPEC_mr_sitting.md` text.

### 1.4 What is unchanged

- `upgrade`: its `--keys` (`app/create/uprun.rs` `seat_keys`) and its `--hot-key` (T-HOT is gated
  on `!inp.upgrade` in `hotrun.rs`) are not checked by this FIX. `upgrade` has no kind test either
  (a grep of `NetworkKind`, `.network !=` and `xpub_gap` in `app/create.rs` and `app/create/` finds
  only chainrun.rs L793 and rootrun.rs L1258), and its `--hot-key` takes a record at main's version
  on testnet, exit 0 (measured, R7), so it likely has the same printed-command defect; it is filed
  (section 9), not fixed here, to keep the small-fix track's scope to item U as approved.
- `verify`'s parentage form (`--hot-key`, `app/verify/parentage.rs` L265, `check_paths(…, false)`):
  unchanged.
- `--sibling-keys`: unchanged (it keys a sibling card; whether a wrong kind there reaches a printed
  command was not measured; filed, section 9).
- The record-parse check, `plates::parse_record`, stays network-free (it runs before the network is
  in reach in `app/keys.rs`, and every verb uses it).

## 2. Spec delta (`design/SPEC_refugium_mr1.md`)

S1. §7 `create`, L27703-27704. Old:

~~~text
record whose xpub is not at the path it names is refused first, in every verb (§2, E52 R2-3). Before the letter checks,
~~~

New:

~~~text
record whose xpub is not at the path it names is refused first, in every verb (§2, E52 R2-3). Then, when no key is refused so, `create` refuses (exit 1) a `--keys` or `--keys-file` key, record or plate, whose xpub is of the other network's kind (an xpub on signet, testnet or regtest; a tpub on mainnet), naming every such key in stored seat order, the hot seat's in its place: "<who>: <label>'s xpub is for <mainnet | signet, testnet and regtest>[; …], but `--network` is <net>: export each key named again with its signer set to <a test network (a tpub, at the same path) | mainnet (an xpub, at the same path)>, then rerun", <who> and <label> as the off-path refusal's (§4), in a `--root -` or `--root-record` run before the seeds and the record check (*default*, errata E87, xr item U: as built such a key was taken and printed into the `mr verify --keys` line, the seat-key line and `mk encode --xpub`, and `verify` then refused them). Before the letter checks,
~~~

S2. §5c check (d) (L19374-19413), its last line L19413. Old:

~~~text
readings of PRs 45 and 47, item 17). (e) One fingerprint across
~~~

New:

~~~text
readings of PRs 45 and 47, item 17); then, in `create` only, records whose xpub is of the other network's kind, every one named in value order, "`--hot-key` record <k>'s xpub is for <mainnet | signet, testnet and regtest>[; `--hot-key` record <m>'s xpub is for …], but `--network` is <net>: export the hot child's records again with its signer set to <a test network (tpubs, at the same paths) | mainnet (xpubs, at the same paths)>, then rerun" (*default*, errata E87, xr item U; `upgrade` and `verify`'s parentage check do not run it). (e) One fingerprint across
~~~

S3. §7 `create` *Order of the run*, L29366-29367. Old:

~~~text
the tip check; rounds and keys; the seeds;
~~~

New:

~~~text
the tip check; rounds and keys (the off-path refusal, then a key of the other network's kind, above); the seeds;
~~~

S4. `design/SPEC_ERRATA_mr_v0_1.md`: a new entry after E86 (the file's last, ends L15804):

~~~text
## E87 (erratum): xr item U, `create` refuses a key of the other network's kind

§7 `create` (after "a record whose xpub is not at the path it names is refused first"), §5c check (d) and §7 `create` *Order of the run*. `create` took a `--keys`, `--keys-file` or `--hot-key` key whose xpub was of the other network's kind (an xpub on signet, a tpub on mainnet), exit 0, and printed it into the `mr verify --keys` line, the seat-key line and `mk encode --xpub`; `mr verify --seat-lines` and `mr verify --keys` then refused them (exit 1). `create` now refuses such a key, exit 1: for `--keys` and `--keys-file`, after the off-path refusal; for `--hot-key`, at the end of check (d). `upgrade`, `verify` and the record parse are unchanged. Justification: the Opus architect's finding (architect-w1p0-record-network, "New finding", graded Important: a printed command fails); Brian, 2026-11-16, item U to the small-fix track; texts decided by `design/FIX_create_key_kind.md` and confirmed by the architect.
~~~

No TRACE quote is stranded: the only TRACE quote in these spans, "a record whose xpub is not at the
path it names is refused first, in every verb", stays whole (the gate's `trace` stage runs
`trace-quote-check.py`). `design/SPEC_mr_codec_api.md`: unchanged (both refusals are untyped
`Failure`s; no `FailureKind` variant).

## 3. Code delta (prose; the builder writes it)

- `crates/mr-codec/src/app/create.rs`, `seat_keys`, just before L1309 `Ok((out, hot_key, None))`:
  for each stored seat `i` in `0..n`, the key is `hot_key` when `Some(i) == hot`, else `out[i]`;
  each given key whose `xpub.network` is not `NetworkKind::from(network.to_bitcoin())` adds a part;
  any part refuses with T-KEY (`Failure::fail`). `out[i]` holds a key at its seat's path (the
  off-path loop pushes only those) or a chain run's re-kinded Pubkeys entry (position 0, always the
  run's kind).
- `crates/mr-codec/src/app/create/hotrun.rs`, after L830 `record.keys = hr::check_paths(…)?;` and
  before (e): when `!inp.upgrade`, each `parsed` record (value order, `<k>` from 1) whose
  `xpub.network` is not the run's kind adds a part; any part refuses with T-HOT.
- The `<theirs>` strings are `seatkey::check`'s; the builder may share one helper with
  `seatkey.rs` L374-378 (`network::coin_networks` already returns the same two strings by coin
  type). No other file changes; `mr-cli` needs no change (both are library refusals).

A prototype of exactly this was built in a scratch worktree (not committed) to measure section 4's
GREEN column and section 6's list.

## 4. RED rows

Fixtures (signet only; no seed is printed in a row's expected output):
- `REC0` and `REC1`: api_parity.rs L14-15 (`@0=[9a6a2580/270028h/1h/0h]tpubDCCa6we3…`,
  `@1=[5d388376/270028h/1h/1h]tpubDCNt3mHo…`). `X0`, `X1`: the same two keys re-encoded at main's
  version (`X1` = `@1=[5d388376/270028h/1h/1h]xpub6C1FXXU87otEEYxN7XpUH1KE6Ltr5tf8U3KFGiWyfjZM12FcfTmDhXsECst2spGneeWS2tgTrpN2xivwwbHh7Ft9Dmb7jN37TjYGiwzjRXU`,
  `X0` = `@0=[9a6a2580/270028h/1h/0h]xpub6BpwahpMR1UJJULH5h3yvSrvFum7YBQi3TWtLZFL382pzspsSZm1TxPVYzmnxmxJydvzo8bXBp6jECtrF12jcuXLRNgc8HhCPDvrHW73xXv`).
- `BASE` = `mr --network signet create --template-preset owner-heir --preset none --height 324700
  --time 1790985704 --seat-map B,P --role owner=creator:B --role heir=heir:P
  --no-other-cards-on-these-paths` (api_parity.rs L218-240's command).
- `P1`: `@1=` and the two strings the printed `mk encode --xpub <X1's xpub> --origin-fingerprint
  5d388376 --origin-path "m/270028'/1'/1'" --policy-id-stub 0aeaa2ea` gives (run with the installed
  `mk`, exit 0).
- `HOT`: pr45_build.rs `oh_record(0)` with `c.network = Network::Signet` set before `rec(…)` (records
  at m/86'/1'/0', m/84'/1'/0', m/49'/1'/0', m/44'/1'/0', m/270028'/1'/0', values 1 to 5), stdin
  "Alice's phone".
- `J1R`: w1p0_root_record.rs `j1_signet()` and `j1_hb(&j)`, run by `rec_run`.

Each row, its command, the expected output after the fix, and the RED run at f1373d39 (`mr
0.1.0-alpha.1 (f1373d39)`):

| row | command | expected after the fix | at f1373d39 (run) |
|---|---|---|---|
| R1 `xrkk_keys_other_kind_refused` | `BASE --keys REC0 X1` | exit 1; stderr's last line exactly `mr: seat @1: record 2's xpub is for mainnet, but `--network` is signet: export each key named again with its signer set to a test network (a tpub, at the same path), then rerun`; stdout holds no `mr1` card string and no `mk encode` | exit 0; stdout L37 `--keys "…" "@1=[5d388376/270028'/1'/1']xpub6C1F…"`, L143 seat-key line `xpub xpub6C1F…`, L182 `` `mk encode --xpub xpub6C1F…` `` |
| R1 leg: both | `BASE --keys X0 X1` | exit 1; `mr: seat @0: record 1's xpub is for mainnet; seat @1: record 2's xpub is for mainnet, but `--network` is signet: export each key named again with its signer set to a test network (a tpub, at the same path), then rerun` | exit 0 |
| R1 leg: control | `BASE --keys REC0 REC1` | exit 0 (unchanged) | exit 0 |
| R1 leg: printed check | R1's control, then its printed seat-key line for seat @1 into `mr verify --network signet --seeds <zebra ×24> --seat-lines "<line>"` | exit 0, `verify: passed for the seeds these lines name` (unchanged) | control exit 0; the xpub run's line gives exit 1, `mr: seat @1: the line's xpub is for mainnet, but `--network` is signet: …` |
| R2 `xrkk_keys_file_other_kind_refused` | `BASE --keys-file <file: REC0's line, X1's line>` | R1's line, exit 1 | exit 0, stdout byte-equal to R1's |
| R3 `xrkk_plate_other_kind_refused` | `BASE --keys REC0 P1` | exit 1; R1's line with `plate 2` for `record 2` | exit 0; `xpub6C1F…` printed 3 times |
| R4 `xrkk_keys_tpub_on_main_refused` | mainnet: pr35_purpose_number.rs `pr35_create_mainnet_mints`'s run (`c13::Cr::new(OH)`, `cr.network = Network::Main`, `.with(&["--delta-blocks", "52560", "--accept-tip"])`; its `--keys` are `@0=` record 1 then `@1=` record 2, `Cr::args`, m13a_common/mod.rs L217-229) with `cr.record_over` at 1 set to `cr.record(1)` re-encoded at the test version (the same key, at m/270028'/0'/1') | exit 1; stderr's last line exactly `mr: seat @1: record 2's xpub is for signet, testnet and regtest, but `--network` is main: export each key named again with its signer set to mainnet (an xpub, at the same path), then rerun`; control (`record_over` unset) exit 0, as `pr35_create_mainnet_mints` | **not run by the author** (the brief limits the author's RED runs to signet); the builder runs it at RED and expects exit 0 there |
| R5 `xrkk_off_path_before_kind` | `BASE --keys "@0=<X1's record>" "@1=<REC0's record>"` | exit 1; stderr's last line exactly the off-path text, unchanged: `mr: seat @0: record 1 is at m/270028'/1'/1', not at this seat's path m/270028'/1'/0'; seat @1: record 2 is at m/270028'/1'/0', not at this seat's path m/270028'/1'/1'; see "If a seat's key is in doubt" in `mr --help``; no `xpub is for` | the same line, exit 1 (a control that stays; it fails a check placed before the off-path refusal) |
| R6 `xrkk_hot_key_other_kind_refused` | `HOT` with value 5 (m/270028'/1'/0') re-encoded at main's version | exit 1; `` mr: `--hot-key` record 5's xpub is for mainnet, but `--network` is signet: export the hot child's records again with its signer set to a test network (tpubs, at the same paths), then rerun `` | exit 0; prints `` `mk encode --xpub xpub6DJr…` `` for seat @0 |
| R6 leg: account | `HOT` with value 2 (m/84'/1'/0') re-encoded | exit 1; the same with `record 2` | exit 0; the parentage check's printed `--hot-key "…"` holds `xpub6CZ7…` |
| R6 leg: both | `HOT` with values 2 and 5 re-encoded | exit 1; `` mr: `--hot-key` record 2's xpub is for mainnet; `--hot-key` record 5's xpub is for mainnet, but … `` (the rest as R6) | exit 0 |
| R6 leg: control | `HOT` | exit 0 (unchanged) | exit 0 |
| R7 `xrkk_hot_key_upgrade_unchanged` | pr45_build.rs `up_record(i, |_| {}, &["--first-hot-child", "A"])` (testnet, as that fixture is), value 5 re-encoded at main's version | exit 0, as the control (stderr holds no "xpub is for"); prototype: control exit 0, swapped exit 0 | exit 0, control exit 0 (a control that stays; it fails T-HOT without the gate) |
| R8 `xrkk_hot_seat_key_other_kind` | `HOT` with `@0=<value 5's record re-encoded at main's version>` inserted as the first `--keys` value, before `HOT`'s own `@1=` record (the `--hot-key` records unchanged) | exit 1; stderr's last line exactly `mr: seat @0: record 1's xpub is for mainnet, but `--network` is signet: export each key named again with its signer set to a test network (a tpub, at the same path), then rerun`; control (value 5's record, unchanged, as that first `@0=` value) exit 0 | exit 0 (control exit 0) |
| R9 `xrkk_root_record_key_other_kind` | `J1R` with seat @1's `--keys` record re-encoded at main's version (the hand-back unchanged) | exit 1; stderr's last line exactly `mr: seat @1: record 2's xpub is for mainnet, but `--network` is signet: export each key named again with its signer set to a test network (a tpub, at the same path), then rerun` (not ST-RR-06); control (`J1R` unchanged) exit 0 | exit 0: ST-RR-06 passes the key (control exit 0) |
| R9 leg: `--root -` | `j1_signet()`'s `--root -` run (`root_run`) with the same key | exit 1; the same line | exit 0 |

Rows R1, R2, R3, R5 are in a new file `crates/mr-cli/tests/xr_key_kind.rs` (one `#[path] mod` line
in `tests/all.rs`); R4 there too; R6, R7, R8 are appended to `pr45_build.rs` (its `rec`,
`oh_hot_seeds`, `up_record` helpers); R9 to `w1p0_root_record.rs` (its `rec_run`, `with_key`).

Mutants each row catches: a check before the off-path refusal (R5); a check over `--keys` only, not
`--keys-file` (R2: both go through `Keys`, so this mutant is a reader-level one); a check on records
only (R3); a hardcoded "main is wrong" test (R4); a check placed after the hot child's (e) or on
account records only (R6 legs); T-HOT without the `upgrade` gate (R7); a check over `out` that skips
the hot seat (R8); a check placed after the record check (R9: ST-RR-06 would pass the key and the
run would mint).

## 5. Spec-sentence to row coverage map

| spec sentence (new text) | row |
|---|---|
| S1 "refuses (exit 1) a `--keys` or `--keys-file` key, record or plate, whose xpub is of the other network's kind" | R1, R2, R3 |
| S1 "(an xpub on signet, testnet or regtest; a tpub on mainnet)" | R1 (signet), R4 (main) |
| S1 "naming every such key in stored seat order, the hot seat's in its place" | R1 leg both, R8 |
| S1 "Then, when no key is refused so" | R5 |
| S1 "in a `--root -` or `--root-record` run before the seeds and the record check" | R9 |
| S2 "in `create` only, records whose xpub is of the other network's kind, every one named in value order" | R6 and its legs |
| S2 "`upgrade` and `verify`'s parentage check do not run it" | R7 (upgrade); verify: no row (unchanged code path, `check_paths(…, false)`) |
| S3 order "rounds and keys (the off-path refusal, then a key of the other network's kind, above); the seeds" | R5, R9 |

## 6. Tests that change

None. Measured: the prototype (section 3, plus four print-only scratch tests) under
`cargo nextest run --locked --workspace --no-fail-fast` at `-j 4`: `Summary [546.611s] 4756 tests
run: 4756 passed, 34 skipped`, exit 0. No existing test or golden gives `create` a key of the other
network's kind and expects it to mint, so no existing test is rewritten, deleted or re-blessed; the
build only adds section 4's nine rows.

## 7. TRACE (`design/TRACE_mr_v0_1.md`)

A new section after "## FIX xr create shapes: …" (L8095-8111) and before "## Counts per phase"
(L8112), headed exactly "## FIX create key kind: `create` refuses a key of the other network's kind
(xr item U)", one sentence naming this FIX and the rows' files, then the eight-column table (Spec §,
Line, Quote, Rule (short), Kind, Phase, Test-row prefix, Gate). Phase **XRKK**, Kind P, Gate empty,
nine rows named as their tests; each Rule cell is the row's "expected after the fix" cell of
section 4 with its legs; Line is the line the quote starts on after the spec edit (not checked).
The quotes (each a substring of S1 or S2's new text):

| row | Spec § | Quote |
|---|---|---|
| R1, R2, R3, R4 | §7 create | "whose xpub is of the other network's kind (an xpub on signet, testnet or regtest; a tpub on mainnet)" |
| R5 | §7 create | "Then, when no key is refused so, `create` refuses (exit 1)" |
| R6 | §5c | "then, in `create` only, records whose xpub is of the other network's kind, every one named in value order" |
| R7 | §5c | "`upgrade` and `verify`'s parentage check do not run it" |
| R8 | §7 create | "naming every such key in stored seat order, the hot seat's in its place" |
| R9 | §7 create | "in a `--root -` or `--root-record` run before the seeds and the record check" |

The "Counts per phase" table is not extended. `scripts/trace-runs-rows.txt` gains
`["xrkk_keys_other_kind_refused", "not printed"]` (the advisory check flags it: its Rule names `mr verify`; its leg
runs a printed seat-key line, not a printed command), and each of R2-R9 that the advisory check flags is listed
`"not printed"`; no row is listed `"printed"`. `trace-quote-check.py` and `trace-runs-check.py`: 0 misses after the build (gate
`trace`).

## 8. Toolkit manual delta (mnemonic-toolkit `docs/manual/src/40-cli-reference/45-mr.md` at 2e0e3748; not applied by this FIX's build)

A toolkit PR in lockstep, merged before this FIX's mr PR, then `ci/toolkit-manual.rev` set to toolkit
master (CLAUDE.md). No flag changes; printed text does.

M1. L4392 (`mr create`, *Table and card checks*, the end of the off-path paragraph that starts at
L4372). Old:

~~~text
by the typed number its kit line names). When a tie and a seed disagree,
~~~

New:

~~~text
by the typed number its kit line names). When every key is at its seat's path, a key whose xpub is of the other network's kind (an xpub on signet, testnet or regtest, a tpub on mainnet; a record, a plate or a `--keys-file` line) is refused, exit 1, every such key named in one line: ``seat @1: record 2's xpub is for mainnet, but `--network` is signet: export each key named again with its signer set to a test network (a tpub, at the same path), then rerun``. When a tie and a seed disagree,
~~~

M2. L3932-3933 (*Minting from the hot child's public record*, the check list that starts at L3923). Old:

~~~text
give the hot child's record at <path> ```) and one master fingerprint across the records, not `00000000`.
~~~

New:

~~~text
give the hot child's record at <path> ```; in `create`, a record whose xpub is of the other network's kind, ``` `--hot-key` record 5's xpub is for mainnet, but `--network` is signet: export the hot child's records again with its signer set to a test network (tpubs, at the same paths), then rerun ```) and one master fingerprint across the records, not `00000000`.
~~~

## 9. FOLLOWUPS, gate, and the points for the architect

FOLLOWUPS (`design/FOLLOWUPS.md`), filed by the build:
- `upgrade-key-kind` (open): `upgrade`'s `--keys` and `--hot-key` take a key of the other network's
  kind (no kind test in `uprun.rs`; not measured); decide whether T-KEY and T-HOT extend to it.
- `sibling-keys-kind` (open): whether a `--sibling-keys` key of the other kind reaches a printed
  command (not measured).
- `create-key-kind-manual` (owed-to-build): section 8's M1 and M2 and the `ci/toolkit-manual.rev`
  bump; closed by the commit that bumps the pin.

Gate: `bash scripts/create-key-kind-fix-gate.sh` (committed with this document; stages `pre` on
master; `spec`, `cli`, `rows`, `trace` after the build; `manual-pre` / `manual-post` with
`TOOLKIT_MANUAL=<45-mr.md>`; its header states what it does not cover). Measured by the author:
on master f1373d39, `pre`, `trace` and `manual-pre` (toolkit 2e0e3748) pass, `spec` fails (8
FAILs, nothing applied yet) and `cli` fails on R1, R1 both, R2 and R3 (exit 0, want 1) while R1
control, R1 printed-check and R5 pass; with the prototype's `mr` (section 3), `cli` passes, 7 of 7.
`rows` is run by the builder (the rows do not exist before the build).

Points confirmed by the architect (review r1):
- P-1: T-KEY's text (section 0 item 1).
- P-2: T-HOT's text (section 0 item 2).
- P-3: the scope: `upgrade` unchanged and filed (section 1.4), T-HOT gated on `!inp.upgrade`.
- P-4: one refusal naming every such key, not the first only (section 1.2).
- P-5: errata number E87 and the TRACE phase name XRKK.

No STOP: the fix needs no new flag, type, `FailureKind` variant or command.
