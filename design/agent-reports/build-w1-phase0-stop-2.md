# Build W1 phase 0: STOP 2 (Claude Sonnet 5.5, claude-sonnet-5-5), 2026-11-16

Head when stopped: the commit that adds this file (parent: RED C8 "tests.patch").

## What is done (resume 1)
- Ruling A (record network): RED 8266b2689, GREEN f6bcedcdb, docs commit (spec §5, L1523, TRACE L11/L20, plan strict bullet).
- Ruling B (STOP 1 goldens): docs_edit.py (17 edits) commit, RED C8 commit (tests.patch; RED runs 2 passed/8 failed and 8 passed/2 failed as ruled);
  the 10 tests are GREEN at the head (`10 tests run: 10 passed`).

## The STOP
`bash scripts/plan-w1-phase0-gate.sh --built` (log /scratch/cache/w1p0-built.log) gives exactly one miss:
`MISS: FILTER mr-codec [test(/^sitting::ms_rr_/)]: 3 tests, expected 2`.

Cause: ruling A's codec row is a NEW test function `ms_rr_handback_strict_xpub_kind` in `crates/mr-codec/tests/sitting.rs`
(the architect's text names it so). The plan's section 8 filter line 410 (`FILTER mr-codec 2 0 test(/^sitting::ms_rr_/)`) and
gate check line 165 require the count of `ms_rr_` tests in `sitting.rs` to equal the plan's table rows (2:
`ms_rr_handback_reader`, `ms_rr_handback_strict`). The ruling did not say which of these to do, and each is a plan or
test decision the brief forbids me to make:
 (a) keep the third test and add a plan table row for it plus filter count 3 (needs the row's RED/fails-on text), or
 (b) fold the xpub-kind legs into `ms_rr_handback_strict` (the TRACE row the ruling puts the legs on; count stays 2;
     the architect's RED evidence names the separate function).
The project rule also says test functions carry their TRACE row names exactly; TRACE has `ms_rr_handback_strict`, no
`ms_rr_handback_strict_xpub_kind` row. I lean (b) but did not choose.

## Other judgement calls already made (please confirm)
- Ruling A's plan wording ("in the plan's words") was not given; I appended the TRACE legs verbatim to the plan's strict bullet.
- Architect's CLI row had `line_no(&first, &only)` (arguments swapped; the helper is `line_no(text, whole)`); written `line_no(&only, &first)`.
- Architect's scratch rows `arch_k2_only`, `arch_k4_only` not carried (not TRACE rows).
- handback.rs: the architect's file could not be copied (C4 added `Lines`/`KeyLines`); their diff was applied hunk by hunk.

## Not done
C8 GREEN commit (needs the gate to pass `--built`), C9, C10, `--built --full`, both PRs.
