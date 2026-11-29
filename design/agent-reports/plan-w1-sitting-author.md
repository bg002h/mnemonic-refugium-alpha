**⚠ 6 STOPs/questions open (none Critical or Important in the plan itself; STOP-1 blocks one W2 item). Read section "STOPs" first.**

# Report: W1 phases 1-3 slim plan author (Claude Sonnet 5.5, claude-sonnet-5-5), 2026-11-18

Branch `plan/w1-sitting` on mr master 6e93ca316. Commits: spec delta `f29e37731`; plan `91c57a91f`; this report (own commit).
Coordinator repo: one commit adding the catalog row (`scripts/catalog/mnemonic-refugium.tsv`, README, INDEX).

## What changed

1. **Step 0, spec delta (`f29e37731`).** W2 §W2-23 item 18 transcribed at its anchors: §4.2 grammar (`hot <L> <12|24> | hot ?`; `hot-floor`
   "exactly when `hot <L>`"; `hot-floor-by-letter` deleted), §5 `hot` bullet, §8.5 `hot ?` path, §15 (ST-HOT-01 deleted, ST-HOT-03
   replaced, ST-HOT-06 … ST-HOT-09 added, texts verbatim), §18.1 fixtures (`plan-hotq.txt`, `plan-hotq15.txt` dropped,
   `w2-hot-vectors.txt`), §18.2 (two rows dropped, five added), §20 note errata. FOLLOWUPS `w1-bi-25` (item 18) and `w1-bi-26` (item 16,
   blocked) added. Spec gate after: `RESULT: PASS (0 misses)`, exit 0 (cites 140, quotes 36, symbols 89, TRACE rows 143, was 140).
   **Item 16 (ST-PP-05 for the emergency key) is NOT transcribed** (STOP-1).
   Two edits beyond the item list: §22 STOP-3 marked SUPERSEDED (it named the deleted ST-HOT-01; the gate's check 5 fails otherwise), and §8.5
   keeps one `hot <L>` sentence (floor, Taken) where the item says the by-letter bullet is replaced.
2. **Plan (`91c57a91f`).** `design/PLAN_w1_sitting.md` (701 lines), `design/PLAN_w1_sitting-coverage.tsv` (837 rows),
   `scripts/plan-w1-sitting-gate.sh`, `ci/code-docs-exempt.txt` entry. Phase order: codec (phase 2) first, because `sit` reads I1, writes I3,
   reads I8 and `verify` prints the verify code; then the binary in capability layers S3-S25 (no-RED mechanical `mr_cli` lib split first); phase 3
   (parity suite, ST-C-02, goldens, CI job) S26-S29; toolkit manual S30-S31. 136 rows (111 spec + 25 plan), each with RED reason and the
   mutant it catches; 9 legs; 133 non-family test functions + 40 parity matrix cases + N refusal cases. Class A+B (mr-sitting overridden to B).

## Gate output (plan mode, exit 0)

`RESULT: PASS (0 misses; 837 coverage rows; 111 spec rows; 136 plan rows; 17 filters; mode plan)`, `GATE PASS`. Baseline 4761 tests listed.
Shown RED once each on broken input (exit 1): bogus TSV quote; wrong codec FILTER count; moved CHANGE needle; wrong now-count; `--built` on the
unbuilt tree (296 misses). Outputs are in the plan commit message.

**The gate does NOT cover:** that a RED test fails for the stated reason or a mutant is caught; that a test's expected output equals the spec's;
that a coverage owner is the best row for its sentence (it checks that the quote occurs and the owner exists; the map was built by section and keyword
rules over spec sentences, so a sentence mapped to a group of rows is covered only as far as those rows' expected cells pin it); the completeness of
`parity_refusals.list`; step order; the mutation gate; CI's other jobs. `--built` and `--full` were run only as a smoke test (they fail, as they
must, on an unbuilt tree); their post-build branches are unexercised.

## Rulings versus spec

- Item 18 (Brian 2026-11-17, STOP-B, r1 Q1): spec text affected and edited (above). B42 superseded in the note: errata line in §20.
- Item 17 (spawn environment): the note is frozen; `mr-sitting` does not need a change; nothing planned.
- Item 16: ruling stands, spec text not written (STOP-1).

## STOPs (question, options, recommendation; the plan is written to each recommendation)

- **STOP-1, item 16.** E-W2-9 gives intent, not the §8.4/§10/ST-PP-05 condition sentence or the row name; the emergency key's `role` is unnamed
  (ST-PLAN-19: one key per person and role). Options: (a) architect writes sentence, role and row name; (b) builder derives (not allowed).
  Recommend (a). Touches S16/S17 only; `w1-bi-26` records it.
- **STOP-2, small spec gaps stepped around** (no row asserts them): (a) a line a block form does not take (`hot-floor` under `hot ?`): ST-FILE-04
  recommended; (b) ST-HOT-09's other answer: ST-UI-02 as well (§3.7) recommended; (c) the vector file omits the `B-with-passphrase` passphrase;
  (d) a second `plate` block in I3: ST-FILE-07 recommended; (e) `parity_refusals.list` selection left to the build by §13.3; (f) §21 has no item 18;
  (g) stale prose in §4.4's closing paragraph; (h) the deferred minors `w1-spec-r1s-m2, m5, m7, m8, m11, m16` that the build decides (recommendations in the plan).
- **STOP-3, non-Linux CI jobs.** `test-windows` and `test-macos` build the whole workspace; recommend cfg-gating the crate with a stub main
  (`mr-sitting: this program runs on Linux only (it is made for the mr-sitting-stick)`, exit 2); text and exit code undecided.
- **STOP-4, `.github/`.** S29's parity job (spec item 11) and the release workflow (`w1-bi-13`, not planned): authorise S29 in the build brief.
- **STOP-5, base and PR.** Cut the build branch from `plan/w1-sitting`, one PR (phase 0's STOP-4 (a)).
- **STOP-6, plan decisions to confirm.** S3 has no RED row; codec vs binary row placement and the exit-2 plan row; the manual page `46-mr-sitting.md`
  with no lint extension; matrix names and parity inputs (settles `w1-spec-r1s-m15`).

## Findings in inputs (for the coordinator)

- Spec §21 says "items 1b-15 and 17-18" but has no item 1b and no item 18 (FOLLOWUPS `w1-spec-r1s-n1`, already deferred).
- The W2 vector file lacks the passphrase of its `B-with-passphrase` line; the plan's row computes the value in the test.
- `ms_logger_detected`, `ms_net_*` and `ms_sit_hot_taken_read_letters` name no command in §18.2; the plan names them (section 3).
- The toolkit lint (`lint.sh` `crate_of`) knows five binaries; a `mr-sitting` page is not lint-covered unless the toolkit is extended.

Counts: 0 Critical, 0 Important, 0 Minor findings in the plan's own artifacts at write time; 6 STOPs open.
