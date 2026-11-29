C=0 I=0 M=3 N=5

# Whole-diff review: JF7 Importants (R7-1, R7-3, R7-4, R7-5), round 1

- Diff: `dfd61e7a..67337d00` (RED `b2947878`, GREEN `d9b5a01f`, docs `41b1b9fa`, build report `67337d00`).
- Companion: toolkit `b37ff952`, `docs/manual/src/40-cli-reference/45-mr.md`.
- Worktree: `/scratch/code/shibboleth/mnemonic-refugium-review-jf7i`, detached at `67337d00`.
- Reviewer: adversarial, read-only on code. The probes were run from a throwaway test file, which is now deleted.

**Verdict.** The probes found no wrong key that is still accepted silently, "confirmed", or handed out on a fingerprinted keyless card.
- What was probed:
  - the laundered plate (PP.B3);
  - another family's plate stamped with the card's fingerprint (W6/W6p);
  - the W10 record;
  - the forged-heir-record chain.
- Where:
  - verify, member, member `--as policy`, member `--as md1`, address, export and `member --for-spend`;
  - these card kinds: FP, shared-path FP (UFP-like), seat-mapped (SM) and partly keyed (UPK).
- Every finding below is Minor or Nit.

## Critical

None.

## Important

None.

## Minor

**M1. R7-4 is only partly fixed on a keyed card with a shared origin path, and the manual's new sentence claims more than the binary does.**
- Where:
  - `crates/mr-codec/src/seating.rs:2356`: `if !(unique || same || by_fp) { continue; }` in the new confirmers loop of step (a0);
  - manual `45-mr.md:65`, the record row: "at a seat the card's Pubkeys TLV keys it is checked against the card's xpub there as a bound one is: a record there that derives another key is refused".
- When a keyed seat's path is shared, a record is checked only if its xpub is the card's key or its fingerprint is the seat's. Every `upgrade` of a keyed md1 has a shared path (all seats at `m/48'/1'/0'/2'`).
- Scenario, probed on `Fx::new(MULTI).fully_keyed()` with `shared_path = true`:
  - Input: an unbound record `[<foreign fp>/48'/1'/0'/2']<foreign xpub>`.
  - `member` and `address` exit 0 and never mention the record.
  - `verify` notes "record at m/48'/1'/0'/2': no seat of this card".
  - The record sits at a keyed seat's path and derives another key, so by the manual's sentence it should be refused.
- What works: W10 (card fingerprint, wrong xpub) and W11 (right xpub, wrong fingerprint) are refused at both shared and unique paths. A record with a foreign fingerprint at a unique path is refused.
- No wrong key reaches the output (the card's xpub is used), so this is the R7-4 class (a silent ignore) left in one corner. It is not a funds defect.
- Fix, either:
  - give such a record `verify`'s "no seat of this card" warning (or a refusal) in `member`/`address`; or
  - narrow the manual sentence to records that carry the seat's fingerprint or are at a path no other seat shares.

**M2. Usability and migration of the widened untied refusal are not stated: kits minted before E57, and passphrase seats.**
- Where:
  - `crates/mr-cli/src/seat.rs:634` (`untied_refusal`);
  - `crates/mr-codec/src/plates.rs:1983` (`compare_text`);
  - E57 "Owner choices" and "Spec-thread items" (`design/SPEC_ERRATA_mr_v0_1.md`, E57).
- The refusal is intended: the right plates on a fingerprinted card, with no `--seat-check`, are now refused in `member` and `address`.
  - E57 (a) says so, and the manual says so (L401ff, L2263ff).
  - The refusal names the set id and seat, and says to give the kit-note value.
  - Probe: alice's seed plus the right plates 2 and 3 gives exit 1 with one line per seat.
- Gap 1, older kits:
  - Every fingerprinted card minted before this build has kit notes with no values. So every `member`/`address` from plates alone on such a card is now refused.
  - The user is left with the "if they give none, compare … and give the holder's" path.
  - E57 says nothing about cards and kits already in the field. The spec-thread items do not raise it either.
- Gap 2, passphrase holders:
  - Both texts send the user to "the one on the holder's seed line of `mr verify` run with their own seed".
  - For a passphrase seat that line does not exist. Probe on a PP card, `verify --seeds <seed without passphrase>`: exit 1, "`verify`, `member` and `address` take no passphrase yet …".
  - That holder's only routes are another kit's notes, or the device-record line. The closing line of `verify` names the device-record route; `compare_text` and `untied_refusal` do not.
- Not a safety hole: the passphrase-less seed is refused, never tied. But a user with an older kit and a passphrase seat is told to do something they cannot do.
- Fix:
  - add an E57 line on the existing-kit consequence (and a spec-thread item if the owner wants a re-mint or other path);
  - add the device-record route ("or the seat check `mr verify --keys` prints for the holder's device record") to `compare_text` and `untied_refusal`.

**M3. Two re-pinned rows' refusal halves no longer pin their reason, and the new untied refusal would hide a regression in the binding check.**
- Where: `crates/mr-cli/tests/m11_address.rs:448-450` and `crates/mr-cli/tests/m11_member.rs:772-778`.
- The rows: `m11_address_flag_keys` and `m11_member_flag_keys`.
- The re-pin added `--seat-check` values to the passing halves only. The swapped-binding halves (`@0=<p1> @1=<p0>`) still assert only `code(…, 1)`, with no `--seat-check` given.
- After E57 those inputs also meet the untied refusal, which runs after `check_bindings` (`seat.rs:619`). If the binding check regressed, both rows would still exit 1 and pass.
- Probe: today they fail for the right reason ("`@0=`: plate 1 is at m/270028'/1'/1', not at seat @0's path …"). So nothing passes falsely yet; the rows have lost their power to detect.
- Fix: add the seat-check values to the bad halves too, as `m11_cli_keys_binding_numbering` does, or assert the binding text.

## Nit

**N1. A stale doc comment.**
- `crates/mr-codec/src/guard.rs:2817` (`KitChecklist::untied_possible`, or the struct that holds it) still reads "some seat of the card has neither an xpub nor a fingerprint other than `00000000`".
- Since E57 it is "some seat the card does not key".

**N2. Spec-thread item 2 cites the wrong spec line.**
- E57 spec-thread item 2 cites "§4 (L8251)" for the remedy texts.
- At `0dd86e2e`, L8251 is the bindings paragraph ("accept `@i=` bindings only to confirm it …").
- The old plate-fingerprint remedy ("re-mint it with `mk encode --origin-fingerprint …` if it is this seat's") has no verbatim text in the spec at all. `grep "if it is this seat"` finds nothing.
- The item should cite where the spec thread is to add the text: §4's heir-side seating rule, around L8343-8356, and the §7 minting check.

**N3. A comment in a JF7 row says more than the row asserts.**
- `crates/mr-cli/tests/jf7_importants.rs:432`: the comment says "her notes give @1's and @2's values, not @0's".
- The row asserts `@0`'s line is present in the whole output (from bob's or carol's kit), and never checks that alice's block lacks it.
- Owner choice 1 ("a kit never holds its own seat's value") has no JF7 row on a fingerprinted card.
  - The JF6 row `jf6_s50_1_kit_notes_value_at_zero_fingerprint_seat` pins it for alice on a Z card.
  - My probe confirms it holds: open-heir and hot cards, every kit lacks only its own seats.
- Fix: scope the assertion with `kit_block`, or fix the comment.

**N4. One re-pin derives its value from the binary's own output.**
- `crates/mr-cli/tests/pr34_journeys_r4.rs:647-653`: the re-pin takes `sc1` from `mr verify`'s own "plate 2 → seat @1, sc:…" line, so the value is read from the binary under test.
- It is harmless here, since the row's subject is the declared-zero plate. A value computed from the fixture xpub, as the other re-pins do, would be independent.

**N5. R7-4 now reaches a misleading suffix in `member`/`address`.**
- A W11 record in `member`/`address` is refused with "… conflicting fingerprint; `mr export --try-seatings` tries every seating" (`crates/mr-codec/src/error.rs:1067` suffix).
- `export` refuses records, so the suggestion cannot help a record. The text was already in `verify`; R7-4 now reaches it from `member`/`address` too.

## Verified

- **Gate (worktree at `67337d00`):**
  - `cargo nextest run --locked --workspace`: 3036 tests run, 3036 passed, 31 skipped, exit 0 (141.5 s).
  - `cargo clippy --locked --workspace --all-targets -- -D warnings`: exit 0.
  - Both match the implementer's claim.
- **RED (`b2947878`, built from `git archive` in a separate dir and target):** the 19 `jf7_i_` rows ran.
  - 15 failed, 4 passed (the 4 declared guards).
  - Each failure's panic matches its stated reason:
    - laundered verify: unexpected "seat @1: confirmed by";
    - laundered member/address: exit 0, wanted 1;
    - W6: the "filled by plate 2, sc:…" line missing;
    - W10: "confirmed by";
    - right plates: "tied by `--seat-check`" missing;
    - create, upgrade and forged-heir: the kit value line missing;
    - remedy: the causes missing;
    - fingerprintless remedy: the comparison missing;
    - recovery: the "filled by" line missing;
    - R7-3 (both): the disputed line missing;
    - R7-4: exit 0;
    - R7-5: a bare "verify: passed".
- **Funds probes (GREEN):**
  - W6 (stamped plate), with seeds for @0 and @2 and with plates only, on FP, shared-path FP, SM and UPK cards:
    - `verify` gives "filled by plate 2, sc:…" and "verify: passed, but seat(s) … only filled", exit 0;
    - `member`, `--as policy`, `--as md1` and `address` refuse with the untied text, exit 1;
    - `--for-spend` and `export` go on and print "filled by …, sc:… (nothing on this card ties …)";
    - none prints "confirmed" for @1.
    - A seed-agreeing seat stays "confirmed by plate k". A keyed seat stays "confirmed by the Pubkeys TLV".
  - A fully keyed card with its right plates and no `--seat-check`: `address` passes (keyed seats never untied).
  - UPK with the right plates: only the unkeyed seat is refused.
  - A passphrase seed given without its passphrase is refused in `verify` and only tried as a candidate (with a warning) in `export`. No tie arises.
- **Forged-heir chain:**
  - Every non-dave kit now carries @3's (forged) value. dave's seed line shows his true value, and given the forged value dave's `verify` and `export` refuse (row-pinned).
  - dave's kit carries neither @3's plate nor its value, so his unaided checklist run passes. Alice's `address` given her kit's (forged) value passes the forged wallet.
  - So the catch depends on the checklist comparison being performed, as owner choice 1 and spec-thread item 4 state. This is honest and matches the accepted design.
- **Kit notes, from create output (open heir, sealed heir, hot card):**
  - Every kit gets a value for every unkeyed seat it holds no seed for.
  - No kit gets its own seat's value. A hot seat counts as held for the parent's and the child's holders.
  - A sealed heir's bag sheet gives the other seats.
  - A fully keyed `upgrade` prints no values and no step.
- **Re-pins:**
  - 36 input rows (counted from the E57 list), 12 text rows and 13 snapshots.
  - Snapshot diffs:
    - 11 files gain exactly the checklist's seat-check step;
    - 2 change "confirmed by plate k" to "filled by plate k, sc:… (…)".
  - Refusal rows I checked keep their reason:
    - `pr52_upgrade_open_lock_deadline_refused_without_open_slot` (`OPEN_LOCK_NOTE`, `--open-slot`);
    - `jf_*_wrong_seed_refused` (`NO_SEED_CHECKED` before the values are added);
    - `jf4_3` (set aside);
    - `m11_*_stub_*` and `accept_stub_mismatch` (the stub refusal precedes, and its text is asserted).
  - The only weakening found is M3.
- **TRACE:**
  - Each of the 19 `jf7_i_` names exists exactly once as a `fn` in `crates/` and once as a TRACE row. Five are also named in prose.
  - The "Counts per phase" table, re-summed by script: every row's columns sum to its Rows, the rows sum to 2360, and the columns sum to the Total (99, 761, 125, 521, 226, 213, 415).
  - The JF6 rename appears in the code and in TRACE.
- **E57:**
  - Its spec citations L11321-11340, L11387-11391, L16442, L14500, L17157 and L4966 match `0dd86e2e`; L8251 does not (N2).
  - Owner choices 1-6 match the code: choice 3 in the `confirmation_report` arm order, choice 5 in verify.rs:680-690, choice 6 in the arm kept.
- **Manual (`b37ff952`):**
  - Texts compared against the binary: the fingerprintless remedy, in both its `verify` and `member`/`address` forms; the mismatch remedy; R7-3's line; R7-5's closing line; the kit-note and checklist rules.
  - The texts match, except M1's sentence.
  - On every changed line, parsed per block: no double-backtick span ends in a backtick, and no bare `<x>` is in prose.
- **R7-5:** zero fingerprints are filtered before counting (`verify.rs` `fp`), so an all-`00000000` pair does not count as identifying.
- **Cleanup:** the probe file, the RED source and target dir, and the probe logs are removed. `git status` is clean apart from this report.
