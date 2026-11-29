# W14S2FIX specification preflight (author evidence, not independent review)

Baseline is typed-results merge `8bd88d90920cfcdea3447b6b8b6866dd3525c0b0`.
The correction draft changes no Rust implementation, test or public API.
The inherited Critical remains open until the later build/manual acceptance.

`bash scripts/gate-w14s2-fixed-spec.sh` exited 0 on 2026-10-31:

- 8 specification-checker tests passed, including negative probes for frozen
  history edits, absent advice, missing/duplicated/misphased rows, fabricated
  quotes and newly unexecuted code blocks.
- Five exact advice blocks occur in the main normative body; the frozen
  preamble retains SHA256 d77ae2a7a31065d060556b4a9b36b21106b454770cf1f73c864c0134e0b87529.
- The focused specification and TRACE both have fourteen W14S2FIX rows,
  O5/W6/P1/A2. Historical W14S2API rows are not counted as this correction.
- Quote/runs checker tests passed (22 and 65); quote/runs checks have zero
  new misses, stale entries or unreadable rows. Five unchanged old quote
  rows were stranded by this erratum and receive spec-only exceptions.
  The six new destination/recovery rows have explicitly owned missing-test
  exceptions. Build impact (4) and FOLLOWUPS own their removal/execution.
- Whitespace and the code/docs guard passed after all new files were staged.
  Code/docs guard self-tests: 41 passed; CI run-decision self-tests: 52 passed. The checker is wired into the
  existing TRACE workflow; this PR therefore changes `.github/workflows/trace.yml`.

This gate does not validate runtime behavior, test assertions/fixtures, the
mutants, compiled discovery, complete CI or design acceptance. Those remain
in the reviewed plan/build. Review the advice literally against reachable
holder/recovery cases rather than treating static alignment as correctness.

The public signet baseline reproduction is in the coordinator's
`evidence/w14-fixed-advice-baseline/` (initial receipt `71df9c8b`). It records
successful all-FIXED create with contradictory instructions and both receive/
change locks at epochs 0/1 (1260000/1312560), with failed exploratory inputs
retained accurately. Later address probes at installed merge8bd88d90 confirm
same-epoch address derivation with intentional deadline consent and different
addresses at those epochs. No real wallet, node, signature or transaction was
used. These measurements establish the inherited defect, not acceptance of
this still-unimplemented correction.
