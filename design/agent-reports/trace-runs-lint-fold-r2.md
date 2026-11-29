fold r2: closed 2/3; allowlist 323 -> 323

# Fold r2 of PR #110 (TRACE runs lint): the owner's rulings on fold r1's STOPs

Fold commit `7dbd2a25` on `tools/trace-runs-lint` (from `4d9b3443`). Author: Opus, xhigh. Brief: `coordinator/briefs/trace-runs-lint-fold-r2.md`. No TRACE row and no test under `crates/` changed. Logs, probe copies and tools: `/scratch/cache/trace-runs-fold2-scratch/`.

## Ruling 1 (STOP 1, choice 6): closed

- The header's "Known limits" now names it among the limits that can pass a row wrongly: "a run of any printed command counts for the row, not only a run of the row's own".
- FOLLOWUP `trace-runs-lint-verb-match` (open, owning phase none): a later check that a row quoting exactly one `mr` verb runs a printed command with that verb.

## Ruling 2 (STOP 2, the two shapes): closed

- `KnownLimitTests` in `scripts/test_trace_runs_check.py` adds one fixture per shape. Each asserts that the lint passes the row today, and its docstring says it pins a known limit:
  - `row_limit_helper_given_unticked_text`: `follow("mr verify X")`;
  - `row_limit_concatenated_verb`: `"verify ".to_owned() + …`.
- Each pin can fail. With each shape closed by hand in a scratch copy (a backticked span; `format!("verify {}", …)`), both tests go red.
- FOLLOWUP `trace-runs-lint-known-limit-shapes` (open, owning phase none) names both fixtures and their tests.
- The header names both FOLLOWUPs.

## Ruling 3 (STOP 3, partial-command advice): NOT folded, STOP

Nothing for rule 3 was changed or added. Measured facts:

1. **Rule 3 can only narrow; it cannot remove an entry.** The current script already judges three of the four fixture shapes as runs (`tools/rule3_probe.py`, row quote ``"`verify` says: rerun with `--network signet`"``):
   - printed + named flag: runs;
   - printed + a different flag: runs;
   - printed + named flag + an extra token: runs;
   - a fully typed command with the named flag: runs nothing printed.

   So fixtures 2 and 3 would be RED, and 1 and 4 already pass.
2. **No current partial-advice test runs a printed base command.** Each one types the base itself, which is fixture 4's shape:
   - L4134: `c.args()`;
   - L5302: `args(verb, …)`;
   - L5427: `slip("member", …)`;
   - L6945, L6955, L6958 and L7008: `los_args` + `los`;
   - L10830: `args("verify", …)`.

   So no row "now passes", whatever the scope.
3. **Unsettled case: which rows rule 3 governs.** TRACE marks no row as partial-command advice, and the readings differ materially:
   - (a) **Every printed-command row ("nothing else typed" for all).** 164 of the 217 FLOW sinks have a string literal in their argv or in the value of a variable it names (`tools/typed_lits.py`; a rough count that can include search patterns). Running rows that type text into a printed command include:
     - L5554 and L5555 (`--seeds`);
     - L5766 (fills EPOCH and SLOT; `--lead 30d`);
     - L6963 (`--hot-cold-seed`).

     They would fail, and their entries would be added, which is itself a STOP.
   - (b) **A text test.** The obvious one: the Quote or Rule holds a backticked span starting `--`, and no command and no bare verb (`tools/classify.py`).
     - It takes 39 rows. 18 of them run today and are full commands described by their flags (e.g. L6963, L6981).
     - It misses L4134, L5302 and L10830, because they name a verb bare. They must, to be selected at all: a row whose advice names only `--flag` is not a printed-command row under definition 1.
4. **Sub-cases the ruling leaves open, even with the scope settled:**
   - advice that names alternatives (L4134, L5302: "`--network signet`, `--network testnet` or `--network regtest`"): must the run add one of them, or all?
   - a flag named without the value the CLI needs (L7008 "adding `--root-letters`"; L4134 `--network …`);
   - "in place of" (L6958 replaces `--held none`; it does not append);
   - a flag the row names as wrong (L10830 "never `--network mainnet`").

**For the owner:** decide the scope (a, b, or a marker in TRACE) and the four sub-cases. Since rule 3 removes nothing today, dropping it is also an option.

## Allowlist

`--write-allowlist` rewrote it unchanged: 323 -> 323. Removed: none. Added: none.

## Gate (final head; each run once)

| command | exit | result |
|---|---|---|
| `python3 -I scripts/test_trace_runs_check.py` | 0 | Ran 38 tests, OK |
| `python3 -I scripts/test_trace_quote_check.py` | 0 | Ran 22 tests, OK |
| `python3 -I scripts/trace-quote-check.py` | 0 | 189 pieces: 0 new, 189 allowlisted; 0 stale; 0 unparsed |
| `python3 -I scripts/trace-runs-check.py` | 0 | 423 rows: 100 run, 322 run nothing printed, 1 test not found; 323 misses: 0 new, 323 allowlisted; 0 stale; 0 unparsed |

Review r1's probes, applied from fold r1's patches to copies of this tree (`probes/`):

| probe | exit | named miss |
|---|---|---|
| a2 | 1 | `NEW … L11139 …canonical_strings: runs nothing printed` |
| a3 | 1 | the same |
| d4 | 1 | `UNPARSED` for L1472 and L11147 (one Test cell) |
| d1' | 1 | `UNPARSED` for L11138 and L11147 |
| f2 | 1 | `NEW … L11147 m11_verify_wrong_network_hint` |
