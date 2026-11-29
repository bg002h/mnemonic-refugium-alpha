# Author report: FIX xr capacity lever (mr-11)

Document: `design/FIX_xr_capacity_lever.md`. Gate: `scripts/xr-capacity-lever-fix-gate.sh`.
Base d83ec24cd256a23e2faf711d36a1a348ea6425d2 (origin/master unchanged at the end).
The code, rows and texts blocks are the architect's `code.diff`, `rows.rs.diff` and
`texts.diff` byte for byte (checked with `cmp` against the gate's extraction).

## Runs (pasted in the document, section 10)
- RED (rows applied, no code): `m13b_upgrade_capacity_lever_withheld_where_rule_refusal_follows`:
  `1 test run: 0 passed, 1 failed`; prints `unexpected "--no-fingerprints`" in:` and the
  capacity refusal ending "with `--no-fingerprints`" (m13b_upgrade_kits.rs:601:5).
  Guard row `..._where_shared_letter_refusal_follows`: passes on the base, as the architect said.
- GREEN (code and texts applied): both rows `1 passed`; trace-quote-check "0 new, 193
  allowlisted; 0 stale"; trace-runs-check "0 new, 630 allowlisted; 0 stale".
- Whole suite under the fix, once: `4709 tests run: 4709 passed, 34 skipped`. No test fails,
  so section 6 (tests that change) is empty. fmt exit 0, clippy `-D warnings` exit 0.
- Self-test: red on a broken expected line: gate FAIL as required.
- `ci/code-docs-check.sh`: ok; no exemption entry needed.

## The two added rows (brief item 2): neither built
- (a) hot `upgrade` variant: a 16-seat template uses all 16 letters, and `--hot-child` needs a
  parent letter and a child letter besides (17). Probe 1 (parent sharing seat @1's letter):
  the flag run reached the rule refusal but the run without the flag stopped at "seeds of
  letter B are told apart only by fingerprint, and the hot entry names its parent by letter".
  Probe 2 (seats @14, @15 one seed): both runs stop at "record 14 and record 15 carry the same
  key". Missing: a 15-seat over-capacity template and rows file (`big`, `big_rows` are 16-wide).
  Log of probe 2: `/scratch/cache/mr-fix-capacity-hot-probe-samekey.log` (probe 1 was
  printed to the console only and is quoted in the document).
- (b) AT30 capacity row: a carry-over successor refuses `--slots`; a 3-seat chain fixture
  cannot go over 2,880 bytes. Missing: a 16-seat `--room 16 --shapes` successor fixture
  (a 16-seat first card is available: `Cr::new(&big(16))` with 29 rows exits 0).
- Both left as open points P-1 and P-2; planted faults P9, P10 are listed as caught by no row.

## Open points and STOPs
- P-1, P-2 above (a fixture each, new kinds: the reviewer decides).
- P-3: FOLLOWUPS `xr-nofp-one-letter-upgrade-lever-row` names a line this fix deletes;
  the fault is now caught by the Q2/S2 plants' rows. Not edited; the coordinator decides.
- Manual: `grep` at toolkit origin/master 7c3c640e finds neither phrase; no manual delta.
- No STOP on the product: nothing the architect's report left undecided was chosen.
- Plants Q1-Q6, S1, S2 are pasted from the architect's logs, not rerun.

Counts: 0 Critical; 0 Important; 0 Minor; 3 open points (P-1, P-2, P-3); 0 STOPs.
