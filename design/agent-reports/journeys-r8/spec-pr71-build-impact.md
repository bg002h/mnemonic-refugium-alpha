# Spec PR 71: build impact

- Entry: §4 "Spec PR 70 prescription check"
- Merge commit: `cac9fa0b`
- Spec text read at: `745a08fd`
- Header: **Build impact** (the fix-list thread's build, branch `claude/project-thread-o0042a`, the build head the check names, `e85efe53`; line numbers at that commit; each a change on top of PR 70's, `mr-jf8-final-a-spec-items`, none built):

## Items

- (1) `mr-cli/src/create/uprun.rs` `seat_keys` (L158), its keyed-seat xpub check (L343 to L362, the "is another key" arm L357): where the binding's fingerprint is `md1.fingerprint(i)`, not `00000000`, the text goes on as item (2), <path> from `md1.paths`, the hot branch where the run holds `--hot-key` records, its child and G from `mr-codec/src/hotrecord.rs`

- (2) `hotrecord.rs` `check_not_other_keys` (L440 to L493), whose two re-encode branches PR 70 owes, adds the binding sentence; tests: an md1 keying cold @1 at its own path `m/48'/1'/1'/2'`, which the records do not carry, with the hot child's key and declaring G there, a record run in the `pr45_build.rs` `up_record` shape (L1368; the four accounts and the hot path), refused with the branch, its route run with md 0.20.3 (`jf8_e_pr69.rs` `run_md_encode`, L371) with FP_1 `bb5fc9ca`, the rerun with seed B's record bound `@1=` refused in item (2)'s text, the guardrail named; the same with the hot seat unkeyed; G copied onto, or swapped with, cold @1 whose key is seed B's, followed with seed B's record bound, issued (the r268 I-2 and r270 I-1 cases)

- (3) `mr-codec/src/seating.rs` `create_letters`' `LetterFingerprintDisagree` (L5450 to L5468; `error.rs` L1565 to L1575), whose `upgrade` form PR 70 owes, adds the binding sentence; tests: a fully keyed md1 keying @1 with seed A's key at @1's path and declaring `472e815c` at both seats, `--seat-map A,B`, no seeds, refused with the form, followed with FP_0 `472e815c`, FP_1 `bb5fc9ca` and both records bound, refused at @1 in item (2)'s text, then the old md1 with `--seat-map A,A` and no `@1=` issued; FP_0 copied into FP_1 over seed B's key at @1, followed with both records bound, issued

- (4) `seating.rs` `SeedKeyOtherPath` (L5270 to L5294; `error.rs` L1466 to L1480, `seed_key_other_path_cause` L3501), its first branch adds the binding sentence; test: PR 70's swap test, followed with FP_1 and seed B's record bound `@1=`, issued

- (5) `mr-codec/src/plates.rs` `check_satisfies_in` (L1112) or its caller, the swap text PR 70 owes, adds seat @<j>'s binding; test: PR 70's r267 I-1 test followed with FP_0 and seed A's record bound `@0=`, issued; `mr-codec/src/upgrade.rs` `md_route` (L378) is unchanged, the sentence following the route

- (6) for item (7), `mr-codec/src/upgrade.rs` `admit` (L282, its mixed-TLV refusal L353) and `error.rs` `Md1FingerprintsMixed` (L3373 to L3381): the text gains the sentence after the route, `seats` and `md1.keyed` naming <keyed>, the hot seat left out where `--hot` names it (admission may need the hot seat passed in); tests: a mixed md1 keying @0 and @1 that declares no fingerprint for @1, refused with the sentence naming seat @1, followed with FP_1 and the record it came from bound `@1=`, issued; the same md1 whose key for @1 is seed A's, followed with seed B's record, refused in item (2)'s text; a mixed md1 whose left-out seats it does not key, no sentence; C-2's mix-up on a mixed md1 (@1 keyed with seed A's key, `472e815c` declared at @0 and @1, nothing at @2, `--seat-map A,B,C`, no seeds), refused naming seat @2's key and the override clause, followed with the printed FP_1 `472e815c` kept and `@2=` bound, then refused by the letter check's md1 form (item (3)); FP_1 overridden with `bb5fc9ca` and no `@1=`, the user's deviation from the text, issued as before; with `@1=` seed B's record, refused in item (2)'s text, whose one-seed reading leads to one letter (review r272 I-1)

- (7) none, as built, for item (6) (`mr-cli/tests/jf7_items.rs` `jf7_r7_21_bag_step_offers_from_md1_only_for_keyed_seats`, L784).

## Manual, FOLLOWUPS, reviews

The toolkit manual `45-mr.md` in lockstep, when built: the binding sentence of check (f)'s, the letter refusal's, the "has seat @<i>'s fingerprint" and the swap texts, and the xpub check's new text and the mixed-md1 refusal's sentence (bg002h/mnemonic-toolkit, not checked out here, so not read for this fold). FOLLOWUPS: `mr-pr70-prescription-spec-items` is new, listing the build changes above and deferring the check's M-1, M-2, M-3 and N-1. Reviews, Critical and Important only: `design/agent-reports/REVIEW-mr1-r272.md`: 0 / 1, folded; `design/agent-reports/REVIEW-mr1-r273.md`: 0 / 0. No wire change.

Each numbered item is tracked by the fix-list thread as an `owed-to-build` FOLLOWUPS line until its GREEN commit.
