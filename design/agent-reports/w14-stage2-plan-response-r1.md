# Public-plan implementation plan: R1 response

The three unique Important findings from plan R1 are addressed; independent
response acceptance is pending. S1's complete report was preserved in ea2a7aff,
S2's in a2472548, before these edits. Parent read both reports and reproduced
each defect. There were no Minor/Nit findings to fold. No spec text or product
ruling changes: runtime, test bodies, dependencies, workflows and CI policy
remain unchanged. User scope is remaining Stage2 only, stopping before Stage3.

| Finding | Response | Discriminating check |
| --- | --- | --- |
| S2-I1 | Transition selftest derives explicit original/augmented TRACE fixtures; required seven legs no longer invalidate its own precondition. | Same test exercised with both live states; malformed or missing required legs rejected. |
| S1-I1 = S2-I2 | Every FAIL is associated with its own captured stderr assertion. Receipts have exact per-name excerpts; mutations name their intended discriminator and its own decisive assertion. | Reviewer's actual compiled one-assertion/nineteen-setup-panic run is rejected. Twenty actual asserting tests, including a worker assertion followed by join panic, are accepted. Swapped/missing/outside excerpts and borrowing a companion test's output fail. |
| S2-I3 | All127 preserved owners have explicit binary/module identities. Full real discovery requires exact nonignored selection; captured full-suite outcomes require one PASS each. Baseline requires discovery only. | Ignored/absent/wrong-module/duplicate/unselected discovery and missing/duplicate/skipped/wrong-owner PASS mutations fail. Real full discovery and the revised gate's full run each retain127 owners. |

Parent also discovered P1 while executing a genuine single-test private control:
nextest emits "1 test run", while the original parser accepted only plural
"tests run". The new parser accepts both. The first probe's parser failure is
recorded in r1-response-probes/private-initial-parser-failure.txt; the original
runtime log remains unchanged. Its one genuine assertion failure (exit100) now
passes accounting without rerunning the Rust test. This was an additional
pre-existing gate defect found by the parent, not an R1 reviewer finding.

The plan requires future Linux/Windows integration to capture each existing full
run once, with uncolored complete status output and the original exit code.
Preserved-name accounting consumes that log rather than another full run.
Current workflow files are unchanged.

Validation: `bash scripts/gate-w14s2-plan.sh plan` completed with exit0 on this
response. The rerun validates changed gate wiring; earlier targeted preservation
checks reused an existing full-suite log. Twenty inventory and ten evidence
selftests passed. Full runtime4476PASS/34SKIP, three doctests,31Core31.1 tests,
fmt/clippy/rustdoc/vendor/TRACE/checker/manual checks all passed. Real discovery
compiled0of23 planned tests; the ordinary inventory rejected that absence, and
its explicit absence probe passed. The new preservation stages verified127
compiled identities and127 individual PASS outcomes. Stub clients still cover
all44schema declarations, one positive call and five intended compile failures.

Evidence: [receipt](w14-stage2-plan-response-r1/receipt.json),80 compressed raw
artifacts and27 executable/normative input hashes. They include revised-gate
logs, tiny diagnostic fixture source/discovery/runs/receipts, the initial private
parser failure, mixed-failure rejection and historical Windows inspection.
That supplemental Windows check finds127 preserved PASS identities after
removing GitHub job/time wrappers and rendered ANSI; it is not an execution of
the new raw-log checker on Windows. Current response platform CI is still pending.

Limits: tiny fixtures test the checker, not analyzer behavior. Assertion syntax
cannot establish supported setup or intended missing behavior; parent and
independent build review must inspect each source and failure. Receipt hashes
cannot establish algorithm proof or mutant cause. No analyzer, runtime signature
mode, product mutation, route proof or GUI acceptance is claimed. All18TRACE
rows and four build debts remain owed. Next: exact response CI, then two fresh
whole-artifact R2 reviews; implementation waits for plan acceptance.
