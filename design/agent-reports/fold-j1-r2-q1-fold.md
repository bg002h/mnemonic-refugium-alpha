# Fold J1 r2, J1-OPEN-R2 Q1: fold report

Worktree `/scratch/code/shibboleth/mr-fold-j1`, branch `spec/fold-j1`,
base `9040d26d`, fold commit `12026878`. Source: the owner-approved
architect answer, `design/agent-reports/fold-j1-r2-q1-architect-fable.md`
(its TRACE replacement text and MD-Q1). Stops: 0.

## What changed and where

- **SPEC AT12** (`design/SPEC_refugium_mr1.md` L20643-20645): "in ascending
  seat order:" is now "in ascending seat order, and within a seat in the
  order the cards were given (the positional card first):", as MD-Q1's
  text gives it.
- **SPEC Build impact** (J1 status entry, L9814-9818): new item (32), the
  order rule, rows `fj1_at12_seat_lines_card_order` and
  `fj1_add_order_commands_run`.
- **TRACE `fj1_add_order_commands_run`** (`design/TRACE_mr_v0_1.md` L6272):
  the architect's replacement Expected text, with the
  `<!-- J1-OPEN-R2 Q1 -->` marker and r2 I-4's "no AT12 line naming <dA>"
  clause removed. As the architect said to do once MD-Q1 was taken, I
  dropped ", except that the two seat @0 lines may come in either order"
  and swapped the two @0 lines.
- **TRACE new row `fj1_at12_seat_lines_card_order`** (L6233, right after
  `fj1_verify_at12_no_seat_lines_without_keys`): it quotes the new
  sentence and runs Carol's run (fixtures N and A, Carol's kit). Among the
  "still live on card" lines, line 1 is the @0 <dA> line, line 2 is the
  @0 <dN> line, and both come before the @1 line.
- **FOLLOWUPS `mr-fold-j1-build`**: the Surfaced line now names (32), and
  item (32) is added as `owed-to-build`.
- No existing TRACE quote was stranded: the quote check shows 0 new
  misses. No allowlist entry was added.

## The @0 order, and why

The run is `mr verify A --network testnet --card N ...`. A is the
positional card and N is given by `--card`, so the cards were given in
the order A, then N. Under the new AT12 rule, seat @0's lines therefore
come in this order:

1. "seat @0 (letter B): still live on card <dA>, in shape 0"
2. "seat @0 (letter B): still live on card <dN>, in shapes 0 and 1"

Seats @1 (<dN>), @2 (<dN>) and @3 (<dA>) follow in ascending seat order.
This is also the order the architect named (L148-150 of its report).

## Gate

```
$ python3 scripts/trace-quote-check.py
3854 rows with a Quote column: 3233 quote spec text, 621 cite none; 192 rows with a quote the spec does not hold (194 pieces: 0 new, 194 allowlisted); 0 stale allowlist entries; 0 unparsed
(exit 0)
$ grep -c J1-OPEN design/SPEC_refugium_mr1.md   -> 0
$ grep -c J1-OPEN design/TRACE_mr_v0_1.md       -> 0
$ cargo build --locked
    Finished `dev` profile [optimized + debuginfo] target(s) in 2.22s
```

## Wordings for owner approval (my own words)

- Build impact (32): "AT12's seat lines for one seat in the order the
  cards were given, the positional card first (review r2 I-4, architect
  Q1, MD-Q1; mr-cli `verify`); rows `fj1_at12_seat_lines_card_order`,
  `fj1_add_order_commands_run`". The FOLLOWUPS (32) line says the same.
- The Expected text of row `fj1_at12_seat_lines_card_order` (the
  `(MD-Q1) Carol's run of ...` cell, TRACE L6233). All of its output
  strings come from the architect's list; only the framing is mine.
- The new row cites L20643 (where the sentence starts today). The
  neighbouring AT12 rows cite older line numbers (L20437-20456). The
  checker does not check line numbers.

## Notes (none blocking)

- The architect cites the phrase "<B's @0 and C's @1 plates of N>" at
  "L6274, `fj1_kit_at53_runs`". That row is at L6330 (base), not L6274.
  The phrase is there and the text is unaffected.
- A stronger test would also run the reverse order: `mr verify N --card A`
  would put N's @0 line first. I did not add it, because the brief said
  to draw the row from Carol's run.
