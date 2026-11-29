# Whole-diff review: JF2 Minors batch M1, round 1

Scope: `8760098..4c11e34` (RED `04d3141`, GREEN `9b693c4`, docs `4c11e34`)
and toolkit `88bfe21` (`docs/manual/src/40-cli-reference/45-mr.md`).
Items: FIXLIST-r2 R2-6, R2-7, R2-8, R2-9, R2-14, R2-15, R2-16, R2-17 and the
r2-and-4-r1 review's M-1, N-1, N-2, N-3. Reviewer: independent adversarial
whole-diff review (one agent, shared checkout).

## Gates (run once, captured)

- `CARGO_INCREMENTAL=0 cargo test --locked --workspace --no-fail-fast`
  (`target/tmp/jf2m1-r1.txt`): **1,915 passed, 0 failed, 30 ignored**.
- `cargo fmt --check`: clean. `cargo clippy --locked --all-targets -- -D warnings`: exit 0.
- The 12 new TRACE rows by exact name (`cargo test --test jf2_items -- --exact …`;
  nextest is not installed on this box): **12 of 12** (11 CLI, 1 library), matching TRACE.
- CI for `4c11e34` (run 36999789498): success. `9b693c4`: success. `04d3141`
  (RED): failure, as expected.
- Manual flag coverage: the full `make lint` needs md/ms/mk binaries that are not
  built here. I ran `tests/lint.sh` step 4 with a scratch list holding only the 10
  `mr` lines, the other four BINs set to `true`, and `MR_BIN=target/debug/mr`.
  Result: 0 FAIL, completeness passed. No flag was added or removed by this
  diff; only help texts changed, and the manual's flag rows quote the new help
  verbatim (`--seeds` ×6, create/upgrade `--keys`, `--set-id`, `--digest`).

## Critical

None.

## Important

**I-1. R2-6's tail can name a seed that is right for another seat of the same
letter, and tell the user to leave it out.**
`crates/mr-codec/src/seating.rs:2604-2606` (`no_fingerprint_seed`):

```rust
let given = self.live_seeds()
    .find(|&si| self.seeds[si].letter() == l && Some(self.fp(si)) != self.seat_fp[i]);
```

This picks the *first* live seed of the letter whose fingerprint is not seat
`i`'s. When two seats share a letter, that can be the seed that correctly
fills the other seat. Letters are only 16 values (`seeds.rs` `letter_of`:
the top 4 bits of entropy), so a collision is common: about 19% for 3 seeds
and about 49% for 5. `fp_candidates` (`:2420-2428`) already excludes seeds
whose fingerprint some seat declares (`!seat_fps.contains(..)`). The new
search drops that filter, so the seed it names is not the candidate that
caused the refusal.

Repro: a temporary probe in `crates/mr-codec/tests/` (since removed).
`SeatCase::new("wsh(multi(2,@0,@1,@2))", [tag(0,"a"), tag(0,"a-two"),
tag(2,"c")], Verify)` with seeds `[tag(0,"a"), tag(0,"a-wrong"), tag(2,"c")]`
gives:

```
seat 1, letter A: no given seed has its fingerprint; seed 1 has this letter but fp d4f2f9fd, not the card's 843a67b9: a wrong seed or a wrong passphrase? (`verify`, `member` and `address` take no passphrase yet: if seed 1 has one, leave it out and give seat 1's mk1 plate with `--keys`)
```

Seed 1 is seat @0's correct seed (d4f2f9fd is seat @0's fingerprint). The
wrong one is seed 2. Before this diff the text was neutral. Now, in a common
configuration and on a recovery path, it tells the user a correct seed is
wrong and should be left out. The same applies at the a0 keyed-seat site
(`:1867`): a seed of the letter carrying another same-letter seat's
fingerprint is named as wrong.

Fix: choose `given` among live seeds of the letter whose fingerprint
matches **no** seat's declared fingerprint, as `fp_candidates` does (and
prefer unused ones). If there is none, emit no tail (`seed: 0`). Add a row
with two seats of one letter, the right seed given first.

## Minor

**M-1. `--against` still compares ids of different kinds when both sides are
"keyed" but differently.** `crates/mr-cli/src/verify.rs:226`. Routing is
`d.is_wallet_policy() == md1.is_wallet_policy()`, and `is_wallet_policy` is
"any Pubkeys entry" (`vendor/md-codec/src/encode.rs:88`). md-codec's
`compute_wallet_policy_id` hashes a per-`@N` presence byte for fingerprint
and xpub (`vendor/md-codec/src/identity.rs` ~L263-266). So both of these
still fail as "does not match" for the same wallet, which is R2-14's
symptom:

- a card keyed at @0 against an md1 keyed at @1;
- two fully keyed descriptors where one omits fingerprints.

The fix list scoped R2-14 to "exactly one side keyed", so this is not a
regression. Suggest using `against_mixed` whenever the per-seat
(fp, xpub) presence of the two differs, or filing it as a residual under
E52 R2-14.

## Nit

**N-1. `member`/`address` still advise `--accept-stub-mismatch` for another
card's plate.** `plates.rs:458-473`. `foreign` reaches only `verify`'s error
and the warning paths. The `StubMismatch` refusal in the refusing verbs
offers the override, and accepting it then prints the "another card's"
warning. The fix list asked for `export` and `verify` only. Optional: add
`foreign` to `StubMismatch`.

**N-2. The `--set-id` usage error carries the digest's parenthetical.**
`verify.rs:47-51`. ``(`export`'s `[card …]` shows only the first 8)`` is
about the card digest. `--set-id 0011…(17)` prints it too. Text only.

**N-3. A passphrase seed that both fills a cold seat and is the hot child's
parent loses the hot clause.** `guard.rs` `passphrase_seed_lines`. The
`Some(h) if p.seats.is_empty()` arm only. The general arm then says to leave
the seed out and confirm its seats by records, and never mentions that the
hot seat then needs the child's own words or its plate. Append the hot
clause when `hot_seat` is set.

**N-4. The records-only step says "in these `mr verify` runs" but sits before
the extra-plate `mr verify --seeds EVERY_SEED_BUT_L` lines.** Those runs fail
the same way with a passphrase seed. Placement follows E52 R2-7, after the
heir line. Wording could say "in every `mr verify` run below and above".
The splice also keys on the prefix `"each heir and co-signer runs"`
(`create.rs:2427-2431`): if that text ever changes, the step is silently
dropped. A shared constant or a test-backed position would harden it. The
current row covers it today.

**N-5 (implementer's not-fixed item 1). `KeyedSeatMismatch` has no
no-passphrase note.** `error.rs:1039-1048`. I agree it can wait. Its remedy
"drop it" is actionable on a keyed seat: the card's xpub fills the seat
once the seed is dropped. So the user is not stuck, unlike R2-7's cases. It
is filed under `mr-m11-passphrase-prompt`. Adding the note now would cost
one line for consistency, but it is not required.

**N-6 (implementer's not-fixed item 2). `upgrade`'s unbound-key refusal does
not show the form.** `create/uprun.rs:147-151`. The fix list's R2-8 names
`create` only, and `upgrade --help` now says "each bound `@i=` …
(`--keys @0=KEY @1=KEY …`)", so the form is one `--help` away. Showing
`--keys @0=KEY … @{n-1}=KEY` (less the md1-keyed seats) is a 5-line change.
Fine to fold now or leave.

## Checked and found correct

- **R2-6 `create_letters` (None, None).** `seating.rs:3041-3066`. `by_seed`
  is complete before the loop. The arm excludes derived children and a
  seated child's parent (`p != 0`). It uses `seats[i].typed` for `@j`.
  `SeedKeyOtherPath` still runs first. With no unseated seed, the old
  `SeatNoLetter` stands. `--seat-map` is not offered. This matches §5c
  L5457 and E50.
- **R2-16 `every_seed_lines`.** It runs before the sort (`:2660-2662`), so
  the order is by seed, then seat. Seeds that already have a line are
  skipped. The first loop matches on letter and key. The hot-parent loop
  is skipped when a `Filler::Child` filled the seat (the parent already
  has its line). Duplicate positions copy the first position's lines.
  `seed_seat` dedups. It is reporting only: `extras` is computed before
  and is unchanged. The `?` on `xpub` only propagates derivation errors.
- **R2-17 `check_stubs_on` / `seat_fp` type.** `card_fps` drops
  `00000000` and is empty without a Fingerprints TLV (owner choice 5).
  `foreign ⊆ bad` (same `!stubs.contains(&expected)` test). A plate
  carrying any of the card's declared fingerprints keeps "re-mint". The
  `seat_fp` annotation is a type ascription only. This matches §2
  L3314-3318 and §4 L4532-4550, and the text is the only change.
- **`keys.rs` `header()` fallback.** It reads unverified characters only
  to group; no character is printed. `s.get(3..)` is safe because
  `is_mk1` guarantees an ASCII prefix, and a non-alphabet character gives
  `None`. A clean plate decodes, so `plate_open` is false after it and no
  garbage line can join it. Garbage can only start or extend its own
  group. A clean plate's later chunk after a garbage "chunk 0" lands in
  the garbage group, and both are refused. No misgrouping turns a refusal
  into an acceptance, because every plate is decoded whole (`plates.rs`,
  R2-5).
- **R2-9 `comma_joined_words`.** A one-word input is never a valid seed
  (BIP-39's minimum is 12) and ms1 inputs are excluded (`is_ms1`, after
  `join_ms1_groups`), so no valid input trips it. The loop bounds are
  correct. `SeedWordsCommaJoined{first,last}` carries positions only: no
  word, no secret (E47).
- **Secret echo.** Every new text carries only positions, seat numbers,
  letters, fingerprints (public, E47), stub hex and the template id hex.
  `against_mixed` says "their xpubs differ" without quoting them (an xpub
  is public anyway). `--set-id`/`--digest` mismatches quote only a
  16-digit value. The parser error says "(not echoed)" and names only the
  digit count; probed by hand, exit 2, value absent.
- **R2-14 `against_mixed`.** The template id is compared first. Per seat:
  xpubs when both carry one. Otherwise the declared fingerprints (with
  `00000000` filtered out), and a mismatch names both. A keyed seat that
  cannot be compared is refused, with all four reasons reachable. Both
  descriptors have the same `n` once the template ids match. This is
  consistent with §7 L9938-9940 ("matches").
- **R2-15.** `parse_id` is a value parser, so the failure is clap's usage
  error, exit 2 (§7's closed list). `m14_regtest.rs:2010-2033` passes
  the full 16-digit digest from `create`'s "card digest:" line
  (`create.rs:2188`, `to_hex` of 8 bytes), so the `#[ignore]`d Core rows
  are unaffected. No m14 row asserts any changed text, the `→` lines or
  the checklist (grepped).
- **R2-7 placement.** The step comes after §6's heir and co-signer line.
  §6 L8223-8236's lines stay, as E52 R2-7 records as an erratum. The
  minted card passes the records-only run (row
  `jf2_7_create_checklist_passphrase_records_only`).
- **R2-8 help.** `mut_arg` is on `CreateArgs` and `UpgradeArgs` only, and
  the read verbs keep "optionally".
- **Vectors.** The 4 regenerated files differ in their `refusal` strings
  only (R2-6/R2-7 tails). Their manifest entries already carry `Q35` and
  nothing new is provisional.
- **`m9_guard` `every_error`.** It covers `SeedWordsCommaJoined`, both
  `StubMismatchVerify` forms, both `SeatNoFingerprintSeed` forms (`seed`
  0 and n) and `SeedFillsNoSeat` with `seat: Some`. The new
  `SeedPlateDisagree` and `SeedNotHotParent` fields (`no_passphrase`)
  existed in the list's variants already, with the fields updated.
- **Prior review M-1/N-1/N-2/N-3.** The manual sentence order is fixed
  (toolkit `88bfe21`). The N-1 erratum is in E52. N-2 is the
  `header()` fallback with row `jf2_5_keys_file_unreadable_plates_grouped`.
  N-3's comment is fixed (`cost.rs:324`).
- **Windows.** The new rows normalise `\r\n`, and the keys file already
  replaces CRLF. No `cfg(unix)` is touched.

## Verdict

**NOT GREEN: 0 Critical / 1 Important / 1 Minor / 6 Nit.** The batch does
what the fix list asks, the gates are clean (1,915 passed, 0 failed, 30
ignored; 12 of 12 rows; CI green), and nothing echoes secret material. I-1
is a regression this diff introduced into R2-6's own text: on a card with
two seats of one letter, the refusal names the *right* seed of the other
seat as "a wrong seed or a wrong passphrase" and says to leave it out.
Fold I-1 (select a seed that matches no declared fingerprint, plus a row),
then re-review.
