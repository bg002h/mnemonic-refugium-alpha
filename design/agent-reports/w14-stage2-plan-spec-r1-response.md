# Public-plan specification: round-1 response

Author response to candidate e1fce03164568df3954df55164d8d2c5d42395db; not an
independent review or implementation acceptance. Reports were read fully,
independently checked and pushed verbatim before this response: S1 7b426d55,
S2 52c26682, each 0C/3I/1M/0N. Both reviewers are closed. The parent is the sole
author/implementer; no prior product ruling changes and no runtime API exists.

| Report finding | Disposition |
| --- | --- |
| S1-I1 / S2-I1 | Apply only the named checker exemption, with its manual-only/no-skip-eligible-job reason. Source caller inspection and isolated staged-patch proof already pass (41 guard/52 decision selftests). Stage all new inputs before rerunning the actual gate. Preserve the original pre-tracking PASS and CI failure; current status must not claim they validate the committed tree. |
| S1-I2 / S2-I2 | RootChild identity is unique by root ID/network/letter regardless of pending, unequal or mixed-origin index details; distinct IDs are InvalidRoot, never merged. Add all four duplicate variants and a shared-one-group positive control. Counts remain separately conditional. |
| S1-I3 | Search for the first qualifying nonempty Regrow path. Add the exact independent-A path1/root-B path2 fixture requiring path2, retaining the sole-threshold negative control. |
| S2-I3 / S1-M1 | Treat this shared issue as Important in the current comparison contract. Section9 requires ordered final comparison and the ordinary D/B witness cannot be compared correctly without its lossy projection. Add sorted/deduplicated letter projection with independent group binding identity retained; hot witnesses use child group/letter even when the parent grants access. No new comparator API or actual reporting change. |
| S2-M1 | Defer cumulative TRACE totals to `w14-plan-spec-r1-trace-totals`; leave those total cells unchanged. |

The S1-M1/S2-I3 severity difference is resolved by the standing likelihood rule:
the ordinary reversed-letter witness does not require two unusual choices and
the existing specification already promises a meaningful final comparison.
The exact remedy is supplied by S2 and matches inspected reason_parts source
(lines706–743); it does not move later GUI implementation into this API phase.
That later GUI still owns using the specified projection in its result gate.
No other Minor/Nit is folded.

Parent source checks: root growth selects one first child per root/network/letter
(bip85:159–165; rootrun:445–460); creator search combines nonempty/subset predicates
(refuges:985–1001); needs attribution reads retained seat letters, with BTreeSet
sorting/dedup and hot excluded from root attribution (refuges:706–743).

Additional preflight checks concrete Rust fixture declarations and independent
set/order expectations; it does not implement or call the new analyzer. Its
RootChild cases do not pretend to execute InvalidRoot; that behavioral assertion
remains a build-owned row. Existing public primitives establish the path2 fixture;
letter projection arithmetic pins its expected representation. Full graph/closure,
counting proof, actual parity and GUI behavior remain owed.

The response gate passes AFTER staging: six existing-primitives/fixture-shape
probes, seven static negatives, wrong-fixture assertion and two compile-fail
calls; Rust1.85 check/clippy/doc and TRACE/code-docs checks pass. A clippy-only
range-loop failure during author preflight was corrected and its log retained.
The exemption is byte-identical to the isolated tested patch (41 guard and
52 run-decision selftests, shared CI hashes pass). No other CI file changes.
Response receipt records the exact inputs and raw log hashes. Final-head CI and
independent whole-artifact re-review remain pending; no specification acceptance
is inferred from authored fixes.
