# Section L progress

- Worktree: /scratch/code/shibboleth/mr-j3-sec-L (detached; scratch commit on
  top of 2abac883 holds R201, R202, L1, L2 applied).
- DONE: L-red.md (R201 types + stub `openings`, R202 row), L-green.md (L1, L2,
  API for wave 2, decisions, L-Q1, deferred minors, machine checks),
  L-planowned.md (one TRACE leg for O's row, six FOLLOWUPS dispositions),
  L-summary.md.
- Measured: GREEN 4013 run / 4013 passed / 35 skipped, step-ok; mutations
  M1-M4 killed, M5 survives (H's row kills it); rustdoc fails only on the
  lead's lost_text.rs:4.
- Sources: L-src/ (lost-green.rs, lost-red.rs, red-types.rs, row.rs,
  mkblocks.py, mutate.sh, zzl_measure.rs harness, green-*.md parts).
