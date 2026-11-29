# Fold J1 build: whole-diff r2 I-1 fix

Authority: `design/agent-reports/whole-diff-mr-fold-j1-r2.md`, I-1, Fix steps
1-4; Brian's ruling 2026-10-16 (adopt the text now as a build reading; the
spec's text is not edited). Implementer: Sonnet at high effort. Base head
`a31a8906`; fix `92be20a0`; FOLLOWUPS `910ca937`. Toolkit (PR 107) unchanged:
45-mr.md does not quote the refusal (grep for "one key on two cards",
"bump the colliding", "collides with": only two prose mentions at L4420 and
L4447, neither the refusal), so no lockstep edit and no `make audit`.

## Steps

| Step | Commit | Change |
|---|---|---|
| 1 | `92be20a0` | `sibling::NewSeat::card_seat: u8`, set from the enumerate index before the used-seats filter (create.rs); `collision()`, the more-hits suffix and the hot-seat test use it. |
| 2 | `92be20a0` | `collision_check` and `collision` take `Option<sibling::RunKind>` (`Addendum { new }` with `ChainRun::changed`, `Successor`) in place of `supersedes: bool`. |
| 3 | `92be20a0` | The addendum text of the report's step 3, only the matching clause. Clause test: the card seat is in `ChainRun::changed` (a seat this run adds) = "new seat"; otherwise "seat of the parent card". Successor and first-card texts are unchanged byte for byte. |
| 4 | `92be20a0` | TRACE legs on the existing rows `fj1_add_sibling_exemption` (parent seat, new seat, card seat, each remedy run as printed) and `fj1_succ_sibling_exemption` (successor text names card seats). No new row, so no new spec quote. |
| FOLLOWUPS | `910ca937` | `mr-fold-j1-r1-sibling-collision-successor-wording` stays `spec-must-decide` and records the addendum form's exact text as the r2 build reading; M-1..M-6, N-1, N-2 filed (M-5 `resolved 92be20a0`), plus one extra entry (below). Spec not edited. |

## Test legs (all in `fj1_add_sibling_exemption` / `fj1_succ_sibling_exemption`)

Expected lines are `format!`ed with the set ids of the fixtures the test
makes; each line was checked against a run's output (RED output below is the
run's, GREEN lines equal it).

- (a) parent seat: Y = set on seed B at seat @0's path. A + `--sibling Y`:
  exit 1, exact line "…seat @0 collides with set <idY>'s seat @0 (…): one key
  on two cards; an addendum cannot change a seat's round: for a seat of the
  parent card, give it a new round on a successor of the live card (`mr create
  --supersedes <live card> --replace @0`, §5d), then make this addendum on that
  successor". `--round @0=1` and `--replace @0` added: exit 2 (clap). Remedy run
  as printed: S0 = `--supersedes N --no-other-addenda --replace @0 --word1
  @0=<B word 1> --keys B0r1 C1r0 F2r0`, exit 0; then A's command on S0 with
  `--sibling Y` and B0r1: exit 0.
- (b) new seat: Y2 = key of seed G at seat @3's path, letter typed H
  (`--accept-typed-letter @3`; with the letter G a sibling hits AT15 before the
  collision check). A + `--sibling Y2`: exit 1, exact line with "for a new seat,
  give it another seed (`--word1 @3=WORD1`), or, for a move, every seat's
  (§4)". Remedy as printed (seed I for seat @3): exit 0.
- (c) card seat: the line starts "mr: this card's seat @3 collides with set
  <idY2>'s seat @3 (" and the stderr lacks "seat @1".
- succ: Y3 (key of seed H at seat @2's round-1 path, letter typed K, seat @0
  seed P): S + `--sibling Y3`: exit 1, "…seat @2 collides with set <idY3>'s seat
  @2 (…): one key on two cards; bump the colliding seats' rounds (`--replace
  @<j>`, §3), or, for a move, every seat's (§4)". A successor's used seats are
  contiguous from @0 (chainrun.rs:855-857 refuses a gap), so its index always
  equals its card seat; the leg is a guard, green before and after.

## RED on `a31a8906` (temporary shim tests calling each leg; shims removed)

`cargo nextest run --locked -p mr-cli --no-fail-fast -E 'test(/fj1_add::red_leg/)'`:
5 run, 2 passed, 3 failed.

- (a) FAIL: no line "mr: this card's seat @0 collides with … for a seat of the
  parent card …"; stderr was "…one key on two cards; bump the colliding seats'
  rounds (`--round @j=R`, §3), or, for a move, every seat's (§4)".
- (b) FAIL: no line "mr: this card's seat @3 collides with …"; stderr was "mr:
  this card's seat @1 collides with set 876c8c86…'s seat @3 (…): … bump the
  colliding seats' rounds (`--round @j=R`, §3) …".
- (c) FAIL: no line starting "mr: this card's seat @3 collides with set …'s
  seat @3 ("; stderr said "seat @1".
- (a-run) and (b-run) PASS on `a31a8906`: the printed remedies are valid
  commands; what the fix changes is that they are now what is printed. The
  texts are the failing assertions.

## GREEN on `92be20a0`

The same five legs and both real rows pass (7 of 7, then each row alone).

## Gate (head `910ca937`, pinned Rust 1.85.0 first on PATH, `--locked`)

- `cargo nextest run --locked`: 3932 run, 3932 passed, 34 skipped.
- `cargo test --locked --doc`: ok (1 passed).
- `cargo fmt --check`: ok. `cargo clippy --locked --all-targets -- -D warnings`: ok.
- `bash ci/repro/vendor-freshness.sh`: OK.
- `python3 scripts/trace-quote-check.py`: 0 new, 0 stale, 0 unparsed; `python3 scripts/test_trace_quote_check.py`: 22 tests OK.
- Touched TRACE rows by exact name: `fj1_add_sibling_exemption`, `fj1_succ_sibling_exemption`: 2 of 2 rows matched, 2 passed.
- Toolkit `make audit`: not run (toolkit unchanged).

## Build readings and observations for the controller

1. The brief and report say the new-seat clause prints when `<i>` "is not a
   seat of the parent card". I used "the run adds the seat" (`ChainRun::changed`)
   as the test. They agree for A on N. They differ for A2 (`--addendum-to N
   --card A`, n_new 0): its seat @3 belongs to a card chained to the parent, and
   `--word1 @3=` on it would not apply, so it gets the parent-seat clause
   (successor of the live card). Not run for A2.
2. `<live card>` prints literally, as the report's text has it.
3. Fixing "everywhere `collision()` and the more-hits suffix print a seat"
   leaves two other prints on the filtered index (`collision_check`'s
   undecidable-seat refusal, `letter_reuse`'s "the seed of seat @i"), and the
   suffix text "bump each colliding seat's round" on addendum and successor
   runs. Outside the report's steps; filed as
   `mr-fold-j1-r2-i1-other-filtered-index-prints` (`deferred-minor`).
4. The successor text still prints `--replace @<j>` (r2 M-2, filed, not fixed).
