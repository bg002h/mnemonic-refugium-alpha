C=0 I=1 M=1 N=0

## Findings

**I1 (Important): the new no-seed header clause tells the reader to give a "device record" with `--keys`, but the line it sits on is run by `member --for-spend` and `export`. Both refuse a record.**
- Text: "leave such a seed out and give its seat's mk1 plate or device record with `--keys`".
  - Defined at `crates/mr-codec/src/export.rs:429` (`NO_SEED_NO_PLATE_ON_LINE`) and `:434` (`NO_SEED_ON_LINE`).
  - Pinned at `crates/mr-cli/tests/jf5_items.rs:1413,1423` and `crates/mr-cli/tests/pr43_journeys_r5.rs:994,1075`, in the three `m12_golden` export snapshots, and in manual `45-mr.md`.
- Why it is false:
  - `crates/mr-codec/src/plates.rs:70-82`: `records_are_keys` is true only for Create, Upgrade, Decode and Verify.
  - `plates.rs:1866-1868`: "A record in `export` or `member --for-spend` is refused (`Error::RecordNotAKey`)".
  - `crates/mr-cli/src/member.rs:773` and `:814-815`: "`--for-spend` takes plates, never records".
  - Plain `member` accepts a record only to confirm a seat, not to fill one.
- `--keys` itself does exist on `member` (`member.rs:44`). Plates do work there.
- The spec's own wording at `design/SPEC_refugium_mr1.md:9214` is plate-only ("give its seat's mk1 plate with `--keys`"). The pre-existing sibling texts `seating.rs:2846-2867` and `jf4_items.rs:2336` are also plate-only.
- The `common.rs:1474` note ("mk1 plate or device record") is true there, because it also covers `create` and `upgrade`. The fold copied it into the one place where it is not.
- The consequence is mild: a reader who follows it gets a refusal that names the `mk encode` command. But M2 was filed to make this clause true, and it is not.
- Fix: say "mk1 plate" only. That removes the need for the narrowed "plate" assertion in `r5_1_export_no_seed_header_without_plates`. Update the 2 constants, 4 test pins, 3 snapshots, the manual header paragraph and the E55 text.

**M1 (Minor): E55 "Review r2 fold" says M2's clause is "the wording of `common.rs`'s `--passphrase` note".**
- (`design/SPEC_ERRATA_mr_v0_1.md`, new section.)
- That is accurate only up to the "device record" clause, which is the part I1 faults. It also does not say that the "device record" half is wrong for `export` and `--for-spend`. It should be corrected together with I1.

## Checked and fine
- M1 text (`PRE_RELEASE_REMINT`, `error.rs:3323`): "keeps that one wallet's own paths and keys, so coins at its (0, 0) addresses stay; move any coins at the card's other members with the old build first".
  - It is consistent with the spec's M15 sentence (L3655-3657, "coins at the old addresses swept with the old build first").
  - L3654 is correctly re-described as a vector.
  - It contains no secret and no unrunnable command.
- The prefix "purpose number <v>: this version's cards carry 270028" is unchanged.
- The three `m6_pay_vec_purpose_*_refused` vectors and the manual Network row both carry the new text. The `jf5_q3r1_m3a` row asserts the new text and `lacks("so its funds stay")`.
- The old strings "so its funds stay" and "cannot be added" remain only in:
  - historical design docs (FOLLOWUPS, TRACE row 4174, ERRATA, old agent reports);
  - the `lacks()` assertion.
  - TRACE row 4174 describes the old behaviour in prose; a minor staleness that I did not count.
- The `#[ignore]`d rows in `m14_regtest.rs` and `m15_offline.rs` carry none of the changed texts. The `m14_regtest.rs:1874` hit is an unrelated comment.
- N3: the new `assert_eq!(whole.status.code(), Some(0), ...)` is sound.
- The narrowed "plate" assertion in `r5_1_export_no_seed_header_without_plates` still tests what it should. It strips only the exact phrase "mk1 plate or device record", then asserts no other "plate" remains, so any new clause naming a plate would still fail it. If I1 is fixed, the strip phrase must become "mk1 plate".
- "`member` and `export` take no passphrase" is true: `member.rs` has no passphrase flag, and `common.rs:1474` says the same.
- The `README`/spec text about `export` and `member --for-spend` agrees.
- The E55 "Review r2 fold" otherwise matches the diff: the RED test list, the 3 vectors regenerated, the manual mirror, and the N1 and N2 non-actions.

## What I ran
- `git diff 387c6a4 3480ef7` and the toolkit manual diff `b62cf56..ba42d88`, read in full.
- Greps across `crates/`, the spec, the manual and the design docs for the old and new texts.
- `CARGO_TARGET_DIR=/home/claude/review-target-r3 ... cargo test --locked -p mr-cli --test jf5_items --test pr43_journeys_r5 --test m12_golden`: 57, 30 and 5 passed, 0 failed.
- `cargo test --locked --doc --workspace`: the single workspace doctest passed, 0 failed.
- I deleted the review target dir and the log afterwards. The tree was not edited.
