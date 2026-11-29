# M15 offline test review, round r2

Target: `crates/mr-cli/tests/m15_offline.rs` after fold 7cd227e (branch m15-offline; HEAD 6ed8b2b, whose merge touches only `scripts/signet-rehearsal`).
Question: does the file have any Critical or Important defect (a false PASS, a comment claim the code does not check, or a CI failure on Linux/macOS/Windows), is r1's I1 resolved, and did the fold regress anything?

Method: I read the fold diff and the whole file. I ran `m15_offline` (3/3 pass, 11.3s). As a liveness mutation I changed `[(0, false), (1, true)]` to `[(0, false), (0, true)]` at :274, which derives "change" from the receive chain. The test failed at :281 with `oh: Coldcard file vs mr (change: true)`. I then restored the file with `git checkout`, and `git status` is clean. The owner had already run the key-check mutation (every key compared with seat 0's record), so I did not repeat it.

## Critical

None.

## Important

None.

## Minor

### m1. The `<M;N>` chain pair of a member is still taken from `mr` without an independent check (residual of r1 I1 point 3)

`m15_offline.rs:256-287`, `:334-336`

`policy` derives both addresses from the template `mr` prints, so the chain pair (for example `<0;1>` for (0,0) versus `<2;3>` for slot 1) is consistent between `member --as policy` and `address` by construction. If `mr` mapped (e, s) to the wrong pair in both verbs, only the goldens (pinned from `mr`) would catch it.

- Only `pruned` asserts its pair exactly (`wsh(pk(@0/<2;3>/*))`, :498). `tr` asserts `<0;1>` for its internal key (:454).
- r1's proposed fix did not ask for this. The new comment at :334-336 claims only what is checked: keys against the test's records, and receive/change derived with miniscript. So there is no overclaim and this is not blocking.
- Optional fix: for each member, assert that the template contains `/<{2k};{2k+1}>/*` for the pair `mr-codec::layout` assigns to (e, s).

## Nit

- **n1, :257-268.** The key check is skipped for `i < offset`, and `offset` comes from `mr`'s own template prefix. This is r1 M2 (deferred), and the fold did not make it worse. Only the tr internal key is skipped, and `tr`'s `k.len() == 3` together with the comparison of `@1` and `@2` against the seats bounds it.

## r1 I1: resolved

All three gaps r1 named are closed:

1. **p35 (1, 0) receive.** It now goes through `p35.policy(1, 0, &["--beyond-horizon"])` at :485, before `note` at :486. Each of the 10 `note` calls is now preceded by a `policy` call with the same (e, s, hand): oh ×2, tr, p23, p35 ×2, pruned, addwait (`--lockup-slot`), twoseat and heir (`--accept-deadline`).
2. **Change addresses.** `singles.len() == 2` is asserted (:273), and `singles[1]` index 0 is compared with `address(..., change = true)` (:274-287). The mutation above shows this assertion can fail.
3. **Keys from `mr`.** Every printed key `@i` with `i >= offset` must equal `seats[i - offset]`. The test builds `seats` itself from the seeds as `[fp/Pr'/1'/j']xpub`.
   - A missing key leaves an `@` in the descriptor and panics at :251.
   - An extra key indexes `seats` out of bounds and panics.
   - A permuted key fails the assert at :261, as the owner's mutation showed.
   - This also covers twoseat (`bacon` at seats 0 and 1, on distinct paths) and pruned (only `@0`).

The GOLDEN comment at :334-336 now matches what the code does. The one residual, the chain pair, is m1 above.

## Regression and CI check of the fold

- `usize::from(bool)` and `split_once` are stable well before 1.85.
- No new scratch files were added, and the new code involves no platform-dependent paths or line endings: keys are parsed from `str::lines` output with `trim_end`.
- The owner reported the gate green: fmt, clippy `-D warnings`, and nextest with 2009 passed. My run of the file passed 3/3.

## Verdict

0 Critical / 0 Important / 1 Minor / 1 Nit (new). r1 I1 is resolved, and the fold introduced no regression.
