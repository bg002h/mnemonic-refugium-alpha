# Whole-diff review: JF2 items R2-3, R2-5 (and review r3 N-1), round 1

Reviewer: independent adversarial whole-diff review (Claude Opus 5.5), 2026-10-02.
Scope: `2ed02c9..f577cd7` (RED `8e098e6`, GREEN `20f1a2d`, docs `f577cd7`) on
`claude/project-thread-o0042a`, plus toolkit `0af1e33` (`docs/manual/src/40-cli-reference/45-mr.md`).
Inputs read: FIXLIST-r2 R2-3, R2-5, R2-6, R2-46; errata E50, E52 (R2-3, R2-5, review r3 N-1);
spec §7 `create` L8803-8808, §3 L4009-4016, §3 L3880-3885; vendored
`vendor/mk-codec/src/string_layer/{bch.rs,pipeline.rs}`, `key_card.rs`, `bytecode/encode.rs`.

**VERDICT: GREEN, 0 Critical / 0 Important / 1 Minor / 3 Nit.**

## Gates (run once, captured)

- `CARGO_INCREMENTAL=0 cargo test --locked --workspace --no-fail-fast` → `target/tmp/jf2b2-r1.txt`:
  **1,897 passed, 0 failed, 30 ignored** (104 test-result blocks). Matches the commit's claim.
- `cargo fmt --check`: clean. `cargo clippy --locked --all-targets -- -D warnings`: clean.
- The 11 rows by exact name (`cargo test -- --exact`; cargo-nextest is not installed on this box):
  library 4 of 4 (`jf2_3_record_depth_child_checked`, `jf2_5_plate_checksum_per_string`,
  `jf2_2_unhardened_record_warning`, `jf2_1_conf_note_drop_only_own_network`), CLI 7 of 7
  (`jf2_3_every_verb_refuses_record_off_path`, `jf2_3_create_seed_key_other_path`,
  `jf2_5_every_verb_refuses_corrected_plate`, `jf2_5_every_verb_refuses_uncorrectable_plate`,
  `jf2_5_clean_plates_read_by_every_verb`, `jf2_2_keys_unhardened_record_warns`,
  `jf2_1_export_conf_chain_note`): **11 of 11**. Every row name exists in TRACE verbatim.
- CI for `f577cd7` (run 36984413501): fmt, doc, clippy, cargo test (linux), regtest (Bitcoin Core
  31.1), vendor-freshness: success; windows in progress at review time; macOS skipped (as before).

## Verified (no finding)

- **Every plate-reading path is checked.** All `--keys`, `--keys-file` and `--sibling-keys` values
  reach `plates::read_key` through `keys::read` (`verify.rs:168`, `member.rs:190`, `address.rs:189`,
  `export.rs:597`, `create.rs:1445` for create and upgrade, `seat.rs:85`, `create/sibling.rs:178`).
  The only other `mk_codec::decode` calls are `keys.rs:82` (after `read_key` succeeded, so the plate
  is already verified) and `keys.rs:118` (file grouping only; see N-1).
- **mk-codec semantics.** `mk_codec::decode` = `key_card::decode` = `string_layer::pipeline::decode`,
  which calls `decode_string(s)` on each string unchanged (no trimming, case folding or separator
  handling of its own beyond what `decode_string` does). `check_plate_strings` calls the same
  `decode_string` on the same trimmed strings, so any string `decode` would correct has
  `corrections_applied > 0` here; there is no input (case, separators, chunk header) that the check
  accepts and `decode` corrects. Both `bch_correct_regular` and `bch_correct_long`
  (`bch.rs:411-460`, `469-515`) return `corrections_applied: 0` only after a clean
  `bch_verify_*`, and `positions.len()` after a correction; a checksum-region-only correction also
  counts and is refused (correctly: not a codeword). `BchUncorrectable` is the only uncorrectable
  error; other errors are left to `decode`'s text, cut by `common::key_reason` as before (E47).
- **Depth/child check.** Mirrors `bytecode/encode.rs` L62-80 exactly (depth = component count;
  child = last step, `Normal{0}` for the empty path). `ChildNumber` equality distinguishes hardened
  from unhardened (`jf2_3_record_depth_child_checked` covers `0` vs `0'`). Master `[fp]xpub` at
  depth 0 is read. Paths over 255 steps are already refused earlier (`plates.rs:273`); a 256+ path
  could not pass `usize::from(depth) == len` anyway. Plates cannot be off-path (mk-codec reconstructs
  depth/child from the path). md1-keyed seats in `upgrade` come from `keyed_xpub`, which builds depth
  and child from the path, so they are consistent and do not go through `parse_record`.
- **Legitimate records.** A standard `[master-fp/path]xpub` from Core, Sparrow, Coldcard, Liana
  etc. sits at its path and is read; an md1 upgrade path (§3 L3882-3884) is read the same way. The
  r1 M-2 warning still fires for a key really at an unhardened path; only stripped-`'` Refugium
  records (whose xpub is at the hardened path) turn into refusals, with R2-2's hint
  (`looks_merged`), which is the intent of the owner's choice. I found no legitimately exported
  record that is now refused (but see N-3 for `mr`'s own depth-0 foreign-key text).
- **E47.** The record refusal prints only parsed values (path re-rendered from `DerivationPath`,
  the xpub's depth and child), never the xpub or the typed text; `PlateChecksum` prints positions
  and counts only; `SeedKeyOtherPath` prints position, letter, master fingerprint (E50 allowlist),
  typed seat and path. `quiet_chars` does not damage the new texts (the rows assert the full text
  through the CLI).
- **Exit codes**: all three refusals exit 1 (rows assert it). **m9_guard `every_error`** has both
  `PlateChecksum` forms and `SeedKeyOtherPath`.
- **SeedKeyOtherPath vs E50.** It runs after `by_seed` and before word1/seat-map/letter checks;
  it fires only for a seat no seed fills whose fingerprint equals a given seed's master fingerprint.
  A missing or wrong passphrase changes the master fingerprint, so passphrase cases still fall to
  the E50 paths (E52 says so). The hot child (added as a seed by the caller) fills its own seat, and
  a hot parent's fingerprint is never the child seat's. No E50 reading is pre-empted in `verify`,
  `member`, `address`, `export` (the check is `create_letters` only).
- **Regtest rows.** `m14_regtest.rs` builds records only via `xpub_at(seat path)` helpers and
  plates via `mk encode`; none damages a plate; no row filters export stdout by a `bitcoin.conf`
  prefix. CI's Core 31.1 job passed on `f577cd7`.
- **Snapshots.** The four `m12_golden` export snapshots change only the one bitcoin.conf line into
  three; nothing else moved.
- **Windows.** No new `cfg(unix)`; keys files still normalise CRLF; the new rows compare stderr
  with `contains`.
- **Manual (`0af1e33`).** Checksums row, `--keys "[fp/path]xpub"` row, `create`'s seed refusal and
  the bitcoin.conf lines/example match the code's texts.
- **Spec citations.** L8805-8808 ("a key at any other path is refused, naming the path to export
  it at") and L4011-4016 ("verifies only … never corrects silently") are quoted accurately;
  applying L4011's card rule to plates is labelled interpretation in E52, as the fix list asked.

## Critical

None.

## Important

None.

## Minor

**M-1. `SeedKeyOtherPath`'s remedy is a dead end in `upgrade` for a seat the md1 keys.**
`crates/mr-codec/src/seating.rs:2843-2867` (text `crates/mr-codec/src/error.rs:1159-1161`). In
`upgrade`, a seat the md1 keys takes the md1's xpub and declared fingerprint
(`crates/mr-cli/src/create/uprun.rs:226-241`; `create.rs:1684-1692`). If a given seed has that
fingerprint but does not derive the md1's xpub at the md1's path (an md1 built from a wrong-path
export, J4's mistake one step earlier), the refusal says "export the key at <path> again and give it
with `--keys @<j>=`"; doing so is refused by `uprun.rs:228-232` ("the md1 card carries this seat's
xpub, and key k is another key: `upgrade` keeps the md1's keys"). Repro (by reading; no md1 with a
foreign xpub is in the fixtures): md1 with Fingerprints TLV declaring seed B's fingerprint at
`@1`, Pubkeys TLV holding B's key at m/84'/1'/0', path m/48'/1'/0'/2'; `mr upgrade <md1> --seeds
<A>,<B> …`. The diagnosis ("not the one given") is still right, so this is text only. Fix: when
`inputs.upgrade` and the seat is md1-keyed, say the md1's key for that seat is not this seed's at
that path ("the md1 was made from a key at another path; `upgrade` keeps the md1's keys: `create` a
card on a new account"), or carry a flag in `CreateSeat`; add a row.

## Nit

**N-1. `--keys-file`: an uncorrectable last string can glue the next plate on, and "of n" then
counts its strings.** `crates/mr-cli/src/keys.rs:118` keeps a plate open while `mk_codec::decode`
fails. With a plate whose last string is beyond correction followed by a bare (unbound) mk1 line,
the next plate's strings are appended, and `PlateChecksum` reports "string 2 of 4". Refused either
way and the string named is right; only the count misleads. Grouping is pre-existing.

**N-2. `jf2_5_clean_plates_read_by_every_verb` does not assert success.**
`crates/mr-cli/tests/jf2_items.rs:665-673` checks only that stderr lacks "checksum" and "key 1"; a
clean-plate run that fails for an unrelated reason passes the row. Assert exit 0 for the runs that
should succeed (or pin each run's expected outcome).

**N-3. `mr`'s own foreign-key text is now refused if pasted back as a record, with "the device
exported another path".** `crates/mr-codec/src/render.rs:900-911` prints a key with no seat as
`[fp/path]tpub…` at depth 0, child 0 (md-codec's reconstruction; R2-K3). Given back to `--keys`, it
is refused as off-path, naming a device export as the cause. Rare (it re-feeds the card's own key),
so a note in the manual's `member` foreign-key text, or a clause in the refusal for depth 0 under a
non-empty path, would do.
