# M15 offline test review, round r1

Target: `crates/mr-cli/tests/m15_offline.rs` at commit 495373f (branch m15-offline).
Question: does the test check what its doc comment and commit message claim, can any assertion pass while the thing it checks is wrong (a false PASS), and will it hold on Linux, macOS and Windows CI?

Method: I read the test, `scripts/signet-rehearsal/run.sh` and `m11_common`. I copied the repo to `/scratch/review-m15-r1/repo` (no `.git`, target `/scratch/cargo-target/mr-m15-review`). In that copy I ran the test with output dumps, added candidate assertions to confirm they pass, and mutated `mr` to show a false PASS. The worktree under review was not modified.

## Critical

None.

## Important

### I1. The goldens' "derived independently" claim is overstated: 11 of the 20 pinned addresses have no independent check, and the 9 that do only show that two `mr` verbs agree with each other

`m15_offline.rs:304-305`, `:216-259`, `:454`

The comment at :304 says: "each receive address is also derived independently (miniscript, from the device-form keys) by `Card::policy`". Three gaps:

1. **p35 (1, 0) receive is never checked.** `note("3of5-2heirs", &p35, 1, 0, ...)` at :454 has no `p35.policy(1, 0, ...)` before it. So 1 of the 10 receive addresses is pinned only from `mr`.
2. **None of the 10 change addresses is derived independently.** `Card::policy` derives only `into_single_descriptors()[0]` (:246). Change address 0 comes from `mr address --change` alone and is pinned from the same code path.
3. **The keys and the template come from `mr`, not from the test.** `policy()` substitutes the `policy key @i:` lines that `mr member --as policy` prints into the template that `mr` also prints. It never compares those keys with the records the test built itself (`record()`); the only exception is the fingerprint count in twoseat (:498-502). It also never checks the `<M;N>` chain pair for a member. What it proves is that `member --as policy` and `address` agree, not that the address is built from the seats' device keys at the right chain.

Failure scenario: `mr` changes so that it permutes seat keys consistently across both verbs (for example a seat-map regression), or derives change from the wrong chain. The goldens are then re-pinned "from `mr`", which is the stated method at :304. Every assertion in the file still passes. Today the goldens are the only thing that would catch such a change, and they are a pure regression pin.

The goldens are currently correct. In the copy I added the three missing checks:
- change derived from `singles[1]` and compared with `address(..., change = true)`;
- every test record (`[fp/499'/1'/j']xpub`) present among the printed policy keys, skipping pruned, whose member keeps only `@0`;
- `p35.policy(1, 0, &["--beyond-horizon"])`.

All 10 members printed `EXTRA OK` and the test passed (`/scratch/review-m15-r1/run2.txt`). I also checked the key positions by eye in the dump: for all eight cards, policy key `@j` is seat j's record (`@j+1` for owner-heir-tr, whose `@0` is the internal key).

Fix:
- add `p35.policy(1, 0, &["--beyond-horizon"])` before :454;
- in `Card::policy`, derive `singles[1]` index 0 and assert it equals `self.address(e, s, 0, true, hand)`;
- store the seat records on `Card` and assert `keys[i + offset]`, after the `": "`, equals seat i's record written with `'`. The offset is 1 for tr. Pruned keeps only `@0`; twoseat is covered by the same check.
- Or, at minimum, reword :304-305 to say what is actually checked.

## Minor

### M1. `for_spend` only counts the JSON array; swapping receive and change in the import JSON still passes

`m15_offline.rs:261-274`

`run.sh`'s display stage asserts that `mr`'s receive address 0 equals Core's `deriveaddresses` of the import JSON's `desc[0]`. The test's mirror of that stage checks only `len == 2`.

Proof: in the copy, `crates/mr-cli/src/member.rs:289-290` swapped `receive` and `change` in the `--for-spend` JSON. The result was `m15_offline` 3/3 PASS (`/scratch/review-m15-r1/mut1.txt`). Elsewhere in the suite, `m11_golden_member` and `m11_member_forspend_json` catch this mutation (`mut1-all.txt`: 2 failed), which is why this is Minor and not Important. The test also runs `for_spend` on only 3 of the 10 members (oh 0:0, oh 1:0, heir), while `run.sh`'s watch stage runs it on every member.

Fix: for i in 0 and 1:
- strip `#checksum` from `v[i]["desc"]` and parse it as `Descriptor<DescriptorPublicKey>`;
- assert that `at_derivation_index(0)`'s address equals `self.address(e, s, 0, i == 1, hand)`;
- assert `v[i]["internal"] == (i == 1)`.

I added this in the copy and it passes (`run3.txt`). Calling `for_spend` from `note` would cover every member.

### M2. owner-heir-tr: nothing checks that the internal key is unspendable

`m15_offline.rs:421-426`

The test asserts only that the template starts with `tr(@0/<0;1>/*,` and that there are 3 keys. If `mr` printed a seat key, such as the owner's, as `@0` in both the policy and the address, the miniscript cross-check would still agree, and only the `mr`-pinned golden would notice.

Fix: assert that `k[0]` has no `[origin]` and is not any seat record. Better, assert that it equals the expected NUMS key `tpubD6NzVbkrYhZ4XTP7FynaR4b8nGXBJCUvkvjEps5qwNJz4X1sT5gmoDhjsAqhh1Rp6vaWVoScjnn6ySf6KhMoRMYboJFK3hP7AHtaNPZJDNa`, the value `mr` prints today; check it against liana's constant before pinning it.

## Nit

- **N1, :589-600.** The third refusal's argument vector builds `strs([.., "--keys-file", &keys])`, where `keys` is the wrong-account file, then calls `truncate(2)`, so it reads as if the wrong-account keys were passed. Also, `k2` duplicates `m15-offline-records.txt`.
  - The refusal itself is caused by what it claims. With the same arguments run directly, the rows `keep off` give rc 0, and the rows `keep keep` give rc 1 with `mr: slot 1: the row is all keep, ...`. The second row, `keep off`, is not needed.
  - Fix: build `a` directly from `["--template-preset", "owner-heir"]` and reuse `recs`.
- **N2, :540.** The comment "(every seat at account 0)" is inaccurate: seat @0's record is correct, and only @1's is at account 0. `mr`'s message confirms this: "record 2 is at m/499'/1'/0', not at this seat's path m/499'/1'/1'".
- **N3, :486.** `has(&o, "lock-up")` is loose. Pin `"slot 1 is a lock-up"`, the actual text.
- **N4, :155-160.** The stub is taken with `.get(..8)`, so a longer stub would be silently truncated. Parse up to the closing backtick and assert 8 hex characters. The plates are minted with the vendored mk-codec 0.5.0, never with the `mk` binary. I verified that all 18 `kit mk1 plate` lines give byte-identical plates from `mk 0.13.0 encode`, using the exact `run.sh` extraction (`diff` empty). This is only a drift note.
- **N5, :7-8.** "so no phrase is spelled out" sits next to a `PARTITION` that names each word. This is harmless but contradictory.

## Checked and found sound

- **Seed derivation.** The entropy is the index repeated 24 times and cut to 256 bits. `m15_offline_partition_seeds` asserts `words_text == word x 24` (which also proves that the checksum word is the same word) and the letter. A wrong index or word fails this test.
- **Coldcard substitution.** The pattern `@i/` includes the slash, so `@1/` cannot match `@10/` in either order. There are at most 7 keys. The guard `!desc.contains('@')` catches anything left unsubstituted. This is equivalent to `run.sh`'s `sort -nr` loop.
- **Heir lock.** `after(TIP.0 + 20)` = `after(324720)`, and `mr` refuses it with "deadline: height 324,720 ... closer than --min-lead". The flags (`--preset none --delta-blocks 16384 --small-delta`, `--accept-deadline` on the member calls) match `stage_heir_card`.
- **Other refusal checks.** `"beyond the heir's default scan"`, `"not at this seat's path"`, `"takes mk1 plates as keys"` and `"all keep"` each match the specific `mr:` line, after an exit-code check.
- **Flags against run.sh.** Every case's create flags match `run.sh`: presets, roles, seat maps, `--reorder-slot` for 3of5, the Q13 rows and `--lockup-slot`, `--same-seed` with labels B,B,G,P.
- **Cross-platform.**
  - `mr` reads no clock: no `SystemTime` or `now()` in `mr-cli/src` or `mr-codec/src`, so the fixed TIP is deterministic.
  - Output is split with `str::lines`, which strips `\r`, plus `trim_end`.
  - The `mk encode` line format is platform-independent (`create/kitrun.rs:334`).
  - Scratch paths are passed as argv, never embedded in file contents.
  - CI runs `cargo nextest run --workspace` on Linux, Windows and macOS (`.github/workflows/ci.yml:53-118`).
- **Scratch-file collisions.** The `m15-offline-*` names are unique within the file (9 card names plus 7 fixed names) and used by no other test file.

## Verdict

0 Critical / 1 Important / 2 Minor / 5 Nit. The test is not vacuous and passes for the right reasons today. However, the independence claim on the goldens (I1) is overstated and should be fixed or reworded before the test is counted as an independent check.
