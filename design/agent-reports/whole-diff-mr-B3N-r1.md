# Whole-diff adversarial review: phase B3N (build 3 leftover Nits), r1

- **Range:** mnemonic-refugium `build3-nits` 6bb567d0..24bd8c5 (RED e6d1f9f, GREEN 765c1ec, docs 24bd8c5); mnemonic-toolkit `build3-nits` d235da70..33cc6c5 (`docs/manual/src/40-cli-reference/45-mr.md`)
- **Date:** 2026-10-06
- **Reviewer:** independent adversarial whole-diff reviewer (mandatory post-implementation review)
- **Verdict:** **GREEN** (0 Critical / 0 Important)
- **Counts:** C=0 I=0 M=2 N=4

## What was checked, and how

- Built and ran in the worktree (CARGO_TARGET_DIR=/home/claude/cargo-target-nits, dev/test profile, no `--release`, nothing under /tmp).
- `cargo test --locked --workspace` on 24bd8c5, run once and captured to a file: **3112 passed, 0 failed, 31 ignored**. This matches the GREEN commit message.
- **RED:** e6d1f9f checked out in a scratch worktree over the 6bb567d code. All 3 rows fail at their own `has(...)` assertion: "missing "<tailed line>"". The run printed only the bare "… no seat of this card". So each row fails for the reason it tests.
- Between RED and GREEN, the record row dropped `export` from its verb loop. The GREEN message discloses this, and it is justified: `export` refuses a record as a key, exits 1, and already names it a pre-release one (R7-12). Confirmed by running `export` with a 499' record: it is refused with the R7-12 text.
- **CLI probes** used throwaway test files, removed afterwards. The worktree is clean at 24bd8c5. The probes covered:
  - seat missing and seat filled;
  - seats filled by seeds and seats filled by plates;
  - a plate and a record;
  - verify, member, address, export and member --for-spend;
  - a mainnet card with a 499'/0'/0' plate;
  - a testnet card with a 499'/0'/0' (other coin type) plate;
  - two 499' plates;
  - a 499' path that matches no seat.
- **Mutation:** I removed `&& *l != tailed` from the J7 N-1 drop (seating.rs:4374) and reran the whole mr-cli suite: 2039 passed, 0 failed. The mutant survives (see M-2).
- **TRACE counts table:** checked by script. Every phase row's D..A columns sum to its Rows (0 bad rows). The column sums equal the Total row: 2435 / 99 / 834 / 125 / 521 / 226 / 215 / 415.
- **Row names:** each of the 3 TRACE row names is exactly one `fn` in the workspace and appears exactly once in TRACE.
- **Manual mirror:** I normalised whitespace and checked that the plate, record and no-seat-path tail texts in 45-mr.md are verbatim substrings of what the code emits (all 3 true). The manual change is prose only, with no flag change; `docs/manual/tests/lint.sh` was not run (it needs markdownlint/cspell).
- **`.replace("\r\n","\n")`:** `b3n_nits.rs` reads no files, so this does not apply.
- **Secrets:** the rows and the manual use only public fixture seeds. No seed words are printed or pinned, and this report quotes none.

## The three "not changed" verdicts

- **r5 J1 N-6 (executor kit "this card is read by `mr`"): verdict correct.**
  - Spec L17015-17017 quotes the text verbatim among the every-kit lines.
  - L17072-17074 places it "in every kit".
  - `kits.rs:82` `READ_BY_MR_NOTE` matches the spec.
  - FIXLIST-r7 "Owner rulings respected" → "E55 and earlier" lists it.
- **r5 J2 N7 (verify's fingerprint-less plate text): verdict correct.**
  - Spec §4 L8933-8944 now pins `verify --keys`'s text.
  - Per journeys r7 R7-1, that text deliberately does not name the card's fingerprint or an `mk encode --origin-fingerprint` line, because that would launder another wallet's key.
  - N7's proposed fix would contradict R7-1.
  - `seat.rs:566-568` emits the spec text. The row `jf7_r71_fingerprintless_plate_texts` exists (`jf7_spec59.rs:837`).
- **r5 J7 N-3 (00000000 candidate clause): verdict correct.** FIXLIST-r7 L535-541 "E55 and earlier" lists "J7 r5 N-3 (the 00000000 candidate clause)". FIXLIST-r6 L400 lists it too, as an E55 owner choice.

## N4: the new `plates::pre_release_tail`

**Consistent with the spec.**
- The §4 prefix "plate at <path>: no seat of this card" (L8908-8909) stays verbatim; the tail is appended. The errata calls it the build's reading (*default*) and files a spec-thread item for L8907-8909.
- No consumer matches set-aside lines by equality or suffix, except the J7 N-1 drop. That drop was updated to match the tailed form too, at seating.rs:4366-4374.

**Paths and seats are correct in every probed case.**

| Probe | Result |
|---|---|
| Testnet card, 499'/1'/i' | Names seat @i at m/270028'/1'/i' |
| Mainnet card, 499'/0'/0' | Names seat @0 at m/270028'/0'/0' |
| Testnet card, 499'/0'/0' (other coin type) | Generic "this release's paths begin 270028'"; no wrong seat named |
| 499'/1'/7' | Generic form |
| Two 499' plates | One correct line each |
| Seat filled vs seat missing | The seat is named either way (computed over `all`, not over the remaining slots) |
| Card with any seat at 499' (an `upgrade` of a pre-release md1) | Tail empty, so no false "pre-release" claim about a key at the card's own era |

**It never advises re-minting a record.**
- The record branch says "export the key again at that path".
- In member and address, with every seat seeded, a record at the right path confirms the seed, so this advice is sound and does not claim the record supplies a key (R6-13 and R7-12 hold).
- In member and address with the record's seat missing, the missing seat's own note says "re-mint this seat's plate … (a record only confirms a seed here)". There the tailed set-aside line is dropped by J7 N-1 (verified by probe), so the two do not contradict.

**The `mk encode` advice cannot mint at a wrong path.** It defers to the line `mr create` prints "for that seat", the same wording as the existing R5-3 note. The named path is the seat's own resolved path.

**The `verify` side effect: Nit, not Important.**
- Probe: seed for seat @0, and a 499' plate or record for missing seat @1.
- `verify` prints the tailed set-aside line and the missing seat's pre-release note in its refusal. Both give the same remedy and the same path; they repeat each other but do not contradict.
- The owner ruled that `verify` keeps its set-aside lines (FIXLIST-r6 "J7 N-1 'no seat of this card' kept in `verify` (choice 4)"; E54 J7 M-1). So the line was already a duplicate there; the tail only lengthens it.
- The errata discloses this (SPEC_ERRATA L12368-12370).

**J7 N-1 drop.** It still works (probes A and B: member and address print no set-aside line beside the pre-release note), but no test pins it (M-2).

## Findings

### Minor

**M-1: `crates/mr-codec/src/plates.rs:1452`. The guard does not match the doc comment (L1437-1444).**
- The doc says the tail is for "a card whose seats … are on this release's paths". The code only excludes cards with a seat at 499'.
- On an `upgrade`-issued card at another explicit purpose (spec L8004-8006: BIP 84's `m/84'/0'/0'` keeps its explicit paths), a stray 499' key gets ": its path is a pre-release build's (purpose 499'), and this release's paths begin 270028'".
- That statement is true of the release, but this card has no 270028' path. It can suggest to an 84' holder that their seats belong at 270028'. No remedy is attached, so no wrong action follows.
- **Fix:** return empty unless every slot starts at `PURPOSE_NUMBER` (`if !slots.iter().all(|s| first(&s.path, crate::layout::PURPOSE_NUMBER))`), or reword the doc comment to say only 499' cards are excluded. Add a row with an `upgrade`d 84' or explicit-path card if the guard changes.

**M-2: `crates/mr-codec/src/seating.rs:4373-4374`. The tailed half of the J7 N-1 drop is untested.**
- With `&& *l != tailed` removed, the full mr-cli suite stays green (2039/0).
- The FOLLOWUPS R5-3 entry relies on J7 N-1 closing "the generic warning beside the new note" for member, address, `--for-spend` and export.
- After this change, that warning is the *tailed* line, and no row would catch its return. Existing rows (`jf5_3_plate_at_499_is_a_pre_release_plate` and the jf7 `lacks("no seat of this card")` rows) do not combine a 499' key with a `lacks` on its set-aside prefix.
- **Fix:** add a B3N row: seed for seat @0, and a 499' plate for missing seat @1, in member, address, `member --for-spend` and export. `has` the pre-release note and `lacks("plate at m/499'/1'/1': no seat of this card")`. Confirm it fails with the mutation above.

### Nit

**N-1: `crates/mr-codec/src/plates.rs:1469-1475`. The remedy says "to keep a plate/record for seat @i" even when that seat is missing in this run.**
- In `verify`, a 499' key for missing seat @1 reads "to keep a plate for seat @1", next to the refusal for seat @1. "To fill seat @i" would read better there.
- The record remedy also ignores the verb: in member and address it advises a record, which there only confirms a seed. That is correct when the seat is seeded (the only case where the line survives the drop), but it is verb-blind, unlike `seating.rs:4144-4163`.
- **Fix (optional):** pass `filled: bool` and phrase "to fill seat @i" when the seat is unfilled.

**N-2: `crates/mr-codec/src/plates.rs:1478-1481`. A 499' key under the other coin type (testnet card, `m/499'/0'/0'`) gets only "this release's paths begin 270028'".**
- It is not told that it is also the other network's seat @0. Before B3N it got nothing, so this is an improvement, not a regression.
- **Fix (optional):** match `rest` against `other_coin_path` too and add the network clause.

**N-3: Duplicate remedy in `verify`** (the disclosed side effect; errata L12368-12370). Accepted under the owner ruling that `verify` keeps its set-aside lines. No change needed. If one is wanted, skip the tail in `verify` when `earlier_notes_keyed` names the key.

**N-4: `design/TRACE_mr_v0_1.md:4739-4741`. The rows cite "L8907"**, but the quoted text sits at L8908-8909. L8907 only begins the sentence ("First, a key whose origin"). The errata and the build log cite L8907-8909. **Fix:** cite L8907-8909 (or L8908) in the Line column.

## Environment note (not a finding)

The RED check used a second worktree that shared this CARGO_TARGET_DIR. One later probe briefly ran a stale uplifted `mr` binary and printed the untailed line; a clean rebuild showed the GREEN behaviour. Any later re-check that builds another worktree should use its own target dir.
