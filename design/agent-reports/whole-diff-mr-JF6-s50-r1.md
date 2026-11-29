C=0 I=1 M=3 N=2

# Whole-diff review: spec PR 50 build (journeys round 6 spec items), r1

Scope: `git diff 5a5e8f9 61d2cae` minus the PR 48/49 merge content: RED `2c2bf47`, GREEN `f08b183`, re-pins/vectors/docs `61d2cae`, the conflict resolution in `52727d6` (seating.rs `CreateLetters`), and toolkit `c7a40af..e078e05` `45-mr.md`. I reviewed read-only in a worktree at 61d2cae and edited nothing in the repo.

## Important

### I-1. An `@i=` binding on an untied seat is reported "confirmed by plate k" in `export` and `member --for-spend`
This is R6-1's own failure: a foreign plate reported "confirmed".

- **Where:** `crates/mr-codec/src/seating.rs` `Seater::untied` (~L3696). It runs inside seating (L3582), before any binding.
  - `Seating::apply_bindings` (~L720–846) replaces `self.seats[i]` with `Filler::Key(pos)` and `confirmations: [Plate(pos)]`, but never touches `untied` or `tied`.
  - `crates/mr-cli/src/seat.rs` `run` calls `apply_bindings` for `ForSpend` (~L497). `crates/mr-cli/src/export.rs` `seat()` (~L2246) calls it for `export`.
  - So any seat that a binding fills is not marked untied. The undecided seats are a sure case: they are `None` at seating time, so `untied()` skips them.
- **Cards affected:** a `--no-fingerprints` card whose unkeyed seats share an origin path, which is what an `upgrade`-issued card's md1 paths give (`m/48'/1'/0'/2'`).
  - On such a card the plates are an undecided group.
  - `member --for-spend` refuses until each seat gets an `@i=` binding.
  - `export` emits nothing for them without bindings or `--try-seatings`.
  - So bindings are the normal way to use these routes, and every bound plate, foreign or not, is reported "confirmed".
- **Repro** (a probe test built on `m11_common`/`m12_common`): `Fx::new(MULTI).no_fingerprints()` with `shared_path = true`. Plates P0 and P2 are the owners' plates and F1 is from `other(1, …)`, all without an origin fingerprint.
  - `member … --for-spend --keys "@0=P0" "@1=F1" "@2=P2"` exits 0 and prints the descriptor JSON plus `seat @0: confirmed by plate 1`, `seat @1: confirmed by plate 2`, `seat @2: confirmed by plate 3`. There is no "filled by …, sc:" line.
  - `export --height … --time … --keys "@0=P0" "@1=F1" "@2=P2"` exits 0 with `bound: @0=plate 1, @1=plate 2, @2=plate 3`, `seat @1: confirmed by plate 2` and the watch-only descriptors.
  - A matching `--seat-check @1=sc:…` on that run prints no "tied by `--seat-check`" line: `untied.remove` finds nothing and the seat stays "confirmed". A differing value is still refused.
- **Spec:** §5c (~L10086–10098) says every verb that prints the per-seat report gives an untied seat as "filled by plate <k>, sc:… (nothing on this card ties …)", never "confirmed by plate <k>". It also says `export` and `member --for-spend` print that line.
- **Fix and test:**
  - After `apply_bindings`, recompute untied/tied on the resulting seats. Move `Seater::untied`'s per-seat test into a `Seating` method that takes the `SeatingCard` (keyed xpub, declared fingerprint ≠ 00000000, seed seats, witness), and call it from `seat::run` (ForSpend) and `export::seat`.
  - A seat whose bound key replaced a seed's fill should also drop out of `seed_seats` for this test.
  - Add rows for: shared-path `--no-fingerprints` bindings in `member --for-spend` and `export` (filled line with its sc, no "confirmed"), and a matching `--seat-check` at a bound seat giving the "tied" line.
  - None of the 74 TRACE rows uses `@i=` bindings on an untied seat.

## Minor

### M-1. `verify` with no keys or seeds says "nothing fills it" for a seat the card keys, while `export` refuses the same value
- **Where:** `crates/mr-cli/src/verify.rs` ~L616–622, the `else` branch.
- **Repro:** `Fx::new(MULTI).fully_keyed()`, then `mr verify CARD --network testnet --seat-check @0=sc:<another key's check>`.
  - It prints `seat @0 (keyed by the card): sc:8215-…`, then `verify: passed`, then `warning: seat @0: nothing fills it, so --seat-check value 1 checks nothing`. Exit 0.
  - The same value on `export` (no keys) is refused: `seat @0: the card's xpub has sc:8215-…, not --seat-check value 1: … (the card keys this seat: the value is wrong); or leave the value out …`. `member` refuses it too.
- **Spec:** "a different one, at any filled seat, is refused in each verb that takes it". `verify`'s own output says the card's xpub fills the seat. Owner choice 26 covers the "nothing fills it" warning, but the warning is false for a seat the card keys. A holder checking their value against a partly keyed card is told nothing about a wrong value at a keyed seat.
- **Fix:** in that branch, check values at keyed seats against the card's xpub, as the `export` path does through `PubkeysTlv`, and warn only for unkeyed seats. Or narrow choice 26 in E56.

### M-2. `export --try-seatings` on an undecided untied group shows no seat check, and a `--seat-check` there "checks nothing"
- **Where:** `crates/mr-cli/src/export.rs` `seatings()` / `confirmation_report` (seating.rs ~L1270, the "undecided" arm).
- **Repro:** the I-1 shared-path card with `--keys P0 P1 P2 --try-seatings --seat-check @1=sc:<owner1>`.
  - It prints `seat @0..@2: undecided` and six seatings with descriptors.
  - It warns `seat @1: nothing fills it, so --seat-check value 1 checks nothing`.
- **Why it matters:** nothing falsely says "confirmed", which is why this is Minor. But spec §5c/§7 has `export` print each untied plate with its seat check so it can be compared, and here no plate's sc appears anywhere. A holder's value can neither pick the right seating nor be compared with it.
- **Suggest:** print one sc line per undecided plate (e.g. "plate <k>: sc:…, undecided"). Either let a `--seat-check` value narrow the enumerated seatings, or say in the warning that the seat is undecided rather than "nothing fills it".

### M-3. One RED row failed at RED because of its fixture, not its rule; E56 and TRACE say every row failed for its own reason
- **What happened:** I ran the RED file (`2c2bf47`) against the GREEN build.
  - `jf6_s50_4_heir_spends_today_names_the_seat_map` fails with `mr: a height after() needs its delta, and the header carries none: give --delta-blocks N`. Its `create` never reached the heir-spends-today check.
  - GREEN `f08b183` quietly added `--delta-blocks 52560` to it.
- **Partly affected:** the 2nd and 3rd runs of `jf6_s50_2_remint_note_gives_the_horizon` (MULTI has no epoch axis, so `--horizon` is refused). That row's first assertion was a real RED. GREEN changed its fixture to OH / an `after()` template.
- **Severity:** the GREEN rows test the right rules now. But the errata/TRACE claim ("Each row failed for its own reason") is not true for s50_4, and fixture changes made at GREEN are not recorded.
- **Fix:** note in E56/TRACE that s50_4's RED was a fixture failure fixed at GREEN, and that s50_2's fixture changed at GREEN.

## Nit

- **N-1.** `seatcheck::parse` takes leading zeros in the seat (`@01=` reads as seat 1). That is harmless, but the stated form is `@<i>`. Either refuse it as FORM or document it (`crates/mr-codec/src/seatcheck.rs`, the `seat.parse()` call).
- **N-2.** The `member`/`address` untied refusal always says "this plate's seat check" (`crates/mr-cli/src/seat.rs` `untied_refusal`). That is correct today, since records never supply a seat there. A one-line comment saying a `Filler::Key` in these verbs is always a plate would stop someone later reusing it for records.

## Checked and fine

- **R6-1 untied rule** (`Seater::untied`, `untied_possible_seats`): keyless card, keyed card without the Fingerprints TLV, a `00000000` seat, a seat missing from the TLV, the policy-id stub at an unkeyed seat. Seed-filled seats, `Filler::Child` seats, keyed seats and seats with a non-zero fingerprint are never demoted, so no tied seat is wrongly refused.
- **Routes:** `member`/`address` refuse an untied seat on every `--as` form (seating runs before any output form). `--accept-unconfirmed-seeds` does not lift the refusal. `verify` ends "passed, but …", exit 0, with the right singular/plural texts and both heir fallbacks. `export` and `--for-spend` without bindings print the filled line, and `export` dedupes cards by digest before resolving values. `--against` does not tie seats, so it is not a hole. Witness confirmation is never set by the CLI verbs.
- **`--seat-check` semantics** (`seatcheck::resolve`, `Seating::apply_seat_checks`):
  - A value applies only to its seat on its card, by set id, full or 8-hex prefix, any case. A value for another card's set id is warned and ignored.
  - A differing value is refused by its ordinal. The message gives the actual key's sc, never the typed value, with each `<what>/<tail>` form and "; or leave the value out" only for `export`/`--for-spend`.
  - NEEDS_ID applies only on runs of several cards. A repeat (same id, an id and its prefix, none twice, none beside the id) is a usage error in the parser's form with the argv position, "(not echoed)", exit 2. A shared prefix and a seat the card lacks exit 1. A seat nothing fills warns.
  - A matching value at a seed's seat does not confirm the seed (Q31 stands). The sc is computed from the seat key's chain code and public key, the same as `create`'s kit values.
- **Kits and checklist:** kit-note values follow spec §5c's text, carry the full set id, and are skipped for held seats and hot seats held through the parent or child. The bag step and choice 28 hold. The checklist has the seat-check step plus one line per closed heir, and the signer line is printed once and last (library line popped). The sweep print has seeds, records only for unkeyed seats with no fingerprint other than `00000000`, then checks.
- **Other items:**
  - (2) re-mint note: horizon, tip/release, bundle, `--heir-holds-hot-path`, the "except" clause in all 7 vectors.
  - (3) seat-key line refused by name.
  - (4) seat-map clause.
  - (5) `--child` refusals.
  - (8) choice 32 ordering: in `policy.rs` the tap-leaf return comes first, then the >15-key return.
  - (9) trailers only on success.
  - (11) shared-path warning when `!differ`.
  - (12) `ms decode "MS1_PLATE"`.
  - (13b) executor-only plate.
  - (14) no-fingerprints note.
  - (15) skip lines.
- **Merge `52727d6`:** `CreateLetters` keeps both `by_map` and `typed_taken`, and both are used in `create.rs` (L2227, L2698).
- **Re-pins:** the snapshot diffs are only the intended texts (signer line once, `ms decode`, horizon, seeds note, ", sc:" on seed lines). `mr vectors --out` followed by `diff -r` against `crates/mr-codec/tests/vectors` is empty. The 8 changed vectors are 6 floor vectors plus `hotcold_reverse` (except clause, skip lines) and `m6_pay_vec_f217` (item 11).
- **Printed commands:** the new ones (sweep `--seeds SEEDS --keys MK1_PLATES "SEAT_RECORD_n" --seat-check id:@i=sc:…`, checklist `--keys "KEY_1" "KEY_2"`, `mk encode` lines) have no heredocs, `$(...)` or `<placeholders>`, so they run in fish.
- **E47:** new outputs carry only seat checks and xpubs that the spec allows. KEEP_APART and SEEDS_NOTE go to stderr.
- **Manual `45-mr.md`** (`e078e05`): `--seat-check` is in all four flag tables (`member`, `address`, `verify`, `export`). No added line has a double-backtick span ending in "```".
- **Core rows:** `m14_regtest.rs` and `m15_offline.rs` run `member`/`address` only on default (fingerprinted) `create` cards, seated by seeds. Its `verify` asserts use `has("verify: passed")`, which "passed, but" would also match, so none needs `--seat-check`. I could not run them (no bitcoind).
- **jf2_11 timing:** 0.74–0.82 s for both presets in isolation, against its 10 s bound. Its refusal comes before any code this change touched, so any flakiness is load, not this change.

## What I ran

- `cargo test --locked --workspace` at 61d2cae (nextest is not installed), with `CARGO_PROFILE_*_DEBUG=0` and one target dir under /home/claude: 2,833 passed, 0 failed, 31 ignored.
  - The first full run's 2,833 may have used the RED-built `mr` binary: the RED build had replaced `target/debug/mr`. So I touched the sources, rebuilt and confirmed `mr` had `--seat-check`.
  - The second run on that rebuilt binary: 2,834 passed, 0 failed, 31 ignored (the extra test is a probe of mine).
- `cargo fmt --check` and `cargo clippy --locked --all-targets -- -D warnings`: both clean.
- RED-ness: `git archive 2c2bf47` with sources touched, then the `jf6_s50` CLI rows: 64 failed, 1 passed (the declared guard `jf6_s50_1_verify_no_seed_line_for_a_refused_seed`). I read each failure message; all are their own rule's texts except s50_4 (M-3). The lib rows fail to compile at RED, as declared. I also ran the RED file against GREEN: 62 pass, and s50_2 / s50_4 / s50_6 fail because of their fixtures or a narrowed `lacks`.
- Probe tests (since removed) for: shared-path bindings in `member`, `address`, `--for-spend`, `export`, `--try-seatings` and `verify`; a binding replacing a seed's seat; fully keyed `verify` and `export` with a wrong value; `--try-seatings` with `--seat-check`.
- `mr vectors --out` followed by `diff -r`: empty.
- Cleanup done: the worktree, target dir and probe dirs are removed.

Files cited: `crates/mr-codec/src/seating.rs`, `crates/mr-codec/src/seatcheck.rs`, `crates/mr-cli/src/seat.rs`, `crates/mr-cli/src/export.rs`, `crates/mr-cli/src/verify.rs`, `crates/mr-cli/tests/jf6_items.rs`, `design/SPEC_ERRATA_mr_v0_1.md` (E56 "Spec PR 50 build"), `design/TRACE_mr_v0_1.md` (~L4257).
