# JF7 R7-2 review r1 fold

Fold of `whole-diff-mr-JF7-r7-1-2-r1.md` (C=0 I=0 M=2 N=3). Nothing pushed.

## Shas

| Repo | Sha | What |
|---|---|---|
| refugium | `dd9f738b` | RED: `jf7_r72_r1_export_candidates_without_every_key_warn_of_each_value` |
| refugium | `05edde15` | GREEN: M-1 and N-2, with the gate in the message |
| refugium | `8286bb95` | docs: TRACE row and counts, errata E57 "R7-2 review r1 fold", FOLLOWUPS |
| toolkit | `d235da70` | manual `45-mr.md`, one sentence; `make lint` exit 0 |
| refugium | this report's commit | this file |

## Gate (`mr-gate`, once, at GREEN)

fmt 0; nextest 0 (3108 run: 3108 passed, 31 skipped); doctest 0; clippy 0;
rustdoc 0; vendor 0. `mr vectors --out` + `diff -r crates/mr-codec/tests/vectors`:
empty. Manual `make lint` (MR_BIN = this build): exit 0. Code bans grep on
the diff: no hits. TRACE counts re-summed by script (2,432 = 99 + 831 + 125
+ 521 + 226 + 215 + 415; every row's columns sum to its Rows).

## RED evidence (M-1)

At `dd9f738b` the row fails at its own assertion: the warning count is 0,
not 1, for each value (the run itself exits 1 with "nothing to export", as
the review's repro). At GREEN it passes.

## Findings to changes

- **M-1**: `seating::candidate_warnings` (mr-codec) called after the
  candidate loop in `export::seatings`. When no kept candidate holds a key
  for every seat, each value gets the spec's warning once: "`--seat-check`
  value <p> checks nothing: seat @<j> has no key in this run" (<j> = first
  seat the first kept candidate leaves empty), or "seat @<i>: nothing fills
  it, so `--seat-check` value <p> checks nothing" when every kept candidate
  leaves the value's seat empty. E57's L12193 statement updated. The
  choice of <j> is a default (spec names one seat); noted in E57.
- **M-2**: E57 lists the seven rows. Own-reason failure shown now for all
  seven, by disabling the behaviour at GREEN in a scratch copy under
  `target/mut/` (never the worktree); each fails at its own assertion
  (missing text or count, not exit 2). Table in E57. One finding: for
  `jf7_r72_export_single_candidate_refused_by_half`, disabling the
  candidate path's `n_all == 1` arm does not fail it, and a `panic!` in
  that arm fails none of the 2036 `mr-cli` tests: the row is satisfied by
  `apply_seat_checks` on the rule's seating (shown by disabling its
  `leave_out`, which fails the row). The arm is untested and its
  reachability is unestablished; filed in FOLLOWUPS (no owner), not fixed.
- **N-1**: E57's re-pin list records the removed `tied by` assertion
  (address prints no per-seat report), and that the card's own values' tied
  lines in `verify` are no longer asserted by a row of this batch (FOLLOWUPS).
- **N-2**: `synopses.txt` `sc:<20 hex>` to `sc:<32 hex>` (four lines).
- **N-3**: not changed. The spec quotes the parenthesis verbatim (L4973,
  L6614, L12040, L12046) and has no no-value variant; rewording a pinned
  spec string is not trivial. Recorded in E57 as spec-thread item 4.
