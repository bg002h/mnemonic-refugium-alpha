fold r2: r2 I-1 folded; M-1..M-3 and N-1..N-4 filed; 0 STOP

# mr-batch-3 slim plan, fold r2 (plan PR #120, `plan/batch-3`, `fdd5c3cb` → fold `e81cf457`)

Author: Opus, xhigh, 2026-10-29. Brief: the coordinator's fold-r2 message. Input: review r2 `design/agent-reports/batch-3-plan-r2.md` (persisted `fdd5c3cb`; 0C/1I/3M/4N). This is the fold's own record, not a review.

## I-1: the gate's exit after GREEN 6c
- **The fix.** Plan §4 L173-174 now holds r2's fix text verbatim (checked whitespace-normalised against the report): "The gate exits 3 (…) after GREENs 1 to 6b, and 0 after GREEN 6c, after step 7's run and after step 8: …".
- **Confirmed against the script, no STOP.** `plan-gate-batch-3.sh` records OWED in two places only:
  - step 3 (L153-154): `record OWED 3 "…MISSING…"` while a row is missing;
  - step 10 (L199-202): `record OWED 10` while a `"test not found: b3_` line or a B3 quote entry is left.
- **What makes it 0.** `record()` (L86-89) counts `fails` and `oweds`, and L369-371 read:
  - `if [ $fails -gt 0 ]; then … exit 1; fi`
  - `if [ $oweds -gt 0 ]; then echo "RESULT: OWED …"; exit 3; fi`
  - `echo "RESULT: PASS"; exit 0`
- The header's L57 says the same. RED 6c writes the last of the 25 rows and drops the last owed line (D4), so nothing is owed after GREEN 6c.
- **The same rule elsewhere in the plan**, from a grep for exit codes, OWED, MISSING and "only owed":
  - **Step 0** (L187): it said "every new row MISSING, every other check PASS", but step 10 is OWED there too (measured at fold r1: 16 owed lines, 2 quote entries). It now reads "step 3 OWED (every new row MISSING) and step 10 OWED (…), every other step PASS".
  - **Already agree:** step 8 ("The gate exits 0"), §8 L815 ("Exit 0: all PASS; 3: only OWED; 1: any FAIL"), L700 ("MISSING until their RED commit") and §9 bullet 1. Bullet 1 no longer triggers, since §4 matches the script.
  - **Step 7** states no exit code, so it is unchanged.

## r2's Minors and Nits
- Not fixed. They are filed as FOLLOWUPS `mr-batch-3-plan-r2-deferred-minors` (`deferred-minor`, owning phase "mr-batch-3 build"), with their titles quoted: M-1, M-2, M-3, N-1, N-2 [fold], N-3 and N-4.
- The entry is also in the plan's §3 "not this build" table, after the r1 entry.

## Checks (on the fold's tree)
- `trace-runs-check.py`: exit 0, "630 misses: 0 new, 630 allowlisted; 0 stale allowlist entries; … 0 unparsed".
- `trace-quote-check.py`: exit 0, "189 rows with a quote the spec does not hold (191 pieces: 0 new, 191 allowlisted); 0 stale allowlist entries; 0 unparsed".
- Gate `GATE_STEPS=11,12` (static, no build): PASS 11 (146 entries) and PASS 12 (17 TRACE B3 rows; 87 «…» quotes, 87 found).
- No full gate run: the fold changes no row, script or allowlist. `git diff fdd5c3cb..e81cf457 --stat` touches only the plan and FOLLOWUPS.
