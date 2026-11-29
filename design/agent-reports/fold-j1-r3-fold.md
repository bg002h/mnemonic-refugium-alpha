# Fold J1 spec, review r3 fold (I-1 to I-6)

Author: the r3 fold author (Opus, high effort). Branch `spec/fold-j1`,
base `726c628e`. Source: `design/agent-reports/fold-j1-spec-r3.md`
(0C/6I/5M/1N). Owner approvals: I-1, I-3 to I-6 as r3's fix texts; I-2
"give every seat's key" (r3's recommended TRACE-only fix, no rule
change; the alternative not applied).

Commits: `44a628b2` (SPEC, TRACE, Build-impact FOLLOWUPS lines, gate in
the message), `098f64e7` (FOLLOWUPS `mr-fold-j1-spec-r3-deferred-minors`),
and this report. Line numbers below are at `44a628b2`.

## Per item

| item | changed locations |
|---|---|
| I-1 | TRACE fixtures L6163-6172 (new bullet: B-plate, C-plate, F-plate, H-plate, G-plate, `<H ms1>`); L6224 `fj1_read_retired_handout_refused_then_runs` (first run `--keys B-plate C-plate F-plate`, second `--keys B-plate C-plate H-plate`); L6225 `fj1_read_retired_for_spend_not_refused` (`--keys B-plate C-plate F-plate`) |
| I-2 | TRACE L6231 `fj1_stub_plate_passes_across_chain`; L6232 `fj1_stub_at10_then_runs` (both runs; stop Q1); L6287 `fj1_add_seat_check_wallet_half` (verify run with four keys, the "need no key" clause removed, the `--for-spend` run's two plates written out); L6249 `fj1_gate_missing_refused` (`--keys B-plate C-plate F-plate G-plate`); L6250 `fj1_gate_wrong_value_refused` (the N run written out) |
| I-3 | TRACE L6278 `fj1_add_at5_runs` and L6280 `fj1_add_at5_passphrase_route` ("stderr begins" to "stderr holds"); L6249 `fj1_gate_missing_refused` (stderr exactly two lines: AT2, then "mr: " and AT3) |
| I-4 | SPEC AT53 L21043-21052 (`--seeds THEIR_SEEDS`, THEIR_SEEDS gloss, "leaving `--keys` out when there is none"); helper clause L21063-21064; co-signer page L21091-21100; Build impact (20) L9765-9767. TRACE L6342 `fj1_kit_at53_runs` (S case: seeds, keys, the four seat lines, the H-left-out run; addendum case: placeholder renamed THEIR_SEEDS); L6241 `fj1_verify_at12_replaced` (seeds `"<F words>" "<H ms1>"`, H-plate dropped). FOLLOWUPS `mr-fold-j1-build` (20) |
| I-5 | SPEC AT12 L20646-20650 (order sentence); Build impact (32) L9816-9821 (text and rows `fj1_at12_replaced_after_still_live`, `fj1_verify_at12_replaced`). TRACE L6241 (four lines in order); L6243 `fj1_at12_seat_lines_card_order` (stranded quote replaced: "within a seat, the \"still live\" lines first, …", L20647); new row L6244 `fj1_at12_replaced_after_still_live` (`mr verify N --network testnet --card S`, same inputs, same four lines). FOLLOWUPS `mr-fold-j1-build` (32) and its Surfaced line |
| I-6 | TRACE L6239 `fj1_verify_at12_link_line_addendum` (exactly one link line; no line names <dSA>) |

## Derivation table

Every exit code, stdout or stderr pin in a changed TRACE row, and its
producing text. SPEC lines at `44a628b2`.

| row | pin | producing text |
|---|---|---|
| L6224 run 1 (+ `member` hand-out) | exit 1, AT6 text | SPEC L20464-20468 *Hand-out on a retired card*: "`member` and `address` in their hand-out forms refuse, exit 1, a positional card that is retired: "card <d> is retired: successor <d'> replaces it; take addresses from the successor …"" (N retired: L20424 "The **live base card** is the base card given that no given successor names") |
| L6224 run 2 | exit 0, an address line | SPEC L20707-20710 (AT3 gate passes: "unless given `--kits-updated <d>`, where <d> equals the positional card's digest"); SPEC L10414 and L16877 (records only confirm in `address`; plates are keys), code `plates.rs:77-81` (`records_are_keys` false for Address); S's stubs are N's (TRACE fixture "S's … shapes print N's … stubs again"), so B-plate and C-plate seat S's @0 and @1; every seat keyed, so `missing()` (`seating.rs:546-552`, `1348-1356`) is empty |
| L6225 | exit 0, policy printed, no AT6 | SPEC L20729-20730: "The gate, and the retired-card refusal (AT6), never apply to `member --for-spend`"; plates as keys (`plates.rs:77-81`, `error.rs:1815-1816` fires only for records) |
| L6231 | exit 0, no stub refusal | SPEC L20556-20557: "the stub check passes a plate when it carries any stub of any shape of any card given" (N given); every card seat of A keyed (SPEC L20662-20664 "today's checks (…, the "no seed and no plate given" check) on the positional card"; `seating.rs:1348-1356`) |
| L6232 run 1 | exit 1, "mr: seat @0's plate carries no stub of this addendum's shapes: …" | SPEC L20562-20564 (AT10, exit 1, the text); "mr: " prefix `crates/mr-cli/src/main.rs:401`. **Seat @0 named: no producing line** (stop Q1) |
| L6232 run 2 | exit 0 | as L6231 |
| L6287 | A's @0 and @3 values equal the sheets'; no "no seat check printed" line; exit 0 with values | SPEC L19946-19947 "a seat no shape of the card uses is not a seat of the check"; SPEC L6689 ("a run with a seat that has no key prints the "no seat check printed" line": every seat keyed here) |
| L6287 `--for-spend` run | exit 0 | code `seating.rs:1407-1440` `filled_shape_descriptor` (`--for-spend` seats the shape's seats only); SPEC L20729-20730 (no gate for `--for-spend`) |
| L6249 (+ `member` hand-out) | exit 1; stderr line 1 AT2 (15 slots, set <idN>) | SPEC L20375-20387 (AT2 when the positional card is an addendum; "`member`, `address`, `current` and `export` print it on stderr, before any other line"; <parent set id> = A's `parent_set_id` = idN); L20369-20371 chain room = S_total − (σ_base + Σ S_k) = 18 − (2 + 1) = 15 (TRACE fixture: N S_total 18; A σ_base 2, one shape) |
| L6249 | stderr line 2 "mr: " + AT3 with <dA> | SPEC L20707-20718 (AT3, exit 1, "every member of an addendum or a successor unless given `--kits-updated <d>`"); `main.rs:401` ("mr: {}") |
| L6250 first part | exit 1, AT3 with <dA> | SPEC L20719-20720 "The same text refuses a value other than <d>, on any card" |
| L6250 N run, `<dA>` | exit 1, AT3 with <dN> | SPEC L20719-20721 "(a first card needs none, but one given must be its digest)" |
| L6250 N run, `<dN>` | exit 0 | the same lines (the value is N's digest); N's three seats keyed (`seating.rs:1348-1356`) |
| L6278 | exit 1, stderr holds "mr: record 1: `member --for-spend` takes mk1 plates as keys" | SPEC L10414 ("accepted only by `create`, `upgrade` and `verify` as keys"); code `plates.rs:77-81`, `error.rs:1815-1816` (`RecordNotAKey` text); "holds", not "begins": SPEC L20387 (AT2 first on stderr; A's chain room 15 > 0) |
| L6280 | the same pin | the same lines |
| L6342 S case | exit 0; link line; four seat lines in order | AT12 SPEC L20633 (link line), L20642-20645 (a seed fills a seat by letter; a plate by path and stub), L20646-20650 (order: still live first in card order, then replaced), L20651-20656 ("still live on card <d live>, in shapes <list>", "in shape <k>" when one does: S's shape 0 alone uses @2), L20657-20660 (replaced: <d live> the live base card S, <d old> N); exit 0: L20662-20666 (F fills only N's @2: "neither refused nor named by today's lines") |
| L6342 H left out | exit 1, stderr holds "seat @2, letter H: no seed and no plate given" | SPEC L20662-20666 (today's check on the positional card S; F not named); code `error.rs:4895-4926` `seat_missing_text` (notes empty: lead "no seed and no plate given", "seat @{seat}, letter {letter}: …") |
| L6342 addendum case | unchanged pins | (placeholder renamed only) |
| L6241 | exit 0; the four lines in order; F not refused | as L6342 S case |
| L6244 (new) | exit 0; the same four lines in the same order | SPEC L20646-20650 (only S is live, so the still-live lines' card order is S's alone; one replaced line); L20657-20660 (<d live> S, <d old> N, whichever card is positional); exit 0: N positional, B-plate, C-plate and F fill N's seats (`seating.rs:1348-1356`), H fills only S's @2 (L20662-20666); AT6 is `member`/`address` only (L20464-20466) |
| L6239 | exactly one link line, the A–N text; none names <dSA> | SPEC L20633 "one link line per link among the cards given"; L20402-20406 ("A successor links to the given card whose digest is its `pred_digest`" (N not given, so SA has no link); "an addendum links to … a given successor whose `pred_set_id` is its `parent_set_id`"); L20640-20641 (the A line names "card <pred digest>" = <dN>) |

## Stops

**J1-OPEN-R3 Q1** (TRACE L6232 `fj1_stub_at10_then_runs`, marked
`<!-- J1-OPEN-R3 Q1 … -->` in the row). r3's I-2 fix gives the first run
N's @0, @1 and @2 plates and pins AT10 "naming seat @0". All three plates
carry only N's stubs, so each meets AT10, and AT10 (SPEC L20562-20564)
names one seat, "seat @<i>'s plate …", without saying which. No spec line
produces "seat @0". The row is written with r3's pin; options:

- A. Spec: add to AT10 "<i> the lowest seat whose plate so fails" (a
  Build impact (3) addition). The row then derives as written.
- B. Spec: AT10 names every such seat, one line each (or a list); the
  row pins three lines (or the list).
- C. TRACE only: the row pins AT10's text with <i> one of 0, 1 or 2
  (weaker; no rule change).

## Gate (at `44a628b2`)

1. `python3 scripts/trace-quote-check.py`: "3855 rows with a Quote
   column: 3234 quote spec text, 621 cite none; 192 rows with a quote
   the spec does not hold (194 pieces: 0 new, 194 allowlisted); 0 stale
   allowlist entries; 0 unparsed". No allowlist entry added.
2. `grep -c J1-OPEN`: SPEC 0; TRACE 1 (stop Q1).
3. `cargo build --locked`: ok ("Finished `dev` profile").
4. Flags in changed text, against `cargo run --locked -q -p mr-cli --
   <sub> --help` for `verify`, `address`, `member`: `--network`,
   `--seeds`, `--keys`, `--seat-check`, `--epoch`, `--slot`, `--index`,
   `--for-spend`, `--as` real; `--card`, `--kits-updated` J1-new. No
   mismatch.

## Wordings for owner approval

From r3 (new user-facing text):
- AT53 and the co-signer page: `--seeds THEIR_SEEDS` and the gloss
  "THEIR_SEEDS your seeds, each its words or its ms1 plate in one quoted
  value: those this kit holds and any new seed of yours, or hot child's
  ms1 plate, that came with the new card,". Applied verbatim on the
  co-signer page too, so it says "this kit" where the page elsewhere
  says "your kit".
- After THEIR_KIT_MK1_PLATES's gloss: "leaving `--keys` out when there
  is none" (my punctuation: ", leaving `--keys` out when there is none,
  and THEIR_KIT_SEAT_CHECKS …").
- Helper clause: "with `--seeds THEIR_SEEDS` and its "THEIR_SEEDS your
  seeds, …," clause left out" (r3's ellipsis kept).
- AT12 order sentence: "in ascending seat order; within a seat, the
  "still live" lines first, in the order the cards were given (the
  positional card first), then the "replaced" lines, in the order their
  <d old> cards were given; a line identical to one already printed is
  not printed again:".

Mine:
- TRACE fixture bullet (L6163-6172): "**B-plate**, **C-plate** and
  **F-plate** are N's mk1 plates for seats @0 (letter B), @1 (letter C)
  and @2 (letter F), round 0: the plates the `mk encode` commands of N's
  "kit mk1 plate for seat @0", "@1" and "@2" lines print. **H-plate** is
  S's mk1 plate for seat @2 (letter H, round 1), printed by S's "kit mk1
  plate for seat @2" line's command; **G-plate** is A's mk1 plate for
  seat @3 (letter G, round 0), printed by A's "kit mk1 plate for seat
  @3" line's command. "N's @0 plate", "B's @0 plate of N" and the like
  name the same plates. `<H ms1>` is seed H's ms1 plate (`ms encode
  --phrase -` of its words), as `<X0 ms1>` is." G-plate and `<H ms1>`
  go beyond N-1's list: rows use them (G-plate in L6249; `<H ms1>` in
  r3's I-4 fix).
- Row glosses: "(mk1 plates: `address` takes no record as a key, review
  r3 I-1)", "(mk1 plates: `member --for-spend` refuses a record, review
  r3 I-1)", "(a key for every card seat of A, review r3 I-2)", "(AT2 is
  stderr's first line, review r3 I-3)", "(her kit holds no mk1 plate for
  a seat her seeds fill, review r3 I-4)", "(keys for the seats A's
  shapes use alone)".
- L6250: the N run written out as `mr address N --network testnet
  --epoch 0 --slot 0 --index 0 --keys B-plate C-plate F-plate
  --kits-updated <dA>` + tip, with no `--card` (the row calls it "a
  first card given a wrong value"; giving `--card A` would not change
  either pin).
- L6232: the rerun's "(`--card N`, the same `--keys`)".
- L6244: the new row's pins add "exit 0" to r3's "expects the same
  order", as L6241 pins it.
- Build impact (32) and its FOLLOWUPS line also list the rows
  `fj1_at12_replaced_after_still_live` and `fj1_verify_at12_replaced`,
  and cite "review r3 I-5".
