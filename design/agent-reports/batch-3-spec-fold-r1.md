fold r1: r1 I-1 folded; B3-MD1 decided (c) folded; M-1..M-3 filed; 0 STOP

# mr-batch-3 spec, fold r1 (spec PR 118, `spec/batch-3`, `7d86f073` → fold `7dcbbedb`)

Author: Opus, xhigh, 2026-10-28. Inputs: review r1 `design/agent-reports/batch-3-spec-r1.md` (persisted `7d86f073`; 0C/1I/3M/0N) and architect batch3-md1 (coordinator `agent-reports/architect-2026-10-28-batch3-md1.md`, persisted `3db51578`, binding). Not reviewed: this is the fold's own record.

**B3-MD1: Decided (architect batch3-md1, 2026-10-28): (c).**

## Per item: what changed, where
- **I-1** (reviewer's fix text verbatim, "once the addresses are taken, keep none of these with this kit's seeds except each device record this kit kept before this run: keep it as before, for the next `mr address`, `mr verify` and `mr member` run"):
  - spec §5d AT4, the text; the AT4 note's passphrase-clause span, whose end anchor moves to "`mr member` run," (the old "once the addresses are taken," now falls mid-sentence); the AT4 rationale gains "review r1 I-1: the last instruction keeps those records …";
  - §13 item (4) gains "The kept records stay kept (review r1 I-1)"; *Tests that change*: `S2_AT4` "its last instruction included";
  - errata E61 item 3; TRACE `b3_at4_kept_record_text` (span to "`mr member` run,", pins "except each device record this kit kept before this run", lacks the old text, RED holds it); WORDING_REVIEW B3-W2 (extended to the last instruction).
  - Build impact (3) is unchanged: it names no text, and points at "§5d AT4's new passphrase clause", whose span now ends with the new sentence.
  - **Discard check:** AT4 and AT5 whole, and every line this PR adds, grepped for keep none / discard / destroy / wipe / delete / throw / never keep / not keep / away from / erase / forget. The only discard instruction is I-1's own sentence. "keep away from seed B" is an extra plate's label, not a device record. No STOP.
  - **fj3 hashes re-measured** (reviewer's follow-on). On a scratch simulation at `7d86f073` (§5d's AT4 and AT5 text written into `chain_text.rs`, `at5(fp_seats)`, both templates byte-identical to the spec's by script):
    - before I-1: the four §13 "new" hashes, exactly (`run/a` b632f93a…, `run/ah` 6ba34380…, `run/s` d487f9fa…, `run/s0` 73bf2c0b…); `fj1_add_at5_text` and `fj1_succ_at4_at5` pass with §13's arguments;
    - with I-1: all 43 hashes identical. The hashed text is the kits' notes, and each of the four holds 1 AT5 line and 0 AT4 lines (counted). So §13 keeps the values and gains a note.
- **B3-MD1 (c)** (architect's fold text verbatim):
  - §7 `--network` *The tip in a rerun*, the five edits;
  - §13 B3-MD1 (c) and its Decided line; Build impact (6) and (8);
  - *Tests that change*: `jf8_pr63_9a_export_reruns_once_on_stderr_and_keeps_the_tail_on_stdout` (its `RERUN_TEST` in the stderr warning and the stdout seat line gains the tip clause), moved off the Unchanged list;
  - errata E61 item 6 (Decided line);
  - TRACE: fixture **AX** and row `b3_rerun_tip_export_runs` (Gate B3-MD1); `scripts/trace-runs-rows.txt` "printed"; one owed "test not found" line in `scripts/trace-runs-allowlist.txt`'s `mr-batch-3-runs-owed` block;
  - FOLLOWUPS: `mr-batch-3-spec-must-decides` "decided (c), architect batch3-md1" with Status `closed` (its only item); `mr-batch-3-build-impact` (6) "and in `export` given `--height`" and (9) 17 rows; `mr-batch-3-runs-owed` (16) (P).
  - WORDING_REVIEW: no new line. `export`'s tip forms are B3-W7 to B3-W11's texts ("a verb that names the tip").
- **M-1..M-3:** not fixed. Filed in new FOLLOWUPS `mr-batch-3-spec-r1-deferred-minors`, titles quoted from the report (checked by script, 3/3), `deferred-minor`, owning phase "mr-batch-3 build (re-grade if touched)".

## Rulings vs spec (routine calls; none changes a product decision)
1. §7 edit 1 inserts ", and in `export` … `--time`," after "and `current`". Its trailing comma merges with the existing ", every", giving one comma, not two.
2. The architect's row says "the "epochs 0 … 4" line above" and "the impossible-tip warning and the "epochs 0 … 0" line". These are written out from the architect's own measured lines. RED and (ii) were re-measured at `7d86f073` on AX: identical, the "epochs" lines on stdout.
3. The row's `<XP0>`/`<XP1>` (the architect's names) would collide with TRACE's existing fixture XP0 (CO's plate). AX's entry defines them for that row as the plates of AX's "extra plate for seat @0:" and "@1:" lines (measured: two such lines).
4. Consistency text that neither report names, each forced by the decided texts:
   - §13 Must-decide intro: "decided by the architect …, and the spec written to that decision";
   - *Tests that change* intro: 5 → 4 artifact failures, plus jf8_pr63_9a as a real change (B3-MD1 (c); the architect's 4,338-test simulation);
   - `pr54_…` kept in Unchanged as "`export` with `--epochs`" (measured: its run passes `--epochs 0..0`, no `--height`);
   - §13 row counts 16 → 17 and printed rows 15 → 16.
5. Not edited, being batch 2's: WORDING_REVIEW B2-W6 and TRACE `p13s_at4_text` (B2), which quote the old sentence or end their span at "once the addresses are taken,". That anchor still occurs once in the new text, and `S2_AT4` is in *Tests that change*.

## Gate (each run once; full output in `7dcbbedb`'s message)
- `trace-quote-check.py`: 4271 rows, 3648 quote spec text; 191 pieces, 0 new; 0 stale; 0 unparsed. No row stranded, so no `--write-allowlist`.
- `test_trace_quote_check.py`: Ran 22, OK.
- `trace-runs-check.py`: 812 printed, 17 test not found, 630 misses, 0 new, 0 stale, 0 not listed, 0 unparsed.
- `cargo nextest run --locked --no-fail-fast`: 4336 run, 4336 passed, 34 skipped. No failure, and no spec-reading test red.
- Transcription check (`fold_check.py 7d86f073 HEAD`):
  - I-1: 11/11 sites at their count (the fix text once each in the AT4 quote, the spec, E61 and B3-W2; the old anchor 0);
  - B3-MD1: 25/25 (§7 ×5 and the old text 0; §13 (c) and Decided; E61; Build impact (6) and (8); Tests that change ×2; counts ×2; TRACE row, quote, AX; rows; allowlist; FOLLOWUPS ×4; must-decides `closed`);
  - Minors: 4/4.
  - Files touched: 7, none outside the named set. RESULT: PASS.

## STOPs
None. Every quoted anchor occurred exactly once (whitespace-normalized), and no fix contradicted unnamed spec text in a product point.

## Not covered
- `export`'s tip-form text (row (i) GREEN) is the architect's simulation, not re-simulated; only the RED and (ii) were re-measured.
- The AT4/AT5 simulation ran only `fj3_kit_outputs_gain_only_j3_lines`, `fj1_add_at5_text` and `fj1_succ_at4_at5`.
- §13's Status line is not updated. The toolkit manual is the build's.
- M-1's AT4 fix point was not re-graded: that is the next review's job.
- Scratch (worktree `/scratch/cache/batch3-fold-r1/wt`, its dir) removed with `git worktree remove --force` and `rm -r --`. The shared target was kept.
