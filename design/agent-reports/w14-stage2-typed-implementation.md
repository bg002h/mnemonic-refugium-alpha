# W-14 stage 2 typed-results implementation evidence

Implementation reviewed at e13ad997: both whole-diff slices report 0C/0I/0M/0N. Full candidate validation and CI passed. Final integration checks remain pending; this is not a merge receipt. Architect 044904fa leaves one inherited FIXED-advice Critical open for the immediate next CLI/manual correction and permits this unchanged capture delivery to integrate.

Runtime baseline: `ac87bc01b2104fdefeadb4f39423acd58b007032`.
Spec/plan accepted at contract `2b2c2f5c`; reports `4d86d575` and `f3140f76`.

The implementation shares admitted-card slot-0 refuge calculations and public kit formatting with the existing report. Callback timing, refusal selection and later fallible root output sites are retained. Types preserve seed qualifiers and engraved child letters. No dependency or manual-pin change is proposed.

## Development validation

- Initial missing-API compile RED: `3caaadbc`, exit 101; no runtime assertions.
- Capture-only runtime RED: `5215f140`, 11 run, one capture retention unit passed, ten missing-data failures.
- First integration: 11 run, six passed. Five failed at two test defects (mint instruction counted as label; malformed earlier shape block).
- Full 21-case printed-field matrix increment: 11 selected tests passed.
- Expanded acceptance: ten passed; stdout row required real stored-path keys for a renumbered request, preserving existing path validation. Its independent oracle also had to retain holders in shared `(typed @j, holder)` parentheses.
- HC itself lists the parent plate. An additional HC request with `alice=creator:B,hot` exercises an actual HotChild plate with a different engraved letter. TRACE records the added coverage.
- Corrected stdout row: one selected, one passed (including hidden notes, numbering and repeated plates).
- Clippy all targets/all features: PASS after moving the private test module to the end and avoiding format-collect in root test input.

The capture-retention unit uses the real callbacks and finish path with a synthetic later Failure. It does not establish a reachable admitted request that fails after kit capture.

Earlier development logs precede later corrections; hashes below identify the candidate and each retained log separately. A subsequent full gate will validate the committed candidate.

The TRACE command-run advisory flags three new API tests. They are listed as `not printed`, matching the existing typed_matches_print classification: their obligation is returned-field/callback parity, not executing a recovery or engraving command. No command-run allowlist entry was added.

## Candidate input hashes

```text
6f153a58d5b12f84893e1b4f7592255c88ebe245f2d608d9cedfa3dec967960a  crates/mr-codec/src/api.rs
8e9b7896749bd14079328fd0fd7ec1157b47293e9bb2ed6531a8ece7da8a487e  crates/mr-codec/src/api/typed.rs
e6f6238f8cbe53d8dc0a13384cb4f1c08f6a5fba83bdd0d45abda15f16f6bf35  crates/mr-codec/src/app/io.rs
c823252e05a58bb3e24113e17a86a85b58713dfc45c0258b39adbc07d714e35d  crates/mr-codec/src/app/create.rs
c1ffd53ccf4f0d6d5210d05617f55666ab84f1c7d9b639cecf7e8ca1e0ce1461  crates/mr-codec/src/app/create/chainrun.rs
9f51a8bc7cd58a44f8671ebcaa9777a488eacecff480e7282436d03daaf4fc19  crates/mr-codec/src/app/create/kitrun.rs
0c211d5013ab3d424189226036d3e97d6543d8ec46fbf9f636ee8c68269b864d  crates/mr-codec/src/app/create/policy.rs
659c96f2e8820c8fa629b212b3f73c806a475b686331fe734d68ed6f1cd4e9bf  crates/mr-codec/src/app/create/shapes.rs
0aba94f03df9c8c8050835709ec480d50b0350881942d1bb4facd42f5bfdf4aa  crates/mr-codec/src/kits.rs
05ac0625e5af5e0e38014c9ba61406ff28a8ba49d7c3784551c761a4f6c3a9ad  crates/mr-codec/src/kits/refuges.rs
60fc17bf7def45abdc7b322529e4f18fb2f3b5d1f11380e4c6abbd07c3ff89df  crates/mr-codec/tests/api.rs
```

## Retained development logs

Root: `/scratch/code/shibboleth/w14-stage2-typed-evidence/`.

```text
d842f10b5cb11d512df54ec6f8e05d3160fc29c55dd9f9cfbe9a317b9f172d19  first-integration.log
5ca1eec43f6d30366231ccb5fb26fd7b4c3a82f20fe22c6fc53efe631c776c48  full-matrix-increment.log
fc9e45ca361c74fe7c4122647eff67e9921dcc712cee080947c01c2d3cf80ceb  acceptance-expanded.log
b768e6fe06e92f9c1fca8cd560c913e2ff77738781c1049db134b259fc2e8bd5  stdout-expanded-r2.log
a323d00a0f61cb5d8dc5b90502b6e9bad2171cca5b69628424ba18c200721f14  stdout-expanded-r3.log
45bf61f88dd95fb65fb6ae770a31f99ac961ddf53f23926d31c3c883cf43b79b  stdout-expanded-r4.log
34b4acb3897cd596ca7cd2f083e2717c1b1f5b23889824d7a0fd8c26e5f1e834  pre-gate-clippy.log
b702ec07675ad5371e28b5aee3535e4ff229b557749fc9c24092949df871c8af  pre-gate-clippy-r2.log
```

## Complete local gate and mutation evidence at b1699d21

`gate-w14s2-api.sh implementation` exited 0 at
`b1699d2114390944bd3dda98adc60aff483247b6`. Its retained directory is
`/scratch/code/shibboleth/w14-stage2-typed-evidence/implementation-b1699d21`;
all log hashes are in `w14-stage2-typed-gate-b1699d21.json`.

- Compiled inventory and ten exact acceptance rows passed.
- Full suite: 4,461 passed, 34 skipped; three doctests passed.
- fmt, clippy, rustdoc, vendor, TRACE, CI-decision self-tests and the pinned
  toolkit manual check passed.
- Bitcoin Core 31.1: all 31 selected regtest tests passed, none skipped.
- Signature stub, inventory self-tests, code/docs and whitespace passed.

The isolated mutation control passed all ten rows. Seven mutations compiled
and each produced exactly one selected test failure (exit 100): missing kits
callback, wrong gift failure kind, omitted kit, omitted holder, wrong quorum,
QMS3 `[1, 2]` truncated to `[1]`, and hot-child letter replaced by parent.
The parent inspected the assertion failures, including the exact QMS3 vector
and hot letters `['B', 'B']` versus `['B', 'M']`. All diffs, full selected logs,
state and the executed runner are preserved in `w14-stage2-typed-mutations/`.
Its exclusively owned worktree was restored clean.

A subsequent test-only strengthening checks the executor `letters` payload in
seat-holder rows (the report spells both executor forms alike), cross-checks
holder roles against kits, and adds invalid-space/control/duplicate-across-block
name cases. All ten exact rows and clippy passed after that addition. No runtime
file changed. Final candidate validation/CI and independent review are still
pending; no implementation acceptance is claimed by this report yet.

## Final candidate validation and independent acceptance

The strengthened candidate `e13ad9974c1190ab54b01831ab8d89cbd55a1d53`
passed its own complete implementation gate: 4,461 runtime tests passed, 34
skipped; three doctests passed; all 31 selected Core 31.1 regtests passed,
none skipped. All signature, inventory, static, TRACE, vendor and pinned-manual
checks passed. Manifest and summary: `w14-stage2-typed-gate-e13ad997.json` and
`.txt`. The CI snapshot and merge-check output at this candidate are retained
in `w14-stage2-typed-ci-e13ad997.json` and `.txt`; required checks succeeded,
with macOS skipped under a successful run decision.

The additional executor-holder mutation compiled and failed the intended
assertion in one selected test (exit 100); its separate ten-row control passed.
The full logs, diff, state and runner are in `w14-stage2-typed-executor-mutation/`.
Together with the seven prior probes, eight compiled mutants were killed.
The isolated mutation worktree is restored clean. Production source is
unchanged from b1699d21; tests and contract are unchanged from e13ad997.

Independent whole-diff reports, preserved verbatim before this accounting:
- `whole-diff-w14-stage2-typed-r1-s1.md`, commit `db308160`: 0C/0I/0M/0N.
- `whole-diff-w14-stage2-typed-r1-s2.md`, commit `06b01de8`: 0C/0I/0M/0N.

No runtime/test/spec fold was requested. The controller independently verified
all 34 final-gate hashes, all 18 mutation log/diff hashes, and unchanged reviewed
inputs. The reports distinguish new findings from inherited coverage/display/
documentation debt; they do not claim that every historical gap is fixed.
Architect report `044904fa` grades inherited FIXED migration advice Critical,
replacing the prior architect Minor disposition. It permits PR124 to integrate
faithful unchanged capture and assigns the immediate next CLI/manual correction
before the GUI spec. No global CLI 0C/0I or full stage-2 completion is claimed.
Final-head CI and merge ancestry must be recorded by the coordinator after this
evidence-only update.
