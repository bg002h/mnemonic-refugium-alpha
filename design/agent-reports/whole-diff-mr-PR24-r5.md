# Confirmation review r5: spec PR 24 build, r4 fold (`67aa29d..24a5b7f`)

Verdict: GREEN, 0C / 0I / 0M / 1N

**Critical:** none.
**Important:** none.
**Minor:** none.

**Nit**
- N-r5-1. `m11_member_print_coldcard_line` (m11_member.rs:1636) asserts the old no-keys case before the new `@x=abc` and `@1abc` loop.
  - With the main.rs drop disabled, the test therefore fails at line 1636 on the no-keys case, not on the new r4 assertions.
  - The new assertions are still real witnesses: with the drop disabled, the probe showed the line printed once on both bad-`--keys` cases. They are just masked by the earlier assertion in the same fn.
  - The fold's RED commit (`dd88b19`) is the evidence that the loop alone fails. I did not re-run it.
  - No change needed. Optionally, a separate fn would make the mutation pinpoint each case.

**What I checked**

I ran everything at `24a5b7f` with `CARGO_TARGET_DIR=/home/claude/refugium-build/target` and `CARGO_INCREMENTAL=0`. There was no `--release` and nothing under /tmp. Each run was captured once under `/home/claude/refugium-build/`. The worktree is clean at `24a5b7f` and nothing was committed. I did not run the full workspace suite or the doc, fmt and clippy gates.

1. **No exit-2 path prints the line.**
   - I enumerated every `Failure::usage` reachable in `member` after the push at member.rs:84: keys.rs:60, 65 and 84, seat.rs:117 and 122, and member.rs:95. I confirmed there is no other USAGE-code constructor (`common.rs:42` is the only one) and that clap errors return before the worker thread runs.
   - I ran a temporary probe test on the owner-heir fixture, since reverted. All five cases exited 2 with 0 Coldcard lines:
     - `--keys <p0> <p1> --seed-language 1=english`, which hits seat.rs:117.
     - `--keys <p0> <p1> --accept-seed-language 1`, which hits seat.rs:122.
     - a duplicate `@0=`.
     - `@x=abc`.
     - `@1abc`.
   - The no-keys case is covered by the existing test.
   - Probe output is in `r5-probe.txt`.

2. **Non-usage refusals and successes still print the line.**
   - `m11_member` passes 76/76 (`r5-green.txt`). Its `m11_member_print_coldcard_line` test covers the plain run, `--as descriptor`, `--as policy`, `--for-spend` and `--for-spend --as descriptor`.
   - It also covers the exit-1 open-row refusal, where the line comes before the `mr: ` refusal line.
   - It checks the line once per run.
   - `main.rs:344` drops lines only when `result` is an `Err` whose `code == USAGE`.

3. **Nothing else is dropped.**
   - `trailer_unless_usage` has one use site, member.rs:84. `Report::default()` is constructed at main.rs:340 and 420 and in export.rs:993. The only `Report::trailer` pushes elsewhere are in repair.rs, address.rs and member.rs:476, all plain pushes that are not dropped.
   - `drop_usage_quiet` removes only lines pushed through `trailer_unless_usage` (by string equality). No other trailer line equals the Coldcard line.
   - Notes, warnings, stdout and seed prints are untouched.
   - `address` pushes its signer-screen line (address.rs:62) before its own exit-2 usage error (address.rs:68). It is not marked usage-quiet, so it still prints. `m11_address` passes 46/46 (`r5-addr.txt`).

4. **Mutation.**
   - I commented out `report.drop_usage_quiet();` in main.rs and ran `m11_member_print_coldcard_line` and the probe (`r5-mut.txt`). The test FAILED at m11_member.rs:1636 with "unexpected 'a Coldcard signs'", and the probe showed coldcard=1 for all five usage cases.
   - I restored main.rs with `git checkout`, then reran `m11_member`, which passed (the 76/76 above).

5. **Wording.**
   - The common.rs doc comments and the main.rs and member.rs:77-83 comments match the code.
   - The TRACE row, the r3 paragraph correction and the new "Build review r4" paragraph match the code. The row's two named `--keys` cases are in the test.
   - Toolkit `ffaa2de` changes the manual to "A usage error (exit 2) prints none." This is accurate.
   - The retained member.rs:476 `compromised_reminder` trailer line is not usage-quiet, which matches the comment's "narrow" claim.

6. **No new secrets.** The diff adds only the plate and `@x=abc` style test inputs, no seeds or words. The probe was reverted and never committed. The new assertions check only `lacks("a Coldcard signs")` and `has("mr: \`--keys\` value 1: ")`.
