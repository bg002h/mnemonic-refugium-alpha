# Fold J1 r3, J1-OPEN-R3 Q1: the fold (AT10's seat and trigger)

Worktree `mr-fold-j1`, branch `spec/fold-j1`. Base `c50b8726`; fold commit
`339760f4`. Inputs: `fold-j1-r3-q1-consensus-text.md` (`53611758`) and its
ratification `fold-j1-r3-q1-consensus-ratify.md` (`c50b8726`), approved by
the owner. Stops (`J1-OPEN-R3 Qn`): **0**.

## Changes and their locations (at `339760f4`)

| Where | Change |
| --- | --- |
| SPEC L20562-20577 (§5d, the stub check across a chain) | The AT10 clause, replaced whole by consensus §1 |
| SPEC L9679-9682 | Build impact (3), replaced whole by consensus §2 |
| TRACE L6232 | `fj1_stub_at10_then_runs`, replaced by consensus §3's first row (the `<!-- J1-OPEN-R3 Q1 … -->` marker removed) |
| TRACE L6233 | New row `fj1_stub_at10_card_not_parent` with fixture R5, consensus §3's second row, with the ratify's erratum |
| FOLLOWUPS `mr-fold-j1-build` | Surfaced: "(3) extended by the r3 Q1 fold"; item (3) now carries the AT10 addition and names both `fj1_stub_at10_*` rows |
| FOLLOWUPS `mr-fold-j1-spec-r1-deferred-minors` | M-13: first half closed by this fold (consensus `53611758`, ratified `c50b8726`); second half (AT10's policy in `export` and `member --for-spend`) stays open as `deferred-minor`. Status notes the partial closure |
| FOLLOWUPS `mr-fold-j1-spec-r3-deferred-minors` | The ratify's three Nits, filed as Q1R N-1, Q1R N-2 and Q1R N-3 (status `deferred-minor`; Q1R N-3 is done by the M-13 line above) |

## Byte identity

- The writer's scratch files `new_clause.txt`, `new_bi.txt` and `new_rows.txt` are
  byte-identical to the report's three code blocks (Python comparison).
- My edit extracted the blocks from the report itself, not from the scratch
  files, and asserted that each old text occurs once. After the commit:
  consensus §1's block occurs once in SPEC; §2's block occurs once in SPEC;
  §3's first row occurs once in TRACE, verbatim; and §3's two rows with the
  erratum occur once (0 times without it).
- `diff` of the committed SPEC against the writer's scratch SPEC shows no
  difference. The committed TRACE differs from the writer's scratch TRACE
  only in row L6233's erratum sentence.
- **Erratum (the only departure)** in `fj1_stub_at10_card_not_parent`:
  "…is <N0>, <N1> or <A0>." became "…is <N0> or <N1>, and asserts nothing
  about <A0> (R5's two templates and A's are one 2-of-2 once §3 numbers local
  `@j` by first occurrence, so the three shapes print one stub; what the row
  needs is that N's plates carry no stub of A's or R5's)." This is the
  ratify's replacement, verbatim.

## Gate outputs (run once at the fold, captured to a file)

```
$ python3 -I scripts/trace-quote-check.py
3856 rows with a Quote column: 3235 quote spec text, 621 cite none; 192 rows with a quote the spec does not hold (194 pieces: 0 new, 194 allowlisted); 0 stale allowlist entries; 0 unparsed
exit 0
$ grep -c J1-OPEN design/SPEC_refugium_mr1.md design/TRACE_mr_v0_1.md
design/TRACE_mr_v0_1.md:0
design/SPEC_refugium_mr1.md:0
$ git diff --quiet -- scripts/trace-quote-allowlist.txt
allowlist unchanged
$ cargo build --locked
    Finished `dev` profile [optimized + debuginfo] target(s) in 0.04s
exit 0
```

The row count is 3856, as the ratify expected. There are 0 new misses and
0 stale entries, and no allowlist entry was added.

Flags in R5's `create` and the new rows, checked against
`cargo run --locked -q -p mr-cli -- <sub> --help`:
- **`create`:** it has `--network`, `--room`, `--shapes`, `--keys`,
  `--no-other-cards-on-these-paths`, `--height` and `--time`. It lacks
  `--supersedes` and `--no-other-addenda`, which are J1 flags the spec
  defines (67 and 11 mentions) and Build impact (10) and (11) owe.
- **`verify`:** it has `--network` and `--keys`. It lacks `--card`, which
  Build impact (4) owes.
- **Shapes file:** the `slots none` value is accepted at
  `crates/mr-cli/src/create/shapes.rs:139`.

R5 can be run exactly as far as R's and R4's can, which matches the ratify's point 3.

## Notes of my own (no choice of substance)

- **M-13 cites the inputs, not the fold commit.** A commit cannot cite its
  own hash, so M-13 cites this report and the consensus and ratify commits.
  The fold commit is `339760f4`.
- **I extended the FOLLOWUPS line for Build impact (3).** The consensus
  text said that line "needs no change". The brief told me to extend it, and
  I did.
- **Q1R N-2 is filed, not applied.** The first row's line column stays
  "L20389", because the row was applied verbatim. The quoted AT10 text now
  begins at SPEC L20566.

## Wordings for owner approval

1. **The AT10 clause** (SPEC L20562-20577), consensus §1 verbatim. Its
   trigger wording is "A run on an addendum without its parent card among
   the cards given (the base card whose set id is the addendum's
   `parent_set_id`: no `--card`, or `--card` with only other cards of the
   chain, such as the parent's successor) is refused, exit 1 (**AT10**),
   when a plate at a seat's path fails the stub check". The seat it names
   is "<i> the lowest card seat of the addendum whose plate fails the stub
   check, in one line however many seats' plates fail and whatever order
   the plates are given in". The clause also adds "With the parent card
   given, a plate that fails the stub check meets §2's stub check, not
   AT10."
2. **Build impact (3)**, consensus §2 verbatim.
3. **My own wordings**, in FOLLOWUPS only:
   - the M-13 closure line;
   - the extended `mr-fold-j1-build` (3) line: "(review r3 Q1 consensus,
     AT10's seat and trigger) mr-codec: the stub check across a chain and
     AT10, which fires only without the addendum's parent card among the
     cards given and names the lowest card seat whose plate fails the stub
     check, in one line, whatever the order of `--keys`; rows `fj1_stub_*`
     (with `fj1_stub_at10_then_runs` and `fj1_stub_at10_card_not_parent`)";
   - the three Q1R Nit lines.
